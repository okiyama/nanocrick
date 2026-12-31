"""The author's streams without their claims and verdicts: version 11 beside version 8, my model, every slot after every record. free.py N"""
import cmp_author as ca, sys
from cardrules import *
n = k = bars = 0
for name, d, recs in ca.dc.pool(400, 7000):
    if n >= int(sys.argv[1]): break
    if d['R'] != 11 or d['D'] == 0: continue
    q0 = 1 + d['A'] * (2 + 0); m = ca.mine(d); old = ca.mine({**d, 'R': 8}); lo = m.p.dispute(0, 0); f = ca.dc.u
    plain = ca.dc.without(recs, lambda r: r[22] == 1 and f(r, 16, 4) >= lo); n += 1
    for r in plain:
        x, y = old.apply(r), m.apply(r)
        if r[22] == 0xFF: bars += 1; assert bytes(old.table[:64 * lo]) == bytes(m.table[:64 * lo]) and not any(m.table[64 * lo:]), name
        assert x == y, name
    assert [bytes(x) for x in old.egress] == [bytes(x) for x in m.egress] and [bytes(x) for x in old.dead] == [bytes(x) for x in m.dead], name
print(n, 'streams without claims,', bars, 'barriers: version 11 equals version 8')
