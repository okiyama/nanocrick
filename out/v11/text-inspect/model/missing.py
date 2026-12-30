"""A payment that nobody credited: claimed and upheld, beside the year in which it arrived. Each day of the payment and of the claim."""
from story import *
import itertools
P = [('1 Jan', 'purchase 0 of 100,000'), ('1 Jan', 'purchase 1 of 50,000')]; C = {'same': 0, 'less': 0, 'more': 0}; ex = []
for pd, cd, vd, full in itertools.product((3, 12, 24), (25, 40), (41, 60), (150000, 90000, 2500)):
    D = lambda n: f'{n if n <= 31 else n - 31 if n <= 60 else n - 60} {"Jan" if n <= 31 else "Feb" if n <= 60 else "Mar"}'
    amt = f'{full:,}'; rows = P + [(D(cd), f'claim 0: payment of {amt} not credited, sent {D(pd)}, statement 1'), (D(vd), f'verdict 0: upheld {amt}')]
    try: a = run(7300, 90, rows)
    except Exception as e: print('cannot', e, rows[2]); break
    b = run(7300, 90, P + [(D(pd), f'payment of {amt}')], R=8); x, y = a.ledger(0).posted_balance, b.ledger(0).posted_balance
    k = 'same' if x == y else 'less' if x < y else 'more'; C[k] += 1
    if k != 'same': ex.append((k, D(pd), D(cd), D(vd), amt, x, y, a.dispute(0, 0).state))
print(C); [print(e) for e in ex[:14]]
