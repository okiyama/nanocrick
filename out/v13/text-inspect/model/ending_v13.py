#!/usr/bin/env python3
"""Third look: the author's `ending` streams through my model, with invariants and against both author models; and the pair of design 7.7.  ending_v13.py DIR"""
import sys
sys.dont_write_bytecode = True
from random_v13 import *
import eight_v13 as e8, vectors_v13 as vv
D = sys.argv[1]; sys.path.insert(0, D); import kinds_streams as ks
bad = []
for s in range(50):
    par_, recs = ks.ending(s); p = vv.params(par_); recs = [bytes(r) for r in recs]; m, ctl, v = play(13, p, recs, check=True)
    if v: bad.append((s, sorted(v)))
    for name, c2, o in theirs(13, p, recs, D):
        if c2 != ctl or o != out(m): bad.append((s, name))
print('50 ending streams:', bad or 'no violation, equal to both author models')
at = e8.at
for h, mi in ((9, 30), (10, 30)):
    m, _, v, _ = e8.run([('fin', at(1, 9, 30), 0, 30000), ('claim', at(4, 12, 20), 0, 10000, 0, 1), ('rev', at(12, 9, 10), 0, 25000), ('ext', at(12, h, mi), 1, 40000, 0)], days=14, step=1, show=False)
    print(f'request at {h}:{mi}: flags', m.approval(0, 0).flags, 'request_amount', m.approval(0, 0).request_amount, 'held', m.ledger(0).confirmed_holds, v)
