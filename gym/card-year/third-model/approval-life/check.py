"""Compares model_a and model_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 check.py compare [N]     N hostile and N // 4 regular streams: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end, the invariants at every
                                 CHECKPOINT; on regular streams also LIFE-037; on every stream LIFE-006: with R 3 and with a
                                 term of 3,660 days at R 4 both models give the same outcome
python3 check.py misreadings [N] wrong readings planted in model_b: in how many of N streams each differs from model_a, in how
                                 many of the first 40 of these the invariants reject the wrong table, and which worked
                                 examples it breaks; fails when one breaks no example
python3 check.py examples        both models against ../../../../docs/intent/gym/card-year/rules/approval-life-examples.md
python3 check.py write [N]       writes vectors.json from the first N streams on which both models agree
python3 check.py vectors         both models against vectors.json
"""
import collections, datetime, hashlib, json, os, re, sys
import invariants, model_a, model_b, streams
from model_a import DAY_NS, NS, CHECKPOINT, CLEAR, DECIDE, OPENACC, RECORD, TICK, seal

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
                bad.append((name, "LIFE-037"))
        same = []
        for make in (new_a, new_b):
            for c in ({**d, "R": 3}, {**d, "R": 4, "HOLD_DAYS": 3_660}):
                m = make(c)
                for r in recs:
                    m.push(r)
                same.append((table(m), m.egress, m.dlq))
        if any(s != same[0] for s in same):
            bad.append((name, "LIFE-006"))
        for z in range(a.A):
            seen["accounts with a payment still owed"] += a.ledger(z).payments_u48 >> 43 > 0
            seen["accounts with a late fee"] += any(a.statement(z, c).late_fee for c in range(a.C))
        if total % 500 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, "streams;", len(diffs), "differences;", len(bad), "violated invariants")
    print(diffs[:10], bad[:10], *(f"{k}: {v}" for k, v in sorted(seen.items())), sep="\n")
    return not diffs and not bad


