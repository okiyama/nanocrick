"""Seeded random record streams for rules version 23.  make, story, regular, affair, edge: (seed) -> (params, records)

make, story and regular play the streams of version 11 (../disputes/disputes_streams.py) on model A of version 23 and put orders to
charge back and answers into them as they go: for credited, open and denied disputes and for purchases with and without a ground,
at and beside every limit, on both sides of both last days, answers before their order, to nothing, for another purchase, twice.
affair: one or two accounts with few purchases, each of a kind that has a ground or just none (declined, no request, the tip limit
and a cent more, after the term, after the final part, overtaken by it, reversed after it was posted), with claims, orders and
answers for the same purchase and payments that fall on what a statement still asks for. Most rules about one purchase that comes
back in several ways are met here.
edge: one purchase on the edge of a ground, to the cent. Every sixteenth stream of make has a version below 23."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'disputes'))
import disputes_streams as eleven
from chargebacks_a import (ANSWERED_PART, CHECKPOINT, CLAIMED, DAY_NS, DECIDE, END, FOR_APPROVAL, FOUND, OPENED, OPEN_EXCHANGE, OPENRATE,
                           ORDER, PART, PAY, RECORD, REPLY, REVERSE, TICK, WITHDRAWN, Book, Model, Purchase, u)

MOST = 99_999_999


def settings(rng):
    return dict(H=rng.choice((16, 16, 16, 6, 3, 1)), SEND_DAYS=rng.choice((60, 60, 60, 20, 5)), ANSWER_DAYS=rng.choice((30, 30, 30, 45, 50, 7, 1)),
                TIP_PERCENT=rng.choice((30, 30, 30, 0, 100)))


def make(seed):
    par, recs = eleven.make(seed)
    rng = random.Random(43 * 10**9 + seed)
    if par['R'] == 11 and seed % 16 != 5:
        par.update(settings(rng), R=23)
    return woven(par, recs, rng, False)


def story(seed):
    par, recs = eleven.story(seed)
    rng = random.Random(47 * 10**9 + seed)
    return woven({**par, **settings(rng), 'R': 23}, recs, rng, False)


def regular(seed):
    par, recs = eleven.regular(seed)
    return woven({**par, 'R': 23, 'H': 40, 'SEND_DAYS': 60, 'ANSWER_DAYS': 30, 'TIP_PERCENT': 30}, recs, random.Random(53 * 10**9 + seed), True)


class Desk:
    """Draws orders and answers against the table of a model that plays the stream."""
    def __init__(self, m, rng, well):
        self.m, self.rng, self.well = m, rng, well
        self.used, self.planned, self.answered = {a: 0 for a in range(m.A)}, [], set()

    def place(self, a):
        k = self.used[a]
        if k >= self.m.H and (self.well or self.rng.random() < .9):
            return None
        if self.well or self.rng.random() < .97:
            self.used[a] += 1
            return self.m.X0 + a * self.m.H + k
        return self.m.X0 + a * self.m.H + self.rng.randrange(self.m.H + 1)

    def order(self, a, t, app, reason, case, room):
        m, rng = self.m, self.rng
        if self.well and (room < 1 or any(x.legs & 1 and not x.state and x.approval_slot == app for x in m.exchanges(a)) or app in self.now):
            return []
        self.now.add(app)                                   # one order at a time for a purchase, as the desk of a well-formed stream has it
        x = room if self.well or rng.random() < .5 else rng.choice((room + 1, room - 1, room // 2, room // 3 + 1, m.slot(app).posted, rng.randint(1, 90_000)))
        if self.well and rng.random() < .2:
            x = max(1, room // 2)
        h = self.place(a)
        if h is None or not 1 <= x <= MOST:
            return []
        out = [ORDER(a + 1, h, app, x, t, reason, case)]
        if not self.well:
            z = rng.random()
            if z < .04:
                out.append(ORDER(a + 1, h, app, max(1, x - 1), t, reason, case))
            elif z < .08:
                out.insert(0, REPLY(a + 1, h, app, rng.choice((x, max(1, x // 2))), t))
            elif z < .10:
                out[0] = ORDER(a + 1, h, m.P0 + a * m.N + rng.randrange(m.N), x, t, reason, case)
        return out

    def orders(self, a, t, often):
        m, rng, out = self.m, self.rng, []
        self.now = set()
        for h in range(m.Q0 + a * m.D, m.Q0 + (a + 1) * m.D):
            d = m.slots.get(h)
            if not d or not OPENED <= d.state <= WITHDRAWN or d.reason == 4 or rng.random() > often * (1 if d.credited else .2):
                continue
            if self.well and not d.credited:
                continue
            p = Purchase(m, a, d.approval_slot)
            room = min(d.credited - sum(y.amount for y in p.xs if y.dispute_slot == h), p.standing - p.held, p.s.posted - sum(y.amount for y in p.xs)) \
                if d.credited else d.disputed
            if self.well and t // DAY_NS > m.START_DAY + d.credited_on + m.SEND_DAYS:
                continue
            out += self.order(a, t, d.approval_slot, 1, h, room)
        for h in range(m.P0 + a * m.N, m.P0 + (a + 1) * m.N):
            s = m.slots.get(h)
            if not s or not s.posted:
                continue
            most = m.contestable(s)
            if rng.random() > often * (.6 if most else 0 if self.well else .03):
                continue
            p = Purchase(m, a, h)
            room = min(most - sum(y.amount for y in p.xs if y.reason == FOR_APPROVAL), s.posted - sum(y.amount for y in p.xs))
            if self.well and t // DAY_NS > m.START_DAY - 1 + (s.settled_s - 1) // 86_400 + m.SEND_DAYS:
                continue
            out += self.order(a, t, h, 2, 0, room if most else rng.randint(1, s.posted))
        return out

    def answers(self, a, t):
        """Plans an answer for every exchange that is open for the first time, and gives those that are due."""
        m, rng = self.m, self.rng
        for k, x in ((h, m.slots[h]) for h in range(m.X0 + a * m.H, m.X0 + (a + 1) * m.H) if h in m.slots):
            if x.state == OPEN_EXCHANGE and k not in self.answered:
                self.answered.add(k)
                if rng.random() < .6:
                    last = m.START_DAY + x.answer_by
                    day = rng.choice((last, last, last - 1, t // DAY_NS, *(() if self.well else (last + 1, last + 3)), *(t // DAY_NS + rng.randrange(1 + m.ANSWER_DAYS) for _ in range(4))))
                    day = min(day, last) if self.well else day
                    y = rng.choice((x.amount, x.amount, max(1, x.amount // 2), max(1, x.amount - 1), 1, *(() if self.well else (min(MOST, x.amount + 1),))))
                    app = x.approval_slot
                    if not self.well and rng.random() < .05:
                        app = m.P0 + a * m.N + rng.randrange(m.N)
                    self.planned.append((max(t, day * DAY_NS + rng.choice((0, DAY_NS // 2, DAY_NS - 1))), a, k, app, y))

    def due(self, t1):
        now, self.planned = [p for p in self.planned if p[0] < t1], [p for p in self.planned if p[0] >= t1]
        return [REPLY(a + 1, k, app, y, t) for t, a, k, app, y in sorted(now)] + (
            [REPLY(a + 1, k, app, y, t) for t, a, k, app, y in now if self.rng.random() < .05] if not self.well else [])


def woven(par, recs, rng, well):
    if par['R'] < 23:
        if rng.random() < .5:                               # kinds 18 and 19 are not known there
            i = rng.randrange(len(recs))
            t = max(1, u(recs[i], 8, 8))
            recs = recs[:i] + [ORDER(1, 1, 1, 5, t), REPLY(1, 1, 1, 5, t)] + recs[i:]
        return par, recs
    m, out = Model(**par), []
    desk, often, n = Desk(m, rng, well), rng.choice((.02, .08, .3)), 0

    def put(r):
        m.push(r)
        out.append(r)
    while n < len(recs):
        w = []
        while n < len(recs) and recs[n][22] == 1:
            w.append(recs[n])
            n += 1
        t0 = m.slot(0).last_settle_ns or m.OPEN_NS
        t1 = min(next((u(r, 8, 8) for r in recs[n:] if r[22] == 0xFC and u(r, 8, 8) > t0), m.END_NS), m.END_NS)
        extra = []
        if t0 < t1:
            for a in range(m.A):
                desk.answers(a, t0)
                extra += desk.orders(a, rng.randrange(t0, t1), often * min(1, (t1 - t0) / DAY_NS))
            extra += desk.due(t1)
        # an order and its answer keep their order; the records of the older stream keep theirs
        mixed = sorted([(u(r, 8, 8), 0, i, r) for i, r in enumerate(w)] + [(u(r, 8, 8), 1, i, r) for i, r in enumerate(extra)], key=lambda e: e[:3]) \
            if well or rng.random() < .97 else [(0, 0, 0, r) for r in extra + w]
        for *_, r in mixed:
            put(r)
        if n < len(recs):
            put(recs[n])
            n += 1
    return par, out


KINDS = 'plain', 'none', 'declined', 'tip', 'over', 'late', 'late', 'after final', 'overtaken', 'reversed', 'record late', 'split'


def affair(seed):
    rng = random.Random(59 * 10**9 + seed)
    A, days = rng.choice((1, 1, 2)), rng.choice((70, 100, 130, 160))
    par = dict(R=23, A=A, START_DAY=rng.choice((21_184, 21_184 + rng.randrange(366), 21_458)), DAYS=days, N=8, I=1, D=8, RUN_TAG=1 + seed,
               LATE_FEE_FIRST=rng.choice((3_000, 3_000, 800)), LATE_FEE_REPEAT=4_100, HOLD_DAYS=rng.choice((7, 7, 3)), **settings(rng))
    m, out, plan = Model(**par), [], []
    desk, start = Desk(m, rng, False), m.START_DAY

    def put(r):
        out.append(r)
        return m.push(r)

    def at(day): return day * DAY_NS + rng.choice((0, DAY_NS - 1, rng.randrange(DAY_NS)))
    pays, style, items, used, first = [0] * A, [rng.choice(('none', 'asked', 'asked', 'full', 'mixed')) for _ in range(A)], [[] for _ in range(A)], [0] * A, [set() for _ in range(A)]
    for a in range(A):
        limit = rng.choice((99_999_999, 200_000, 100_000))
        put(OPENRATE(a + 1, limit, rng.choice((1, 1, 2, 5, 15, 28)), rng.choice((0, 2_499, 7_300)), m.START_NS))
        for n in range(rng.choice((1, 2, 3, 4))):
            kind, day = rng.choice(KINDS), start + rng.choice((0, 1, rng.randrange(35), rng.randrange(days - 15)))
            x = rng.choice((10_000, 30_000, 60_000, 60_000, rng.randint(100, 90_000)))
            term, tip, t = m.HOLD, m.TIP_PERCENT, at(day)
            P = m.P0 + a * m.N + n
            ask = lambda y, q=t: [(q, a, 'rec', DECIDE(a + 1, P, y, q, issuer=1)), (q, a, 'rec', RECORD(a + 1, P, y, q, issuer=1))]
            part = lambda y, q, k=0, more=0: (q, a, 'part', (P, y, k, more, q))
            if kind == 'plain':
                plan += ask(x) + [part(x, t)]
            elif kind == 'none':
                plan += [part(x, t)]
            elif kind == 'declined':
                plan += [(t, a, 'rec', DECIDE(a + 1, P, x, t, issuer=2)), (t, a, 'rec', RECORD(a + 1, P, x, t, issuer=2)), part(x, at(day + 1))]
            elif kind == 'tip':
                plan += ask(x) + [part(x + x * tip // 100 + rng.choice((0, 0, 1)), at(day + 1))]
            elif kind == 'over':
                plan += ask(x) + [part(2 * x + 1, at(day + 1))]
            elif kind == 'late':
                gap = rng.choice((term, term + 1, term + 2, term + 15, term + 30))
                plan += ask(x) + ([part(x // 3, at(day + 1), 0, 1), part(x // 2, at(day + 1 + gap), 1)] if rng.random() < .5 else [part(x, at(day + gap))])
            elif kind == 'after final':
                plan += ask(x) + [part(x // 3, at(day + 1)), part(x // 3, at(day + rng.choice((1, 2, 3, 25))), 1, rng.choice((0, 1)))]
            elif kind == 'overtaken':
                plan += ask(x) + [part(x // 3, at(day + 1), 1), part(x // 3, at(day + rng.choice((2, 2, 20)))), part(x // 5 + 1, at(day + 21), 2)]
            elif kind == 'reversed':
                plan += ask(x) + [part(x, at(day + 1)), (at(day + 3), a, 'rec', REVERSE(a + 1, P, rng.choice((x, x // 2, x // 4)), (day + 3) * DAY_NS))]
            elif kind == 'record late':
                plan += [(t, a, 'rec', DECIDE(a + 1, P, x, t, issuer=1)), part(x, at(day + 1)), (at(day + rng.choice((2, 9, 40))), a, 'rec', RECORD(a + 1, P, x, t, issuer=1))]
            else:
                plan += ask(x) + [part(x // 2, at(day + 1), 0, 1), part(x - x // 2, at(day + rng.choice((2, 3, 28))), 1)]
    late, often = rng.random() < .3, rng.choice((.05, .15, .4))
    day, epoch, t0 = start, 0, start * DAY_NS
    while day < start + days:
        step = rng.choice((1, 1, 1, 2, 4, 9, 33)) if late and rng.random() < .15 else 1
        t1 = min((day + step) * DAY_NS, m.END_NS)
        if rng.random() < .1:
            t1 = t0 + rng.randrange(1, max(2, (t1 - t0) // 10**9)) * 10**9
        for a in range(A):
            v, led = m.ledger(a).cycles_closed, m.ledger(a)
            if v and v not in first[a] and m.statement(a, v - 1).due_day - day < rng.choice((2, 6, 15)):
                first[a].add(v)
                z, b = m.statement(a, v - 1), Book(m, a)
                contested = sum(x.amount for x in m.exchanges(a) if x.state == OPEN_EXCHANGE and x.reason == FOR_APPROVAL)
                how = style[a] if style[a] != 'mixed' else rng.choice(('none', 'asked', 'full'))
                rest = b.B(v - 1, v) - contested
                x = {'none': 0, 'full': z.new_balance, 'asked': rng.choice((rest, rest, min(rest, max(2_500, rest // 100)), b.Q(v - 1, v)))}[how] - led.cycle_payments
                x += rng.choice((0, 0, 0, 1, -1))
                if x > 1 and how != 'none':
                    plan.append((max(t0, at(z.due_day + rng.choice((-8, -1, 0, 0, 1)))), a, 'pay', min(x, MOST)))
            desk.answers(a, t0)
            for r in desk.orders(a, rng.randrange(t0, t1), often * min(1, (t1 - t0) / DAY_NS)):
                plan.append((u(r, 8, 8), a, 'rec', r))
            for P, k, x, seen, g in items[a]:
                if used[a] < 8 and rng.random() < .03 * step:
                    busy = [y for y in m.exchanges(a) if y.approval_slot == P and OPEN_EXCHANGE <= y.state <= ANSWERED_PART]
                    if busy or rng.random() < .4:
                        plan.append((rng.randrange(t0, t1), a, 'claim', (P, k, rng.choice((x, x, x, x // 2 + 1, x // 3 + 1)), seen, g)))
        plan += [(u(r, 8, 8), 0, 'rec', r) for r in desk.due(t1)]
        now, plan = sorted((p for p in plan if p[0] < t1), key=lambda p: p[0]), [p for p in plan if p[0] >= t1]
        fresh = []
        for t, a, what, x in now:
            t = max(t, t0)
            if what == 'rec':
                put(x)
            elif what == 'part':
                P, y, k, more, _ = x
                if y > 0 and put(PART(a + 1, P, y, t, k, more)) == 'applied':
                    fresh.append((a, P, k, y))
            elif what == 'pay':
                put(PAY(a + 1, A, pays[a], x, t))
                pays[a] += 1
            elif what == 'claim' and used[a] < 8:
                P, k, y, seen, g = x
                h = m.Q0 + a * m.D + used[a]
                used[a] += 1
                if rng.random() < .1:                       # ordered before the dispute is decided
                    plan += [(t, a, 'rec', r) for r in desk.order(a, t, P, 1, h, y)]
                put(CLAIMED(a + 1, h, P, y, seen, t, rng.choice((1, 1, 3)), k, g))
                if rng.random() < .85:
                    q = t + rng.choice((0, 1, 2, rng.randrange(40), rng.randrange(90))) * DAY_NS
                    plan.append((q, a, 'found', (h, rng.choice((1, 1, 1, 2, 2, 3)), rng.choice((y, y, y // 2 + 1)))))
            elif what == 'found':
                put(FOUND(a + 1, x[0], x[1], x[2], t))
        plan = sorted([(max(p[0], t1), *p[1:]) for p in plan], key=lambda p: p[0])
        cycles = [m.ledger(a).cycles_closed for a in range(A)]
        put(TICK(t1))
        for a, P, k, y in fresh:
            items[a].append((P, k, y, (t1 - 1) // DAY_NS, cycles[a]))
        epoch += 1
        if t1 % DAY_NS == 0 or rng.random() < .5:
            put(CHECKPOINT(epoch, t1))
        day, t0 = t1 // DAY_NS, t1
        if t1 == m.END_NS:
            break
    put(END())
    return par, out


def edge(seed):
    """One account and one purchase on the edge of a ground: an excess of exactly the tip, or a late claim that just fits or just does
    not into what is free on an account past due; then an order for what the desk believes it can have. In two streams of five the
    order is malformed: it names a dispute beside the ground "no approval", or a place of the next account."""
    rng = random.Random(61 * 10**9 + seed)
    tip, hold = rng.choice((30, 30, 0, 17, 100)), rng.choice((7, 3))
    far, x, by = 40, 100 * rng.randint(20, 400), rng.choice((-1, 0, 0, 1) if seed % 2 else (0, 1, 1))
    first, wide = rng.randint(3_000, 40_000), seed % 2
    limit = 99_999_999 if wide else first + 2_500 + x - (by if seed // 2 % 4 < 3 else 0)
    par = dict(R=23, A=2, START_DAY=21_184, DAYS=60, N=4, I=1, D=2, H=4, RUN_TAG=1 + seed, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100,
               HOLD_DAYS=hold, SEND_DAYS=60, ANSWER_DAYS=30, TIP_PERCENT=tip)
    m, day = Model(**par), lambda d, h=12: (21_184 + d) * DAY_NS + h * 3_600 * 10**9
    P, Q, case, place = m.P0, m.P0 + 1, m.Q0 if seed % 5 == 3 else 0, m.X0
    own = Q
    if seed % 5 == 4:                                       # purchase and place of account 1 in the name of account 0
        own, place = Q + m.N, m.X0 + m.H
    plan = [OPENRATE(1, limit, 1, 0, m.START_NS), OPENRATE(2, limit, 1, 0, m.START_NS)]
    ask = lambda h, y, t: [DECIDE(1, h, y, t, issuer=1), RECORD(1, h, y, t, issuer=1)]
    if wide:                                                # the purchase stands 0, -1 or +1 cent beside the tip
        y = x + x * tip // 100 + by
        plan += ask(Q, x, day(1)) + [PART(1, Q, y, day(2), 0, 0)]
        plan += [ORDER(1, place, own, max(1, rng.choice((y - x, y - x, 1))), day(4), 2, case)]
    else:                                                   # what is free after the fee of 2,500 is by less than the late amount
        how = seed // 2 % 4                                 # late before the cut; after it; the first of two parts after the last, long
        early = 25 if how == 3 else 5                       # after it, or on the last day that is in time and the day after
        y = x // 2 if how > 1 else x
        came = (rng.randint(26, 30), rng.randint(33, 38), rng.randint(26, 30), 26 + hold + rng.choice((0, 1)))[how]
        plan += ask(P, first, day(0)) + [PART(1, P, first, day(0), 0, 0)] + ask(Q, x, day(early)) + [PART(1, Q, y, day(came), 0, int(how > 1))]
        plan += [PART(1, Q, x - y, day(early + 1), 1, 0)] if how > 1 else []
        plan += [PART(1, Q + 1, by, day(early + 2), 0, 0)] if how == 3 and by else []    # the request had to fit; this takes the cent
        plan += [ORDER(1, place, own, rng.choice((y, 1)), day(far), 2, case)]
    if rng.random() < .5:
        plan.append(REPLY(1, m.X0, Q, 1, day(far + 2)))
    out = plan[:2]
    for d in range(1, 61):
        t = day(d, 0)
        out += [r for r in plan[2:] if t - DAY_NS <= u(r, 8, 8) < t] + [TICK(t), CHECKPOINT(d, t)]
    return par, out + [END()]
