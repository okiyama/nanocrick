"""Scores model.py against every example of approval-life-examples.md.   score.py EXAMPLES.md"""
import datetime, re, struct, sys
from model import *

MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()
H = 3600 * NS
num = lambda s: int(s.replace(",", "").replace("−", "-"), 0)


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def tables(body):
    out, cur = [], []
    for l in body.split("\n") + [""]:
        if l.startswith("|"):
            cur.append(cells(l))
        elif cur:
            out.append((cur[0], cur[2:]))
            cur = []
    return out


def score(name, body):
    runline = re.search(r"^Run: (.*)$", body, re.M).group(1)
    kw = dict(rules_version=int(re.search(r"`R = (\d)`", runline).group(1)))
    for pat, key in [(r"`START_DAY = ([\d,]+)`", "start_day"), (r"`DAYS = ([\d,]+)`", "days"),
                     (r"`HOLD_DAYS = ([\d,]+)`", "hold_days")]:
        m = re.search(pat, runline)
        if m:
            kw[key] = num(m.group(1))
    m = re.search(r"cycle day (\d+)", runline)
    cycle_day = int(m.group(1)) if m else 28
    p = Params(**kw)
    start, end = p.start_day * DAY_NS, (p.start_day + p.days) * DAY_NS

    def when(s):
        d, mon, hh, mm = re.match(r"(\d+) (\w{3}) (\d\d):(\d\d)", s).groups()
        for day in range(p.start_day, p.start_day + p.days + 1):
            x = date(day)
            if x.day == int(d) and MONTHS[x.month - 1] == mon:
                return day * DAY_NS + int(hh) * H + int(mm) * 60 * NS
        raise ValueError(s)

    gap = re.search(r"No TICK after (\d+ \w{3} \d\d:\d\d) and before (\d+ \w{3} \d\d:\d\d)", runline)
    card = Card(p)
    seq = [1000]

    def env(ts, dom_id, cat, status, val=0, payload=b""):
        seq[0] += 1
        return envelope(seq[0], ts, dom_id, cat, status, val, payload,
                        layout=0xA0 if status == 1 else 0)

    events, tabs = [], tables(body)
    for head, rows in tabs:
        if head[0] != "Record at":
            continue
        for at, rec, outcome in rows:
            ts = when(at)
            m = re.match(r"32 `CLEARING` records", rec)
            if m:
                for k in range(32):
                    events.append((ts + k * 60 * NS, "CLEARING", 7, 1000, k, 1, outcome))
                continue
            slot, amt = re.search(r"slot (\d+), ([\d,]*\d)", rec).groups()
            part = re.search(r"`part` (\d+)", rec)
            more = re.search(r"`more` (\d+)", rec)
            part, more = int(part.group(1)) if part else 0, int(more.group(1)) if more else 0
            for kind in re.findall(r"`([A-Z_]+)`", rec.split(":")[0]):
                events.append((ts, kind, int(slot), num(amt), part, more, outcome))
    events.sort(key=lambda e: e[0])

    bad = []

    def eq(what, got, want):
        if got != want:
            bad.append(f"{what}: model {got} example {want}")

    checks = {}
    for head, rows in tabs:
        if head[0] == "After the TICK":
            for r in rows:
                checks.setdefault(when(r[0]), []).append((head, r))
    card.push(env(start - H, 1, 1, 1, 50_000, bytes([cycle_day])))
    ck, i, seen = 0, 0, set()
    for T in range(start, end + 1, H):
        if gap and when(gap.group(1)) < T < when(gap.group(2)):
            continue
        # records before this TICK
        while i < len(events) and events[i][0] < T:
            feed(card, env, events[i], eq)
            i += 1
        card.push(env(T, 0, 0, 0xFC))
        if T % DAY_NS == 0:
            ck += 1
            card.push(envelope(ck, T, 0, 0, 0xFF, layout=0))
        for head, r in checks.get(T, []):
            seen.add((T, r[1]))
            row(card, head, r, eq)
    while i < len(events):
        feed(card, env, events[i], eq)
        i += 1
    eq("rows reached", len(seen), sum(len(v) for v in checks.values()))
    m = re.search(r"`statement\(0, 0\)`, slot 5: (.*)$", body, re.M)
    if m:
        at = dict(previous_balance=(0, 8), purchases=(8, 8), new_balance=(16, 8), closing_day=(24, 4),
                  cut_day=(28, 4), due_day=(32, 4), purchase_count=(36, 2), flags=(41, 1),
                  late_fee=(42, 2), minimum_due=(44, 4), payments=(48, 8))
        found = re.findall(r"`(\w+)` (−?[\d,]*\d)", m.group(1))
        assert len(found) == 11, found
        for f, v in found:
            eq(f"statement {f}", card.g(5, *at[f], True), num(v))
    m = re.search(r"`WORLD.recon_breaks` is (\d+)", body)
    if m:
        eq("recon_breaks", card.g(0, 28, 4), int(m.group(1)))
    return bad, sum(len(v) for v in checks.values())


