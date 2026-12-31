#!/usr/bin/env python3
"""ENGINE-SETTLE-098 on one small stream: a final request, used up by a part that is not the last, and an extending request, all in the window in which the hold ends.
Then over the author's vectors: due_v13.py VECTORS"""
import sys, json
V_ = sys.argv[1]; sys.argv = ['x', '0', '0']; exec(open('visit_v13.py').read().split('for name, title, body in')[0])
import vectors_v13 as vv
class T(V):
    nxt = True; seen = frozenset()
    def apply(m, b):
        p = m.p
        if b[22] == 1 and U(b, 20, 2) in (3, 4, 8): m.seen = m.seen | {U(b, 16, 4)}
        if b[22] == TICK: m.noted = m.seen; m.base = [(m.auth(a).window_base, m.auth(a).window_next) for a in range(p.A)]; m.scan = m.nxt; m.still = False; before = m.steps
        o = M_.apply(m, b)
        if b[22] == TICK and m.steps != before: m.seen = frozenset(); m.nxt = m.still
        return o
class X: Params = Params; Model = T
at = e8.at
e8.run([('fin', at(1, 9), 0, 30000), ('claim', at(8, 22), 0, 30000, 0, 1), ('ext', at(8, 23), 1, 5000, 0)], days=12, mod=X, name='final, part of all of it, extending request, in the last window')
print(dict(c)); print(first); c.clear(); first.clear(); hit = []
for v in json.load(open(V_))['vectors']:
    if [x[0] for x in v.get('lives', [[v['params']['R']]])] != [13]: continue
    m = T(13, vv.params(v['params'])); m.name = v['name']; k = c['STILL DUE BY ANOTHER RULE THAN JOIN']
    for h in v['records']: m.apply(bytes.fromhex(h).ljust(128, b'\0'))
    if c['STILL DUE BY ANOTHER RULE THAN JOIN'] > k: hit.append(v['name'])
print(dict(c), len(hit), 'vectors', hit); print(first)
