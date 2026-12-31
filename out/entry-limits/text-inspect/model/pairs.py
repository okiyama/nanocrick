"""pairs.py: over the 1,092 orders, the error of the amount left under the text's mark rule and under the one that asks `posted`."""
from orders import *
c = collections.Counter(); w = collections.Counter(); ex = {}
def left(ev, mut):
    m = Model(20, P, mut)
    for r in records(ev): m.apply(r)
    q = m.approval(0, 0); return m.auth(0).card_left - (10000 - q.hold - q.posted)
for ev in streams():
    a, b = left(ev, ()), left(ev, ('mark unless posted',)); k = 'posted rule nearer' if abs(b) < abs(a) else 'text nearer' if abs(a) < abs(b) else 'equal'; c[k] += 1
    if a > 0 or b > 0: w['too much: text %d, posted %d' % (a, b)] += 1
    ex.setdefault((a, b), name(ev))
print(dict(c)); [print(v, k) for k, v in sorted(w.items())]; [print(k, v) for k, v in sorted(ex.items())]
