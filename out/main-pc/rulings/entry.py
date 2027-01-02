#!/usr/bin/env python3
"""Print register entries by number: entry.py 880 884 938-944
Reads out/DECISIONS-FOR-REVIEW.md (path relative to the notes worktree)."""
import re, sys, os
here = os.path.dirname(os.path.abspath(__file__))
reg = os.path.join(here, '..', '..', 'DECISIONS-FOR-REVIEW.md')
lines = open(reg, encoding='utf-8').read().split('\n')
starts = {}
pat = re.compile(r'^(?:#+\s*|\*\*|- \*\*|\d+\.\s+\*\*)?D-(\d{3,4})\b')
order = []
for i, l in enumerate(lines):
    m = pat.match(l)
    if m and i > 116 and i < 10677:
        n = int(m.group(1))
        if n not in starts:
            starts[n] = i
            order.append((i, n))
order.sort()
ends = {}
for k, (i, n) in enumerate(order):
    ends[n] = order[k + 1][0] if k + 1 < len(order) else 10677
want = []
for a in sys.argv[1:]:
    if '-' in a:
        lo, hi = a.split('-')
        want += list(range(int(lo), int(hi) + 1))
    else:
        want.append(int(a))
for n in want:
    if n not in starts:
        print(f'--- D-{n}: not found as an entry head'); continue
    seg = lines[starts[n]:ends[n]]
    # cut at a section heading
    out = []
    for l in seg:
        if l.startswith('### ') or l.startswith('## '):
            break
        out.append(l)
    print('\n'.join(out).rstrip()); print()
