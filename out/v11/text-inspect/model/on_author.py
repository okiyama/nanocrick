"""The findings on the author's two models: the same records, the balance and sum at the end."""
import story, sys
from cardrules import *
import seventh_rows as sr
recs = []; real = Model.apply
def tap(m, b): recs.append(bytes(b)); return real(m, b)
def go(name, rate, days, rows, **k):
    recs.clear(); Model.apply = tap; m = story.run(rate, days, rows, **k); Model.apply = real; p = m.p
    import cmp_author as ca
    d = dict(R=11, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, D=p.D, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS); r = ca.run(d, list(recs)); bad = ca.dc.judged(d, list(recs))
    a = ca.dc.new_a(d); [a.push(x) for x in recs]
    print(name, '| three models equal:', r is None, '| model A: posted', a.ledger(0).posted_balance, 'sum', a.ledger(0).interest_sum, 'grace', a.ledger(0).grace, '| the author\'s invariants:', bad or 'silent')
import worse
go('F1 claimed twice', 7300, 46, sr.rows); go('worse off', 0, 240, worse.rows, fees=worse.fees)
import parts2
if hasattr(parts2, 'rows'): go('two parts', 0, getattr(parts2, 'days', 28), parts2.rows)
