#!/usr/bin/env python3
"""The two planted rules that no example and no vector shows, over my random streams: on how many streams does any table or egress differ from the right
rules at the end or at a barrier, and does an invariant speak?  plants_random.py STREAMS SEED"""
import sys, collections
import plants_v12 as P, random_v12 as Z
from cardrules import Checker, Model
n, first = int(sys.argv[1]), int(sys.argv[2])
want = [q for q in P.P if q[0] in ('a refused token is not counted by the limit', 'months only of accounts that are open')]
makes = [(q[0], P.build(*q[1:]).Model) for q in want]
hit = collections.Counter(); inv = collections.defaultdict(collections.Counter)
for seed in range(first, first + n):
    p, recs, _ = Z.make(seed); right = Model(12, p); ms = [(k, M(12, p), Checker()) for k, M in makes]; off = set()
    for r in recs:
        o = right.apply(r)
        for k, m, ck in ms:
            m.apply(r)
            if o == 'checkpoint':
                if bytes(m.table) != bytes(right.table) or m.egress != right.egress: off.add(k)
                for y in ck.check(m): inv[k][y[0]] += 1
    for k in off: hit[k] += 1
print(n, 'streams'); [print(k, 'shows on', hit[k], 'invariants', dict(inv[k])) for k, _ in makes]
