"""Random record streams for rules version 4 (interest), from a seed. make(seed) -> dict, the same for the same seed.
Provisional: built on the draft's recommended option. Julian has not ruled.

A stream is {"params": {...}, "well_formed": bool, "records": [[kind, timestamp_ns, ...], ...]}:
  ["open", ts, account, limit, cycle_day, rate, byte65]
  ["decide" | "record" | "clear", ts, account, number, amount, issuer]
  ["pay", ts, account, payment_number, amount]
  ["tick", ts]   ["ckpt", ts, id]   ["eos", ts]
Payments are chosen while model B runs, so that they fall on, just below and just above the balance and the minimum,
on both sides of the due day. The amounts are then fixed in the stream; whoever replays it needs no model."""
import heapq, random
from model_b import Card, DAY_NS, OPEN, DECIDE, RECORD, CLEAR, PAY, TICK, CHECKPOINT, EOS, dom

SEC = 10**9
RATES = [0, 1, 999, 1500, 2399, 2499, 2999, 3650, 9973, 10_000]
MERCHANT, MCC = 77, 5411

def to_b(r):
    k, ts = r[0], r[1]
    if k == "open": return OPEN(ts, r[2], r[3], r[4], r[5], r[6])
    if k == "decide": return DECIDE(ts, r[2], r[3], r[4], r[5])
    if k == "record": return RECORD(ts, r[2], r[3], r[4], MERCHANT, MCC)
    if k == "clear": return CLEAR(ts, r[2], r[3], r[4])
    if k == "pay": return PAY(ts, r[2], r[3], r[4])
    if k == "tick": return TICK(ts)
    return CHECKPOINT(r[2], ts) if k == "ckpt" else EOS()

def card(p):
    return Card(R=p["R"], A=p["A"], START_DAY=p["START_DAY"], DAYS=p["DAYS"], N=p["N"], I=p["I"],
                fee_first=p["LATE_FEE_FIRST"], fee_repeat=p["LATE_FEE_REPEAT"], RUN_TAG=p["RUN_TAG"])

