"""After the third look: C14's stated outcome (VO5 requires opening_day 1 of slot 3 after the TICK of 5 Jan) under the two readings of OPEN-020."""
import sys; H = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, H + '/model5')
import stated_v18 as sv, cardrules.model as M
ex = {n: b for n, t, b in sv.examples(open(sv.FILE).read())}; f0 = M.Model._find
def lit(m, S, before):
    f0(m, S, before)
    if before == 0:
        for a in m.opened_before: m.vo5[a] = 0
for what, f in ('as written at 10ed4274', f0), ('the other reading', lit):
    M.Model._find = f; m = sv.work('C14', ex['C14'])[2]; print(what, ': VO5 requires', m.vo5.get(0), 'of slot 3, stated 1; violations', sorted(m.viol))
