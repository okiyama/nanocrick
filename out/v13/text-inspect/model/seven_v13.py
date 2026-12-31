#!/usr/bin/env python3
"""Version 7's worked examples (without the two that switch the version) at R = 13, unmarked and with every request marked as an estimate:
which end otherwise, and in what.   Free credit is compared at every barrier, too."""
import sys, re
sys.dont_write_bytecode = True
import stated_v7 as s7
from cardrules import *
from cardrules.records import seal
def mark(b):
    if b[22] != 1 or b[20] not in (2, 3): return b
    b = bytearray(b); b[97] = 1; seal(b); return bytes(b)
def end(R, p, recs):
    m = Model(R, p); free = []
    for b in recs:
        if m.apply(b) == 'checkpoint': free.append(m.auth(0).open_to_buy)
    return m, free
other = []; cents = []; same7 = 0; total = 0; silent = 0
for name, title, body in s7.examples(open(s7.FILE).read()):
    run = re.search(r'^Run: (.*)$', body, re.M)
    if not run: print('no run line:', name); continue
    run = run[1]; R, p, cyc, lim = s7.params(run, body); p.ESTIMATE_DAYS, p.ESTIMATE_LIFE_DAYS = 30, 90
    if R != 7: print('not a run of version 7:', name, R); continue
    recs = [e[2] for e in s7.stream(p, run, body, cyc, lim)]; total += 1
    a, fa = end(7, p, recs); u, fu = end(13, p, recs); e, fe = end(13, p, [mark(b) for b in recs])
    same7 += a.table == u.table and a.egress == u.egress and a.dead == u.dead
    d = []
    for n in range(p.N):
        x, y = u.approval(0, n).fields(), e.approval(0, n).fields()
        d += [f'#{n} {k} {x[k]}->{y[k]}' for k in x if x[k] != y[k] and k != 'legs']
        if x['posted'] != y['posted']: cents.append(name)
        if x['legs'] | (64 if x['legs'] else 0) != y['legs'] and x['legs'] != y['legs']: d.append(f'#{n} legs {x["legs"]}->{y["legs"]}')
    if fu != fe: d.append(f'free credit differs at {sum(i != j for i, j in zip(fu, fe))} barriers')
    if d: other.append(name); print(name, '; '.join(d)[:230])
print(total, 'examples; unmarked at 13 equal to 7:', same7, '; end otherwise as estimates:', len(other), *other, '; posted cents differ in', cents or 'none')
