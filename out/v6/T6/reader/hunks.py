#!/usr/bin/env python3
"""hunks.py REPO: every line of the merged design pages that stands on neither side (the hand-settled places),
with its word difference against the nearest line of version 5 (O) and of the line (T)."""
import subprocess, sys, difflib, re
repo = sys.argv[1]; O, T, M = 'e09a6038', '6a00c67e', 'cebabd99'
def git(*a): return subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True, check=True).stdout
def wd(a, b, ctx=10):
    A, B = re.findall(r'\S+', a), re.findall(r'\S+', b); out = []
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, A, B, autojunk=False).get_opcodes():
        if op == 'equal':
            w = A[i1:i2]; out.append(' '.join(w) if len(w) <= 2 * ctx else ' '.join(w[:ctx]) + ' … ' + ' '.join(w[-ctx:]))
        else:
            if i2 > i1: out.append('[-' + ' '.join(A[i1:i2]) + '-]')
            if j2 > j1: out.append('{+' + ' '.join(B[j1:j2]) + '+}')
    return ' '.join(out)
files = [f for f in git('diff', '--name-only', O, M, '--', 'docs/').split() if f in git('diff', '--name-only', T, M, '--', 'docs/').split() and not f.endswith('-specs.md')] + ['docs/intent/gym/card-year/proof/proof-specs.md']
for f in files:
    o, t, m = (git('show', f'{c}:{f}').split('\n') for c in (O, T, M))
    so, st = set(o), set(t)
    for n, l in enumerate(m, 1):
        if l.strip() and l not in so and l not in st and not re.match(r'- \[.\] \*\*', l):
            bo = max(o, key=lambda x: difflib.SequenceMatcher(None, x[:400], l[:400]).quick_ratio() if x.strip() else 0)
            bt = max(t, key=lambda x: difflib.SequenceMatcher(None, x[:400], l[:400]).quick_ratio() if x.strip() else 0)
            print(f'### {f.split("card-year/")[1]}:{n}\n  vs v5:   {wd(bo, l)}\n  vs line: {wd(bt, l)}\n')
