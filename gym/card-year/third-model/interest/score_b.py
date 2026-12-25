"""Scores model B against interest-examples.md: score_b.py EXAMPLES.md. The tables and LEDGER sentences are parsed from the file."""
import re, sys, datetime
from model_b import *

EX = sys.argv[1]
MON = dict(Jan=1, Feb=2, Mar=3, Apr=4, May=5, Jun=6, Jul=7, Aug=8, Sep=9, Oct=10, Nov=11, Dec=12)
num = lambda s: int(s.replace(",", "").replace("−", "-"))
H = 3600 * 10**9

def cases():
    text = open(EX).read()
    parts = re.split(r"\n\*\*(E\d+)[,.]", text)
    return {parts[i]: parts[i+1] for i in range(1, len(parts), 2)}

def build(body):
    head = body.split("\n\n| Statement")[0]
    rate = num(re.search(r"Rate ([\d,]+)", head)[1]); days = num(re.search(r"DAYS = ([\d,]+)", head)[1])
    m = re.search(r"START_DAY = ([\d,]+)", head); start = num(m[1]) if m else 21184
    first = date_of(start)
    def at(d, mon, hh, mm, ss=None):
        y = first.year + (1 if MON[mon] < first.month else 0)
        return ns(y, MON[mon], int(d), int(hh), int(mm), int(ss or 0))
    T = r"(\d+) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) (\d\d):(\d\d)(?::(\d\d))?"
    fees = (3000, 4100) if "late fees 3,000 and 4,100" in head else (0, 0)
    m = re.search(r"cycle day (\d+)", head); cd = int(m[1]) if m else 1
    m = re.search(r"opened " + T, head); opened = at(*m.groups()) if m else start * DAY_NS - H
    buys, pays = head.split("Purchases:")[1].split("Payments:")
    pays = re.split(r"No TICK", pays)[0]
    buys = [(num(x[0]), at(*x[1:])) for x in re.findall(r"([\d,]+) cleared " + T, buys)]
    pays = [(num(x[0]), at(*x[1:])) for x in re.findall(r"([\d,]+) at " + T, pays)]
    ticks = [start * DAY_NS + h * H for h in range(days * 24 + 1)]
    m = re.search(r"No TICK after " + T + " and before " + T, head)
    if m:
        lo, hi = at(*m.groups()[:5]), at(*m.groups()[5:])
        ticks = [t for t in ticks if not lo < t < hi]
        if hi not in ticks: ticks = sorted(ticks + [hi])      # a TICK at the named time, off the hour or not
    ev = [(opened, 1, 0, OPEN(opened, 0, 1_000_000, cd, rate))]
    k = 1
    for n, (x, t) in enumerate(sorted(buys, key=lambda b: b[1])):
        w = max(u for u in ticks if u <= t)
        ev += [(w, 1, k, DECIDE(w, 0, n, x)), (w, 1, k+1, RECORD(w, 0, n, x)), (t, 1, k+2, CLEAR(t, 0, n, x))]; k += 3
    for j, (x, t) in enumerate(sorted(pays, key=lambda b: b[1])):
        ev.append((t, 1, k, PAY(t, 0, j, x))); k += 1
    items = sorted(ev + [(t, 0, 0, TICK(t)) for t in ticks], key=lambda i: i[:3])
    card = dict(A=2, N=4, I=4, START_DAY=start, DAYS=days, fee_first=fees[0], fee_repeat=fees[1])
    return card, [i[3] for i in items], at, T

total = bad = 0
def eq(case, label, got, want):
    global total, bad
    total += 1
    if got != want:
        bad += 1; fails.setdefault(case, []).append((label, "model", got, "example", want))
