"""Seeded random record streams for rules version 21.  make(seed) -> (params, records); the same seed gives the same stream.

Of every four seeds three take a stream of version 12 (../tokens/tokens_streams.py), give every account and class a number of drawn
digits, and write each request as a sender of version 21 does: with a number and no account.  Into these go records that only this
version can get wrong.  The fourth is `crowd`: accounts that are opened late, and numbers from a pool so small that accounts and
places meet over them all the time.  Every fourth `crowd` is wide: 160 accounts at 150 issuers, of which those in WIDE are used, which
are neighbours, stand seven or a hundred apart, or share an issuer.  Now and then a seed runs under a version below 21."""
import os
import random
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens')]
import tokens_streams as twelve
import evidence_a
from numbers_a import (CARD, CHECKPOINT, CREDENTIALED, DECIDE, END, MOST, NEVER, OPENED, RECORD, TICK, CLEAR, LIMIT, Model, asked, crc, make_number,
                       number, seal, shown, u)
from tokens_streams import H, base, put

SPOILT = 'digit', 'unknown', 'none', 'names account', 'names slot', 'far', 'last', 'class', 'legs', 'crc', 'low'
WIDE = 1, 2, 8, 9, 101, 102, 151, 152                       # account slots


def digits(g):
    """Eight digits: mostly any, sometimes the least and the greatest."""
    return g.choice((0, 1, 10**8 - 1)) if g.random() < .05 else g.randrange(10**8)


class Numbers:
    """The number of each account and class, drawn when it is first asked for, never the same twice."""
    def __init__(self, g, I):
        self.g, self.I, self.of, self.used = g, I, {}, set()

    def __call__(self, acc, cls):
        while (acc, cls) not in self.of:
            v = make_number(cls, 1 + (acc - 1) % self.I, digits(self.g))
            if v not in self.used:
                self.used.add(v)
                self.of[acc, cls] = v
        return self.of[acc, cls]

    def nobody(self, cls, issuer):
        return next(v for v in iter(lambda: make_number(cls, issuer, self.g.randrange(10**8)), None) if v not in self.used)


def alike(v, up=1):
    """The next number above v, or below, that has a form and the low 32 bits of v; its issuer is any."""
    while True:
        v += up * 2**32
        s = str(v)
        if len(s) != 16 or s[:2] not in ('90', '91', '92', '93'):
            return alike(v, -up)
        if make_number(int(s[1]), int(s[2:7]), int(s[7:15])) == v:
            return v


