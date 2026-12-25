"""Runs both models on the streams of streams.py and compares them.
Provisional: built on the draft's recommended option. Julian has not ruled.

  compare.py run FIRST COUNT     every difference is printed; exit status 1 when there is one
  compare.py misread COUNT       plants misreadings in model B, one at a time, and counts those the streams expose
  compare.py vectors COUNT FILE  writes test vectors, each checked on both models
  compare.py check FILE          runs both models on a file of test vectors

A stream counts as equal when what became of each record, the table at every barrier and at the end, egress and the dead
letters are equal, when neither model's invariants V26 to V30 fail, when changed runs at early barriers equal the
throughout run in both models, and when both models refuse the same changes."""
import hashlib, json, random, sys
import model_a as A, model_b as B, invariants_b
from streams import make

KIND = {"dead": "dlq", "checkpoint": "barrier", "eos": "eos", "after-end": "after-end"}


def outcome_a(x):
    if x[0] == "dead": return ("dlq",) + x[1:]
    if x[0] == "tick": return ("effective" if x[1] else "ignored",)
    if x[0] == "data": return ("data", x[1])
    return (KIND[x[0]],)


def run_a(kw, recs, cuts=()):
    """cuts: {epoch: version after it}"""
    m = A.Model(A.Params(**kw)); out = []
    for r in recs:
        x = m.push(r); out.append(outcome_a(x))
        if x[0] == "checkpoint" and cuts and x[1] in cuts:
            m.p = m.p.with_r(cuts[x[1]])
    return m, out


def run_b(kw, recs, cuts=(), mod=B):
    m = mod.Card(**kw); out = []
    for r in recs:
        n = len(m.egress); x = m.push(r)
        if x[0] in ("dlq", "effective", "ignored", "eos", "after-end"): out.append(x)
        elif x[0] == "barrier": out.append(("barrier",))
        else: out.append(("data", len(m.egress) > n))
        if x[0] == "barrier" and cuts and x[1] in cuts:
            m.R = cuts[x[1]]
    return m, out


def state_a(m): return {b[0]: b[1] for b in m.barriers}, bytes(m.t), bytes(m.egress), bytes(m.dlq)
def state_b(m): return m.barriers, bytes(m.table), b"".join(m.egress), b"".join(m.dlq)


def early(kw, recs):
    p, m, got = A.Params(**kw), None, []
    m = A.Model(p)
    for r in recs:
        x = m.push(r)
        if x[0] == "data" and r[20] == 6: break
        if x[0] == "checkpoint": got.append(x[1])
    return got


def differences(seed):
    kw, recs = make(seed); r = random.Random(seed); bad = []
    a, oa = run_a(kw, recs); b, ob = run_b(kw, recs)
    if oa != ob: bad.append(("record", next(i for i, (x, y) in enumerate(zip(oa, ob)) if x != y)))
    sa, sb = state_a(a), state_b(b)
    bad += [(w,) for w, x, y in zip(("barriers", "table", "egress", "dead letters"), sa, sb) if x != y]
    stats = {"changed": 0, "code 5": 0, "refused": 0, "unclean": 0}
    if kw["R"] == 4:
        ks = range(len(a.barriers)) if len(a.barriers) < 5 else sorted(r.sample(range(len(a.barriers)), 4)) + [len(a.barriers) - 1]
        for k in ks:
            v = [x for x in A.check(a, k, recs) if x in ("V13", "V26", "V27", "V28", "V29", "V30")]
            if v: bad.append(("invariants A", a.barriers[k][0], v))
        v = invariants_b.check_stream(kw, recs)
        if v: bad.append(("invariants B", v))
        es = early(kw, recs)
        plans = [{e: 4} for e in (r.sample(es, 3) if len(es) > 3 else es)]
        if len(es) > 2:
            x = sorted(r.sample(es, 3)); plans.append({x[0]: 4, x[1]: 3, x[2]: 4})
        for cuts in plans:
            stats["changed"] += 1
            stats["unclean"] += any(sa[0][e][64 * (1 + x) + 16:64 * (1 + x) + 24] != bytes(8) for e in cuts for x in range(kw["A"]))
            if state_a(run_a(dict(kw, R=3), recs, cuts)[0]) != sa: bad.append(("changed A", cuts))
            if state_b(run_b(dict(kw, R=3), recs, cuts)[0]) != sb: bad.append(("changed B", cuts))
        stats["code 5"] = sum(a.g(A.APPROVAL, s, "response") == 5 for s in range(a.p.ap0, a.p.slots))
    p = A.Params(**kw)
    for stop in [None, 10**6] + r.sample([b[0] for b in a.barriers], min(3, len(a.barriers))):
        for ver in (3, 4) if stop else (2, 3):
            done = r.choice([0, 0, r.randrange(1, 40)])
            x, y = A.offer(p, recs, ver, stop, done), B.may_apply(kw, recs, ver, stop, done)
            stats["refused"] += bool(x)
            if (x is None) != y: bad.append(("refusal", ver, stop, done, x, y))
    return bad, stats


