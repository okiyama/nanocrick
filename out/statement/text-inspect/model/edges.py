"""Which edges the examples touch, read from their tables with my model."""
import sys; sys.dont_write_bytecode = True
from stated_v22 import *
from collections import defaultdict
hit = defaultdict(list)
for name, title, body in examples(open(FILE).read()):
    r = re.search(r'^Run: (.*)$', body, re.M)
    if not r: continue
    p, ev, st = build('Run: ' + r[1]); m = Model(22, p)
    for t, k, _, x in ev:
        m.apply(x)
        for h in range(p.approval(0, 0), p.approval(0, 0) + p.N):
            if k == 1:
                q = m.slot(h)
                if q.state == 1 and q.posted and name not in hit['an open approval with a posted part']: hit['an open approval with a posted part'].append(name)
    cc = m.ledger(0).cycles_closed; z = [m.statement(0, c) for c in range(cc)]; g = [m.page(0, c) for c in range(cc)]
    close = {s.closing_day for s in z}; due = [s.due_day for s in z]
    if any(d in close for q in g for d in (q.waived_day, q.corrected_day, q.interest_day) if d): hit['a credit on a closing day'].append(name)
    if any(g[c].waived_day and c + 1 < cc and g[c].waived_day == due[c + 1] for c in range(cc)): hit['a waiver on the next due day'].append(name)
    if any(q.waived_day in due for q in g if q.waived_day): hit['a waiver on some due day'].append(name)
    if sum(1 for q in g if q.interest_back) >= 3: hit['interest given back by three places'].append(name)
    if sum(1 for q in g if q.interest_back) >= 2: hit['by two places'].append(name)
    if any(q.counted > max(0, z[c].new_balance) for c, q in enumerate(g)): hit['more counted than the balance'].append(name)
    if any(q.months > 1155 for q in g): hit['months'].append(name)
for k in ('an open approval with a posted part', 'a credit on a closing day', 'a waiver on the next due day', 'a waiver on some due day', 'interest given back by three places', 'by two places', 'more counted than the balance', 'months'): print(k, hit[k])
