#!/usr/bin/env python3
"""New requirement ids of cc/standin2-text that another text branch has given to a line of its own."""
import subprocess, re, collections
R = '/home/julian/Projects/nanocrick'; g = lambda *a: subprocess.run(['git', '-C', R, *a], capture_output=True, text=True).stdout
D = 'docs/intent/gym/card-year'; F = ['rules/rules-specs.md', 'rules/stand-in-specs.md', 'rules/stand-in-complete-specs.md', 'engine/engine-specs.md', 'world/world-specs.md', 'proof/proof-specs.md']
def ids(b, fs): return set(re.findall(r'^- \[.\] \*\*NC-GYM-CARD-([A-Z-]+\d+)\*\*', '\n'.join(g('show', f'{b}:{f}') for f in fs), re.M))
base, mine = (ids(b, [f'{D}/{f}' for f in F]) for b in ('792f11d5', 'f0e62f16')); new = mine - base
def span(s):
    d = collections.defaultdict(list)
    for x in s: a, n = x.rsplit('-', 1); d[a].append(int(n))
    return ', '.join(f'{a} {min(n)}..{max(n)} ({len(n)})' for a, n in sorted(d.items()))
for b in sorted(set(re.findall(r'cc/[\w-]+-text\b', g('branch', '-a')))):
    if b == 'cc/standin2-text': continue
    fs = [f for f in g('ls-tree', '-r', '--name-only', b, D).split() if f.endswith('-specs.md')]; both = new & (ids(b, fs) - base)
    print(b, len(both), span(both))
