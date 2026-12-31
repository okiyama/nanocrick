#!/usr/bin/env python3
"""The planted misreadings that no invariant sees: how much money each moves, and which worked example STATES a value that it gets wrong.  silent_v13.py AUTHOR_DIR STREAMS"""
import sys, re, collections
sys.dont_write_bytecode = True
from random_v13 import *
import stated_v13 as st
D = sys.argv[1]; sys.path.insert(0, D); import kinds_check as kc
design = open(D + '/../../../../docs/intent/gym/card-year/rules/approval-kinds-design.md').read()
rows = re.findall(r'^\| (.*?) \|', design.split('**Wrong programs that satisfy every invariant.**')[1].split('## 12.')[0], re.M)[1:]
norm = lambda s: re.sub(r'[^a-z0-9 ]', '', s.lower()).strip()
W = [w for w in kc.W if norm(w[0]) in {norm(r) for r in rows}]; print(len(rows), 'rows,', len(W), 'found;', [r for r in rows if norm(r) not in {norm(w[0]) for w in W}])
ex = []
for name, title, body in st.examples(open(st.FILE).read()):
    if name in ('X4', 'X5'): continue
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = st.params(run)
    if R != 13: continue
    rows_ = [(h, r) for h, rr in st.tables(body) if h[0] == 'After the TICK' for r in rr]
    ex.append((name, p, [e[2] for e in st.stream(p, run, body, cyc, lim)], rows_))
ss = [(s, *make(s)[:2]) for s in range(60_000, 60_000 + int(sys.argv[2]))]
def play(mk, p, recs):
    m = mk(par(13, p)); at = {}
    for r in recs:
        m.push(r)
        if r[22] == TICK: at[struct.unpack_from('<Q', r, 8)[0]] = bytes(kc.table(m))
    return at
def money(p, at):
    v = Model(13, p); out = {}
    for t, b in at.items():
        v.table = bytearray(b); out[t] = [(v.ledger(a).confirmed_holds, v.ledger(a).posted_balance) for a in range(p.A)]
    return out
right = {}
for n, p, r, *_ in ex + ss: right[n] = money(p, play(lambda d: kc.new_b(d), p, r))
W = W[int(sys.argv[3])::2]; res = []
for what, *pairs in W:
    mod = kc.plant(pairs); mk = lambda d: kc.new_b(d, mod); names = []; big = (0, None); post = 0; tot = 0; nst = 0; wrongflag = 0
    for n, p, r, *rr in ex + ss:
        try: at = play(mk, p, r)
        except kc.BROKEN: names.append(str(n) + ' crash'); continue
        g = money(p, at); d = 0
        for t in g:
            for x, y in zip(g[t], right[n][t]):
                d = max(d, abs(x[0] - y[0])); post = max(post, abs(x[1] - y[1]))
                if isinstance(n, int): tot += abs(x[0] - y[0])
        if d > big[0]: big = (d, n)
        if isinstance(n, int): nst += d > 0; continue
        v = Model(13, p); hit = 0
        for h, row in rr[0]:
            v.table = bytearray(at[st.when(row[0])]); q = v.slot(int(row[1])); l = v.ledger(0); s = v.auth(0)
            hit += any(getattr(l if f in ('posted_balance', 'confirmed_holds') else s if f == 'open_to_buy' else q, f) != st.num(x.split()[0]) for f, x in zip(h[2:], row[2:]))
        if hit: names.append(n)
    res.append((tot, what, big, post, nst, names)); print('.', end='', flush=True)
print()
for tot, what, big, post, nst, names in sorted(res, reverse=True): print(f'{what} | sum over all steps of the streams {tot:,} in {nst} streams | greatest {big[0]:,} in {big[1]} | posted {post} | stated values wrong in {len(names)}: {" ".join(names[:8])}')