GATE, MARK = "R >= 4 and closes_day and", "            self.s(h, 48, 1, EXPIRED)\n"
TERM = "now - self.g(h, 60, 4) >= self.p.hold_days"
NOW = "            self.s(h, 52, 4, 0)\n            self.s(h, 60, 4, now)\n\n"
W = [  # what is misread, then pairs of text of model_b.py and text put in its place
    ("the term ends after equality, not at it", (TERM, "now - self.g(h, 60, 4) > self.p.hold_days")),
    ("the term runs from the request", (TERM, "now - self.g(h, 8, 4) >= self.p.hold_days")),
    ("the term counts days, not seconds", (TERM + " * 86_400", "now // 86_400 - self.g(h, 60, 4) // 86_400 >= self.p.hold_days")),
    ("the term is compared with the end of the last closed day", (TERM, "now // 86_400 * 86_400 - self.g(h, 60, 4) >= self.p.hold_days")),
    ("the term is always 7 days", (TERM, "now - self.g(h, 60, 4) >= 7")),
    ("one hold per account and step ends", (GATE, GATE + " self.__dict__.get('last') != (led, now) and"), (MARK, MARK + "            self.last = (led, now)\n")),
    ("one hold per step ends", (GATE, GATE + " self.__dict__.get('last') != now and"), (MARK, MARK + "            self.last = now\n")),
    ("the look stops at an account's first hold within its term", (GATE, GATE + " not (self.g(h, 48, 1) == OPEN and now - self.g(h, 60, 4) < self.p.hold_days * 86_400 and self.__dict__.update(stop=(led, now))) and self.__dict__.get('stop') != (led, now) and")),
    ("an approval without a request record expires", (GATE + " self.g(h, 48, 1) == OPEN", GATE + " any(self.slot(h)) and self.g(h, 48, 1) in (PENDING, OPEN)")),
    ("a declined approval expires", (GATE + " self.g(h, 48, 1) == OPEN", GATE + " self.g(h, 48, 1) in (OPEN, DECLINED)")),
    ("expiry at any step, not only one that closes a day", ("R >= 4 and closes_day and", "R >= 4 and")),
    ("nothing expires", ("R >= 4 and closes_day and", "False and")),
    ("expiry in version 3 too", ("R >= 4 and closes_day and", "R >= 3 and closes_day and")),
    ("expiry leaves settled_s", ("            self.s(h, 52, 4, 0)\n            self.s(h, 60, 4, now)\n\n", "            self.s(h, 52, 4, 0)\n\n")),
    ("expiry sets settled_s to the end of the term", ("            self.s(h, 52, 4, 0)\n            self.s(h, 60, 4, now)\n\n", "            self.s(h, 52, 4, 0)\n            self.add(h, 60, 4, self.p.hold_days * 86_400)\n\n")),
    ("expiry sets settled_s to midnight, not to the step's second", (NOW, "            self.s(h, 52, 4, 0)\n            self.s(h, 60, 4, now // 86_400 * 86_400)\n\n")),
    ("expiry sets AFTER_END", (NOW, NOW[:-1] + "            self.s(h, 50, 1, 4)\n\n")),
    ("the step's open_to_buy leaves out the release", (NOW, NOW[:-1] + "            self.late = {**self.__dict__.get('late', {}), led: self.__dict__.get('late', {}).get(led, 0) + self.g(h, 4, 4)}\n\n"),
     ("- self.g(led, 8, 8, True))\n", "- self.g(led, 8, 8, True) - self.__dict__.setdefault('late', {}).pop(led, 0))\n")),
    ("expiry counts as a purchase", (NOW, NOW[:-1] + "            self.add(led, 26, 2, 1)\n\n")),
    ("expiry does not release the hold on LEDGER", ("            self.add(led, 8, 8, -self.g(h, 52, 4))\n            self.s(h, 48, 1, EXPIRED)", "            self.s(h, 48, 1, EXPIRED)")),
    ("expiry leaves the hold in the slot", ("            self.s(h, 48, 1, EXPIRED)\n            self.s(h, 52, 4, 0)\n", "            self.s(h, 48, 1, EXPIRED)\n")),
    ("expiry comes before the posting", ("        self.post(h, led, now)\n", "        if (R >= 4 and closes_day and self.g(h, 48, 1) == OPEN and now - self.g(h, 60, 4) >= self.p.hold_days * 86_400):\n            self.add(led, 8, 8, -self.g(h, 52, 4)); self.s(h, 48, 1, EXPIRED); self.s(h, 52, 4, 0); self.s(h, 60, 4, now)\n        self.post(h, led, now)\n")),
    ("a clearing after the expiry makes the approval CLEARED", ("            self.s(h, 50, 1, 6 if clr > req else 4)", "            self.s(h, 48, 1, CLEARED); self.s(h, 50, 1, 6 if clr > req else 4)")),
    ("a clearing after the expiry is not posted", ("        if not (legs & 2 and posted == 0):", "        if not (legs & 2 and posted == 0) or state == EXPIRED:")),
    ("a clearing after the expiry carries no AFTER_END", ("6 if clr > req else 4", "2 if clr > req else 0")),
    ("a clearing after the expiry never carries OVER_CLEARED", ("6 if clr > req else 4", "4")),
    ("a clearing after the expiry leaves settled_s", ("            self.s(h, 50, 1, 6 if clr > req else 4)", "            self.s(h, 50, 1, 6 if clr > req else 4); return")),
    ("a clearing after the expiry is no purchase of the cycle's count", ("            self.s(h, 50, 1, 6 if clr > req else 4)", "            self.s(h, 50, 1, 6 if clr > req else 4); self.add(led, 26, 2, -1)")),
    ("a clearing after the expiry is posted up to the approved amount", ("        self.s(h, 56, 4, clr)\n", "        clr = min(clr, req) if state == EXPIRED else clr\n        self.s(h, 56, 4, clr)\n")),
    ("a clearing after the expiry sets NO_APPROVAL", ("6 if clr > req else 4", "7 if clr > req else 5")),
    ("a clearing after the expiry takes its amount off the holds", ("            self.s(h, 50, 1, 6 if clr > req else 4)", "            self.s(h, 50, 1, 6 if clr > req else 4); self.add(led, 8, 8, -req)")),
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
        shown = [s.split(":")[0] for s in sections() if not s.startswith("X2") and example(s, lambda d: new_b(d, mod))[1]]
        missed += not hit or not shown
        print(f"{len(hit):6} of {len(cases)}  {what}  (invariants, first {min(40, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(inv.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, "of", len(W), "misreadings exposed by a stream and by an example")
    return not missed


# -- the worked examples -------------------------------------------------------------------------------------------
MON = dict(Jan=1, Feb=2, Mar=3, Dec=12)
WHEN = r"\d+ [A-Z][a-z]{2}(?: \d{4})? \d\d:\d\d"
num = lambda s: int(s.replace(",", "").replace("−", "-").split()[0], 0)
LED = ("posted_balance", "confirmed_holds", "cycle_purchases", "cycle_purchase_count")


def field(m, h, kind, f):
    o, n, s = model_a.F[kind][f]
    return int.from_bytes(slot(m, h)[o:o + n], "little", signed=bool(s))


def resumed(m, fresh):
    """A new model that knows nothing but the table; the outputs are kept as files are."""
    t = table(m)
    if hasattr(fresh, "t"):
        fresh.t[:], fresh.ckpt = t, m.ckpt
    else:
        for h in range(fresh.slot_count):
            fresh.slot(h).b[:] = t[64 * h:64 * h + 64]
        fresh.epoch = m.epoch
    fresh.egress, fresh.dlq = m.egress, m.dlq
    return fresh


def example(sec, make):
    """Plays one example on one model. Returns the number of values compared and the list of mismatches."""
    err, count = [], 0

    def cmp(what, got, want):
        nonlocal count
        count += 1
        if got != want:
            err.append((what, "model", got, "example", want))
    rows = [[c.strip() for c in l.strip("|").split("|")] for l in sec.split("\n") if l.startswith("|") and "---" not in l]
    par = dict(A=2, START_DAY=21_184, DAYS=31, N=4, I=4, HOLD_DAYS=7, R=4)
    if sec.startswith("X2"):
        for r, h, out in rows[1:]:
            try:
                make({**par, "R": int(r), "HOLD_DAYS": num(h.replace(", handed over in `Params`", ""))})
                got = "accepted"
            except (model_a.Refused, model_b.Refused):
                got = "refused"
            cmp((r, h), got, out.split(";")[0])
        return count, err
    line = re.search(r"^Run: (.*)$", sec, re.M).group(1)
    for k, v in re.findall(r"`(R|START_DAY|DAYS|HOLD_DAYS) = ([\d,]+)`", line):
        par[k] = num(v)
    cyc = re.search(r"cycle day (\d+)", line)
    m, g = make(par), new_a(par)                            # g: times and slot kinds only

    def when(s):
        d, mo, y, h, mi = re.match(r"(\d+) (\w+)(?: (\d{4}))? (\d+):(\d+)", s).groups()
        for y in (int(y),) if y else (2028, 2029):
            t = (datetime.date(y, MON[mo], int(d)) - datetime.date(1970, 1, 1)).days * DAY_NS + (int(h) * 60 + int(mi)) * 60 * NS
            if g.OPEN_NS <= t <= g.END_NS:
                return t
    gap = re.search(r"No TICK after (.*?) and before (.*?)\.", line)
    gap = (when(gap.group(1)), when(gap.group(2))) if gap else (0, 0)
    late = re.search(r"The TICK of (.*?) is stamped 0\.9 seconds later", line)
    late = when(late.group(1)) if late else None
    only = re.search(r"The only TICKs are those of (.*?), each", line)
    only = {when(s) for s in re.findall(WHEN, only.group(1))} if only else None
    noon = re.search(r"The TICK of (.*?) has a CHECKPOINT after it", line)
    noon = when(noon.group(1)) if noon else None
    stop = re.search(r"The process ends after the CHECKPOINT of (.*?),", line)
    stop = when(stop.group(1)) if stop else None
    split = next(i for i, r in enumerate(rows) if r[0] == "After the TICK")
    t0 = g.OPEN_NS + 23 * 3600 * NS
    ev = [(t0, OPENACC(1, 50_000, int(cyc.group(1)) if cyc else 28, t0), "dropped")]
    for t, rec, out in rows[1:split]:
        t = when(t)
        app, x = re.search(r"slot (\d+), ([\d,]+)", rec).groups()
        app, x = int(app), num(x)
        if rec.startswith("`CLEARING"):
            r = bytearray(CLEAR(1, app, x, t))
            cat, byte = re.search(r"`category_code` (\d+)", rec), re.search(r"payload byte (\d+) set to (\d+)", rec)
            if cat:
                r[20] = int(cat.group(1))
            if byte:
                r[64 + int(byte.group(1))] = int(byte.group(2))
            ev.append((t, seal(r), out))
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
        if t in only if only else not gap[0] < t < gap[1]:
            m.push(TICK(t + (900_000_000 if t == late else 0)))
            if t % DAY_NS == 0 or t == noon:
                epoch += 1
                m.push(CHECKPOINT(epoch))
            if t == stop:
                m = resumed(m, make(par))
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


# -- vectors -------------------------------------------------------------------------------------------------------
def short(b):
    return bytes(b).rstrip(b"\0").hex()


def write(n):
    out, k = [], 0
    while len(out) < n:
        long = k % 10 == 4                                  # two cycles and a due day between them: late fees
        d, recs = streams.regular(k) if k % 10 == 9 else streams.hostile(k, None, 70 if long else 9 + k % 3 * 11, 3 + k % 2 * 3)
        name, k = ("regular " if k % 10 == 9 else "hostile ") + str(k), k + 1
        recs = recs[:400 if long else 140]                  # a longer stream costs size and shows little more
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
          "examples": examples,
          "write": lambda: write(*(arg or [240])), "vectors": vectors}[cmd]()
    sys.exit(not ok)
