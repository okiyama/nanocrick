"""Scores model.py against disputes-examples.md, parsing the G runs from the file."""
import re
import sys

from model import Model, World, at, day, resolve_by_for, record, control, TICK, CKPT, DAY_NS

PATH = sys.argv[1] if len(sys.argv) > 1 else \
    "/home/claude/nc/wt/sk-disputes/docs/intent/gym/card-year/rules/disputes-examples.md"
text = open(PATH).read()
MONTH = {m: i + 1 for i, m in enumerate("Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split())}
DATE = r"(\d{1,2}) (\w{3}) (\d{4})(?: (\d\d):(\d\d)(?::(\d\d))?)?"
HOUR = 3600 * 10**9


def when(m, default=(0, 0)):
    d, mon, y, h, mi, s = m
    h, mi = (int(h), int(mi)) if h else default
    return at(day(int(y), MONTH[mon], int(d)), h, mi, int(s or 0))


def num(s):
    return int(s.replace(",", "").replace("−", "-"))


results = {}
checks = 0


def score_run(name, body):
    global checks
    head = body.split("| Input")[0]
    par = dict(A=2, N=8, I=4, D=4, START_DAY=21184, DAYS=60)
    for key in ("START_DAY", "DAYS"):
        m = re.search(r"`%s = ([\d,]+)`" % key, head)
        if m:
            par[key] = num(m.group(1))
    base = Model(**par)
    m = re.search(r"`C = (\d+)`", head)
    if m:
        assert base.C == int(m.group(1)), (name, "C", base.C)
    gap = re.search(r"after the TICK at %s and before that at %s" % (DATE, DATE), head)
    gap = (when(gap.groups()[:6]), when(gap.groups()[6:])) if gap else None
    legs = []  # (ts, order, fn)
    order = 0
    table = body.split("| Input")[1].split("| After the TICK at")[0]
    for line in table.split("\n")[2:]:
        if not line.startswith("|"):
            continue
        kind, spec = [c.strip() for c in line.strip("|").split("|")]
        order += 1
        dm = re.search(DATE, spec)
        if kind.startswith("purchase"):
            n = int(re.search(r"request number (\d+)", kind).group(1))
            amt = num(re.match(r"[\d,]+?(?=, \d{1,2} \w{3})", spec).group(0))
            d = when(dm.groups()) // DAY_NS
            legs.append((at(d, 9, 30), order, lambda w, n=n, amt=amt, d=d: w.auth(at(d, 9, 30), n, amt)))
            legs.append((at(d, 15, 15), order, lambda w, n=n, amt=amt, d=d: w.clear(at(d, 15, 15), n, amt)))
        elif "DISPUTE_CLAIM" in kind:
            k = int(re.search(r"dispute\(0, (\d+)\)", kind).group(1))
            assert int(re.search(r"slot (\d+)", kind).group(1)) == base.dispute_id(0, k), (name, "slot")
            mm = re.match(r"request number (\d+), ([\d,]+), reason (\d),", spec)
            n, amt, reason = int(mm.group(1)), num(mm.group(2)), int(mm.group(3))
            t = when(dm.groups())
            legs.append((t, order, lambda w, t=t, k=k, n=n, amt=amt, r=reason: w.claim(t, k, n, amt, r)))
        elif "DISPUTE_VERDICT" in kind:
            k = int(re.search(r"dispute\(0, (\d+)\)", kind).group(1))
            assert int(re.search(r"slot (\d+)", kind).group(1)) == base.dispute_id(0, k), (name, "slot")
            mm = re.match(r"`(UPHELD|DENIED)`, ([\d,]+),", spec)
            v, amt = {"UPHELD": 1, "DENIED": 2}[mm.group(1)], num(mm.group(2))
            t = when(dm.groups())
            legs.append((t, order, lambda w, t=t, k=k, v=v, amt=amt: w.verdict(t, k, v, amt)))
        elif "PAYMENT" in kind:
            amt = num(re.match(r"[\d,]+?(?=, \d{1,2} \w{3})", spec).group(0))
            t = when(dm.groups())
            legs.append((t, order, ("pay", t, amt)))
        else:
            raise ValueError((name, kind))
    legs.sort(key=lambda x: (x[0], x[1]))
    opens = "no `ACCOUNT_OPEN`" not in head

    def build(upto):
        w = World(**par)
        if opens:
            w.open()
        number = 0
        i = 0
        t = w.m.START_NS
        while t <= upto:
            while i < len(legs) and legs[i][0] < t:
                f = legs[i][2]
                if isinstance(f, tuple):
                    ok = w.pay(f[1], number, f[2])
                    number += 1
                else:
                    ok = f(w)
                assert ok, (name, "leg rejected")
                i += 1
            if not (gap and gap[0] < t < gap[1]):
                w.tick(t)
                if t % DAY_NS == 0:
                    bad = w.m.check()
                    assert not bad, (name, "invariants", t // DAY_NS, bad)
            t += HOUR
        return w

    bad = []
    last = None
    rows = body.split("| After the TICK at")[1].split("| Statement |")[0].split("\n")[2:]
    for line in rows:
        if not line.startswith("|"):
            continue
        stamp, result = [c.strip() for c in line.strip("|").split("|")]
        w = build(when(re.match(DATE, stamp).groups()))
        last = (stamp, w)
        seen_d = []
        for seg in re.split(r"(?=`(?:dispute\(0, \d\)|ledger\(0\)|auth\(0\))`:)", result):
            mm = re.match(r"`(dispute\(0, (\d)\)|ledger\(0\)|auth\(0\))`: (.*)", seg)
            if not mm:
                continue
            listed = {k: num(v) for k, v in re.findall(r"`(\w+)` (−?[\d,]*\d)", mm.group(3))}
            if mm.group(1).startswith("dispute"):
                k = int(mm.group(2))
                seen_d.append(k)
                got = w.m.dispute(0, k)
                for f in ("opened_day", "resolve_by", "closed_cycle", "credited", "fee_credited"):
                    listed.setdefault(f, 0)
            else:
                got = w.m.ledger(0) if mm.group(1).startswith("ledger") else w.m.auth(0)
            for f, want in listed.items():
                checks += 1
                if getattr(got, f) != want:
                    bad.append(f"after {stamp}: {mm.group(1)}.{f} model {getattr(got, f)}, example {want}")
    stamp, w = last
    if "| Statement |" in body:
        cols = ["previous_balance", "purchases", "payments", "late_fee", "new_balance", "minimum_due", "flags",
                "cut_day", "due_day"]
        st = re.findall(r"^\| S(\d) \|(.*)\|$", body, re.M)
        if len(st) != w.m.cut_count(0):
            bad.append(f"statements: model cuts {w.m.cut_count(0)}, example lists {len(st)}")
        for c, rest in st:
            vals = [num(v.strip()) for v in rest.split("|")]
            for f, want in zip(cols, vals):
                checks += 1
                got = getattr(w.m.statement(0, int(c)), f)
                if got != want:
                    bad.append(f"after {stamp}: S{c}.{f} model {got}, example {want}")
    # prose under the tables
    m = w.m
    if name == "G6":
        x = m.dispute(0, 0)
        if (x.legs, x.verdict, x.verdict_amount) != (3, 2, 30000):
            bad.append("prose: legs/verdict")
    if name == "G12" and m.approval(0, 0).posted_cycle != 1:
        bad.append("prose: posted_cycle")
    if name == "G20":
        x = m.dispute(0, 0)
        if (x.approval_slot, x.reason, x.verdict) != (m.approval_id(0, 0), 1, 2):
            bad.append("prose: repeated legs")
    results[name] = bad
    return w


sections = re.split(r"^(?=###? |\*\*E\d|\*\*G3[56])", text, flags=re.M)
for s in sections:
    m = re.match(r"### (G\d+)\.", s)
    if m:
        try:
            score_run(m.group(1), s.split("\n## ")[0])
        except Exception as e:
            results[m.group(1)] = [f"SCORER/MODEL ERROR {e!r}"]

# E1, E2
bad = []
e1 = next(s for s in sections if s.startswith("**E1."))
for line in e1.split("\n"):
    c = [x.strip() for x in line.strip("|").split("|")]
    if len(c) == 5 and c[0].isdigit():
        cd, r = int(c[0]), num(c[1].split()[0])
        got = resolve_by_for(r, cd)
        checks += 1
        want = num(c[4].split()[0])
        nine = num(c[2].split()[0])
        if got != want or nine != r + 90 or min(nine, num(c[3].split()[0])) != want:
            bad.append(f"cycle_day {cd} r {r}: model {got}, example {want}")
        for cell in c[1:]:
            v, d = re.match(r"([\d,]+) \((.*)\)", cell).groups()
            y, mo, dd = map(int, d.split("-"))
            if day(y, mo, dd) != num(v):
                bad.append(f"date {cell}")
results["E1"] = bad
bad = []
e2 = next(s for s in sections if s.startswith("**E2."))
n2 = 0
for line in e2.split("\n"):
    c = [x.strip() for x in line.strip("|").split("|")]
    if len(c) == 2 and re.match(r"[\d,]+ \(", c[0]):
        n2 += 1
        checks += 1
        for cell in c:
            v, d = re.match(r"([\d,]+) \((.*)\)", cell).groups()
            y, mo, dd = map(int, d.split("-"))
            if day(y, mo, dd) != num(v):
                bad.append(f"date {cell}")
        if num(c[1].split()[0]) != num(c[0].split()[0]) + 60:
            bad.append(line)
results["E2"] = bad

# E3: dead letters
bad = []
par = dict(A=2, N=8, I=4, D=4, START_DAY=21184, DAYS=60)


def leg(domain=25, cat=6, value=30000, acct=1, appr=9, code=1, pad=0, r=4):
    m = Model(**dict(par, R=r))
    p = acct.to_bytes(4, "little") + appr.to_bytes(4, "little") + bytes([code])
    if pad:
        p = acct.to_bytes(4, "little") + pad.to_bytes(4, "little") + bytes([code])
    m.push(record(seq=1, ts=m.START_NS, domain=domain, cat=cat, value=value, payload=p))
    return (struct_reason(m.dlq[0]), m.dlq[0][45]) if m.dlq else None


def struct_reason(d):
    return int.from_bytes(d[46:48], "little")


assert Model(**par).slot_count == 33 and Model(**par).dispute_id(1, 0) == 29
v = dict(cat=7, appr=0)
e3 = [(leg(domain=9), (11, 0)), (leg(domain=33), (8, 255)), (leg(acct=2), (11, 0)), (leg(appr=17), (11, 0)),
      (leg(code=2), (11, 0)), (leg(value=0), (11, 0)), (leg(code=0, **v), (11, 0)), (leg(code=2, value=0, **v), (11, 0)),
      (leg(pad=9, **v), (11, 0)), (leg(domain=9, r=3), (11, 0))]
for i, (got, want) in enumerate(e3):
    checks += 1
    if got != want:
        bad.append(f"row {i + 1}: model {got}, example {want}")
assert leg() is None and leg(code=1, **v) is None
results["E3"] = bad

# G35, G36
for name, cat, extra in (("G35", 6, None), ("G36", 7, None)):
    s = next(s for s in sections if s.startswith("**" + name))
    want = bytes.fromhex("".join(s.split("```")[1].split()))
    ts = num(re.search(r"`timestamp_ns` ([\d,]+)", s).group(1))
    seq = int(re.search(r"`sequence_id` (\d+)", s).group(1))
    w = World(**par)
    n = 1 if cat == 6 else 1
    w.seq = seq - 1
    if cat == 6:
        w.claim(ts, 0, 0, 30000, 1)
        exp_ts = at(day(2028, 1, 10), 12)
    else:
        w.verdict(ts, 0, 1, 30000)
        exp_ts = at(day(2028, 1, 20), 12)
    got = w.log[-1]
    bad = []
    checks += 1
    if ts != exp_ts:
        bad.append(f"timestamp {ts} is not the time G1 names ({exp_ts})")
    if got != want:
        bad.append("bytes differ at " + str([i for i in range(128) if got[i] != want[i]]))
    crc = re.search(r"`record_crc32 = 0x(\w+)`", s).group(1)
    if int.from_bytes(want[40:44], "little") != int(crc, 16):
        bad.append("crc in prose differs from dump")
    results[name] = bad


def key(n):
    return (n[0], int(n[1:]))


for n in sorted(results, key=key):
    for b in results[n]:
        print(n, b)
eq = sum(not b for b in results.values())
print(f"examples equal {eq}, not equal {len(results) - eq}, of {len(results)}; values compared {checks}")
