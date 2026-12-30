"""Seeded random record streams for rules version 5: those of version 4 (../approval-life/streams.py, hostile) with limits.

make(seed) -> (params, records).  Put between the records of a version 4 stream: LIMIT_SET records, also second ones, for
accounts that are not open and malformed ones; bursts of requests; requests repeated, overtaken, far ahead of the log and
with a wrong issuer.  Every tenth stream has a version below 5, where kind 6 is unknown.  From seed 120 on, of every ten
streams one has its limits stamped in the day before the range, one has records after END_OF_STREAM, and one has request
numbers around 256."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-life'))
import streams as life
from limit_a import CHECKPOINT, DAY_NS, DECIDE, END, LIMIT, M64, OPENACC, RECORD, TICK, Model, data, seal, u


def bad(rng, m, t):
    k = rng.randrange(9)
    if k < 3: return LIMIT(1, (0, -1, 65_536)[k], t)
    if k == 3: return LIMIT(rng.choice((0, m.A + 1, m.P0)), 2, t)
    if k == 4: return LIMIT(1, 2, t, bytes(rng.randrange(64)) + b'\1')
    if k == 5: return LIMIT(1, 2, rng.choice((m.END_NS, m.OPEN_NS - 1)))
    r = bytearray(LIMIT(1, 2, t))
    if k == 6:
        r[32] = 1
        return seal(r)
    if k == 7:
        r[41] ^= 1                                          # fails its CRC
    else:
        r[44] = 0                                           # carries none
    return bytes(r)


def wide(seed):
    """Requests with numbers on both sides of 256, where 8 bits end."""
    rng = random.Random(8 * 10**9 + seed)
    par = dict(life.hostile(seed, 4, None, 6)[0], R=5, A=2, DAYS=20, N=512)
    m = Model(**par)
    out, n = [OPENACC(a, 100_000, rng.randint(1, 20), m.START_NS) for a in (1, 2)], [rng.randrange(236, 256) for _ in range(2)]
    first = [rng.randrange(20) for _ in range(2)]
    for k in range(80):
        for a in (1, 2):
            if k == first[a - 1]:
                out.append(LIMIT(a, rng.randint(1, 9), m.START_NS))
            for _ in range(rng.randrange(3)):
                i = n[a - 1] if rng.random() < .75 else rng.randrange(max(0, n[a - 1] - 20), n[a - 1] + 1)
                out.append(DECIDE(a, m.P0 + (a - 1) * m.N + i, rng.choice((50, 200, 90_000)), m.START_NS, issuer=1 + (a - 1) % m.I))
                n[a - 1] = max(n[a - 1], min(m.N - 1, i + rng.choice((1, 1, 1, 2))))
        out.append(TICK(m.START_NS + k * DAY_NS // 4))
        if k % 4 == 0:
            out.append(CHECKPOINT(1 + k // 4, m.START_NS + k * DAY_NS // 4))
    return par, out + [END()]


def make(seed):
    par, recs = wide(seed) if seed >= 120 and seed % 10 == 7 else mixed(seed)
    m, six = Model(**par), lambda r: r[22] == 1 and r[20:22] == b'\6\0'
    if seed >= 120 and seed % 10 == 3:                      # the stamps of the day before the range: its first and last too
        times = m.OPEN_NS, m.START_NS - 1, m.OPEN_NS + 3_600 * 10**9
        recs = [seal(bytearray(r[:8] + times[i % 3].to_bytes(8, 'little') + r[16:])) if six(r) and u(r, 8, 8) == m.START_NS else r
                for i, r in enumerate(recs)]
    if seed >= 120 and seed % 10 == 5:                      # nothing after the end counts
        recs = [r for r in recs if r[22] != 0xFE] + [END(), LIMIT(1, 1, m.START_NS), LIMIT(2, 1, m.START_NS), CHECKPOINT(10**6)]
    return par, recs


def mixed(seed):
    rng = random.Random(7 * 10**9 + seed)
    R = rng.choice((1, 2, 3, 4, 4, 4, 4)) if seed % 10 == 9 else 5
    par, recs = life.hostile(seed, 4, 70 if seed % 6 == 4 else None, rng.choice((6, 12, 24)))
    par['R'] = R
    m = Model(**par)
    if rng.random() < .15:                                  # an account that is opened late, or never
        recs = [r for r in recs if not (r[22] == 1 and r[20] == 1 and u(r, 16, 4) == 1)]
        if rng.random() < .7:
            recs.insert(rng.randrange(len(recs)), data(1, 1, 1_000_000, m.START_NS, bytes([rng.randint(1, 28)])))
    put = []                                                # (index, record): stands before the record of that index
    first = min(rng.randrange(len(recs)) for _ in range(2))  # no limit but one in a burst stands before it
    for a in (1, 2):
        for _ in range(rng.choice((0, 1, 1, 1, 2))):
            put.append((rng.randrange(first, len(recs)), LIMIT(a, rng.choice((1, 1, 2, 2, 3, 3, 4, 5, 16, 65_535)), m.START_NS)))
        for _ in range(rng.randrange(7)):                   # a burst, mostly in ascending order
            i = rng.randrange(len(recs))
            n = rng.randrange(m.N) if rng.random() < .4 else min(m.N - 1, i * m.N // len(recs))
            made, limit_after = [], rng.choice((None, None, 1, 2, 3))
            for k in range(rng.choice((2, 3, 4, 6, 9))):
                if k == limit_after:                        # a limit inside the burst, and legs from before it again
                    put.append((i, LIMIT(a, rng.choice((1, 2, 3)), m.START_NS)))
                    put += [(i, r) for r in rng.sample(made, rng.randrange(len(made) + 1))]
                if n < m.N:
                    t, x = m.START_NS, rng.choice((30, 100, 6_000))
                    iss = 1 + (a - 1) % 2 if rng.random() < .93 else 9
                    made.append(DECIDE(a, m.P0 + (a - 1) * m.N + n, x, t, issuer=iss))
                    put.append((i, made[-1]))
                    if rng.random() < .8:
                        put.append((i, RECORD(a, m.P0 + (a - 1) * m.N + n, x, t, issuer=iss)))
                n = max(0, n + rng.choice((1, 1, 1, 1, 1, 1, 1, 2, -1, 0, 16)))
                i = min(len(recs), i + rng.choice((0, 0, 0, 1, 3)))
    decides = [(i, r) for i, r in enumerate(recs) if r[22] == 1 and r[20] == 2]
    for i, r in rng.sample(decides, min(len(decides), rng.randrange(5))):
        put.append((min(len(recs), i + rng.choice((1, 2, 5, 20, 60))), r))
    for _ in range(rng.choice((0, 0, 1, 2))):
        put.append((rng.randrange(len(recs)), bad(rng, m, m.START_NS)))
    put.sort(key=lambda e: e[0])
    out, j = [], 0
    for i, r in enumerate(recs + [None]):
        while j < len(put) and put[j][0] == i:
            out.append(put[j][1]); j += 1
        if r is not None:
            out.append(r)
    return par, out
