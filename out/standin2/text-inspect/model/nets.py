#!/usr/bin/env python3
"""My plants L1 to L14 against the nets the proof leaf names or could have: my random streams, the author's 100 vectors, standin-days, each of four of its ten
mutations at three targets, and standin-answers (a CHECKPOINT before and after each late answer).  Then the images of standin-answers with a 6 that becomes 12 and with a 12."""
import sys, json, collections, my_plants as mp
from cheap import *
import complete_world as w, random_v17
def same(make, d, recs, right):
    try: return c.state(c.played(make, d, recs)[0]) == right
    except c.STOPS: return False
only = sys.argv[1].split(',') if len(sys.argv) > 1 else None
nets = {}
z = []
for s in range(5000, 5060):
    p, recs, _ = random_v17.make(s); z.append(({k: getattr(p, k) for k in p.__dataclass_fields__} | {'R': 17}, recs))
nets['my random streams'] = z
made = w.generate(w.standin_days); base, par, _ = made
nets['standin-days'] = [(par, base)]
for k in (67, 68, 69, 74): nets['  with kind %d' % k] = [(par, w.mutated(w.standin_days, base, k, {71: 5, 72: 0}.get(k), q)[0]) for q in (40,)]
right = {k: [c.state(c.played(c.new_a, d, r)[0]) for d, r in v] for k, v in nets.items()}
L = [r for r in base if r[22] == 1 and r[20] == 17]; m = c.new_a(par); six = twelve = n = days = 0
for i, r in enumerate(base):
    got = m.push(r)
    if r[22] == 1 and r[20] == 17: n += 2; six += got == 'late yes'; twelve += got == 'late yes'
    if r[22] == 0xFF: n += 1; days += any(m.block(m.auth(a)) & 3 != 1 and m.block(m.auth(a)) for a in range(m.A))
print('late answers', len(L), 'images of standin-answers at most', n, 'with a 6 that becomes 12', six, 'with a 12 at least', twelve, 'verdict names', set(m.push(x) for x in L[:3]), flush=True)
for what, *pairs in mp.P:
    if only and what.split()[0] not in only: continue
    mod = c.plant(pairs); make = lambda d: c.new_b(d, mod)
    print(what, '|', ', '.join(f"{k.strip()} {sum(not same(make, d, r, y) for (d, r), y in zip(v, right[k]))}/{len(v)}" for k, v in nets.items()), flush=True)
