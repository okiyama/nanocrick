"""Seeded random record streams for rules version 12.  make(seed) -> (params, records); the same seed gives the same stream.

Of every four seeds two take a stream of version 10 (../front-of-path/front_streams.py: late answers, forged and malformed legs,
limits, bursts, repeats, disorder, windows with more requests than the log has entries) and put CREDENTIAL records and numbers into
it: issued late, twice, never, ended before they are issued; used in the right place and in wrong ones; with digits that are wrong.
The third is `busy`: a virtual card used many times within a few windows.  The fourth is `well_formed`: every property of
rules-design.md section 9.  Now and then a seed runs under a version below 12."""
import heapq
import itertools
import os
import random
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path')]
import front_streams as ten
from front_streams import FORGED, H, HONEST, amount, answer, base, forged, honest, is_, put
from standin_a import DAY_NS
from tokens_a import (ADVICE, CARD, CHECKPOINT, CLEAR, CREDENTIAL, DECIDE, END, LIMIT, MOST, NEVER, OPENACC, PAY, RECORD, TICK, Model, carrying, crc, number,
                      result, seal, u)

AT = {1: (2, 0), 2: (5, 0), 3: (6, 0)}                      # kind of token: an entry mode and authentication that it is good for
BOUND = 2, 6, 7


def issue(g, acc, cls, t, I, merchants=(77,), month=None):
    kind = g.choice((1, 2, 3) if cls < CARD else (4, 4, 5, 6, 7))
    return CREDENTIAL(acc, cls, t, kind, g.choice((0, 0, 1, 2, 127)) if month is None else month, g.choice(merchants) if kind in BOUND else 0,
                      g.choice((100, 1_000, 5_000, 20_000, MOST)) if cls == CARD else MOST, I=I)


def broken(g, r):
    """A CREDENTIAL that no run accepts."""
    k = g.randrange(12)
    if k == 0: return put(r, 32, bytes(8))
    if k == 1: return put(r, 32, (u(r, 32, 8) + g.choice((1, 10, 10**9, 10**14, 10**15))).to_bytes(8, 'little'))
    if k == 2: return put(r, 64, bytes([g.choice((0, 3, 255))]))
    if k == 3: return put(r, 65, bytes([r[65] ^ 4]))
    if k == 4: return put(r, 66, bytes([r[66] | 128]))
    if k == 5: return put(r, 67, b'\1')
    if k == 6: return put(r, 68, (1 << 20).to_bytes(4, 'little'))
    if k == 7: return put(r, 72 + g.randrange(56), b'\1')
    if k == 8: return put(r, 24, (0 if g.random() < .5 else MOST + 1).to_bytes(8, 'little'))
    if k == 9: return put(r, 16, (u(r, 16, 4) + 1).to_bytes(4, 'little'))
    if k == 10: return put(r, 68, b'\5\0\0\0') if r[65] in (0, 1, 3, 4, 5) else put(r, 65, b'\0')
    return put(r, 24, (MOST - 1).to_bytes(8, 'little')) if r[64] == 2 or u(r, 32, 8) // 10**14 % 10 < 3 else put(r, 65, b'\2')


