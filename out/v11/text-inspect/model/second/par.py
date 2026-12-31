"""One claim withdrawn, then two claims for different errors open at the same time about parts of the same money; one of the two is denied. Beside the year in which only the credited amount was never bought."""
from story import *
P0 = ('1 Jan', 'purchase 0 of 160,000'); P1 = ('1 Jan', 'purchase 1 of 50,000')
c0 = [('5 Jan', 'claim 0: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0'), ('5 Feb', 'verdict 0: withdrawn 100,000')]
A = ('10 Feb', 'claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0'); B = ('10 Feb 13:00', 'claim 2: purchase 0, 100,000, not as agreed, posted 1 Jan, statement 0')
def ends(x, y): return [('15 Feb', x), ('19 Feb', y)]
u1, d1, u2, d2 = 'verdict 1: upheld 60,000', 'verdict 1: denied 60,000', 'verdict 2: upheld 100,000', 'verdict 2: denied 100,000'
def tw(x): return run(7300, 50, [('1 Jan', f'purchase 0 of {x:,}'), P1] if x else [P1], R=8).ledger(0)
for name, e, left in (('1 upheld, then 2 upheld', ends(u1, u2), 0), ('2 upheld, then 1 upheld', ends(u2, u1), 0), ('1 denied, then 2 upheld', ends(d1, u2), 60000), ('2 upheld, then 1 denied', ends(u2, d1), 60000), ('1 upheld, then 2 denied', ends(u1, d2), 100000), ('2 denied, then 1 upheld', ends(d2, u1), 100000), ('only claim 2, upheld', [('19 Feb', u2)], 60000)):
    rows = [P0, P1] + c0 + ([A] if 'only' not in name else []) + ([B if 'only' not in name else ('10 Feb 13:00', B[1])]) + e
    if 'only' in name: rows = [(t, w.replace('claim 2', 'claim 1').replace('verdict 2', 'verdict 1')) for t, w in rows]
    m = run(7300, 50, rows); l = m.ledger(0); t = tw(left)
    print(f'{name:28} balance {l.posted_balance} sum {l.interest_sum} grace {l.grace} | without the {160000 - left:,}: {t.posted_balance} sum {t.interest_sum} grace {t.grace} |', [(m.dispute(0, k).fee_credited, m.dispute(0, k).interest_credited) for k in range(3)])
