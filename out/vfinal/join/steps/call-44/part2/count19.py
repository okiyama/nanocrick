"""count19.py CLONE: lines that the text of version 19 changed in which the merge 495191fe names 19 less often than the text did
(a list that lost its 19 while another list of the same line has one), and the same at HEAD."""
import subprocess, re, sys, collections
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
def n19(t):
    t = re.sub(r'`[^`]*`', lambda k: k.group(0) if re.fullmatch(r'`(R|--rules-version 19)`', k.group(0)) else ' ', t)   # not inside field names
    n = len(re.findall(r'(?<![\d.,§-])19(?![\d-])(?!,\d)', t))
    for a, c in re.findall(r'(?<![\d.,§])(\d+) to (\d+)(?![\d,]\d)', t):
        n += int(a) < 19 < int(c) or (int(a) < 19 == int(c) and False)
    n += len(re.findall(r'(\d+) or higher|(\d+) or more', t)) and any(int(x or y) < 19 for x, y in re.findall(r'(\d+) or higher|(\d+) or more', t))
    return n
k = 0
for i in p2:
    if i in b and i in m and p2[i] != b[i] and n19(p2[i]) > n19(b[i]):
        if n19(m[i]) < n19(p2[i]):
            k += 1
            print(i.replace('NC-GYM-CARD-', ''), 'text', n19(p2[i]), 'merge', n19(m[i]), 'head', n19(h.get(i, '')), '|', m[i][:110])
print('lines where the text put a 19 in:', sum(1 for i in p2 if i in b and i in m and p2[i] != b[i] and n19(p2[i]) > n19(b[i])), 'listed', k)
