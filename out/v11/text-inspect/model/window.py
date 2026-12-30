"""Six statements back: a stream that tells a window of seven statements from the text's (DISP-088). No example of the text and none of its streams does."""
import cardrules.v11 as v
from story import *
def with_window(n):
    v.Book.V = lambda b, i, t: b.m.p.LATE_FEE_REPEAT if any(b.K(j, t) for j in range(max(0, i - n), i)) else b.m.p.LATE_FEE_FIRST
seven = [('1 Jan', 'purchase 0 of 500,000'), ('5 Feb', 'payment of 503,000'), ('20 Mar', 'purchase 1 of 500,000'), ('20 Jul', 'purchase 2 of 500,000'),
         ('5 Sep', 'claim 0: purchase 1, 500,000, unauthorized, posted 20 Mar, statement 3'), ('10 Sep', 'verdict 0: upheld 500,000')]
for n in (6, 7):
    with_window(n); m = run(0, 265, seven); d = m.dispute(0, 0); print('window', n, '| state', d.state, 'fees back', d.fee_credited, 'balance', m.ledger(0).posted_balance, 'fees charged', [m.statement(0, c).late_fee for c in range(m.ledger(0).cycles_closed)])
with_window(6); m = run(0, 265, seven, R=8, drop=(seven[2][1],)); print('without the purchase: balance', m.ledger(0).posted_balance)