def cmd_run(first, count):
    tot, wrong = {}, 0
    for s in range(first, first + count):
        bad, st = differences(s)
        for k, v in st.items(): tot[k] = tot.get(k, 0) + v
        if bad: wrong += 1; print("seed", s, bad[:4], flush=True)
    print("streams", count, "with a difference", wrong, tot)
    return wrong


TEST = "within = self.limit_test(s, n) if self.R >= 4 else True"
MISREAD = {
 "a request below window_base is not tested": (TEST, TEST.replace(">= 4", ">= 4 and n >= self.g(s, 2, 2)")),
 "a request beyond the log is not tested": (TEST, TEST.replace(">= 4", ">= 4 and n - self.g(s, 2, 2) < 16")),
 "a request with a taken log entry is not tested": (TEST, TEST.replace(">= 4", ">= 4 and not (0 <= n - self.g(s, 2, 2) < 16 and self.g(s, 16, 8) >> 4 * (n - self.g(s, 2, 2)) & 15)")),
 "a request of an account that is not open is not tested": (TEST, TEST.replace(">= 4", ">= 4 and self.g(s, 0, 1)")),
 "a request with the wrong issuer is not tested": (TEST, TEST.replace(">= 4", ">= 4 and u(r, 78, 2) == 1 + a % self.I")),
 "limit_next stays when the limit is used up": ("        self.p(s, 44, 2, n + 1)\n        if count < limit:\n", "        if count < limit:\n            self.p(s, 44, 2, n + 1)\n"),
 "limit_next is the number itself": ("self.p(s, 44, 2, n + 1)", "self.p(s, 44, 2, n)"),
 "an overtaken request is counted": ("        if n < self.g(s, 44, 2): return False\n", ""),
 "the close also clears limit_next": ("            self.p(s, 42, 2, 0)", "            self.p(s, 42, 2, 0)\n            self.p(s, 44, 2, 0)"),
 "the count is never reset": ("            self.p(s, 42, 2, 0)", "            pass"),
 "a later LIMIT_SET replaces the first": ("if self.g(s, 40, 2) == 0:\n            self.p(s, 40", "if True:\n            self.p(s, 40"),
 "a LIMIT_SET needs an open account": ("if self.g(s, 40, 2) == 0:\n            self.p(s, 40", "if self.g(s, 40, 2) == 0 and self.g(s, 0, 1):\n            self.p(s, 40"),
 "code 5 before the route": ("        if u(r, 78, 2) != 1 + a % self.I:\n            code = 4", "        if not within:\n            code = 5\n        elif u(r, 78, 2) != 1 + a % self.I:\n            code = 4"),
 "funds before code 5": ("        elif not within:\n            code = 5\n        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):\n            code = 2", "        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):\n            code = 2\n        elif not within:\n            code = 5"),
 "a request declined for its amount gives its place back": ("        self.p(s, 16, 8, log | code << 4 * i)\n", "        self.p(s, 16, 8, log | code << 4 * i)\n        if self.R >= 4 and code == 2 and self.g(s, 40, 2): self.add(s, 42, 2, -1)\n"),
 "the limit starts with the requests of the cycle so far": ("            self.p(s, 40, 2, u(r, 24, 8))", "            self.p(s, 40, 2, u(r, 24, 8)); self.p(s, 42, 2, min(u(r, 24, 8), self.g(s, 4, 2) - self.g(s, 2, 2)))"),
 "the limit starts from window_next": ("            self.p(s, 40, 2, u(r, 24, 8))", "            self.p(s, 40, 2, u(r, 24, 8)); self.p(s, 44, 2, self.g(s, 4, 2))"),
 "a request beyond the log gets code 5 at the close": ("e or 15)", "e or (5 if self.R >= 4 and self.g(s, 40, 2) and self.g(s, 42, 2) == self.g(s, 40, 2) else 15))"),
 "a limit of 65,536 is accepted": ("1 <= pv <= 65535 and", "1 <= pv <= 65536 and"),
 "the payload of a LIMIT_SET is not read": ("1 <= pv <= 65535 and not any(r[64:])", "1 <= pv <= 65535"),
}


