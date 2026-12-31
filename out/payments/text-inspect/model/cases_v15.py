"""Hand-built cases of the inspector, version 15.   cases_v15.py names | held | variants | attacks"""
import sys
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import interest, minimum_due
from cardrules.pay import *
from random_v15 import opening
H = 3600 * 10 ** 9
class Run:
    """One account, a TICK a day (or each `hours`), records given as (day, hour, bytes or function(model, ts))."""
    def __init__(s, days=130, limit=99_999_999, rate=2400, cyc=1, fees=(3000, 4100), N=40, start=21184, M=Model15, hours=24, **kw):
        s.p = Params15(1, start, days, N, 1, 7, *fees, 7); s.m = M(s.p, **kw); s.t0 = start * DAY_NS; s.ev = []; s.hours = hours; s.n = 0; s.days = days; s.k = 0; s.log = []
        s.m.apply(opening(s.p, 0, s.t0 - H, limit, cyc, rate))
    def at(s, d, h, f): s.k += 1; s.ev.append((s.t0 + d * DAY_NS + int(h * H), s.k, f))
    def buy(s, d, x, h=1):
        n = s.n; s.n += 1; s.at(d, h, lambda m, t: [auth_decide(s.p, 0, n, t, x), auth_record(s.p, 0, n, t, x), part(s.p, 0, n, t, x)])
    def pay(s, d, num, x, h=2, stamp=None): s.at(d, h, lambda m, t: [payment(s.p, 0, num, stamp or t, x(m) if callable(x) else x)])
    def back(s, d, num, x, pd, ph=2, h=3, dt=0): s.at(d, h, lambda m, t: [giveback(s.p, 0, num, t, x, s.t0 + pd * DAY_NS + int(ph * H) + dt)])
    def go(s, watch=None):
        s.ev.sort(key=lambda e: e[:2]); i = 0; t = s.t0 + s.hours * H
        while t <= s.t0 + s.days * DAY_NS:
            while i < len(s.ev) and s.ev[i][0] < t:
                for b in s.ev[i][2](s.m, s.ev[i][0]):
                    o = s.m.apply(b)
                    if o != 'accepted': s.log.append((s.ev[i][0], o))
                i += 1
            s.m.apply(tick(t)); watch and watch(s.m, (t - s.t0) // DAY_NS, t); t += s.hours * H
        return s.m
def st(m): return [(s.new_balance, s.minimum_due, s.late_fee, s.flags) for s in (m.statement(0, c) for c in range(m.ledger(0).cycles_closed))]
def pl(m, n): q = m.pay(0, n); return dict(legs=q.legs, state=q.state, amount=q.amount, refused=(q.refused_count, q.refused_sum), returns_refused=q.returns_refused, marks=q.marks, added=q.interest_added, fee=q.fee_charged, held=q.held)
def names():
    print('-- two payments under number 0, one amount, other times; the second (refused) bounces')
    for w in ((), ('return without time',)):
        r = Run(wrong=w); r.buy(0, 60000); r.pay(1, 0, 10000); r.pay(3, 0, 10000); r.back(5, 0, 10000, 3); m = r.go(); print(w or 'as written', 'balance', m.ledger(0).posted_balance, pl(m, 0))
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.pay(3, 0, 10000); m = r.go(); print('no return at all', m.ledger(0).posted_balance, pl(m, 0))
    print('-- two payments with one stamp and one amount under TWO numbers; number 1 comes back')
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.pay(1, 1, 10000); r.back(5, 1, 10000, 1); m = r.go(); print(m.ledger(0).posted_balance, pl(m, 0), pl(m, 1))
    print('-- the same under ONE number: a copy, credited once; it comes back, and comes back again')
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.pay(1, 0, 10000, h=2); r.back(5, 0, 10000, 1); r.back(6, 0, 10000, 1); m = r.go(); print(m.ledger(0).posted_balance, pl(m, 0))
    print('-- stamp that matches nothing / amount that differs / then the right one still works')
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.back(5, 0, 10000, 1, dt=1); r.back(6, 0, 9999, 1); m = r.go(); print('neither fits', m.ledger(0).posted_balance, pl(m, 0))
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.back(5, 0, 10000, 1, dt=1); r.back(6, 0, 9999, 1); r.back(7, 0, 10000, 1); m = r.go(); print('and the right one', m.ledger(0).posted_balance, pl(m, 0))
    print('-- a return before its payment; a return that waits and a DIFFERENT payment arrives')
    r = Run(); r.buy(0, 60000); r.back(2, 0, 10000, 5); r.pay(5, 0, 10000); m = r.go(); print('before', m.ledger(0).posted_balance, pl(m, 0))
    r = Run(); r.buy(0, 60000); r.back(2, 0, 10000, 5, dt=9); r.pay(5, 0, 10000); r.back(9, 0, 10000, 5); m = r.go(); print('stray first, then right', m.ledger(0).posted_balance, pl(m, 0))
    print('-- returned payment sent again under its number; then its return')
    r = Run(); r.buy(0, 60000); r.pay(1, 0, 10000); r.back(5, 0, 10000, 1); r.pay(8, 0, 10000); r.back(12, 0, 10000, 8); m = r.go(); print(m.ledger(0).posted_balance, pl(m, 0))
    print('-- the 24 HISTORY slots: a payment that comes back on day 59, 60, 61, 62 after its credit')
    base = Run(200); base.buy(0, 60000); b0 = st(base.go())
    for gap in (59, 60, 61, 62):
        r = Run(200); r.buy(0, 60000); r.pay(30, 0, 60000); r.back(30 + gap, 0, 60000, 30); m = r.go(); print(gap, m.ledger(0).posted_balance, pl(m, 0), st(m)[-1], 'never paid', b0[-1])
    print('-- 57 payments in 57 days and all of them back 60 days later')
    r = Run(200); r.buy(0, 60000)
    for d in range(1, 50): r.pay(d, d - 1, 1000); r.back(d + 60, d - 1, 1000, d)
    m = r.go(); g = Run(200); g.buy(0, 60000); q = g.go(); print('fees', sum(x[2] for x in st(m)), sum(x[2] for x in st(q)), 'balances', m.ledger(0).posted_balance, q.ledger(0).posted_balance, 'returned', sum(m.pay(0, n).state == 2 for n in range(49)))
def held():
    print('-- good money that met a bad payment: limit 50,000, 30,000 owed, bad 30,000 on day 2, good 30,000 on day 10, the bad one back on day 12, then a purchase')
    for bad in (True, False):
        out = []; r = Run(100, 50000, 0, fees=(0, 0)); r.buy(0, 30000)
        if bad: r.pay(2, 0, 30000); r.back(12, 0, 30000, 2)
        r.pay(10, 1, 30000); r.go(lambda m, d, t: out.append((d, m.ledger(0).posted_balance, m.auth(0).open_to_buy)))
        print('with the bad payment' if bad else 'without it', [x for x in out if x[0] in (1, 3, 11, 13, 14, 60, 70, 71, 72)])
def whose():
    """Two payments of one cycle come back in one step after a close; one of them cost nothing."""
    print('-- 30,000 bought 1 January, 36.5%; 3 February 1,000 (number 0), 10 February 30,000 (number 1); back on 5 March')
    for which in ((), (0,), (1,), (0, 1)):
        r = Run(100, rate=3650, fees=(0, 0)); r.buy(0, 30000); r.pay(33, 0, 1000); r.pay(40, 1, 30000)
        for n in which: r.back(64, n, (1000, 30000)[n], (33, 40)[n])
        m = r.go(); print('back:', which, 'added on 0:', m.pay(0, 0).interest_added, 'on 1:', m.pay(0, 1).interest_added, 'balance', m.ledger(0).posted_balance)
    print('-- with fees: which payment carries the missed minimum and the fee')
    for which in ((0,), (1,), (0, 1)):
        r = Run(100, rate=3650); r.buy(0, 300000); r.pay(33, 0, 1000); r.pay(40, 1, 300000)
        for n in which: r.back(64, n, (1000, 300000)[n], (33, 40)[n])
        m = r.go(); print('back:', which, [(m.pay(0, n).interest_added, m.pay(0, n).fee_charged, m.pay(0, n).marks) for n in (0, 1)])
def first():
    """Number 0 is credited after number 1; both cross a close and come back in one step: the interest stands on number 0, not on the one credited first."""
    print('-- 30,000 bought 1 January, 36.5%; 3 February 1,000 (number 1), 10 February 29,000 (number 0); both back on 5 March')
    r = Run(100, rate=3650, fees=(0, 0)); r.buy(0, 30000); r.pay(33, 1, 1000); r.pay(40, 0, 29000); r.back(64, 1, 1000, 33); r.back(64, 0, 29000, 40)
    m = r.go(); print('added on 0:', m.pay(0, 0).interest_added, 'on 1:', m.pay(0, 1).interest_added, 'balance', m.ledger(0).posted_balance)
def late():
    """An account opened on day 100 of the run; a program that sums purchases over all closed days of cycle 0 meets days that later ones have overwritten."""
    import types, cardrules.pay as pay
    src = open(pay.__file__).read(); old = "lo = max(first(k0), f - 92)"; assert src.count(old) == 1
    t = types.ModuleType('cardrules.w'); t.__package__ = 'cardrules'; exec(compile(src.replace(old, "lo = first(k0)"), 'w', 'exec'), t.__dict__)
    for name, M in (('with the guard', Model15), ('naive', t.Model15)):
        r = Run(125, rate=3650); r.m = M(r.p); r.ev = []; r.at(100, 1, lambda m, x: [opening(r.p, 0, x, 99_999_999, 1, 3650)])
        r.buy(105, 30000); r.pay(106, 0, 10000); r.back(108, 0, 10000, 106); seen = []
        r.go(lambda m, d, x: seen.append((d, m.ledger(0).interest_sum)) if d in (107, 109, 115, 121) else None); print(name, 'interest_sum by day', seen, 'log', r.log[:3])
def stamp():
    """RULES-WIRE-017 at version 15: the same stream, one payment stamped a nanosecond later."""
    for back in (False, True):
        out = []
        for dt in (0, 1):
            r = Run(60); r.buy(0, 60000); r.at(1, 2, lambda m, t, dt=dt: [payment(r.p, 0, 0, t + dt, 10000)])
            if back: r.back(5, 0, 10000, 1)
            m = r.go(); out.append((m.ledger(0).posted_balance, m.pay(0, 0).state, m.pay(0, 0).paid_ns, r.log))
        print('with a return' if back else 'without a return', out)
if __name__ == '__main__': globals()[sys.argv[1]]()
