"""Compares model_a and model_b on seeded streams and on vectors.json. Standard library only.

python3 check.py compare [N]     N hostile and N // 4 well-formed streams: the addressed slot after every data record, the
                                 table after every control record, egress and dead letters at the end, and the invariants
                                 of model_a at every CHECKPOINT (VS4 and VS5 on well-formed streams)
python3 check.py misreadings [N] wrong readings planted in model_b, and how many of N streams expose each
python3 check.py write [N]       writes vectors.json from the first N streams on which both models agree
python3 check.py vectors         both models against vectors.json
"""
import collections, hashlib, json, os, sys
import invariants, model_a, model_b, streams

HERE = os.path.dirname(os.path.abspath(__file__))
NAMES = dict(LATE_FEE_FIRST="FIRST", LATE_FEE_REPEAT="REPEAT", STANDIN_TIMER_MS="TIMER", STANDIN_MAX_AMOUNT="MAX",
             STANDIN_DAY_SUM="DSUM", STANDIN_DAY_COUNT="DCOUNT")
new_a = lambda d, alt=(): model_a.Model(model_a.Params(**d), alt)
new_b = lambda d, mod=model_b: mod.Model(**{NAMES.get(k, k): v for k, v in d.items()})


def table(m):
    return bytes(m.t) if hasattr(m, "t") else m.slots()


def slot(m, h):
    return bytes(m.t[64 * h:64 * h + 64]) if hasattr(m, "t") else m.slot(h).raw()


def differ(x, y, recs):
    """Index of the record after which the two models first differ, -1 if only the outputs do, None if they agree."""
    count = len(table(x)) // 64
    for i, r in enumerate(recs):
        x.push(r); y.push(r)
        h = int.from_bytes(r[16:20], "little")
        if r[22] == 1 and h < count:
            if slot(x, h) != slot(y, h):
                return i
        elif table(x) != table(y):
            return i
    same = table(x) == table(y) and x.egress == y.egress and x.dlq == y.dlq
    return None if same else -1


