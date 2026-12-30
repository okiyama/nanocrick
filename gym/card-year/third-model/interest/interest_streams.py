"""Seeded random record streams for rules version 8.  make(seed) -> (params, records), regular(seed) -> (params, records)

make: three of four streams are played on model A while they are made, so that payments fall on, just below and just above the
balance and the minimum of a statement, on both sides of its due day and at the ends of its cycle; purchases are cleared whole
or in parts, some after the hold has ended, some reversed; TICKs are missing for days or for two cycles, and the first one after
a gap is often not at midnight. The fourth is a version 7 stream (../approval-parts/parts_streams.py) whose openings have rates.
Every sixteenth stream has a version below 8, where a rate is not known.
regular: every property of a well-formed stream (interest-design.md 11)."""
import heapq
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_streams
from interest_a import (CHECKPOINT, DAY_NS, DECIDE, END, LIMIT, NS, OPENRATE, PART, PAY, RECORD, REVERSE, TICK, Model, seal, u)

DAY = 86_400                                                # seconds
RATES = 0, 1, 999, 1_500, 2_399, 2_499, 2_999, 3_650, 9_973, 10_000


def make(seed):
    if seed % 4 == 3:
        return rated(seed)
    return played(seed, False, below=seed % 16 == 8)


def regular(seed):
    return played(seed, True)


def rated(seed):
    """A version 7 stream with rates in its openings, a few of them out of range or with a byte beside them set."""
    rng = random.Random(17 * 10**9 + seed)
    par, recs = parts_streams.make(seed)
    out = []
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 1:
            r = bytearray(r)
            r[66:68] = rng.choice(RATES + (10_000, 10_001, 65_535)[seed % 3:]).to_bytes(2, 'little')
            if rng.random() < .1:
                r[rng.choice((65, 68, 127))] = 1
            r = seal(r)
        out.append(r)
    return {**par, 'R': 8 if par['R'] == 7 else par['R']}, out


