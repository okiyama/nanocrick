#!/usr/bin/env python3
"""pages3.py REPO [FILE...]: for every file both sides changed since the base c73a4fde, count every distinct line
in base B, v5 O, line T and merged M. A clean three-way join gives M = O + T - B for each line's count.
Prints every line where M differs from that, with which side it is short of or over."""
import subprocess, sys, collections
repo = sys.argv[1]
B, O, T, M = 'c73a4fde', 'e09a6038', '6a00c67e', 'cebabd99'
def git(*a): return subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True, check=True).stdout
def marks(l):  # a requirement line's marker is not part of its text here
    import re
    return re.sub(r'^- \[[ xD]\] \*\*', '- [?] **', l)
files = sys.argv[2:] or sorted(set(git('diff', '--name-only', B, O).split()) & set(git('diff', '--name-only', B, T).split()))
tot = 0
for f in files:
    c = [collections.Counter(marks(l) for l in git('show', f'{x}:{f}').split('\n') if l.strip()) for x in (B, O, T, M)]
    dev = []
    for l in set().union(*c):
        b, o, t, m = (x[l] for x in c)
        if m != o + t - b: dev.append((l, b, o, t, m))
    print(f'## {f}: {len(dev)} lines off  (lines B {sum(c[0].values())} O {sum(c[1].values())} T {sum(c[2].values())} M {sum(c[3].values())})')
    tot += len(dev)
    for l, b, o, t, m in sorted(dev, key=lambda x: (x[4] - (x[2] + x[3] - x[1]), x[0])):
        print(f'  B{b} O{o} T{t} M{m} want {o+t-b}: {l[:230]}')
print('total off', tot)