def pool(n):
    for s in range(n):
        yield f"hostile {s}", streams.hostile(s), False
    for s in range(n // 4):
        yield f"well-formed {s}", streams.well_formed(s), True


def compare(n):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, (d, recs), wf in pool(n):
        a, b = new_a(d), new_b(d)
        a.at_barrier = lambda m: (bad.extend((name, v) for v in invariants.check(m, wf and m.p.R == 4)), seen.update(["barriers"]))
        at = differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        total += 1
        seen["records"] += len(recs)
        if d["R"] == 4:
            for q in a.apprs:
                for x in q:
                    seen[f"response {x.response}"] += 1
                    seen["code 5 " + ("advised" if x.legs & 4 else "not advised") + f", state {x.state}"] += x.response == 5
        if d["R"] in (3, 4) and total % 5 == 0:                     # STANDIN-011: the same records, no advice, answers after 0 ms
            plain = [model_a.patch(r, 80, bytes(4)) if r[22] == 1 and r[20] in (2, 3) else r for r in recs if not (r[22] == 1 and r[20] == 6)]
            p, q = (new_a({**d, "R": v}) for v in (3, 4))
            for r in plain:
                p.push(r); q.push(r)
            for z in q.auths:
                z.network_next = 0
            seen["pairs of R 3 and R 4"] += 1
            if (p.slots(), p.egress, p.dlq) != (q.slots(), q.egress, q.dlq):
                diffs.append((name, "R 3 against R 4"))
    print(total, "streams;", len(diffs), "differences;", len(bad), "violated invariants")
    print(diffs[:10], bad[:10], *(f"{k}: {v}" for k, v in sorted(seen.items())), sep="\n")
    return not diffs and not bad


W = [  # what is misread, text of model_b.py, text put in its place
    ("an answer at exactly the timer is late", "answer > self.TIMER", "answer >= self.TIMER"),
    ("late comes before no route", "        if not routed:\n            code = 4\n        elif late:", "        if not routed and not late:\n            code = 4\n        elif late:"),
    ("a decline by stand-in uses the limits", "            if code == 5:\n", "            if code in (5, 6):\n"),
    ("the amount limit is exclusive", "x <= self.MAX\n", "x < self.MAX\n"),
    ("the sum limit is exclusive", "+ x <= self.DSUM", "+ x < self.DSUM"),
    ("the count limit may be passed by one", "self.g(s, 38, 1) + 1 <= self.DCOUNT", "self.g(s, 38, 1) <= self.DCOUNT"),
    ("network_next rises for late requests only", "            self.p(s, 36, 2, max(", "            if late: self.p(s, 36, 2, max("),
    ("an unknown lower number is approved", "n >= self.g(s, 36, 2) and x", "x"),
    ("a request beyond the log uses no limit", "            if code == 5:\n", "            if code == 5 and i < 16:\n"),
    ("a stand-in approval counts in holds_window", "        if code == 1:\n            self.add(s, 28", "        if code in (1, 5):\n            self.add(s, 28"),
    ("a stand-in approval is not emitted", "        if code in (1, 5):\n            e =", "        if code == 1:\n            e ="),
    ("a hold without an advice", "(resp == 5 and legs & 4)", "(resp == 5)"),
    ("an unadvised approval is declined", "            elif resp != 5:", "            else:"),
    ("an advice turns a decline into an approval", "(resp == 5 and legs & 4)", "(resp in (5, 6) and legs & 4)"),
    ("the counters are reset at every TICK", "if self.R == 4 and end_day > first_day:", "if self.R == 4:"),
    ("the counters are reset for open accounts only", "if self.R == 4 and end_day > first_day:", "if self.R == 4 and end_day > first_day and self.g(s, 0, 1):"),
    ("only the sum is reset", "                self.p(s, 38, 1, 0)\n", ""),
    ("the reset also clears network_next", "                self.p(s, 38, 1, 0)\n", "                self.p(s, 38, 1, 0)\n                self.p(s, 36, 2, 0)\n"),
    ("settled_s is not set for an advised approval", "                applied = True\n            elif", "                applied = resp == 1\n            elif"),
    ("a stand-in approval is compared for recon_breaks", "& 15 == 1 and self.g(self.appr(a, n), 0, 1) & 1", "& 15 in (1, 5) and self.g(self.appr(a, n), 0, 1) & 1"),
    ("a repeat of an approval counts again", "        if dead:  #", "        if dead and code == 6 and x <= self.MAX: self.add(s, 38, 1, 1)\n        if dead:  #"),
    ("byte 80 of an advice may be anything", "if R == 4 and cat in (2, 3):", "if R == 4 and cat in (2, 3, 6):"),
    ("an advice before its request is dropped", "        else:\n            self.p(ap, 0, 1, self.g(ap, 0, 1) | 4)", "        elif self.g(ap, 0, 1) & 1:\n            self.p(ap, 0, 1, self.g(ap, 0, 1) | 4)"),
]


def misreadings(n):
    src = open(os.path.join(HERE, "model_b.py"), encoding="utf-8").read()
    cases = [(name, d, recs) for name, (d, recs), _ in pool(n)]
    missed = 0
    for what, old, put in W:
        assert src.count(old) == 1, (what, src.count(old))
        mod = type(sys)("planted")
        exec(compile(src.replace(old, put), "planted", "exec"), mod.__dict__)
        hit = [name for name, d, recs in cases if differ(new_a(d), new_b(d, mod), recs) is not None]
        missed += not hit
        print(f"{len(hit):6} of {len(cases)}  {what}  (first: {hit[0] if hit else 'none'})", flush=True)
    print(len(W) - missed, "of", len(W), "misreadings exposed")
    return not missed


def short(b):
    return bytes(b).rstrip(b"\0").hex()


def write(n):
    out = []
    k = 0
    while len(out) < n:
        wf = k % 10 == 9
        d, recs = streams.well_formed(k) if wf else streams.hostile(k, length=30 + 10 * (k % 3), rules=None if k % 5 else 4)
        name, k = ("well-formed " if wf else "hostile ") + str(k), k + 1
        if len(recs) > 90:                                          # a long stream costs size and shows little more
            recs = recs[:90]
        a, b = new_a(d), new_b(d)
        assert differ(a, b, recs) is None, name
        t = table(a)
        out.append(dict(
            name=name, params=d, records=[short(r) for r in recs],
            slots={str(h): short(t[64 * h:64 * h + 64]) for h in range(len(t) // 64) if any(t[64 * h:64 * h + 64])},
            egress=[short(e) for e in a.egress], dead_letters=[[r[45], r[46] + 256 * r[47]] for r in a.dlq],
            table_sha256=hashlib.sha256(t).hexdigest(), egress_sha256=hashlib.sha256(b"".join(a.egress)).hexdigest(),
            dead_letters_sha256=hashlib.sha256(b"".join(a.dlq)).hexdigest()))
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. "
            "The state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records.")
    with open(os.path.join(HERE, "vectors.json"), "w", encoding="utf-8") as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ",\n".join(json.dumps(v, separators=(",", ":")) for v in out) + "\n]}\n")
    print(len(out), "vectors,", sum(len(v["records"]) for v in out), "records")
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, "vectors.json"), encoding="utf-8"))["vectors"]
    full = lambda h, w: bytes.fromhex(h).ljust(w, b"\0")
    bad = []
    for v in vs:
        for m in (new_a(v["params"]), new_b(v["params"])):
            for r in v["records"]:
                m.push(full(r, 128))
            t = b"".join(full(v["slots"].get(str(h), ""), 64) for h in range(len(table(m)) // 64))
            ok = (table(m) == t and hashlib.sha256(t).hexdigest() == v["table_sha256"]
                  and m.egress == [full(e, 128) for e in v["egress"]]
                  and hashlib.sha256(b"".join(m.dlq)).hexdigest() == v["dead_letters_sha256"]
                  and [[r[45], r[46] + 256 * r[47]] for r in m.dlq] == v["dead_letters"])
            if not ok:
                bad.append((v["name"], type(m).__module__))
    print(len(vs), "vectors;", len(bad), "differences", bad[:5])
    return not bad


if __name__ == "__main__":
    cmd, arg = (sys.argv[1:2] or ["compare"])[0], [int(x) for x in sys.argv[2:3]]
    ok = {"compare": lambda: compare(*(arg or [2000])), "misreadings": lambda: misreadings(*(arg or [400])),
          "write": lambda: write(*(arg or [240])), "vectors": vectors}[cmd]()
    sys.exit(not ok)
