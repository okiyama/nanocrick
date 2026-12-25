"""Seeded random record streams for rules versions 3 to 5.  hostile(seed), regular(seed) -> (params, records)

Hostile: repeats, disorder, missing legs, stray and malformed records, missing, early and repeated TICKs, TICKs off the
full second, parts that share a number, reversals above the approval.  Regular: every premise of LIFE-118 holds."""
import random
from model_a import *

HOUR = 3600 * NS


def params(rng, R):
    d = rng.choice((9, 20, 45, 70))
    return dict(A=2, START_DAY=rng.choice((21_184, 21_215, 21_519)), DAYS=d, N=rng.choice((3, 6, 12)), I=2, R=R,
                RUN_TAG=rng.choice((1, M64)), LATE_FEE_FIRST=rng.choice((0, 30, 3_000)), LATE_FEE_REPEAT=41,
                HOLD_DAYS=rng.choice((1, 2, 3, 7)))


def ticks(rng, base, coarse):
    """Tick times: mostly regular, a few missing, some off the full second or the full hour."""
    out, t = [], base.START_NS
    while t < base.END_NS:
        if rng.random() < .9:
            out.append(min(base.END_NS, t + (rng.choice((1, NS - 1, 900_000_000)) if rng.random() < .1 else 0)))
        t += rng.choice((HOUR, 6 * HOUR, 12 * HOUR, 24 * HOUR)) if coarse else 6 * HOUR
        if rng.random() < .15:
            t = -(-t // DAY_NS) * DAY_NS
    return out + [base.END_NS]


def weave(rng, ev, times, checkpoints=.5):
    """Records ordered by time (stable) between the TICKs; a record stands after every TICK stamped at or before it."""
    ev = sorted(ev, key=lambda e: e[0])
    out, i, epoch = [], 0, 0
    for t in times:
        while i < len(ev) and ev[i][0] < t:
            out.append(ev[i][1]); i += 1
        if rng.random() < .1:                               # an unclean barrier
            epoch += 1
            out.append(CHECKPOINT(epoch))
        out.append(TICK(t))
        if rng.random() < checkpoints or t == times[-1]:
            epoch += 1
            out.append(CHECKPOINT(epoch))
    return out


def spoil(rng, r):
    r = bytearray(r)
    k = rng.randrange(6)
    if k == 0: r[80] = rng.choice((31, 32, 255))
    elif k == 1: r[81] = rng.choice((1, 2, 255))
    elif k == 2: r[rng.randrange(82, 128)] = 1
    elif k == 3: r[20:22] = rng.choice((0, 4, 6, 7)).to_bytes(2, 'little')
    elif k == 4: r[24:32] = rng.choice((0, -1, 99_999_999, 100_000_000)).to_bytes(8, 'little', signed=True)
    else: r[68:72] = rng.randrange(40).to_bytes(4, 'little')
    return seal(r)


def hostile(seed, R=None, days=None, N=None):
    rng = random.Random(seed)
    R = R or rng.choice((3, 4, 4, 5, 5, 5, 5, 5))
    par = params(rng, R)
    if days: par['DAYS'] = days
    if N: par['N'] = N
    m = Model(**par)
    lo, hi, H = m.OPEN_NS, m.END_NS - 1, par['HOLD_DAYS']
    clamp = lambda t: max(lo, min(hi, t))
    big = rng.random() < .1
    ev = []
    for a in range(2):
        if rng.random() < .95:
            ev.append((m.START_NS - 1, OPENACC(a + 1, 99_999_999 if big else rng.choice((100, 50_000, 1_000_000, 1_000_000)),
                                               rng.randint(1, 28), m.START_NS - 1)))
        t = m.START_NS
        for n in range(par['N']):
            t = clamp(t + rng.randrange(max(1, m.DAYS * DAY_NS // par['N'])))
            app = m.P0 + a * par['N'] + n
            x = 99_999_999 if big else rng.choice((30, 100, 6_000, 10_000, 30_000))
            iss = 1 + a % 2 if rng.random() < .97 else 9
            if rng.random() < .95:
                ev.append((t, DECIDE(a + 1, app, x, t, issuer=iss)))
            for _ in range(rng.choice((0, 1, 1, 1, 1, 1, 1, 2))):
                q = t if rng.random() < .8 else clamp(t + rng.randrange(-2 * DAY_NS, 3 * DAY_NS))
                ev.append((q, RECORD(a + 1, app, x if rng.random() < .95 else x + 1, q, issuer=iss)))

            def later():                                    # often close to the end of the term
                k = rng.random()
                if k < .03: return clamp(t - rng.randrange(DAY_NS))
                if k < .5: return clamp(t + rng.randrange((H + 1) * DAY_NS))
                if k < .8: return clamp((t // DAY_NS + H + rng.choice((0, 1, 1, 2))) * DAY_NS + rng.randrange(-13 * HOUR, 13 * HOUR))
                return clamp(t + rng.randrange(20 * DAY_NS))
            for _ in range(rng.choice((0, 1, 1, 2, 2, 3, 5))):
                q = later()
                k, more = (rng.choice((0, 0, 1, 2, 3, 31)), int(rng.random() < .65)) if R == 5 else (0, 0)
                y = max(1, min(99_999_999, x * rng.choice((1, 2, 5, 10, 12)) // 10 if rng.random() < .9 else x // 3 + 1))
                ev.append((q, CLEAR(a + 1, app, y, q, k, more, issuer=iss)))
            for _ in range(rng.choice((0, 0, 0, 1, 1, 2)) if R == 5 or rng.random() < .1 else 0):
                q = later()
                y = max(1, min(99_999_999, x * rng.choice((1, 3, 5, 8, 10, 12)) // 10))
                ev.append((q, REVERSE(a + 1, app, y, q, issuer=iss)))
        for k in range(rng.randrange(4)):
            q = m.START_NS + rng.randrange(m.DAYS * DAY_NS)
            ev.append((q, PAY(a + 1, 2, k, rng.choice((10, 3_000, 40_000)), q)))
    for _ in range(rng.randrange(4)):                       # repeats
        t, r = rng.choice(ev)
        ev.append((clamp(t + rng.randrange(10 * DAY_NS)), r))
    for _ in range(rng.choice((0, 0, 3))):                  # change places
        i, j = rng.randrange(len(ev)), rng.randrange(len(ev))
        ev[i], ev[j] = (ev[i][0], ev[j][1]), (ev[j][0], ev[i][1])
    for _ in range(rng.choice((0, 1, 2))):                  # malformed
        t, r = rng.choice(ev)
        ev.append((t, spoil(rng, r)))
    out = weave(rng, ev, ticks(rng, m, m.DAYS > 20))
    if rng.random() < .2:                                   # a TICK that does not advance
        i = rng.randrange(len(out))
        out.insert(i, TICK(m.START_NS + rng.randrange(m.DAYS) * DAY_NS))
    return par, out


def regular(seed, R=None):
    """Each approval: decided and recorded together, then parts within the term, for no more than it stands at."""
    rng = random.Random(10**9 + seed)
    R = R or rng.choice((4, 5))
    par = params(rng, R)
    m = Model(**par)
    H, ev = par['HOLD_DAYS'], []
    for a in range(2):
        ev.append((m.OPEN_NS + 1, OPENACC(a + 1, 99_999_999, rng.randint(1, 28), m.OPEN_NS + 1)))
        t = m.START_NS
        for n in range(par['N']):
            t += rng.randrange(1, max(2, (m.DAYS - 1) * DAY_NS // par['N']))
            app, x = m.P0 + a * par['N'] + n, rng.choice((1_000, 9_999, 30_000))
            ev += [(t, DECIDE(a + 1, app, x, t)), (t, RECORD(a + 1, app, x, t))]
            left, q, back = x, t, 0
            for k in range(rng.choice((0, 1, 2, 4)) if R == 5 else rng.randrange(2)):
                q += rng.randrange(1, H * DAY_NS // 5)
                if q >= m.END_NS or left < 2:
                    break
                if R == 5 and rng.random() < .3:
                    back += rng.randrange(1, left)
                    left = x - back - sum(e[2] for e in ev if len(e) > 2 and e[3] == app)
                    ev.append((q, REVERSE(a + 1, app, back, q)))
                    if left < 2:
                        break
                    q += 1
                y = rng.randrange(1, left)
                last = R == 4 or rng.random() < .3
                ev.append((q, CLEAR(a + 1, app, y, q, k if R == 5 else 0, 0 if last else 1), y, app))
                left -= y
                if last:
                    break
    step = [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)]
    return par, weave(rng, [(e[0], e[1]) for e in ev], step)
