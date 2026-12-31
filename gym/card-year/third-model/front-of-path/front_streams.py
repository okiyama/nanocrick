"""Seeded random record streams for rules version 10.  make(seed) -> (params, records); the same seed gives the same stream.

Of every four seeds three take a stream of version 6 (../stand-in/standin_streams.py: late answers, advices, limits, bursts,
repeats, disorder, expiry, payments out of turn, malformed records) and give its requests a presentation, some of them forged,
some contradictory, some malformed, some with two legs that differ; one is `well_formed`: every property of rules-design.md
section 9, with forged requests among the genuine ones. Every sixteenth seed is a `crowded` stream instead, with windows of more
requests than the log has entries. In the streams that are not well formed a stranger also sends requests of his own, before the
cardholder's: with the number that comes next, with one a little higher, and with the last one of the run.
Every twentieth seed runs under a version below 10, where the bytes of a presentation are refused."""
import heapq
import itertools
import os
import random
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in')]
import standin_streams as six
from front_a import (ADVICE, CHECKPOINT, CLEAR, DECIDE, END, LIMIT, NEVER, OPENACC, PAY, RECORD, TICK, Model, crc, evidence_a, natural, result, seal, u)
from standin_streams import H, amount, answer, base, is_, put
from standin_a import DAY_NS

HONEST = [(1, 0), (1, 0), (2, 0), (2, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0), (6, 1), (6, 2), (6, 2)]
FORGED = ('bit', 'borrowed', 'amount', 'merchant', 'account', 'request', 'mode', 'authentication', 'label', 'absent', 'contradiction', 'claimed',
          'last bit', 'zero')


REFUSED_KINDS = tuple(k for k in FORGED if k != 'claimed')


def dress(g, r, mode, online, value):
    """The leg with these three; the value is left out when it is None."""
    r = put(r, 84, bytes([mode, online << 1 | (value is not None)]) + bytes(2) + (value or bytes(8)))
    return r


def honest(g, r, mode, online):
    r = put(r, 84, bytes([mode, online << 1 | natural(mode, online), 0, 0]) + bytes(8))
    return put(r, 88, evidence_a.value(r)) if natural(mode, online) else r


def like(r, **change):
    """The value of a request that differs from r in one field."""
    c = bytearray(r)
    for off, b in change.values():
        c[off:off + len(b)] = b
    return evidence_a.value(bytes(c))


def forged(g, r, kind, old):
    """One request of someone who does not hold the key. old: values seen before in the stream."""
    mode, online = g.choice(((1, 0), (2, 0), (6, 2)))
    r = put(r, 84, bytes([mode, online << 1 | 1, 0, 0]) + bytes(8))
    good = evidence_a.value(r)
    if kind in ('bit', 'last bit'):
        k = 63 if kind == 'last bit' else g.randrange(64)
        return put(r, 88, (int.from_bytes(good, 'little') ^ 1 << k).to_bytes(8, 'little'))
    if kind == 'zero':                                      # present, and without a bit that is set; also where none is asked for
        return r if g.random() < .3 else put(r, 84, bytes([g.choice((3, 4, 5, 6)), 1]))
    if kind == 'borrowed':
        return put(r, 88, g.choice(old) if old else bytes(8))
    if kind in ('amount', 'merchant', 'account', 'request'):
        off, size = dict(amount=(24, 8), merchant=(72, 4), account=(64, 4), request=(68, 4))[kind]
        v = u(r, off, size)
        return put(r, 88, like(r, x=(off, (v + 1 if (v == 0 or g.random() < .5) and v + 1 < 256 ** size else v - 1).to_bytes(size, 'little'))))
    if kind == 'mode':
        return put(r, 88, like(r, x=(84, bytes([3 - mode if mode < 3 else 1]))))
    if kind == 'authentication':
        return put(r, 88, like(r, x=(85, bytes([1 if online else 5]))))
    if kind == 'label':                                     # the right fields under the other label
        msg = evidence_a.message(mode, r[85], u(r, 64, 4), u(r, 68, 4), u(r, 72, 4), u(r, 24, 8), label='card' if mode == 6 else 'online')
        return put(r, 88, evidence_a.tag(msg))
    if kind == 'absent':
        return put(r, 84, bytes([mode, online << 1]) + bytes(10))
    if kind == 'contradiction':
        mode, evidence = g.choice([(m, e) for m in range(1, 7) for e in range(6) if (m, e >> 1) not in HONEST or (e & 1) != natural(m, e >> 1)])
        r = put(r, 84, bytes([mode, evidence, 0, 0]) + bytes(8))
        return put(r, 88, evidence_a.value(r)) if evidence & 1 else r
    return honest(g, r, g.choice((3, 4)), 0)                # downgraded to a claim, and believed