def pair(g, cls, issuer):
    """Two numbers of that issuer, of this class and of the next, that agree in the low 32 bits."""
    while True:
        v = make_number(cls, issuer, g.randrange(10**8))
        w = v + 23_283 * 2**32                              # 276,447,232 less than one class higher
        if w == make_number(cls + 1, issuer, w // 10 % 10**8):
            return v, w


def valued(r, like):
    """r with a value that is right when `like` had a right one."""
    return seal(r[:88] + evidence_a.value(r) + r[96:]) if r[85] & 1 and like[88:96] == evidence_a.value(like) else seal(r)


def renumbered(r, of, m):
    """A record of a version 12 stream as version 21 has it."""
    kind = u(r, 20, 2)
    if r[22] != 1 or kind not in (1, 2, 3, 12) or r[44] & 1 and u(r, 40, 4) != crc(r):
        return r
    v = u(r, 32, 8)
    c, acc = v // 10**14 % 10, u(r, 64 if kind in (2, 3) else 16, 4)
    if 1 <= acc <= m.A and (kind in (1, 2, 3) and v == 0 or c in (1, 2, 3) and v == number(acc - 1, c, m.I)):
        new = r[:32] + of(acc, c if v else 0).to_bytes(8, 'little') + r[40:]
        r = valued(new, r) if kind in (2, 3) else seal(new) if r[44] & 1 else new
    if kind in (2, 3):
        app = u(r, 68, 4)
        n = (app - m.P0) % m.N if app >= m.P0 and (app - m.P0) // m.N == acc - 1 else m.N + app % 1_000
        r = r[:16] + (bytes(4) if u(r, 16, 4) < m.slot_count else r[16:20]) + r[20:64] + bytes(4) + n.to_bytes(4, 'little') + r[72:]
        r = seal(r) if r[44] & 1 else r
    return r


def wrong_digit(g, v):
    return v - v % 10 + (v + 1 + g.randrange(9)) % 10


def spoilt(g, how, pair, m, of):
    """A request, both legs, with one thing about its number wrong."""
    r = pair[0]
    v = u(r, 32, 8)
    other = {'digit': wrong_digit(g, v), 'unknown': of.nobody(v // 10**14 % 10 % 4, 1 + g.randrange(m.I)), 'none': 0,
             'class': make_number(g.randint(4, 9), 1 + g.randrange(m.I), digits(g)), 'low': alike(v or 9 * 10**15) if 9 * 10**15 <= (v or 9 * 10**15) < 94 * 10**14 else 0}
    if how in other: return [put(q, 32, (other[how] % 2**64).to_bytes(8, 'little')) for q in pair]
    if how == 'names account': return [put(q, 64, g.randint(1, m.A).to_bytes(4, 'little')) for q in pair]
    if how == 'names slot': return [put(q, 16, g.choice((1, m.A, m.P0 + u(q, 68, 4) % m.N)).to_bytes(4, 'little')) for q in pair]
    if how == 'far': return [put(q, 68, g.choice((m.N, m.N + 1, m.P0, 2**32 - 1)).to_bytes(4, 'little')) for q in pair]
    if how == 'last': return [put(q, 68, (m.N - 1).to_bytes(4, 'little')) for q in pair]
    if how == 'crc': return [q[:40] + bytes([q[40] ^ 1]) + q[41:] if g.random() < .5 else q[:40] + bytes(5) + q[45:] for q in pair]
    return [pair[0], put(pair[1], 32, g.choice([0, *of.of.values()]).to_bytes(8, 'little'))]


def converted(seed):
    g = random.Random(41 * 10**9 + seed)
    d, recs = twelve.make(seed)
    if d['R'] != 12 or seed % 40 == 8:
        return d, recs
    d = {**d, 'R': 21}
    m = Model(**d)
    of, out = Numbers(g, m.I), []
    rate = 0 if seed % 4 == 3 and g.random() < .5 else .05
    regular = seed % 4 == 3
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        r = renumbered(r, of, m)
        if kind in (1, 12) and g.random() < rate * 4 and u(r, 40, 4) == crc(r):
            acc, cls = u(r, 16, 4), u(r, 32, 8) // 10**14 % 10
            what = g.randrange(8)
            if what == 0 and cls < 4 and 1 <= acc <= m.A:   # a request just before its number exists
                n = g.randrange(m.N)
                legs = [asked(shown(put(q, 32, r[32:40]), 4), m.P0, m.N) for q in
                        (f(acc, m.P0 + (acc - 1) * m.N + n, 100, u(r, 8, 8), issuer=1 + (acc - 1) % m.I, merchant=77) for f in (DECIDE, RECORD))]
                out += legs
            if what == 1:                                   # the same place, another number
                out.append(put(r, 32, of.nobody(cls % 4, 1 + (acc - 1) % m.I).to_bytes(8, 'little')))
            if what == 2 and 1 <= acc <= m.A:               # the number of another account
                out.append(put(r, 32, of(g.randint(1, m.A), cls % 4).to_bytes(8, 'little')))
            if what == 3:                                   # rejected, with the number that is to come
                out.append(put(r, 127, b'\1'))
            if what == 4:
                out.append(put(r, 32, make_number(g.randint(0, 9), g.randint(0, m.I + 1), digits(g)).to_bytes(8, 'little')))
            if what == 5:                                   # a wrong check digit, and nothing else
                out.append(put(r, 32, wrong_digit(g, of.nobody(cls % 4, 1 + (acc - 1) % m.I)).to_bytes(8, 'little')))
            if what == 6:                                   # another issuer, or another class, and nothing else
                out.append(put(r, 32, of.nobody(*g.choice([(cls % 4, 1 + acc % m.I), (g.randrange(4), 1 + (acc - 1) % m.I)])).to_bytes(8, 'little')))
            if what == 7:                                   # rejected for its time alone, with the number that is to come
                out.append(put(r, 8, g.choice((0, m.OPEN_NS - 1, m.END_NS)).to_bytes(8, 'little')))
        if kind == 2 and g.random() < rate and u(r, 40, 4) == crc(r):
            out += spoilt(g, g.choice(SPOILT), [r, seal(r[:20] + b'\3' + r[21:])], m, of)
        out.append(r)
        if kind and not regular and g.random() < .02:
            out.append(CHECKPOINT(len(out) + 10**6, u(r, 8, 8)))
    return d, ordered(out)


def ordered(recs):
    """The CHECKPOINTs numbered afresh where the stream had them in order, so that those put in do not hide the others."""
    out, epoch, seen = [], 0, 0
    for r in recs:
        if r[22] == 0xFF and u(r, 40, 4) == crc(r):
            fresh = u(r, 0, 8) >= 10**6 or u(r, 0, 8) > seen
            if u(r, 0, 8) < 10**6 and fresh:
                seen = u(r, 0, 8)
            epoch += fresh
            r = seal((epoch if fresh else max(0, epoch - 1)).to_bytes(8, 'little') + r[8:])
        out.append(r)
    return out


def crowd(seed):
    """Few accounts, one or two issuers, three digits a class: creations and requests in every order, and barriers among them."""
    g = random.Random(43 * 10**9 + seed)
    d = base(seed, g)
    wide = seed % 16 == 6
    d.update(R=21, A=160 if wide else g.choice((2, 5, 9, 20)), I=150 if wide else g.choice((1, 1, 2)), DAYS=31, N=20, STANDIN_TIMER_MS=2_000)
    m, out, t, last = Model(**d), [], None, None
    pool = {(c, i): [make_number(c, i, x) for x in g.sample(range(10**8), 3 if c else 6)] for c in range(4) for i in (sorted({1 + (a - 1) % m.I for a in WIDE}) if wide else range(1, m.I + 1))}
    for (c, i), v in list(pool.items()):                    # each class has a number that agrees with one of the next in 32 bits
        if c < 3:
            v[-1], pool[c + 1, i][0] = pair(g, c, i)
    t, epoch = m.OPEN_NS + H, 0
    for step in range(g.randint(15, 60)):
        t += g.choice((0, 1, 1, 7)) * H // 4
        t = min(t, m.END_NS - H)
        acc = g.choice(WIDE) if wide else g.randint(1, m.A)
        iss = 1 + (acc - 1) % m.I
        what = g.random()
        if out and g.random() < .04 and u(out[-1], 20, 2) in (1, 12) and out[-1][22] == 1:
            r = out.pop()                                   # the same creation with a wrong check digit in front of it ...
            wrong = put(r, 32, wrong_digit(g, u(r, 32, 8)).to_bytes(8, 'little')) if g.random() < .5 else put(r, 8, g.choice((0, m.OPEN_NS - 1, m.END_NS)).to_bytes(8, 'little'))
            out += [wrong, r]                               # ... or with a time outside the year
        if what < .12:
            out.append(OPENED(acc, g.choice((1_000, 100_000)), g.choice((15, 15, 28, 29)), t, 0 if g.random() < .05 else g.choice(pool[0 if g.random() < .85 else g.randint(1, 3), iss])))
        elif what < .4:
            cls = g.randint(1, 3)
            v = g.choice(pool[cls, iss] if g.random() < .85 else pool[g.choice(sorted(pool))])
            if g.random() < .2:
                out.append(CREDENTIALED(acc, v, t))
            else:
                kind = g.choice((1, 3) if cls < 3 else (4, 5))
                if g.random() < .1:
                    kind = 8 - kind
                out.append(CREDENTIALED(acc, v, t, kind, g.choice((0, 5)), 0, g.choice((500, 50_000)) if cls == CARD else MOST))
        elif what < .9:
            cls = g.choice((0, 0, 1, 2, 3))
            v, n = g.choice(pool[cls, iss]), g.randrange(m.N) if g.random() < .5 else g.randrange(4)
            mode = {0: (4, 0), 1: (2, 0), 2: (6, 0), 3: (5, 0)}[cls] if g.random() < .8 else (1, 0)
            legs = []
            for f in (DECIDE, RECORD):                      # the value is made for the account that the sender believes in
                r = put(f(acc, m.P0 + (acc - 1) * m.N + n, g.choice((100, 100, 600)), t, issuer=iss, merchant=77, answer_ms=0 if g.random() < .8 else NEVER), 32, v.to_bytes(8, 'little'))
                legs.append(asked(shown(r, *mode, value='good' if mode[0] < 3 else None), m.P0, m.N))
            legs[1] = put(legs[1], 24, legs[0][24:32]) if g.random() < .9 else legs[1]
            out += legs if g.random() < .9 else [legs[0]] + legs
            if g.random() < .1:
                of = Numbers(g, m.I)
                of.of = {k: v for k, v in enumerate(sum(pool.values(), []))}
                of.used = set(of.of.values())
                out[-2:] = spoilt(g, g.choice(SPOILT), out[-2:], m, of)
            if g.random() < .2:
                out.append(CLEAR(acc, m.P0 + (acc - 1) * m.N + n, 100, t, issuer=iss, merchant=77))
        elif t >= m.START_NS:
            out.append(TICK(t))
        else:
            out.append(LIMIT(acc, g.choice((2, 5)), t))
        if g.random() < .2:
            epoch += 1
            out.append(CHECKPOINT(epoch, t))
            if g.random() < .1:
                out.append(CHECKPOINT(epoch, t))            # rejected: this epoch has been
    out += [TICK(t + H), CHECKPOINT(epoch + 1, t + H), END()]
    if g.random() < .3:                                     # behind the end nothing counts
        out += [OPENED(1, 1_000, 15, t, pool[0, 1][0]), CHECKPOINT(epoch + 2, t + H)]
    return d, out


def make(seed):
    return crowd(seed) if seed % 4 == 2 else converted(seed)
