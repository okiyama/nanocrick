#!/usr/bin/env python3
"""marks.py WORKTREE SCRATCH: prints MARKS.txt, one row for each line that lines_by_lane_check.sh gives the lanes E6 and W6:
state | id | test that went red | plant that broke the line at version 6 | program | version-less line proved again.
PROVED: a plant that breaks this line turned a test red that cites it (or that the plant names for it). Everything else is OPEN."""
import glob, importlib.util, os, re, subprocess, sys
W, S = sys.argv[1:3]; H = os.path.dirname(os.path.abspath(__file__))
def load(n):
    s = importlib.util.spec_from_file_location(n, f'{H}/{n}.py'); m = importlib.util.module_from_spec(s); a, sys.argv = sys.argv, ['x', '--none']; s.loader.exec_module(m); sys.argv = a; return m
proved = {}
def add(p): 
    for l, h in p.items(): proved.setdefault(l, []).extend(h)
ns = {}; exec(open(f'{H}/plants.py').read().split('def edit(')[0], ns); P = ns['P']
cites = load('plants6').cites(W); by_test = {}
for (prog, t), ids in cites.items(): by_test.setdefault(t, set()).update(ids)
for d in ('plants', 'plants4', 'plants5', 'p7'):
    for f in [f'{S}/{d}/run.log'] + glob.glob(f'{S}/{d}/*.log'):
        if not os.path.exists(f): continue
        for part in re.split(r'(?m)^== ', open(f).read())[1:]:
            n = part.split()[0]
            if n not in P: continue
            for t in re.findall(r'^test (\S+) \.\.\. FAILED', part, re.M):
                for l in P[n][4].split():
                    k = ('RULES-' if re.match(r'STANDIN|WIRE|AUTH|LIMIT|STMT|LIFE|INV', l) else 'ENGINE-') + l
                    short = t.split('::')[-1]
                    if any(x and x in t for x in P[n][5].split('|')) or k in by_test.get(short, ()): proved.setdefault(k, []).append((n, short))
for n, outs in (('plants6', ('p6', 'p6b', 'p6c', 'p6d', 'p6e', 'p6f', 'p6g')), ('plants7', ('p8', 'p8b', 'p8c', 'p8d', 'p8e'))):
    m = load(n)
    for o in outs:
        if os.path.isdir(f'{S}/{o}'): add((m.six if n == 'plants7' else m).report(f'{S}/{o}', W)[1])
rows = {}
for lane in ('E6', 'W6'):
    kind = ''
    for l in subprocess.run(['bash', f'{H}/../lines_by_lane_check.sh', '--lane', lane], capture_output=True, text=True).stdout.splitlines():
        if re.match(r'\w6 ', l): kind = 'holds' if 'holds' in l else 'evidence' if 'owes' in l else 'again'
        m = re.match(r'  ((?:ENGINE|RULES)-[A-Z]+-\d+)', l)
        if m: rows[m[1]] = kind
# the new lines of version 6, which the list gives by section, and the RULES lines of stand-in that the pipeline's plants break
for l in proved: rows.setdefault(l, 'new')
where = {}
for (prog, t), ids in cites.items():
    for i in ids: where.setdefault(i, []).append(f'{prog} {t}')
n = {}
for l in sorted(rows):
    h = proved.get(l, []); state = 'PROVED' if h else 'OPEN'; n[state, rows[l]] = n.get((state, rows[l]), 0) + 1
    plant, test = h[0] if h else ('-', (where.get(l) or ['no test'])[0])
    print(f'{state:6} | NC-GYM-CARD-{l} | {test} | {plant} | pipeline | {"yes" if rows[l] == "again" else "no"} | {rows[l]}')
print('#', ', '.join(f'{k[1]} {k[0]} {v}' for k, v in sorted(n.items())), file=sys.stderr)
