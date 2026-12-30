#!/usr/bin/env python3
"""world_v7.py DIR: the author's generated set `parts` (parts_world.py of DIR) through my model: flags, invariants, W21/W22 by my own reading, the floor by my own counts,
and each mutation kind 54 to 68 on 8 targets: my table against model A's at every barrier, what W21/W22 say, WORLD-544 to 547."""
import sys, collections
sys.dont_write_bytecode = True; sys.path.insert(0, sys.argv[1]); sys.path.insert(1, sys.argv[1] + '/../mid-year-rule')
import parts_world as g, parts_check as pc
from cardrules import *
from cardrules.records import *
import random_v7 as rv
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
recs, par, count = g.generate(g.parts)
p = Params(*(par[k] for k in ('A', 'START_DAY', 'DAYS', 'N', 'I', 'RUN_TAG', 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT', 'HOLD_DAYS')))
def w2122(recs):
    req = {}; parts = collections.defaultdict(list); rev = collections.defaultdict(int); bad = collections.Counter()
    for r in recs:
        if r[22] != 1: continue
        k, h, x = U(r, 20, 2), U(r, 68, 4), int.from_bytes(r[24:32], 'little', signed=True)
        if k == 2 and h not in req: req[h] = (x, U(r, 8, 8), r[64:128])
        if k == 4:
            q = req.get(h); pp = r[64:80] + bytes(2) + r[82:128]; prev = parts[h]
            if not q or q[1] >= U(r, 8, 8) or pp != q[2] or r[80] != len(prev) or any(m == 0 for _, m in prev) or x > q[0] - sum(a for a, _ in prev) - rev[h]: bad['W21'] += 1
            prev.append((x, r[81]))
        if k == 8:
            q = req.get(h)
            if not q or r[64:128] != q[2] or x <= rev[h] or x > q[0] - sum(a for a, _ in parts[h]): bad['W22'] += 1
            rev[h] = max(rev[h], x)
    return bad
m = Model(7, p); ck = Checker(); bad = set(); a = pc.new_a(par); steps = collections.Counter(); prev = {}; bars = 0; tables = []
for r in recs:
    o = m.apply(r); a.push(r)
    if o == 'checkpoint':
        bars += 1; bad |= {x[0] for x in ck.check(m)}; tables.append(bytes(m.table)); assert bytes(m.table) == bytes(pc.table(a)), 'differs from model A'
aps = [(x, m.approval(x, n)) for x in range(p.A) for n in range(p.N)]
print('records', len(recs), 'barriers', bars, 'violations', sorted(bad), 'dead', len(m.dead), 'flagged', sum(q.flags != 0 for _, q in aps), dict(w2122(recs)))
print('states', collections.Counter(q.state for _, q in aps if q.legs), 'six parts', sum(q.parts == 63 for _, q in aps), 'expired with something posted', sum(q.state == 4 and q.posted > 0 for _, q in aps),
      'reversed', sum(q.state == 5 for _, q in aps), 'final with a reversal', sum(q.state == 2 and q.legs & 8 and q.reversed_amount > 0 for _, q in aps))
per = collections.defaultdict(list)
for t, b, o, d in m.posts: per[o].append(t)
print('approvals posted by two steps or more', sum(len(v) > 1 for v in per.values()), 'of', len(per), 'posted')
for kind in range(int(sys.argv[2]) if len(sys.argv) > 2 else 54, int(sys.argv[3]) if len(sys.argv) > 3 else 69):
    n = 0; c = collections.Counter()
    for i in range(777, len(recs), 23):
        if recs[i][22] != 1: continue
        out = g.mutated(recs, par, kind, i)
        if out is None: continue
        x = Model(7, p); y = pc.new_a(par); T = []
        for r in out:
            x.apply(r); y.push(r)
            if r[22] == CHECKPOINT: T.append(bytes(x.table)); c['differs from A'] += T[-1] != bytes(pc.table(y))
        q = x.slot(U(recs[i], 68, 4)); c['dead'] += len(x.dead); c['every table as the base'] += T == tables; c['approval as the base at the end'] += q.raw() == m.slot(U(recs[i], 68, 4)).raw(); c['bit 4'] += bool(q.legs & 16); c['AFTER_END'] += bool(q.flags & 4); c['reasons'] += sum(r[46] == 11 for r in x.dead)
        for w in w2122(out): c[w] += 1
        n += 1
        if n == 8: break
    print('kind', kind, n, dict(c), flush=True)