def cmd_misread(count):
    src = open(B.__file__).read(); hit = 0
    for name, (old, new) in MISREAD.items():
        assert src.count(old) == 1, name
        g = type(sys)("misread"); exec(compile(src.replace(old, new), "misread", "exec"), g.__dict__)
        n, seeds = 0, []
        for s in range(count):
            kw, recs = make(s)
            if state_a(run_a(kw, recs)[0]) != state_b(run_b(kw, recs, mod=g)[0]):
                n += 1; seeds.append(s)
        hit += n > 0
        print("%-62s %4d of %d streams, first seeds %s" % (name, n, count, seeds[:3]), flush=True)
    print("exposed", hit, "of", len(MISREAD))
    return hit < len(MISREAD)


def vector(seed):
    kw, recs = make(seed); a, b = state_a(run_a(kw, recs)[0]), state_b(run_b(kw, recs)[0])
    assert a == b, seed
    h = lambda x: hashlib.sha256(x).hexdigest(); t = a[1]
    return {"seed": seed, "params": kw, "records": [r.hex().rstrip("0") for r in recs],
            "barriers": {str(e): h(x) for e, x in a[0].items()}, "table_sha256": h(t),
            "slots": {str(i // 64): t[i:i + 64].hex() for i in range(0, len(t), 64) if any(t[i:i + 64])},
            "egress": [len(a[2]) // 128, h(a[2])], "dead_letters": [len(a[3]) // 128, h(a[3])]}


def cmd_vectors(count, path):
    about = ("records: the 128 bytes of each record in hex, zeros at the end left out. barriers: SHA-256 of the table at each "
             "epoch. slots: every slot of the last table that is not all zero. egress, dead_letters: number of records and "
             "SHA-256 of their bytes. Synthetic data.")
    with open(path, "w") as f:
        f.write('{"provisional": "built on the draft\'s recommended option; Julian has not ruled",\n "about": %s,\n "streams": [\n' % json.dumps(about))
        f.write(",\n".join(json.dumps(vector(s), separators=(",", ":")) for s in range(count)) + "\n]}\n")
    return cmd_check(path)


def cmd_check(path):
    wrong, vs = 0, json.load(open(path))["streams"]
    h = lambda x: hashlib.sha256(x).hexdigest()
    for v in vs:
        recs = [bytes.fromhex(x.ljust(256, "0")) for x in v["records"]]
        for st in (state_a(run_a(v["params"], recs)[0]), state_b(run_b(v["params"], recs)[0])):
            wrong += ({str(e): h(x) for e, x in st[0].items()}, h(st[1]), [len(st[2]) // 128, h(st[2])], [len(st[3]) // 128, h(st[3])]) \
                != (v["barriers"], v["table_sha256"], v["egress"], v["dead_letters"])
    print("vectors", len(vs), "wrong", wrong)
    return wrong


if __name__ == "__main__":
    c, a = sys.argv[1], sys.argv[2:]
    sys.exit(bool({"run": lambda: cmd_run(int(a[0]), int(a[1])), "misread": lambda: cmd_misread(int(a[0])),
                   "vectors": lambda: cmd_vectors(int(a[0]), a[1]), "check": lambda: cmd_check(a[0])}[c]()))
