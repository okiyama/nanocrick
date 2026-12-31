"""DISP-122 on case D: the recount of the author's invariants, under both sentences of DISP-138."""
import sameday as sd, stated_v11 as sv, cmp_author as ca, disputes_a as da, disputes_invariants as iv
from cardrules import *; from cardrules.records import *
from sameday4 import rows4
def records(d, days=50):
    rows, _, q = rows4((60000, 80000, 60000, 160000), d); p = Params(A=2, START_DAY=sv.S0, DAYS=days, N=8, I=4, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, D=8); pay = [0]
    ev = [(sv.S0 * DAY_NS, 0, account_open(p, 0, sv.S0 * DAY_NS, 99999999, 1, rate=q))]
    for i in range(1, days + 1): t = (sv.S0 + i) * DAY_NS; ev += [(t, 1, tick(t)), (t, 1, checkpoint(t, i))]
    for t, w in rows: t = sv.when(t + ' 12:00'); ev += [(t, 2, b) for b in sv.build(p, w, t, pay)]
    ev.sort(key=lambda e: e[:2]); return dict(R=11, A=2, START_DAY=sv.S0, DAYS=days, N=8, I=4, D=8, RUN_TAG=77, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7), [e[2] for e in ev]
par, recs = records(('5 Jan', '8 Jan', '10 Jan', '23 Jan', '23 Jan', '27 Jan', '28 Jan', '2 Feb'))
old = iv.History.sums_with; said = {}
def watch(h, a, ds):
    r = old(h, a, ds); m = said['m']
    return r
def run(name):
    m = ca.dc.new_a(par); print(name, 'invariants', ca.dc.judged(par, recs) or 'silent')
    for r in recs: m.push(r)
    print('   account', m.slot(m.L0 if hasattr(m, 'L0') else 3).posted_balance if hasattr(m, 'L0') else '')
run('first sentence')
t = da.takes_over
def open_(e, d): return t(e, d) and not (e.claim_amount == 60000 and d.claim_amount == 80000)
for mod in (da, iv, ca.dc):
    if hasattr(mod, 'takes_over'): mod.takes_over = open_
run('last sentence')
