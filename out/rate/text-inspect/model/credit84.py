"""Second look, finding 4: in how many of the author's streams a credit too small for both meets new debits of both balances, counted by my model.  credit84.py DIR"""
import sys, collections; D = sys.argv[1]
from cardrules import *
import theirs; rc = theirs.load(D); import rate_streams as rs
names = Params.__dataclass_fields__; C = collections.Counter()
class M(Model):
    def _two(m, a, l, o, t, S):
        ds, do = m.fresh; k = -(l.posted_balance - ds - do - o.offer_balance)
        if o.state == 1 and ds and do and 0 < k < ds + do: m.hit.add('last two' if t else 'ordinary')
        Model._two(m, a, l, o, t, S)
def go(tag, d, recs):
    if d.get('R') != 16 or not d.get('OFFERS'): C[tag, 'without an offer'] += 1; return
    m = M(RV, Params(**{k: v for k, v in d.items() if k in names})); m.hit = set(); C[tag, 'streams'] += 1
    for r in recs: m.apply(r)
    for h in m.hit: C[tag, h] += 1
    C[tag, 'with the case'] += bool(m.hit)
for s in range(700, 760): go('credit 700-759', *rs.credit(s))
print(dict(C), flush=True)
for f in (300, 345):
    for n, d, recs in rc.pool(45, f): go('pool', d, recs)
print(dict(C))
