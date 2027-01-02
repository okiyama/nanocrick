"""Call 43, a cure tried for the case of twosteps.py and not built: a claim is judged again when it was opened on or after the day on which
the earliest payment of the account that has come back by now, in this step or an earlier one, was credited.  A copy of model A; model B
and the text have the condition as ruled (the payments that this step takes back).
python3 since43.py case            the two-step case on the copy
python3 since43.py without FIRST N [R [FEE]]   joined_payouts.without with the copy in place of model A, in pieces of 100"""
import sys
from rh import *
import cured
import joined_payouts as jp
SINCE = cured.make(('v, k0, since = led.cycles_closed, min(y.credited_cycle for y in back), min(y.credited_day for y in back)',
                    'v, k0, since = led.cycles_closed, min(y.credited_cycle for y in back), min(y.credited_day for _, y in self.places(a) if y.state == RETURNED)'))
if sys.argv[1] == 'case':
    base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000)]
    P1, P2 = pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000)
    mid = [claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',), verdict('28 Jan 10:10', 0, 15000), ('28 Jan 11:00',)]
    B1, B2 = bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')
    tail = [('29 Jan 11:00',), ('30 Jan 11:00',), ('2 Feb 12:00',), ('25 Feb 12:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    print('== the two payments come back in two steps, on the copy (model B beside it is the built one)')
    go(base + [P1, P2] + mid + [B1, B2] + tail, make=SINCE, R=15, F=1, D=1, DAYS=100, end='stop')
else:
    first, n = int(sys.argv[2]), int(sys.argv[3])
    R, fee = (int(sys.argv[4]) if len(sys.argv) > 4 else 15), (int(sys.argv[5]) if len(sys.argv) > 5 else 0)
    joined_a.Model = SINCE
    for f in range(first, first + n, 100):
        jp.without(min(100, first + n - f), f, R, fee)
        sys.stdout.flush()
