"""Seeded random record streams for rules version 7.  make(seed), regular(seed) and edges(seed) -> (params, records)

make: a version 5 stream (../mid-year-rule/limit_streams.py) with parts and reversals between its records, many of them close to
the end of the term: numbers used twice, two final parts, parts and reversals before their request, after the end and after a
final part, reversals above the approval, records repeated and moved, malformed ones. Every tenth stream has a version below 7,
where kind 8 and the two bytes of a part are unknown. Every tenth plus one has no reversal and only single final clearings.
regular: every property of a well-formed stream (approval-parts-design.md 10).
edges: a stream of make with parts and reversals of new numbers and amounts stamped at and beyond the edges of the range."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_streams
import streams as life
from parts_a import CHECKPOINT, DAY_NS, DECIDE, NS, OPENACC, PART, PAY, RECORD, REVERSE, Model, seal, u

HOUR = 3_600 * NS


def stamp(r):
    return u(r, 8, 8)


def spoil(rng, r):
    r, k = bytearray(r), rng.randrange(8)
    if k == 0: r[80] = rng.choice((31, 32, 255))
    elif k == 1: r[81] = rng.choice((1, 2, 255))
    elif k == 2: r[rng.randrange(82, 128)] = 1
    elif k == 3: r[20:22] = rng.choice((0, 3, 4, 7, 8, 9, 264)).to_bytes(2, 'little')
    elif k == 4: r[24:32] = rng.choice((0, -1, 99_999_999, 100_000_000)).to_bytes(8, 'little', signed=True)
    elif k == 5: r[68:72] = rng.randrange(40).to_bytes(4, 'little')
    elif k == 6: r[32] = 1
    else:
        r[44] = 0
        return bytes(r)
    return seal(r)


def make(seed):
    rng = random.Random(11 * 10**9 + seed)
    plain = seed % 10 == 1
    par, recs = limit_streams.mixed(rng.randrange(10**6) * 10)      # a multiple of ten is a version 5 stream
    par['R'] = 7
    m = Model(**par)
    if plain:
        return par, recs
    par['HOLD_DAYS'] = H = rng.choice((1, 2, 3, 7))
    # the place of a time: before the first TICK stamped after it
    ticks = [(stamp(r), i) for i, r in enumerate(recs) if r[22] == 0xFC and m.START_NS <= stamp(r) <= m.END_NS]

    def place(t):
        return next((i for s, i in ticks if s > t), len(recs) - 1) - rng.choice((0, 0, 0, 1))
    put, clamp = [], lambda t: max(m.OPEN_NS, min(m.END_NS - 1, t))
    asked = {}
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 3 and m.P0 <= u(r, 16, 4) < m.slot_count:
            asked.setdefault(u(r, 16, 4), (max(m.START_NS, stamp(r)), u(r, 24, 8)))
    for app in rng.sample(range(m.P0, m.slot_count), min(m.slot_count - m.P0, 14)):
        t0, x = asked.get(app, (m.START_NS + rng.randrange(m.DAYS * DAY_NS), 6_000))
        acc, t0 = 1 + (app - m.P0) // m.N, clamp(t0)

        def later():
            k = rng.random()
            if k < .08: return clamp(t0 - rng.randrange(2 * DAY_NS))
            if k < .3: return clamp(t0 + rng.randrange(HOUR * 7))
            if k < .5: return clamp(t0 + rng.randrange((H + 1) * DAY_NS))
            if k < .85: return clamp((t0 // DAY_NS + H + rng.choice((0, 1, 1, 2))) * DAY_NS + rng.randrange(-13 * HOUR, 13 * HOUR))
            return clamp(t0 + rng.randrange(20 * DAY_NS))
        made = []
        close = later()
        for _ in range(rng.choice((0, 1, 2, 2, 3, 5))):
            q = close if rng.random() < .25 else later()    # several in one window
            y = max(1, min(99_999_999, rng.choice((x // 10, x // 5, x // 3 + 1, x // 2, x, x * 12 // 10))))
            made.append((q, PART(acc, app, y, q, rng.choice((0, 0, 1, 1, 2, 3, 31)), int(rng.random() < .65))))
        for _ in range(rng.choice((0, 0, 1, 1, 2, 3))):
            q = close if rng.random() < .25 else later()
            y = max(1, min(99_999_999, rng.choice((x // 10, x // 3, x // 2, x * 8 // 10, x, x * 12 // 10))))
            made.append((q, REVERSE(acc, app, y, q)))
        for q, r in list(made):
            if rng.random() < .1:                           # once more, later
                q2 = clamp(q + rng.randrange(5 * DAY_NS))
                made.append((q2, r))
            if rng.random() < .06:                          # beside the good one, or in its place
                if rng.random() < .5:
                    made.remove((q, r))
                made.append((q, spoil(rng, r)))
        put += [(place(q), r) for q, r in made]
    put.sort(key=lambda e: e[0])
    out, j = [], 0
    for i, r in enumerate(recs):
        while j < len(put) and put[j][0] <= i:
            out.append(put[j][1])
            j += 1
        out.append(r)
    if seed % 10 == 0:
        par['R'] = rng.choice((1, 2, 3, 4, 5, 5, 5))
    if seed % 17 == 3:                                      # the ends of the ranges
        out = [seal(r[:24] + (99_999_999).to_bytes(8, 'little') + r[32:]) if r[22] == 1 and u(r, 20, 2) in (3, 4) else r for r in out]
    return par, out


def regular(seed):
    rng = random.Random(13 * 10**9 + seed)
    par = dict(life.params(rng, 4), R=7)
    m, H, ev = Model(**par), par['HOLD_DAYS'], []
    for a in (1, 2):
        ev.append((m.OPEN_NS + 1, OPENACC(a, 99_999_999, rng.randint(1, 28), m.OPEN_NS + 1)))
        t = m.START_NS
        for n in range(par['N']):
            t += rng.randrange(1, max(2, (m.DAYS - 1) * DAY_NS // par['N']))
            app, x = m.P0 + (a - 1) * par['N'] + n, rng.choice((1_000, 9_999, 30_000))
            ev += [(t, DECIDE(a, app, x, t)), (t, RECORD(a, app, x, t))]
            q, done, back, part = t, 0, 0, 0
            for _ in range(rng.choice((0, 1, 2, 4, 6))):
                q += rng.randrange(1, H * DAY_NS // 6)
                left = x - done - back
                if q >= m.END_NS or left < 1:
                    break
                if rng.random() < .3:
                    back += left if rng.random() < .4 else rng.randint(1, left)
                    ev.append((q, REVERSE(a, app, back, q)))
                else:
                    y, last = left if rng.random() < .2 else rng.randint(1, left), rng.random() < .35
                    ev.append((q, PART(a, app, y, q, part, int(not last))))
                    done, part = done + y, part + 1
                    if last:
                        break
        for k in range(rng.randrange(4)):
            q = m.START_NS + rng.randrange(m.DAYS * DAY_NS)
            ev.append((q, PAY(a, 2, k, rng.choice((3_000, 40_000)), q)))
    return par, life.weave(rng, ev, [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)])


def edges(seed):
    rng = random.Random(17 * 10**9 + seed)
    par, recs = make(10 * seed + 5)
    m, out = Model(**par), list(recs)
    late = (m.END_NS, m.END_NS + rng.randrange(1, DAY_NS), 2**64 - 1)
    for t in (0, m.OPEN_NS - 1, m.OPEN_NS, m.START_NS - 1, m.START_NS, m.END_NS - 1, *late):
        for part in (True, False):
            app, y = rng.randrange(m.P0, m.slot_count), rng.randrange(1, 9_000)
            acc = 1 + (app - m.P0) // m.N
            r = PART(acc, app, y, t, rng.randrange(4, 31), 1) if part else REVERSE(acc, app, y, t)
            out.insert(rng.randrange(len(out) // 10, len(out) // 2), r)
    return par, out
