"""Seeded random record streams for rules version 11.  make(seed), regular(seed), story(seed), again(seed), overlap(seed) -> (params, records)

A stream of version 8 (../interest/interest_streams.py) is played on model A of version 11, and disputes are put into it as it goes:
claims of parts that were posted, whole, in part and above their amount, with each reason, soon, late, and on both sides of the 60
days; claims that name another posting, another day or nothing; claims of payments that nobody credited; verdicts of each kind on
both sides of the last day, before their claim, and none. Some accounts pay next to nothing for a while, so that fees and
interest have been charged before the claim. Payments of a disputed account are often made to fall on what a statement
still asks for, in all or at least, and one cent to either side. Every sixteenth stream has a version below 11.
regular: every property of a well-formed stream (DISP-111, DISP-112).
story: one or two accounts with few purchases of round amounts, missed and met statements, and payments that would meet a statement if
one purchase were not on it; most fees and interest that are credited come from here.
again: the same money claimed two to four times, one claim after another.
overlap: the same money claimed two to four times in each of the ways in which claims can meet, which KINDS lists."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_streams
from disputes_a import (CHECKPOINT, CLAIMED, DAY_NS, END, FOUND, NS, OPENED, OPENRATE, PART, PAY, TICK, Book, Model, minimum8, u)


def make(seed):
    par, recs = interest_streams.make(seed)
    rng = random.Random(29 * 10**9 + seed)
    par['R'] = 11 if par['R'] == 8 else par['R']
    if par['R'] == 11:
        par['D'] = rng.choice((0, 1, 3, 8, 8, 20)) if seed % 4 == 3 else rng.choice((2, 5, 8, 8, 20))
    return woven(par, recs, rng, False)


def regular(seed):
    par, recs = interest_streams.regular(seed)
    return woven({**par, 'R': 11, 'D': 20}, recs, random.Random(31 * 10**9 + seed), True)


def woven(par, recs, rng, well):
    if par['R'] < 11:
        if rng.random() < .5:                               # kinds 9 and 10 are not known there
            i = rng.randrange(len(recs))
            t = max(1, u(recs[i], 8, 8))
            recs = recs[:i] + [CLAIMED(1, 1, 1, 5, 21_200, t), FOUND(1, 1, 1, 5, t)] + recs[i:]
        return par, recs
    m, out = Model(**par), []
    A, N, D = m.A, m.N, m.D
    posted, waiting = {a: [] for a in range(A)}, []         # by account: (approval slot, part, amount, posting day, statement)
    used, how = {a: 0 for a in range(A)}, {a: rng.choice(('often', 'often', 'some', 'rare')) for a in range(A)}
    rate = {'often': .12, 'some': .04, 'rare': .01}
    lazy = {a: rng.random() < .6 for a in range(A)}         # pays next to nothing, more often than not
    planned = []                                            # (time, record maker) of verdicts to come

    def put(r):
        did = m.push(r)
        out.append(r)
        return did

    def claim(a, t):
        k, v = used[a], m.ledger(a).cycles_closed
        if k >= D and well:
            return
        reason = rng.choice((1, 3, 3, 3, 4))
        today = t // DAY_NS
        if reason == 4:
            day = max(m.START_DAY, today - rng.choice((0, 1, 5, 20, 45, 70)))
            g = next((c for c in range(v) if m.statement(a, c).cut_day > day), v)
            app, part, x = 0, 0, rng.choice((1, 2_500, 30_000, rng.randint(1, 200_000)))
        else:
            near = [p for p in posted[a] if not well or reason == 1 or p[4] >= v or today <= m.statement(a, p[4]).cut_day + 60]
            if not near:
                return
            app, part, whole, day, g = rng.choice(near[-4:] if rng.random() < .3 else near)
            x = whole if rng.random() < .6 else rng.choice((1, max(1, whole // 3), max(1, whole - 1), min(99_999_999, whole + 1)))
        if well:
            same = [d for d in m.disputes(a) if d.state != 6 and (d.reason, d.approval_slot, d.part) == (reason, app, part)
                    and (app or (d.posted_on, d.claim_amount) == (day - m.START_DAY, x))]
            item = m.slot(app) if app else None
            takes = lambda d: d.disputed if d.state == OPENED else d.credited if d.state else d.claim_amount    # one of this very step waits
            left = item.posted - sum(takes(d) for d in m.disputes(a) if d.approval_slot == app) if item else 1
            if item:                                        # nor more than is left of the part (DISP-112)
                left = min(left, whole - sum(takes(d) for d in m.disputes(a) if (d.approval_slot, d.part) == (app, part)))
            if same or left < 1 or m.auth(a).status != 1 or reason == 4 and g < v and today > m.statement(a, g).cut_day + 60:
                return
            x = min(x, left) if item else x
        else:
            z = rng.random()
            if z < .04: day = min(m.END_NS // DAY_NS - 1, day + rng.choice((1, 30)))
            elif z < .07: g = min(m.C, max(0, g + rng.choice((-1, 1))))
            elif z < .10: part = rng.randrange(32) if app else part
            elif z < .13 and app: app = m.P0 + a * N + rng.randrange(N)
        used[a] += 1
        if not well and rng.random() < .08:
            k = rng.randrange(max(1, D + 1))                # a place that is taken, or none
        h = m.Q0 + a * D + k
        r = CLAIMED(a + 1, h, app, x, day, t, reason, part, g)
        ruled = rng.random() < .85
        if not well and ruled and rng.random() < .05:       # the verdict overtakes its claim
            put(FOUND(a + 1, h, rng.choice((1, 2, 3)), max(1, x // 2), t))
            ruled = False
        put(r)
        if not well and rng.random() < .05:
            put(CLAIMED(a + 1, h, app, x + rng.choice((0, 1)), day, t, reason, part, g))
        if ruled:
            waiting.append((h, a, x))

    def decide(t):                                          # verdicts for the claims that a step has taken in
        for h, a, x in waiting:
            d = m.slot(h) if h < m.slot_count else None
            if d and d.state == OPENED:
                last = m.START_DAY + d.resolve_on
                day = rng.choice((last, last, last - 1, *(t // DAY_NS + rng.randrange(n) for n in (1, 5, 15, 30, 60)),
                                  *(() if well else (last + 1,))))
                day = min(day, last) if well else day
                at = max(t, day * DAY_NS + rng.choice((0, DAY_NS // 2, DAY_NS - 1)))
                planned.append((at, h, a, d.disputed))
        waiting.clear()
    n = 0
    while n < len(recs):
        # one window: the data records up to the next control record
        w = []
        while n < len(recs) and recs[n][22] == 1:
            w.append(recs[n])
            n += 1
        t0, t1 = max(m.OPEN_NS, m.slot(0).last_settle_ns or m.OPEN_NS), next((u(r, 8, 8) for r in recs[n:] if r[22] == 0xFC and u(r, 8, 8) > (m.slot(0).last_settle_ns or 0)), m.END_NS)
        t1 = min(t1, m.END_NS)
        taken = []
        if t0 < t1:
            decide(t0)
            extra = [(p[0], 'found', *p[1:]) for p in planned if p[0] < t1]
            planned = [p for p in planned if p[0] >= t1]
            days = max(1, (t1 - t0) // DAY_NS)
            for a in range(A):
                for _ in range(min(6, days)):
                    if rng.random() < rate[how[a]] * min(1, (t1 - t0) / DAY_NS):
                        extra.append((rng.randrange(t0, t1), 'claim', a))
            w = sorted([(u(r, 8, 8), 'data', r) for r in w] + extra, key=lambda e: e[0]) if well or rng.random() < .97 else extra + [(0, 'data', r) for r in w]
        else:
            w = [(0, 'data', r) for r in w]
        for t, what, *e in w:
            if what == 'claim':
                claim(e[0], t)
            elif what == 'found':
                h, a, x = e
                y = rng.choice((x, x, x, min(99_999_999, x + 5), max(1, x - 1), max(1, x // 2)))
                put(FOUND(a + 1, h, rng.choice((1, 1, 1, 2, 2, 3)), y, t))
                if not well and rng.random() < .05:
                    put(FOUND(a + 1, h, rng.choice((1, 2, 3)), y, t))
            else:
                r = e[0]
                if u(r, 20, 2) == 5 and 1 <= u(r, 64, 4) <= A and r[44] & 1 and rng.random() < .8:
                    a = u(r, 64, 4) - 1
                    v = m.ledger(a).cycles_closed
                    if v and any(1 <= d.state <= 6 for d in m.disputes(a)):
                        b, led = Book(m, a), m.ledger(a)
                        x = rng.choice((b.B, b.B, b.Q))(v - 1, v) - led.cycle_payments - m.window(led) + rng.choice((0, 0, -1, 1))
                        if 1 <= x <= 99_999_999:
                            r = PAY(a + 1, A, u(r, 68, 2), x, u(r, 8, 8))
                    if lazy[a] and rng.random() < .6:
                        r = PAY(a + 1, A, u(r, 68, 2), rng.choice((1, 900, 2_499, 2_500)), u(r, 8, 8))
                did = put(r)
                if did == 'applied' and u(r, 20, 2) == 4:
                    taken.append((u(r, 16, 4), r[80], u(r, 24, 8)))
        if n < len(recs):
            r = recs[n]
            n += 1
            was = [m.ledger(a).cycles_closed for a in range(A)]
            if put(r) == 'tick':
                for h, part, x in taken:
                    a = (h - m.P0) // N
                    posted[a].append((h, part, x, (u(r, 8, 8) - 1) // DAY_NS, was[a]))
            elif taken:                                     # another control record inside a window: its parts are looked for no more
                pass
    return par, out


def story(seed):
    rng = random.Random(37 * 10**9 + seed)
    A, days = rng.choice((1, 1, 2)), rng.choice((70, 100, 130, 200, 260))
    par = dict(R=11, A=A, START_DAY=rng.choice((21_184, 21_184 + rng.randrange(366), 21_458, 21_549 - rng.randrange(60))), DAYS=days, N=9, I=1, D=8,
               RUN_TAG=1 + seed, LATE_FEE_FIRST=rng.choice((3_000, 3_000, 3_000, 800, 65_535)), LATE_FEE_REPEAT=rng.choice((4_100, 4_100, 0, 9_000)), HOLD_DAYS=7)
    m, out, plan = Model(**par), [], []
    start = m.START_DAY

    def put(r):
        out.append(r)
        return m.push(r)

    def at(day):                                            # a moment of a day, often its first or its last
        return day * DAY_NS + rng.choice((0, DAY_NS - 1, rng.randrange(DAY_NS)))
    who = []
    for a in range(A):
        w = dict(items=[], pay=0, used=0, first=[], style=rng.choice(('none', 'mixed', 'mixed', 'item', 'item', 'full')), later=[])
        who.append(w)
        put(OPENRATE(a + 1, 99_999_999, rng.choice((1, 1, 2, 5, 6, 15, 28, rng.randint(1, 28))), rng.choice((0, 999, 2_499, 2_499, 7_300, 10_000)), m.START_NS))
        for n in range(rng.choice((1, 2, 2, 3, 4, 6))):
            plan.append((at(start + rng.choice((0, 1, rng.randrange(5), rng.randrange(35), rng.randrange(days)))), a, 'buy', n))
    edge = random.Random(41 * 10**9 + seed) if seed % 5 == 3 else None
    late = rng.random() < .25                               # a stream with missing TICKs
    day, epoch, t0 = start, 0, start * DAY_NS
    while day < start + days:
        step = rng.choice((1, 1, 1, 1, 2, 4, 9, 33)) if late and rng.random() < .15 else 1
        t1 = min((day + step) * DAY_NS + (rng.randrange(1, DAY_NS // NS) * NS if late and rng.random() < .1 else 0), m.END_NS)
        for a, w in enumerate(who):
            v, led = m.ledger(a).cycles_closed, m.ledger(a)
            if v and v not in w['first'] and m.statement(a, v - 1).due_day - day < rng.choice((3, 12, 22)):
                w['first'].append(v)                        # what is paid for this statement, and when
                z, book = m.statement(a, v - 1), Book(m, a)
                item = rng.choice(w['items'])[2] if w['items'] else 0
                kept, extra = z.new_balance - item, rng.choice((0, 0, z.late_fee, z.new_balance - z.previous_balance - z.purchases - z.late_fee + z.payments))
                how = {'none': rng.choice(('none', 'none', 'none', 'least')), 'full': rng.choice(('full', 'full', 'asked'))}.get(w['style']) or rng.choice(
                    ('none', 'full', 'least', 'kept', 'kept', 'kept least', 'asked', 'asked least', 'some'))
                x = {'none': 0, 'full': z.new_balance, 'least': z.minimum_due, 'kept': kept - extra, 'kept least': minimum8(kept - extra, 0, 0), 'some': rng.randint(1, max(1, z.new_balance)),
                     'asked': book.B(v - 1, v), 'asked least': book.Q(v - 1, v)}[how] + rng.choice((0, 0, 0, 1, -1))
                if x > 1 and how != 'none':
                    q = z.due_day + rng.choice((-15, -3, 0, 0, 1, 2, 5))
                    plan.append((max(t0, at(q)), a, 'pay', x))
            for n, part, x, seen, g in w['items']:
                if edge and g < v and w['used'] < 8 and day - m.statement(a, g).cut_day in (60, 61) and edge.random() < .5:
                    plan.append((max(t0, day * DAY_NS + edge.choice((0, DAY_NS - 1))), a, 'claim', (m.P0 + a * m.N + n, x, seen, g, 3, part)))
                    w['used'] += 1                          # on the last day of a claim, or on the day after
                hard = led.grace or v > 1 and m.statement(a, v - 1).late_fee
                if w['used'] < 8 and rng.random() < (.07 if hard else .01) * step and (rng.random() < .1 or (n, part) not in w['later']):
                    w['later'].append((n, part))
                    reason = rng.choice((1, 1, 3))
                    plan.append((rng.randrange(t0, t1), a, 'claim', (m.P0 + a * m.N + n, rng.choice((x, x, x, x, x // 2 + 1, x + 1)), seen, g, reason, part)))
                    w['used'] += 1
            if v and w['used'] < 8 and rng.random() < .006 * step and w['pay']:
                g = rng.choice((v, v, max(0, v - 1)))
                seen = min(day, rng.randrange(m.statement(a, g - 1).cut_day if g else start, (m.statement(a, g).cut_day if g < v else day) + 1))
                plan.append((rng.randrange(t0, t1), a, 'claim', (0, rng.choice((2_500, m.statement(a, max(0, g - 1)).minimum_due or 1, rng.randint(1, 90_000))), seen, g, 4, 0)))
                w['used'] += 1
        now = sorted((p for p in plan if p[0] < t1), key=lambda p: p[0])
        plan = [p for p in plan if p[0] >= t1]
        fresh = []
        for t, a, what, x in now:
            t, w = max(t, t0), who[a]
            if what == 'buy':
                y, parts = rng.choice((1_500, 2_600, 60_000, 100_000, 100_000, 600_000, rng.randint(1, 400_000))), rng.choice((1, 1, 2))
                for k in range(parts):
                    z = y if parts == 1 else max(1, y // 3 + k)
                    if k and rng.random() < .5:
                        plan.append((t + rng.randrange(40) * DAY_NS, a, 'part', (x, k, z)))
                    else:
                        put(PART(a + 1, m.P0 + a * m.N + x, z, t, k, int(k + 1 < parts)))
                        fresh.append((a, x, k, z))
            elif what == 'part':
                n, k, z = x
                put(PART(a + 1, m.P0 + a * m.N + n, z, t, k, 0))
                fresh.append((a, n, k, z))
            elif what == 'pay':
                while x > 0:
                    put(PAY(a + 1, A, w['pay'], min(x, 99_999_999), t))
                    w['pay'] += 1
                    x -= 99_999_999
            elif what == 'claim':
                app, y, seen, g, reason, part = x
                if app and rng.random() < .35 and w['used'] < 8:  # the same money again, for another error or after a withdrawal
                    w['used'] += 1
                    plan.append((t + rng.randrange(1, 70) * DAY_NS, a, 'claim', (app, rng.choice((y, y, y // 3 + 1)), seen, g, rng.choice((4 - reason, 4 - reason, reason)), part)))
                k = w.setdefault('place', 0)
                w['place'] += 1
                put(CLAIMED(a + 1, m.Q0 + a * m.D + k, app, y, seen, t, reason, part, g))
                if rng.random() < .9:
                    q = t + rng.choice((0, rng.randrange(12), rng.randrange(80), 90)) * DAY_NS
                    plan.append((q, a, 'found', (m.Q0 + a * m.D + k, rng.choice((1, 1, 1, 1, 2, 3)), rng.choice((y, y, y, y, y // 2 + 1)))))
            else:
                put(FOUND(a + 1, x[0], x[1], min(99_999_999, x[2]), t))
        plan = sorted([p for p in plan if p[0] >= t1] + [(t1, *p[1:]) for p in plan if p[0] < t1], key=lambda p: p[0])
        cycles = [m.ledger(a).cycles_closed for a in range(A)]
        put(TICK(t1))
        for a, n, k, z in fresh:
            who[a]['items'].append((n, k, z, (t1 - 1) // DAY_NS, cycles[a]))
        epoch += 1
        if t1 % DAY_NS == 0 or rng.random() < .5:
            put(CHECKPOINT(epoch, t1))
        day, t0 = t1 // DAY_NS, t1
        if t1 == m.END_NS:
            break
    put(END())
    return par, out


def again(seed, chain=False):
    """One account, two or three purchases in the first days, and two to four claims one after another on the money of the first: denied,
    withdrawn or found right in part, for the same amount, a smaller or a larger one; the last is most often upheld or lapses. Sometimes
    the second purchase, or the second part of the first, is disputed beside it. Mostly nothing is paid.
    With `chain` one of four stories that chance hardly makes, by the rest of `seed` by 4: 0 three claims for the whole amount give way one
    to the next, withdrawn, withdrawn and denied after the cut, and a fourth for a part is upheld after the due day, with one for all of a
    small second purchase: two claims with both marks count for one statement; 1 two purchases are credited after the due day beside a small
    one, which is paid in the same cycle; 2 a fee seven statements before one that is missed with a claim open; 3 a statement cut a day
    late, and a credit after the cycle that it opened."""
    rng = random.Random((44 if chain else 43) * 10**9 + seed)
    days = 240 if chain and seed % 4 == 2 else rng.choice((60, 100, 150))
    par = dict(R=11, A=1, START_DAY=21_184 if chain else rng.choice((21_184, 21_184 + rng.randrange(366))), DAYS=days, N=4, I=1, D=8, RUN_TAG=1 + seed,
               LATE_FEE_FIRST=rng.choice((3_000, 800)), LATE_FEE_REPEAT=rng.choice((4_100, 3_000, 9_000)), HOLD_DAYS=7)
    m, out = Model(**par), []
    start, P, Q = m.START_DAY, m.P0, m.Q0
    x, parts = rng.choice((60_000, 100_000, 600_000)), rng.choice((1, 1, 2))
    plan = [(start, 'part', (P, x, 0, int(parts == 2))), (start, 'part', (P + 1, rng.choice((1_500, 50_000, 200_000)), 0, 0))]
    if parts == 2:
        plan.append((start + rng.choice((0, 1, 40)), 'part', (P, 40_000, 1, 0)))
    if rng.random() < .3:
        plan.append((start + rng.randrange(50), 'part', (P + 2, 30_000, 0, 0)))
    for i in range(rng.choice((0, 0, 0, 1, 3))):
        plan.append((start + rng.randrange(days), 'pay', (i, rng.choice((2_500, 10_000, 50_000)))))
    day, k, barred = start + rng.choice((0, 2, 5, 5, 12, 26, 33)), 0, set()
    if chain and seed % 4 == 2:
        y = rng.choice((40_000, 100_000))
        plan = [(start, 'part', (P, 300_000, 0, 0)), (start + 33 + rng.randrange(5), 'pay', (0, 400_000)),
                (start + 185 + rng.randrange(20), 'part', (P + 1, 600_000, 0, 0)), (start + 185, 'part', (P + 2, y, 0, 0)),
                (start + 215 + rng.randrange(15), 'claim', (0, P + 2, y, 3, 0))]
    elif chain and seed % 4 == 3:
        plan = [(start, 'part', (P, x, 0, 0)), (start, 'part', (P + 1, 50_000, 0, 0)), (start + rng.randrange(1, 20), 'pay', (0, 50_000)),
                (start + rng.randrange(25, 31), 'part', (P + 2, 30_000, 0, 0)), (start + 55, 'claim', (0, P, x, 3, 0)),
                (start + 56, 'found', (0, 1, x))]
    elif chain and seed % 2:
        small, at = rng.choice((900, 1_200, 1_500)), sorted(rng.sample(range(24, 31), 3))
        plan = [(start, 'part', (P, x, 0, 0)), (start, 'part', (P + 1, small, 0, 0)), (start, 'part', (P + 2, 40_000, 0, 0)),
                (start + at[0], 'claim', (0, P, x, 3, 0)), (start + at[0], 'claim', (1, P + 2, 40_000, rng.choice((1, 3)), 0)),
                (start + at[1], 'found', (0, 1, x)), (start + at[1], 'found', (1, 1, 40_000)), (start + at[2], 'pay', (0, small))]
    elif chain:
        small, at = rng.choice((900, 1_200, 1_500)), sorted(rng.sample(range(2, 21), 5))
        out_of, late_on = sorted(rng.sample(range(33, 40), 2)), sorted(rng.sample(range(41, 55), 2))
        plan = [(start, 'part', (P, x, 0, 0)), (start, 'part', (P + 1, small, 0, 0)), (start + at[0], 'claim', (0, P, x, 3, 0)),
                (start + at[1], 'found', (0, 3, x)), (start + at[2], 'claim', (1, P, x, 3, 0)), (start + at[3], 'found', (1, 3, x)),
                (start + at[4], 'claim', (2, P, x, 3, 0)), (start + out_of[0], 'found', (2, 2, x)),
                (start + out_of[1], 'claim', (3, P, x * rng.choice((1, 3, 6)) // 10, 1, 0)), (start + out_of[1], 'claim', (4, P + 1, small, 3, 0)),
                (start + late_on[0], 'found', (3, 1, x)), (start + late_on[1], 'found', (4, 1, small))]
    for n in range(0 if chain else rng.choice((2, 2, 3, 4))):
        free = [r for r in (1, 3) if r not in barred]
        if not free:
            break
        reason, y = rng.choice(free), rng.choice((x, x, x, x * 3 // 5, x // 3, x + 1))
        end = day + rng.choice((0, 1, 5, 20, 31, 45))
        what = rng.choice((2, 3, 3, 1)) if n == 0 or rng.random() < .4 else rng.choice((1, 1, 1, 0))
        plan.append((day, 'claim', (k, P, y, reason, 0)))
        if what:
            plan.append((end, 'found', (k, what, y if n or what > 1 else y // 2)))
        if what != 3:
            barred.add(reason)
        k += 1
        if rng.random() < .2:
            plan.append((day + rng.randrange(20), 'claim', (k, *((P, 40_000, 3, 1) if parts == 2 else (P + 1, 1_500, 3, 0)))))
            if rng.random() < .7:
                plan.append((day + 20 + rng.randrange(20), 'found', (k, rng.choice((1, 2, 3)), 1_500)))
            k += 1
        day = (end if what else day + 90) + rng.choice((0, 1, 5, 20))
    out.append(OPENRATE(1, 99_999_999, 1 if chain else rng.choice((1, 1, 6, 15, 28)), rng.choice((999, 2_499, 7_300)), m.START_NS))
    m.push(out[0])
    late, d, posted = rng.random() < .3, start, {}
    plan.sort(key=lambda e: e[0])
    while d < start + days:
        to = min(start + days, d + (2 if chain and seed % 4 == 3 and d == start + 31 else rng.choice((2, 3, 7)) if late and not chain and rng.random() < .15 else 1))
        v = m.ledger(0).cycles_closed
        for q, what, e in [p for p in plan if d <= p[0] < to]:
            t = q * DAY_NS + rng.randrange(DAY_NS)
            if what == 'part':
                r = PART(1, e[0], e[1], t, e[2], e[3])
                posted[e[0], e[2]] = to - 1, v
            elif what == 'pay':
                r = PAY(1, 1, e[0], e[1], t)
            elif what == 'found':
                r = FOUND(1, Q + e[0], e[1], max(1, e[2]), t)
            else:
                seen, g = posted.get((e[1], e[4]), (q, v))
                r = CLAIMED(1, Q + e[0], e[1], e[2], min(seen, q), t, e[3], e[4], g)
            out.append(r)
            m.push(r)
        d = to
        for r in (TICK(d * DAY_NS), CHECKPOINT(len(out), d * DAY_NS)):
            out.append(r)
            m.push(r)
    out.append(END())
    return par, out


KINDS = ('one after another', 'nested', 'overlapping in part', 'both open across a due day', 'one open across two due days',
         'a lapse beside an open claim', 'a withdrawal beside an open claim', 'two at once after one', 'two at once, then two at once',
         'a credit in part beside an open claim', 'two at once, then none', 'two at once, then less than both',
         'on one day, the second after the end of the first', 'one, then two at once, then one',
         'taken in with the end of another, then one', 'one, then one taken in with the end of another, then one',
         'at once, in the other order of numbers and times', 'on one day, with the times turned round', 'a withdrawal stamped with another day')


def overlap(seed):
    """One account and two to four claims on the money of one part, in the way that KINDS names by the rest of `seed`, beside a second purchase that is
    paid in part or not at all. Two claims about one part can be open at once and no more, one of each reason, and a claim that comes
    before another of its reason is withdrawn. What the name says is made certain; all days and amounts beside it are drawn."""
    rng, kind = random.Random(45 * 10**9 + seed), KINDS[seed % len(KINDS)]
    long = kind in ('one open across two due days', 'a lapse beside an open claim')
    par = dict(R=11, A=1, START_DAY=21_184, DAYS=150 if long else rng.choice((62, 95, 125)), N=4, I=1, D=8, RUN_TAG=1 + seed,
               LATE_FEE_FIRST=rng.choice((3_000, 2_500, 800)), LATE_FEE_REPEAT=rng.choice((4_100, 3_000)), HOLD_DAYS=7)
    m, out = Model(**par), []
    start, P, Q = m.START_DAY, m.P0, m.Q0
    x, y = rng.choice((60_000, 100_000, 160_000)), rng.choice((1_500, 30_000, 50_000))
    r = lambda lo, hi: rng.randrange(lo, hi + 1)            # days from the first of the year; the due days are 23, 54, 83
    one, two = rng.sample((1, 3), 2)
    if kind == 'one open across two due days':              # after 60 days only a claim of this reason is not late
        one, two = 1, 3
    p = rng.choice((x // 3, x // 2, x * 3 // 5))
    q = rng.choice((x - p, min(p, x - p)))                  # both together the whole part, or less
    up, no, back = 1, 2, 3
    last = rng.choice((up, up, up, no, None))
    numbers, stamped, silent = [0, 1, 2, 3], {}, ()         # slots of the claims; days that are not those of arrival; days without a TICK
    late = False                                            # the second purchase is paid after the due day
    a, b, c = r(1, 12), r(32, 37), r(38, 41)
    if kind == 'one after another':                         # opened, reason, amount, verdict on, verdict
        plan = [(a, one, rng.choice((x, p)), b, back), (b + r(1, 6), one, x, b + r(8, 14), last)]
    elif kind == 'nested':
        plan = [(a, one, p, b, back), (a + r(1, 5), two, q, b - r(1, 12), no), (b + r(1, 4), one, x, b + r(6, 14), last)]
    elif kind == 'overlapping in part':
        plan = [(a, one, p, b, back), (a + r(1, 8), two, q, b + r(1, 6), no), (b + r(7, 9), one, x, b + r(10, 15), last)]
    elif kind == 'both open across a due day':
        plan = [(a, one, p, b, back), (a, two, q, b, no), (b + r(1, 5), one, x, b + r(7, 14), last)]
    elif kind == 'one open across two due days':
        plan = [(a, one, p, 55 + a, back), (r(24, 40), two, q, r(41, 54), rng.choice((up, no))), (56 + a, one, x, 60 + a + r(0, 9), last)]
    elif kind == 'a lapse beside an open claim':
        plan = [(a, one, p, 0, None), (r(40, 58), two, x - p, r(100, 115), rng.choice((up, no, back)))]
    elif kind == 'a withdrawal beside an open claim':
        plan = [(a, one, p, b, back), (a + r(0, 3), two, q, b + r(4, 14), up), (b + r(1, 3), one, x - q, b + r(5, 20), last)]
    elif kind == 'two at once after one':
        plan = [(a, one, rng.choice((x, p)), b, back), (c, two, p, c + r(1, 5), no), (c, one, q, c + r(6, 12), last)]
    elif kind == 'two at once, then two at once':
        plan = [(a, one, p, b, back), (a, two, q, b + r(0, 1), back), (c, two, p, c + r(1, 5), rng.choice((up, no))), (c, one, x - p, c + r(6, 12), last)]
    elif kind == 'a credit in part beside an open claim':
        plan = [(a, one, p, b, up), (a + r(0, 3), two, q, b + r(1, 3), back), (c, two, x, c + r(2, 12), last)]
    elif kind == 'two at once, then none':
        plan = [(a, one, p, b + r(0, 15), no), (a + r(0, 3), two, q, b + r(0, 9), rng.choice((up, no)))]
    elif kind == 'on one day, the second after the end of the first':     # that day has a TICK at noon as well
        plan = [(a, one, rng.choice((x, p)), b, rng.choice((back, no))), (b + .5, two, x, b + r(1, 14), last)]
    elif kind == 'one, then two at once, then one':
        plan = [(a, one, p, a + r(1, 3), back), (a + 5, one, p, b, back), (a + 5, two, q, b, no), (c, one, x, c + r(1, 12), last)]
    elif kind == 'taken in with the end of another, then one':
        e = r(20, 30)
        plan = [(a, one, p, e, no), (e, two, q, e + r(1, 5), back), (c - r(0, 3), two, x, c + r(1, 12), last)]
    elif kind == 'one, then one taken in with the end of another, then one':
        e = r(18, 26)
        plan = [(a, one, p, a + r(1, 2), back), (a + r(2, 4), two, q, e, no), (e, one, p, e + r(1, 6), back), (e + r(6, 14), one, x, c + r(1, 12), last)]
    elif kind == 'at once, in the other order of numbers and times':
        c, d, y, late = r(13, 20), r(36, 41), rng.choice((1_200, 1_500)), True
        plan = [(a, one, p, a + 1, back), (c, two, p, c + rng.choice((0, 0, 1, 5)), back), (c, one, x - p, c + rng.choice((0, 8, 14)), back), (d, two, rng.choice((x, p)), d + r(1, 14), last)]
        numbers = [0, 2, 1, 3]
    elif kind == 'on one day, with the times turned round':  # that day has a TICK at noon as well
        b = r(1, 37)
        plan = [(b, one, p, b, rng.choice((back, no))), (b + .5, two, x, b + r(1, 14), last)]
    elif kind == 'a withdrawal stamped with another day':
        plan = [(a, one, p, b, back), (b + r(0, 3), two, q, c + r(1, 5), no), (c + r(5, 7), one, x, c + r(8, 14), last)]
        stamped[1, 0] = r(1, 45)
    else:                                                   # and then the second purchase, so that nothing more is asked for
        y = rng.choice((1_200, 1_500))
        plan = [(a, one, p, b, back), (a, two, x - p, b, no), (c, one, p, c + r(1, 5), up), (c, 3, y, c + r(1, 5), up)]
    if kind.startswith(('taken in', 'one, then one')) and rng.random() < .4:
        silent = range(e - 2, e + 1)                        # days that no TICK closes: one step takes in the end and the claim
        k = kind.startswith('one')
        plan[k] = (*plan[k][:3], e - r(0, 2), no)
    todo = [(0, 'part', (P, x)), (0, 'part', (P + 1, y))]
    if late:
        todo.append((r(24, 31), 'pay', (2, y)))
    for i in range(rng.choice((0, 0, 1, 2))):
        todo.append((r(2, 60), 'pay', (i, rng.choice((y, y // 2 + 1, 2_500)))))
    for k, (at, reason, amount, end, verdict) in enumerate(plan):
        todo.append((at, 'claim', (numbers[k], amount, reason, P + (k == 3 and kind.endswith('less than both')))))
        if verdict:
            half = verdict == up and k < 3 and (kind.startswith('a credit') or rng.random() < .2)
            todo.append((end, 'found', (numbers[k], verdict, amount // 2 if half else amount)))
    out.append(OPENRATE(1, 99_999_999, 1, rng.choice((2_499, 7_300, 7_300)), m.START_NS))
    m.push(out[0])
    for d in range(start, start + m.DAYS):
        for n, (at, what, e) in enumerate(z for z in sorted(todo, key=lambda z: z[0]) if start + int(z[0]) == d):
            t = d * DAY_NS + (n + 1) * 7_200 * NS           # in the order of the plan
            if at % 1:
                t = d * DAY_NS + 50_000 * NS
                out.append(TICK(d * DAY_NS + 43_200 * NS))
                m.push(out[-1])
                if kind.endswith('turned round'):
                    t = d * DAY_NS + 1_000 * NS
            t += (stamped.get((what == 'found', e[0]), d - start) - (d - start)) * DAY_NS if what in ('claim', 'found') else 0
            if what == 'part':
                rec = PART(1, e[0], e[1], t, 0, 0)
            elif what == 'pay':
                rec = PAY(1, 1, e[0], e[1], t)
            elif what == 'claim':
                rec = CLAIMED(1, Q + e[0], e[3], e[1], start, t, e[2], 0, 0)
            else:
                rec = FOUND(1, Q + e[0], e[1], e[2], t)
            out.append(rec)
            m.push(rec)
        for rec in (TICK((d + 1) * DAY_NS), CHECKPOINT(len(out), (d + 1) * DAY_NS)) if d - start not in silent else ():
            out.append(rec)
            m.push(rec)
    out.append(END())
    return par, out
