import sys, back2
from back2 import *
s, fin = int(sys.argv[1]), int(sys.argv[2])
par, recs = ns['drawn'](s, 15)
m, w = M(**par), M(**par)
for x in recs:
    if int.from_bytes(x[8:16], 'little') <= m.START_NS + fin * DAY_NS: m.push(x)
ys = [n for n, y in m.places(0) if y.state == RETURNED]
for x in recs:
    if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in [m.M0 + n for n in ys]: continue
    if int.from_bytes(x[8:16], 'little') <= m.START_NS + fin * DAY_NS: w.push(x)
D = 21183
for c in range(m.ledger(0).cycles_closed):
    p, q = m.seen(0, c), w.seen(0, c)
    print(c, 'cut', p.cut_day - D, 'due', p.due_day - D, *[(f, getattr(p, f), getattr(q, f)) for f in ('interest_sum', 'new_balance', 'flags')], 'printed', m.statement(0, c).new_balance, 'missing', m.known(0, c, 'missing'), w.known(0, c, 'missing'), 'paid', m.book(0).paid(c), w.book(0).paid(c))
for d in range(max(21_184, m.last - 90), m.last):
    (s1, k), (s2, _) = m.figure(0, d), w.figure(0, d)
    a = [(getattr(z, f'balance{k}'), getattr(z, f'purchases{k}')) for z in (s1, s2)]
    if a[0] != a[1]: print(d - D, a, end=' ')
print()
for d in m.disputes(0): print({f: getattr(d, f) for f in ('state', 'reason', 'disputed', 'refunded', 'credited', 'shown_on', 'opened_on', 'closed_cycle', 'credited_on', 'marks', 'approval_slot')})
for r in m.refunds(0):
    if r.state: print({f: getattr(r, f) for f in ('state', 'refund_amount', 'debit', 'new_part', 'marks', 'credited_cycle', 'taken_back_cycle', 'approval_slot')}, r.credited_day - D, r.taken_back_day - D)
for n, y in m.places(0):
    if y.state: print('pay', n, y.amount, 'state', y.state, y.credited_day - D, y.returned_day - D, y.credited_cycle, y.interest_added)
b, c = m.book(0), w.book(0); n = m.ledger(0).cycles_closed
print('J', [(b.J(i, n), c.J(i, n)) for i in range(n)], 'S', [(b.S(i, n), c.S(i, n)) for i in range(n)], 'B', [(b.B(i, n), c.B(i, n), b.B(i, i), c.B(i, i)) for i in range(n)])