def broken(g, r):
    """A leg whose presentation is malformed."""
    k = g.randrange(6)
    if k == 0: return put(r, 84, bytes([g.choice((0, 7, 8, 255))]))
    if k == 1: return put(r, 85, bytes([g.choice((6, 7, 8, 9, 16, 32, 64, 128, 255))]))
    if k == 2: return put(r, 86 + g.randrange(2), bytes([g.choice((1, 128))]))
    if k == 3: return put(r, 84, b'\3\0\0\0' + (1 << g.randrange(64)).to_bytes(8, 'little'))
    if k == 4: return put(r, 96 + g.randrange(32), b'\1')
    return put(r, 84, bytes(12))


def leg(r):
    """An authorization leg of version 6 whose form is whole."""
    return is_(r, 2, 3) and r[44] & 1 and u(r, 40, 4) == crc(r) and not any(r[84:128])


def version(seed, g):
    return g.choice((1, 3, 5, 6, 6)) if seed % 20 == 17 else 10


def stranger(g, r, m):
    """Forged legs that stand before the leg r of the cardholder: one or both legs, or a burst, with a number of the stranger's choice."""
    a, n = divmod(u(r, 68, 4) - m.P0, m.N)
    if not 0 <= a < m.A or u(r, 64, 4) != a + 1:
        return []
    out, first = [], g.choice((n, n, min(m.N - 1, n + g.randrange(1, 4)), m.N - 1))
    for k in range(g.choice((1, 1, 1, 17)) if first + 17 < m.N else 1):
        for cat, dom in g.choice((((2, a + 1),), ((3, 0),), ((2, a + 1), (3, 0)), ((2, a + 1), (3, 0)))):
            app = m.P0 + a * m.N + first + k
            q = put(put(r, 16, (dom or app).to_bytes(4, 'little') + cat.to_bytes(2, 'little')), 68, app.to_bytes(4, 'little'))
            out.append(forged(g, put(q, 84, bytes(12)), g.choice(REFUSED_KINDS), []))
    return out


def dressed(seed):
    g = random.Random(21 * 10**9 + seed)
    par, recs = six.make(seed)
    par = {**par, 'R': version(seed, g)}
    share, told, old, out = g.choice((0, .1, .3, .7)), {}, [], []
    m = Model(**par)
    for r in recs:
        if leg(r) and (par['R'] == 10 or g.random() < .02):
            app = u(r, 68, 4)
            if app not in told or g.random() < .05:         # now and then the second leg or a repeat says something else
                told[app] = ('honest', *g.choice(HONEST)) if g.random() >= share else (g.choice(FORGED),)
            kind, *what = told[app]
            state = random.Random('%d %d' % (seed, app))    # the same kind gives the same bytes on both legs
            r = honest(g, r, *what) if kind == 'honest' else forged(state, r, kind, old[:1])
            if r[85] & 1 and result(r) == 1:
                old.append(bytes(r[88:96]))
            if par['R'] == 10 and g.random() < share / 3:
                out += stranger(g, r, m)
            if g.random() < .03:
                r = broken(g, r)
        out.append(r)
    return par, out


