"""Random record streams for rules version 4 (the request limit), from a seed.
Provisional: built on the draft's recommended option. Julian has not ruled.

make(seed) gives (parameters, list of 128-byte records), the same for the same seed. The streams are hostile: legs are
repeated, overtaken, left out and stamped away from their place, accounts are opened late or never, kind 6 records are
malformed or damaged, TICKs are missing or ignored, CHECKPOINTs stand anywhere. About a third is close to well formed."""
import random
from model_a import (DATA, TICK, EOS, CHECKPOINT, DAY_NS, SEC, Params, Stream, raw, seal)


def make(seed):
    r = random.Random(seed)
    tame = r.random() < .33
    R = 4 if r.random() < .92 else r.choice([1, 2, 3])
    A, days = r.choice([1, 2, 2]), r.randrange(33, 75)
    kw = dict(A=A, START_DAY=21_184 + r.choice([0, 0, r.randrange(366)]), DAYS=days, N=r.choice([6, 12, 24]),
              I=r.choice([1, 4]), R=R, RUN_TAG=1 + seed, LATE_FEE_FIRST=r.choice([0, 3000, 3000]),
              LATE_FEE_REPEAT=r.choice([4100, 4100, 0]))
    p = Params(**kw)
    s = Stream(p)
    start = p.START_NS
    ev = []                                     # (time, rank, function)
    put = lambda t, rank, f: ev.append((t, rank, f))
    limit_from = r.randrange(days)              # days before it have no LIMIT_SET
    for a in range(A):
        if r.random() < .9:
            t = start - 3600 * SEC if tame or r.random() < .7 else start + r.randrange(days * 86400) * SEC
            put(t, 0, lambda t, a=a, c=r.choice([20_000, 1_000_000]), d=r.randrange(1, 29): s.open(t, a, c, d))
        for _ in range(r.choice([0, 1, 1, 1, 2])):
            t = start + (limit_from * 86400 + r.randrange((days - limit_from) * 86400)) * SEC
            put(t, 0, lambda t, a=a, v=r.choice([1, 1, 2, 2, 3, 5, 65_535]): s.limit(t, a, v))
        n, t = 0, start + r.randrange(3 * 86400) * SEC
        while t < p.END_NS and n < p.N:
            for _ in range(r.choice([1, 1, 2, 3, 5])):           # a burst
                if n >= p.N or t >= p.END_NS:
                    break
                k = n
                if not tame and r.random() < .15:
                    k = r.randrange(p.N)                         # repeated, overtaken or far ahead
                x = r.choice([1000, 1000, 2500, 19_000, 600_000])
                iss = None if r.random() < .93 else 1 + p.I
                what = r.random()
                if what < .85 or tame:
                    put(t, 0, lambda t, a=a, k=k, x=x, i=iss: s.both(t, a, k, x, i))
                elif what < .97:
                    put(t, 0, lambda t, a=a, k=k, x=x, i=iss: s.decide(t, a, k, x, i))
                else:
                    put(t, 0, lambda t, a=a, k=k, x=x, i=iss: s.record(t, a, k, x, i))
                if r.random() < .5:
                    u = t + r.randrange(20 * 86400) * SEC
                    if u < p.END_NS:
                        put(u, 0, lambda t, a=a, k=k, x=x + r.choice([0, 0, 500]): s.clear(t, a, k, x))
                if not tame and r.random() < .15:
                    u = t + r.choice([1, 60, 4000, 90_000, 400_000]) * SEC
                    if u < p.END_NS:
                        put(u, 0, lambda t, a=a, k=k, x=x: s.decide(t, a, k, x))
                n += 1 if tame or r.random() < .93 else r.choice([2, 3, 17])
                t += r.randrange(1, 900) * SEC
            t += r.randrange(1, 12 * 86400) * SEC
        for m in range(r.randrange(4) if R > 1 else 0):
            put(start + r.randrange(days * 86400) * SEC, 0, lambda t, a=a, m=m, x=r.choice([1000, 3000, 50_000]): s.pay(t, a, m, x))
    d = 0
    while d <= days:
        t = start + d * DAY_NS
        put(t, -2, lambda t: s.tick(t))
        if tame or r.random() < .5:
            put(t, -1, lambda t: s.cp(t))
        if r.random() < .15 and d < days:
            t += r.randrange(1, 86400) * SEC
            put(t, r.choice([-2, 1]), lambda t: s.tick(t))
        d += 1 if tame or r.random() < .93 else r.choice([2, 5, 34])
    if not tame:
        for _ in range(r.randrange(4)):
            put(start + r.randrange(days * 86400) * SEC, 1, lambda t: s.cp(t))
        for _ in range(r.randrange(3)):
            t = start + r.randrange(days * 86400) * SEC
            put(t, 0, lambda t, bad=bad_six(r, p, t): s.recs.append(bad))
        for _ in range(r.randrange(2)):                          # a TICK that is ignored
            t = start + r.randrange(days * 86400) * SEC
            put(t, 0, lambda t, u=r.choice([start - 1, p.END_NS + 1, start]): s.tick(u))
        if r.random() < .3:                                      # some records away from their place
            for i in range(len(ev)):
                if ev[i][1] == 0 and r.random() < .05:
                    t, k, f = ev[i]
                    ev[i] = (t + r.choice([-1, 1]) * r.randrange(1, 40_000) * SEC, k, lambda _, t=t, f=f: f(t))
    ev.sort(key=lambda e: e[:2])
    for t, _, f in ev:
        f(t)
    if r.random() < .9:
        s.eos()
        if r.random() < .1:
            s.cp()
    return kw, [bytes(x) for x in s.recs]


def bad_six(r, p, t):
    k = r.randrange(8)
    if k == 0:
        return raw(1, t, DATA, 1, 6, 0xA0, r.choice([0, -1, 65_536]))
    if k == 1:
        return raw(1, t, DATA, r.choice([0, p.A + 1, p.slots - 1]), 6, 0xA0, 2)
    if k == 2:
        return raw(1, t, DATA, 1, 6, 0xA0, 2, b"\0\1")
    if k == 3:
        return raw(1, r.choice([p.END_NS, p.OPEN_NS - 1]), DATA, 1, 6, 0xA0, 2)
    x = raw(1, t, DATA, 1, 6, 0xA0, 2)
    if k == 4:
        x[32] = 1
        return seal(x)
    if k == 5:                                                   # fails its CRC
        x[41] ^= 1
        return x
    if k == 6:
        return raw(1, t, DATA, 1, 6, 3, 2)                       # another layout
    return raw(1, t, DATA, 1, 6, 0xA0, 2, with_crc=False)
