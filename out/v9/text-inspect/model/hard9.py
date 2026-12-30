"""The hard places in figures: small accounts under the text's reading and rival readings of a refund."""
import sys; sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import *
D0 = 21184; H = 3600 * 10 ** 9            # 2028-01-01
class Rival(Model):
    how = 'text'
    def _credit(m, a, S, p):
        before = [r.o for r in (m.refund(a, k) for k in range(m.F)) if r.legs and not r.state]
        super()._credit(a, S, p)
        l = m.ledger(a); c = l.cycles_closed
        for k in range(m.F):
            r = m.refund(a, k)
            if r.o not in before: continue
            if m.how == 'newest' and r.approval_slot:
                q = m.slot(r.approval_slot); L = q.last_cycle_posted if q.last_cycle == c else 0
                Tn = sum(d.new_part for d in (m.refund(a, j) for j in range(m.F)) if d.state and d.o != r.o and d.approval_slot == r.approval_slot and d.credited_cycle == c)
                r.new_part = max(0, min(r.refund_amount, L - Tn))
            if m.how == 'payment': l.cycle_payments += r.refund_amount
    def left(m, a, c, late_too=True):
        if m.how in ('nothing', 'payment'): return max(0, m.statement(a, c).new_balance)
        return super().left(a, c, late_too)
def run(how, ev, days=70, skip=(), F=8, step=12, first=3000, repeat=4100, rec=None):
    p = Params(1, D0, days, 16, 1, 7, first, repeat, 60, F); m = Rival(9, p); m.how = how
    r = [(D0 * DAY_NS + 60 * 10 ** 9, 5, account_open(p, 0, D0 * DAY_NS + 60 * 10 ** 9, 5_000_000, 1))]; k = 0
    for h in range(0, days * 24 + 1, step):
        t = D0 * DAY_NS + h * H
        if h / 24 + 1 not in skip: k += 1; r.append((t, 0, tick(t, k)))
    req = set()
    for i, e in enumerate(ev):
        t = int(D0 * DAY_NS + (e[1] - 1) * 86400) if 0 else D0 * DAY_NS + int(round((e[1] - 1) * 86400)) * 10 ** 9
        if e[0] == 'buy':                        # ('buy', day, n, amount[, part, more])
            pt, more = (e[4], e[5]) if len(e) > 4 else (0, 0)
            r.append((t, 9 + i, globals()['part'](p, 0, e[2], t, e[3], pt, more)))
        if e[0] == 'ref': r.append((t, 9 + i, refund(p, 0, e[2], t, e[3], p.approval(0, e[4]) if e[4] is not None else 0)))
        if e[0] == 'pay': r.append((t, 9 + i, payment(p, 0, e[2], t, e[3])))
    r.sort(key=lambda x: x[:2])
    for x in r:
        o = m.apply(x[2]); assert not isinstance(o, tuple), (o, x[:2])
    return m
def st(m, c):
    z = m.statement(0, c); return dict(bal=z.new_balance, min=z.minimum_due, missed=z.flags & 1, fee=z.late_fee, pay=z.payments)
if __name__ == '__main__':
    cases = [
     ('A1 all of the statement returned', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 60000, 0)]),
     ('A2 580 of 600 returned', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 58000, 0)]),
     ('A3 half returned', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 30000, 0)]),
     ('A4 a new purchase returned', [('buy', 1.4, 0, 60000), ('buy', 5.4, 1, 60000), ('ref', 10.4, 0, 60000, 1)]),
     ('A5 as A4 without the link', [('buy', 1.4, 0, 60000), ('buy', 5.4, 1, 60000), ('ref', 10.4, 0, 60000, None)]),
     ('A6 25 returned, nothing paid', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 2500, 0)]),
     ('A7 in credit: 700 back for 600', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 70000, 0)]),
     ('A8 small bill 20.00, 15.00 back, 5.00 paid', [('buy', 1.4, 0, 2000), ('ref', 10.4, 0, 1500, 0), ('pay', 12.4, 0, 500)]),
     ('A9 all returned the day after the due day', [('buy', 1.4, 0, 60000), ('ref', 25.4, 0, 60000, 0)]),
     ('A10 all returned in the last window of the due day', [('buy', 1.4, 0, 60000), ('ref', 24.9, 0, 60000, 0)]),
     ('A11 old returned, a new purchase of 100 kept', [('buy', 1.4, 0, 60000), ('buy', 5.4, 1, 10000), ('ref', 10.4, 0, 60000, 0)]),
     ('A12 paid in full, then returned', [('buy', 1.4, 0, 60000), ('pay', 8.4, 0, 60000), ('ref', 10.4, 0, 60000, 0)]),
     ('A13 new purchase of 25 with 5 shipping', [('buy', 1.4, 0, 2500), ('buy', 5.4, 1, 2500), ('ref', 10.4, 0, 3000, 1)]),
     ('A14 H8: first parcel (120 old) back', [('buy', 1.4, 0, 12000, 0, 1), ('buy', 3.4, 0, 18000, 1, 0), ('ref', 10.4, 0, 12000, 0)]),
     ('A15 H9: second parcel (180 new) back', [('buy', 1.4, 0, 12000, 0, 1), ('buy', 3.4, 0, 18000, 1, 0), ('ref', 10.4, 0, 18000, 0)]),
     ('A16 200 of the order back', [('buy', 1.4, 0, 12000, 0, 1), ('buy', 3.4, 0, 18000, 1, 0), ('ref', 10.4, 0, 20000, 0)]),
     ('A17 the refund before its purchase posts', [('buy', 1.4, 0, 60000), ('ref', 4.4, 0, 60000, 1), ('buy', 6.4, 1, 60000)]),
     ('A18 old purchase returned twice in one step', [('buy', 1.4, 0, 60000), ('ref', 10.4, 0, 30000, 0), ('ref', 10.4, 1, 30000, 0)]),
    ]
    print(f"{'account':46} {'owed at due':>11} | " + ' | '.join(f'{h:>16}' for h in ('text', 'payment', 'nothing', 'newest')))
    for name, ev in cases:
        row = []
        for how in ('text', 'payment', 'nothing', 'newest'):
            m = run(how, ev, 40); s1 = st(m, 1); row.append(f"fee {s1['fee']:5} miss {s1['missed']}"[:20])
        z = st(run('text', ev, 40), 0)
        l = run('text', [e for e in ev if e[1] < 25], 24).ledger(0); owed = l.posted_balance - l.cycle_late_fee
        print(f"{name:46} {owed:11} | " + ' | '.join(f'{x:>16}' for x in row))
    # past due: with fees at 0 the mark shows alone
    print('repeat every month: buy 600 and return it, original debt 600')
    for link in (True, False):
        for how in ('text', 'payment', 'nothing'):
            ev = [('buy', 1.4, 0, 60000)]; k = 0
            for mth, d in enumerate((5.4, 36.4, 65.4, 96.4, 126.4)):
                ev += [('buy', d, mth + 1, 60000), ('ref', d + 3, mth, 60000, mth + 1 if link else None)]
            m = run(how, ev, 155); print('link' if link else 'no link', how, [(st(m, c)['bal'], st(m, c)['min'], st(m, c)['missed'], st(m, c)['fee']) for c in range(5)])
