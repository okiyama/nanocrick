"""How often a credit meets new debits of both balances in one step: my streams, and the author's own pool."""
import sys, collections
D = sys.argv[1]
from random_rv import *
import endings as e, theirs
C = collections.Counter()
class Count(Model):
    def _two(m, a, l, o, t, S):
        ds, do = m.fresh; k = -(l.posted_balance - ds - do - o.offer_balance)
        if o.state == 1 and ds and do and k > 0: C[m.tag, 'in the last two cycles' if t else 'before', 'too small for both' if k < ds + do else 'covers both'] += 1
        Model._two(m, a, l, o, t, S)
def go(tag, p, recs):
    m = Count(RV, p); m.tag = tag; C[tag, 'streams'] += 1
    for r in recs: m.apply(r)
for s in range(420): go('pays', *e.pays(s))
for s in range(40): go('normal', *make(20000 + s)[:2]); go('late', *make(30000 + s, True)[:2])
print(dict(C), flush=True)
rc = theirs.load(D); names = Params.__dataclass_fields__
for first in (300, 345):
    for n, d, recs in rc.pool(45, first):
        if d.get('R') == 16 and d.get('OFFERS'): go('author', Params(**{k: v for k, v in d.items() if k in names}), recs)
print(dict(C))
