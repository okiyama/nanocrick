import sys, back
from back import *
s = int(sys.argv[1]); par, rows, bounced, g = drawn(s, int((sys.argv + [0] * 4)[3]))
fin = int(sys.argv[2]) if len(sys.argv) > 2 else 999
bounced = [(i, t) for i, t in bounced if t < g.END_NS]
gone = {i for i, t in bounced} | {i + 1 for i, t in bounced}
m, w = M(**par), M(**par)
for x, sk in ((m, ()), (w, gone)):
    for t, e in events(rows, g, sk):
        if (t - g.START_NS) // DAY_NS <= fin: x.push(e)
for c in range(m.ledger(0).cycles_closed):
    p, q = m.seen(0, c), w.statement(0, c)
    print(c, 'real', m.statement(0, c).interest_sum, 'due', p.due_day - 21183, *[(f, getattr(p, f), getattr(q, f)) for f in ('interest_sum', 'new_balance', 'flags', 'payments')], 'missing', m.known(0, c, 'missing'), w.known(0, c, 'missing'), 'paid', m.book(0).paid(c), w.book(0).paid(c))
for d in range(21_184, m.last):
    (s1, k), (s2, _) = m.figure(0, d), w.figure(0, d)
    a = [(getattr(z, f'balance{k}'), getattr(z, f'purchases{k}')) for z in (s1, s2)]
    if a[0] != a[1]: print(d - 21183, a, end=' ')
print()
for d in m.disputes(0): print({f: getattr(d, f) for f in ('state', 'reason', 'disputed', 'credited', 'shown_on', 'opened_on', 'closed_cycle', 'credited_on', 'marks', 'interest_credited')})
b, c = m.book(0), w.book(0)
n = m.ledger(0).cycles_closed
print('J', [(b.J(i, n), c.J(i, n)) for i in range(n)], 'S', [(b.S(i, n), c.S(i, n)) for i in range(n)], 'B', [(b.B(i, n), c.B(i, n), b.B(i, i), c.B(i, i)) for i in range(n)])
