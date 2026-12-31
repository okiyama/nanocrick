"""E61, and own streams of hard.py without their claims and verdicts: version 11 beside version 8, every slot at every barrier."""
import sys, datetime; sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import hard
def pair(p, evs):
    a, b = Model(8, p), Model(11, p); n0 = 64 * p.dispute(0, 0); bars = 0
    for e in evs:
        x, y = a.apply(e), b.apply(e); assert x == y, (x, y)
        if e[48:49] == b'\xff' or y == 'checkpoint': bars += 1
        assert bytes(a.table[:n0]) == bytes(b.table[:n0]) and not any(b.table[n0:])
    return len(evs)
st = 21458; p = Params(A=2, START_DAY=st, DAYS=123, N=4, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8)
t = st * DAY_NS; q = t + (15 * 3600 + 900) * 10**9
ev = [account_open(p, 0, t, 99999999, 1, rate=3650), auth_decide(p, 0, 0, q, 30000), auth_record(p, 0, 0, q, 30000), part(p, 0, 0, q, 30000, 0, 0)]
for i in range(1, 124): ev += [tick((st + i) * DAY_NS), checkpoint((st + i) * DAY_NS, i)]
m = Model(11, p); [m.apply(e) for e in ev]
print('slots', p.slot_count - 2 * p.D if not callable(p.slot_count) else p.slot_count() - 2 * p.D, 'and', p.slot_count if not callable(p.slot_count) else p.slot_count())
print([(s.interest_sum, s.new_balance, s.minimum_due, s.late_fee) for s in (m.statement(0, c) for c in range(4))])
print('E61:', pair(p, ev), 'records, equal after each')
