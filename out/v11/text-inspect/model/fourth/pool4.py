"""pool4.py PART OF: the author's `compare 100 4000` pool (440 streams) and 10 more of each overlap kind, my model against both of theirs, every third stream restarted at every barrier; counts by my own model."""
import sys, collections, itertools; from cmp_author import *
import cardrules
part, of = int(sys.argv[1]), int(sys.argv[2]); C = collections.Counter(); K = collections.Counter(); bad = []
def pool(): yield from itertools.chain((('P',) + x for x in dc.pool(100, 4000)), (('P',) + x for x in dc.chains(20, 4000)), (('P',) + x for x in dc.overlaps(5, 4000)), (('X',) + x for x in dc.overlaps(10, 7000)))
def lives(d, recs):
    m = mine(d)
    for r in recs:
        m.apply(r)
        if r[22] == 0xFF: m = cardrules.resume(m)
    return m
for n, (g, name, d, recs) in enumerate(pool()):
    if n % of != part: continue
    C[g + ' streams'] += 1; C[g + ' records'] += len(recs); r = run(d, recs)
    if r: bad.append((name, r[:4]))
    if d['R'] < 11: C[g + ' below 11'] += 1; continue
    m = mine(d)
    for x in recs: m.apply(x)
    D = [m.dispute(a, k) for a in range(d['A']) for k in range(d['D'])]; op = [s for s in D if 1 <= s.state <= 6]
    C[g + ' disputes opened'] += len(op); C[g + ' claimed again'] += sum(s.turn > 1 for s in D); C[g + ' beside'] += sum(s.beside > 0 for s in D)
    C[g + ' withdrawn with another day than the record names'] += sum(s.state == 6 and s.credited_on != s.verdict_s // 86400 - 1 for s in D); C[g + ' claims opened'] += len(op)
    if name[:2] == 'ov': K[name.split(', ', 1)[1]] += 1
    if n % 3 == 0:
        C[g + ' restarted'] += 1; w = lives(d, recs)
        if bytes(w.table) != bytes(m.table): bad.append((name, 'restart'))
print(dict(C)); print(dict(K)); print('bad', len(bad), bad[:6])
