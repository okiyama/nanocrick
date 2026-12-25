"""Seeded record streams for rules version 4 (stand-in). Standard library only.

hostile(seed)     -> (params, records): any order, repeats, lost and early legs, malformed records, irregular TICKs.
well_formed(seed) -> (params, records): the properties of stand-in-design.md section 7.

`params` is a dict of the oracle's parameter names. Every record is 128 bytes. The same seed gives the same stream.
"""
import heapq, itertools, random, struct
import model_a as A

NEVER = 2**32 - 1
H = 3_600 * 10**9
S = 10**9


def params(g, rules=4):
    return dict(A=g.choice((1, 2, 3)), START_DAY=21184 + g.choice((0, 0, 20, 58)), DAYS=g.choice((3, 31, 70)),
                N=g.choice((8, 24, 40)), I=g.choice((1, 2, 4)), R=rules, RUN_TAG=g.choice((1, 2**64 - 1)),
                LATE_FEE_FIRST=g.choice((0, 3000)), LATE_FEE_REPEAT=g.choice((0, 4100)),
                STANDIN_TIMER_MS=g.choice((0, 1, 2000, 2000, 2000, NEVER - 1)),
                STANDIN_MAX_AMOUNT=g.choice((0, 300, 300, 20000, 99_999_999)),
                STANDIN_DAY_SUM=g.choice((0, 500, 600, 50000, 99_999_999)),
                STANDIN_DAY_COUNT=g.choice((0, 1, 3, 5, 255)))


