"""Seeded random record streams for rules version 13.  make(seed), regular(seed), greatest(seed) and ending(seed) give (params, records)

make: purchases of an account, each a first request and requests that extend it, with parts and reversals under any of their
numbers. Records of a request come late, before their first one or never, extensions fall close to the end of a term and of the
longest life, name each other, a finished one, another purchase or nothing, and repeat; some records are malformed. Every tenth
stream has a version below 13, where the mark is unknown. Every tenth plus one is a version 7 stream
(../approval-parts/parts_streams.py) without a mark.
regular: every property of a well-formed stream (approval-kinds-design.md).
greatest: estimates a few cents below the greatest amount, raised to it, up to it and past it.
ending: final requests that are used up in the step that ends their term, in which a request that extends them begins to stand."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_streams
from kinds_a import DAY_NS, DECIDE, EST, EXT, LIMIT, M64, NS, OPENACC, PART, PAY, RECORD, REVERSE, Model, leg, seal, u

HOUR, MAX = 3_600 * NS, 99_999_999
life = parts_streams.life


def params(rng):
    e = rng.choice((2, 3, 5))
    return dict(R=13, A=2, START_DAY=rng.choice((21_184, 21_215, 21_519)), DAYS=rng.choice((9, 15, 25, 40)), N=rng.choice((4, 8, 14, 20)),
                I=2, RUN_TAG=rng.choice((1, M64)), LATE_FEE_FIRST=rng.choice((0, 30, 3_000)), LATE_FEE_REPEAT=41,
                HOLD_DAYS=rng.choice((1, 2, 3)), ESTIMATE_DAYS=e, ESTIMATE_LIFE_DAYS=rng.choice((1, 4, 6, 9, 9, 90)))


def spoil(rng, r):
    r, k = bytearray(r), rng.randrange(9)
    if k == 0: r[97] = rng.choice((0, 1, 2, 3, 255))
    elif k == 1: r[98:100] = rng.choice((0, 1, 2, 5, 300)).to_bytes(2, 'little')
    elif k == 2: r[rng.choice((80, 95, 96, 100, 101, 127))] = 1
    elif k == 3: r[24:32] = rng.choice((0, 0, 0, -1, MAX, MAX + 1)).to_bytes(8, 'little', signed=True)
    elif k == 4: r[20:22] = rng.choice((2, 3, 4, 8, 13)).to_bytes(2, 'little')
    elif k == 5: r[68:72] = rng.randrange(60).to_bytes(4, 'little')
    elif k == 6: r[16:20] = rng.randrange(60).to_bytes(4, 'little')
    elif k == 7: r[32] = 1
    else:
        r[44] = 0
        return bytes(r)
    return seal(r)


def make(seed):
    rng = random.Random(17 * 10**9 + seed)
    if seed % 10 == 1:
        par, recs = parts_streams.make(rng.randrange(10**6) * 10 + 2)
        recs = [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (2, 3) and any(r[97:100]))]      # malformed there, a mark here
        return dict(par, R=13, ESTIMATE_DAYS=rng.choice((1, 5, 30)), ESTIMATE_LIFE_DAYS=rng.choice((1, 90))), recs
    par = params(rng)
    m = Model(**par)
    lo, hi, H, E, L = m.OPEN_NS, m.END_NS - 1, par['HOLD_DAYS'], par['ESTIMATE_DAYS'], par['ESTIMATE_LIFE_DAYS']
    clamp = lambda t: max(lo, min(hi, t))
    huge, ev = rng.random() < .12, []
    for a in (1, 2):
        ev.append((m.OPEN_NS + 1, OPENACC(a, MAX if huge else rng.choice((30_000, 50_000, 100_000, 1_000_000, MAX)), rng.randint(1, 28), m.OPEN_NS + 1)))
        if rng.random() < .3:
            ev.append((m.OPEN_NS + 2, LIMIT(a, rng.choice((2, 4, 9)), m.OPEN_NS + 2)))
        for k in range(rng.randrange(3)):
            q = m.START_NS + rng.randrange(m.DAYS * DAY_NS)
            ev.append((q, PAY(a, 2, k, MAX if huge else rng.choice((3_000, 40_000)), q)))
        asks = []                                           # [time, kind, the request it names, amount, purchase]
        while len(asks) < par['N']:
            t0 = m.START_NS + rng.randrange(m.DAYS * DAY_NS * 3 // 4)
            kind, x = rng.choice('eeef'), rng.choice((1, 50_000_000, MAX)) if huge else rng.choice((1_000, 6_000, 10_000, 30_000))
            root = [t0, kind, None, x, None]
            root[4], group = root, [root]
            asks.append(root)
            term = E if kind == 'e' else H
            t = t0
            for _ in range(rng.choice((0, 1, 1, 2, 3, 4))):
                k = rng.random()
                if k < .35: t = clamp(t + rng.randrange(HOUR, 20 * HOUR))
                elif k < .75: t = clamp((t // DAY_NS + term + rng.choice((0, 1, 1))) * DAY_NS + rng.randrange(-8 * HOUR, 8 * HOUR))
                elif k < .85: t = clamp((t0 // DAY_NS + L + 1) * DAY_NS + rng.randrange(-8 * HOUR, 8 * HOUR))
                else: t = clamp(t + rng.randrange(6 * DAY_NS))
                y = rng.choice((0, 0, x, x // 3 + 1, x * 4 // 3)) if not huge else rng.choice((0, 1, 50_000_000, MAX))
                e = [t, 'x', rng.choice(group) if rng.random() < .4 else root, min(MAX, y), root]
                term = E
                group.append(e)
                asks.append(e)
        asks = sorted(asks[:par['N']], key=lambda q: q[0])
        number = {id(q): n for n, q in enumerate(asks)}
        claims = {}
        for n, (t, kind, first, x, root) in enumerate(asks):
            app = m.P0 + (a - 1) * par['N'] + n
            to = number.get(id(first), 0) if first else 0
            if first and rng.random() < .04:
                to = rng.randrange(n) if n else 0           # another purchase, a finished request
            if first and rng.random() < .03:
                to = n                                      # itself
            wrong = first and to >= n
            build = (lambda c, q, a=a, app=app, x=x, to=to: EXT(c, a, app, x, q, to, I=2)) if kind == 'x' else \
                (lambda c, q, a=a, app=app, x=x, kind=kind: (EST if kind == 'e' else leg)(c, a, app, x, q, I=2))
            odd = random.Random(seed * 1_000 + app)         # the same request with a mark that is none, just before it
            if odd.random() < .06:
                z = odd.randrange(4)
                for c in (2, 3):
                    r = bytearray(EST(c, a, app, 0 if z == 0 else max(1, x), t, I=2) if z < 2 else leg(c, a, app, 0 if z == 2 else max(1, x), t, I=2))
                    if z in (1, 3):
                        r[98:100] = max(1, n).to_bytes(2, 'little') if z == 1 or n < 2 else (n - 1).to_bytes(2, 'little')
                    ev.append((t - 1, seal(r)))
            if rng.random() < .97 or wrong:
                ev.append((t, build(2, t)))
            q = t if rng.random() < .82 else clamp(t + rng.randrange(-DAY_NS, 3 * DAY_NS))
            if rng.random() < .95:
                r = build(3, q)
                if rng.random() < .05:                      # the legs disagree
                    r = (EST(3, a, app, max(1, x), q, I=2) if kind != 'e' else leg(3, a, app, x, q, I=2))
                ev.append((q, r))
            if rng.random() < .08:                          # a second record, or both legs again
                q2 = clamp(t + rng.randrange(4 * DAY_NS))
                ev += [(q2, build(2, q2)), (q2, build(3, q2))] if rng.random() < .6 or not n else [(q2, EXT(3, a, app, x, q2, rng.randrange(n), I=2))]
            claims.setdefault(id(root), (root, []))[1].append((app, t, x))
        for root, group in claims.values():
            total = sum(x for *_, x in group)
            last = max(t for _, t, _ in group)

            def later(app):
                k = rng.random()
                if k < .06: return clamp(root[0] - rng.randrange(DAY_NS))
                if k < .45: return clamp(last + rng.randrange(2 * DAY_NS))
                if k < .75: return clamp(root[0] + rng.randrange(max(1, last - root[0] + DAY_NS)))
                return clamp((last // DAY_NS + E + rng.choice((0, 1, 1))) * DAY_NS + rng.randrange(-8 * HOUR, 8 * HOUR))
            for k in range(rng.choice((0, 1, 1, 2, 3, 4))):
                app = group[0][0] if rng.random() < .6 else rng.choice(group)[0]
                q = later(app)
                y = max(1, min(MAX, rng.choice((total, total // 2, total // 3 + 1, total // 5 + 1, total * 11 // 10, group[0][2]))))
                ev.append((q, PART(a, app, y, q, rng.choice((k, k, k, 0)), int(rng.random() < .6), I=2)))
            for _ in range(rng.choice((0, 0, 0, 1, 1, 2))):
                app = group[0][0] if rng.random() < .7 else rng.choice(group)[0]
                q = later(app)
                y = max(1, min(MAX, rng.choice((total, total, total // 2, total // 4 + 1, group[-1][2]))))
                ev.append((q, REVERSE(a, app, y, q, I=2)))
    for _ in range(rng.randrange(4)):
        t, r = rng.choice(ev)
        ev.append((clamp(t + rng.randrange(5 * DAY_NS)), r))
    for _ in range(rng.choice((0, 1, 3))):
        t, r = rng.choice(ev)
        ev.append((t, spoil(rng, r)))
    out = life.weave(rng, ev, life.ticks(rng, m, m.DAYS > 20), .6)
    if seed % 10 == 0:
        par['R'] = rng.choice((5, 7, 7))
    return par, out


def regular(seed):
    """Estimates that are extended in time, or after their end for the full amount, and claimed for at most what is approved;
    every record in the window of its request, a TICK every six hours."""
    rng = random.Random(19 * 10**9 + seed)
    par = dict(params(rng), DAYS=40, N=20, HOLD_DAYS=3, ESTIMATE_DAYS=5, ESTIMATE_LIFE_DAYS=rng.choice((9, 12, 90)))
    m = Model(**par)
    ev = []
    for a in (1, 2):
        ev.append((m.OPEN_NS + 1, OPENACC(a, MAX, rng.randint(1, 28), m.OPEN_NS + 1)))
        asks, claims = [], []                               # a request: [time, kind, amount, purchase]
        for p in range(4):
            t = m.START_NS + rng.randrange(25 * DAY_NS)
            kind, x = rng.choice('eeef'), rng.choice((1_000, 9_999, 30_000))
            asks.append([t, kind, x, p])
            ends, dies = None, None

            def close(t, days):                             # the step that ends a hold confirmed at the TICK after t
                s = -(-t // (6 * HOUR)) * 6 * HOUR if t % (6 * HOUR) else t + 6 * HOUR
                return s, -(-(s + days * DAY_NS) // DAY_NS) * DAY_NS
            s, ends = close(t, 5 if kind == 'e' else 3)
            dies = -(-s // DAY_NS) * DAY_NS + par['ESTIMATE_LIFE_DAYS'] * DAY_NS if kind == 'e' else ends
            ends, whole = min(ends, dies), x
            for _ in range(rng.randrange(4)):
                if kind != 'e':
                    break
                if rng.random() < .75:
                    q = rng.randrange(t + 7 * HOUR, ends - 6 * HOUR) if ends - 6 * HOUR > t + 7 * HOUR else None
                    y = rng.choice((0, 0, 2_000))
                    if q is None or q >= m.END_NS - DAY_NS:      # too late to be sent: the hold ends as it stands
                        break
                    s, e = close(q, 5)
                    ends, whole, t = min(e, dies), whole + y, q
                else:                                       # after the end: the full amount
                    q = ends + rng.randrange(1, 2 * DAY_NS)
                    y = whole + rng.choice((0, 3_000))
                    if q >= m.END_NS - DAY_NS:
                        break
                    s, ends = close(q, 5)
                    dies = -(-s // DAY_NS) * DAY_NS + par['ESTIMATE_LIFE_DAYS'] * DAY_NS
                    ends, whole, t = min(ends, dies), y, q
                asks.append([q, 'x', y, p])
            q, left, part = t + 7 * HOUR, whole, 0
            for _ in range(rng.randrange(4)):               # claims, all under the first number
                q = q + rng.randrange(1, max(2, (ends - q) // 3)) if ends - q > 3 * HOUR else ends
                if q >= min(ends, m.END_NS) or left < 1:
                    break
                y, final = rng.randint(1, left), rng.random() < .5
                claims.append((q, p, y, part, int(not final)))
                left, part = left - y, part + 1
                if final:
                    break
        asks.sort(key=lambda e: e[0])
        asks = asks[:par['N']]
        first = {}
        for n, (t, kind, x, p) in enumerate(asks):
            app = m.P0 + (a - 1) * par['N'] + n
            first.setdefault(p, n)
            for c in (2, 3):
                r = EXT(c, a, app, x, t, first[p], I=2) if kind == 'x' else (EST if kind == 'e' else leg)(c, a, app, x, t, I=2)
                ev.append((t, r))
        ev += [(q, PART(a, m.P0 + (a - 1) * par['N'] + first[p], y, q, k, more, I=2)) for q, p, y, k, more in claims if p in first]
    return par, life.weave(rng, ev, [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)])


def greatest(seed):
    rng = random.Random(23 * 10**9 + seed)
    par = dict(params(rng), DAYS=15, N=8, ESTIMATE_DAYS=5, ESTIMATE_LIFE_DAYS=9)
    m = Model(**par)
    ev = []
    for a in (1, 2):
        ev += [(m.OPEN_NS + 1, OPENACC(a, MAX, 28, m.OPEN_NS + 1)), (m.START_NS + 1, PAY(a, 2, 0, rng.choice((5, 50_000_000)), m.START_NS + 1))]
        app = m.P0 + (a - 1) * par['N']
        t, low, asked = m.START_NS + rng.randrange(HOUR, 20 * HOUR), rng.randrange(4), 0
        for n in range(rng.randrange(2, 6)):
            x = MAX - low if n == 0 else rng.randrange(4)
            ev += [(t, EST(c, a, app, x, t, I=2) if n == 0 else EXT(c, a, app + n, x, t, 0, I=2)) for c in (2, 3)]
            asked, t = asked + x, t + rng.randrange(2 * HOUR, 40 * HOUR)
        y = min(MAX, asked)
        ev.append((t, REVERSE(a, app, y, t, I=2) if rng.random() < .5 else PART(a, app, y, t, 0, int(rng.random() < .5), I=2)))
    return par, life.weave(rng, ev, [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)])


def ending(seed):
    rng = random.Random(29 * 10**9 + seed)
    par = dict(params(rng), DAYS=15, N=8, ESTIMATE_DAYS=5, ESTIMATE_LIFE_DAYS=rng.choice((4, 9, 90)))
    m = Model(**par)
    ev, six = [], 6 * HOUR
    for a in (1, 2):
        app = m.P0 + (a - 1) * par['N']
        ev.append((m.OPEN_NS + 1, OPENACC(a, MAX, 28, m.OPEN_NS + 1)))
        t, x = m.START_NS + rng.randrange(DAY_NS), rng.choice((1_000, 30_000))
        ev += [(t, leg(c, a, app, x, t, I=2)) for c in (2, 3)]
        step = (t // six + 1) * six                         # the step that confirms it, and the one that ends its term
        end = -(-(step + par['HOLD_DAYS'] * DAY_NS) // DAY_NS) * DAY_NS
        n = 1
        if rng.random() < .3:                               # raised before
            q, y = rng.randrange(step, end - six), rng.choice((1, x))
            ev += [(q, EXT(c, a, app + n, y, q, 0, I=2)) for c in (2, 3)]
            x, n = x + y, n + 1
        back, over = rng.choice((0, 0, x // 3, x)), rng.choice((0, 0, 7))
        at = lambda: end - six + rng.randrange(six)
        if back:
            q = at()
            ev.append((q, REVERSE(a, app, back, q, I=2)))
        if x > back:
            q = at()
            ev.append((q, PART(a, app, x - back + over, q, 0, 1, I=2)))
        q, y = at(), rng.choice((8, 500, x))
        ev += [(q, EXT(c, a, app + n, y, q, 0, I=2)) for c in (2, 3)]
        for k in range(1, rng.randrange(1, 4)):             # what the merchant does next, under the first number or the other
            q = q + rng.randrange(1, 2 * DAY_NS)
            to = app if rng.random() < .7 else app + n
            ev.append((q, rng.choice((PART(a, to, max(1, y // 2), q, k, int(rng.random() < .5), I=2), REVERSE(a, to, max(1, y), q, I=2)))))
    return par, life.weave(rng, ev, [m.START_NS + i * six for i in range(4 * m.DAYS + 1)])
