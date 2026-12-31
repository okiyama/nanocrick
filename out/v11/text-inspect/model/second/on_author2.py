"""What is left of B1 on the author's two models, and what the author's invariants say."""
from cardrules import *
import story, both, par, cmp_author as ca
recs = []; real = Model.apply
def tap(m, b): recs.append(bytes(b)); return real(m, b)
def go(name, days, rows):
    recs.clear(); Model.apply = tap; m = story.run(7300, days, rows); Model.apply = real; p = m.p
    d = dict(R=11, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, D=p.D, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    print(name, '| three models equal:', ca.run(d, list(recs)) is None, '| balance', m.ledger(0).posted_balance, '| the author\'s invariants:', ca.dc.judged(d, list(recs)) or 'silent')
go('two at once, then the whole', 50, both.rows)
go('claim 1 denied, then claim 2 upheld', 50, [par.P0, par.P1] + par.c0 + [par.A, par.B] + par.ends(par.d1, par.u2))
