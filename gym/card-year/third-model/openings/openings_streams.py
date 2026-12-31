"""Seeded random record streams for rules version 18.  make, regular and dated(seed) -> (params, records)

make: a version 7 stream (../approval-parts/parts_streams.py) whose openings are moved: to the account's cycle day, the day
before or after it, the first and the last day, the last window of a day and the first of the next, before or after a purchase
in the same window; after a clearing, with a request for one cent more than is left; repeated with another limit and cycle day;
with an ignored TICK or a request to the wrong issuer behind them; TICKs around them missing, at times for more than a month.
Every tenth stream has a version below 18. Every tenth plus one keeps its openings before the first TICK, and that TICK stands
at START_NS. Every 25th plus seven is a leap year.
regular: every property of a well-formed stream (account-openings-design.md 10).
dated: a stream of make in which two openings of three state another day: up to five days before or after their place, a month
away, or the first or last day of all; in two of five no TICK comes for 45 days after an opening."""
import os
import random
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_streams
import streams as life
from openings_a import CHECKPOINT, DAY_NS, DECIDE, NS, OPENACC, PART, PAY, RECORD, REVERSE, TICK, Model, dom, seal, u

HOUR = 3_600 * NS
stamp = parts_streams.stamp
PLACES = {}                                                 # of the last stream of make: by account, the time at which its opening stands
is_open = lambda r: r[22] == 1 and u(r, 20, 2) == 1


def hard_day(rng, m, cycle):
    """A day of the range that is hard for an account with this cycle day."""
    near = [d for d in range(m.START_DAY, m.START_DAY + m.DAYS) if dom(d) == cycle]
    k = rng.randrange(7)
    if k < 4 and near:
        d = rng.choice(near) + (0, 0, -1, 1)[k]
    else:
        d = (m.START_DAY, m.START_DAY + m.DAYS - 1, m.START_DAY + rng.randrange(m.DAYS))[k % 3]
    return max(m.START_DAY, min(m.START_DAY + m.DAYS - 1, d))


def long(seed):
    """A leap year with a TICK a day, so that opening days need more than one byte."""
    rng = random.Random(23 * 10**9 + seed)
    par = dict(A=2, START_DAY=rng.choice((21_184, 21_215)), DAYS=366, N=6, I=2, R=18, RUN_TAG=5, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7)
    m, ev = Model(**par), []
    for a in (1, 2):
        cycle = rng.randint(1, 28)
        t = hard_day(rng, m, cycle) * DAY_NS + rng.randrange(DAY_NS) if a == 1 else m.END_NS - rng.randrange(1, 100) * DAY_NS - 1
        ev.append((t, OPENACC(a, 1_000_000, cycle, t)))
        for n in range(m.N):
            q, app, x = min(m.END_NS - 1, t + rng.randrange(60 * DAY_NS)), m.P0 + (a - 1) * m.N + n, rng.choice((900, 30_000, 300_000))
            ev += [(q, DECIDE(a, app, x, q, issuer=a)), (q, RECORD(a, app, x, q, issuer=a)), (min(m.END_NS - 1, q + 2 * DAY_NS), PART(a, app, x, q))]
    return par, life.weave(rng, ev, [m.START_NS + i * DAY_NS for i in range(m.DAYS + 1) if i == m.DAYS or rng.random() < .97], .1)


