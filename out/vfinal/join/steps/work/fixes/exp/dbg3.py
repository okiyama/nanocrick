import sys
from back2 import *
s, a, b = map(int, sys.argv[1:4])
par, recs = ns['drawn'](s, 15)
full = M(**par)
for x in recs: full.push(x)
ys = [n for n, y in full.places(0) if y.state == RETURNED]
m, w = M(**par), M(**par)
for x in recs:
    t = int.from_bytes(x[8:16], 'little'); gone = x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in [m.M0 + n for n in ys]
    m.push(x); gone or w.push(x)
    d = (t - m.START_NS) / DAY_NS + 1
    if a <= d <= b:
        if x[22] != 0xFC: print('%.2f' % d, 'record', x[20], [int.from_bytes(x[i:i+4], 'little') for i in (16, 24, 28)], 'gone' if gone else '')
        else: print('%.2f' % d, [(z.ledger(0).posted_balance, z.ledger(0).interest_sum, z.ledger(0).grace, [(getattr(z.figure(0, q)[0], 'balance%d' % z.figure(0, q)[1]), getattr(z.figure(0, q)[0], 'purchases%d' % z.figure(0, q)[1])) for q in range(z.last - 2, z.last)]) for z in (m, w)])
