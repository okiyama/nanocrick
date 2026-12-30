"""Seeded random record streams for rules version 6.  make(seed) -> (params, records); the same seed gives the same stream.

Of every four seeds two take a stream of version 5 (../mid-year-rule/limit_streams.py: limits, bursts, repeats, disorder, expiry,
late fees, payments out of turn; every tenth of them has request numbers around 256) and give its requests answer times and its
approvals advices; one is a short stream of any order (`hostile`); one is `well_formed`: every property of rules-design.md
section 9, advices lost, late and beyond the range included.
Every twentieth seed runs under a version below 6, where an answer time and kind 7 are refused."""
import heapq
import itertools
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_streams
from standin_a import (ADVICE, CHECKPOINT, CLEAR, DAY_NS, DECIDE, END, LIMIT, NEVER, NS, OPENACC, PAY, RECORD, TICK, Model, data, seal, u)

H = 3_600 * NS


def limits(g):
    return dict(STANDIN_TIMER_MS=g.choice((0, 1, 2_000, 2_000, 2_000, NEVER - 1)),
                STANDIN_MAX_AMOUNT=g.choice((0, 100, 300, 6_000, 20_000, 99_999_999)),
                STANDIN_DAY_SUM=g.choice((0, 500, 600, 12_000, 50_000, 99_999_999)),
                STANDIN_DAY_COUNT=g.choice((0, 1, 2, 3, 5, 255)))


def version(seed, g):
    return g.choice((1, 2, 3, 4, 5, 5, 5)) if seed % 20 == 17 else 6


def answer(g, par):
    t = par['STANDIN_TIMER_MS']
    return min(NEVER, max(0, g.choice((0, t - 1, t, t, t + 1, t + 1, NEVER, NEVER, NEVER))))


def is_(r, *kinds):
    return r[22] == 1 and r[20] in kinds and not r[21]


def put(r, off, b):
    r = bytearray(r)
    r[off:off + len(b)] = b
    return seal(r)


def advice_for(r, t, x=None):
    return ADVICE(u(r, 64, 4), u(r, 68, 4), x or u(r, 24, 8), t, issuer=u(r, 78, 2))


def dressed(seed):
    """A stream of version 5 whose issuers are late now and then."""
    g = random.Random(11 * 10**9 + seed)
    par, recs = limit_streams.wide(seed) if seed % 20 == 8 else limit_streams.make(seed)
    par = {**par, 'R': version(seed, g), **limits(g)}
    m, share = Model(**{**par, 'R': 6}), g.choice((.1, .4, .8, 1))
    out, told, later, silent = [], {}, [], False
    order = itertools.count()
    for i, r in enumerate(recs):
        while later and later[0][0] <= i:
            out.append(heapq.heappop(later)[2])
        if is_(r, 2, 3) and not any(r[80:128]) and r[44] & 1:
            app = u(r, 68, 4)
            if app not in told:
                silent = silent if g.random() < .6 else g.random() < share
                told[app] = NEVER if silent else answer(g, par) if g.random() < share else 0
                if told[app] > par['STANDIN_TIMER_MS'] or g.random() < .1:
                    for _ in range(g.choice((0, 1, 1, 1, 1, 2))):
                        x = u(r, 24, 8) if g.random() < .9 else 1
                        ts = min(m.END_NS - 1, max(m.OPEN_NS, u(r, 8, 8) + g.randrange(DAY_NS)))
                        heapq.heappush(later, (i + g.choice((0, 1, 1, 2, 5, 20, 80, 400)), next(order), advice_for(r, ts, x)))
            r = put(r, 80, (told[app] if g.random() < .97 else answer(g, par)).to_bytes(4, 'little'))
        out.append(r)
        if g.random() < .02:                                # a barrier inside a day: only these see the counters above 0
            out.append(None)
    epoch, res = 0, []
    for r in out:
        if r is None or r[22] == 0xFF:
            epoch += 1
            r = CHECKPOINT(epoch) if r is None or u(r, 0, 8) != 10**6 else r
        res.append(r)
    return par, res


