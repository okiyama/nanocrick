"""Builds the streams of the worked examples."""
from cardrules import *
from cardrules.records import *
H = 3600 * 10 ** 9
def at(day, h=0, mi=0, s=0): return day * DAY_NS + (h * 3600 + mi * 60 + s) * 10 ** 9

def stream(p, opens, requests, payments, skip=(), extra=()):
    """opens: (a, ts, limit, cycle_day); requests: (a, n, day, amount);
    payments: (a, number, amount, ts, place) with place 'after' (after TICK and CHECKPOINT of its instant) or 'between';
    skip: (after, before) pairs of instants with no TICK strictly between."""
    r = []
    for a, ts, lim, cd in opens: r.append((ts, 2, account_open(p, a, ts, lim, cd)))
    t, end = p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS
    k = ep = 0
    while t <= end:
        if not any(x < t < y for x, y in skip):
            k += 1; r.append((t, 0, tick(t, k)))
            if t % DAY_NS == 0: ep += 1; r.append((t, 1, checkpoint(t, ep)))
        t += H
    for a, n, day, amt in requests:
        r += [(at(day, 9, 30), 2, auth_decide(p, a, n, at(day, 9, 30), amt)), (at(day, 9, 30), 2, auth_record(p, a, n, at(day, 9, 30), amt)),
              (at(day, 15, 15), 2, clearing(p, a, n, at(day, 15, 15), amt))]
    for a, num, amt, ts, place in payments: r.append((ts, .5 if place == 'between' else 2, payment(p, a, num, ts, amt)))
    r.sort(key=lambda x: x[:2])
    return [x[2] for x in r]

class Run:
    """Replays a stream once and answers `field(slot, name)` after a TICK or a PAYMENT."""
    def __init__(s, R, p, recs, mutate=()):
        s.p, s.R = p, R; m = s.m = Model(R, p, mutate); ck = Checker(); s.violations = []; s.checkpoints = 0
        s.ticks, s.pays, s.lines = {}, [], {}
        for r in recs:
            x = m.apply(r)
            if x == 'tick': s.ticks[int.from_bytes(r[8:16], 'little')] = bytes(m.table)
            elif x == 'checkpoint':
                s.checkpoints += 1
                if m.p.N <= 16: 
                    b = ck.check(m)
                    if b: s.violations.append((s.checkpoints, b))
            elif x == 'accepted' and r[20] == 5:
                s.pays.append((int.from_bytes(r[8:16], 'little'), int.from_bytes(r[68:70], 'little'), bytes(m.table)))
            elif isinstance(x, tuple): raise AssertionError(x)
        s.predicates = getattr(ck, 'count', 0)
    def fields(s, table, slot):
        t = s.m.table; s.m.table = bytearray(table)
        try: return s.m.slot(slot).fields()
        finally: s.m.table = t
