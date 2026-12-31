"""PAY-178 as worded, with "the closed cycles" as those closed before the step of the return (1) or as those closed at the last barrier (2), and as it should read (3): on the right tables of the examples and of drawn streams.   pay178_v15.py [STREAMS]"""
import sys; sys.dont_write_bytecode = True
import stated_v15 as st, random_v15 as rnd
from random_v15 import *
def ask(m, p):
    out = [set(), set(), set()]
    for a in range(p.A):
        B = [(k, n) for k, b, n, x in m.back if b == a]; rate = m.auth(a).rate; g = {}
        def tot(upto, v):
            gone = frozenset(n for k, n in B if k <= upto)
            if gone not in g: g[gone] = Ghost().run(p, m, a, set(gone), m.eff).after[-1][6]
            return sum(q * rate // 3_650_000 for q in g[gone][:v])
        for k, n in B:
            q = m.pay(a, n); v = q.returned_cycle; mates = [j for i, j in B if i == k]; lower = any(j < n and m.pay(a, j).credited_cycle < v for j in mates); own = q.credited_cycle < v
            for i, (c, cond) in enumerate(((v, not lower), (m.ledger(a).cycles_closed, not lower), (v, own and not lower))):
                if q.interest_added != (tot(k, c) - tot(k - 1, c) if cond else 0): out[i].add((a, n))
    return out
ex = [[], [], []]
for name, body in st.sections().items():
    if name in ('P44', 'P45'): continue
    p, m, _ = st.work(body)
    for i, s in enumerate(ask(m, p)): s and ex[i].append(name)
for w, e in zip(('(1) as worded', '(2) as worded, cycles closed at the last barrier', '(3) mended'), ex): print(w, 'names right tables of', len(e), e)
n = int(sys.argv[1]) if len(sys.argv) > 1 else 40; c = [0, 0, 0]
for s in list(range(7100, 7100 + n)):
    p, recs, _, _ = make(s); m = Model15(p)
    for r in recs: m.apply(r)
    for i, x in enumerate(ask(m, p)): c[i] += bool(x)
print('streams', n, 'named', c)
