"""The two movers that the examples never reach, on short aimed streams."""
import sys, collections
D = sys.argv[1]; sys.argv = ['movers.py', D, '0']
import movers as v, endings as e
from random_rv import play
for cls, kinds in ((v.CreditToOffer, (e.pays,)), (v.TurnEarly, (e.pays, e.ends))):
    c = collections.Counter(); names = [set() for _ in range(4)]
    for f in kinds:
        for s in range(0, 60):
            p, recs = f(s); right = play(p, recs, judge=False)[1]
            m = play(p, recs, judge=False, M=cls)[1]
            if m == right: continue
            d, *four = v.judged(cls, p, recs, right); c['differs'] += 1
            for i, x in enumerate(four): c[i] += bool(x); names[i] |= x
            if c['differs'] >= 6: break
    print(cls.__name__, cls.__doc__, dict(c), [sorted(x) for x in names], flush=True)
