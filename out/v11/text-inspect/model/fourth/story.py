"""Small stories written as the examples are: story(rate, days, rows) -> model; show() prints it.  Also the twin at version 8."""
import sys
sys.dont_write_bytecode = True
import stated_v11 as sv
from cardrules import *
from cardrules.records import *
def run(rate, days, rows, start=sv.S0, R=11, fees=(3000, 4100), cyc=1, drop=(), gap=None, year=2028, watch=None):
    p = Params(A=2, START_DAY=start, DAYS=days, N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=fees[0], LATE_FEE_REPEAT=fees[1], HOLD_DAYS=7, D=8); pay = [0]
    ev = [(start * DAY_NS, 0, account_open(p, 0, start * DAY_NS, 99999999, cyc, rate=rate))]
    for i in range(1, days + 1):
        t = (start + i) * DAY_NS
        if gap and gap[0] <= i < gap[1]: continue
        ev += [(t, 1, tick(t)), (t, 1, checkpoint(t, i))]
    for t, w in rows:
        if w in drop: continue
        t = sv.when(t if ':' in t else t + ' 12:00')
        w, _, z = w.partition(', stamped '); ev += [(t, 2, b) for b in sv.build(p, w, sv.when(z) if z else t, pay)] if not (R < 11 and w[:5] in ('claim', 'verdi')) else []
    ev.sort(key=lambda e: e[:2]); m = Model(R, p); log = {}
    for t, _, b in ev:
        o = m.apply(b); assert not isinstance(o, tuple), o
        if o == 'tick': log[t // DAY_NS - start] = dict(m.ledger(0).fields(), ds=R > 8 and [(m.dispute(0, k).state, m.dispute(0, k).fee_credited, m.dispute(0, k).interest_credited) for k in range(p.D)])
        if watch and o == 'tick': watch(m, t // DAY_NS)
    m.log = log; return m
def show(m, name=''):
    print('--', name)
    for c in range(m.ledger(0).cycles_closed):
        s = m.statement(0, c); print(f'  S{c} new {s.new_balance} min {s.minimum_due} pay {s.payments} fee {s.late_fee} sum {s.interest_sum} int {s.interest_sum * m.auth(0).rate // 3650000} flags {s.flags}')
    for k in range(m.p.D if m.R > 8 else 0):
        s = m.dispute(0, k)
        if s.legs: print(f'  D{k} state {s.state} disputed {s.disputed} credited {s.credited} fee {s.fee_credited} interest {s.interest_credited} marks {s.marks} opened {sv.civil(s.opened_on + m.p.START_DAY)[1:]} cycle {s.closed_cycle}')
    l = m.ledger(0); print(f'  LEDGER posted {l.posted_balance} sum {l.interest_sum} grace {l.grace} fee {l.cycle_late_fee} past_due {l.past_due}')
