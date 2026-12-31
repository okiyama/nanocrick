"""Seeded random record streams for rules version 17.  make(seed) -> (params, records); the same seed gives the same stream.

Of every four seeds two take a stream of ../stand-in/standin_streams.py (`dressed`: a stream of version 5 whose issuers are late
now and then) and one a `hostile` one, and give them limits for four days, late answers (right, of another amount, twice, early,
after the step, of another issuer, malformed) and reports of refusals and of wrong amounts.  The fourth is `well_formed`: every
property of a well-formed stream of version 17, with silences of up to five days, late answers and reports lost.
Seeds from AIMED on are `aimed` at rare situations.
Every twentieth seed below runs under a version below 17, where kind 17 is refused and the amount of a report is not compared."""
import heapq
import itertools
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_streams as six
from standin_streams import H, advice_for, amount, is_, malformed, put  # noqa: F401
from complete_a import (ADVICE, CHECKPOINT, CLEAR, DAY_NS, DECIDE, END, LATE, LIMIT, NEVER, OPENACC, PAY, RECORD, TICK, V, Model, u)


def later_days(g, d):
    """Limits that never fall, from those of day 1."""
    s, c = d['STANDIN_DAY_SUM'], min(31, d['STANDIN_DAY_COUNT'])
    d.update(STANDIN_DAY_COUNT=c)
    for k in '234':
        s = min(99_999_999, s + g.choice((0, 0, 1, 300, s // 2, 25_000)))
        c = min(31, c + g.choice((0, 0, 1, 3)))
        d.update({f'STANDIN_DAY{k}_SUM': s, f'STANDIN_DAY{k}_COUNT': c})
    return d


def late_for(r, t=None, x=None, issuer=None):
    return LATE(u(r, 64, 4), u(r, 68, 4), x or u(r, 24, 8), u(r, 8, 8) if t is None else t, answer_ms=u(r, 80, 4),
                merchant=u(r, 72, 4), mcc=u(r, 76, 2), issuer=u(r, 78, 2) if issuer is None else issuer)


def answered(seed):
    """A stream of version 6 with late answers and more reports."""
    d, recs = six.make(seed)
    g = random.Random(21 * 10**9 + seed)
    if d['R'] == 6:
        d = {**d, 'R': V}
    elif seed % 40 == 17:
        d = {**d, 'R': 6}
    d = later_days(g, d) if d['R'] == V else {**d, **dict(STANDIN_DAY2_SUM=75_000, STANDIN_DAY3_SUM=75_000, STANDIN_DAY4_SUM=75_000,
                                                         STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)}
    m, share, wrong = Model(**{**d, 'R': 6, 'STANDIN_DAY_COUNT': min(255, d['STANDIN_DAY_COUNT'])}), g.choice((.2, .7, 1)), g.choice((0, .1, .3))
    out, due, order = [], [], itertools.count()
    for i, r in enumerate(recs):
        while due and due[0][0] <= i:
            out.append(heapq.heappop(due)[2])
        out.append(r)
        if not (is_(r, 2) and r[44] & 1 and u(r, 64, 4) <= m.A and m.P0 <= u(r, 68, 4) < m.slot_count and 0 < u(r, 24, 8) < 10**8
                and m.OPEN_NS <= u(r, 8, 8) < m.END_NS and not any(r[84:128])):
            if is_(r, 7) and g.random() < wrong and r[44] & 1:
                out[-1] = put(r, 24, max(1, u(r, 24, 8) - 1).to_bytes(8, 'little'))
            continue
        slow = u(r, 80, 4) > d['STANDIN_TIMER_MS']
        if g.random() < (share if slow else .05):
            for _ in range(g.choice((1, 1, 1, 2))):
                x = g.choice((None,) * 8 + (1, u(r, 24, 8) + 1 if u(r, 24, 8) < 99_999_999 else 1))
                k = late_for(r, x=x, issuer=None if g.random() < .85 else 9)
                if g.random() < .03:
                    k = malformed(g, m, k)
                heapq.heappush(due, (i + g.choice((1, 1, 1, 2, 3, 6, 20)), next(order), k))
        if slow and g.random() < .3:                        # a report, of a refusal too
            heapq.heappush(due, (i + g.choice((2, 5, 20, 60)), next(order), advice_for(r, min(m.END_NS - 1, u(r, 8, 8) + H))))
    if d['STANDIN_DAY_COUNT'] > 31:
        assert d['R'] < V
    return d, out


def well_formed(seed):
    """TICKs every P hours from START_NS to END_NS, a CHECKPOINT after each at midnight; a model says which approvals exist.  A
    late answer stands behind its request in the same instant, so no TICK and no CHECKPOINT is between the two."""
    g = random.Random(23 * 10**9 + seed)
    d = six.base(seed, g)
    d.update(R=V, DAYS=g.choice((6, 9, 35)), N=40, STANDIN_TIMER_MS=g.choice((0, 2_000)))
    d = later_days(g, d)
    m, P = Model(**d), g.choice((1, 6, 24)) * H
    out, due, nxt, pay, order, epoch = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0
    lost, slow = g.choice((0, .2, .5)), g.choice((.1, .5))

    def push(r):
        out.append(r)
        m.push(r)
    for a in range(m.A):
        push(OPENACC(a + 1, g.choice((400, 5_000, 100_000)), g.randint(1, 28), m.OPEN_NS + 3 * H))
        if g.random() < .5:
            push(LIMIT(a + 1, g.choice((1, 3, 9)), m.OPEN_NS + 3 * H))
    lo, silent = m.OPEN_NS + 4 * H, [0] * m.A               # silent: the end of an issuer's silence
    for w in range((m.END_NS - m.START_NS) // P + 1):
        hi = m.START_NS + w * P
        for _ in range(g.choice((0, 0, 1, 2, 4) if P < 24 * H else (2, 4, 6, 9))):
            heapq.heappush(due, (g.choice((lo, hi - 1, g.randrange(lo, hi))), next(order), None))
        while due and due[0][0] < hi:
            ts, _, leg = heapq.heappop(due)
            if leg:
                push(leg[0](*leg[1], ts, issuer=leg[2]))
                continue
            a = g.randrange(m.A)
            if nxt[a] == m.N:
                continue
            if ts >= silent[a] and g.random() < .3:
                silent[a] = ts + g.choice((2, 30, 60, 100, 130)) * H
            left = m.auth(a).open_to_buy - m.auth(a).holds_window
            edge = g.random() < .15 and 0 < left < d['STANDIN_MAX_AMOUNT']     # exactly what is left, or one cent more
            args = a + 1, m.P0 + a * m.N + nxt[a], left + g.choice((0, 0, 1)) if edge else amount(g, d)
            iss = 1 + a % m.I if g.random() < .97 else 9
            nxt[a] += 1
            mute = ts < silent[a]
            ms, before = NEVER if mute else 9_000 if g.random() < slow else 0, len(m.egress)
            push(DECIDE(*args, ts, answer_ms=ms, issuer=iss))
            push(RECORD(*args, ts, answer_ms=ms, issuer=iss))
            told, said = max(ts, silent[a] if mute else ts), iss == 1 + a % m.I and ms > d['STANDIN_TIMER_MS']
            if said and not mute and g.random() >= lost:
                push(LATE(*args, ts, answer_ms=ms, issuer=iss))
            if said and g.random() >= lost:                 # the network reports what it approved and what it refused
                heapq.heappush(due, (told + 1 + g.randrange(30 * H), next(order), (ADVICE, args, iss)))
            if len(m.egress) > before:
                if g.random() < .7:
                    heapq.heappush(due, (ts + 1 + g.randrange(60 * H), next(order), (CLEAR, args, iss)))
            elif g.random() < .3:
                push(PAY(a + 1, m.A, pay[a], 700, ts))
                pay[a] += 1
        push(TICK(hi))
        if hi % DAY_NS == 0:
            epoch += 1
            push(CHECKPOINT(epoch, hi))
        lo = hi
    push(END())
    return d, out


def aimed(seed):
    """One or two accounts whose issuers are slow and silent by turns, with the situations that the other streams seldom have: a late
    answer or a request for exactly what is left, one cent more, or what would be left without the window; answers at the timer and a
    millisecond after it; no route inside a block; a step missing at midnight; an account that is not open and has been paid; a
    CHECKPOINT inside a day;
    a late answer that states an answer time of 0 or is stamped before the last step; more than sixteen requests in one window, with a
    late answer to the sixteenth and to the seventeenth."""
    g = random.Random(29 * 10**9 + seed)
    d = dict(six.base(seed, g), R=V, A=2, DAYS=12, N=80, STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=30_000, STANDIN_DAY_COUNT=4)
    d = later_days(g, d)
    m, out, nxt, epoch, reports = Model(**d), [], [0, 0], 0, []

    def push(r):
        out.append(r)
        return m.push(r)
    for a in (0, 1):
        if a == 0 or g.random() < .6:
            push(OPENACC(a + 1, g.choice((20_000, 50_000)), 28, m.OPEN_NS + H))
        else:
            push(PAY(a + 1, m.A, 0, 30_000, m.OPEN_NS + H))
    push(TICK(m.START_NS))
    busy = g.choice((None, *range(12)))
    for day in range(12):
        if day == busy and nxt[0] < m.N - 18:
            t = m.START_NS + day * DAY_NS + H // 4
            push(TICK(t - 1))
            legs = []
            for k in range(17):
                ms = 9_000 if k in (0, 15, 16) and g.random() < .9 else 0
                legs.append((1, m.P0 + nxt[0], g.choice((100, 300)) if k < 15 else g.choice((100, 2_000)), t + k * 10**9))
                nxt[0] += 1
                push(DECIDE(*legs[k], answer_ms=ms, issuer=1))
                push(RECORD(*legs[k], answer_ms=ms, issuer=1))
            for k in g.sample((0, 15, 16), 3):
                push(LATE(*legs[k][:3], t + 10**11, answer_ms=9_000, issuer=1))
        for hour in sorted(g.sample(range(1, 23), 4)):
            t = m.START_NS + day * DAY_NS + hour * H
            for k in range(g.choice((1, 2, 3))):
                a = g.choice((0, 0, 1))
                if nxt[a] == m.N:
                    continue
                n, s, own = nxt[a], m.auth(a), 1 + a % m.I
                nxt[a] += g.random() > .05                  # now and then the same number again
                left = max(1, s.open_to_buy - s.holds_window)
                x = g.choice((left, left + 1, 100, 4_000, 7_000))
                x, ms = min(x, 20_000) if g.random() < .8 else x, g.choice((0, 2_000, 2_001, 9_000, 9_000, NEVER, NEVER))
                args = a + 1, m.P0 + a * m.N + n, x, t + k * 10**10
                iss = own if g.random() < .85 else own + 1
                push(DECIDE(*args, answer_ms=ms, issuer=iss))
                push(RECORD(*args, answer_ms=ms, issuer=iss))
                for _ in range(g.choice((0, 1, 1, 2)) if ms > 2_000 else 0):
                    left = max(1, s.open_to_buy - s.holds_window)
                    y = g.choice((x, x, left, left + 1, max(1, s.open_to_buy), 100))
                    at = args[3] + 9 * 10**9 if g.random() < .8 else max(m.OPEN_NS, m.slot(0).last_settle_ns - H // 2)
                    push(LATE(*args[:2], y, at, answer_ms=g.choice((ms, ms, ms, 0)), issuer=iss))
                if ms > 2_000 and iss == own and g.random() < .5:
                    reports.append((args, iss))
            if g.random() < .3:
                epoch += 1
                push(CHECKPOINT(epoch, t + H // 3))
            if g.random() < .5:
                push(TICK(t + H // 2))
        for args, iss in reports[:g.randrange(len(reports) + 1)]:
            push(ADVICE(*args[:3], m.START_NS + day * DAY_NS + 23 * H, issuer=iss))
            reports.remove((args, iss))
        if g.random() < .9:
            push(TICK(m.START_NS + (day + 1) * DAY_NS))
            if g.random() < .7:
                epoch += 1
                push(CHECKPOINT(epoch, m.START_NS + (day + 1) * DAY_NS))
    push(END())
    return d, out


AIMED = 1_000_000                                           # seeds from here on


def regular(seed):
    return seed % 4 == 3 and seed < AIMED                   # a stream of well_formed


def make(seed):
    if seed >= AIMED:
        return aimed(seed)
    return well_formed(seed) if regular(seed) else answered(seed)


def edited(seed):
    """A well-formed stream with late answers or reports lost, repeated or moved behind the next step: (params, base, {name: records})."""
    par, recs = well_formed(4 * seed + 3)
    g, out = random.Random(seed), {}
    for name, kind in (('answers', V), ('reports', 7)):
        at = [i for i, r in enumerate(recs) if is_(r, kind)]
        if not at:
            continue
        hit = set(g.sample(at, 1 + len(at) // 3))
        out[name + ' lost'] = [r for i, r in enumerate(recs) if i not in hit]
        late, wait, twice = [], [], []
        for i, r in enumerate(recs):
            twice += [r, r] if i in hit else [r]
            if i in hit:
                wait.append(r)
                continue
            late.append(r)
            if r[22] == 0xFC:
                late, wait = late + wait, []
        out[name + ' behind the step'], out[name + ' repeated'] = late, twice
    return par, recs, out
