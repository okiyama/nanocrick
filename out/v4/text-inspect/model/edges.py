#!/usr/bin/env python3
"""Cases the examples do not cover, and random streams judged by the invariants (V22 is computed from the ingress, not from the slot)."""
import random, sys
from streams import *
P = lambda **k: Params(2, 21184, k.get('days', 60), 4, 4, 1, k.get('first', 3000), k.get('rep', 4100))
OPEN0 = [(0, at(21183, 23), 1_000_000, 1)]
def J(d, h=12, mi=10, s=0): return at(21183 + d, h, mi, s)
def go(R, pays, days=60, purchase=600_000):
    p = P(days=days); y = [(0, n, x, t, 'after') for n, x, t in pays]
    r = Run(R, p, stream(p, OPEN0, [(0, 0, 21184, purchase)], y)); assert not r.violations, r.violations[:2]
    return r
def show(title, pays, days=60):
    print(title)
    for R in (3, 2):
        r = go(R, pays, days)
        for t, n, tb in r.pays:
            f = r.fields(tb, 3); print(f'  R={R} day {t // DAY_NS - 21183:3} number {n:6}: window {f["payments_window"]:>10} next {f["payment_next"]:6}' + (f' owed {f["payments_owed"]:05b}' if R == 3 else ''))
        l = r.m.ledger(0); print(f'  R={R} end: ' + '; '.join(f'S{c} payments {s.payments} fee {s.late_fee} new {s.new_balance} min {s.minimum_due} flags {s.flags}' for c in range(l.cycles_closed) for s in [r.m.statement(0, c)][:1]) + f'; ledger cycle_payments {l.cycle_payments} past_due {l.past_due} fee {l.cycle_late_fee} posted {l.posted_balance}')
