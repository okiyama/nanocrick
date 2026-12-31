#!/usr/bin/env python3
"""STANDIN-162 (VS11) read as it stands, with the recorded amounts of the barrier, and read with those of the step that ended the block.
Request at 09:00 approved by the network, its report at 09:10, no record leg; an answer in time at 12:00; midnight; the record leg at 01:00; a barrier."""
from cardrules import *; from cardrules.records import *
H = 3600 * 10 ** 9
p = Params(A=1, START_DAY=21184, DAYS=9, N=40, I=1, RUN_TAG=7, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5, STANDIN_DAY2_SUM=75000, STANDIN_DAY3_SUM=75000, STANDIN_DAY4_SUM=75000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
m = Model(17, p); T = m.START_NS; a = m.apply
for r in (account_open(p, 0, T - H, 50000, 1), tick(T), auth_decide(p, 0, 0, T + 9 * H, 20000, answer=9000), advice(p, 0, 0, T + 9 * H + 1, 20000), auth_decide(p, 0, 1, T + 12 * H, 1), auth_record(p, 0, 1, T + 12 * H, 1), tick(T + 24 * H)): a(r)
q = m.approval(0, 0); print('step at midnight: breaks', m.world.standin_breaks, 'recorded amount', q.request_amount, 'legs', q.legs, 'flags', q.flags)
for r in (auth_record(p, 0, 0, T + 9 * H, 20000, answer=9000), checkpoint(T + 25 * H, 1)): a(r)
print('barrier after the record leg: breaks', m.world.standin_breaks, 'recorded amount', q.request_amount)
print('VS11 with the amounts of the barrier wants', int((1, q.request_amount) != (1, 20000)), 'and with those of the step', int((1, 0) != (1, 20000)))
