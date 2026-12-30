#!/usr/bin/env python3
"""A program that comes back from every restart with network_next 0: how many well-formed years show it, with the levelling at the first TICK and at every TICK."""
import sys, random
from yearmodel import *
H = 3600 * 10 ** 9
def make(seed, rate):
    z = random.Random(f'wf {seed} {rate}'); A = z.choice((2, 4, 8)); days = z.choice((4, 10, 30)); step = z.choice((6, 12, 24)); each = z.random() < .5
    p = Params(A=A, START_DAY=21184, DAYS=days, N=60, I=4, RUN_TAG=2, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=7, STANDIN_TIMER_MS=2000, STANDIN_MAX_AMOUNT=20000, STANDIN_DAY_SUM=50000, STANDIN_DAY_COUNT=5)
    t0 = p.START_DAY * DAY_NS; recs = [account_open(p, a, t0 - 2 * H, z.choice((5000, 100000)), z.randint(1, 28)) for a in range(A)]; ticks = list(range(0, days * 24 + 1, step))
    cps = [h for h in ticks if each or h % 24 == 0]; E = z.randrange(1, len(cps)); nx = [0] * A; silent = [False] * 4; ep = 0; lo = -1
    for h in ticks:
        for q in sorted(z.uniform(lo, h) for _ in range(int(z.expovariate(1 / (rate * A * (h - lo) / 24)) if rate else 0))):
            a = z.randrange(A)
            if z.random() < .1: silent[a % 4] = not silent[a % 4]
            if nx[a] >= p.N: continue
            ans = (2 ** 32 - 1 if silent[a % 4] else z.choice((0, 300, 2000, 2001))) if ep >= E else 0
            t = t0 + int(q * H); x = z.choice((100, 3000, 20000, 20001)); recs += [f(p, a, nx[a], t, x, answer=ans, merchant=1, mcc=1) for f in (auth_decide, auth_record)]; nx[a] += 1
        recs.append(tick(t0 + h * H))
        if h in cps: ep += 1; recs.append(checkpoint(t0 + h * H, ep))
        lo = h
    return p, recs, E, each
def tables(p, recs, E, lose, mutate):
    y = Year(5, 6, p, E, 1, mutate); at = []
    for r in recs:
        if y.apply(r) in ('checkpoint', 'E'):
            at.append(bytes(y.m.table)); t = bytearray(y.m.table)
            if lose:
                for a in range(p.A): t[64 * p.auth(a) + 36:64 * p.auth(a) + 38] = bytes(2)
            y.restart(t)
    return at, y.m.egress
if __name__ == '__main__':
    n = int(sys.argv[1])
    for rate in (0.3, 1, 4):
        got = [0, 0, 0, 0]; last = 0
        for s in range(n):
            p, recs, E, each = make(s, rate); right = tables(p, recs, E, False, ())
            got[0] += tables(p, recs, E, True, ()) != right; got[1] += tables(p, recs, E, True, ('y-every tick',)) != right; got[2] += tables(p, recs, E, False, ('y-every tick',)) != right
            got[3] += tables(p, recs, E, True, ())[1] != right[1]
        print(f'{n} well-formed years, about {rate} requests a day and account: loses the number, first TICK levels: found in {got[0]} (egress alone {got[3]}); every TICK levels and it loses: {got[1]}; every TICK levels, loses nothing: {got[2]}')
