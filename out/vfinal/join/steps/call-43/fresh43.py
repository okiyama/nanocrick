"""Fresh runs for call 43.  JOINED set; python3 fresh43.py KIND R FIRST N [FEE]
  pay      joined_payouts.one: both joined models, equal tables after every TICK, a stop and a start from the table, the invariants of
           joined_payouts.broken, and the lines of lines43.py (DV8, VR1, VR7, VC10) at every TICK.  Every wrong run is printed whole
  without  joined_payouts.without in pieces of 100 seeds, so that every wrong seed is printed"""
import collections
import os
import sys
sys.path.insert(0, os.environ['JOINED'])
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import joined_payouts as jp
import lines43

kind, R, first, n = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
fee = int(sys.argv[5]) if len(sys.argv) > 5 else 0
if kind == 'pay':
    plain, named = jp.broken, collections.Counter()

    def broken(m, day_ends):
        out = plain(m, day_ends) + lines43.check(m)
        named.update(set(out))
        return out
    jp.broken = broken
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        got = jp.one(seed, R, seen)
        if got:
            wrong.append(got)
            print('WRONG', got, flush=True)
    print('pay version %d seeds %d to %d: %d runs, %d wrong' % (R, first, first + n - 1, n, len(wrong)), [w[0] for w in wrong], dict(seen), dict(named), flush=True)
else:
    for f in range(first, first + n, 100):
        jp.without(min(100, first + n - f), f, R, fee)
        sys.stdout.flush()
