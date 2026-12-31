"""Each of the 82 misreadings against the example that its row of proof-design.md names: the planted model must give another result there."""
import re, sys, struct; from cmp_author import *
import disputes_b, disputes_examples as ex
W = {w[0]: w[1:] for w in dc.W}; t = open(AD + '/../../../../docs/intent/gym/card-year/proof/proof-design.md').read(); i = t.index('A credit is the amount alone'); t = t[t.rindex('\n\n', 0, i):]; rows = {}; tab = 0
for l in t.split('\n'):
    if l.startswith('|---'): tab += 1
    m = re.match(r'\| (.+?) \| (E\d+) \|$', l)
    if m: rows[m[1][0].lower() + m[1][1:]] = (m[2], tab)
    if l.startswith('### 19.8'): break
sec = {s.split(':')[0].replace('## ', ''): s for s in ex.sections()}; bad = []; n = 0
for what, pairs in W.items():
    if what not in rows: bad.append((what, 'no row')); continue
    e, _ = rows[what]; mod = dc.plant(pairs); ex.RUNS.clear(); n += 1
    try: shown = bool(ex.example(sec[e], lambda d: dc.new_b(d, mod))[1])
    except (OverflowError, ValueError, IndexError, AssertionError, struct.error): shown = True
    if not shown: bad.append((what, e))
print(len(W), 'misreadings', n, 'rows; the named example does not show it:', bad, '; rows in each table', {k: sum(v[1] == k for v in rows.values()) for k in {v[1] for v in rows.values()}}); 
import json; json.dump(rows, open('rows.json', 'w'))
