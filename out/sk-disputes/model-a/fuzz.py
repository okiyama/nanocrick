"""Random short worlds; after every TICK the invariants DV1 to DV13 and the lines of version 3 that read req() are checked.
Also DISP-008: a stream without dispute legs under R = 3 and R = 4."""
import random, sys, collections
from scenario import *
def world(seed, dist=True):
    r = random.Random(seed); D = r.choice([1, 2, 3, 5]); N = r.choice([2, 3, 5])
    days = r.choice([62, 130, 200, 366]); sd = eday(2027, r.randint(1, 12), r.randint(1, 28))
    p = Params(A=1, START_DAY=sd, DAYS=days, N=N, D=D, LATE_FEE_FIRST=r.choice([3000, 0, 65535]), LATE_FEE_REPEAT=r.choice([4100, 0, 1]))
    h = 3600 * 10**9; t0 = p.START_NS; rt = lambda lo=0: t0 + r.randint(int(lo), days * 24 - 1) * h + r.randint(0, 3599) * 10**9
    ev = [(t0 - h, 'open', 0, r.choice([10**6, 10**8 - 1]), r.randint(1, 28))]
    if r.random() < .05: ev = []
    amt = lambda: r.choice([1, 2500, 2600, 30000, 250100, 600000, r.randint(1, 10**6)])
    for n in range(N): ev.append((t0 + r.randint(0, days * 24 // r.choice([1, 4, 20]) - 1) * h, 'buy', 0, n, amt()))
    for _ in range(r.randint(0, 8)): ev.append((rt(), 'pay', 0, amt()))
    if dist:
        for k in range(D):
            for _ in range(r.choice([1, 1, 2])):
                t = rt(); ev.append((t, 'claim', 0, k, r.randrange(N), amt(), r.choice([1, 3])))
                if r.random() < .7: ev.append((min(p.END_NS - 1, t + r.randint(-5, 100) * 24 * h), 'verdict', 0, k, r.choice([1, 1, 2]), amt()))
    ev = [e for e in ev if e[0] >= p.OPEN_NS]
    gaps = [(a := rt(), a + r.randint(1, 100) * 24 * h) for _ in range(r.choice([0, 0, 1, 3]))]
    return p, ev, r.choice([24, 24, 5, 7]), gaps
if __name__ == '__main__':
    n = int(sys.argv[1]); st = collections.Counter(); fails = collections.Counter()
    for seed in range(n):
        p, ev, h, gaps = world(seed)
        try:
            m = Run(p, ev, h, gaps).end()
            for q in m.disputes(0): st[q.state] += 1; st['fee'] += q.fee_credited > 0
        except AssertionError as e:
            k = str(e)[:60] if 'neg' in str(e) else e.args[0][1][0][0]
            fails[k] += 1
            if fails[k] < 4: print(seed, e)
        p, ev, h, gaps = world(seed, False)
        a = Run(p, ev, h, gaps).end(); p3 = Params(**{k: getattr(p, k) for k in 'A START_DAY DAYS N I RUN_TAG LATE_FEE_FIRST LATE_FEE_REPEAT'.split()}, R=3)
        b = Run(p3, ev, h, gaps).end()
        x, y = bytearray(a.image()), b.image(); assert not any(x[len(y):]); x = x[:len(y)]
        for i in range(p.P0, p.D0): x[64*i+51] = 0
        assert x == y, seed
    print(st, fails)
