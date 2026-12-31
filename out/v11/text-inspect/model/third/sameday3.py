"""sameday3.py N DAYS: the money cases of the same-day hole in a year of DAYS days, beside the twin that never bought what was credited."""
from sameday import *
def tw(rows, days, rate, x, y): m = st.run(rate, days, [('1 Jan', f'purchase 0 of {x}')] * bool(x) + [('1 Jan', f'purchase 1 of {y}')]); l = m.ledger(0); return l.posted_balance, l.interest_sum
mon = lambda n: f'{n} Jan' if n < 32 else f'{n - 31} Feb' if n < 61 else f'{n - 60} Mar'
if __name__ == '__main__':
    N, D = int(sys.argv[1]), int(sys.argv[2]); r = random.Random(3); hit = []; n = more = 0
    for i in range(N):
        a = 5; b = 8; c = 10; s = r.randrange(11, D - 8); e = s + r.randrange(0, 12); f = e + r.randrange(1, 6); g = f + r.randrange(0, 6)
        if g > D - 2: continue
        z = [60000, r.choice((40000, 60000, 80000)), r.choice((60000, 80000)), r.choice((60000, 80000, 100000, 160000))]
        rows, d, q = case(z, [(A, mon(a), mon(b), 'withdrawn', z[0]), (U, mon(c), mon(s), 'denied', z[1]), (A, mon(s), mon(e), 'withdrawn', z[2]), (A, mon(f), mon(g), 'upheld', z[3])], days=D)
        n += 1; w = both('', rows, d, q, False)
        if w[0] != w[1]: t = tw(rows, d, q, 160000 - z[3], 50000); hit.append((w[0][0] - w[1][0], w[0][1] - w[1][1], w, t, z, (s, e, f, g))); more += w[0][0] > t[0]
    print(n, 'streams', len(hit), 'part', sum(1 for h in hit if h[0]), 'in the balance; by the marks more than the twin', more)
    hit.sort(); [print(h) for h in hit[:4] + hit[-4:]]
