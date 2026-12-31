#!/usr/bin/env python3
"""ENGINE-SETTLE-095, -096, -098, -101 on my model: is every approval that a rule would change visited, and is one still due after the step by another rule than Join.  visit_v13.py STREAMS SEED"""
import sys, collections
sys.dont_write_bytecode = True
from random_v13 import *
import stated_v13 as st, re, eight_v13 as e8
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
NOJOIN = e8.variant(("            if len(ns) == 1: continue\n            b = None", "            continue\n            b = None"))
NOCONV = e8.variant(("            if len(ns) == 1: continue\n            b = None", "            continue\n            b = None"), ("            if q.legs & 1 and not q.legs & 64 and q.state not in (0, 1) and any(", "            if 0 and any("))
c = collections.Counter(); first = {}
def due(m, a, S, cls=None):
    p = m.p; o, n = 64 * p.approval(a, 0), 64 * p.N; full = bytes(m.table); k = len(m.posts); f = (cls or M_)._settle13; f(m, a, m.ledger(a), S, False)
    new = bytes(m.table); m.table[:] = full; del m.posts[k:]; return {i for i in range(p.N) if new[o + 64 * i:o + 64 * i + 64] != full[o + 64 * i:o + 64 * i + 64]}
M_ = Model
class V(Model):
    noted = set(); base = None; scan = True; still = False; name = ''
    def _settle13(m, a, l, S, closes):
        p = m.p; now = m.stored(S); d = due(m, a, S, M_); lo, hi = m.base[a]; v = {i for i in range(p.N) if lo <= i < hi or p.approval(a, i) in m.noted}; ap = [m.approval(a, i) for i in range(p.N)]
        if any(q.legs & 128 for q in ap) and (v or closes and any(q.state == 1 and ((now - q.settled_s >= p.ESTIMATE_DAYS * 86400 or now >= m.life_end(q)) if q.legs & 64 else now - q.settled_s >= p.HOLD_DAYS * 86400) for q in ap)): v = set(range(p.N))
        c['steps of an account'] += 1; c['with something due'] += bool(d)
        if d - v:
            k = 'due and not visited, in a full scan' if m.scan else 'DUE AND NOT VISITED, NO FULL SCAN: PANIC'; c[k] += 1; first.setdefault(k, (m.name, a, S, sorted(d - v)))
        M_._settle13(m, a, l, S, closes)
        if due(m, a, S, M_):
            m.still = True; c['still due after the step'] += 1; first.setdefault('still', (m.name, a, S))
            if due(m, a, S, NOJOIN.Model): c['STILL DUE BY ANOTHER RULE THAN JOIN'] += 1; first.setdefault('other', (m.name, a, S)); c['... and by another than Join and Convert'] += bool(due(m, a, S, NOCONV.Model))
def feed(name, R, p, recs):
    m = V(R, p); m.name = name; noted = set(); c['runs'] += 1; nxt = True
    for b in recs:
        if b[22] == 1 and U(b, 20, 2) in (3, 4, 8): noted.add(U(b, 16, 4))
        if b[22] == TICK: m.noted = noted; m.base = [(m.auth(a).window_base, m.auth(a).window_next) for a in range(p.A)]; m.scan = nxt; m.still = False; before = m.steps
        m.apply(b)
        if b[22] == TICK and m.steps != before: noted = set(); nxt = m.still
for name, title, body in st.examples(open(st.FILE).read()):
    if name in ('X4', 'X5'): continue
    run = re.search(r'^Run: (.*)$', body, re.M)[1]; R, p, cyc, lim = st.params(run)
    if R == 13: feed(name, R, p, [e[2] for e in st.stream(p, run, body, cyc, lim)])
for s in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[1])): p, r, _ = make(s); feed(s, 13, p, r)
for k, v in c.items(): print(f'{k:60} {v}')
print(first)