def checked(v):
    """The number with the check digit that fits its other digits."""
    return next(w for w in range(v // 10 * 10, v // 10 * 10 + 10) if sum(sum(divmod(int(c) * (1 + i % 2), 10)) for i, c in enumerate(str(w)[::-1])) % 10 == 0)


def wrong_number(g, r):
    v = u(r, 32, 8)
    c = v // 10**14 % 10
    w = g.choice((v + 1, v - 10**15, v - c * 10**14, v + (4 - c) * 10**14, v + 10**9, v + 10, v + 10**13, 10**16 + v, 2**63))
    return put(r, 32, (checked(w) if w != v + 1 else w).to_bytes(8, 'little'))


def rework(g, r, cls, kinds, I):
    """An authorization leg with the number of that class. kinds: (kind, merchant, limit) of the last issue, by account and class."""
    good, old = result(r) != 3, r
    kind, merchant, limit = kinds.get((u(r, 64, 4), cls), (0, 0, 0))
    fits = g.random() < .8
    mode, online = r[84], r[85] >> 1
    if fits and kind:
        mode, online = AT.get(kind) or g.choice(((4, 0), (5, 0), (6, 0), (6, 2)))
        if mode == 6:
            online = g.choice((0, 1, 2))
        if kind in BOUND:
            r = put(r, 72, (merchant if g.random() < .75 else merchant ^ g.choice((1, 1 << 20))).to_bytes(4, 'little'))
    if cls == CARD and limit and g.random() < .3:
        r = put(r, 24, min(MOST, g.choice((limit, limit + 1, max(1, limit // 2)))).to_bytes(8, 'little'))
    r = carrying(r, cls, I)
    if g.random() < .05:                                    # the value was made for the card itself, or for another number
        other = honest(g, put(r, 32, g.choice((0, number(u(r, 64, 4) - 1, 1 + cls % 3, I))).to_bytes(8, 'little')), mode, online)
        return put(other, 32, r[32:40])
    if good:
        return honest(g, r, mode, online)
    return seal(r[:40] + old[40:72] + r[72:76] + old[76:])


def numbered(seed):
    g = random.Random(31 * 10**9 + seed)
    par, recs = ten.make(seed)
    if par['R'] == 10:
        par = {**par, 'R': 10 if seed % 20 == 12 else 12}
    m, kinds, out = Model(**par), {}, []
    I, share, rate = par['I'], g.choice((0, .3, .6, .9)), g.choice((.01, .05))

    def add(r):
        if g.random() < .15:
            r = broken(g, r)
        elif r[64] == 1:
            key = u(r, 16, 4), u(r, 32, 8) // 10**14 % 10
            kinds.setdefault(key, (r[65], u(r, 68, 4), u(r, 24, 8)))
        out.append(r)
        if g.random() < .1:
            out.append(r)
    if share:
        for acc in range(1, m.A + 1):
            for cls in (1, 2, 3):
                if g.random() < .7:
                    add(issue(g, acc, cls, m.OPEN_NS + H, I, (77, 2**20 - 1)))
    for r in recs:
        if share and g.random() < rate and r[22] in (1, 0xFC) and m.OPEN_NS <= u(r, 8, 8) < m.END_NS:
            acc, cls = g.randint(1, m.A), g.randint(1, 3)
            add(issue(g, acc, cls, u(r, 8, 8), I) if g.random() < .6 else CREDENTIAL(acc, cls, u(r, 8, 8), I=I))
        if is_(r, 2, 3) and r[44] & 1 and u(r, 40, 4) == crc(r) and 1 <= u(r, 64, 4) <= m.A and 1 <= r[84] <= 6 and r[85] <= 5:
            s = random.Random('%d %d' % (seed, u(r, 68, 4)))
            if s.random() < share:
                r = rework(s, r, s.choice((1, 1, 2, 2, 3, 3, 3)), kinds, I)
                if g.random() < .04:
                    r = wrong_number(g, r)
                elif g.random() < .02:                      # one leg says something else
                    r = carrying(r, g.randint(1, 3), I)
        out.append(r)
    return par, out


def well_formed(seed):
    """TICKs every P hours from START_NS to END_NS, a CHECKPOINT after each at midnight; a model says which approvals exist."""
    g = random.Random(32 * 10**9 + seed)
    d = base(seed, g)
    d.update(R=12, DAYS=g.choice((3, 35, 62)), N=40, STANDIN_TIMER_MS=g.choice((0, 2_000)))
    m, P = Model(**d), g.choice((1, 6, 24) if d['DAYS'] < 35 else (6, 24)) * H
    out, due, nxt, pay, order, epoch, old, kinds = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0, [], {}
    share, late = g.choice((0, .1)), g.choice((0, 1))

    def push(r):
        out.append(r)
        m.push(r)

    def new(acc, cls, t):
        r = issue(g, acc, cls, t, m.I)
        kinds[acc, cls] = r[65], u(r, 68, 4), u(r, 24, 8)
        push(r)
    left = [(a + 1, cls) for a in range(m.A) for cls in (1, 2, 3)]
    for a in range(m.A):
        push(OPENACC(a + 1, g.choice((400, 5_000, 100_000)), g.randint(1, 28), m.OPEN_NS + 3 * H))
        if g.random() < .3:
            push(LIMIT(a + 1, g.choice((1, 3, 9)), m.OPEN_NS + 3 * H))
    for key in list(left):
        if g.random() < .6:
            left.remove(key)
            new(*key, m.OPEN_NS + 3 * H)
    lo, silent, ended = m.OPEN_NS + 4 * H, 0, set()
    for w in range((m.END_NS - m.START_NS) // P + 1):
        hi = m.START_NS + w * P
        for _ in range(g.choice((0, 0, 1, 2, 6) if P < 24 * H else (0, 1, 3))):
            heapq.heappush(due, (g.choice((lo, hi - 1, g.randrange(lo, hi))), next(order), None))
        while due and due[0][0] < hi:
            ts, _, later = heapq.heappop(due)
            if later:
                push(later[0](*later[1], ts, issuer=later[2]))
                continue
            if left and g.random() < .1:
                new(*left.pop(g.randrange(len(left))), ts)
            elif kinds and g.random() < .03:
                key = g.choice(sorted(kinds))
                if key not in ended:
                    ended.add(key)
                    push(CREDENTIAL(*key, ts, I=m.I))
            a = g.randrange(m.A)
            if nxt[a] == m.N:
                continue
            silent = g.choice((silent, silent, silent, 0, late))
            args = a + 1, m.P0 + a * m.N + nxt[a], amount(g, d)
            iss = 1 + a % m.I if g.random() < .97 else 9
            nxt[a] += 1
            ms, before = NEVER if silent else answer(g, d), len(m.egress)
            one = DECIDE(*args, ts, answer_ms=ms, issuer=iss)
            one = honest(g, one, *g.choice(HONEST)) if g.random() >= share else forged(g, one, g.choice(FORGED), old)
            if g.random() < .7:
                one = rework(g, one, g.randint(1, 3), kinds, m.I)
            args = *args[:2], u(one, 24, 8)
            push(one)
            push(put(put(put(RECORD(*args, ts, answer_ms=ms, issuer=iss, merchant=u(one, 72, 4)), 84, one[84:96]), 32, one[32:40]), 72, one[72:76]))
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


def busy(seed):
    """Short: one or two accounts that hold every number and use them for nearly everything, most of it in time and with small
    amounts, so that a virtual card is used up, repeated, overtaken, reissued and ended many times within a few windows."""
    g = random.Random(33 * 10**9 + seed)
    d = base(seed, g)
    d.update(R=12, A=g.choice((1, 2)), DAYS=35, N=40, HOLD_DAYS=1, STANDIN_TIMER_MS=2_000)
    m, out, kinds, sent, nxt = Model(**d), [], {}, [], [0, 0]
    m0 = m.OPEN_NS + H
    for acc in range(1, m.A + 1):
        if g.random() < .8:
            out.append(OPENACC(acc, g.choice((1_000, 6_000, 100_000)), 15, m0))
        if g.random() < .3:
            out.append(LIMIT(acc, g.choice((2, 6, 15)), m0))
    t = g.choice((m.START_NS, m.START_NS + (30 - (m.START_DAY == 21_184 + 58)) * DAY_NS)) if m.START_DAY in (21_184, 21_242) else m.START_NS
    last = t
    for step in range(g.randint(4, 9)):
        for acc in range(1, m.A + 1):
            for cls in (1, 2, 3):
                if g.random() < (.8 if step == 0 else .15):
                    r = issue(g, acc, cls, t, m.I, month=g.choice((0, 0, 1, 5)))
                    while cls == CARD and r[65] < 6 and g.random() < .4:    # more cards that are locked to a merchant
                        r = issue(g, acc, cls, t, m.I, month=1)
                    if cls == CARD:
                        r = put(r, 24, g.choice((2_000, 5_000, 9_000)).to_bytes(8, 'little'))
                    kinds.setdefault((acc, cls), (r[65], u(r, 68, 4), u(r, 24, 8)))
                    out.append(r)
                elif g.random() < .03:
                    out.append(CREDENTIAL(acc, cls, t, I=m.I))
                if g.random() < .1:
                    out.append(broken(g, issue(g, acc, cls, t, m.I) if g.random() < .7 else CREDENTIAL(acc, cls, t, I=m.I)))
        for _ in range(g.randint(3, 12) if g.random() < .9 else 22):
            a = g.randrange(m.A)
            n, late = nxt[a], g.random() < .2
            if n >= m.N:
                continue
            nxt[a] += 1 if g.random() < .9 else 2
            one = DECIDE(a + 1, m.P0 + a * m.N + n, g.choice((1, 500, 1_000, 2_000, 3_000, 5_000)), t, answer_ms=NEVER if late else 0, issuer=1 + a % m.I)
            plain, one = one, honest(g, one, *g.choice(HONEST))
            if g.random() < .15:                            # most of them online, where a virtual card is good
                one = next(r for r in iter(lambda: forged(g, plain, 'bit', []), None) if r[84] == 6 or g.random() < .2)
            if g.random() < .9:
                one = rework(g, one, g.choice((1, 2, 3, 3, 3, 3)), kinds, m.I)
            pair = [one, seal(one[:16] + one[68:72] + b'\3' + one[21:])]
            out += pair
            sent.append(one)
            if g.random() < .15:
                out.append(g.choice(sent[-6:]))
            if g.random() < .15 and len(out) > 4 and out[-4][20] == 2 == out[-2][20]:
                out[-4:-2], out[-2:] = out[-2:], out[-4:-2]
            if g.random() < .3:
                q = g.choice(sent)
                out.append(CLEAR(u(q, 64, 4), u(q, 68, 4), max(1, u(q, 24, 8) // g.choice((1, 2))), t, issuer=u(q, 78, 2), merchant=u(q, 72, 4)))
            if g.random() < .08:
                out.append(CHECKPOINT(len(out) + 1, t))
        last, t = t, t + g.choice((1, 1, 6, 24, 48)) * H
        if g.random() < .85:
            out.append(TICK(t))
        if g.random() < .15:
            out.append(TICK(last))
        out.append(CHECKPOINT(len(out) + 1, t))
    return d, out


def make(seed):
    return well_formed(seed) if seed % 4 == 3 else busy(seed) if seed % 4 == 1 else numbered(seed)
