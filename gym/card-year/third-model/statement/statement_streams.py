"""Seeded random record streams for the complete statement.  make(seed) -> (params, records), regular(seed) -> (params, records)

make: three of four streams are played on model A while they are made. The cardholder pays one cent below, at and above what a
statement requires, what it prints and its whole balance, in time, up to three days late, or after the next cut; the issuer
waives and corrects before the due day, in the window that ends it, in each of the next cycles, twice, and both in one window;
the interest it names is what was billed, a cent more than the bound, or anything. TICKs are missing for days or for two cycles.
The fourth is a stream of version 8 (../interest/interest_streams.py) into which records of kind 22 are thrown at random.
Every sixteenth stream has version 8, where kind 22 is not known, and every eighth is a year with two missed payments five to
eight statements apart, the first of them waived, corrected or left, with a payment held up just before the second or not. In
another sixteenth the payment for 36 months is a cent from the minimum of a statement, or equal to it.
regular: a well-formed stream: TICKs on every day, every record good, a correction only for a payment that came late."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_streams
from statement_a import (CHECKPOINT, CORRECTION, CREDIT, DAY_NS, DECIDE, END, MAX, NS, OPENRATE, PART, PAY, RECORD, R_STATEMENT, TICK, WAIVER,
                         Model, interest, seal, u)

DAY = 86_400                                                # seconds
RATES = 0, 0, 999, 2_400, 2_400, 2_999, 10_000


def make(seed):
    return level(seed) if seed % 16 == 5 else spaced(seed) if seed % 16 in (1, 9) else thrown(seed) if seed % 4 == 3 else played(seed, False)


def regular(seed):
    return played(seed, True)


def thrown(seed):
    rng = random.Random(29 * 10**9 + seed)
    par, recs = interest_streams.make(seed)
    par = {**par, 'R': 8 if seed % 16 == 7 else R_STATEMENT} if par['R'] == 8 else par
    if par['R'] == R_STATEMENT:
        par.update(LATE_FEE_FIRST_MAX=par['LATE_FEE_FIRST'], LATE_FEE_REPEAT_MAX=rng.choice((par['LATE_FEE_REPEAT'], 65_535)))
    g, out, t = Model(**{**par, 'R': R_STATEMENT, 'LATE_FEE_FIRST_MAX': 65_535, 'LATE_FEE_REPEAT_MAX': 65_535}), [], par['START_DAY'] * DAY_NS
    share = 12 * g.A * g.C / len(recs)
    for r in recs:
        out.append(r)
        if r[22] == 0xFC and g.START_NS <= u(r, 8, 8) < g.END_NS:
            t = u(r, 8, 8)
        while rng.random() < share / (1 + share):
            out.append(any_credit(rng, g, t))
    return par, out


def spaced(seed):
    rng = random.Random(43 * 10**9 + seed)
    first, apart, what = rng.randint(1, 2), rng.choice((5, 6, 7, 7, 7, 8)), rng.choice((None, WAIVER, WAIVER, CORRECTION))
    odd = rng.random() < .2                                 # a repeat amount below the first
    twice = not odd and rng.random() < .7                   # and a wrong fee one statement before the second missed one
    what = CORRECTION if twice and rng.random() < .3 else what
    both = twice and what == CORRECTION                     # two corrections in one window, the later statement first
    fees = (4_100, 3_000) if odd else (3_000, 4_100)
    par = dict(R=R_STATEMENT, A=1, START_DAY=21_184, DAYS=360, N=3, I=1, RUN_TAG=1 + seed, LATE_FEE_FIRST=fees[0], LATE_FEE_REPEAT=fees[1],
               LATE_FEE_FIRST_MAX=4_100, LATE_FEE_REPEAT_MAX=4_100)
    m, recs, num = Model(**par), [], 0

    def put(r):
        recs.append(r)
        m.push(r)
    put(OPENRATE(1, MAX, 1, rng.choice((0, 2_400)), m.START_NS - NS))
    for d in range(par['START_DAY'], par['START_DAY'] + par['DAYS'] + 1):
        put(TICK(d * DAY_NS))
        if d % 5 == 0:
            put(CHECKPOINT(d, d * DAY_NS))
        if d == par['START_DAY'] + 9:
            for r in DECIDE(1, m.P0, 700_000, d * DAY_NS, issuer=1), RECORD(1, m.P0, 700_000, d * DAY_NS, issuer=1), PART(1, m.P0, 700_000, d * DAY_NS):
                put(r)
        v = m.ledger(0).cycles_closed
        if d == par['START_DAY'] + par['DAYS'] or not v:
            continue
        last, need = v - 1, m.judge(0).required[v - 1]
        held_up = last == (first if odd else first + apart - 1 if twice else None)
        missed = last == first + (1 if odd else apart) or last == first and not odd
        if need and not missed and d == m.statement(0, last).due_day + (2 if held_up else -2):
            put(PAY(1, 1, num, need, d * DAY_NS))
            num += 1
        if what and not odd and v > first and d == m.statement(0, first).due_day + 4 and not both:
            put(CREDIT(m, 1, first, what, 0, d * DAY_NS))
        wrong = first if odd else first + apart - 1
        if (odd or twice) and v > wrong + 1 and d == m.statement(0, wrong + 1).due_day + 3:
            put(CREDIT(m, 1, wrong, CORRECTION, 0, d * DAY_NS))
            if both:
                put(CREDIT(m, 1, first, CORRECTION, 0, d * DAY_NS))
    put(CHECKPOINT(m.END_NS // DAY_NS + 1, m.END_NS))
    put(END())
    return par, recs


def level(seed):
    """One purchase at rate 0 and never a payment: S2 has a late fee in its minimum, and its payment for 36 months is that minimum,
    a cent more or a cent less."""
    rng = random.Random(41 * 10**9 + seed)
    par = dict(R=R_STATEMENT, A=1, START_DAY=21_184, DAYS=100, N=3, I=1, RUN_TAG=1 + seed)
    m, recs, off = Model(**par), [], rng.choice((0, 0, -1, 1))
    x = rng.choice([x for x in range(137_000, 139_500) if -(-(x + 2_500) // 36) == (x + 2_500) // 100 + 2_500 + off])
    t, h = m.START_NS + 9 * DAY_NS, m.P0
    for r in ([OPENRATE(1, MAX, 1, 0, m.START_NS - NS)] + [TICK(m.START_NS + d * DAY_NS) for d in range(10)]
              + [DECIDE(1, h, x, t, issuer=1), RECORD(1, h, x, t, issuer=1), PART(1, h, x, t)]
              + [r for d in range(10, 101) for r in (TICK(m.START_NS + d * DAY_NS), CHECKPOINT(d, m.START_NS + d * DAY_NS))] + [END()]):
        recs.append(r)
        m.push(r)
    return par, recs


def any_credit(rng, g, t):
    acc, why, k = rng.randint(1, g.A), rng.choice((1, 2)), rng.random()
    x = 0 if why == WAIVER or rng.random() < .4 else rng.choice((1, 500, 5_000, MAX))
    r = bytearray(CREDIT(g, acc, rng.randrange(g.C), why, x, t))
    if k < .06: r[68] = rng.choice((0, 3, 4, 255))
    elif k < .10: r[24:32] = rng.choice((-1, MAX + 1, 1 if why == WAIVER else -1)).to_bytes(8, 'little', signed=True)
    elif k < .13: r[rng.choice((69, 70, 100, 127, 32))] = 1
    elif k < .16: r[16:20] = rng.choice((acc, g.Q0 - 1, g.slot_count, g.slot_count - 1)).to_bytes(4, 'little')
    elif k < .19: r[64:68] = rng.choice((0, g.A + 1, 1 + acc % g.A)).to_bytes(4, 'little')
    elif k < .21: r[8:16] = rng.choice((g.OPEN_NS - 1, g.END_NS)).to_bytes(8, 'little')
    elif k < .22: r[44] = 0
    return seal(r) if r[44] else bytes(r)


def ticks_of(rng, start, days, well):
    out, i = [], 0
    while i <= days:
        out.append(start + i * DAY)
        i += 1
        if well or rng.random() > .03:
            if not well and rng.random() < .04 and i <= days:
                out.append(out[-1] + rng.choice((1, 40_000, DAY - 1)))    # a window inside a day
            continue
        i += rng.choice((1, 2, 5, 12, 33, 64))
        if rng.random() < .5 and i <= days:
            out.append(start + i * DAY - rng.randrange(1, DAY))
    return sorted({t for t in out if t <= start + days * DAY})


def played(seed, well):
    rng = random.Random((31 if well else 37) * 10**9 + seed)
    old = not well and seed % 16 == 4
    A, days = rng.choice((1, 1, 2)), rng.choice((100, 130, 200, 270))
    first, repeat = rng.choice(((3_000, 4_100), (3_000, 4_100), (3_000, 4_100), (0, 0), (2_000, 65_535), (4_100, 3_000), (0, 4_100)))
    par = dict(R=8 if old else R_STATEMENT, A=A, START_DAY=rng.choice((21_184, 21_458, 21_184 + rng.randrange(366))), DAYS=days,
               N=rng.choice((3, 6)), I=1, RUN_TAG=1 + seed, LATE_FEE_FIRST=first, LATE_FEE_REPEAT=repeat, HOLD_DAYS=7)
    if not old:
        par.update(LATE_FEE_FIRST_MAX=rng.choice((first, 65_535)), LATE_FEE_REPEAT_MAX=max(repeat, rng.choice((4_100, 65_535))))
    m, recs = Model(**par), []
    g = Model(**{**par, 'R': R_STATEMENT, 'LATE_FEE_FIRST_MAX': 65_535, 'LATE_FEE_REPEAT_MAX': 65_535}) if old else m
    start, end = par['START_DAY'] * DAY, (par['START_DAY'] + days) * DAY

    def put(r):
        did = m.push(r)
        recs.append(r)
        assert not well or not did.startswith('dead'), did
    who = [dict(day=rng.choice((1, 1, 5, 6, 15, 28, rng.randint(1, 28))), rate=rng.choice(RATES), n=0, num=0, seen=0, tried=set(),
                big=rng.choice((6_000, 60_000, 500_000, 500_000)), slack=rng.choice((.1, .4, .8)), kind=rng.choice((.3, .7)), plan=[]) for _ in range(A)]
    for a, w in enumerate(who):
        put(OPENRATE(a + 1, MAX, w['day'], w['rate'], (start - 3_600) * NS))
    ticks, epoch = ticks_of(rng, start, days, well), 0
    for t, nxt in zip(ticks, ticks[1:] + [None]):
        put(TICK(t * NS))
        if t % DAY == 0 or rng.random() < .3:
            epoch += 1
            put(CHECKPOINT(epoch, t * NS))
        if nxt is None:
            break
        ev = []
        for a, w in enumerate(who):
            led = m.ledger(a)
            v = led.cycles_closed
            if w['n'] < m.N and rng.random() < (.5 if w['n'] == 0 else .03) * max(1, (nxt - t) // DAY):
                x = rng.randint(w['big'] // 3, w['big'])
                ev.append((t + rng.randrange(nxt - t), 'buy', a, x))
            if v and v != w['seen'] and nxt > (m.statement(a, v - 1).due_day - 4) * DAY:
                w['seen'] = v
                z, got = m.statement(a, v - 1), None if old else m.judge(a)
                due = (z.due_day + 1) * DAY
                asks = z.minimum_due if old else got.required[v - 1]
                whole = z.new_balance if old else got.balance[v - 1]
                x = rng.choice((asks, asks, asks, z.minimum_due, whole, whole, asks // 2, 0)) + rng.choice((0, 0, 0, -1, 1))
                late = rng.random() < w['slack']
                q = due + (rng.choice((0, 1, 3_600, DAY, 2 * DAY, 2 * DAY, 3 * DAY, 12 * DAY)) if late else rng.choice((-1, -1_800, -DAY, -3 * DAY)))
                if x > 0:
                    w['plan'].append((q, 'pay', a, min(x, MAX)))
                if not late and x > 1 and rng.random() < .2:
                    w['plan'].append((due + DAY, 'pay', a, rng.randrange(1, x)))
                if late and x >= asks > 0 and rng.random() < w['kind']:
                    w['plan'].append((q + rng.choice((-3 * DAY, 0, 1, 2 * DAY, 9 * DAY, 20 * DAY, 32 * DAY, 45 * DAY, 75 * DAY)) if not well
                                      else q + rng.choice((1, 8 * DAY, 12 * DAY, 30 * DAY, 60 * DAY)), 'correct', a, v - 1))
                if rng.random() < .3 and (late or x < asks):
                    w['plan'].append((due + rng.choice((-20 * DAY, -1, 0, 3 * DAY, 20 * DAY, 40 * DAY)) if not well
                                      else due + rng.randint(3, 25) * DAY, 'waive', a, v - 1))
            if not well and rng.random() < .01 and v:
                w['plan'].append((t, rng.choice(('waive', 'correct')), a, rng.randrange(m.C)))
            ev += [e for e in w['plan'] if e[0] < nxt]
            w['plan'] = [e for e in w['plan'] if e[0] >= nxt]
        for q, what, a, x in sorted(ev):
            w, q = who[a], min(end - 1, max(q, t))
            if what == 'buy':
                h, w['n'] = m.P0 + a * m.N + w['n'], w['n'] + 1
                put(DECIDE(a + 1, h, x, q * NS, issuer=1))
                put(RECORD(a + 1, h, x, q * NS, issuer=1))
                put(PART(a + 1, h, x, q * NS))
            elif what == 'pay':
                put(PAY(a + 1, A, w['num'], x, q * NS))
                w['num'] += 1
            else:
                why, y = (WAIVER, 0) if what == 'waive' else (CORRECTION, 0)
                if well and why == WAIVER and not (m.statement(a, x + 1).late_fee if x + 1 < m.ledger(a).cycles_closed else m.ledger(a).cycle_late_fee):
                    continue
                if why == CORRECTION:
                    n = m.ledger(a).cycles_closed
                    billed = [interest(m.statement(a, c).interest_sum, m.auth(a).rate) for c in range(n)]
                    free = m.room(a, x) if x < n and not old else 0
                    y = rng.choice((sum(billed[x + 1:]), free, billed[x + 1] if x + 1 < n else 0, 0) if well
                                   else (sum(billed[x + 1:]), free, free + 1, max(0, free - 1), free // 2, 0, 700, MAX))
                    y = min(y, MAX)
                r = CREDIT(g, a + 1, x, why, y, q * NS)
                put(r)
                if not well and rng.random() < .15:
                    put(rng.choice((r, CREDIT(g, a + 1, x, why, 0 if why == WAIVER else 5, q * NS), CREDIT(g, a + 1, x, 3 - why, 0, q * NS))))
        if not well and rng.random() < .02 and not old:
            put(any_credit(rng, g, t * NS))
        if not well and rng.random() < .01 and not old:        # a record that was there before comes once more
            put(rng.choice(recs))
    if not well and rng.random() < .3 and not old:
        put(CREDIT(g, 1, rng.randrange(m.C), WAIVER, 0, (end - 1) * NS))
    put(CHECKPOINT(epoch + 1, ticks[-1] * NS))
    put(END())
    return par, recs
