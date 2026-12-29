#!/usr/bin/env python3
"""Phase 2: engine-design 3.2, 'At R = 3', transcribed, against the model."""
import random
from streams import *
W = (1 << 43) - 1
def engine(six, nxt, m, x):
    window, owed = six & W, six >> 43                       # taken apart
    if m >= nxt:
        s = m + 1 - nxt
        if s >= 6: owed = 31                                # bounded before the shift
        else:
            owed = (owed << s) & 31                         # up by s places, what leaves is gone; place s-1 gets 0
            owed |= (1 << (s - 1)) - 1 if s else 0          # every place below it gets 1
            owed &= ~(1 << (s - 1))
        window = (window + x) & W; nxt = m + 1
    else:
        k = nxt - 2 - m
        if 0 <= k <= 4 and owed >> k & 1: window = (window + x) & W; owed &= ~(1 << k)
    return window | owed << 43, nxt
def both(steps, p=Params(2, 21184, 60, 4, 4, 1, 3000, 4100)):
    m = Model(3, p); six = nxt = 0
    for num, x in steps:
        m._payment(0, num, x); six, nxt = engine(six, nxt, num, x)
        if (m.ledger(0).six(), m.ledger(0).payment_next) != (six, nxt): return num
    return None
if __name__ == '__main__':
    import itertools, stated
    n = bad = 0
    for seq in itertools.product(range(8), repeat=5): n += 1; bad += both([(q, 1 + i) for i, q in enumerate(seq)]) is not None
    rnd = random.Random(7)
    for _ in range(30000):
        base = rnd.choice((0, 0, 5, 65_520)); n += 1
        bad += both([(min(65_534, max(0, base + rnd.randrange(16))), rnd.choice((1, 99_999_999))) for _ in range(rnd.randrange(1, 14))]) is not None
    for name, rows in stated.cases.items(): n += 1; bad += both([(r[1], r[2]) for r in rows]) is not None
    print('engine formula against the model:', n, 'payment sequences,', bad, 'differ')
    s = 0; s, nx = engine(31 << 43 | W, 10, 10, 5); print('OPS-053: window wraps to', s & W, 'owed', s >> 43)
