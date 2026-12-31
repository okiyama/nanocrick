"""Seeded random record streams for rules version 24.  make(seed) -> (params, records), regular(seed) -> (params, records)

make: a version 7 stream (../approval-parts/parts_streams.py) with changes between its records: numbers in order, exchanged, left
out, far ahead, refused and then followed, used twice with the same and with another content; a request overtaken after its account's limit is removed; both kinds interleaved; limits at, just below and far below
what is owed and held; places of the other account, behind the last place and behind the table; malformed ones; requests and
LIMIT_SETs around them, also of 65,535; values just out of range; one value under two kinds; accounts that open late or never. Every tenth stream has a version below 24. Every
tenth plus one has no numbered change and no LIMIT_SET of 65,535, so that version 7 can be laid beside it.
regular: every property of a well-formed stream (account-changes-design.md 10)."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_streams
import streams as life
from changes_a import CHANGE, DAY_NS, DECIDE, LIMIT, NS, OPENACC, PART, PAY, RECORD, REVERSE, Model, seal, u

HOUR = 3_600 * NS
CREDITS = 0, 1, 90, 100, 5_000, 30_000, 49_999, 60_000, 1_000_000, 2_000_000, 99_999_999
COUNTS = 1, 1, 2, 2, 3, 5, 8, 65_534, 65_535, 65_535, 65_535


def spoil(rng, m, r):
    r, k = bytearray(r), rng.randrange(9)
    if k == 0: r[68] = rng.choice((0, 3, 255))
    elif k == 1: r[24:32] = rng.choice((-1, 0, 65_535, 65_536, 99_999_999, 100_000_000, 2**32 + 5)).to_bytes(8, 'little', signed=True)
    elif k == 2: r[rng.randrange(69, 128)] = 1
    elif k == 3: r[64:68] = rng.choice((0, 1, 2, 3)).to_bytes(4, 'little')
    elif k == 4: r[16:20] = rng.randrange(m.slot_count + 3).to_bytes(4, 'little')
    elif k == 5: r[8:16] = rng.choice((0, m.OPEN_NS - 1, m.OPEN_NS, m.END_NS - 1, m.END_NS)).to_bytes(8, 'little')
    elif k == 6: r[20:22] = rng.choice((0, 5, 6, 20, 22, 21 + 256)).to_bytes(2, 'little')
    elif k == 7: r[32] = 1
    else:
        r[44] = 0
        return bytes(r)
    return seal(r)


def numbers(rng, Q):
    """The numbers of one account's changes in the order in which they come."""
    if not Q:
        return [0, 1]
    way = rng.randrange(7)
    if way == 0:                                            # far ahead, then from the start
        out = [rng.randrange(Q)] + list(range(Q))
    elif way == 1:                                          # a hostile rise in steps of three
        out = list(range(2, Q, 3)) + list(range(Q))
    elif way == 3:                                          # four ahead and refused, then one of the gap, then the one behind the refused
        j = rng.randrange(max(1, Q - 5))
        out = [k for k in (j, j + 4, j + 1, j + 5, j + 6) if k < Q] or [0]
        return out
    elif way == 2:                                          # some lost, one of them sent again
        gone = rng.sample(range(Q), min(Q, 3))
        out = [k for k in range(Q) if k not in gone] + gone[:1] + [Q - 1]
    else:
        out = list(range(Q))
        for i in range(len(out)):
            j = min(len(out) - 1, i + rng.choice((0, 0, 0, 1, 1, 2, 4)))
            out[i], out[j] = out[j], out[i]
        out = [k for k in out if rng.random() < .85]
    out = out[:rng.randint(1, len(out) + 1)] if out else [0]
    return out + rng.sample(out, min(len(out), rng.randrange(3)))


