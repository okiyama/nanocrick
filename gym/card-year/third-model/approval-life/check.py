"""Compares model_a and model_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 check.py compare [N]     N hostile and N // 4 regular streams: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end, the invariants at every
                                 CHECKPOINT; on regular streams also LIFE-118 and, for R 4, LIFE-009
python3 check.py misreadings [N] wrong readings planted in model_b: how many of N streams show each as a difference between
                                 the models, and in how many the invariants alone reject the wrong table
python3 check.py examples        both models against ../../../../docs/intent/gym/card-year/rules/approval-life-examples.md
python3 check.py renewal [N]     the examples whose values change if a posted part, or a posted part and a partial reversal,
                                 renews the term, and the invariants that notice it on N streams
python3 check.py write [N]       writes vectors.json from the first N streams on which both models agree
python3 check.py vectors         both models against vectors.json
"""
import collections, datetime, hashlib, json, os, re, sys
import invariants, model_a, model_b, streams
from model_a import DAY_NS, NS, CHECKPOINT, CLEAR, DECIDE, OPENACC, RECORD, REVERSE, TICK

HERE = os.path.dirname(os.path.abspath(__file__))
EXAMPLES = os.path.join(HERE, "../../../../docs/intent/gym/card-year/rules/approval-life-examples.md")
NAMES = dict(A="a", START_DAY="start_day", DAYS="days", N="n", I="issuers", R="rules_version", RUN_TAG="run_tag",
             LATE_FEE_FIRST="late_fee_first", LATE_FEE_REPEAT="late_fee_repeat", HOLD_DAYS="hold_days")
new_a = lambda d, mod=model_a: mod.Model(**d)
new_b = lambda d, mod=model_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


def table(m):
    return m.table() if hasattr(m, "table") else bytes(m.t)


def slot(m, h):
    if hasattr(m, "t"):
        return m.slot(h)
    return bytes(m.slots[h].b) if h in m.slots else bytes(64)


def differ(x, y, recs):
    """Index of the record after which the two models first differ, -1 if only the outputs do, None if they agree."""
    count = len(table(x)) // 64
    for i, r in enumerate(recs):
        x.push(r); y.push(r)
        h = int.from_bytes(r[16:20], "little")
        if r[22] == 1:
            if h < count and slot(x, h) != slot(y, h):
                return i
        elif table(x) != table(y):
            return i
    return None if (table(x), x.egress, x.dlq) == (table(y), y.egress, y.dlq) else -1


def pool(n):
    for s in range(n):
        yield f"hostile {s}", streams.hostile(s), False
    for s in range(n // 4):
        yield f"regular {s}", streams.regular(s), True


def judged(d, recs, make=new_a, onto=None):
    """Names of the invariant lines violated at any CHECKPOINT. onto: plays the records, its table is judged."""
    m, old, bad = new_a(d), [], set()
    other = onto(d) if onto else None
    for r in recs:
        m.push(r)
        if other:
            other.push(r)
        if r[22] == 0xFF:
            if other:                                       # judge the other model's table with model_a's bookkeeping
                t = table(other)
                for h in range(m.slot_count):
                    m.slot(h).b[:] = t[64 * h:64 * h + 64]
                keep, m.egress = m.egress, other.egress
            bad.update(v.split()[0] for v in invariants.check(m, old[-3:]))
            old.append(invariants.snap(m))
            if other:
                m.egress = keep
    return bad


def compare(n):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, (d, recs), regular in pool(n):
        total += 1
        a, b = new_a(d), new_b(d)
        at = differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        seen["records"] += len(recs)
        seen["barriers"] += sum(r[22] == 0xFF for r in recs)
        seen[f"streams at R {d['R']}"] += 1
        for h in range(a.P0, a.slot_count):
            q = a.slot(h)
            seen[f"approvals ending in state {q.state}, flags {q.flags}"] += 1
            if regular and q.flags:                         # flags are never cleared, so the end shows every barrier
                bad.append((name, "LIFE-118"))
        if regular and d["R"] == 4:
            c, t, u = new_a({**d, "R": 5}), bytearray(table(a)), None
            for r in recs:
                c.push(r)
            u = bytearray(table(c))
            for h in range(a.P0, a.slot_count):
                u[64 * h] &= ~4
                u[64 * h + 24:64 * h + 28] = bytes(4)
            seen["pairs of R 4 and R 5"] += 1
            if (t, a.egress, a.dlq) != (u, c.egress, c.dlq):
                bad.append((name, "LIFE-009"))
        if total % 500 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, "streams;", len(diffs), "differences;", len(bad), "violated invariants")
    print(diffs[:10], bad[:10], *(f"{k}: {v}" for k, v in sorted(seen.items())), sep="\n")
    return not diffs and not bad


