#!/usr/bin/env python3
"""ids.py REPO: the reader's own count of requirement lines at e09a6038 (v5), 6a00c67e (line), cebabd99 (merged).
Reads every *.md under docs/ at each commit with git, finds every line that starts a requirement
('- [m] **ID**' in any spacing), and compares ids, texts and markers. Writes ids.json for later scripts."""
import subprocess, sys, re, json, collections
repo = sys.argv[1]
C = {'v5': 'e09a6038', 'line': '6a00c67e', 'm': 'cebabd99', 'mergeonly': '8a3ec1bd', 'base': 'c73a4fde'}
def git(*a):
    return subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True, check=True).stdout
pat = re.compile(r'^\s*[-*]\s*\[(.)\]\s*\*\*([A-Z][A-Z0-9-]+-\d+[a-z]?)\*\*(.*)$')
loose = re.compile(r'\*\*(NC-[A-Z0-9-]+-\d+[a-z]?)\*\*')
def read(c):
    out = collections.defaultdict(list); stray = []
    files = [f for f in git('ls-tree', '-r', '--name-only', c, 'docs/').splitlines() if f.endswith('.md')]
    for f in files:
        for n, l in enumerate(git('show', f'{c}:{f}').split('\n'), 1):
            m = pat.match(l)
            if m:
                out[m.group(2)].append((f, n, m.group(1), m.group(3)))
            elif l.lstrip().startswith(('- [', '* [')) and loose.search(l):
                stray.append((f, n, l[:100]))
    return out, stray
T = {}; S = {}
for k, c in C.items():
    T[k], S[k] = read(c)
    tot = sum(len(v) for v in T[k].values())
    marks = collections.Counter(x[2] for v in T[k].values() for x in v)
    print(f'{k:9} {c}: {len(T[k])} ids, {tot} lines, markers {dict(marks)}, twice: {[i for i, v in T[k].items() if len(v) > 1][:10]}, odd lines: {len(S[k])}')
card = lambda d: {i: v for i, v in d.items() if i.startswith('NC-GYM-CARD')}
v5, ln, m, mo, base = (T[k] for k in ('v5', 'line', 'm', 'mergeonly', 'base'))
print('card-year only:', {k: len(card(T[k])) for k in T})
print('non card-year ids differing between v5 and merged:', [i for i in set(v5) | set(m) if not i.startswith('NC-GYM-CARD') and (i not in v5 or i not in m or v5[i][0][2:] != m[i][0][2:])][:10])
print('lost from v5:', sorted(set(v5) - set(m)))
print('lost from line:', sorted(set(ln) - set(m)))
print('in merged, in neither:', sorted(set(m) - set(v5) - set(ln)))
only5 = sorted(set(v5) - set(ln)); print('only v5 has:', len(only5), only5)
print('only line has:', len(set(ln) - set(v5)))
# texts
both = set(v5) & set(ln)
dtext = sorted(i for i in both if v5[i][0][3] != ln[i][0][3])
print('both, text differs between sides:', len(dtext))
took = collections.Counter(); neither = []
for i in dtext:
    t = m[i][0][3]
    b = base.get(i, [(0, 0, 0, None)])[0][3]
    who = 'v5' if t == v5[i][0][3] else 'line' if t == ln[i][0][3] else 'neither'
    ch = ('v5' if v5[i][0][3] != b else '') + ('+line' if ln[i][0][3] != b else '')
    took[(who, ch)] += 1
    if who == 'neither' or ch == 'v5+line': neither.append((i, who, ch))
print('  merged took (whose text, who changed it since base):', dict(took))
print('  changed by both sides or neither text taken:', neither)
print('  merged has v5 text where only v5 changed:', sorted(i.replace('NC-GYM-CARD-', '') for i in dtext if m[i][0][3] == v5[i][0][3]))
bad = [i for i in m if i in ln and i not in v5 and m[i][0][3] != ln[i][0][3]] + [i for i in m if i in v5 and i not in ln and m[i][0][3] != v5[i][0][3]] + [i for i in both - set(dtext) if m[i][0][3] != v5[i][0][3]]
print('one-sided or same-text ids altered in merged:', bad)
# file of each id
mv = [(i, v5[i][0][0], m[i][0][0]) for i in v5 if i in m and v5[i][0][0] != m[i][0][0]] + [(i, ln[i][0][0], m[i][0][0]) for i in ln if i in m and ln[i][0][0] != m[i][0][0]]
print('ids in another file than on their side:', mv[:5], len(mv))
# markers
x5 = {i for i in v5 if v5[i][0][2] == 'x'}; xm = {i for i in m if m[i][0][2] == 'x'}; xl = {i for i in ln if ln[i][0][2] == 'x'}; xmo = {i for i in mo if mo[i][0][2] == 'x'}
print('markers v5:', collections.Counter(v[0][2] for v in v5.values()), 'line:', collections.Counter(v[0][2] for v in ln.values()), 'merged:', collections.Counter(v[0][2] for v in m.values()), 'merge commit:', collections.Counter(v[0][2] for v in mo.values()))
print('[x] in merged, not [x] at v5:', sorted(xm - x5))
print('[x] at v5, open in merged:', len(x5 - xm), ' of which [x] on the line:', len((x5 - xm) & xl))
print('[x] at merge commit 8a3ec1bd not [x] at v5:', len(xmo - x5), ' opened by cebabd99:', len(xmo - xm), ' closed by cebabd99:', len(xm - xmo))
print('[D] anywhere:', [(k, i) for k in T for i, v in T[k].items() if v[0][2] not in 'x '][:5])
# order within each file: merged order vs line order
byf = collections.defaultdict(list)
for i, v in m.items(): byf[v[0][0]].append((v[0][1], i))
ooo = 0
for f, l in byf.items():
    seq = [i for _, i in sorted(l)]
    lseq = [i for i in seq if i in ln]; lpos = sorted(lseq, key=lambda i: ln[i][0][1])
    vseq = [i for i in seq if i in v5]; vpos = sorted(vseq, key=lambda i: v5[i][0][1])
    if lseq != lpos or vseq != vpos: ooo += 1; print('  order differs in', f)
print('files whose id order differs from a side:', ooo)
per = collections.defaultdict(lambda: [0, 0])
for i, v in m.items(): per[v[0][0]][0 if v[0][2] == 'x' else 1] += 1
for f in sorted(per):
    if 'card-year' in f: print(f'  {f.split("card-year/")[1]:40} {per[f][0]} / {per[f][1]}')
json.dump({k: {i: v[0] for i, v in T[k].items()} for k in T}, open(sys.argv[2] if len(sys.argv) > 2 else 'ids.json', 'w'))
