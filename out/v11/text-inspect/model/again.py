"""again.py N FIRST: streams where a dispute is denied or withdrawn and the same money is claimed again and upheld in full. The account is compared
with the year without the purchase (version 8), from the credit to the last day: as the text says, and with fix.py."""
import sys; sys.dont_write_bytecode = True
import collections
from hard import *
import cardrules.v11 as v
saved = {k: v.Book.__dict__[k] for k in ('held', 'T', 'n')}; import fix; fixed = {k: v.Book.__dict__[k] for k in saved}
def use(f):
    for k, x in f.items(): setattr(v.Book, k, x)
N, F = int(sys.argv[1]), int(sys.argv[2]); C = collections.Counter(); ex = []; left = []; worse = []
for seed in range(F, F + N):
    use(saved); p, ev, ticks, items, claims = build(seed)
    if not any(c[1] == 'again' for c in claims): continue
    m, out = play(p, ev, ticks); w = twin(p, ev, ticks, items, m)
    ks = [k for k in range(p.D) if m.dispute(0, k).marks & 4 and m.dispute(0, k).state in (2, 5)]
    if not w or not ks: continue
    C['streams'] += 1; tw = play(p, w[1], ticks, 8)[1]; use(fixed); m2, o2 = play(p, ev, ticks); e = ticks[-1]
    w2 = twin(p, ev, ticks, items, m2); a, b, c = out[e][0], o2[e][0], tw[e][0]
    C['text = twin' if a == c else 'text below twin' if a < c else 'text above'] += 1; C['fix = twin' if b == c else 'fix below twin' if b < c else 'fix above'] += 1
    if a != b: ex.append((c - a, c - b, seed))
    if b > c: worse.append((seed, b - c))
    if b < c: left.append((c - b, seed))
print(dict(C)); print('changed by the fix: (below twin before, after, seed)', len(ex), sorted(ex)[::-1][:15]); print('fix above', worse[:10]); print('still below', len(left), sorted(left)[::-1][:12])
