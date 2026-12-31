"""Third look: (1) OPEN-020 read literally, "0 when there is no such TICK" taken of the last TICK before the finding one; (2) the four new planted rows of proof 18.4."""
import sys; H = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, H + '/model5')
import stated_v18 as sv, cardrules.model as M; from cardrules import *
ex = {n: b for n, t, b in sv.examples(open(sv.FILE).read())}; B = M.Model; f0 = B._find
def lit(m, S, before):
    f0(m, S, before)
    if before == 0:
        for a in m.opened_before: m.vo5[a] = 0
B._find = lit; hit = [e for e in ex if e not in ('X1', 'X2') and 'VO5' in sv.work(e, ex[e])[2].viol]; B._find = f0
v18 = [e for e in ex if e not in ('X1', 'X2') and sv.setup(ex[e])[1].R == 18]
print('OPEN-020 literal: VO5 reported wrongly in', len(hit), 'of', len(v18), 'examples at version 18:', *hit)
for e, ep, sl, off, val, want in (('C5', 13, 1, 46, 0, 'VO6'), ('C5', 13, 2, 46, 5, 'VO6'), ('C5', 13, 1, 46, 11, 'VO7'), ('C5', 13, 3, 30, 11, 'VO5'), ('F1', 13, 1, 46, 12, 'V13'), ('C5', 13, 1, 46, None, 'none')):
    run, p = sv.setup(ex[e]); m = Model(p.R, p); n = 0
    for t, b, tag in sv.stream(run, p, ex[e]):
        if m.apply(b) == 'checkpoint':
            n += 1
            if n == ep: break
    was = int.from_bytes(m.table[64 * sl + off:64 * sl + off + 2], 'little')
    if val is not None: m.table[64 * sl + off:64 * sl + off + 2] = val.to_bytes(2, 'little')
    print(e, 'epoch', ep, 'slot', sl, 'byte', off, was, '->', val, 'row', want, 'mine', sorted({x[0] for x in Checker().check(m)}))
