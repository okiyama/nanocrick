"""Seeded random streams: do the requirement lines agree with one another?  usage: fuzz.py FIRST_SEED COUNT
Looks at every invariant at every barrier, and at LIFE-008, -009, -098, -099 and -118 as relations between runs."""
import collections
import random
import sys
from invariants import check, snap
from model import *

found = collections.Counter()
first = {}
seen = collections.Counter()


def note(name, seed):
    found[name] += 1
    first.setdefault(name, seed)


def play(recs, barriers=True, seed=0, **par):
    m = Model(**par)
    old = []
    for r in recs:
        tick = r[22] == 0xFC
        if tick:
            before = {(a, n): (m.approval(a, n).posted, m.approval(a, n).state, m.approval(a, n).hold)
                      for a in range(m.A) for n in range(m.N)}
            led = [(bytes(m.ledger(a).b), m.ledger(a).cycles_closed) for a in range(m.A)]
        m.push(r)
        if tick and barriers:
            for a in range(m.A):
                chg = [n for n in range(m.N) if before[a, n] != (m.approval(a, n).posted, m.approval(a, n).state,
                                                                m.approval(a, n).hold)]
                l = m.ledger(a)
                if not chg and l.cycles_closed == led[a][1] and not any(led[a][0][32:38]) and bytes(l.b) != led[a][0]:
                    v = l.cycles_closed
                    if not v or not m.statement(a, v - 1).due_day < m.START_DAY + m.slot(0).days_closed:
                        note('LIFE-098', seed)
        if barriers and r[22] == 0xFF:
            for x in check(m, old):
                note(x.split()[0], seed)
            old.append(snap(m))
    return m