def malformed(g, m, r):
    """One record made wrong in one place, by a host check or by an application check."""
    k = g.randrange(13)
    if k == 0: return put(r, 84 + g.randrange(44), b'\1')
    if k == 1: return put(r, 80, b'\1')
    if k == 2: return put(r, 20, bytes([g.choice((0, 7, 8, 255))]))
    if k == 3: return put(r, 16, g.choice((0, 1, m.A + 1, m.slot_count - 1, m.slot_count)).to_bytes(4, 'little'))
    if k == 4: return put(r, 64, g.choice((0, 1, 2, m.A + 1)).to_bytes(4, 'little'))
    if k == 5: return put(r, 68, g.choice((0, m.P0 - 1, m.P0, m.slot_count)).to_bytes(4, 'little'))
    if k == 6: return put(r, 24, g.choice((0, -1, 100_000_000)).to_bytes(8, 'little', signed=True))
    if k == 7: return put(r, 8, g.choice((m.OPEN_NS - 1, m.END_NS)).to_bytes(8, 'little'))
    if k == 8: return put(r, 32, b'\1')
    if k == 9: return put(r, 44, b'\0')
    if k == 10: return r[:100] + b'\7' + r[101:]            # the CRC no longer fits
    if k == 11: return put(r, 22, bytes([g.choice((0, 2, 3, 0xEE))]))
    return put(r, 21, b'\1')


def base(seed, g):
    return dict(A=g.choice((1, 2, 3)), START_DAY=21_184 + g.choice((0, 0, 20, 58)), DAYS=g.choice((3, 31, 70)), N=g.choice((8, 24, 40)),
                I=g.choice((1, 2, 4)), R=version(seed, g), RUN_TAG=g.choice((1, 2**64 - 1)), LATE_FEE_FIRST=g.choice((0, 3_000)),
                LATE_FEE_REPEAT=g.choice((0, 4_100)), HOLD_DAYS=g.choice((1, 2, 7))) | limits(g)


