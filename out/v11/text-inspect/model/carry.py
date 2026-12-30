"""An account without grace that disputes all it owes: does the amount go on bearing interest (design 8.1)? Interest per statement, 24.99%."""
from story import *
r = [('1 Jan', 'purchase 0 of 100,000'), ('26 Jan', 'claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0'), ('31 Mar', 'verdict 0: denied 100,000')]
for name, rows in (('claimed 26 Jan, denied 31 Mar', r), ('no claim', r[:1])):
    m = run(2499, 125, rows, R=11); print(name, [(f'S{c}', m.statement(0, c).interest_sum, m.statement(0, c).interest_sum * 2499 // 3650000, m.statement(0, c).late_fee, m.statement(0, c).flags) for c in range(m.ledger(0).cycles_closed)], 'balance', m.ledger(0).posted_balance)
