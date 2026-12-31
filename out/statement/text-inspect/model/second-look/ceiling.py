"""interest_back at its ceiling 4,294,967,295: a payment that enters years late at 100% a year. My model, the author's A and B."""
import sys; sys.dont_write_bytecode = True
import against_author as X, statement_a, statement_b, limit_check
from gen import *
def go(years):
    days = 366 + 365 * (years - 1) + 60; d = dict(R=22, A=1, START_DAY=21184, DAYS=days, N=3, I=1, RUN_TAG=1, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, LATE_FEE_FIRST_MAX=3000, LATE_FEE_REPEAT_MAX=4100); p = Params(1, 21184, days, 3, 1, 1, 3000, 4100, 7)
    NAMES = {**limit_check.life.NAMES, 'LATE_FEE_FIRST_MAX': 'late_fee_first_max', 'LATE_FEE_REPEAT_MAX': 'late_fee_repeat_max'}
    me = X.mine(d); a = statement_a.Model(**d); b = statement_b.Card(statement_b.Params(**{NAMES[k]: v for k, v in d.items()})); t0 = p.START_DAY * D8; late = days - 30; recs = [opening(p, 0, t0 - H, 99_999_999, 1, 10000)]
    for q in range(days + 1):
        T = t0 + q * D8; recs += [tick(T), checkpoint(T, q + 1)] if q % 30 == 0 or q > days - 35 or q < 60 else [tick(T)]
        if q == 19: recs += [auth_decide(p, 0, 0, T + H, 99_999_999, issuer=1), auth_record(p, 0, 0, T + H, 99_999_999, issuer=1), part(p, 0, 0, T + H, 99_999_999, 0, 0, issuer=1)]
        if q == late: recs.append(payment(p, 0, 0, T + H, 99_999_999))
        if q == late + 3: recs.append(fee_credit(p, 0, 1, T + H, 2, 99_999_999, 21184 + 54, 21184 + late))
    for r in recs: me.apply(r); a.push(r); b.push(r)
    g = me.page(0, 1); t = bytes(me.table); print(years, 'years: interest_back', f'{g.interest_back:,}', 'fees_back', f'{g.fees_back:,}', 'owed', f'{me.ledger(0).posted_balance:,}', 'equal to A and B:', t == limit_check.table(a), t == limit_check.table(b), flush=True)
for y in (3, 5): go(y)