if __name__ == '__main__':
    show('E1 boundary: 5 below taken, 6 below lost, with nothing between', [(8, 1000, J(10)), (3, 2000, J(10, 12, 20)), (2, 4000, J(10, 12, 30))])
    show('E2 first number is 4: only four numbers can be owed', [(4, 1000, J(10)), (0, 2000, J(10, 12, 20))])
    show('E3 number 2 never comes, then falls out of reach across two cycles', [(0, 6000, J(10)), (1, 6000, J(20)), (3, 6000, J(40)), (8, 6000, J(45)), (2, 9000, J(46)), (7, 500, J(47))], 91)
    show('E4 two owed numbers, either order, in different windows, one after the close', [(2, 6000, J(10)), (1, 1000, J(20)), (0, 2000, J(33))])
    show('E5 the same, other order', [(2, 6000, J(10)), (0, 2000, J(20)), (1, 1000, J(33))])
    show('E6 late payment after a cycle close and after the next due test', [(1, 1000, J(10)), (0, 6000, J(57))])
    show('E7 repeat of a number that has fallen out of reach, of a lost one, and of the highest', [(0, 6000, J(10)), (9, 10, J(11)), (0, 77, J(12)), (3, 88, J(13)), (3, 88, J(14)), (9, 99, J(15))])
    show('E8 a lost number stays lost, also with another amount, and its bit never comes back', [(9, 10, J(10)), (3, 1, J(11)), (3, 2, J(12)), (4, 5, J(13)), (4, 5, J(14))])
    show('E9 greatest amounts and the greatest numbers', [(65_529, 99_999_999, J(10)), (65_534, 99_999_999, J(10, 12, 20)), (65_529, 1, J(10, 12, 30)), (65_530, 99_999_999, J(10, 12, 40))])
    print('E10 payments to an account that is not open, and before its opening')
    m = Model(3, P())
    for n in (3, 1): m.apply(payment(m.p, 1, n, at(21184), 500))
    m.apply(tick(m.START_NS)); print('  ', m.ledger(1).fields(), 'open_to_buy', m.auth(1).open_to_buy)
    print('E11 all 65,535 numbers in one window, each block of six backwards, 99,999,999 cents each')
    m = Model(3, P()); l = m.ledger(0)
    order = [q for b in range(0, 65_535, 6) for q in range(min(b + 5, 65_534), b - 1, -1)]
    for q in order: m._payment(0, q, 99_999_999)
    print('   payments_window', l.payments_window, '= 65,535 x MAX_AMOUNT:', l.payments_window == 65_535 * 99_999_999, 'owed', l.payments_owed, 'next', l.payment_next, 'below 2^43:', l.payments_window < 1 << 43)
    m = Model(3, P()); m._payment(0, 65_534, 1); m.ledger(0).payments_window = 65_534 * 99_999_999
    m._payment(0, 65_530, 99_999_999); print('   bits beside a sum near its greatest: window', m.ledger(0).payments_window, 'owed', f'{m.ledger(0).payments_owed:05b}')
    print('E12 T6b with payment 0 before payment 1: fee', go(3, [(0, 6000, J(10)), (1, 1000, J(10, 12, 20))]).m.statement(0, 1).late_fee)
    print('E13 number 65,535 is dead-lettered:', Model(3, P()).apply(payment(P(), 0, 65_535, at(21184), 1)), '; a payment at R = 1:', Model(1, P()).apply(payment(P(), 0, 0, at(21184), 1)))
    # random streams
    rnd = random.Random(20261229); viol = eq23 = n23 = n12 = eq12 = cp = 0; took = lost = 0
    for it in range(1500):
        days = rnd.choice((60, 91, 140)); start = 21184 + rnd.randrange(400)
        p = Params(2, start, days, 3, 4, 1, rnd.choice((0, 3000, 65_535, 700)), rnd.choice((0, 4100, 65_535, 900)))
        ascending = rnd.random() < .35; ev = []
        for a in (0, 1):
            t0 = at(start - 1, 23) if rnd.random() < .8 else at(start, 0) + rnd.randrange(days * DAY_NS)
            ev.append((t0, 2, account_open(p, a, t0, rnd.choice((1_000_000, 50_000)), rnd.randint(1, 28))))
            for n in range(3):
                t = at(start) + rnd.randrange(days * DAY_NS); x = rnd.choice((100, 30_000, 600_000))
                ev += [(t, 2, auth_decide(p, a, n, t, x)), (t, 2, auth_record(p, a, n, t, x))]
                if rnd.random() < .8: t2 = min(t + rnd.randrange(DAY_NS), p_end := at(start + days) - 1); ev.append((t2, 2, clearing(p, a, n, t2, rnd.choice((x, x + 5)))))
            hi = -1
            for t in sorted(at(start) + rnd.randrange(days * DAY_NS) for _ in range(rnd.randrange(14))) :
                num = rnd.choice((hi + 1, hi + 1, max(hi, 0))) if ascending else max(0, hi + rnd.choice((1, 1, 2, 3, 5, 6, 7, 0, -1, -2, -4, -5, -6)))
                hi = max(hi, num); ev.append((t, 2, payment(p, a, num, t, rnd.choice((1, 2500, 6000, 50_000)))))
        ep = 0; drop = rnd.choice((0, 0, .3, .8))
        for d in range(days + 1):
            for h in (0, 8, 16):
                if d == days and h: break
                if d not in (0, days) and rnd.random() < drop: continue
                t = at(start + d, h); ev.append((t, 0, tick(t)))
                if h == 0 or rnd.random() < .1: ep += 1; ev.append((t, 1, None))
        for _ in range(4): ev.append((at(start) + rnd.randrange(days * DAY_NS), 3, None))       # barriers that are not clean
        ev.sort(key=lambda x: x[:2]); ep = 0; recs = []
        for t, k, b in ev:
            if b is None: ep += 1; b = checkpoint(t, ep)
            recs.append(b)
        ms = {}
        for R in (1, 2, 3):
            m = ms[R] = Model(R, p); ck = Checker(); ds = False
            for r in recs:
                if m.apply(r) == 'checkpoint':
                    cp += 1; b = ck.check(m)
                    if b: viol += 1; print('VIOLATION', it, R, b) if viol < 10 else None
        m3 = ms[3]
        for a in (0, 1):
            seen, hi = set(), -1
            for n, x in m3.payments_seen.get(a, []): took += n < hi and n not in seen and hi - n <= 5; lost += n < hi and n not in seen and hi - n > 5; seen.add(n); hi = max(hi, n)
        fees = any(m3.statement(a, c).flags for a in (0, 1) for c in range(m3.C)) or any(m3.ledger(a).past_due for a in (0, 1))
        if ascending and (not fees or p.LATE_FEE_FIRST == p.LATE_FEE_REPEAT == 0): n23 += 1; eq23 += ms[2].table == m3.table
    print(f'random: 1500 streams, {cp} barriers, {viol} with a violation; taken out of turn {took}, lost {lost}; R=2 and R=3 equal where section 1 says so: {eq23} of {n23}')