POST = "        if state != OPEN:\n            self.s(h, 60, 4, now)\n"
REL = "        self.s(h, 52, 4, rest)\n        if rest == 0:"
RENEW_PART = (POST, "        self.s(h, 60, 4, now)\n")
RENEW_REV = ("        self.add(led, 8, 8, -(self.g(h, 52, 4) - rest))\n",
             "        self.add(led, 8, 8, -(self.g(h, 52, 4) - rest))\n        if self.g(h, 52, 4) != rest: self.s(h, 60, 4, now)\n")
W = [  # what is misread, then pairs of text of model_b.py and text put in its place
    ("a posted part renews the term", RENEW_PART),
    ("a partial reversal renews the term", RENEW_REV),
    ("the term ends after equality, not at it", ("now - self.g(h, 60, 4) >= self.p.hold_days", "now - self.g(h, 60, 4) > self.p.hold_days")),
    ("the term runs from the request", ("now - self.g(h, 60, 4) >= self.p.hold_days", "now - self.g(h, 8, 4) >= self.p.hold_days")),
    ("expiry at any step, not only one that closes a day", ("R >= 4 and closes_day and", "R >= 4 and")),
    ("nothing expires", ("R >= 4 and closes_day and", "False and")),
    ("expiry leaves settled_s", ("            self.s(h, 52, 4, 0)\n            self.s(h, 60, 4, now)\n\n", "            self.s(h, 52, 4, 0)\n\n")),
    ("expiry does not release the hold on LEDGER", ("            self.add(led, 8, 8, -self.g(h, 52, 4))\n            self.s(h, 48, 1, EXPIRED)", "            self.s(h, 48, 1, EXPIRED)")),
    ("a clearing after the expiry makes the approval CLEARED", ("            self.s(h, 50, 1, 6 if clr > req else 4)", "            self.s(h, 48, 1, CLEARED); self.s(h, 50, 1, 6 if clr > req else 4)")),
    ("a clearing after the end is not posted in version 5", ("        if d <= 0:\n", "        if d <= 0 or state in (EXPIRED, REVERSED):\n")),
    ("a repeated part adds its amount", ("        if parts >> part & 1:\n            return\n", "")),
    ("a repeat that says final ends the approval", ("        if parts >> part & 1:\n            return\n", "        if parts >> part & 1:\n            if more == 0: self.s(h, 0, 1, legs | 4)\n            return\n")),
    ("a second final part leaves no mark", ("            new |= 8 if legs & 4 else 4", "            new |= 4")),
    ("reversals add up", ("max(self.g(h, 28, 4), val)", "min(2**32 - 1, self.g(h, 28, 4) + val)")),
    ("the last reversal holds, not the greatest", ("max(self.g(h, 28, 4), val)", "val")),
    ("a reversal states the amount that remains", ("        return max(0, self.g(h, 4, 4) - self.g(h, 28, 4))", "        return min(self.g(h, 4, 4), self.g(h, 28, 4)) if self.g(h, 0, 1) & 16 else self.g(h, 4, 4)")),
    ("a final part leaves the rest of the hold", ("rest = 0 if self.g(h, 0, 1) & 4 else ", "rest = ")),
    ("an approval used up without a final part stays OPEN", ("        if rest == 0:\n", "        if rest == 0 and (self.g(h, 0, 1) & 4 or not posted):\n")),
    ("nothing left after a reversal is always REVERSED", ("CLEARED if posted else REVERSED", "CLEARED if posted and not self.g(h, 0, 1) & 16 else REVERSED")),
    ("release comes before the posting", ("            self.post_v5(h, led, now)\n            self.release(h, led, now)\n", "            self.release(h, led, now)\n            self.post_v5(h, led, now)\n")),
    ("expiry comes before the posting", ("        if R <= 4:\n            self.post_v4", "        if (R >= 4 and closes_day and self.g(h, 48, 1) == OPEN and now - self.g(h, 60, 4) >= self.p.hold_days * 86_400):\n            self.add(led, 8, 8, -self.g(h, 52, 4)); self.s(h, 48, 1, EXPIRED); self.s(h, 52, 4, 0); self.s(h, 60, 4, now)\n        if R <= 4:\n            self.post_v4")),
    ("OVER_CLEARED compares with the request", ("and self.g(h, 56, 4) > self.stands(h)", "and self.g(h, 56, 4) > self.g(h, 4, 4)")),
    ("OVER_CLEARED only in a step that posts", ("            self.over_clear(h)", "            if self.g(h, 60, 4) == now: self.over_clear(h)")),
    ("AFTER_END also on a declined approval", ("        if state in (CLEARED, EXPIRED, REVERSED):\n            flags", "        if state in (CLEARED, DECLINED, EXPIRED, REVERSED):\n            flags")),
    ("each part counts as a purchase", ("        self.post_amount(led, d)\n", "        self.post_amount(led, d); self.add(led, 26, 2, max(0, bin(self.g(h, 24, 4)).count('1') - 1) if not posted else 0)\n")),
    ("a statement shows the whole posted amount of an approval", ("        self.s(z, 8, 8, self.g(led, 16, 8))", "        self.s(z, 8, 8, sum(self.whole.pop(led, {}).values()))"), ("        self.post_amount(led, d)\n", "        self.post_amount(led, d); self.whole.setdefault(led, {})[h] = posted + d\n"), ("        self.ended = False\n", "        self.ended = False\n        self.whole = {}\n")),
    ("a part before the request leaves the approval open to it", ("        if state == PENDING:\n            self.s(h, 48, 1, CLEARED)\n        if state in", "        if state == PENDING and self.g(h, 0, 1) & 4:\n            self.s(h, 48, 1, CLEARED)\n        if state in")),
    ("a reversal pays back what is posted", ("        return max(0, self.g(h, 4, 4) - self.g(h, 28, 4))\n", "        return max(0, self.g(h, 4, 4) - self.g(h, 28, 4))\n\n    def pay_back(self, h, led):\n        x = max(0, self.g(h, 56, 4) - self.stands(h))\n        if self.g(h, 0, 1) & 17 == 17 and x: self.add(led, 0, 8, -x)\n"), ("            self.over_clear(h)", "            if self.g(h, 48, 1) == CLEARED and not self.g(h, 50, 1) & 2: self.pay_back(h, led)\n            self.over_clear(h)")),
]