def tick_times(rng, start, days, regular, period):
    grid = [start + i * period for i in range(days * DAY // period + 1)]
    if regular:
        return grid
    out, i = [], 0
    while i < len(grid):
        out.append(grid[i])
        if rng.random() < .06 * period / DAY:               # days without a TICK, up to two cycles of them
            i += rng.choice((2, 2, 3, 5, 12, 33, 64)) * DAY // period
            if rng.random() < .5 and i < len(grid):
                out.append(grid[i] + rng.choice((1, 3_600, 40_000)))
        i += 1
    return sorted({t for t in out if t <= grid[-1]})


def played(seed, well, below=False):
    rng = random.Random((19 if well else 23) * 10**9 + seed)
    R, A, days = rng.choice((1, 2, 3, 4, 5, 7)) if below else 8, rng.choice((1, 2)), rng.choice((40, 70, 100, 130, 200))
    par = dict(R=R, A=A, START_DAY=rng.choice((21_184, 21_184 + rng.randrange(366), 21_458, 21_549 - rng.randrange(60))), DAYS=days,
               N=rng.choice((4, 9, 16)), I=rng.choice((1, 4)), RUN_TAG=1 + seed, LATE_FEE_FIRST=rng.choice((0, 3_000, 3_000, 65_535)),
               LATE_FEE_REPEAT=rng.choice((0, 4_100, 4_100, 65_535)), HOLD_DAYS=rng.choice((2, 7, 7, 30)))
    m, recs, start, end = Model(**par), [], par['START_DAY'] * DAY, (par['START_DAY'] + days) * DAY
    H, period = par['HOLD_DAYS'], rng.choice((DAY, DAY, DAY // 2, DAY // 4) if days > 70 else (DAY, DAY // 4, DAY // 24))
    ticks = tick_times(rng, start, days, well, period)

    def put(*made):
        for r in made:
            m.push(r)
            recs.append(r)
    who = []
    for a in range(A):
        late = not well and rng.random() < .2
        who.append(dict(day=rng.choice((1, 1, 2, 5, 6, 14, 27, 28, rng.randint(1, 28))), rate=rng.choice(RATES) if R == 8 else 0,
                        limit=rng.choice((50_000, 1_000_000, 99_999_999)), at=start + rng.randrange(0, 40 * DAY) if late else start - 3_600,
                        n=0, num=0, big=rng.choice((300, 30_000, 600_000, 99_999_999)), buy=rng.choice((.05, .12, .3)),
                        pay=rng.choice(('full', 'full', 'full', 'short', 'min', 'random', 'none', 'mixed', 'mixed', 'late')), due=[], done=set()))

    def opening(a, t):
        w = who[a]
        w['open'] = True
        put(OPENRATE(a + 1, w['limit'], w['day'], w['rate'], t * NS))
        if R in (5, 7, 8) and rng.random() < .2:
            put(LIMIT(a + 1, rng.randint(1, 4), t * NS))
    for a in range(A):
        if who[a]['at'] < start:
            opening(a, who[a]['at'])

    def spoiled(t):
        a, k, w = rng.randrange(A), rng.randrange(9), who[rng.randrange(A)]
        h = m.P0 + a * m.N + rng.randrange(m.N)
        if k < 2: put(OPENRATE(a + 1, 1_000, 3, rng.choice((10_001, 65_535)), t * NS))
        elif k == 2: put(OPENRATE(a + 1, 1_000, 3, 2_499, t * NS, bytes(rng.randrange(60)) + b'\1'))
        elif k == 3: put(seal(bytearray(OPENRATE(a + 1, 1_000, 3, 2_499, t * NS)[:65] + b'\1' + OPENRATE(a + 1, 1_000, 3, 2_499, t * NS)[66:])))
        elif k == 4: put(OPENRATE(a + 1, 77_000, 9, rng.choice((0, 1, 10_000)), t * NS))
        elif k == 5: put(PAY(a + 1, A, rng.choice((max(0, w['num'] - 1), w['num'], 65_535)), 5, t * NS))
        elif k == 6: put(PART(a + 1, h, 500, rng.choice((m.OPEN_NS - 1, m.END_NS))))
        elif k == 7: put(PART(a + 1, h, rng.randrange(1, 50_000), t * NS, rng.choice((0, 1, 2)), rng.randrange(2)))
        elif recs: put(rng.choice(recs[-200:]) if rng.random() < .5 or recs[-1][22] == 0xFF else recs[-1])

    def amount(w, z, led):
        full, least = z.new_balance - led.cycle_payments, z.minimum_due - led.cycle_payments
        how = w['pay'] if w['pay'] not in ('mixed', 'late') else rng.choice(('full', 'full', 'short', 'min', 'random', 'over', 'none', 'undermin'))
        return {'full': full, 'short': full - 1, 'over': full + rng.choice((1, 5_000)), 'min': least, 'undermin': least - 1,
                'random': rng.randrange(1, max(2, full + 1)), 'none': 0}[how]

    def merchant(a, h, x, t):
        """The clearings and reversals of an approved request: [(time, record maker)]."""
        q, out, left = t + rng.choice((0, rng.randrange(1, 5 * DAY))), [], x
        if well:
            q = min(q, t + (H - 1) * DAY)
        for k in range(rng.choice((1, 1, 1, 2, 3))):
            if left < 1 or q >= end:
                break
            y, last = (left, True) if rng.random() < .4 else (rng.randint(1, left), rng.random() < .4)
            if not well and rng.random() < .06:
                y = min(99_999_999, y + 700)
            if rng.random() < .12:
                out.append((q, REVERSE(a + 1, h, x - left + y if not well else x - left + y - sum(e[2] for e in out if e[2]), q * NS), 0))
                if well:
                    break
            else:
                out.append((q, PART(a + 1, h, y, q * NS, k, int(not last)), y))
            left -= y
            if last and rng.random() < .9 or well and last:
                break
            q += rng.randrange(1, max(2, (H - 1) * DAY // 4 if well else H * DAY * 2 // 3))
            if well and q > t + (H - 1) * DAY:
                break
        return out
    epoch, later, tie = 0, [], 0
    for i, t in enumerate(ticks):
        put(TICK(t * NS))
        if not well and rng.random() < .02:
            put(TICK(rng.choice((t, t - 1, start - 1, end + 1)) * NS))
        if t % DAY == 0 or not well and rng.random() < .1:
            epoch += 1
            put(CHECKPOINT(epoch, t * NS))
        if i + 1 == len(ticks):
            break
        nxt, ev = ticks[i + 1], []
        span = nxt - t
        for a, w in enumerate(who):
            if not w.get('open') and w['at'] < nxt:
                opening(a, max(t, w['at']))
            if well and not w.get('open'):
                continue
            for _ in range(max(1, span // DAY)):
                if w['n'] < m.N and rng.random() < w['buy'] * min(1, span / DAY):
                    ev.append((t + rng.choice((0, span - 1, rng.randrange(span))), 'buy', a, rng.randint(1, w['big'])))
            led = m.ledger(a)
            v = led.cycles_closed
            if v and R >= 2:
                z = m.statement(a, v - 1)
                due = (z.due_day + 1) * DAY
                if v not in w['done'] and nxt > due - 9 * DAY:
                    w['done'].add(v)
                    q = due + rng.choice((-9 * DAY, -40_000, -1_800, -1, -1) if w['pay'] != 'late' and rng.random() < .8 else (0, 1, 1_800, DAY - 1, 3 * DAY))
                    x = amount(w, z, led)
                    if rng.random() < .3 and x > 1:
                        y = rng.randrange(1, x)
                        w['due'] += [(q - rng.randrange(3 * DAY), y), (q, x - y)]
                    else:
                        w['due'].append((q, x))
            for q, x in [e for e in w['due'] if e[0] < nxt]:
                w['due'].remove((q, x))
                while x > 0:
                    ev.append((min(end - 1, max(q, t)), 'pay', a, min(x, 99_999_999)))
                    x -= 99_999_999
            if R >= 2 and v and rng.random() < .01 * span / DAY:
                ev.append((t + rng.randrange(span), 'pay', a, rng.randint(1, w['big'])))
        ev += [e for e in later if e[0] < nxt]
        later = [e for e in later if e[0] >= nxt]
        ev = [(e[0], k, *e[1:]) for k, e in enumerate(ev)]
        heapq.heapify(ev)
        tie = len(ev)
        while ev:
            q, _, what, a, x = heapq.heappop(ev)
            w, own = who[a], 1 + a % m.I
            if what == 'record':
                put(x)
            elif what == 'pay':
                pair = [PAY(a + 1, A, w['num'], x, q * NS)]
                w['num'] += 1
                if not well and x > 1 and rng.random() < .15:    # two halves, the second number first
                    pair = [PAY(a + 1, A, w['num'], x - x // 2, q * NS), PAY(a + 1, A, w['num'] - 1, x // 2, q * NS)]
                    w['num'] += 1
                put(*pair)
            elif w['n'] < m.N:
                h, was = m.P0 + a * m.N + w['n'], len(m.egress)
                w['n'] += 1
                if not well and rng.random() < .1:           # posted without an approval
                    put(PART(a + 1, h, x, q * NS))
                    continue
                put(DECIDE(a + 1, h, x, q * NS, issuer=own), RECORD(a + 1, h, x, q * NS, issuer=own))
                if len(m.egress) == was:
                    continue
                for at, r, _ in merchant(a, h, x, q) if R >= 7 else [(min(end - 1, q + rng.randrange(1, 2 * DAY)), PART(a + 1, h, x, q * NS), x)]:
                    tie += 1
                    if at < nxt:
                        heapq.heappush(ev, (at, tie, 'record', a, r))
                    elif at < end:
                        later.append((at, 'record', a, r))
        if not well and rng.random() < .05:
            spoiled(t + rng.randrange(span))
    if not well and rng.random() < .3 and R >= 2:             # records after the last TICK: the barrier is not clean
        put(PAY(1, A, who[0]['num'], 123, (end - 1) * NS))
    put(CHECKPOINT(epoch + 1, ticks[-1] * NS), END())
    return par, recs