def feed(card, env, e, eq):
    ts, kind, slot, amt, part, more, outcome = e
    cat = dict(AUTH_DECIDE=2, AUTH_RECORD=3, CLEARING=4, REVERSAL=6)[kind]
    pl = struct.pack("<IIIHH", 1, slot, 77, 5411, 1) + (bytes([part, more]) if cat == 4 else b"")
    ne, nd = len(card.egress), len(card.dlq)
    card.push(env(ts, 1 if cat == 2 else slot, cat, 1, amt, pl))
    dead = card.dlq[nd][46] if len(card.dlq) > nd else None
    if outcome.startswith("dead"):
        eq(f"{kind} dead reason", dead, int(outcome.split()[-1]))
        return
    eq(f"{kind} dead", dead, None)
    emitted = len(card.egress) > ne
    eq(f"{kind} emitted", emitted, cat == 2 and outcome.startswith("approved"))
    m = re.match(r"declined, code (\d)", outcome)
    if m and cat == 2:
        n = (slot - card.ap0) % card.p.n
        log = card.g(1, 16, 8)
        eq("decline code", log >> (4 * (n - card.g(1, 2, 2))) & 15, int(m.group(1)))


def row(card, head, r, eq):
    h = int(r[1])
    loc = dict(state=(h, 48, 1), response=(h, 49, 1), hold=(h, 52, 4), posted=(h, 56, 4),
               flags=(h, 50, 1), settled_s=(h, 60, 4), legs=(h, 0, 1), clearing_amount=(h, 16, 4),
               parts=(h, 24, 4), reversed_amount=(h, 28, 4), posted_balance=(3, 0, 8),
               confirmed_holds=(3, 8, 8), cycle_purchases=(3, 16, 8), cycle_purchase_count=(3, 26, 2),
               open_to_buy=(1, 8, 8))
    for col, v in zip(head[2:], r[2:]):
        col = col.strip("`")
        v = v.split()[0]
        eq(f"{r[0]} slot {h} {col}", card.g(*loc[col], True if loc[col][2] == 8 else False), num(v))


def params_example(body):
    bad, rows = [], tables(body)[0][1]
    for R, hold, n, outcome in rows:
        try:
            Card(Params(rules_version=int(R), hold_days=num(hold.split(",")[0] if "handed" in hold else hold),
                        n=num(n)))
            got = "accepted"
        except Refused:
            got = "refused"
        if not outcome.startswith(got):
            bad.append(f"X3 {R} {hold} {n}: model {got} example {outcome}")
    return bad, len(rows)


text = open(sys.argv[1]).read()
eqs, neq, total_rows = [], [], 0
for sec in re.split(r"^## ", text, flags=re.M)[1:]:
    name = sec.split(":")[0]
    bad, n = params_example(sec) if name == "X3" else score(name, sec)
    total_rows += n
    (neq if bad else eqs).append(name)
    for b in bad:
        print(name, b)
print(f"equal {len(eqs)}: {' '.join(eqs)}")
print(f"not equal {len(neq)}: {' '.join(neq)}")
print("table rows compared", total_rows)
