"""random21.py N SEED [--author DIR] : invariants, twin (NUMBER-004, -028), creation() against card.edge, restart from every barrier, the author's models."""
import sys, os, collections
from gen21 import *
def play(p, src, ck=True):
    y = Year(p); prev = None; bad = set(); ch = Checker()
    for i, b in enumerate(src):
        c = None if y.m.ended else creation(b, p); o = y.push(b)
        if (c is not None) != (o == 'accepted' and U(b, 20, 'H') in (1, 12)): bad.add('creation and card.edge differ')
        if ck and o == 'checkpoint':
            bad |= {v[0] for v in ch.check(y.m)}; bad |= vn(y.file, y.m, p, None, prev); prev = y.file; last = i, y.file, bytes(y.m.table), len(y.m.egress), len(y.m.dead)
    if ck and prev is not None:
        i, f, t, e, d = last; z = Year(p); [z.push(b) for b in src[:i + 1]]; bad |= vn(f, z.m, p, src[:i + 1])
    return y, bad
def twin_differs(p, y, src):
    m = Model(12, p); f = Year(p); w = twin(p, y); d = []
    for i, (r, b) in enumerate(zip(w, src)):
        o = f.push(b)
        if r is None: d.append(o); continue
        q = m.apply(r)
        if q != o: return i, 'outcome', o, q
        if o == 'checkpoint' and bytes(m.table) != bytes(f.m.table): return i, 'table'
    cut = lambda e: e[:32] + e[44:88] + e[96:]
    if [cut(e) for e in m.egress] != [cut(e) for e in y.m.egress]: return 'egress',
    return None
if __name__ == '__main__':
    n, s0 = int(sys.argv[1]), int(sys.argv[2]); tot = collections.Counter(); bad = []
    for s in range(s0, s0 + n):
        for kind in ('aimed', 'from12'):
            p, src, T = make(s) if kind == 'aimed' else from12(s); y, b = play(p, src); tot += T if kind == 'aimed' else collections.Counter(); tot[kind + ' streams'] += 1; tot['records'] += len(src); tot['entries'] += len(y.file) // 32; tot['egress'] += len(y.m.egress)
            tot['numbers used before creation, no commit between'] += len(early(p, src)); tot['entries without a number'] += sum(y.file[i + 13] == 0 for i in range(0, len(y.file), 32)); tot['legs without an account'] += sum(d[46] == 11 and d[20] in (2, 3) and not any(d[16:20]) for d in y.m.dead)
            if b: bad.append((s, kind, sorted(b)))
            t = twin_differs(p, y, src)
            if t: bad.append((s, kind, 'twin', t))
    for k, v in sorted(tot.items()): print(f'{k:60} {v}')
    print(len(bad), 'faults'); [print(' ', b) for b in bad[:20]]