def amount(g, d):
    m, s = d['STANDIN_MAX_AMOUNT'], d['STANDIN_DAY_SUM']
    return min(99_999_999, max(1, g.choice((1, 50, 100, 100, 200, 299, m, m, m + 1, s, s + 1, s // 2, s - m, 5_000, 99_999_999))))


def hostile(seed):
    g = random.Random(12 * 10**9 + seed)
    d = base(seed, g)
    m, length = Model(**{**d, 'R': 6}), g.choice((40, 120, 250))
    app = lambda a, n: m.P0 + a * m.N + n
    out, epoch, t = [], 0, m.OPEN_NS + 20 * H
    nxt, seen = [0] * m.A, []
    if g.random() < .8:
        for a in range(m.A):
            if g.random() < .85:
                out.append(OPENACC(a + 1, g.choice((400, 5_000, 100_000, 99_999_999)), g.randint(1, 28), t))
            if g.random() < .5:
                out.append(LIMIT(a + 1, g.choice((1, 2, 3, 6, 40)), t))
    while len(out) < length:
        k, a = g.random(), g.randrange(m.A)
        if k < .16:                                         # a TICK, on the hour, at midnight, or out of order
            t += g.choice((0, H, H, 5 * H, 24 * H, 24 * H, 31 * 24 * H if g.random() < .3 else H)) + g.choice((0, 0, 0, 1, NS))
            if g.random() < .35:
                t = (t // DAY_NS + 1) * DAY_NS
            out.append(TICK(t if g.random() < .93 else g.choice((m.START_NS, m.START_NS - 1, m.END_NS, m.END_NS + 1, t - 30 * H))))
        elif k < .22:
            epoch += g.choice((1, 1, 1, 0))
            out.append(CHECKPOINT(epoch, t))
        else:
            ts = min(m.END_NS - 1, max(m.OPEN_NS, t + g.randrange(3_600) * NS - g.choice((0, 0, 0, 0, 0, 5 * H, 24 * H))))
            x, ms, iss = amount(g, d), answer(g, d), 1 + a % m.I
            if k < .62:                                     # a request: both legs, or one
                n = min(m.N - 1, max(0, nxt[a] + g.choice((0,) * 14 + (1, 2, 16, -1, -1, -2, -5))))
                nxt[a] = max(nxt[a], n + 1)
                iss += 1 if g.random() < .05 else 0
                seen.append((a, n, x))
                for c in g.choice(((2, 3),) * 10 + ((2,), (3,), (3, 2))):
                    y = x if c == 2 or g.random() < .95 else x + 1 if x < 99_999_999 else 1
                    out.append((DECIDE if c == 2 else RECORD)(a + 1, app(a, n), y, ts, answer_ms=ms, issuer=iss))
            elif k < .92 and (seen or g.random() < .2):     # a leg that names a request, mostly a known one
                b, n, y = g.choice(seen[-12:]) if seen and g.random() < .93 else (a, g.randrange(m.N), x)
                y = y if g.random() < .8 else x
                c = g.choice((7, 7, 7, 4, 4, 2, 3))
                kw = dict(issuer=1 + b % m.I)
                out.append({7: ADVICE, 4: CLEAR}[c](b + 1, app(b, n), y, ts, **kw) if c in (4, 7)
                           else (DECIDE if c == 2 else RECORD)(b + 1, app(b, n), y, ts, answer_ms=ms, **kw))
            elif k < .95:
                out.append(PAY(a + 1, m.A, g.randrange(6), x, ts))
            elif k < .96:
                out.append(OPENACC(a + 1, x, g.randint(1, 28), ts))
            else:
                out.append(malformed(g, m, g.choice((DECIDE, RECORD, CLEAR, ADVICE))(a + 1, app(a, g.randrange(m.N)), x, ts, issuer=iss)))
    if g.random() < .5:
        out += [TICK(min(m.END_NS, t + 24 * H)), CHECKPOINT(epoch + 1, t)]
    if g.random() < .2:
        out += [END(), DECIDE(1, app(0, 0), 5, m.OPEN_NS)]
    return d, out


def well_formed(seed):
    """TICKs every P hours from START_NS to END_NS, a CHECKPOINT after each at midnight; a model says which approvals exist."""
    g = random.Random(13 * 10**9 + seed)
    d = base(seed, g)
    d.update(R=6, DAYS=g.choice((3, 5, 35)), N=40, STANDIN_TIMER_MS=g.choice((0, 2_000)))
    m, P = Model(**d), g.choice((1, 6, 24)) * H
    out, due, nxt, pay, order, epoch = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0

    def push(r):
        out.append(r)
        m.push(r)
    for a in range(m.A):
        push(OPENACC(a + 1, g.choice((400, 5_000, 100_000)), g.randint(1, 28), m.OPEN_NS + 3 * H))
        if g.random() < .5:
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
            args = a + 1, m.P0 + a * m.N + nxt[a], amount(g, d)
            iss = 1 + a % m.I if g.random() < .97 else 9
            nxt[a] += 1
            ms, before = NEVER if silent else answer(g, d), len(m.egress)
            push(DECIDE(*args, ts, answer_ms=ms, issuer=iss))
            push(RECORD(*args, ts, answer_ms=ms, issuer=iss))
            if len(m.egress) > before:
                for make in (ADVICE,) * (ms > d['STANDIN_TIMER_MS']) + (CLEAR,):
                    if g.random() < .8:
                        heapq.heappush(due, (ts + 1 + g.randrange(60 * H), next(order), (make, args, iss)))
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


def make(seed):
    return (dressed, hostile, dressed, well_formed)[seed % 4](seed)


def edited(seed):
    """A well-formed stream with advices lost, repeated and moved to the last window: (params, base, {name: records})."""
    par, recs = well_formed(4 * seed + 3)
    g, at = random.Random(seed), [i for i, r in enumerate(recs) if is_(r, 7)]
    out = {}
    if at:
        hit = set(g.sample(at, 1 + len(at) // 3))
        end = max(i for i, r in enumerate(recs) if r[22] == 0xFC)
        moved = [recs[i] for i in sorted(hit)]
        out['lost'] = [r for i, r in enumerate(recs) if i not in hit]
        out['repeated'] = recs[:end] + moved + recs[end:]
        out['late'] = [r for i, r in enumerate(recs[:end]) if i not in hit] + moved + recs[end:]
    return par, recs, out
