"""Makes the shared-file edits of rules version 12. Every shared file is read from the base commit and written into the worktree, so
the script can be run again; `python3 shared_edits.py list` prints each requirement line changed, before and after."""
import re
import subprocess
import sys
import os
W = '/home/julian/Projects/nanocrick-v12-text'
BASE = '8834ce61'
CY = 'docs/intent/gym/card-year/'
PARTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'parts')
part = lambda n: open(os.path.join(PARTS, n), encoding='utf-8').read()
FILES = {k: CY + v for k, v in {
    'rd': 'rules/rules-design.md', 'rs': 'rules/rules-specs.md', 'ss': 'rules/stand-in-specs.md', 'fs': 'rules/front-of-path-specs.md',
    'fd': 'rules/front-of-path-design.md', 'ed': 'engine/engine-design.md', 'es': 'engine/engine-specs.md', 'wd': 'world/world-design.md',
    'ws': 'world/world-specs.md', 'pd': 'proof/proof-design.md', 'ps': 'proof/proof-specs.md', 'cy': 'card-year-design.md'}.items()}
old = {k: subprocess.run(['git', '-C', W, 'show', BASE + ':' + p], capture_output=True, check=True).stdout.decode() for k, p in FILES.items()}
T = dict(old)


def rep(f, a, b, within=None, count=1):
    """Replaces a by b, which stands `count` times in the file, or in the one line that holds `within`."""
    if within is None:
        assert T[f].count(a) == count, (f, T[f].count(a), a[:90])
        T[f] = T[f].replace(a, b)
        return
    lines = T[f].split('\n')
    at = [i for i, l in enumerate(lines) if within in l]
    assert len(at) == 1, (f, within, len(at))
    assert lines[at[0]].count(a) == count, (f, within, a[:90], lines[at[0]].count(a))
    lines[at[0]] = lines[at[0]].replace(a, b)
    T[f] = '\n'.join(lines)


def after(f, anchor, text):
    rep(f, anchor, anchor + text)


# ---- lists of versions
SKIP = re.compile(r'WORLD-(53[678]|54[34]|559|581)\*\*|PROOF-(083|1376|1378|1383|1385)\*\*|RUN-23[5-9]\*\*|WIRE-(041|117)\*\*|\*\*Versions 6 and 10\.\*\*|comparison of versions 6 and 10')
for f in ('rd', 'rs', 'ed', 'es', 'wd', 'ws', 'pd', 'ps', 'cy'):
    out = []
    for l in T[f].split('\n'):
        if not SKIP.search(l):
            l = re.sub(r'((?:\d, )*6),? (and|or) 10\b(?!,\d|%|0)', r'\1, 10 \2 12', l)
            l = re.sub(r'neither ((?:\d, )*6) nor 10\b', r'neither \1, 10 nor 12', l)
        out.append(l)
    T[f] = '\n'.join(out)
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'edits.py'), encoding='utf-8').read())

if 'dry' not in sys.argv:
    for k, p in FILES.items():
        with open(os.path.join(W, p), 'w', encoding='utf-8') as f:
            f.write(T[k])
if 'list' in sys.argv:
    line = re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+)\*\* — (.*)$', re.M)
    for k in FILES:
        a, b = ({m[1]: (m[0], m[2]) for m in line.findall(t)} for t in (old[k], T[k]))
        assert not set(a) - set(b)
        for n in a:
            if a[n] != b[n]:
                assert a[n][0] == b[n][0], n
                print('%s [%s]\n  - %s\n  + %s' % (n, a[n][0], a[n][1], b[n][1]))
if 'rest' in sys.argv:                                      # what names version 10 and is not changed
    for k in FILES:
        for a in set(T[k].split('\n')) & set(old[k].split('\n')):
            for m in re.finditer(r'(?:is|not|to|or|and|versions?|at|only|R` =|for|below|with|`) `?10\b(?!,\d|%|0|:|\.\d)', a):
                print(k, a[:60].replace('NC-GYM-CARD-', ''), '...', a[max(0, m.start() - 60):m.end() + 50])
if 'auto' in sys.argv:
    for k in FILES:
        for a, b in zip(old[k].split('\n'), T[k].split('\n')):
            if a != b:
                i = next(i for i, (x, y) in enumerate(zip(a, b)) if x != y)
                print(k, b[:52].replace('NC-GYM-CARD-', ''), '...', b[max(0, i - 50):i + 40])