def tick_times(r, start, days, mode, period):
    grid = [start + i * period * SEC for i in range(days * 86400 // period + 1)]
    if mode == "regular": return grid
    out, i = [], 0
    while i < len(grid):                                  # stretches without a TICK, up to two cycles long
        out.append(grid[i])
        if r.random() < (.06 if period == 86400 else .06 * period / 86400):
            i += r.choice([2, 2, 3, 5, 12, 33, 64]) * 86400 // period
            if r.random() < .5 and i < len(grid):         # and the first one after it not at midnight
                out.append(grid[i] + r.choice([1, 3600, 40000]) * SEC)
        i += 1
    return sorted(set(t for t in out if t <= grid[-1]))

def make(seed, small=False):
    r = random.Random(seed)
    well = r.random() < .5
    R = 4 if r.random() < .93 else r.choice([1, 2, 3])
    A = r.choice([1, 2] if small else [1, 2, 3])
    days = r.randrange(33, 100) if small else r.randrange(33, 230)
    sd = r.choice([21_184, 21_184 + r.randrange(366), 21_458, 21_549 - r.randrange(60)])
    p = dict(A=A, START_DAY=sd, DAYS=days, N=r.choice([4, 8] if small else [6, 24]), I=r.choice([1, 4]), R=R, RUN_TAG=1 + seed,
             LATE_FEE_FIRST=r.choice([0, 3000, 3000, 65_535]), LATE_FEE_REPEAT=r.choice([0, 4100, 4100, 65_535]))
    start = sd * DAY_NS; end = start + days * DAY_NS
    period = 86400 if small and r.random() < .8 else r.choice([86400, 86400, 43200, 21600] + ([3600] if days < 70 else []))
    ticks = tick_times(r, start, days, "regular" if well else "gaps", period)
    m, recs = card(p), []
    def put(*rec): recs.append(list(rec)); m.push(to_b(rec))
    prof = []
    for a in range(A):
        cd = r.choice([1, 1, 2, 5, 6, 14, 27, 28, r.randrange(1, 29)])
        rate = 0 if R < 4 else r.choice(RATES)
        limit = r.choice([50_000, 1_000_000, 99_999_999])
        late = not well and r.random() < .25
        prof.append(dict(cd=cd, rate=rate, limit=limit, open_at=start + r.randrange(0, 40 * 86400) * SEC if late else start - 3600 * SEC,
                         opened=False, n=0, num=0, big=r.choice([300, 30_000, 600_000, 99_999_999]), buy=r.choice([.02, .06, .15]),
                         pay=r.choice(["full", "full", "short", "min", "random", "none", "mixed", "mixed", "late"]), pending=[], done=set()))
    def bad(ts):                                          # records that must be dead-lettered or change nothing
        a = r.randrange(A); q = prof[a]; k = r.randrange(9)
        if k == 0: put("open", ts, a, 1000, 3, r.choice([10_001, 65_535]), 0)
        elif k == 1: put("open", ts, a, 1000, 3, 0 if R < 4 else 2499, 1)
        elif k == 2: put("open", ts, a, 1000, r.choice([0, 29]), 0, 0)
        elif k == 3: put("open", ts, a, 77_000, 9, 0 if R < 4 else r.choice([1, 10_000]), 0)
        elif k == 4: put("pay", ts, a, r.choice([65_535, max(0, q["num"] - 1), q["num"]]), 5)
        elif k == 5: put("pay", ts, a, q["num"], r.choice([0, 100_000_000]))
        elif k == 6: put("clear", r.choice([start - DAY_NS - 1, end]), a, 0, 500, 1)
        elif k == 7: put("clear", ts, a, r.randrange(p["N"]), r.randrange(1, 50_000), 1 + a % p["I"])
        else: put("decide", ts, a, r.randrange(p["N"]), 100, 99)
    def amount(q, z, le):
        full, least = z["new_balance"] - le["cycle_payments"], z["minimum_due"] - le["cycle_payments"]
        how = q["pay"] if q["pay"] not in ("mixed", "late") else r.choice(["full", "short", "min", "random", "over", "none", "undermin"])
        return dict(full=full, short=full - 1, over=full + r.choice([1, 5000]), min=least, undermin=least - 1,
                    random=r.randrange(1, max(2, full + 1)), none=0)[how]
    ck, later = 0, []
    for a, q in enumerate(prof):                          # openings stand before the first TICK unless they come late
        if q["open_at"] < start: q["opened"] = True; put("open", q["open_at"], a, q["limit"], q["cd"], q["rate"], 0)
    for i, t in enumerate(ticks):
        put("tick", t)
        if not well and r.random() < .02: put("tick", r.choice([t, t - 1, start - 1, end + 1]))
        if t % DAY_NS == 0: ck += 1; put("ckpt", t, ck)
        nxt = ticks[i + 1] if i + 1 < len(ticks) else None
        if nxt is None: break
        span = (nxt - t) // SEC
        ev = []
        for a, q in enumerate(prof):
            for _ in range(max(1, span // 86400)):
                if q["n"] < p["N"] and r.random() < q["buy"] * min(1, span / 86400):
                    ts = t + r.choice([0, span - 1, r.randrange(span)]) * SEC
                    amt = min(r.randrange(1, q["big"] + 1), 99_999_999)
                    ev.append((ts, "buy", a, amt, r.choice([0, 0, r.randrange(1, 4 * 86400)])))
            le = m.ledger[a]; v = le["cycles_closed"]
            if v and R >= 2:
                z = m.stmt[a][v - 1]
                due_s = (z["due_day"] + 1) * DAY_NS
                if (a, v) not in q["done"] and nxt > due_s - 9 * DAY_NS:
                    q["done"].add((a, v))
                    w = due_s + r.choice([-9 * 86400, -40000, -1800, -1, -1] if q["pay"] != "late" and r.random() < .8 else [0, 1, 1800, 86399, 3 * 86400]) * SEC
                    x = amount(q, z, le)
                    if r.random() < .3 and x > 1: y = r.randrange(1, x); q["pending"] += [(w - r.randrange(3 * 86400) * SEC, y), (w, x - y)]
                    else: q["pending"].append((w, x))
            for w, x in list(q["pending"]):
                if w < nxt:
                    q["pending"].remove((w, x))
                    while x > 0: ev.append((max(w, t), "pay", a, min(x, 99_999_999), 0)); x -= 99_999_999
            if r.random() < .01 * span / 86400: ev.append((t + r.randrange(span) * SEC, "pay", a, r.randrange(1, q["big"] + 1), 0))
        for a, q in enumerate(prof):
            if not q["opened"] and q["open_at"] < nxt: q["opened"] = True; ev.append((max(q["open_at"], t), "open", a, 0, 0))
        ev += [e for e in later if e[0] < nxt]
        later = [e for e in later if e[0] >= nxt]
        heapq.heapify(ev)                                  # a clearing joins the same window when it falls in it
        while ev:
            ts, kind, a, x, delay = heapq.heappop(ev); q = prof[a]
            if kind == "open": put("open", ts, a, q["limit"], q["cd"], q["rate"], 0)
            elif kind == "pay":
                put("pay", ts, a, q["num"], x); q["num"] += 1
            elif kind == "clear": put("clear", ts, a, x, delay, 1 + a % p["I"])
            elif q["n"] < p["N"]:
                n = q["n"]; q["n"] += 1; own = 1 + a % p["I"]; seen = len(m.egress)
                if not well and r.random() < .1: put("clear", ts, a, n, x, own); continue     # posted without an approval
                put("decide", ts, a, n, x, own); put("record", ts, a, n, x, own)
                if len(m.egress) > seen:
                    y = x if well or r.random() < .9 else min(99_999_999, x + r.choice([-1, 1, 700]) or 1)
                    if not delay: put("clear", ts, a, n, y, own)
                    elif ts + delay * SEC < nxt: heapq.heappush(ev, (ts + delay * SEC, "clear", a, n, y))
                    elif ts + delay * SEC < end: later.append((ts + delay * SEC, "clear", a, n, y))
        if not well and r.random() < .05: bad(t + r.randrange(span) * SEC)
    if not well and r.random() < .3:                       # records after the last TICK: the barrier is not clean
        put("pay", end - 1, 0, prof[0]["num"], 123)
    put("ckpt", ticks[-1], ck + 1); put("eos", ticks[-1])
    return dict(seed=seed, params=p, well_formed=well, records=recs)
