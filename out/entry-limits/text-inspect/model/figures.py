#!/usr/bin/env python3
"""figures.py: the four corrected figures, played in this model by streams of its own."""
import struct, itertools
from cardrules import *
from cardrules.records import *
import random_v12 as r12, stated_v12 as v12
H = 3600 * 10 ** 9; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def P(days=366, hold=7, N=400, start=21184, points=100): return Params(1, start, days, N, 1, 1, 3000, 4100, hold, 2000, 20000, 50000, 5, ENTRY_MAX_SWIPED=50000, ENTRY_MAX_KEYED=20000, ENTRY_MAX_ON_FILE=100000, ENTRY_MAX_ONLINE=50000, ENTRY_POINTS=points)
def late_merchant(hold, days=366):
    """Asks for the whole limit whenever it is there (confirmed online, so no points), charges everything in the last hour."""
    p = P(days, hold); m = Model(20, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(r12.credential(p, 0, 3, 1, T0 - 2 * H, 4, 127, 0, 10000)); asked = []; n = 0
    ask = lambda t: [m.apply(v12.leg(p, f, 0, n, t, 10000, 'online confirmed', 3)) for f in (auth_decide, auth_record)]
    ask(T0 - H); asked.append(-1); n += 1; m.apply(tick(T0))
    for d in range(days):
        for h in (1, 24):
            if m.auth(0).card_left >= 10000: ask(T0 + (d * 24 + h) * H - H // 2); asked.append(d); n += 1
            if d == days - 1 and h == 24:
                for k in range(n): m.apply(clearing(p, 0, k, T0 + (d * 24 + 23) * H + H // 2, 10000, merchant=77, mcc=5411))
            m.apply(tick(T0 + (d * 24 + h) * H))
    return len(m.egress), sum(m.approval(0, k).posted for k in range(n)), asked[:5], asked[-1], m.auth(0).card_left, m.ledger(0).posted_balance
def over_charger(k, small=1, big=10000):
    """k approvals of one cent in one hour, each charged the whole limit in the same hour, behind both legs."""
    out = {}
    for R in (12, 20):
        p = P(31); m = Model(R, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(r12.credential(p, 0, 3, 1, T0 - 2 * H, 4, 0, 0, 10000)); m.apply(tick(T0))
        for n in range(k):
            for f in (auth_decide, auth_record): m.apply(v12.leg(p, f, 0, n, T0 + 1000 + n, small, 'online confirmed', 3))
        for n in range(k): m.apply(clearing(p, 0, n, T0 + 5000 + n, big, merchant=77, mcc=5411))
        m.apply(tick(T0 + H)); out[R] = (len(m.egress), sum(m.approval(0, n).posted for n in range(k)), m.auth(0).card_left)
    return out
def thief(silent, cross=True):
    """Ten of 999.99 on file before the close and ten behind it; with `silent` also 200 + 200 + 100 that the network answers, on both sides."""
    p = P(60); m = Model(20, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 15)); m.apply(tick(T0))
    for h in range(1, 15 * 24): m.apply(tick(T0 + h * H))
    B = T0 + 15 * 24 * H; n = 0
    def go(t):
        nonlocal n
        for x, a in [(99999, 0)] * 10 + ([(20000, 9999), (20000, 9999), (10000, 9999)] if silent else []): m.apply(v12.leg(p, auth_decide, 0, n, t + n, x, 'on file', ans=a)); m.apply(v12.leg(p, auth_record, 0, n, t + n, x, 'on file', ans=a)); n += 1
    go(B - 10 ** 11); m.apply(tick(B))
    if cross: go(B + 10 ** 10)
    m.apply(tick(B + H)); return len(m.egress), sum(U(r, 24, 8) for r in m.egress)
def cycle(first=False):
    """The most between two closes: points at once, 500 dollars from the network every day."""
    p = P(62); m = Model(20, p); T0 = p.START_DAY * DAY_NS; m.apply(account_open(p, 0, T0 - 3 * H, 99_999_999, 28)); n = 0; best = {}; k = 0; pts = {}
    def day(t):
        nonlocal n
        for _ in range(3 + 10):
            for x, a in ((99999, 0), (20000, 9999), (10000, 9999)):
                if n >= p.N: return
                e = len(m.egress); g = m.auth(0); 
                if a == 0 and g.entry_points > 90: continue
                if a and (g.standin_sum + x > 50000): continue
                m.apply(v12.leg(p, auth_decide, 0, n, t, x, 'on file', ans=a)); n += 1
                if len(m.egress) > e: c = m.ledger(0).cycles_closed; best[c] = best.get(c, 0) + x
    day(T0 - H); m.apply(tick(T0))
    for d in range(62): day(T0 + d * DAY_NS + H); m.apply(tick(T0 + (d + 1) * DAY_NS))
    return best
if __name__ == '__main__':
    for h in (7, 30, 1): print('merchant who charges what was approved, hold', h, late_merchant(h))
    print('merchant who charges more than approved, 16 approvals of a cent in one hour (approvals, charged, amount left):', over_charger(16))
    print('thief around a close (approvals, cents): points alone', thief(False), 'with a silent issuer too', thief(True)); print('by cycle, with the network for a silent issuer', cycle())