def plant(pairs):
    src = open(os.path.join(HERE, "model_b.py"), encoding="utf-8").read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)("planted")
    sys.modules["planted"] = mod
    exec(compile(src, "planted", "exec"), mod.__dict__)
    return mod


def misreadings(n):
    cases = [(name, d, recs) for name, (d, recs), _ in pool(n)]
    missed = 0
    for what, *pairs in W:
        mod = plant(pairs)
        hit = [c for c in cases if differ(new_a(c[1]), new_b(c[1], mod), c[2]) is not None]
        inv = collections.Counter(v for c in hit[:40] for v in judged(c[1], c[2], onto=lambda d: new_b(d, mod)))
        missed += not hit
        print(f"{len(hit):6} of {len(cases)}  {what}  (first: {hit[0][0] if hit else 'none'}; invariants, first "
              f"{min(40, len(hit))}: {', '.join(f'{k} {v}' for k, v in sorted(inv.items())) or 'silent'})", flush=True)
    print(len(W) - missed, "of", len(W), "misreadings exposed")
    return not missed


# -- the worked examples -------------------------------------------------------------------------------------------
MON = dict(Jan=1, Feb=2, Mar=3, Dec=12)
num = lambda s: int(s.replace(",", "").replace("−", "-").split()[0], 0)
LED = ("posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count")