def make(seed):
    PLACES.clear()
    if seed % 25 == 7:
        return long(seed)
    rng = random.Random(17 * 10**9 + seed)
    par, recs = parts_streams.make(rng.randrange(10**6) * 10 + 2)   # a version 7 stream
    par['R'] = 18
    m = Model(**par)
    if seed % 10 == 1:                                      # every account is open before a first TICK at START_NS
        opens = [r for r in recs if is_open(r) and m.OPEN_NS <= stamp(r) < m.END_NS and 1 <= u(r, 16, 4) <= m.A]
        return par, opens + [TICK(m.START_NS)] + [r for r in recs if not is_open(r)]
    opens = [r for r in recs if is_open(r) and 1 <= u(r, 16, 4) <= m.A]
    recs = [r for r in recs if not (is_open(r) and 1 <= u(r, 16, 4) <= m.A)]
    put, gaps = [], []
    for a in range(1, m.A + 1):
        cycle = rng.randint(1, 28)
        limit = rng.choice((100, 50_000, 1_000_000, 99_999_999))
        if rng.random() < .15:
            t = m.START_NS - 1
        elif rng.random() < .06:
            continue                                        # never opened
        else:
            t = hard_day(rng, m, cycle) * DAY_NS + rng.choice((0, 1, 10 * 60 * NS, 23 * HOUR + 30 * 60 * NS, DAY_NS - 1, rng.randrange(DAY_NS)))
        again = [(t, DECIDE(a, m.P0 + (a - 1) * m.N + rng.randrange(m.N), 1_234, max(m.START_NS, t), issuer=1 + (a - 1) % m.I))] if rng.random() < .2 else []
        put += again                                        # one request before the opening and after it
        spent = rng.random() < .3 and m.N > 1 and limit > 100     # a clearing before the opening, and a request for one cent more than it leaves
        n1, n2 = rng.randrange(max(1, m.N - 1)), m.N - 1       # the last number: no earlier request has closed its window
        early = max(m.START_NS, t - 30 * HOUR)             # a step has to post it first
        put += [(early, PART(a, m.P0 + (a - 1) * m.N + n1, 700, early))] if spent else []
        put.append((t, OPENACC(a, limit, cycle, max(m.OPEN_NS, min(m.END_NS - 1, t if rng.random() < .8 else t - 3 * HOUR)))))
        PLACES[a] = t
        put += again + ([(t, TICK(m.OPEN_NS))] if rng.random() < .3 else [])    # and a TICK that is ignored
        if m.I > 1 and rng.random() < .3:                   # and a request to the wrong issuer
            put.append((t, DECIDE(a, m.P0 + (a - 1) * m.N + rng.randrange(m.N), 1_234, max(m.START_NS, t), issuer=1 + a % m.I)))
        put += [(t, DECIDE(a, m.P0 + (a - 1) * m.N + n2, limit - 699, max(m.START_NS, t), issuer=1 + (a - 1) % m.I))] if spent else []
        for _ in range(rng.choice((0, 0, 1, 2))):           # once more: in the same window, days or a month later
            put.append((min(m.END_NS - 1, t + rng.choice((0, HOUR, 3 * DAY_NS, 35 * DAY_NS))), OPENACC(a, rng.choice((100, 2_000_000)), rng.randint(1, 28), min(m.END_NS - 1, t + 1))))
        for _ in range(rng.choice((0, 1, 2, 3))):           # purchases, reversals and payments around the opening
            q = max(m.OPEN_NS, min(m.END_NS - 1, t + rng.choice((-3 * DAY_NS, -HOUR, 0, 0, HOUR, 2 * DAY_NS))))
            app = m.P0 + (a - 1) * m.N + rng.randrange(m.N)
            x = rng.choice((90, 1_234, 6_000, 400_000))
            put += rng.sample([(q, r) for r in (DECIDE(a, app, x, q, issuer=1 + (a - 1) % m.I), RECORD(a, app, x, q, issuer=1 + (a - 1) % m.I), PART(a, app, x, q, rng.randrange(3), rng.randrange(2)),
                                                REVERSE(a, app, x // 2, q), PAY(a, m.A, rng.randrange(4), x, q))], rng.randint(1, 4))
        if rng.random() < .5:
            before = rng.choice((0, HOUR, 30 * HOUR, 5 * DAY_NS, 40 * DAY_NS))
            gaps.append((t - before, t + rng.choice((0, 10 * HOUR, 30 * HOUR, 3 * DAY_NS, 20 * DAY_NS))))
    out, now, j = [], m.OPEN_NS, 0
    put.sort(key=lambda e: e[0])
    for i, r in enumerate(recs):
        if r[22] == 0xFC and m.START_NS <= stamp(r) <= m.END_NS:
            while j < len(put) and put[j][0] < stamp(r):
                out.append(put[j][1])
                j += 1
            if any(lo < stamp(r) <= hi for lo, hi in gaps) and stamp(r) != m.END_NS:
                continue
        out.append(r)
        if r[22] == 0xFF and rng.random() < .1 and i + 1 < len(recs) and recs[i + 1][22] != 0xFF and j < len(put):
            out.append(put[j][1])                           # an opening ahead of its time, or another record
            j += 1
    out[-1:-1] = [r for _, r in put[j:]]
    if seed % 10 == 0:
        par['R'] = rng.choice((1, 2, 3, 4, 5, 7, 7, 7))
    return par, out


def regular(seed):
    rng = random.Random(19 * 10**9 + seed)
    par = dict(life.params(rng, 4), R=18)
    m, H, ev = Model(**par), par['HOLD_DAYS'], []
    for a in (1, 2):
        cycle = rng.randint(1, 28)
        t = m.OPEN_NS + 1 if rng.random() < .3 else hard_day(rng, m, cycle) * DAY_NS + rng.choice((0, 1, DAY_NS - 1, rng.randrange(DAY_NS)))
        ev.append((t, OPENACC(a, 99_999_999, cycle, t)))
        lo = max(t, m.START_NS)
        t = lo
        for n in range(par['N']):
            t += rng.randrange(1, max(2, (m.END_NS - lo) // par['N']))
            app, x = m.P0 + (a - 1) * par['N'] + n, rng.choice((1_000, 9_999, 30_000))
            if t >= m.END_NS:
                break
            ev += [(t, DECIDE(a, app, x, t)), (t, RECORD(a, app, x, t))]
            q = t + rng.randrange(1, H * DAY_NS)
            if rng.random() < .8 and q < m.END_NS:
                ev.append((q, PART(a, app, rng.randint(1, x), q)))
        for k in range(rng.randrange(4)):
            q = lo + rng.randrange(m.END_NS - lo)
            ev.append((q, PAY(a, 2, k, rng.choice((3_000, 40_000)), q)))
    return par, life.weave(rng, ev, [m.START_NS + i * 6 * HOUR for i in range(4 * m.DAYS + 1)])


def undated(seed):
    """The stream that dated(seed) changes: version 18, and one in eight a leap year."""
    return make(100 * seed + (2, 3, 4, 5, 6, 8, 9, 82)[seed * 5 % 8])


def dated(seed):
    rng = random.Random(29 * 10**9 + seed)
    par, recs = undated(seed)
    m, out = Model(**par), []
    for r in recs:
        if is_open(r) and m.OPEN_NS <= stamp(r) < m.END_NS and rng.random() < .67:
            t = stamp(r) + rng.choice((-5, -4, -3, -2, -2, -1, -1, 1, 1, 2, 5, -31, 31, -9_999, 9_999)) * DAY_NS + rng.randrange(-HOUR, HOUR)
            b = bytearray(r)
            b[8:16] = max(m.OPEN_NS, min(m.END_NS - 1, t)).to_bytes(8, 'little')
            r = seal(b)
        out.append(r)
    opens = [stamp(r) for r in out if is_open(r)]
    if opens and rng.random() < .4:                         # and no TICK for 45 days after one of them
        t = rng.choice(opens)
        out = [r for r in out if not (r[22] == 0xFC and t < stamp(r) < min(t + 45 * DAY_NS, m.END_NS))]
    return par, out