fails = {}
CS = cases()
for name, body in CS.items():
    if "| Statement | `purchases`" not in body or name in ("E42",): continue
    card, recs, at, T = build(body)
    snaps = {}
    for mm in re.finditer(r"After the TICK at " + T + ", LEDGER: (.*)", body):
        snaps[at(*mm.groups()[:5])] = {f: num(v) for f, v in re.findall(r"`(\w+)` (−?[\d,]*\d)", mm[6])}
    c = Card(**card); seen = set()
    for r in recs:
        c.push(r)
        if r["k"] == "tick" and r["ts"] in snaps:
            seen.add(r["ts"])
            for f, v in snaps[r["ts"]].items(): eq(name, "LEDGER@%s.%s" % (date_of(r["ts"]//DAY_NS), f), c.ledger[0][f], v)
    eq(name, "snapshots reached", len(seen), len(snaps))
    eq(name, "no dead letters", len(c.dlq), 0)
    rows = [l for l in body.split("\n") if re.match(r"\| S\d", l)]
    eq(name, "statement count", c.ledger[0]["cycles_closed"], len(rows))
    cols = [x.strip(" `*") for x in re.search(r"\| Statement .*", body)[0].strip("|").split("|")]
    prev = 0
    for i, l in enumerate(rows):
        cells = [x.strip() for x in l.strip("|").split("|")]
        s = c.stmt[0][i]
        mm = re.search(r"closes (\d+) (\w+)(?:, cut (\d+) (\w+))?", cells[0])
        close = at(mm[1], mm[2], 0, 0) // DAY_NS
        cut = at(mm[3], mm[4], 0, 0) // DAY_NS if mm[3] else close + 1
        want = dict(closing_day=close, cut_day=cut, previous_balance=prev, status=1, cycle_index=i)
        for col, v in zip(cols[1:], cells[1:]):
            want[col] = num(v.split(" (")[0])
        for f, v in want.items():
            eq(name, "S%d.%s" % (i, f), interest_of(s["interest_sum"], c.auth[0]["rate"]) if f == "interest" else s[f], v)
        prev = want["new_balance"]
    if name == "E43": pass
    print(name, "ok" if name not in fails else "MISMATCH")

# E39 to E47
t = ns(2027, 12, 31, 23)
for rate, res, R, acc in ((10000, 0, 4, 1), (0, 0, 4, 1), (10001, 0, 4, 0), (65535, 0, 4, 0), (2499, 1, 4, 0), (1, 0, 3, 0)):
    c = Card(R=R).run([OPEN(t, 0, 50000, 1, rate, reserved=res)])
    eq("E39", (R, rate, res), (c.auth[0]["status"], len(c.dlq), c.auth[0]["rate"]), (acc, 1 - acc, rate if acc else 0))
c = Card().run([OPEN(t, 0, 50000, 1, 2499), OPEN(t, 0, 90000, 7, 1)])
eq("E40", "third", len(Card().run([OPEN(t, 0, 50000, 1, 2499), OPEN(t, 0, 90000, 7, 10001)]).dlq), 1)
eq("E40", "slot", (c.auth[0]["credit_limit"], c.auth[0]["cycle_day"], c.auth[0]["rate"], len(c.dlq)), (50000, 1, 2499, 0))
import struct, zlib
rec = bytearray(128)
struct.pack_into("<QQIHBBqQ", rec, 0, 1, 1830294000000000000, 1, 1, 1, 0xA0, 50000, 0); rec[44] = 1
struct.pack_into("<BBH", rec, 64, 1, 0, 2499)
crc = zlib.crc32(bytes(rec)); struct.pack_into("<I", rec, 40, crc)
printed = "".join(CS["E41"].split("```")[1].split("(")[0].split())
printed += "0" * (256 - len(printed))
eq("E41", "crc", "%08X" % crc, "FC5E43C7"); eq("E41", "bytes", rec.hex(), printed)
# E42: E1 with account 1 at 1999
card, recs, at, T = build(CS["E1"])
more = []
for r in recs:
    more.append(r)
    if r["k"] == "open": more.append(dict(r, a=1, rate=1999))
    elif r["k"] in ("decide", "record", "clear"): more.append(dict(r, a=1))
c = Card(**card).run(more)
s0, s1 = c.stmt[0][1], c.stmt[1][1]
eq("E42", "S1 account 0", (s0["interest_sum"], s0["new_balance"], s0["flags"]), (930000, 30930, 3))
eq("E42", "S1 account 1", (s1["interest_sum"], interest_of(930000, 1999), s1["new_balance"], s1["minimum_due"], s1["flags"], len(c.dlq)), (930000, 509, 30509, 2500, 3, 0))
# E43
card, recs, at, T = build(CS["E1"]); recs = [dict(r, amt=31000) if r["k"] == "open" else r for r in recs]
c = Card(**card); got = {}
for r in recs:
    if r["k"] == "tick" and r["ts"] > at(3, "Feb", 0, 0): break
    c.push(r)
    if r["k"] == "tick": got[r["ts"]] = c.auth[0]["open_to_buy"]
eq("E43", "otb", (got[at(1, "Feb", 23, 0)], got[at(2, "Feb", 0, 0)]), (1000, 70))
u = at(3, "Feb", 0, 30)
c.push(DECIDE(u, 0, 1, 71)); c.push(DECIDE(u, 0, 2, 70))
base = c.auth[0]["window_base"]
codes = [(c.auth[0]["decision_log"] >> 4 * (n - base)) & 15 for n in (1, 2)]
eq("E43", "codes", codes, [2, 1])
# E44
card, recs, at, T = build(CS["E19"])
x, y = Card(R=3, **card).run(recs), Card(R=4, **card).run(recs)
a, b = x.stmt[0][1], y.stmt[0][1]
eq("E44", "R3", (a["new_balance"], a["minimum_due"], a["flags"], a["interest_sum"]), (30000, 2500, 1, 0))
eq("E44", "R4", (b["new_balance"], b["minimum_due"], b["flags"], b["interest_sum"]), (30000, 2500, 3, 930000))
for l in (x.ledger + y.ledger): l["interest_sum"] = l["grace"] = 0
for row in (x.stmt + y.stmt):
    for s in row: s["interest_sum"] = 0; s["flags"] &= 1
eq("E44", "rest", (x.world, x.auth, x.ledger, x.stmt, x.appr, x.egress, x.dlq) == (y.world, y.auth, y.ledger, y.stmt, y.appr, y.egress, y.dlq), True)
for l in CS["E45"].split("\n"):
    m = re.match(r"\| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \|", l)
    if m:
        q, r, i, rem = map(num, m.groups()); eq("E45", (q, r), (q * r // 3650000, q * r % 3650000), (i, rem)); eq("E45", "fn", interest_of(q, r), i)
for l in CS["E46"].split("\n"):
    m = re.match(r"\| (−?[\d,]+) \| ([\d,]+) \| ([\d,]+) \| ([\d,]+) \|", l)
    if m:
        b_, f, i, d = map(num, m.groups()); eq("E46", (b_, f, i), minimum_due(4, b_, f, i), d)
card, recs, at, T = build(CS["E25"]); c = Card(**card).run(recs)
v = c.shown(0, 2); w = c.shown(0, 3)
eq("E47", "S2", (v["apr"], v["balance_subject"], v["total_interest"], v["interest_ytd"], v["pay_by"], v["no_grace_notice"]), ("36.50%", 1029988, 1029, 1979, None, True))
eq("E47", "S3", (w["total_interest"], w["interest_ytd"]), (1218, 1218))
def fee_ytd(i):
    y = date_of(c.stmt[0][i]["closing_day"]).year
    return sum(s["late_fee"] for s in c.stmt[0][:i+1] if date_of(s["closing_day"]).year == y)
eq("E25", "interest ytd", [c.shown(0, i)["interest_ytd"] for i in range(4)], [0, 950, 1979, 1218])
eq("E25", "fee ytd", [fee_ytd(i) for i in range(4)], [0, 2500, 6284, 4100])
# E51 to E53
from inv_b import check, grace_fell
for m in re.finditer(r"\| S(\d) of (E\d+) \| (\d) \| ([−\d,]+) \| ([\d,]+) \| (.*?) \|", CS["E51"]):
    card, recs, at, T = build(CS[m[2]]); c = Card(**card).run(recs); v = c.shown(0, int(m[1])); s = c.stmt[0][int(m[1])]
    eq("E51", m[0], (s["flags"], s["new_balance"], c.auth[0]["rate"]), (int(m[3]), num(m[4]), num(m[5])))
    d = re.search(r"\d{4}-\d\d-\d\d", m[6])
    eq("E51", m[0] + " says", (v["pay_by"], v["no_grace_notice"]), (d and d[0], m[6].startswith("no date")))
card, recs, at, T = build(CS["E48"]); c = Card(**card)
for r in recs:
    if r["ts"] > at(2, "Feb", 0, 0): break
    c.push(r)
eq("E52", "right", check(c), [])
s = c.stmt[0][1]; s["interest_sum"] = 926000; s["new_balance"] += 1; c.ledger[0]["posted_balance"] += 1; c.auth[0]["open_to_buy"] -= 1
eq("E52", "wrong", check(c), [("V30", 0, 0, 926000, 925000)]); eq("E52", "wrong, V30 left out", check(c, v30=False), [])
card, recs, at, T = build(CS["E53"]); c = Card(**card); old = None
for r in recs:
    if r["ts"] > at(27, "Jan", 0, 0): break
    c.push(r)
    if r["k"] == "tick" and r["ts"] == at(26, "Jan", 0, 0): old = [dict(x) for x in c.ledger]
eq("E53", "right", (check(c, v30=False), grace_fell(old, c.ledger)), ([], []))
c.ledger[0]["grace"] = 0; eq("E53", "grace 0", (check(c, v30=False), grace_fell(old, c.ledger)), ([], [0]))
names = sorted(CS, key=lambda s: int(s[1:]))
print("examples", len(names), "equal", len(names) - len(fails), "not equal", len(fails), "| values compared", total, "differing", bad)
for n, f in fails.items():
    print(n, f)
