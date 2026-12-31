"""Seeded random record streams of changed years.  make(seed) -> (params, records); the same seed gives the same stream.

Of every five seeds four change from version 5 to 6 and one from 4 to 5.  The records are those of ../stand-in/standin_streams.py
and ../mid-year-rule/limit_streams.py; a CHECKPOINT among them is chosen as E, or one is put in.  In three of four streams the
first part has no record that its rules reject for the new version's sake; in the others such records stand before E.  Behind E stand, now and then, a
request of the first part again with a late answer, a request it never saw, an ignored TICK, no TICK at all, a CHECKPOINT of
the first part again, one before the first TICK, which no program accepts and the rules define all the same, or a damaged late
request or TICK.  Every fourth 5 to 6 stream is well formed."""
import heapq
import itertools
import os
import random
import sys
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', d) for d in ('stand-in', 'mid-year-rule')]
import limit_streams
import standin_streams as six
from change_a import (ADVICE, CHECKPOINT, CLEAR, DAY_NS, DECIDE, END, LIMIT, NEVER, NS, OPENACC, PAY, RECORD, TICK, Model, u)

H, is_, put = six.H, six.is_, six.put
zero = bytes(4)


def accepted(recs):
    """Indices of the CHECKPOINTs that a run accepts."""
    got, epoch = [], 0
    for i, r in enumerate(recs):
        if r[22] == 0xFF and u(r, 0, 8) > epoch:
            epoch = u(r, 0, 8)
            got.append(i)
        elif r[22] == 0xFE:
            break
    return got


def own(par, R):
    return {k: v for k, v in par.items() if R >= 6 or not k.startswith('STANDIN')} | {'R': R}


def hurt(b):                                                # a bit changed after the CRC was computed
    return b[:30] + bytes([b[30] ^ 1]) + b[31:]


def tidy(recs, R):
    """Records of a first part without what only the version R knows."""
    if R == 5:
        return [r for r in recs if not is_(r, 6)]
    return [put(r, 80, zero) if is_(r, 2, 3) and any(r[80:84]) and r[44] & 1 else r for r in recs if not is_(r, 7)]


