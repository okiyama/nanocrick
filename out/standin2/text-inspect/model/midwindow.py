#!/usr/bin/env python3
"""The sixteen silent misreadings and my fourteen on short streams of standin-days with a CHECKPOINT directly before and after each late answer (standin-answers), clean and with
the kinds 66, 69, 70 on some targets, against X1 to X4.  Also how many of the images hold a 6 that becomes 12 and how many a 12."""
from cheap import *; import complete_world as w, my_plants as mp
def answers(recs):
    out, seq = [], 1
    def cp(r):
        nonlocal seq
        if out and out[-1][22] == 0xFF: return
        out.append(complete_a.CHECKPOINT(seq, u(r, 8, 8))); seq += 1
    for r in recs:
        if r[22] == 0xFF:
            if not (out and out[-1][22] == 0xFF): cp(r)
            continue
        late = r[22] == 1 and u(r, 20, 2) == 17
        if late: cp(out[-1])
        out.append(r)
        if late: cp(r)
    return out
p = {**w.standin_days, 'classes': ((1, 1500), (1, 2500)), 'end': w.day('2028-01-12'), 'N': 512, 'outage_permille': 60}; cases = []
for seed in (1, 2):
    try: recs, par, _ = w.generate({**p, 'seed': seed})
    except Exception as e: print('generate', repr(e)); raise
    base = recs
    for k in (None, 66, 70):
        r = base
        if k:
            for q in range(0, 6): r = w.mutated(p, r, k, None, q * 2)[0]
        cases.append((k, par, answers(r)))
print([(k, len(r)) for k, _, r in cases], flush=True)
six = twelve = images = 0
for k, d, recs in cases[::3]:
    m = c.new_a(d); L = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 17]; hold = set()
    for i, r in enumerate(recs):
        if i in L and m.push(r) == 'late yes': six += recs[i - 1][22] == 0xFF
        elif i not in L: m.push(r)
        if r[22] == 0xFF: images += 1; twelve += any(m.auth(a).decision_log >> 4 * j & 15 == 12 for a in range(d['A']) for j in range(16))
print('images', images, 'with a 6 that the next record turns into 12', six, 'with an entry 12', twelve, flush=True)
fp = collections.Counter(b for _, d, r in cases for b in cheap(d, r, c.new_a)); print('right model reported:', dict(fp) or 'nothing', flush=True)
right = [c.state(c.played(c.new_a, d, r)[0]) for _, d, r in cases]
for what, *pairs in [c.W[i] for i in SILENT] + mp.P:
    mod = c.plant(pairs); make = lambda d: c.new_b(d, mod); got = collections.Counter(); diff = 0
    for (k, d, r), y in zip(cases, right):
        try: s = c.state(c.played(make, d, r)[0]) != y
        except c.STOPS: got['stops'] += 1; continue
        if k is None: got['differs on a clean one'] += s
        diff += s
        for b in cheap(d, r, make): got[b] += 1
    print(what, '| end differs', diff, 'of', len(cases), '|', dict(got), flush=True)
