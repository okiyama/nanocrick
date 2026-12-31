#!/usr/bin/env python3
"""planted_v5.py [AUTHOR_DIR]: the planted images of proof-design 9.6 before my invariants; with AUTHOR_DIR also my model over the stream of `limits`
that limit_world.py makes, whole, changed at some early barriers, and with every kind 47 to 53."""
import sys, struct
from cardrules import *
from cardrules.records import *
import stated_v5 as S
R = [('K2', 5, 13, None, 44, 1, 0, 'VL1'), ('Y1', 5, 40, None, 42, 3, 0, 'VL2'), ('Y1', 5, 41, None, 44, 5, 0, 'VL3'), ('Y1', 5, 41, 40, 42, 1, 0, 'VL4'),
     ('Y1', 5, 40, 39, 42, 1, 1, 'VL5'), ('Y1', 5, 40, None, 46, 1, 0, 'V13'), ('Y1', 4, 38, None, 42, 1, 0, 'V13')]
ex = S.parse(open(S.FILE).read())
for name, v, epoch, before, off, val, ingress, want in R:
    m = Model(v, ex[name].p); ck = Checker()
    for _, r, _ in S.stream(ex[name]):
        if m.apply(r) == 'checkpoint':
            if m.last_epoch == before: ck.check(m)
            if m.last_epoch == epoch: break
    was = m.table[64 + off]; clean = Checker().check(m); m.table[64 + off] = val; got = {x[0] if not isinstance(x, str) else x for x in ck.check(m)} - (set() if ingress else {'VL5'})
    print(name, epoch, 'byte', off, 'right', was, 'planted', val, 'reported', sorted(got), 'wanted', want, 'clean before' if not clean else clean, 'OK' if got == {want} else 'DIFFERS')
if len(sys.argv) > 1:
    sys.path[:0] = [sys.argv[1]]; import limit_world as W, limit_a as A, random_v5 as Q
    recs, par, _ = W.generate(W.limits); p = Params(par['A'], par['START_DAY'], par['DAYS'], par['N'], par['I'], par['RUN_TAG'], par['LATE_FEE_FIRST'], par['LATE_FEE_REPEAT'], par['HOLD_DAYS'])
    t0 = Q.play(p, recs, [(5, None)], check=True); a = A.Model(**par); [a.push(r) for r in recs]
    print('limits:', len(recs), 'records, equal to limit_a:', (bytes(a.table()), a.egress) == (bytes(t0[0].table), t0[0].egress), 'violations', sorted(t0[3]), 'responses', {c: sum(t0[0].approval(x, n).response == c for x in range(p.A) for n in range(p.N)) for c in range(1, 6)})
    for E in (1, 185, 200, 214, 215): x = Q.play(p, recs, [(4, E), (5, None)]); print('changed at', E, 'equal:', x[1] == t0[1] and Q.out(x[0]) == Q.out(t0[0]))
