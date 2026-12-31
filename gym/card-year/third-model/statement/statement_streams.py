"""Seeded random record streams for the complete statement.  make(seed), regular(seed), edge(seed) -> (params, records)

make: three of four streams are played on model A while they are made. The cardholder pays one cent below, at and above what a
statement requires, what it prints and its whole balance, in time, up to three days late, or after the next cut; and once a correction
has lowered a statement, a cent below, at and above what is still missing of it after its due day. The issuer waives and corrects before
the due day, in the window that ends it, in each of the next cycles, twice, and both in one window; the amount and the days it names
are those of the payment, or a cent, a day or a cycle beside them. TICKs are missing for days or for two cycles. The fourth is a stream
of version 8 (../interest/interest_streams.py) into which records of kind 22 are thrown at random. Every sixteenth stream has version 8,
where kind 22 is not known, and every eighth is a year with two missed payments five to eight statements apart, the first of them waived,
corrected or left, with a payment held up just before the second or not. In another sixteenth the payment for 36 months is a cent from
the minimum of a statement, or equal to it.
edge: a credit whose day is the due day or the closing day of the next statement, or the day beside it, and a payment for that
statement of what it then requires, or a cent beside it.
regular: a well-formed stream: TICKs on every day, every record good, a correction only for a payment that came late, with its days."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_streams
from statement_a import (CHECKPOINT, CORRECTION, CREDIT, DAY_NS, DECIDE, END, MAX, NS, OPENRATE, PART, PAY, RECORD, R_STATEMENT, TICK, WAIVER,
                         Model, seal, u)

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
    came = {}                                               # by statement: the payment and its two days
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
        held_up |= what == CORRECTION and not odd and last == first
        missed = last == first + (1 if odd else apart) or last == first and not odd and not held_up
        due = m.statement(0, last).due_day
        if need and not missed and d == due + (2 if held_up else -2):
            put(PAY(1, 1, num, need, d * DAY_NS))
            num += 1
            came[last] = need, (due - 2, due + 2)
        if what and not odd and v > first and d == m.statement(0, first).due_day + 4 and not both:
            x, days = came[first] if what == CORRECTION else (0, (0, 0))
            put(CREDIT(m, 1, first, what, x, d * DAY_NS, days))
        wrong = first if odd else first + apart - 1
        if (odd or twice) and v > wrong + 1 and d == m.statement(0, wrong + 1).due_day + 3:
            for j in (wrong, first) if both else (wrong,):
                put(CREDIT(m, 1, j, CORRECTION, came[j][0], d * DAY_NS, came[j][1]))
    put(CHECKPOINT(m.END_NS // DAY_NS + 1, m.END_NS))
    put(END())
    return par, recs


def edge(seed):
    rng = random.Random(47 * 10**9 + seed)
    waive, off, x, rate = seed % 2 == 0, rng.choice((-1, 0, 0, 1)), rng.randint(300_000, 500_000), rng.choice((0, 0, 2_400))
    par = dict(R=R_STATEMENT, A=1, START_DAY=21_184, DAYS=100, N=3, I=1, RUN_TAG=1 + seed)
    m, recs, num = Model(**par), [], 0

    def put(r):
        recs.append(r)
        m.push(r)
    put(OPENRATE(1, MAX, 1, rate, m.START_NS - NS))
    late = seed % 8 == 3                                    # no TICK from 26 February to 4 March, and a second day after the closing day
    for d in range(21_184, 21_285):
        t = d * DAY_NS
        if not (late and 21_240 <= d < 21_248):
            put(TICK(t))
            put(CHECKPOINT(d - 21_183, t))
        v = m.ledger(0).cycles_closed
        pays = []
        if d == 21_203:
            for r in DECIDE(1, m.P0, x, t, issuer=1), RECORD(1, m.P0, x, t, issuer=1), PART(1, m.P0, x, t):
                put(r)
        if d == 21_190:                                     # a correction without an amount: a dead letter
            put(CREDIT(m, 1, 1, CORRECTION, 0, t + 3_600 * NS, (21_200, 21_202)))
        if v == 2:
            first = m.statement(0, 1)
            if not waive and d == first.due_day + 2:
                pays = [first.minimum_due]
            if not waive and d == 21_244 + off:             # around 1 March, the closing day of the next statement
                put(CREDIT(m, 1, 1, CORRECTION, first.minimum_due, t + DAY_NS // 2, (first.due_day, 21_245 if late else first.due_day + 2)))
        if v == 3:
            z = m.statement(0, 2)
            if not waive and d == 21_244 + off:
                put(CREDIT(m, 1, 1, CORRECTION, m.statement(0, 1).minimum_due, t + DAY_NS // 2, (m.statement(0, 1).due_day, m.statement(0, 1).due_day + 2)))
            if waive and d == z.due_day + off:
                put(CREDIT(m, 1, 1, WAIVER, 0, t + DAY_NS // 2))
            if d == z.due_day - 2:
                b, i = z.new_balance - z.late_fee, z.interest_sum * rate // 3_650_000
                pays = [(max(2_500, b // 100 + i) if waive else m.judge(0).required[2]) + rng.choice((-1, 0, 0, 1))]
        for y in pays:
            put(PAY(1, 1, num, y, t + 3_600 * NS))
            num += 1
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
    day, last = min(max(t // DAY_NS, g.START_DAY), g.START_DAY + g.DAYS - 1), g.START_DAY + g.DAYS - 1
    e = min(last, max(g.START_DAY + 1, day + rng.choice((-40, -9, -1, 0, 1, 20))))
    x, days = (0, (0, 0)) if why == WAIVER or e <= g.START_DAY else (rng.choice((1, 500, 5_000, 40_000, MAX)), (max(g.START_DAY, e - rng.choice((1, 2, 9, 35))), e))
    r = bytearray(CREDIT(g, acc, rng.randrange(g.C), why, x, t, days))
    if k < .06: r[68] = rng.choice((0, 3, 4, 255))
    elif k < .10: r[24:32] = rng.choice((-1, MAX + 1, 1 if why == WAIVER else -1)).to_bytes(8, 'little', signed=True)
    elif k < .13: r[rng.choice((69, 70, 80, 100, 127, 32))] = 1
    elif k < .16: r[16:20] = rng.choice((acc, g.Q0 - 1, g.slot_count, g.slot_count - 1)).to_bytes(4, 'little')
    elif k < .19: r[64:68] = rng.choice((0, g.A + 1, 1 + acc % g.A)).to_bytes(4, 'little')
    elif k < .21: r[8:16] = rng.choice((g.OPEN_NS - 1, g.END_NS)).to_bytes(8, 'little')
    elif k < .22: r[44] = 0
    elif k < .28: r[72:80] = b''.join(x.to_bytes(4, 'little') for x in rng.choice(((e, e), (g.START_DAY - 1, e), (day, last + 1), (e, e - 1), (0, 0), (0, e), (day, 0))))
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
    who = [dict(day=rng.choice((1, 1, 5, 6, 15, 28, rng.randint(1, 28))), rate=rng.choice(RATES), n=0, num=0, seen=0, fixed=0, tried=set(),
                big=rng.choice((6_000, 60_000, 500_000, 500_000)), slack=rng.choice((.1, .4, .8)), kind=rng.choice((.3, .7)), plan=[]) for _ in range(A)]
    for a, w in enumerate(who):
        put(OPENRATE(a + 1, MAX, w['day'], w['rate'], (start - 3_600) * NS))
    ticks, epoch = ticks_of(rng, start, days, well), 0
    in_book = lambda q: max(t for t in ticks if t <= min(end - 1, max(q, start))) // DAY    # the day from which a payment of second q counts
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
                                      else q + rng.choice((DAY, 8 * DAY, 12 * DAY, 30 * DAY, 60 * DAY)), 'correct', a,
                                      (v - 1, min(x, MAX), in_book(due - rng.choice((1, DAY, 4 * DAY, 15 * DAY))), in_book(q))))
                if rng.random() < .3 and (late or x < asks):
                    w['plan'].append((due + rng.choice((-20 * DAY, -1, 0, 3 * DAY, 20 * DAY, 40 * DAY)) if not well
                                      else due + rng.randint(3, 25) * DAY, 'waive', a, v - 1))
            if not well and rng.random() < .01 and v:
                w['plan'].append((t, 'waive', a, rng.randrange(m.C)) if rng.random() < .5 else
                                 (t, 'correct', a, (rng.randrange(m.C), rng.choice((1, 3_000, 90_000)), t // DAY - rng.randrange(1, 45), t // DAY - rng.randrange(-5, 1))))
            if v and not old and w['fixed'] == v and nxt > (m.statement(a, v - 1).due_day + 1) * DAY and rng.random() < .5:
                got, w['fixed'] = m.judge(a), 0             # what is still missing of a statement that a correction has lowered
                more = rng.choice((got.required, got.required, got.balance))[v - 1] - led.cycle_payments - m.window(led) + rng.choice((-1, 0, 0, 1))
                if 0 < more <= MAX:
                    ev.append((t + rng.randrange(nxt - t), 'pay', a, more))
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
                n = m.ledger(a).cycles_closed
                if what == 'waive':
                    if well and not (m.statement(a, x + 1).late_fee if x + 1 < n else m.ledger(a).cycle_late_fee):
                        continue
                    r = CREDIT(g, a + 1, x, WAIVER, 0, q * NS)
                else:
                    j, y, right, came = x
                    if not well and rng.random() < .25:     # not quite what happened
                        y, right, came = max(1, y + rng.choice((-1, 0, 1))), right + rng.choice((-31, -1, 0)), came + rng.choice((0, 0, 1, 25))
                    came = min(max(came, m.START_DAY + 1), m.START_DAY + m.DAYS - 1)
                    right = min(max(right, m.START_DAY), came - 1)
                    r, w['fixed'] = CREDIT(g, a + 1, j, CORRECTION, y, q * NS, (right, came)), n
                put(r)
                if not well and rng.random() < .15:
                    put(rng.choice((r, seal(r[:24] + (500).to_bytes(8, 'little') + r[32:]) if what == 'correct' else r,
                                    CREDIT(g, a + 1, x if what == 'waive' else x[0], WAIVER, 0, q * NS))))
        if not well and rng.random() < .02 and not old:
            put(any_credit(rng, g, t * NS))
        if not well and rng.random() < .01 and not old:        # a record that was there before comes once more
            put(rng.choice(recs))
    if not well and rng.random() < .3 and not old:
        put(CREDIT(g, 1, rng.randrange(m.C), WAIVER, 0, (end - 1) * NS))
    put(CHECKPOINT(epoch + 1, ticks[-1] * NS))
    put(END())
    return par, recs
