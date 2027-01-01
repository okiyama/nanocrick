#!/usr/bin/env python3
"""specs_report.py REPO: ids of every specs file under docs/, base / version 4 / version 5: new on both, changed on both, markers."""
import re, subprocess, sys
REPO = sys.argv[1]; B, V4, V5 = '7c39fd22', 'a58113c7', 'cc6ee683'
L = re.compile(r'^- \[(.)\] \*\*(NC-[A-Z0-9-]+)\*\* — (.*)$', re.M)
def git(*a): return subprocess.run(['git', '-C', REPO, *a], capture_output=True, text=True).stdout
def all_ids(rev):
    out, twice = {}, []
    for f in git('ls-tree', '-r', '--name-only', rev, 'docs').split():
        if f.endswith('-specs.md'):
            for m in L.finditer(git('show', f'{rev}:{f}')):
                if m[2] in out: twice.append(m[2])
                out[m[2]] = (m[1], m[3], f)
    return out, twice
(b, d0), (o, d1), (t, d2) = all_ids(B), all_ids(V4), all_ids(V5)
print('ids', len(b), len(o), len(t), 'twice', d0, d1, d2)
print('new on both:', [i for i in o if i in t and i not in b])
print('gone:', [i for i in b if i not in o or i not in t])
print('text changed on both:', [i for i in b if o[i][1] != b[i][1] != t[i][1] and o[i][1] != t[i][1]])
card = lambda d: {i: v for i, v in d.items() if 'gym/card-year' in v[2]}
b, o, t = card(b), card(o), card(t)
print('open: v4', sum(v[0] == ' ' for v in o.values()), 'v5', sum(v[0] == ' ' for v in t.values()))
g = {}
for i in {**o, **t}:
    k = tuple(x[i][0] if i in x else '-' for x in (b, o, t)); g.setdefault(k, []).append(i)
for k, v in sorted(g.items()): print('base/v4/v5', k, len(v), '' if len(v) > 200 else ' '.join(x.replace('NC-GYM-CARD-', '') for x in v))
print('reworded on v4 alone:', [i.replace('NC-GYM-CARD-','') for i in b if o[i][1] != b[i][1]])
print('reworded on v5 alone:', [i.replace('NC-GYM-CARD-','') for i in b if t[i][1] != b[i][1]])