def cut(seed, g, par, recs, R):
    """Chooses E, renumbers the CHECKPOINTs and disturbs what stands around E."""
    end = next((i for i, r in enumerate(recs) if r[22] == 0xFE), len(recs))
    body, rest = recs[:end], recs[end:]
    ticks = [i for i, r in enumerate(body) if r[22] == 0xFC and len(body) // 10 < i < len(body) * 4 // 5]
    at = g.choice(ticks) + 1 if ticks and g.random() < .7 else g.randrange(len(body) + 1)
    first, second = body[:at], body[at:]
    if g.random() < .75:
        first = tidy(first, R)
    if second and second[0][22] == 0xFF:
        second = second[1:]
    m = Model(**own(par, R))
    old = [r for r in first if is_(r, 2) and r[44] & 1]
    front = []
    if old and g.random() < .6:                             # requests of the first part again, and lower numbers it never saw
        for r in g.sample(old[-12:], min(len(old[-12:]), g.randrange(1, 6))):
            if g.random() < .25:
                a, n = divmod(u(r, 68, 4) - m.P0, m.N)
                r = put(r, 68, (m.P0 + a * m.N + max(0, n - g.randrange(1, 3))).to_bytes(4, 'little'))
            front.append(put(r, 80, g.choice((NEVER, NEVER, 0)).to_bytes(4, 'little')) if R == 6 else r)
        g.shuffle(front) if g.random() < .5 else front.sort(key=lambda r: u(r, 68, 4))
    if g.random() < .3:
        front.insert(g.randrange(len(front) + 1), TICK(g.choice((m.START_NS - 1, m.START_NS, m.END_NS + 1))))
    if g.random() < .15 and any(r[22] == 0xFC for r in second):
        del second[next(i for i, r in enumerate(second) if r[22] == 0xFC)]
    if g.random() < .12:
        front.insert(g.randrange(len(front) + 1), CHECKPOINT(0))
    if g.random() < .2:                                     # a CHECKPOINT of the first part again: dead-lettered, reason 9
        front.insert(g.randrange(len(front) + 1), CHECKPOINT(0, 1))
    d = random.Random(15 * 10**9 + seed)                    # its own draws: records whose CRC does not fit, which do nothing
    if R == 6 and d.random() < .3:
        n = d.randrange(m.A * m.N)
        front.insert(d.randrange(len(front) + 1), hurt(DECIDE(1 + n // m.N, m.P0 + n, 1, m.START_NS + H, answer_ms=NEVER, issuer=1 + n // m.N % m.I)))
    if d.random() < .3:
        front.insert(d.randrange(len(front) + 1), hurt(TICK(m.START_NS + H)))
    out, epoch, E = [], 0, None
    for r in [*first, None, *front, *second]:
        if r and r[22] == 0xFF and u(r, 8, 8) == 1:
            r = CHECKPOINT(E - g.randrange(min(E, 2)), 1)
        elif r is None or r[22] == 0xFF:
            epoch += 1
            E = epoch if r is None else E
            r = CHECKPOINT(epoch)
        out.append(r)
    return E, out + rest


def make(seed):
    g = random.Random(14 * 10**9 + seed)
    tags = dict(PRIOR_TAG=g.choice((1, 7, 2**64 - 1)), RUN_TAG=g.choice((2, 9, 2**64 - 2)))
    if seed % 5 == 4:
        par, recs = limit_streams.make(seed)
        R = 5
    elif seed % 5 == 3:
        return regular(seed, g, tags)
    else:
        par, recs = six.hostile(seed) if seed % 5 == 1 else six.dressed(seed + 6 if seed % 20 == 2 else seed)    # numbers around 256
        R = 6
    E, recs = cut(seed, g, par, recs, R)
    return {**own(par, R), **tags, 'PRIOR_R': R - 1, 'CHANGE_EPOCH': E}, recs


def regular(seed, g, tags):
    """A well-formed changed year, 5 to 6: TICKs every P hours, a CHECKPOINT after each (or after the ones at midnight), answers in
    no time before E.  A model that knows of the change says which approvals exist."""
    d = six.base(4 * seed + 3, g)
    P, each = g.choice((6, 12, 24)) * H, g.random() < .5
    d.update(R=6, DAYS=g.choice((3, 5, 35)), N=40, STANDIN_TIMER_MS=g.choice((0, 2_000)), PRIOR_R=5, **tags)
    count = d['DAYS'] * 24 * H // P + 1 if each else d['DAYS'] + 1
    d['CHANGE_EPOCH'] = g.randrange(1, count)
    m = Model(**d)
    out, due, nxt, pay, order, epoch = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0

    def push(r):
        out.append(r)
        m.push(r)
    for a in range(m.A):
        push(OPENACC(a + 1, g.choice((400, 5_000, 100_000)), g.randint(1, 28), m.OPEN_NS + 3 * H))
        if g.random() < .6:
            push(LIMIT(a + 1, g.choice((1, 3, 9)), m.OPEN_NS + 3 * H))
    lo, silent = m.OPEN_NS + 4 * H, 0
    for w in range((m.END_NS - m.START_NS) // P + 1):
        hi = m.START_NS + w * P
        for _ in range(g.choice((0, 0, 1, 2, 6) if P < 24 * H else (0, 2, 6, 9))):
            heapq.heappush(due, (g.choice((lo, hi - 1, g.randrange(lo, hi))), next(order), None))
        while due and due[0][0] < hi:
            ts, _, leg = heapq.heappop(due)
            if leg:
                push(leg[0](*leg[1], ts, issuer=leg[2]))
                continue
            a = g.randrange(m.A)
            if nxt[a] == m.N:
                continue
            silent = g.choice((silent, silent, silent, 0, 1))
            args = a + 1, m.P0 + a * m.N + nxt[a], six.amount(g, d)
            iss = 1 + a % m.I if g.random() < .97 else 9
            nxt[a] += 1
            ms, before = NEVER if silent else six.answer(g, d), len(m.egress)
            ms = ms if m.second else 0
            push(DECIDE(*args, ts, answer_ms=ms, issuer=iss))
            push(RECORD(*args, ts, answer_ms=ms, issuer=iss))
            if len(m.egress) > before:
                for leg in (ADVICE,) * (ms > d['STANDIN_TIMER_MS']) + (CLEAR,):
                    if g.random() < .8:
                        heapq.heappush(due, (ts + 1 + g.randrange(60 * H), next(order), (leg, args, iss)))
            elif g.random() < .3:
                push(PAY(a + 1, m.A, pay[a], 700, ts))
                pay[a] += 1
        push(TICK(hi))
        if each or hi % DAY_NS == 0:
            epoch += 1
            push(CHECKPOINT(epoch, hi))
        lo = hi
    push(END())
    return d, out


def is_regular(seed):
    return seed % 5 == 3