def crowded(seed):
    """More requests in one window than the log has entries, late ones and forged ones among them, and a CHECKPOINT now and then
    before anything resets the network's counters."""
    g = random.Random(23 * 10**9 + seed)
    d = base(seed, g)
    d.update(R=10, DAYS=3, N=60, STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=g.choice((5_000, 50_000)), STANDIN_DAY_COUNT=g.choice((3, 5, 40)))
    m = Model(**d)
    P0, out, nxt, epoch = m.P0, [], [0] * m.A, 0
    for a in range(m.A):
        out.append(OPENACC(a + 1, 100_000, 15, m.OPEN_NS + 3 * H))
        if g.random() < .3:
            out.append(LIMIT(a + 1, g.choice((10, 20, 40)), m.OPEN_NS + 3 * H))
    for w in range(3):
        a, start = g.randrange(m.A), m.START_NS + w * H
        for k in range(g.randrange(14, 24)):
            if nxt[a] >= m.N:
                break
            args = a + 1, P0 + a * m.N + nxt[a], g.choice((100, 1_000, 20_000)), start + k * 10**9
            nxt[a] += g.choice((1, 1, 1, 1, 2))
            kw = dict(answer_ms=NEVER if k > 13 or g.random() < .1 else 0, issuer=1 + a % m.I)
            one = honest(g, DECIDE(*args, **kw), *g.choice(HONEST)) if g.random() < .7 else forged(g, DECIDE(*args, **kw), g.choice(FORGED), [])
            if g.random() < .15:
                out += stranger(g, one, m)
            out.append(one)
            if g.random() < .8:
                out.append(put(RECORD(*args, **kw), 84, one[84:96]))
            if g.random() < .3:
                epoch += 1
                out.append(CHECKPOINT(epoch, args[3]))
        if g.random() < .8:
            out.append(TICK(start + H))
    if g.random() < .4:                                     # otherwise the last table still has the counters of the day
        out.append(TICK(m.START_NS + DAY_NS))
    out += [CHECKPOINT(epoch + 1, m.START_NS + DAY_NS), END()]
    return d, out


def well_formed(seed):
    """TICKs every P hours from START_NS to END_NS, a CHECKPOINT after each at midnight; a model says which approvals exist."""
    g = random.Random(22 * 10**9 + seed)
    d = base(seed, g)
    d.update(R=10, DAYS=g.choice((3, 5, 35)), N=40, STANDIN_TIMER_MS=g.choice((0, 2_000)))
    m, P = Model(**d), g.choice((1, 6, 24)) * H
    out, due, nxt, pay, order, epoch, old = [], [], [0] * m.A, [0] * m.A, itertools.count(), 0, []
    share = g.choice((0, .1, .4))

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
            ts, _, later = heapq.heappop(due)
            if later:
                push(later[0](*later[1], ts, issuer=later[2]))
                continue
            a = g.randrange(m.A)
            if nxt[a] == m.N:
                continue
            silent = g.choice((silent, silent, silent, 0, 1))
            args = a + 1, m.P0 + a * m.N + nxt[a], amount(g, d)
            iss = 1 + a % m.I if g.random() < .97 else 9
            nxt[a] += 1
            ms, before = NEVER if silent else answer(g, d), len(m.egress)
            one = DECIDE(*args, ts, answer_ms=ms, issuer=iss)
            one = honest(g, one, *g.choice(HONEST)) if g.random() >= share else forged(g, one, g.choice(FORGED), old)
            if one[85] & 1 and result(one) == 1:
                old.append(bytes(one[88:96]))
            push(one)
            push(put(RECORD(*args, ts, answer_ms=ms, issuer=iss), 84, one[84:96]))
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
    return well_formed(seed) if seed % 4 == 3 else crowded(seed) if seed % 16 == 4 else dressed(seed)
