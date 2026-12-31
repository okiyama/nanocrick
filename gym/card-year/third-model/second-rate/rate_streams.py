"""Seeded random record streams for the rules version with a second rate.  make(seed), regular(seed), late(seed),
credit(seed) -> (params, records)

make: seven of ten are played on model A while they are made, over seven to thirteen months, so that payments fall on, just below
and just above the amounts at which a balance is covered (the minimum, the part of each balance, the whole statement, what is left
of the offer on its last days), on both sides of a due day and of a cut, and in twos and threes; purchases lie at the least amount
and at both ends of the window, are cleared in parts, some without an approval, some after the offer has ended; offers come late,
twice, malformed, for accounts that are not open and at rates that are not lower; TICKs are missing. Two of ten are version 8
streams (../interest/interest_streams.py) with offers put between their records. One of ten has OFFERS = 0 or a version below.
regular: every property of a well-formed stream (second-rate-design.md 11).
late: one account over one to three months, TICKs missing for some days at a time; in each gap a payment and purchases of both
balances, so that one step closes days on which one balance is below 0 while the other is not. In half of them an offer with one
field just out of range stands before the good one, in a quarter one for a second account that names the slot of the first.
credit: one account pays more than its statement; later one step posts a standard purchase and one of the offer, which together are
more than the credit. Odd seeds have a deferred offer and do this in one of its last two cycles, the others in an ordinary one."""
import heapq
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_streams
import rate_a
from interest_streams import tick_times
from rate_a import (CHECKPOINT, DAY_NS, DECIDE, END, LIMIT, NS, OFFER, OPENRATE, PART, PAY, RECORD, REVERSE, RUNNING, RV, TICK, Model,
                    closing, later, seal, u)

DAY = 86_400
RATES = 0, 600, 1_500, 2_399, 2_400, 2_999, 10_000


def make(seed):
    if seed % 10 in (8, 9):
        return mixed(seed)
    return played(seed, False, plain=seed % 10 == 7)


def regular(seed):
    return played(seed, True)


