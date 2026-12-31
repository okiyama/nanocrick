#!/usr/bin/env python3
"""The record of STANDIN-112 against my encoder; limit_next <= network_next at every record of N random streams (design 5.4: a late answer never says yes to a request the limit
refused as overtaken); the greatest excess over the limit of day 1 on one UTC day when the step at the end of a block is missing."""
import re, sys
from cardrules import *; from cardrules.records import *; import random_v17
t = open('/tmp/claude-1000/s/932045526554/scratchpad/si2insp.LHHx/clone/docs/intent/gym/card-year/rules/stand-in-complete-specs.md').read()
line = next(l for l in t.split('\n') if 'STANDIN-112**' in l); hexs = bytes.fromhex(''.join(re.search(r'record bytes `([0-9a-f ]+)`', line)[1].split())).ljust(128, b'\0')
kw = dict(LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=99999, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5, STANDIN_DAY2_SUM=75000, STANDIN_DAY3_SUM=75000, STANDIN_DAY4_SUM=75000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)
b = late_answer(Params(A=2, START_DAY=21184, DAYS=31, N=20, I=4, RUN_TAG=1, **kw), 0, 0, 1830331809 * 10 ** 9, 20000, seq=1010, merchant=77, mcc=5411, answer=9000)
print('STANDIN-112: bytes equal', bytes(b) == hexs, 'crc %08X' % crc(b), '0x%08X' % crc(b) in line)
n = bad = 0
for s in range(7000, 7000 + int(sys.argv[1])):
    p, recs, _ = random_v17.make(s); m = Model(17, p)
    for r in recs:
        m.apply(r)
        if r[22] == 1:
            for a in range(p.A): q = m.auth(a); n += 1; bad += q.limit_next > q.network_next
print('limit_next above network_next:', bad, 'of', n)
H = 3600 * 10 ** 9; best = 0
for miss in range(1, 6):                                  # the step at the end of UTC day `miss` is missing
    for first in (1, 50000):
        p = Params(A=1, START_DAY=21184, DAYS=12, N=99, I=1, RUN_TAG=1, **kw); m = Model(17, p); T = m.START_NS; k = 0; day = {}
        def ask(x, at):
            global k
            e = len(m.egress); m.apply(auth_decide(p, 0, k, at, x, answer=9000)); k += 1
            if len(m.egress) > e: day[(at - T) // (24 * H)] = day.get((at - T) // (24 * H), 0) + x; return True
        m.apply(tick(T)); ask(first, T + H)
        for d in range(1, 8):
            if d != miss: m.apply(tick(T + d * 24 * H))
            for part in (1, 12):
                if part == 12 and d == miss: m.apply(tick(T + d * 24 * H + 11 * H))
                if d < miss and miss != 5: continue
                for x in (75000, 74999, 50000, 49999, 25000, 24999, 1): ask(x, T + d * 24 * H + part * H)
        for d, x in day.items(): best = max(best, (x, d, miss, first))if best else (x, d, miss, first)
print('greatest sum on one UTC day', best, 'excess over 50,000:', best[0] - 50000)
