#!/usr/bin/env python3
"""Short aimed streams, one account each, every TICK there.  endings.py KIND N SEED DIR [-j n]
KIND ends: a deferred offer whose balance on the last day is one cent, the whole, exactly zero, or something between.
KIND pays: in one cycle two payments or more, one on the closing day before its statement, one above the statement, and a balance that no statement has.
Counts are read from the tables and the records taken, not from what was meant."""
import sys, random, collections
sys.dont_write_bytecode = True
from multiprocessing import Pool
from random_rv import *
from cardrules import va
def base(z, days, deferred):
    p = Params(1, 21184 + z.randrange(-700, 500), days, 6, z.randint(1, 3), z.randrange(1, 2 ** 60), z.choice((0, 3000)), 4100, 7, 1); t0 = p.START_DAY * DAY_NS
    cd = z.randint(1, 28); rate = z.choice((2400, 1999, 2999, 3650, 10000, z.randint(1, 10000))); orate = 0 if deferred else z.choice((0, 199, 600, rate // 2)); orate = min(orate, rate - 1)
    pend = [(t0 - H, account_open(p, 0, t0 - H, 99_999_999, cd, rate=rate)), (t0 + H, rate_offer(p, 0, t0 + H, z.choice((1, 1000, 5000)), 2 if deferred else 1, 1, orate, 6))]
    return p, pend, cd
def play1(p, pend, z, hook):
    m = Model(RV, p); recs = []; pay_n = [0]
    def put(b): recs.append(b); m.apply(b)
    def pay(t, x):
        if x > 0: pend.append((t, payment(p, 0, pay_n[0], t, x))); pay_n[0] += 1
    for k in range(p.DAYS + 1):
        T = (p.START_DAY + k) * DAY_NS
        if k == 0:
            for e in [e for e in pend if e[0] < T]: put(e[1]); pend.remove(e)
        put(tick(T, k + 1)); put(checkpoint(T, k + 1))
        if k == p.DAYS: break
        hook(m, p.START_DAY + k, T, pay); pend.sort(key=lambda e: e[0])
        while pend and pend[0][0] < T + DAY_NS: put(pend.pop(0)[1])
    return recs
def purchase(p, z, n, t, x, pend):
    pend.append((t, auth_decide(p, 0, n, t, x))); pend.append((t, auth_record(p, 0, n, t, x))); w = t + z.randrange(H, 3 * 24 * H, S); pend.append((w, part(p, 0, n, w, x)))
def ends(seed):
    z = random.Random(f'ends {seed}'); p, pend, cd = base(z, 262, True); t0 = p.START_DAY * DAY_NS; want = ('one', 'whole', 'zero', 'other')[seed % 4]; st = {}
    def hook(m, day, T, pay):
        o, l = m.offer(0), m.ledger(0)
        if o.state == 1 and 'b' not in st:
            st['b'] = 1
            for n in range(z.randint(1, 3)): purchase(p, z, n, max(T, o.first_day * DAY_NS) + z.randrange(0, (o.last_day - max(day, o.first_day) + 1) * 86400) * S, z.randint(5000, 60000), pend)
            if z.random() < .6: t = (o.end_day - z.randint(5, 100)) * DAY_NS + 9 * H; purchase(p, z, 4, t, z.randint(500, 20000), pend)
        if o.state != 1 or want == 'whole': return
        SS, O, mi = m.parts_of(0); due = m.statement(0, l.cycles_closed - 1).due_day if l.cycles_closed else 0
        if day == due - 2 and SS + O and day < o.end_day - 3: pay(T + z.randrange(86400) * S, max(0, z.choice((mi, mi, mi + z.randint(0, 3000))) - l.cycle_payments))
        if day == o.end_day - z.choice((0, 0, 1)) and 'e' not in st and o.offer_balance and want != 'other':
            st['e'] = 1; std = l.posted_balance - o.offer_balance
            def left(x):
                a, b = m.divide(l.cycle_payments + x, SS, O, mi, True), m.divide(l.cycle_payments, SS, O, mi, True); r = o.offer_balance - a[1] + b[1]; return r - min(r, max(0, l.cycle_payments + x - SS - O) - max(0, l.cycle_payments - SS - O))
            lo, hi = 0, o.offer_balance + max(0, std) + 9
            while lo < hi: c = (lo + hi) // 2; lo, hi = (lo, c) if left(c) == 0 else (c + 1, hi)
            pay(T + z.randrange(86400) * S, lo - (want == 'one'))
    return p, play1(p, pend, z, hook)
def pays(seed):
    z = random.Random(f'pays {seed}'); p, pend, cd = base(z, 262 if seed % 3 == 0 else 100, seed % 2 == 0); st = {'n': 0}
    def hook(m, day, T, pay):
        o, l = m.offer(0), m.ledger(0)
        if o.state != 1: return
        if o.first_day - 1 <= day and st['n'] < 6 and z.random() < (.25 if day <= o.last_day else .06): purchase(p, z, st['n'], T + z.randrange(86400) * S, z.randint(1000, 40000), pend); st['n'] += 1
        SS, O, mi = m.parts_of(0); P = l.cycle_payments; due = m.statement(0, l.cycles_closed - 1).due_day if l.cycles_closed else 0; fresh = l.cycle_purchases
        if dom(day) == cd and l.posted_balance > 0 and z.random() < .6: pay(T + z.randrange(86400) * S, z.randint(1, l.posted_balance + 500))
        elif day == due - 3 and SS + O:
            for x in (z.randint(1, max(1, mi)), z.randint(1, max(1, SS + O)), max(0, SS + O - P) + z.randint(1, fresh + 1000) if fresh else 0): pay(T + z.randrange(2 * 86400) * S, x if z.random() < .8 else 0)
        elif fresh and z.random() < .03: pay(T + z.randrange(86400) * S, SS + O + z.randint(1, fresh))
    return p, play1(p, pend, z, hook)
def job(a):
    kind, seed, d = a; p, recs = (ends if kind == 'ends' else pays)(seed); C = collections.Counter(); msg = []; z = random.Random(seed)
    stops = set(z.sample(range(1, p.DAYS + 1), 6)); m, at, bad, j = play(p, recs); C.update({'streams': 1, 'records': len(recs), 'barriers': m.last_epoch, 'values recounted': j.r.values})
    if bad: msg.append((kind, seed, 'invariants', list(bad.items())[:3]))
    y = play(p, recs, judge=False, stops=stops)
    if y[1] != at or out(y[0]) != out(m): msg.append((kind, seed, 'restart'))
    D = collections.Counter(); events(m, D); pay_events(p, recs, D); C.update(D)
    if D['cycles with two payments or more'] and D['payment on a closing day, before its statement'] and D['P above S + O (surplus)'] and D['payment while a balance exists that no statement has']: C['streams with all four hard payments'] += 1
    from theirs import theirs
    for name, at2, o2 in theirs(p, recs, d):
        if at2 != at or o2 != out(m): msg.append((kind, seed, 'differs from ' + name, next((i for i, (x, w) in enumerate(zip(at, at2)) if x != w), None)))
    return C, msg
if __name__ == '__main__':
    kind, n, s0, d = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]; tot = collections.Counter(); bad = []
    with Pool(2) as pool:
        for i, (c, b) in enumerate(pool.imap_unordered(job, [(kind, s, d) for s in range(s0, s0 + n)], 2), 1):
            tot.update(c); bad += b
            if i % 25 == 0 or i == n: print(i, 'streams,', len(bad), 'faults', flush=True)
    for k, v in tot.items(): print(f'{k:62} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:12]]
