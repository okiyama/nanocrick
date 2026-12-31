#!/usr/bin/env python3
"""Second look: the changed rule in two halves. Each case was worked by hand first; the wanted end values stand beside it: {number: (state, flags, request, hold, posted)}."""
import sys
sys.dont_write_bytecode = True
from eight_v13 import *
R = 'rev'; P = 'claim'
C = [
 ('H1', [('est', at(1, 9), 0, 30000), (R, at(32, 9), 0, 30000), ('ext', at(33, 9), 1, 30000, 0), (P, at(34, 9), 0, 30000, 0, 0)], 40, {0: (4, 0, 60000, 0, 30000), 1: (6, 0, 0, 0, 0)}),
 ('A1 late reversal takes back a claimed part too, then the full amount', [('est', at(1, 9), 0, 30000), (P, at(4, 9), 0, 10000, 0, 1), (R, at(32, 9), 0, 25000), ('ext', at(33, 9), 1, 40000, 0), (P, at(34, 9), 0, 30000, 1, 0)], 40, {0: (4, 0, 65000, 0, 40000), 1: (6, 0, 0, 0, 0)}),
 ('A2 two ended numbers, both reversed late, a third asked; then one more reversal', [('est', at(1, 9), 0, 30000), ('ext', at(33, 9), 1, 20000, 0), (R, at(65, 9), 0, 5000), (R, at(65, 10), 1, 20000), ('ext', at(66, 9), 2, 30000, 0), (R, at(67, 9), 0, 12000)], 70, {0: (4, 0, 12000, 0, 0), 1: (4, 0, 20000, 0, 0), 2: (1, 0, 23000, 23000, 0)}),
 ('B1 estimate: part in time, all taken back late: no flag; then 1 more late: both flags', [('est', at(1, 9), 0, 30000), (P, at(4, 9), 0, 10000, 0, 1), (R, at(32, 9), 0, 30000), (P, at(36, 9), 0, 1, 1, 0)], 40, {0: (4, 6, 10000, 0, 10001)}),
 ('B2 the same with a final request: flag 2 in a step that posts nothing', [('fin', at(1, 9), 0, 30000), (P, at(2, 9), 0, 10000, 0, 1), (R, at(10, 9), 0, 25000)], 20, {0: (4, 2, 30000, 0, 10000)}),
 ('B3 as B2, a request for the full amount in the window of the reversal: no flag', [('fin', at(1, 9), 0, 30000), (P, at(2, 9), 0, 10000, 0, 1), (R, at(10, 9), 0, 25000), ('ext', at(10, 10), 1, 40000, 0)], 20, {0: (4, 0, 35000, 0, 10000), 1: (1, 0, 30000, 30000, 0)}),
 ('B4 as B3, the request one window later: the flag is there and stays', [('fin', at(1, 9), 0, 30000), (P, at(2, 9), 0, 10000, 0, 1), (R, at(10, 9), 0, 25000), ('ext', at(11, 10), 1, 40000, 0)], 20, {0: (4, 2, 35000, 0, 10000), 1: (1, 0, 30000, 30000, 0)}),
 ('G1 no EXPIRED one: reversed above the approval in time, then a new request', [('est', at(1, 9), 0, 30000), (R, at(5, 9), 0, 40000), ('ext', at(6, 9), 1, 30000, 0)], 20, {0: (5, 0, 40000, 0, 0), 1: (1, 0, 20000, 20000, 0)}),
 ('G2 as G1, claimed part taken back too', [('est', at(1, 9), 0, 30000), (P, at(2, 9), 0, 10000, 0, 1), (R, at(5, 9), 0, 30000), ('ext', at(6, 9), 1, 30000, 0)], 20, {0: (2, 2, 40000, 0, 10000), 1: (1, 0, 20000, 20000, 0)}),
 ('G3 REVERSED in time, a higher total sent under the ended number, then a new request', [('est', at(1, 9), 0, 30000), (R, at(5, 9), 0, 30000), (R, at(6, 9), 0, 40000), ('ext', at(7, 9), 1, 30000, 0)], 20, {0: (5, 0, 40000, 0, 0), 1: (1, 0, 20000, 20000, 0)}),
 ('G4 CLEARED by a part and a reversal, the part taken back under the ended number, then a new request', [('est', at(1, 9), 0, 30000), (P, at(2, 9), 0, 10000, 0, 1), (R, at(3, 9), 0, 20000), (R, at(6, 9), 0, 30000), ('ext', at(7, 9), 1, 25000, 0), (P, at(8, 9), 0, 25000, 1, 0)], 20, {0: (2, 2, 55000, 0, 35000), 1: (6, 0, 0, 0, 0)}),
]
if __name__ == '__main__':
    n = 0
    for name, ev, days, want in C:
        m, log, bad, dead = run(ev, days=days, name=name, show='-v' in sys.argv); got = {i: tuple(getattr(m.approval(0, i), f) for f in ('state', 'flags', 'request_amount', 'hold', 'posted')) for i in want}
        ok = got == want and not bad; n += ok; print('OK ' if ok else 'BAD', name, '' if ok else (got, want, bad))
    print(n, 'of', len(C))
