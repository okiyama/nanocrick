#!/usr/bin/env python3
"""marks.py WORKTREE PLANTS-OUT: prints MARKS.txt: each line of the lane, the tests that cite it, the plants and the test each turned red."""
import glob, re, sys, importlib.util, io, contextlib
W, O = sys.argv[1:3]
T = {}
for f in glob.glob(W+'/gym/card-year/tests/**/*.rs', recursive=True)+glob.glob(W+'/gym/card-year/src/**/*test*.rs', recursive=True):
    if '/proof' in f or '/world' in f: continue
    ids = []
    for l in open(f):
        l = l.strip()
        if l.startswith('// @spec'): ids += re.findall(r'NC-GYM-CARD-[A-Z]+-([A-Z]+-\d+)', l)
        m = re.match(r'(?:pub )?fn (\w+)', l) or re.match(r'(s\d+_\w+), "S\d+"', l)
        if m:
            for i in ids: T.setdefault(i, []).append(f.split('card-year/')[1]+' '+m[1])
            ids = []
log = open(O+'/run.log').read(); red = {}
for part in log.split('== ')[1:]:
    head, _, body = part.partition('\n')
    red.setdefault(head.split()[0], []).extend(re.findall(r'^test (\S+) \.\.\. FAILED', body, re.M))
src = open(__file__.replace('marks.py', 'plants.py')).read().split('def edit(')[0]
ns = {}; exec(src, ns); P = ns['P']
R = lambda p, a, b: [f'{p}-{n:03}' for n in range(a, b+1)]
for i in R('OPS', 79, 99)+R('TICK', 39, 45)+R('SETTLE', 89, 92)+R('RUN', 228, 234):
    ps = [n for n, v in P.items() if i in v[4].split()]
    hit = [f'{n} -> {red[n][0]}' for n in ps if red.get(n)]
    silent = [n for n in ps if n in red and not red[n]]
    state = 'PROVED' if hit and T.get(i) else 'OPEN'
    print(f'{state:6} NC-GYM-CARD-ENGINE-{i} | {"; ".join(T.get(i, ["no test"])[:3])} | {"; ".join(hit) or "no plant red"}' + (f' | silent: {", ".join(silent)}' if silent else ''))
