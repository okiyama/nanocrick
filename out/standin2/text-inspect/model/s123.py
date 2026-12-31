#!/usr/bin/env python3
"""My plants on the author's own streams of S122 to S127 (complete_examples.py) with a CHECKPOINT behind every late answer and at the end, judged by the new lines.  s123.py TREE"""
import sys, plants2 as p2, second
from random_v17 import *
sys.path[:0] = [p2.AUTH, os.path.join(p2.AUTH, '../stand-in'), os.path.join(p2.AUTH, '../mid-year-rule'), os.path.join(p2.AUTH, '../approval-life')]
import complete_examples as ex
for key in (None, *p2.WHAT):
    if key and key[0] == 'A': continue
    p2.KEY = key; got = {}
    for name in ('S122', 'S123', 'S124', 'S125', 'S126', 'S127'):
        d, recs = ex.stream(ex.named(name)); p = Params(**{k: v for k, v in d.items() if k != 'R'}); q = []; n = 0
        for r in recs:
            if r[22] == CHECKPOINT: continue
            q.append(r)
            if r[22] == TICK or r[22] == 1 and U(r, 20, 2) in (3, 17): n += 1; q.append(checkpoint(U(r, 8, 8), n))
        a, bad = p2.run(p, q, p2.M2 if key else Model); b, _ = p2.run(p, q, Model)
        if a != b or bad: got[name] = sorted(bad) or 'differs, nothing reported'
    print(key or 'right model', got or 'nothing reported on any', flush=True)
