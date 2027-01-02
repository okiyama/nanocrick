#!/usr/bin/env python3
"""defers.py REPO IDS.JSON: for every line that is [x] in the merged tree, what it defers to, and whether that changed
between version 5 (e09a6038) and the merge (cebabd99):
 - sections: `page.md` §N, or a bare §N (then the design page of the line's own leaf, or the page named last before it);
 - other requirement lines, by full or short id.
Also: section numbers whose heading differs between the two commits (a citation would then point elsewhere)."""
import subprocess, sys, re, json, collections, os
repo = sys.argv[1]; J = json.load(open(sys.argv[2])); v5, m = J['v5'], J['m']
V5, M = 'e09a6038', 'cebabd99'; D = 'docs/intent/gym/card-year/'; P = 'NC-GYM-CARD-'
def git(*a): return subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True).stdout
def pages(c): return [f for f in git('ls-tree', '-r', '--name-only', c, D).split() if f.endswith('.md') and not f.endswith('-specs.md')]
def secs(s):
    out, heads, cur = {}, {}, None
    for l in s.split('\n'):
        mm = re.match(r'#{1,4} (\d+(?:\.\d+)*)\.? +(.*)', l)
        if mm:
            cur = mm[1]; out[cur] = []; heads[cur] = mm[2].strip()
        elif cur: out[cur].append(l)
    # a section includes its subsections
    full = {}
    for k in out:
        full[k] = [x for kk in out if kk == k or kk.startswith(k + '.') for x in out[kk]]
    return full, heads
S = {}; H = {}
for c in (V5, M):
    for f in pages(c):
        S[c, os.path.basename(f)], H[c, os.path.basename(f)] = secs(git('show', f'{c}:{f}'))
print('## section numbers whose heading changed, per page in both commits')
for (c, f) in list(H):
    if c != V5 or (M, f) not in H: continue
    for k, h in H[c, f].items():
        h2 = H[M, f].get(k)
        if h2 != h: print(f'  {f} §{k}: "{h}" -> "{h2}"')
leafpage = {'engine': 'engine-design.md', 'proof': 'proof-design.md', 'world': 'world-design.md', 'rules': 'rules-design.md'}
short = {}
for i in m:
    if i.startswith(P):
        s = i[len(P):]; short[s] = i
        for pre in ('RULES-', 'ENGINE-'):
            if s.startswith(pre): short[s[len(pre):]] = i
secdef = collections.defaultdict(list); iddef = collections.defaultdict(list); newid = collections.defaultdict(list)
for i, (f, n, mk, t) in m.items():
    if mk != 'x' or not i.startswith(P): continue
    leaf = f.split('/')[-2]; own = os.path.basename(f).replace('-specs.md', '-design.md')
    cur = own if (M, own) in S else leafpage.get(leaf)
    for mm in re.finditer(r'`(?:\.\./\w+/)?([\w-]+\.md)`|§(\d+(?:\.\d+)*)', t):
        if mm[1]: cur = mm[1]; continue
        k = mm[2]; key = (cur, k)
        a = S.get((V5, cur), {}).get(k); b = S.get((M, cur), {}).get(k)
        if a is None or b is None: secdef[(cur, k, 'MISSING at ' + ('v5 ' if a is None else '') + ('merged' if b is None else ''))].append(i[len(P):])
        elif a != b:
            add = len([x for x in b if x not in a]); gone = len([x for x in a if x not in b])
            secdef[(cur, k, f'+{add} -{gone}')].append(i[len(P):])
    for mm in re.finditer(r'(?:NC-GYM-CARD-)?((?:RULES-|ENGINE-)?[A-Z]+(?:-[A-Z]+)?-\d{3,4})\b', t):
        j = short.get(mm[1])
        if not j or j == i: continue
        if j not in v5: newid[j[len(P):]].append(i[len(P):])
        elif v5[j][3] != m[j][3]: iddef[j[len(P):]].append(i[len(P):])
print('## sections that [x] lines defer to and that differ, with the lines')
for (f, k, d), ids in sorted(secdef.items()): print(f'  {f} §{k} {d}: {len(ids)}: {" ".join(ids[:400])}')
print('distinct [x] lines deferring to a changed section:', len({i for v in secdef.values() for i in v}))
print('## lines that [x] lines defer to and whose text differs from version 5')
for j, ids in sorted(iddef.items()): print(f'  {j} [{m[short[j]][2]}]: {" ".join(ids)}')
print('distinct [x] lines deferring to a reworded line:', len({i for v in iddef.values() for i in v}))
print('## lines that [x] lines name and that version 5 does not have')
for j, ids in sorted(newid.items()): print(f'  {j} [{m[short[j]][2]}]: {" ".join(ids)}')
