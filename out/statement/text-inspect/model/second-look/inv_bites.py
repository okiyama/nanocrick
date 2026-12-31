import sys; sys.dont_write_bytecode = True
from stated_v22b import *; from inv22b import check; from collections import Counter
b = {n: b for n, _, b in examples(open(FILE).read())}; got = Counter(); quiet = []
for n in ('J1', 'J4', 'J12', 'J31', 'J57', 'J76'):
    p, ev, st = build(re.search(r'^Run: (.*)$', b[n], re.M)[1]); m, _ = play(p, ev, st); bad = Counter(); base = check(m, None, bad); assert not bad
    for j in (1, 2):
        g = m.page(0, j)
        for f in ('asked', 'entered_day', 'waived', 'corrected_day', 'months', 'fees_back', 'interest_back', 'counted', 'day_sum', 'late_sum', 'months_cost', 'payment_36'):
            v = getattr(g, f)
            if v == 0: continue
            setattr(g, f, v + 1); bad = Counter(); 
            try: check(m, base, bad)
            except Exception as e: bad['error'] += 1
            setattr(g, f, v); got['noticed' if bad else 'not noticed'] += 1; bad or quiet.append((n, j, f))
print(dict(got), quiet)