def an_offer(rng, m, a, t, rate, well=False):
    kind = rng.choice((1, 2, 2))
    low = 0 if kind == 2 else rng.choice((0, 0, rate // 4, max(0, rate - 1))) if well else rng.choice((0, 0, rate // 4, max(0, rate - 1), rate, rate + 1))
    return OFFER(a + 1, m.O0, rng.choice((1, 5_000, 10_000)), kind, min(low, 10_000), rng.choice((1, 1, 2, 3)), rng.choice((6, 6, 6, 7, 8)), t)


def spoiled(rng, m, r):
    """An offer that is out of range somewhere, or stamped outside the range."""
    r, k = bytearray(r), rng.randrange(12)
    if k == 0: r[8:16] = m.END_NS.to_bytes(8, 'little')
    elif k == 1: r[8:16] = (m.OPEN_NS - 1).to_bytes(8, 'little')
    elif k == 2: r[24:32] = rng.choice((0, -1, 100_000_000)).to_bytes(8, 'little', signed=True)
    elif k == 3: r[68] = rng.choice((0, 3, 255))
    elif k == 4: r[69] = rng.choice((0, 13, 255))
    elif k == 5: r[72] = rng.choice((5, 37, 0))
    elif k == 6: r[68], r[70:72] = 2, b'\1\0'
    elif k == 7: r[68], r[70:72] = 1, (10_001).to_bytes(2, 'little')
    elif k == 8: r[rng.choice((73, 90, 127))] = 1
    elif k == 9: r[64:68] = (u(r, 64, 4) % (m.A + 1)).to_bytes(4, 'little')
    elif k == 10: r[16:20] = rng.choice((1, m.A + 1, m.P0, m.O0 + m.A, m.slot_count)).to_bytes(4, 'little')
    else: r[32] = 1
    return seal(r)


def mixed(seed):
    rng = random.Random(29 * 10**9 + seed)
    k = seed
    while True:                                             # a stream of version 8 whose openings are mostly good
        par, recs = interest_streams.make(k)
        if par['R'] == 8:
            break
        k += 1
    par = {**par, 'R': RV, 'OFFERS': 1}
    m, put = Model(**par), []
    for a in range(m.A):
        for _ in range(rng.choice((1, 1, 2, 3))):
            i = min(rng.randrange(len(recs)) for _ in range(3))
            t = min(max(u(recs[i], 8, 8), m.OPEN_NS), m.END_NS - 1)
            r = an_offer(rng, m, a, t, rng.choice((1_500, 2_999)))
            put.append((i, spoiled(rng, m, r) if rng.random() < .3 else r))
    for i, r in sorted(put, key=lambda e: -e[0]):
        recs.insert(i, r)
    return par, recs


def played(seed, well, plain=False):
    rng = random.Random((37 if well else 31) * 10**9 + seed)
    A, days = rng.choice((1, 2)), rng.choice((245, 280, 310, 360, 400))
    par = dict(R=RV, OFFERS=1, A=A, START_DAY=rng.choice((21_184, 21_184 + rng.randrange(366))), DAYS=days, N=rng.choice((9, 16)),
               I=rng.choice((1, 4)), RUN_TAG=1 + seed, LATE_FEE_FIRST=rng.choice((0, 3_000, 3_000, 65_535)),
               LATE_FEE_REPEAT=rng.choice((0, 4_100, 65_535)), HOLD_DAYS=rng.choice((2, 7, 30)))
    if plain:
        par['OFFERS'] = 0
        if seed % 20 == 17:
            par.update(R=rng.choice((3, 5, 7, 8)))
            del par['OFFERS']
    m, recs, start, end = Model(**par), [], par['START_DAY'] * DAY, (par['START_DAY'] + days) * DAY
    ticks = tick_times(rng, start, days, well, rng.choice((DAY, DAY, DAY // 2)))
    if not well and rng.random() < .5:                      # the other half of the hostile streams misses few TICKs
        ticks = tick_times(rng, start, days, True, DAY)

    def put(*made):
        for r in made:
            m.push(r)
            recs.append(r)
    who = []
    for a in range(A):
        rate = rng.choice(RATES[1:] if well else RATES) if m.R >= 8 else 0
        who.append(dict(day=rng.choice((1, 1, 5, 6, 28, rng.randint(1, 28))), rate=rate, limit=rng.choice((200_000, 99_999_999)),
                        at=start - 3_600 if well or rng.random() < .85 else start + rng.randrange(60 * DAY), n=0, num=0, done=set(), due=[],
                        offers=sorted(rng.randrange(1, 45 * DAY) for _ in range(1 if well else rng.choice((1, 1, 1, 2, 3)))),
                        buy=rng.choice((.02, .05, .1)), big=rng.choice((9_000, 30_000, 200_000)),
                        pay=rng.choice(('min', 'free', 'part', 'part', 'whole', 'mixed', 'mixed', 'mixed', 'over'))))
    epoch, tie, todo = 0, 0, []
    for i, t in enumerate(ticks):
        put(TICK(t * NS))
        if not well and rng.random() < .01:
            put(TICK(rng.choice((t, t - 1, end + 1)) * NS))
        if t % DAY == 0 or not well and rng.random() < .1:
            epoch += 1
            put(CHECKPOINT(epoch, t * NS))
        if i + 1 == len(ticks):
            break
        nxt = ticks[i + 1]
        span = nxt - t
        for a, w in enumerate(who):
            if not w.get('open') and w['at'] < nxt:
                w['open'], q = True, max(t, w['at']) if w['at'] >= start else w['at']
                put(OPENRATE(a + 1, w['limit'], w['day'], w['rate'], q * NS))
                if rng.random() < .1 and m.R >= 5:
                    put(LIMIT(a + 1, rng.randint(1, 4), q * NS))
            if well and not w.get('open'):
                continue

            def add(q, what, *x):
                nonlocal tie
                tie += 1
                heapq.heappush(todo, (min(max(q, t), end - 1), tie, what, a, *x))
            while w['offers'] and start + w['offers'][0] < nxt:
                add(start + w['offers'].pop(0), 'offer')
            o = m.offer(a) if getattr(m, 'OFFERS', 0) else None
            live = o is not None and o.state == RUNNING
            busy = live and o.first_day <= t // DAY <= o.last_day
            for _ in range(max(1, span // DAY)):
                if w['n'] < m.N and rng.random() < (w['buy'] * (3 if busy else .7)) * min(1, span / DAY):
                    x = rng.choice((rng.randint(1, w['big']), o.least_amount if live else 10_000, max(1, o.least_amount - 1) if live else 9_999, 60_000))
                    q = t + rng.choice((0, span - 1, rng.randrange(span)))
                    if live and rng.random() < .3:          # at the ends of the window
                        q = (rng.choice((o.first_day, o.last_day + 1)) * DAY) + rng.choice((0, -1, 5))
                    if t <= q < nxt:
                        add(q, 'buy', x)
            led = m.ledger(a)
            v = led.cycles_closed
            if v and v not in w['done'] and m.R >= 2:
                z = m.statement(a, v - 1)
                due = (z.due_day + 1) * DAY
                if nxt > due - 9 * DAY:
                    w['done'].add(v)
                    for q, x in paid(rng, m, a, w, z, due):
                        add(q, 'pay', x)
            if live and v and led.posted_balance > 0:       # the last days of the offer
                k = o.end_day - t // DAY
                if k == 3 and rng.random() < .7 and o.offer_balance:
                    x = led.posted_balance if rng.random() < .3 else o.offer_balance
                    add((o.end_day + rng.choice((0, 0, 1))) * DAY + rng.choice((5, DAY - 1, 0)), 'pay', max(1, x + rng.choice((0, 0, -1, 1))))
            if v and rng.random() < .004 * span / DAY * (not well or 1):
                add(t + rng.randrange(span), 'pay', rng.randint(1, w['big']))
        while todo and todo[0][0] < nxt:
            q, _, what, a, *x = heapq.heappop(todo)
            w, own = who[a], 1 + a % m.I
            if what == 'offer' and m.R == RV and m.OFFERS:
                r = an_offer(rng, m, a, q * NS, w['rate'], well)
                put(spoiled(rng, m, r) if not well and rng.random() < .15 else r)
                if not well and rng.random() < .15:
                    put(r)
            elif what == 'record':
                put(x[0])
            elif what == 'pay':
                x, pair = x[0], []
                while x > 0:
                    pair.append(min(x, 99_999_999))
                    x -= pair[-1]
                nums = list(range(w['num'], w['num'] + len(pair)))
                if not well and len(pair) == 1 and pair[0] > 1 and rng.random() < .15:
                    pair, nums = [pair[0] - pair[0] // 2, pair[0] // 2], [w['num'] + 1, w['num']]
                w['num'] += len(pair)
                put(*(PAY(a + 1, m.A, n, y, q * NS) for n, y in zip(nums, pair)))
            elif what == 'buy' and w['n'] < m.N:
                x, h, was = x[0], m.P0 + a * m.N + w['n'], len(m.egress)
                w['n'] += 1
                if not well and rng.random() < .15:         # no approval: by the clearing alone, sometimes in two parts, or a request later
                    put(PART(a + 1, h, x, q * NS, 0, 1))
                    if rng.random() < .5:
                        add_later(todo, q + rng.randrange(40 * DAY), PART(a + 1, h, x, 0, 1, 0), a, end)
                    if rng.random() < .3:
                        add_later(todo, q + rng.randrange(5 * DAY), DECIDE(a + 1, h, x + 500, 0, issuer=own), a, end)
                        add_later(todo, q + 5 * DAY, RECORD(a + 1, h, x + 500, 0, issuer=own), a, end)
                    continue
                stamp = q if well or rng.random() < .93 else min(end - 1, q + rng.randrange(60 * DAY))
                put(DECIDE(a + 1, h, x, stamp * NS, issuer=own), RECORD(a + 1, h, x, stamp * NS, issuer=own))
                if len(m.egress) == was and well:
                    continue
                if well:
                    q2, cuts = q + rng.randrange(1, (m.HOLD - 1) * DAY), sorted(rng.sample(range(1, x), min(x - 1, rng.choice((0, 0, 1, 2)))))
                    steps = [y - z for y, z in zip(cuts + [x], [0] + cuts)]
                    for k, y in enumerate(steps):
                        if q2 < end:
                            add_later(todo, q2, PART(a + 1, h, y, 0, k, int(k + 1 < len(steps))), a, end)
                        q2 = min(q2 + rng.randrange(1, DAY), q + (m.HOLD - 1) * DAY)
                elif rng.random() < .9:
                    n = rng.choice((1, 1, 1, 2, 3))
                    for k in range(n):
                        add_later(todo, q + rng.choice((0, DAY, 3 * DAY, rng.randrange(1, 12 * DAY), rng.randrange(1, 260 * DAY) if rng.random() < .3 else 0)),
                                  PART(a + 1, h, max(1, x // n + rng.choice((0, 0, 1))), 0, k, int(k + 1 < n)), a, end)
                    if rng.random() < .08:
                        add_later(todo, q + DAY, REVERSE(a + 1, h, max(1, x // 2), 0), a, end)
        if not well and rng.random() < .02 and len(recs) > 9:
            put(rng.choice(recs[-200:]))
    if not well and rng.random() < .3:
        put(PAY(1, A, who[0]['num'], 123, (end - 1) * NS))
    put(CHECKPOINT(epoch + 1, ticks[-1] * NS), END())
    return par, recs


def late(seed):
    rng = random.Random(41 * 10**9 + seed)
    days = rng.choice((32, 45, 61, 75, 92))
    par = dict(R=RV, OFFERS=1, A=1 + (seed % 4 == 0), START_DAY=21_184, DAYS=days, N=16, I=1, RUN_TAG=1 + seed, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
    m, start, ev, n = Model(**par), 21_184 * DAY, [], 0
    ev.append((start - 3_600, OPENRATE(1, 99_999_999, 1, rng.choice((1_500, 2_999)), (start - 3_600) * NS)))
    if m.A == 2:                                            # an offer for account 2 at the slot of account 1
        ev.append((start - 3_600, OPENRATE(2, 99_999_999, 1, 2_999, (start - 3_600) * NS)))
        ev.append((start + 8 * 3_600, OFFER(2, m.O0 - 1, 10_000, 1, 0, 1, 6, (start + 8 * 3_600) * NS)))
    if seed % 2:
        kind, rate, window, further = random.Random(seed).choice(((1, 0, 1, 5), (2, 0, 1, 5), (2, 0, 2, 37), (1, 0, 0, 6), (2, 0, 13, 6), (2, 1, 1, 6), (1, 10_001, 1, 6)))
        ev.append((start + 8 * 3_600, OFFER(1, m.O0, 10_000, kind, rate, window, further, (start + 8 * 3_600) * NS)))
    ev.append((start + 9 * 3_600, OFFER(1, m.O0, 10_000, rng.choice((1, 2)), 0, rng.choice((1, 2)), 6, (start + 9 * 3_600) * NS)))

    def buy(q, x):
        nonlocal n
        if n < m.N:
            h, n = m.P0 + n, n + 1
            ev.extend(((q, DECIDE(1, h, x, q * NS)), (q, RECORD(1, h, x, q * NS)), (q + 60, PART(1, h, x, (q + 60) * NS, 0, 0))))
    d, gone, k = rng.randrange(3, 9), set(), 0
    while d + 7 < days:
        owed, wide = rng.choice((10_000, 20_000)), rng.randrange(3, 7)
        buy((start + (d - 2) * DAY) + rng.randrange(DAY), owed)
        gone.update(range(d, d + wide))
        for x in rng.sample((3_000, 5_000, 9_000, 10_000, 15_000), rng.choice((1, 1, 2))):
            buy(start + (d + rng.randrange(wide)) * DAY + rng.randrange(DAY - 60), x)
        q = start + (d + rng.randrange(wide)) * DAY + rng.randrange(DAY)
        ev.append((q, PAY(1, m.A, k, owed + rng.choice((-1, 0, 1, 2_000, 6_000)), q * NS)))
        d, k = d + wide + rng.randrange(4, 20), k + 1
    ticks = [(start + i * DAY, r) for i in range(days + 1) if i not in gone
             for r in (TICK((start + i * DAY) * NS), CHECKPOINT(i + 1, (start + i * DAY) * NS))]
    ev = ticks + ev                                         # a TICK stands before the records of its instant
    return par, [r for _, r in sorted(ev, key=lambda e: e[0])] + [END()]


def credit(seed):
    rng = random.Random(43 * 10**9 + seed)
    turned, window = seed % 2 == 1, rng.choice((1, 2, 3))
    kind = 2 if turned else rng.choice((1, 1, 2))
    par = dict(R=RV, OFFERS=1, A=1, START_DAY=21_184, DAYS=245 + 31 * window, N=12, I=1, RUN_TAG=1 + seed, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
    m, start, day = Model(**par), 21_184 * DAY, rng.choice((1, 1, 5, 17, 28))
    rate, n, k = rng.choice((1_500, 2_999, 3_650)), 0, 0
    first = closing(21_184, day)                            # the offer is taken in at the first TICK of the range
    ends = later(first, day, window + 6)
    ev = [(start - 3_600, OPENRATE(1, 99_999_999, day, rate, (start - 3_600) * NS)),
          (start + 3_600, OFFER(1, m.O0, 10_000, kind, 0 if kind == 2 else rng.choice((0, 730, rate - 1)), window, 6, (start + 3_600) * NS))]

    def buy(asked, posted, x):
        nonlocal n
        h, n = m.P0 + n, n + 1
        ev.extend(((asked, DECIDE(1, h, x, asked * NS)), (asked, RECORD(1, h, x, asked * NS)), (posted, PART(1, h, x, posted * NS, 0, 0))))

    def pay(q, x):
        nonlocal k
        ev.append((q, PAY(1, 1, k, x, q * NS)))
        k += 1
    second = later(first, day, 1)
    owed = rng.choice((10_000, 30_000)), rng.choice((0, 9_000))
    for x in owed:
        if x:
            q = (first + 1 + rng.randrange(20)) * DAY + rng.randrange(DAY)
            buy(q, q + 60, x)
    paid_on = second + rng.randrange(3, 20)
    x, y, over = rng.choice((10_000, 12_000, 25_000)), rng.choice((1, 5_000, 9_999)), 0
    while not 0 < over < x + y:
        over = rng.choice((1, y - 1, y, y + 1, x - 1, x, x + 1, x + y - 1))
    pay(paid_on * DAY + rng.randrange(DAY), sum(owed) + over)
    last = later(first, day, window)
    if turned:                                              # the purchase of the offer is cleared long after its hold has gone
        at = rng.randrange(later(ends, day, 0) - 45, ends + 1)
    else:
        at = rng.randrange(paid_on + 1, later(last, day, 4) - 1)
    asked = rng.randrange(first + 1, min(last, at) + 1)
    buy(asked * DAY + rng.randrange(3_600), at * DAY + 7_200 + rng.randrange(DAY - 7_200), x)
    q = at * DAY + 7_200 + rng.randrange(DAY - 7_300)
    buy(q, q + 60, y)
    if rng.random() < .7 and at < ends:                     # what is left of the offer, to the cent or not
        left = x - (over if turned else max(0, over - y))
        pay(rng.randrange(at + 1, ends + 1) * DAY + rng.randrange(DAY), max(1, left + rng.choice((0, 0, -1, 2_000))))
    gone = set() if rng.random() < .7 else {at, at + 1}     # the two days closed by one later step
    ticks = [(start + i * DAY, r) for i in range(par['DAYS'] + 1) if 21_184 + i not in gone
             for r in (TICK((start + i * DAY) * NS), CHECKPOINT(i + 1, (start + i * DAY) * NS))]
    return par, [r for _, r in sorted(ticks + ev, key=lambda e: e[0])] + [END()]


class Shared:
    """Counts, while model A plays, the steps that post debits of both balances which are together more than the credit they meet, in
    ordinary cycles and in the last two of deferred interest. There alone the order in which they use the credit shows."""
    def __enter__(self):
        self.debit, met = rate_a.Two.debit, [0, 0]

        def counted(two, standard, offer, *turned):
            if turned and standard and offer and 0 < -two.standard < standard + offer:
                met[turned[0]] += 1
            self.debit(two, standard, offer, *turned)
        rate_a.Two.debit = counted
        return met

    def __exit__(self, *_):
        rate_a.Two.debit = self.debit


def add_later(todo, q, r, a, end):
    """Puts a record in with the time q; the heap orders equal times by their place."""
    if q < end:
        r = bytearray(r)
        r[8:16] = (q * NS).to_bytes(8, 'little')
        add_later.tie += 1
        heapq.heappush(todo, (q, 10**6 + add_later.tie, 'record', a, seal(r)))


add_later.tie = 0


def paid(rng, m, a, w, z, due):
    """The payments for the statement z: [(second, cents)]."""
    O = m.offer_statement(a, m.ledger(a).cycles_closed - 1).offer_balance if getattr(m, 'OFFERS', 0) else 0
    S, least = z.new_balance - O, z.minimum_due
    free = S + min(least, O)
    how = w['pay'] if w['pay'] != 'mixed' else rng.choice(('min', 'free', 'part', 'whole', 'none', 'standard', 'offer', 'over', 'free', 'low'))
    if how == 'part' and getattr(m, 'OFFERS', 0) and m.offer(a).state == RUNNING:
        k, n = z.closing_day, 0
        while k < m.offer(a).end_day:
            k, n = later(k, w['day'], 1), n + 1
        x = max(least, -(-O // max(1, n)))
    else:
        x = {'min': least, 'free': free, 'part': z.new_balance // 2, 'whole': z.new_balance, 'none': 0, 'standard': S, 'offer': O, 'low': least - 1,
             'over': z.new_balance + rng.choice((1, 20_000))}[how]
    x += rng.choice((0, 0, 0, -1, 1))
    q = due + rng.choice((-9 * DAY, -5 * DAY, -1_800, -1, -1, 0, 3 * DAY, 10 * DAY) if rng.random() < .3 else (-9 * DAY, -5 * DAY, -1, -1))
    if x < 1:
        return []
    if x > 2 and rng.random() < .3:
        y = rng.randrange(1, x) if rng.random() < .5 else min(x - 1, max(1, least - 1))
        return [(q - rng.randrange(6 * DAY), y), (q, x - y)]
    return [(q, x)]