def amount(g, d):
    m, s = d["STANDIN_MAX_AMOUNT"], d["STANDIN_DAY_SUM"]
    return min(99_999_999, max(1, g.choice((1, 50, 100, 100, 200, 299, m, m, m + 1, s, s + 1, s // 2, s - m, 5000, 99_999_999))))


def answer(g, d):
    t = d["STANDIN_TIMER_MS"]
    return min(NEVER, max(0, g.choice((0, t - 1, t, t, t + 1, t + 1, NEVER, NEVER, NEVER))))


def malformed(g, p, r):
    """One record made wrong in one place, by a host check or by an application check."""
    k = g.randrange(13)
    if k == 0: return A.patch(r, 84 + g.randrange(44), b"\1")
    if k == 1: return A.patch(r, 80, b"\1")
    if k == 2: return A.patch(r, 20, bytes([g.choice((0, 7, 8, 255))]))
    if k == 3: return A.patch(r, 16, struct.pack("<I", g.choice((0, 1, p.A + 1, p.slot_count - 1, p.slot_count))))
    if k == 4: return A.patch(r, 64, struct.pack("<I", g.choice((0, 1, 2, p.A + 1))))
    if k == 5: return A.patch(r, 68, struct.pack("<I", g.choice((0, p.approval(0, 0) - 1, p.approval(0, 0), p.slot_count))))
    if k == 6: return A.patch(r, 24, struct.pack("<q", g.choice((0, -1, 100_000_000))))
    if k == 7: return A.patch(r, 8, struct.pack("<Q", g.choice((p.OPEN_NS - 1, p.END_NS))))
    if k == 8: return A.patch(r, 32, b"\1")
    if k == 9: return A.patch(r, 44, b"\0")
    if k == 10: return r[:100] + b"\7" + r[101:]                    # the CRC no longer fits
    if k == 11: return A.patch(r, 22, bytes([g.choice((0, 2, 3, 0xEE))]))
    return A.patch(r, 23, bytes([g.choice((0, 1, 5, 6))]))


def hostile(seed, length=None, rules=None):
    g = random.Random(f"hostile {seed}")
    d = params(g, rules or g.choice((4,) * 9 + (3, 2, 1)))
    p = A.Params(**d)
    length = length or g.choice((40, 120, 250))
    v4 = d["R"] == 4 or g.random() < .3
    out, seq, cp = [], 0, 0
    t = p.OPEN_NS + 20 * H
    nxt, seen = [0] * p.A, []
    if g.random() < .8:
        for a in range(p.A):
            if g.random() < .85:
                out.append(A.record(p, 1, a=a, x=g.choice((400, 5000, 100_000, 99_999_999)), ts=t, cycle_day=g.randint(1, 28)))
    while len(out) < length:
        k, a = g.random(), g.randrange(p.A)
        seq += 1
        if k < .16:                                                 # a TICK, on the hour, at midnight, or out of order
            t += g.choice((0, H, H, 5 * H, 24 * H, 24 * H, 31 * 24 * H if g.random() < .3 else H)) + g.choice((0, 0, 0, 1, S))
            if g.random() < .35:
                t = (t // A.DAY_NS + 1) * A.DAY_NS
            ts = t if g.random() < .93 else g.choice((p.START_NS, p.START_NS - 1, p.END_NS, p.END_NS + 1, t - 30 * H))
            out.append(A.control(0xFC, ts, seq))
        elif k < .22:
            cp += g.choice((1, 1, 1, 0))
            out.append(A.control(0xFF, t, cp))
        else:
            ts = min(p.END_NS - 1, max(p.OPEN_NS, t + g.randrange(3600) * S - g.choice((0, 0, 0, 0, 0, 5 * H, 24 * H))))
            f = dict(a=a, ts=ts, seq=seq, x=amount(g, d))
            if v4 or g.random() < .2:
                f["answer_ms"] = answer(g, d)
            if k < .62:                                             # a request: both legs, or one
                n = nxt[a] + g.choice((0,) * 14 + (1, 2, 16, -1, -1, -2, -5))
                n = min(p.N - 1, max(0, n))
                nxt[a] = max(nxt[a], n + 1)
                if g.random() < .05:
                    f["issuer"] = 1 + (a + 1) % p.I + g.choice((0, 5))
                seen.append((a, n, f["x"]))
                legs = g.choice(((2, 3),) * 10 + ((2,), (3,), (3, 2)))
                for c in legs:
                    y = dict(f, x=f["x"] if c == 2 or g.random() < .95 else f["x"] + 1 if f["x"] < 99_999_999 else 1)
                    out.append(A.record(p, c, n=n, **y))
            elif k < .92 and (seen or g.random() < .2):             # a leg that names a request, mostly a known one
                b, n, x = g.choice(seen[-12:]) if seen and g.random() < .93 else (a, g.randrange(p.N), f["x"])
                c = g.choice((6, 6, 6, 4, 4, 2, 3))
                f.update(a=b, x=x if g.random() < .8 else f["x"])
                if c in (4, 6):
                    f.pop("answer_ms", None)
                out.append(A.record(p, c, n=n, **f))
            elif k < .95:
                f.pop("answer_ms", None)
                out.append(A.record(p, 5, n=g.randrange(6), **f))
            elif k < .96:
                f.pop("answer_ms", None)
                out.append(A.record(p, 1, cycle_day=g.randint(1, 28), **f))
            elif out:
                out.append(malformed(g, p, A.record(p, g.choice((2, 3, 4, 6)), n=g.randrange(p.N), **{**f, "answer_ms": 0})))
    if g.random() < .5:
        out.append(A.control(0xFC, min(p.END_NS, t + 24 * H), seq))
        out.append(A.control(0xFF, t, cp + 1))
    if g.random() < .2:
        out += [A.control(0xFE, t, 0), A.record(p, 2, ts=p.OPEN_NS)]
    return d, out


def well_formed(seed):
    """TICKs every P hours from START_NS to END_NS, a CHECKPOINT after each at midnight; a model says which approvals exist."""
    g = random.Random(f"well-formed {seed}")
    d = params(g)
    d.update(DAYS=g.choice((3, 5, 35)), N=40, STANDIN_TIMER_MS=g.choice((0, 2000)))
    p, P = A.Params(**d), g.choice((1, 6, 24)) * H
    m, out, due, nxt, pay = A.Model(p), [], [], [0] * p.A, [0] * p.A
    order = itertools.count()
    cp = [0]

    def put(r):
        out.append(r)
        m.push(r)

    for a in range(p.A):
        put(A.record(p, 1, a=a, x=g.choice((400, 5000, 100_000)), ts=p.OPEN_NS + 3 * H, cycle_day=g.randint(1, 28)))
    lo = p.OPEN_NS + 4 * H
    silent = 0
    for w in range((p.END_NS - p.START_NS) // P + 1):
        hi = p.START_NS + w * P
        for _ in range(g.choice((0, 0, 1, 2, 6) if P < 24 * H else (0, 2, 6, 9))):
            heapq.heappush(due, (g.choice((lo, hi - 1, g.randrange(lo, hi))), next(order), None))
        while due and due[0][0] < hi:
            ts, _, leg = heapq.heappop(due)
            if leg:
                put(A.record(p, leg[0], ts=ts, **leg[1]))
                continue
            a = g.randrange(p.A)
            if nxt[a] == p.N:
                continue
            silent = g.choice((silent, silent, silent, 0, 1))
            f = dict(a=a, n=nxt[a], x=amount(g, d), issuer=1 + a % p.I if g.random() < .97 else 9)
            nxt[a] += 1
            ms, before = NEVER if silent else answer(g, d), len(m.egress)
            put(A.record(p, 2, ts=ts, answer_ms=ms, **f))
            put(A.record(p, 3, ts=ts, answer_ms=ms, **f))
            if len(m.egress) > before:
                for kind in (6,) * (ms > d["STANDIN_TIMER_MS"]) + (4,):
                    if g.random() < .8:
                        heapq.heappush(due, (ts + 1 + g.randrange(60 * H), next(order), (kind, f)))
            elif g.random() < .3:
                put(A.record(p, 5, ts=ts, a=a, n=pay[a], x=700))
                pay[a] += 1
        put(A.control(0xFC, hi, w + 1))
        if hi % A.DAY_NS == 0:
            cp[0] += 1
            put(A.control(0xFF, hi, cp[0]))
        lo = hi
    put(A.control(0xFE, p.END_NS, 0))
    return d, out
