"""Seeded random record streams for rules version 5: those of version 4 (../approval-life/streams.py, hostile) with limits.

make(seed) -> (params, records).  Put between the records of a version 4 stream: LIMIT_SET records, also second ones, for
accounts that are not open and malformed ones; bursts of requests; requests repeated, overtaken, far ahead of the log and
with a wrong issuer.  Every tenth stream has a version below 5, where kind 6 is unknown."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-life'))
import streams as life
from limit_a import DAY_NS, DECIDE, LIMIT, M64, RECORD, Model, data, seal, u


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


def make(seed):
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
