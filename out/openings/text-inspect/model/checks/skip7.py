"""Claim 4 of the author: at R = 7 a program that skips a close and every later one breaks no invariant. My model, my streams, my invariants."""
import sys; H = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, H + '/model'); sys.dont_write_bytecode = True
import random_v18 as rv; from cardrules import *; from cardrules.records import *
class Skip(Model):
    def _close(m, a, d, cut):
        if m.ledger(a).cycles_closed >= 1: return
        super()._close(a, d, cut)
n = d = bars = 0; bad = set()
for s in range(60):
    p, recs, _ = rv.make(9000 + s); m, r = Skip(7, p), Model(7, p); ck = Checker()
    for x in recs:
        o = m.apply(x); r.apply(x)
        if o == 'checkpoint': bars += 1; bad |= {(s, y[0]) for y in ck.check(m)}
    n += 1; d += bytes(m.table) != bytes(r.table)
print(n, 'streams,', d, 'with another last table,', bars, 'barriers, violations', sorted(bad)[:10])