def stream(rng, R, days, N, wide, wellformed=False):
    A = 2
    base = Model(A=A, DAYS=days, N=N, R=5)
    t0 = base.START_NS
    ev = [(t0 - 1, OPENACC(a + 1, rng.choice((100, 50_000)), rng.randint(1, 28), t0 - 1)) for a in range(A) if rng.random() < .95]
    end = t0 + days * DAY_NS - 1
    for a in range(A):
        t = t0
        for n in range(N):
            t = min(end, t + rng.randrange(days * DAY_NS // N))
            app, x = base.P0 + a * N + n, rng.choice((10, 40, 100))
            if wellformed or rng.random() < .95:
                ev.append((t, DECIDE(a + 1, app, x, t)))
            later = lambda: min(end, t + rng.choice((0, HOUR, DAY_NS, 3 * DAY_NS, 9 * DAY_NS)) + rng.randrange(HOUR))
            if wellformed or rng.random() < .95:
                q = t if rng.random() < .8 else later()
                ev.append((q, RECORD(a + 1, app, x, q)))
            for _ in range(rng.choice((0, 1, 1, 2, 3))):
                q = later()
                k, more = (rng.choice((0, 0, 1, 2, 31)), rng.randrange(2)) if wide else (0, 0)
                ev.append((q, CLEAR(a + 1, app, rng.choice((3, 10, 30, 60, 100, 120)), q, k, more)))
            if wide:
                for _ in range(rng.choice((0, 0, 1, 2))):
                    q = later()
                    ev.append((q, REVERSE(a + 1, app, rng.choice((5, 10, 50, 100, 150)), q)))
        for k in range(rng.randrange(4)):
            q = t0 + rng.randrange(days * DAY_NS)
            ev.append((q, PAY(a + 1, A, k, rng.choice((10, 50, 3_000)), q)))
    ev.sort(key=lambda e: e[0])
    if rng.random() < .5:                                # disorder
        for _ in range(5):
            i, j = rng.randrange(len(ev)), rng.randrange(len(ev))
            ev[i], ev[j] = (ev[i][0], ev[j][1]), (ev[j][0], ev[i][1])
    out, i, t, epoch = [], 0, t0, 0
    while t <= t0 + days * DAY_NS:
        while i < len(ev) and ev[i][0] < t:
            out.append(ev[i][1]); i += 1
        if rng.random() < .85:
            out.append(TICK(t))
        if rng.random() < .3:
            epoch += 1
            out.append(CHECKPOINT(epoch))
        t += rng.choice((6 * HOUR, DAY_NS // 2, DAY_NS // 2, DAY_NS))
    return out + [TICK(t0 + days * DAY_NS), CHECKPOINT(epoch + 1)]


HOUR = 3600 * NS
for seed in range(int(sys.argv[1]), int(sys.argv[1]) + int(sys.argv[2])):
    rng = random.Random(seed)
    days, N = rng.choice((20, 45, 70)), rng.choice((3, 8, 20))
    par = dict(A=2, DAYS=days, N=N, HOLD_DAYS=rng.choice((1, 3, 7)), LATE_FEE_FIRST=30, LATE_FEE_REPEAT=41, seed=seed)
    s = stream(rng, 5, days, N, True)
    m = play(s, R=5, **par)
    for a in range(2):
        for n in range(N):
            q = m.approval(a, n)
            seen[(q.state, q.flags)] += 1
    # LIFE-118 at R 4 and 5
    for R, z in ((5, s), (4, stream(rng, 4, days, N, False))):
        k = m if R == 5 else play(z, R=4, **par)
        # judged approval by approval, which is stronger than the line: approvals share only the credit limit
        spoilt, probe = set(), Model(R=R, **{x: y for x, y in par.items() if x != 'seed'})
        for r in z:
            if r[22] == 1 and r[20] == 4 and not probe.host(r) and probe.application(r):
                app = u(r, 68, 4)
                q = probe.slot(app)
                if not q.legs & 1 or q.state >= 2 or not any(u(e, 68, 4) == app for e in probe.egress):
                    spoilt.add(app)
            probe.push(r)
        for app in range(probe.P0, probe.slot_count):
            q = probe.slot(app)
            if app not in spoilt and q.clearing_amount and \
                    q.clearing_amount <= max(0, q.request_amount - q.reversed_amount):
                seen['LIFE-118 premise, R %d' % R] += 1
                if q.flags:
                    note('LIFE-118 at R %d' % R, seed)
    # LIFE-008, -009 on a stream of version 4 form
    m3, m5 = play(z, R=3, **par), play(z, R=5, **par)

    def flat(x, mask):
        t = bytearray(x.table())
        if mask:
            for h in range(x.P0, x.slot_count):
                t[64 * h] &= ~4
                t[64 * h + 24:64 * h + 28] = bytes(4)
        return bytes(t), x.egress, x.dlq
    if flat(k, 1) != flat(m5, 1):
        note('LIFE-009', seed)
    if not any(k.approval(a, n).state == 4 for a in range(2) for n in range(N)):
        seen['LIFE-008 premise'] += 1
        if flat(m3, 0) != flat(k, 0):
            note('LIFE-008', seed)
    # LIFE-099: one amount per part, any order and repetition, one effective TICK at the end
    legs = []
    for r in s:
        if r[22] == 1 and r[20] in (2, 3, 4, 6):
            r = bytearray(r)
            if r[20] == 4:
                r[24:32] = (10 + r[80]).to_bytes(8, 'little')
            legs.append(seal(r))
    # the records of one part or request must be one record
    uniq = {}
    for r in legs:
        uniq.setdefault((r[20], u(r, 68, 4), r[80], u(r, 24, 8) if r[20] == 6 else 0), r)
    legs, res = list(uniq.values()), []
    for _ in range(2):
        z2 = legs + rng.sample(legs, len(legs) // 3)
        rng.shuffle(z2)
        T0, y = 21_184 * DAY_NS, []
        for i, r in enumerate(z2):
            y.append(r)
            if rng.random() < .3:
                y.append(TICK(T0 + (i + 1) * HOUR))
        x = play(y + [TICK(T0 + days * DAY_NS)], barriers=False, R=5, **par)
        res.append([(q.posted, q.clearing_amount, q.parts, q.reversed_amount) for q in
                    (x.approval(a, n) for a in range(2) for n in range(N))])
    if res[0] != res[1]:
        note('LIFE-099', seed)
print('states and flags reached, premises met:', dict(sorted(seen.items(), key=str)))
print('violations:', {k: (v, 'first seed %d' % first[k]) for k, v in found.items()})
