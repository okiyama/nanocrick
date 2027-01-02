#!/usr/bin/env python3
"""marks.py IDS.JSON: the reader's own look at markers. For every card-year line of the merged tree: what versions its
text names (numbers after `R` is / rules version(s) / version), whether it is open-ended, and whether that fits its marker.
Prints (1) [x] lines whose text names a version above 5 or has no upper end, (2) opened lines (x at v5, open now) where
the script finds no claim above 5, (3) [x] lines whose text differs from version 5's."""
import json, re, sys, collections
J = json.load(open(sys.argv[1])); v5, ln, m = J['v5'], J['line'], J['m']
P = 'NC-GYM-CARD-'
num = r'(\d+)'
def claims(t):
    """returns (set of version numbers named, open-ended phrases found)"""
    vs = set(); oe = []
    # ranges and lists after a version word
    for mm in re.finditer(r'(?:`R`(?: is| of| =| >=| <=| <| >)?|rules versions?|[Vv]ersions?|`rules_version`(?: is| of)?|R =|R >=|R <=)\s*((?:\d+(?:, | to | or | and |, or |, and | ?\.\.=? ?))*\d+)( or higher| or above| or lower| or below| and higher| on\b)?', t):
        ns = [int(x) for x in re.findall(r'\d+', mm.group(1))]
        if ' to ' in mm.group(1) or '..' in mm.group(1):
            a = re.findall(r'(\d+)(?: to | ?\.\.=? ?)(\d+)', mm.group(1))
            for x, y in a: ns += list(range(int(x), int(y) + 1))
        vs |= set(n for n in ns if n <= 30)
        if mm.group(2) and ('higher' in mm.group(2) or 'above' in mm.group(2) or 'on' in mm.group(2)): oe.append(mm.group(0))
    for w in ('or higher', 'or above', 'every `R`', 'every rules version', 'each rules version', 'any rules version', 'every version', 'each version', 'whatever the rules version', 'whatever `R`', 'all rules versions', 'from rules version', 'from version', 'R >= ', '`R >= ', 'higher than', 'above rules version', 'or later', 'and later', 'at least'):
        if w in t: oe.append(w)
    return vs, oe
opened = []; xs = []
for i, (f, n, mk, t) in m.items():
    if not i.startswith(P): continue
    was = v5.get(i, [0, 0, None, None])[2]
    vs, oe = claims(t)
    hi = max(vs) if vs else 0
    rec = (i[len(P):], hi, sorted(vs), oe, t)
    if mk == 'x': xs.append(rec)
    elif was == 'x': opened.append(rec)
what = sys.argv[2] if len(sys.argv) > 2 else 'all'
if what in ('all', 'x'):
    print('## [x] lines naming a version above 5 or open-ended')
    k = 0
    for i, hi, vs, oe, t in xs:
        if hi > 5 or oe: k += 1; print(f'{i}\thi={hi}\t{[o for o in oe][:3]}\t{t[:1200]}')
    print('count', k, 'of', len(xs))
if what in ('all', 'opened'):
    print('## opened lines with no claim above 5 found')
    k = 0
    for i, hi, vs, oe, t in opened:
        if hi <= 5 and not oe: k += 1; print(f'{i}\tvs={vs}\t{t[:1200]}')
    print('count', k, 'of', len(opened))
if what in ('all', 'changedx'):
    k = 0
    for i, (f, n, mk, t) in m.items():
        if mk == 'x' and i in v5 and v5[i][3] != t: k += 1
    print('[x] lines whose text differs from v5:', k)