def make(seed):
    rng = random.Random(29 * 10**9 + seed)
    par, recs = parts_streams.make(rng.randrange(10**6) * 10 + 2)   # a version 7 stream
    par.update(R=24, Q=rng.choice((0, 1, 3, 8, 8, 8, 8, 12)))
    m = Model(**par)
    six = lambda r: r[22] == 1 and u(r, 20, 2) == 6
    if seed % 10 == 1:
        return par, [r for r in recs if not (six(r) and u(r, 24, 8) == 65_535) and not (r[22] == 1 and u(r, 16, 4) >= m.G0 and u(r, 16, 4) < m.slot_count)]
    if rng.random() < .25:                                  # an account that opens late, or never
        late = rng.choice((1, 2))
        opens = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 1 and u(r, 16, 4) == late]
        recs = [r for r in recs if r not in opens]
        if opens and rng.random() < .8:
            recs.insert(rng.randrange(len(recs)), opens[0])
    put = []                                                # (index, record): stands before the record of that index
    at = lambda i: max(m.START_NS, next((u(r, 8, 8) for r in recs[i:] if r[22] == 0xFC and m.START_NS <= u(r, 8, 8) <= m.END_NS), m.END_NS) - 1)
    unasked = {}                                            # APPROVAL slot: index before which its request does not come
    ask = lambda a, n, x, i: [(i, f(a, m.P0 + (a - 1) * m.N + n, x, at(i), issuer=1 + (a - 1) % m.I)) for f in (DECIDE, RECORD)]
    for a in range(1, m.A + 1):
        order, i = numbers(rng, m.Q), rng.randrange(max(1, len(recs) // 2))
        sent, credit = {}, rng.random()
        for k in order:
            t = at(i)
            kind = 1 if rng.random() < .25 + credit / 2 else 2
            value = rng.choice(CREDITS if kind == 1 else COUNTS)
            if k in sent and rng.random() < .6:
                kind, value = sent[k]
            sent.setdefault(k, (kind, value))
            h = m.G0 + (a - 1) * m.Q + k
            r = CHANGE(a, h, kind, value, t)
            if rng.random() < .08:                          # beside the good one, or in its place
                put.append((i, spoil(rng, m, r)))
                if rng.random() < .5:
                    continue
            put.append((i, r))
            n = rng.randrange(m.N)
            for _ in range(rng.choice((0, 0, 1, 2, 4))):    # requests around it, in either order
                x = rng.choice((1, 90, 100, 5_000, 30_000, 940_000))
                n = max(0, min(m.N - 1, n + rng.choice((1, 1, 1, 2, -1, 0))))
                legs = [DECIDE(a, m.P0 + (a - 1) * m.N + n, x, t, issuer=1 + (a - 1) % m.I), RECORD(a, m.P0 + (a - 1) * m.N + n, x, t, issuer=1 + (a - 1) % m.I)]
                put += [(i if rng.random() < .7 else min(len(recs) - 1, i + rng.randrange(6)), r) for r in legs[:rng.choice((1, 2, 2, 2))]]
            if rng.random() < .15:
                put.append((i, LIMIT(a, rng.choice(COUNTS), t)))
            if rng.random() < .1:
                put.append((i, PAY(a, m.A, rng.randrange(6), rng.choice((90, 40_000, 2_000_000)), t)))
            if rng.random() < .05:
                put.append((i, OPENACC(a, rng.choice((100, 70_000)), rng.randint(1, 28), t)))
            i = min(len(recs) - 1, i + rng.choice((0, 0, 0, 1, 2, 3, 8, len(recs) // 10)))
        if m.Q and m.N > 2 and rng.random() < .35:          # a limit, a request, the removal, two requests in the wrong order
            i, k = rng.randrange(max(1, len(recs) // 2)), min([k for k in range(m.Q) if k not in sent] or [m.Q - 1])
            j, l = (min(len(recs) - 1, i + rng.randint(1, max(1, len(recs) // 5)) * z) for z in (1, 2))
            n = rng.randrange(1, m.N - 1)
            put += [(i, LIMIT(a, 3 if seed % 10 else 65_535, at(i))), *ask(a, n - 1, 1, i), (j, CHANGE(a, m.G0 + (a - 1) * m.Q + k, 2, 65_535, at(j))), *ask(a, n + 1, 1, l), *ask(a, n, 1, l)]
            unasked.update({m.P0 + (a - 1) * m.N + low: l for low in range(n, m.N)})
    if m.Q and rng.random() < .4:                           # a value just out of its range, or one value under two kinds
        i, a, k = rng.randrange(len(recs)), rng.randint(1, m.A), rng.randrange(m.Q)
        two = rng.choice((((1, 100_000_000),), ((2, 0),), ((2, 65_536),), ((3, 5),), ((1, 5_000), (2, 5_000)), ((2, 3), (1, 3))))
        put[:0] = [(i, CHANGE(a, m.G0 + (a - 1) * m.Q + k, kind, x, at(i))) for kind, x in two]
    for _ in range(rng.choice((0, 1, 2))):                  # the place behind an account's last one, and the one behind the table
        i, a = rng.randrange(len(recs)), rng.randint(1, m.A)
        put.append((i, CHANGE(a, m.G0 + a * m.Q, 1, 77, m.START_NS)))
    put.sort(key=lambda e: e[0])
    out, j = [], 0
    for i, r in enumerate(recs):
        while j < len(put) and put[j][0] <= i:
            out.append((i, put[j][1]))
            j += 1
        out.append((i, r))
    out = [r for i, r in out if not (r[22] == 1 and u(r, 20, 2) == 2 and i < unasked.get(u(r, 68, 4), 0))]
    if seed % 10 == 0:
        par['R'] = rng.choice((1, 2, 3, 4, 5, 7, 7, 7))
    return par, out


def regular(seed):
    rng = random.Random(31 * 10**9 + seed)
    par = dict(life.params(rng, 4), R=24, Q=8)
    m, H, ev = Model(**par), par['HOLD_DAYS'], []
    for a in (1, 2):
        ev.append((m.OPEN_NS + 1, OPENACC(a, 1_000_000, rng.randint(1, 28), m.OPEN_NS + 1)))
        t = m.START_NS
        for n in range(par['N']):
            t += rng.randrange(1, max(2, (m.DAYS - 1) * DAY_NS // par['N']))
            app, x = m.P0 + (a - 1) * par['N'] + n, rng.choice((1_000, 9_999, 30_000))
            ev += [(t, DECIDE(a, app, x, t)), (t, RECORD(a, app, x, t))]
            q = t + rng.randrange(1, H * DAY_NS)
            if rng.random() < .8 and q < m.END_NS:
                ev.append((q, PART(a, app, rng.randint(1, x), q) if rng.random() < .8 else REVERSE(a, app, rng.randint(1, x), q)))
        times = sorted(m.START_NS + rng.randrange(m.DAYS * DAY_NS) for _ in range(rng.randint(1, m.Q)))
        for j, q in enumerate(times):                       # ascending from 0, none left out
            kind = rng.choice((1, 1, 2))
            ev.append((q, CHANGE(a, m.G0 + (a - 1) * m.Q + j, kind, rng.choice((0, 20_000, 60_000, 2_000_000) if kind == 1 else (2, 5, 9, 65_535)), q)))
        for k in range(rng.randrange(4)):
            q = m.START_NS + rng.randrange(m.DAYS * DAY_NS)
            ev.append((q, PAY(a, 2, k, rng.choice((3_000, 40_000)), q)))
    return par, life.weave(rng, ev, [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)])
