"""Seeded random record streams for payments completed.  make(seed) -> (params, records)

Seven of eight streams are played on model A while they are made, so that payments meet the balance or the minimum of a statement
to the cent, and their returns fall where the rule could break: in the window of the payment, before it, on the day before, on
and after a due day and a close, after one, two and three closes, on the 60th and the 61st day; overlapping payments, a bad one
replaced on the day it comes back; statements paid by a good and a bad payment; money far beyond what is owed, spent and then
returned. TICKs are missing for days, also across a close, and the first one after a gap is often not at midnight.
Each eighth is a stream of version 8 (../interest/interest_streams.py) whose payments get places and returns.
Records that name no place, a used number, a number behind the last place, another amount or another time stand among them."""
import datetime
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_streams as eight
from pay_a import (CHECKPOINT, DAY_NS, DECIDE, END, NS, OPENRATE, PART, PAYMENT, R_PAYMENTS, RECORD, RETURN, REVERSE, TICK, Model, seal, u)

DAY = 86_400
MAX = 99_999_999


def make(seed):
    return moved(seed) if seed % 8 == 7 else played(seed)


def moved(seed):
    """A stream of version 8, its payments at their places, some of them returned."""
    rng = random.Random(31 * 10**9 + seed)
    par, recs = eight.make(4 * seed + seed % 2)
    if par['R'] != 8:
        return par, recs
    par = {**par, 'R': R_PAYMENTS}
    g, out, waiting = Model(**par), [], []
    for r in recs:
        t = u(r, 8, 8)
        if r[22] == 0xFC:
            for q, x in [w for w in waiting if w[0] <= t]:
                waiting.remove((q, x))
                out.append(x)
        if r[22] == 1 and u(r, 20, 2) == 5 and r[44] & 1:
            acc, n, x = u(r, 64, 4), u(r, 68, 2), u(r, 24, 8)
            fits = 1 <= acc <= g.A and u(r, 16, 4) == acc + g.A
            r = PAYMENT(g, acc if fits else 1, n, x, t)
            if rng.random() < .4 and 0 < x <= MAX:
                q = t + rng.choice((0, 1, 2, 5, 20, 33, 45, 60, 61)) * DAY_NS
                if q < g.END_NS:
                    waiting.append((q, RETURN(g, acc if fits else 1, n, x, t, q)))
        out.append(r)
    return par, out