def field(m, h, kind, f):
    o, n, s = model_a.F[kind][f]
    return int.from_bytes(slot(m, h)[o:o + n], "little", signed=bool(s))


def example(sec, make):
    """Plays one example on one model. Returns the number of values compared and the list of mismatches."""
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, "model", got, "example", want))
    rows = [[c.strip() for c in l.strip("|").split("|")] for l in sec.split("\n") if l.startswith("|") and "---" not in l]
    par = dict(A=2, START_DAY=21_184, DAYS=31, N=4, I=4, HOLD_DAYS=7, R=5)
    if sec.startswith("X3"):
        for r, h, nn, out in rows[1:]:
            try:
                make({**par, "R": int(r), "HOLD_DAYS": num(h.split(",")[0] if "handed" in h else h), "N": num(nn)})
                got = "accepted"
            except (model_a.Refused, model_b.Refused):
                got = "refused"
            cmp((r, h, nn), got, out.split(";")[0])
        return count, err
    line = re.search(r"^Run: (.*)$", sec, re.M).group(1)
    for k, v in re.findall(r"`(R|START_DAY|DAYS|HOLD_DAYS) = ([\d,]+)`", line):
        par[k] = num(v)
    cyc = re.search(r"cycle day (\d+)", line)
    m, g = make(par), new_a(par)                            # g: times and slot kinds only

    def when(s):
        d, mo, h, mi = re.match(r"(\d+) (\w+) (\d+):(\d+)", s).groups()
        for y in (2028, 2029):
            t = (datetime.date(y, MON[mo], int(d)) - datetime.date(1970, 1, 1)).days * DAY_NS + (int(h) * 60 + int(mi)) * 60 * NS
            if g.OPEN_NS <= t <= g.END_NS:
                return t
    gap = re.search(r"No TICK after (.*?) and before (.*?)\.", line)
    gap = (when(gap.group(1)), when(gap.group(2))) if gap else (0, 0)
    late = re.search(r"The TICK of (.*?) is stamped 0\.9 seconds later", line)
    late = when(late.group(1)) if late else None
    split = next(i for i, r in enumerate(rows) if r[0] == "After the TICK")
    t0 = g.OPEN_NS + 23 * 3600 * NS
    ev = [(t0, OPENACC(1, 50_000, int(cyc.group(1)) if cyc else 28, t0), "dropped")]
    for t, rec, out in rows[1:split]:
        t = when(t)
        app, x = re.search(r"slot (\d+), ([\d,]+)", rec).groups()
        app, x = int(app), num(x)
        p = re.search(r"`part` (\d+), `more` (\d+)", rec)
        p = (int(p.group(1)), int(p.group(2))) if p else (0, 0)
        if rec.startswith("32"):
            ev += [(t + i * 60 * NS, CLEAR(1, app, x, t + i * 60 * NS, i, 1), out) for i in range(32)]
        elif rec.startswith("`CLEARING"):
            ev.append((t, CLEAR(1, app, x, t, *p), out))
        elif rec.startswith("`REVERSAL"):
            ev.append((t, REVERSE(1, app, x, t), out))
        else:
            if "`AUTH_DECIDE`" in rec:
                ev.append((t, DECIDE(1, app, x, t), out))
            if "`AUTH_RECORD`" in rec:
                ev.append((t, RECORD(1, app, x, t), "dropped"))
    head = [h.strip("`") for h in rows[split]]
    expect = collections.defaultdict(list)
    for r in rows[split + 1:]:
        expect[when(r[0])].append(r)
    t, i, epoch, shown = g.START_NS, 0, 0, 0
    while t <= g.END_NS:
        while i < len(ev) and ev[i][0] < t:
            _, r, want = ev[i]
            e, q = len(m.egress), len(m.dlq)
            m.push(r)
            emitted, dead = len(m.egress) > e, m.dlq[q][46] if len(m.dlq) > q else None
            code = re.search(r"code (\d)", want)
            cmp(f"record {i}", (emitted, dead), (want.startswith("approved"), 11 if want.startswith("dead") else None))
            if code:
                s = model_a.u(r, 68, 4) - g.P0 - field(m, 1, "AUTH", "window_base")
                cmp(f"code {i}", field(m, 1, "AUTH", "decision_log") >> 4 * s & 15, int(code.group(1)))
            i += 1
        if not gap[0] < t < gap[1]:
            m.push(TICK(t + (900_000_000 if t == late else 0)))
            if t % DAY_NS == 0:
                epoch += 1
                m.push(CHECKPOINT(epoch))
        for r in expect[t]:
            shown += 1
            for h, c in zip(head[2:], r[2:]):
                k, z = ("AUTH", 1) if h == "open_to_buy" else ("LEDGER", 3) if h in LED else ("APPROVAL", int(r[1]))
                cmp((r[0], z, h), field(m, z, k, h), num(c))
        t += 3600 * NS
    assert i == len(ev) and shown == len(rows) - split - 1
    for z, text in re.findall(r"^`statement\(0, \d\)`, slot (\d): (.*)\.$", sec, re.M):
        fs = re.findall(r"`(\w+)` ([\d,]*\d)", text)
        assert len(fs) == 11
        for h, c in fs:
            cmp((f"statement slot {z}", h), field(m, int(z), "STATEMENT", h), num(c))
    b = re.search(r"`WORLD.recon_breaks` is (\d+)", sec)
    cmp("recon_breaks", field(m, 0, "WORLD", "recon_breaks"), int(b.group(1)) if b else 0)
    return count, err


