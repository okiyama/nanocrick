#!/usr/bin/env python3
"""versions12_20.py AUTHORDIR: PROOF-1505, -1506 and -1507 played by both of the author's models on the generator's own set `presented`."""
import sys
sys.path.insert(0, sys.argv[1])
import entry_check as c, entry_world as w
from entry_a import u, result, CLAIMED
LIMITS = dict(ENTRY_MAX_SWIPED=50_000, ENTRY_MAX_KEYED=20_000, ENTRY_MAX_ON_FILE=100_000, ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100)
base = {**w.fw.presented, **{k: v for k, v in w.tw.TOKENS.items()}}
def run(p, limits):
    recs, par, n = w.fw.generate(p)
    par = {k: v for k, v in par.items()}
    out = []
    for make in (c.new_a, c.new_b):
        two = [c.state(c.played(make, d, recs)[0]) for d in ({**par, 'R': 12}, {**par, 'R': 20, **limits})]
        out.append(two[0] == two[1])
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2]
    return len(recs), len(asks), sum(result(r) == CLAIMED for r in asks), out
print('1505 presented, limits 0   ', run(w.fw.presented, c.OFF), 'wanted equal')
print('1506 no claims, defaults   ', run({**w.fw.presented, 'swipe': 0, 'keyed': 0, 'on_file': 0, 'no_result': 0, 'forged_claim': 0, 'authentication': 1000}, LIMITS), 'wanted equal and no claimed request')
print('1507 presented, defaults   ', run(w.fw.presented, LIMITS), 'wanted different')
