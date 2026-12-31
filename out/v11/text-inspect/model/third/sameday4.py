"""The case for the report, D: by hand, by both sentences, by the author's two models; and D2, the same with one step over several days."""
import sameday as sd, stated_v11 as sv, story as st, cmp_author as ca
from cardrules import *; from cardrules.records import *
A, U = sd.A, sd.U
def rows4(z, d): return sd.case(z, [(A, d[0], d[1], 'withdrawn', z[0]), (U, d[2], d[3], 'denied', z[1]), (A, d[4], d[5], 'withdrawn', z[2]), (A, d[6], d[7], 'upheld', z[3])], days=50)
def go(name, z, d, gap=None):
    rows, days, q = rows4(z, d); run0 = st.run
    # steps: the day of the first TICK at or after a record, TICKs of the gap left out
    def step(t):
        i = -(-sv.when(t + ' 12:00') // DAY_NS) - sv.S0
        return gap[1] if gap and gap[0] <= i < gap[1] else i
    cl = [dict(k=k, cs=step(d[2 * k]), vs=step(d[2 * k + 1])) for k in range(4)]; tg = sd.together(cl)
    class Any(dict):
        def get(s, k, d=None): return tg
    for mode in ('days', 'open'):
        sd.MODE[0] = mode; sd.HITS.clear(); sd.SEEN = Any(); m = run0(q, days, rows, gap=gap); l = m.ledger(0)
        print(name, 'first sentence' if mode == 'days' else 'last sentence ', l.posted_balance, l.interest_sum, [(m.dispute(0, k).state, m.dispute(0, k).marks, m.dispute(0, k).fee_credited, m.dispute(0, k).interest_credited) for k in range(4)], [(m.statement(0, c).interest_sum, m.statement(0, c).late_fee) for c in range(2)], sorted(set(sd.HITS)))
    p = Params(A=2, START_DAY=sv.S0, DAYS=days, N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8); pay = [0]; ev = [(sv.S0 * DAY_NS, 0, account_open(p, 0, sv.S0 * DAY_NS, 99999999, 1, rate=q))]
    for i in range(1, days + 1):
        t = (sv.S0 + i) * DAY_NS
        if not (gap and gap[0] <= i < gap[1]): ev += [(t, 1, tick(t)), (t, 1, checkpoint(t, i))]
    for t, w in rows: t = sv.when(t + ' 12:00'); ev += [(t, 2, b) for b in sv.build(p, w, t, pay)]
    ev.sort(key=lambda e: e[:2]); par = dict(R=11, A=2, START_DAY=sv.S0, DAYS=days, N=8, I=4, D=8, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7); recs = [e[2] for e in ev]
    sd.MODE[0] = 'days'; print('   author\'s models against my first sentence:', ca.run(par, recs) or 'equal', '| invariants', ca.dc.judged(par, recs) or 'silent')
    sd.MODE[0] = 'open'; print('   against my last sentence:', (ca.run(par, recs) or ['equal'])[:4])
go('D ', (60000, 80000, 60000, 160000), ('5 Jan', '8 Jan', '10 Jan', '23 Jan', '23 Jan', '27 Jan', '28 Jan', '2 Feb'))
go('D2', (60000, 80000, 60000, 160000), ('5 Jan', '8 Jan', '10 Jan', '21 Jan', '23 Jan', '27 Jan', '28 Jan', '2 Feb'), gap=(21, 25))
go('D3', (60000, 80000, 60000, 160000), ('5 Jan', '8 Jan', '10 Jan', '21 Jan', '23 Jan', '27 Jan', '28 Jan', '2 Feb'))
m = st.run(7300, 50, [('1 Jan', 'purchase 1 of 50000')]); l = m.ledger(0); print('without the purchase', l.posted_balance, l.interest_sum)
