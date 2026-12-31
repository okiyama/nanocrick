#!/usr/bin/env python3
"""Every byte, code, kind and flag that a new or changed line of the diff names, against the allotment."""
import subprocess, re, collections
R = '/home/julian/Projects/nanocrick-standin2-text'
d = subprocess.run(['git', '-C', R, 'diff', '-U0', '792f11d5..f0e62f16', '--', 'docs'], capture_output=True, text=True).stdout
t = [l[1:] for l in d.split('\n') if l.startswith('+') and not l.startswith('+++') and '**NC-GYM-CARD' in l]
c = collections.Counter()
for l in t:
    for m in re.finditer(r'`(AUTH|APPROVAL|LEDGER|WORLD)\.(\w+)` \(`?(\w+)`? at byte (\d+)', l): c[m[1], int(m[4]), m[2], m[3]] += 1
    for m in re.finditer(r'record byte (\d+)', l): c['record byte', int(m[1]), '', ''] += 1
    for m in re.finditer(r'`category_code`? ?(?:=|is|of)? ?`?(\d+)', l): c['kind', int(m[1]), '', ''] += 1
    for m in re.finditer(r'`(?:response|decision_log)`[^.;]{0,40}?(?:is|=|of) (\d+)', l): c['code', int(m[1]), '', ''] += 1
for k in sorted(c): print(*k, c[k])
