#!/usr/bin/env python3
"""wdiff.py IDS.JSON [x|opened|ID...]: word difference of a line's text between version 5 and the merged tree.
x: every line that is [x] in the merged tree and whose text differs from version 5's."""
import json, sys, difflib, re
J = json.load(open(sys.argv[1])); v5, m = J['v5'], J['m']; P = 'NC-GYM-CARD-'
def wd(a, b, ctx=12):
    A, B = re.findall(r'\S+', a), re.findall(r'\S+', b); out = []
    sm = difflib.SequenceMatcher(None, A, B, autojunk=False)
    for op, i1, i2, j1, j2 in sm.get_opcodes():
        if op == 'equal':
            w = A[i1:i2]
            out.append(' '.join(w) if len(w) <= 2 * ctx else ' '.join(w[:ctx]) + ' … ' + ' '.join(w[-ctx:]))
        else:
            if i2 > i1: out.append('[-' + ' '.join(A[i1:i2]) + '-]')
            if j2 > j1: out.append('{+' + ' '.join(B[j1:j2]) + '+}')
    return ' '.join(out)
sel = sys.argv[2:]
for i, (f, n, mk, t) in m.items():
    if i not in v5 or v5[i][3] == t: continue
    s = i[len(P):]
    if sel == ['x'] and mk != 'x': continue
    if sel == ['opened'] and not (mk == ' ' and v5[i][2] == 'x'): continue
    if sel and sel[0] not in ('x', 'opened') and s not in sel: continue
    print(f'{s} [{v5[i][2]}→{mk}] {wd(v5[i][3], t)}\n')
