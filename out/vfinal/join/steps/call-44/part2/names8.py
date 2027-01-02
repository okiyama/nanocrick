"""names8.py CLONE: names (a word in backticks, an id, a property such as W39) that the text of version 19 put into an old
requirement line and that the merge 495191fe does not hold in that line; and whether HEAD holds them."""
import subprocess, re, sys
R = sys.argv[1]; M = '495191fe'; D = 'docs/intent/gym/card-year'
def sh(*a): return subprocess.run(['git', '-C', R, *a], capture_output=True, text=True, check=True).stdout
PAT = re.compile(r'^- \[([ xD])\] \*\*(NC-GYM-CARD[A-Z0-9-]*-\d+)\*\* — (.*)$')
def lines(rev):
    d = {}
    for l in sh('grep', '-hE', r'^- \[.\] \*\*NC-GYM-CARD-', rev, '--', D).split('\n'):
        m = PAT.match(l)
        if m: d.setdefault(m[2], m[3])
    return d
P1, P2 = sh('rev-parse', M + '^1').strip(), sh('rev-parse', M + '^2').strip()
b, p2, m, h = lines(sh('merge-base', P1, P2).strip()), lines(P2), lines(M), lines('HEAD')
names = lambda t: set(re.findall(r'`[^`]+`|\b[A-Z]{1,3}\d+\b|\b[A-Z]+-\d{3,4}\b|§[\d.]+', t))
n = 0
for i in p2:
    if i in b and i in m and p2[i] != b[i]:
        gone = sorted(names(p2[i]) - names(b[i]) - names(m[i]))
        if gone:
            n += 1
            print(i.replace('NC-GYM-CARD-', ''), '|', ', '.join(gone), '| at head:', ', '.join(x for x in gone if x in names(h.get(i, ''))) or 'none', '|', m[i][:70])
print('listed', n)