def played(seed):
    rng = random.Random(29 * 10**9 + seed)
    A, days = rng.choice((1, 1, 2)), rng.choice((70, 100, 130, 200))
    par = dict(R=R_PAYMENTS, A=A, START_DAY=rng.choice((21_184, 21_184 + rng.randrange(366), 21_549 - rng.randrange(60))), DAYS=days,
               N=rng.choice((9, 16)), I=rng.choice((1, 4)), RUN_TAG=1 + seed, LATE_FEE_FIRST=rng.choice((0, 3_000, 3_000, 65_535)),
               LATE_FEE_REPEAT=rng.choice((0, 4_100, 4_100, 65_535)), HOLD_DAYS=rng.choice((2, 7, 7)))
    m, recs, start, end = Model(**par), [], par['START_DAY'] * DAY, (par['START_DAY'] + days) * DAY
    period = rng.choice((DAY, DAY, DAY, DAY // 2, DAY // 6))
    ticks = ticks_of(rng, start, days, seed % 3 == 0, period)

    def put(*made):
        for r in made:
            m.push(r)
            recs.append(r)
    who = []
    for a in range(A):
        late = rng.random() < .15
        who.append(dict(day=rng.choice((1, 1, 2, 5, 6, 14, 27, 28, rng.randint(1, 28))), rate=rng.choice((0, 1_500, 2_400, 2_499, 3_650, 9_973, 10_000)),
                        limit=rng.choice((50_000, 1_000_000, MAX)), at=start + rng.randrange(0, 40 * DAY) if late else start - 3_600, n=0, num=0,
                        big=rng.choice((3_000, 30_000, 600_000)), buy=rng.choice((.05, .1, .2)), bad=rng.choice((.15, .4, .4, .8, 1)),
                        how=rng.choice(('full', 'full', 'mixed', 'mixed', 'min', 'chain', 'chain', 'spend', 'none')), done=set(), open=False))

    def opening(a, t):
        w = who[a]
        w['open'] = True
        put(OPENRATE(a + 1, w['limit'], w['day'], w['rate'], t * NS))
    for a in range(A):
        if who[a]['at'] < start:
            opening(a, who[a]['at'])
    later = []                                              # (time, tie, what, account, more)

    def plan(t, what, a, *more):
        if t < end:
            later.append((t, len(later) + rng.random(), what, a, *more))

    def spans(a, t):
        """Days after t on which a return is worth a look."""
        led, out = m.ledger(a), [0, 0, 1, 2, 3, 5, 30, 33, 45, 59, 60, 60, 61, 62]
        v = led.cycles_closed
        if v:
            z = m.statement(a, v - 1)
            today = t // DAY
            for d in (z.due_day, z.closing_day + 31, z.closing_day + 61):
                out += [d + k - today for k in (-1, 0, 0, 1, 2) if 0 <= d + k - today <= 62]
        return out

    def pay(a, t, x, bad=None):
        w = who[a]
        if x < 1:
            return
        x = min(x, MAX)
        n = w['num']
        w['num'] += 1
        q = t * NS + rng.randrange(3)
        rec = PAYMENT(m, a + 1, n, x, q)
        is_bad = rng.random() < w['bad'] if bad is None else bad
        back = t + rng.choice(spans(a, t)) * DAY if is_bad else None
        if is_bad and rng.random() < .05:                   # the return comes first
            put(RETURN(m, a + 1, n, x, q, t * NS))
            back = None
        if rng.random() < .06 and w['num'] < 40:            # out of turn
            plan(t + rng.choice((60, DAY, 3 * DAY)), 'record', a, rec)
        else:
            put(rec)
        if back is not None:
            plan(max(t, back), 'back', a, n, x, q)
    epoch = 0
    for i, t in enumerate(ticks):
        put(TICK(t * NS))
        if t % DAY == 0 or rng.random() < .1:
            epoch += 1
            put(CHECKPOINT(epoch, t * NS))
        if i + 1 == len(ticks):
            break
        nxt = ticks[i + 1]
        now = sorted(e for e in later if e[0] < nxt)
        later = [e for e in later if e[0] >= nxt]
        for a, w in enumerate(who):
            if not w['open'] and w['at'] < nxt:
                opening(a, max(t, w['at']))
            for _ in range(max(1, (nxt - t) // DAY)):
                if w['n'] < m.N and rng.random() < w['buy'] * min(1, (nxt - t) / DAY):
                    now.append((t + rng.randrange(nxt - t), rng.random(), 'buy', a, rng.randint(1, w['big'])))
            led = m.ledger(a)
            v = led.cycles_closed
            if v:
                z = m.statement(a, v - 1)
                due = (z.due_day + 1) * DAY
                if v not in w['done'] and nxt > due - 9 * DAY and w['how'] != 'spend':
                    w['done'].add(v)
                    q = max(t, due + rng.choice((-9 * DAY, -4 * DAY, -1_800, -1, -1, 1, DAY)))
                    full, least = z.new_balance, z.minimum_due
                    style = w['how'] if w['how'] != 'mixed' else rng.choice(('full', 'full', 'short', 'min', 'under', 'random', 'two', 'two', 'none'))
                    if style == 'chain':
                        style = 'full'
                    if style == 'two':                      # one of two payments comes back
                        y = rng.randrange(1, max(2, full))
                        now += [(q, 0, 'pay', a, y, True), (min(end - 1, q + 5), 1, 'pay', a, rng.choice((full - y, full, least)), False)]
                    elif style != 'none':
                        x = {'full': full, 'short': full - 1, 'min': least, 'under': least - 1, 'random': rng.randrange(1, max(2, full + 1))}[style]
                        now.append((q, 0, 'pay', a, x, None))
            if w['how'] == 'spend' and rng.random() < .1 * (nxt - t) / DAY and w['num'] < 30:
                now.append((t, 0, 'pay', a, rng.choice((MAX, w['limit'], 2 * w['limit'], w['limit'] // 2, 1)), None))
                now.append((nxt - 1, 0, 'buy', a, min(MAX, w['limit'])))
            elif rng.random() < .02 * (nxt - t) / DAY and w['num'] < 40:
                now.append((t + rng.randrange(nxt - t), 0, 'pay', a, rng.randint(1, 2 * w['big']), None))
        if rng.random() < .06:
            now.append((t + rng.randrange(nxt - t), 0, 'spoiled', rng.randrange(A)))
        while now:
            now.sort()
            q, _, what, a, *more = now.pop(0)
            q = max(t, min(q, nxt - 1, end - 1))
            w = who[a]
            if what == 'record':
                put(more[0])
            elif what == 'pay':
                pay(a, q, *more)
            elif what == 'back':
                n, x, at = more
                put(RETURN(m, a + 1, n, x, at, q * NS))
                led = m.ledger(a)
                if w['how'] == 'chain' or rng.random() < .3:    # replaced on the day it comes back
                    y = rng.choice((x, x, max(0, led.posted_balance + x)))
                    now.append((min(q + 1, nxt - 1), 1, 'pay', a, y, None if w['how'] != 'chain' else True))
            elif what == 'buy' and w['n'] < m.N:
                h, x, own = m.P0 + a * m.N + w['n'], more[0], 1 + a % m.I
                w['n'] += 1
                if rng.random() < .1:
                    put(PART(a + 1, h, x, q * NS))
                    continue
                put(DECIDE(a + 1, h, x, q * NS, issuer=own), RECORD(a + 1, h, x, q * NS, issuer=own))
                if rng.random() < .1:
                    put(REVERSE(a + 1, h, rng.randint(1, x), q * NS))
                y = rng.randint(1, x) if rng.random() < .2 else x
                p = PART(a + 1, h, y, q * NS, 0, int(y < x))
                if rng.random() < .6:
                    put(p)
                else:
                    plan(q + rng.randrange(1, 4 * DAY), 'record', a, p)
                if y < x:
                    plan(q + rng.randrange(1, 9 * DAY), 'record', a, PART(a + 1, h, x - y, q * NS, 1, 0))
            elif what == 'spoiled':
                put(*spoiled(rng, m, a, q * NS, recs, w))
    if rng.random() < .3:
        put(PAYMENT(m, 1, who[0]['num'], 123, (end - 1) * NS))
    put(CHECKPOINT(epoch + 1, ticks[-1] * NS), END())
    return par, recs


def spoiled(rng, m, a, t, recs, w):
    """A record that names no place, or one that is taken, or a return that fits nothing."""
    k = rng.randrange(13)
    old = [r for r in recs[-400:] if r[22] == 1 and u(r, 20, 2) == 5]
    p = rng.choice(old) if old else PAYMENT(m, a + 1, 0, 5, t)
    acc, n, x, at = u(p, 64, 4), u(p, 68, 2), u(p, 24, 8), u(p, 8, 8)
    if k == 0:
        return [p]                                          # the same record again
    if k == 1:
        return [PAYMENT(m, acc, n, x, t)]                   # a used number, the same amount, another time
    if k == 2:
        return [PAYMENT(m, acc, n, min(MAX, x + 7), at)] * 2
    if k == 3:
        return [PAYMENT(m, a + 1, rng.choice((m.PLACES, m.PLACES + 1, 65_535)), 700, t)]
    if k == 4:
        return [RETURN(m, acc, n, x, t, t)]                 # the return of the payment that k = 1 refuses
    if k == 5:
        return [RETURN(m, acc, n, x % MAX + 1, at, t)]
    if k == 6:
        return [RETURN(m, a + 1, m.PLACES - 2, 900, t, t)]  # a payment never seen
    if k == 7:
        return [RETURN(m, a + 1, 65_535, 900, t, t)]
    if k == 8:                                              # another account's place, a byte that must be zero, another kind of slot
        r = bytearray(rng.choice((RETURN(m, acc, n, x, at, t), p)))
        off, b = rng.choice(((70, 1), (71, 1), (127, 1), (64, acc % 2 + 1), (32, 1), (17, r[17] ^ 1), (80, 1)))
        r[off] = b
        return [seal(r)]
    if k == 9:
        r = bytearray(RETURN(m, acc, n, x, at, t))
        r[24:32] = rng.choice((0, MAX + 1, 2**63)).to_bytes(8, 'little')
        return [seal(r)]
    if k == 10 and w['num'] < 8:                            # a flood of numbers behind the last one
        return [PAYMENT(m, a + 1, w['num'] + 3 + i, MAX, t) for i in range(43)]
    if k == 11:
        return [RETURN(m, acc, n, x, at, t)] * 2
    return [RETURN(m, a + 1, w['num'], 777, t + 5 * NS, t), PAYMENT(m, a + 1, w['num'] + 1, 777, t + 5 * NS)]


def ticks_of(rng, start, days, whole, period):
    grid = [start + i * period for i in range(days * DAY // period + 1)]
    if whole:
        return grid
    out, i = [], 0
    while i < len(grid):
        out.append(grid[i])
        if rng.random() < .05 * period / DAY:
            i += rng.choice((2, 3, 5, 9, 25, 33, 64)) * DAY // period
            if rng.random() < .5 and i < len(grid):
                out.append(grid[i] + rng.choice((1, 3_600, 40_000)))
        i += 1
    return sorted({t for t in out if t <= grid[-1]})


def aimed(seed):
    """One account with few movements around the days on which a return can go wrong. seed % 12 names the case."""
    rng = random.Random(41 * 10**9 + seed)
    case = seed % 12
    if case > 9:
        return fees(rng, seed)
    start = rng.choice((21_549, 21_549, 21_184)) if case == 0 else 21_184 + rng.randrange(366)
    day = rng.choice((27, 28, 28)) if case == 0 else rng.choice((1, 1, 5, 6, 28, rng.randint(1, 28)))
    par = dict(R=R_PAYMENTS, A=1, START_DAY=start, DAYS=160, N=12, I=1, RUN_TAG=1 + seed, LATE_FEE_FIRST=rng.choice((0, 3_000, 3_000)),
               LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
    m, recs = Model(**par), []

    def put(*made):
        for r in made:
            m.push(r)
            recs.append(r)
    put(OPENRATE(1, MAX, day, rng.choice((2_400, 3_650, 9_973)), m.START_NS - 3_600 * NS))
    buys = {rng.randrange(0, 110): rng.randint(1, rng.choice((9_000, 300_000))) for _ in range(rng.randint(2, 7))}
    buys.setdefault(rng.randrange(3), 30_000)
    pay_on = {(27 if day == 28 else 26) + rng.choice((0, 0, 1)) if case == 0 else rng.randrange(3, 70)}
    pay_on |= {rng.randrange(3, 90) for _ in range(rng.randint(0, 2))}
    gap, back, i, epoch = None, {}, 0, 0
    if case == 0 and rng.random() < .5:
        pay_on.add(rng.randrange(90, 120))
    for d in range(par['DAYS'] + 1):
        t = m.START_NS + d * DAY_NS
        if gap and gap[0] < d < gap[1]:
            pass
        else:
            put(TICK(t + (gap is not None and d == gap[1]) * rng.choice((0, 0, 3_600)) * NS))
            epoch += 1
            put(CHECKPOINT(epoch, t))
        if d == par['DAYS']:
            break
        if d in buys and i < par['N']:
            put(PART(1, m.P0 + i, buys[d], t + 7_200 * NS))
            i += 1
        led = m.ledger(0)
        v = led.cycles_closed
        z = m.statement(0, v - 1) if v else None
        for n, x, at in back.pop(d, []):
            put(RETURN(m, 1, n, x, at, t + 7_300 * NS))
            if case == 2 and led.posted_balance + x > 0 and n < 40:
                pay_on.add(d)
        if d in pay_on:
            for _ in range(rng.choice((1, 1, 2)) if case != 5 else 2):
                n = sum(r[22] == 1 and u(r, 20, 2) == 5 for r in recs)
                x = rng.choice((led.posted_balance, z.new_balance if z else 0, z.minimum_due if z else 0, rng.randint(1, 40_000)))
                x = max(1, min(MAX, x))
                put(PAYMENT(m, 1, n, x, t + (7_400 + n) * NS))
                if case == 5 and n % 2 or rng.random() < .1:
                    continue
                today, closes = par['START_DAY'] + d, []
                q = today
                while len(closes) < 4:
                    if pay_dom(q) == day:
                        closes.append(q - today)
                    q += 1
                due = z.due_day - today if z and z.due_day >= today else 24
                k = {0: 60, 1: rng.choice((60, 61)), 2: rng.choice((closes[0] + 2, 31)), 3: due + rng.choice((0, 0, 1)), 4: closes[0] + rng.choice((0, 0, 1)),
                     5: due + rng.choice((-1, 1, 3)), 6: closes[1] + rng.choice((0, 1, 2)), 7: closes[0] + rng.choice((1, 4)), 8: closes[min(2, rng.randrange(3))] + 1,
                     9: rng.randrange(62)}[case]
                back.setdefault(d + max(0, k), []).append((n, x, t + (7_400 + n) * NS))
                if case in (7, 8) and gap is None:          # no TICK around the close that lies between
                    gap = d + closes[0] - rng.randrange(3), d + closes[0] + rng.choice((2, 3, 9))
    put(END())
    return par, recs


def fees(rng, seed):
    """A bad payment meets the minimum of the first statement and comes back around the due day of the second, whose minimum is another
    one and is paid, paid too late or not paid: whether a fee follows, which one, and how much."""
    par = dict(R=R_PAYMENTS, A=1, START_DAY=21_184 + rng.randrange(366), DAYS=100, N=12, I=1, RUN_TAG=1 + seed,
               LATE_FEE_FIRST=rng.choice((3_000, 3_000, 65_535)), LATE_FEE_REPEAT=rng.choice((4_100, 65_535)), HOLD_DAYS=7)
    m, recs, epoch, back = Model(**par), [], 0, None

    def put(*made):
        for r in made:
            m.push(r)
            recs.append(r)
    dom = pay_dom(par['START_DAY'])
    put(OPENRATE(1, MAX, dom if dom <= 28 else 1, rng.choice((0, 0, 1_200, 2_400)), m.START_NS - 3_600 * NS))
    put(PART(1, m.P0, rng.randint(255_000, 900_000), m.START_NS + 7_200 * NS))
    first, second, shift, paid = rng.randrange(3, 20), rng.choice((0, 0, 0, -1, None)), rng.randrange(-2, 8), 0
    for d in range(par['DAYS'] + 1):
        t = m.START_NS + d * DAY_NS
        put(TICK(t))
        epoch += 1
        put(CHECKPOINT(epoch, t))
        if d == par['DAYS']:
            break
        led, today = m.ledger(0), par['START_DAY'] + d
        z = m.statement(0, led.cycles_closed - 1) if led.cycles_closed else None
        if z and led.cycles_closed == 1 and z.due_day - today == first and not paid:
            x = rng.choice((z.minimum_due, rng.randint(z.minimum_due, z.new_balance), z.new_balance // 3, z.new_balance - rng.randint(1, 250_000)))
            put(PAYMENT(m, 1, 0, x, t + 7_400 * NS))
            paid, back = 1, (x, t + 7_400 * NS)
        if z and led.cycles_closed == 2 and paid == 1 and second is not None and today == z.due_day + second * -1:
            put(PAYMENT(m, 1, 1, max(1, z.minimum_due), t + 7_500 * NS))
            paid = 2
        if z and back and led.cycles_closed >= 2 and today >= z.due_day + shift and today - par['START_DAY'] <= 75:
            put(RETURN(m, 1, 0, *back, t + 7_600 * NS))
            back = None
    put(END())
    return par, recs


def pay_dom(d):
    return (datetime.date(1970, 1, 1) + datetime.timedelta(d)).day
