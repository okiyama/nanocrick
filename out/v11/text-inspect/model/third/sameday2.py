"""The smallest case of the same-day hole: four claims on one part, one TICK a day; with the twin that never bought what was credited; and three claims, where the readings never part."""
from sameday import *
def tw(rows, days, rate, x, y): m = st.run(rate, days, [('1 Jan', f'purchase 0 of {x}')] * bool(x) + [('1 Jan', f'purchase 1 of {y}')]); l = m.ledger(0); return l.posted_balance, l.interest_sum
W, D, OK = 'withdrawn', 'denied', 'upheld'
def show4(name, z, vs, days, rest, y=50000, rate=7300, full=False):
    rows, d, q = case(z, vs, days, rate, y=y); r = both(name, rows, d, q, full); print(name, 'days', r[0], 'open', r[1], 'never bought', tw(rows, d, q, rest, y))
show4('A whole 160,000 ', (60000, 60000, 60000, 160000), ((A, '5 Jan', '8 Jan', W, 60000), (U, '10 Jan', '26 Jan', D, 60000), (A, '26 Jan', '5 Feb', W, 60000), (A, '10 Feb', '15 Feb', OK, 160000)), 46, 0, full=True)
show4('B rest 100,000  ', (60000, 60000, 60000, 60000), ((A, '5 Jan', '8 Jan', W, 60000), (U, '10 Jan', '24 Jan', D, 60000), (A, '24 Jan', '5 Feb', W, 60000), (A, '10 Feb', '15 Feb', OK, 60000)), 46, 100000, full=True)
show4('C later, 60 days', (60000, 60000, 60000, 160000), ((A, '5 Jan', '8 Jan', W, 60000), (U, '10 Jan', '5 Feb', D, 60000), (A, '5 Feb', '28 Feb', W, 60000), (A, '4 Mar', '10 Mar', OK, 160000)), 70, 0)
r = random.Random(5); mon = lambda n: f'{n} Jan' if n < 32 else f'{n - 31} Feb' if n < 61 else f'{n - 60} Mar'; n = p = 0; part_ = []
for i in range(400):
    k = 3; rows = [('1 Jan', 'purchase 0 of 160000'), ('1 Jan', 'purchase 1 of 50000')]
    for j in range(k):
        a = r.randrange(2, 40); b = a + r.choice((0, 1, 5, 20)); v_ = r.choice((W, D, OK)); z = r.choice((40000, 60000)); rows += [(mon(a), f'claim {j}: ' + P.format(z, r.choice((A, U)))), (mon(b), f'verdict {j}: {v_} {z}')]
    w = both('', rows, 62, 7300, False); n += 1; p += w[0] != w[1] or bool(HITS)
print('three claims:', n, 'streams, the readings part in', p)
