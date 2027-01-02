"""chain.py CLONE ID...: the lines of the same file at HEAD that say nearly the same as ID (its
counterparts at other versions), each with the words that bound its versions."""
import subprocess, re, sys, difflib
R = sys.argv[1]
D = 'docs/intent/gym/card-year'
PAT = re.compile(r'^- \[([ xD])\] \*\*(NC-GYM-CARD[A-Z0-9-]*-\d+)\*\* — (.*)$')
out = subprocess.run(['git', '-C', R, 'grep', '-E', r'^- \[.\] \*\*NC-GYM-CARD-', 'HEAD', '--', D], capture_output=True, text=True).stdout
L = {}
for l in out.split('\n'):
    if not l: continue
    _, f, t = l.split(':', 2)
    m = PAT.match(t)
    if m: L[m[2].replace('NC-GYM-CARD-', '')] = (f, m[3])
def strip(t):
    return re.sub(r'^(Where|If)[^,]*?(rules version|`R`)[^,]*?(is|has)[^,]*?,', '', t)
N = int(sys.argv[2]) if sys.argv[2].isdigit() else 130
for i in sys.argv[2:]:
    if i.isdigit(): continue
    f, t = L[i]
    print('##', i, '|', t[:N])
    a = strip(t)
    for j, (g, u) in L.items():
        if g == f and j != i:
            r = difflib.SequenceMatcher(None, a, strip(u), False).ratio()
            if r >= 0.62:
                print(f'   {j} {r:.2f} | {u[:N]}')
