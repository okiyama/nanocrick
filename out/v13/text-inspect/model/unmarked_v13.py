#!/usr/bin/env python3
"""Streams of version 7's kind (random_v7.py, no mark) at R = 7 and at R = 13: tables after every TICK and CHECKPOINT, egress, dead letters; V11 and VP2 in
the old and the new form on every table; then the same two forms on tables with one approval made wrong.   unmarked_v13.py STREAMS SEED"""
import sys, random, collections
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
import random_v7 as r7
from cheap_v13 import cheap
stands = lambda q: max(0, q.request_amount - q.reversed_amount)
def old_v11(q): return not q.flags & 2 or q.state in (2, 4, 5) and q.response == 1 and not q.flags & 1 and q.posted > stands(q)
def new_v11(q): return not q.flags & 2 or q.state in (2, 4, 5, 6) and q.response == 1 and not q.flags & 1 and (q.posted > stands(q) or bool(q.legs & 64))
def old_vp2(q): return q.state != 5 or bool(q.legs & 1) and q.response == 1 and q.reversed_amount >= q.request_amount and q.flags == (6 if q.posted else 0)
def new_vp2(q): return q.state != 5 or bool(q.legs & 1) and q.response == 1 and q.reversed_amount > 0 and q.reversed_amount + q.posted >= q.request_amount and (q.posted > 0 or q.flags == 0) and (bool(q.legs & 64) or q.reversed_amount >= q.request_amount and (q.posted == 0 or q.flags == 6))
if __name__ == '__main__':
    n, seed = int(sys.argv[1]), int(sys.argv[2]); c = collections.Counter(); ex = {}
    for s in range(seed, seed + n):
        p, recs, _ = r7.make(s); p.ESTIMATE_DAYS, p.ESTIMATE_LIFE_DAYS = 30, 90; a, b = Model(7, p), Model(13, p); ck = Checker(); z = random.Random(s); c['streams'] += 1
        for r in recs:
            a.apply(r); o = b.apply(r)
            if r[22] in (TICK, CHECKPOINT):
                c['tables compared'] += 1
                if a.table != b.table: c['TABLES DIFFER'] += 1
            if o == 'checkpoint':
                for x in range(p.A):
                    for k in range(p.N):
                        q = b.approval(x, k)
                        if not q.legs and not q.response: continue
                        c['approvals judged'] += 1
                        if old_v11(q) != new_v11(q) or old_vp2(q) != new_vp2(q) or not old_v11(q) or not old_vp2(q): c['FORMS DIFFER ON A RIGHT TABLE'] += 1
        if a.egress != b.egress or a.dead != b.dead: c['OUTPUTS DIFFER'] += 1
        live = [(x, k) for x in range(p.A) for k in range(p.N) if b.approval(x, k).legs & 1 and b.approval(x, k).response == 1]
        for _ in range(min(40, 4 * len(live))):
            x, k = z.choice(live); q = b.approval(x, k); keep = bytes(b.table); w = z.randrange(4)
            if w == 0: q.state = z.choice((2, 4, 5))
            elif w == 1: q.flags = z.randrange(8)
            elif w == 2: q.state = 5; q.flags = 6 if q.posted else 0
            else: q.reversed_amount = max(0, q.reversed_amount - z.choice((1, 100)))
            if bytes(b.table) != keep:
                c['wrong approvals'] += 1
                for nm, f, g in (('V11', old_v11, new_v11), ('VP2', old_vp2, new_vp2)):
                    if f(q) and not g(q): c[nm + ' stricter now'] += 1
                    if not f(q) and g(q):
                        c[nm + ' named before and not now'] += 1; names = {v[0] for v in Checker().check(b)}; c[nm + (' ... another invariant of version 13 names it' if names else ' ... NOTHING NAMES IT')] += 1
                        if 'C2' in cheap(b): c[nm + ' ... named by C2'] += 1
                        if not names: ex.setdefault(nm, (s, q.fields()))
            b.table[:] = keep
    for k, v in sorted(c.items()): print(f'{k:60} {v}')
    print(ex)