def sections():
    return re.split(r"^## ", open(EXAMPLES, encoding="utf-8").read(), flags=re.M)[1:]


def examples():
    ok = True
    for name, make in (("model_a", new_a), ("model_b", new_b)):
        res = [(s.split(":")[0], *example(s, make)) for s in sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err)
        print(name, "examples equal", sum(not e for *_, e in res), "of", len(res), "values", sum(c for _, c, _ in res))
    return ok


def renewal(n):
    for what, pairs in (("a posted part", [RENEW_PART]), ("a posted part or a partial reversal", [RENEW_PART, RENEW_REV])):
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        print(what, "renews; examples that change:", " ".join(s.split(":")[0] for s in sections() if not s.startswith("X3") and example(s, make)[1]))
        inv = collections.Counter()
        for name, (d, recs), _ in pool(n):
            if d["R"] == 5:
                inv["streams at R 5"] += 1
                inv.update(judged(d, recs, onto=make))
        print("  invariants that notice:", dict(inv))
    return True


# -- vectors -------------------------------------------------------------------------------------------------------
def short(b):
    return bytes(b).rstrip(b"\0").hex()


def write(n):
    out, k = [], 0
    while len(out) < n:
        d, recs = streams.regular(k) if k % 10 == 9 else streams.hostile(k, None if k % 5 else 4, 9 + k % 3 * 11, 3 + k % 2 * 3)
        name, k = ("regular " if k % 10 == 9 else "hostile ") + str(k), k + 1
        recs = recs[:140]                                   # a longer stream costs size and shows little more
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
    ok = {"compare": lambda: compare(*(arg or [2000])), "misreadings": lambda: misreadings(*(arg or [200])),
          "examples": examples, "renewal": lambda: renewal(*(arg or [200])),
          "write": lambda: write(*(arg or [240])), "vectors": vectors}[cmd]()
    sys.exit(not ok)
