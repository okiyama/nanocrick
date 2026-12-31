#!/usr/bin/env python3
"""The author's vectors.json through my model: vectors_v13.py FILE"""
import sys, json, collections
sys.dont_write_bytecode = True
from cardrules import *
from vectors_v4 import diff
def params(q): return Params(q['A'], q['START_DAY'], q['DAYS'], q['N'], q['I'], q['RUN_TAG'], q['LATE_FEE_FIRST'], q['LATE_FEE_REPEAT'], q['HOLD_DAYS'], q.get('ESTIMATE_DAYS') or 30, q.get('ESTIMATE_LIFE_DAYS') or 90)
def run(v):
    p = params(v['params']); lives = [list(x) for x in v.get('lives', [[v['params']['R'], None]])]
    m = Model(lives[0][0], p); ck = Checker(); bad = set(); cuts = 0
    for h in v['records']:
        if m.apply(bytes.fromhex(h).ljust(128, b'\0')) == 'checkpoint':
            cuts += 1; bad |= {x[0] for x in ck.check(m)}
            if len(lives) > 1 and cuts == lives[0][1]: lives.pop(0); m.R = lives[0][0]; cuts = 0
    return m, bad
if __name__ == '__main__':
    V = json.load(open(sys.argv[1]))['vectors']; same = rec = 0; viol = collections.Counter()
    for v in V:
        m, b = run(v); viol.update(b); d = diff(v, m); rec += len(v['records']); same += not d
        if d: print(v['name'], d[:6])
    print(f'{same} of {len(V)} vectors agree, {rec} records, invariants violated: {dict(viol) or "none"}')
