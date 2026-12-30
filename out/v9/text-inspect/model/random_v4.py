#!/usr/bin/env python3
"""Random streams aimed at the end of a term.  random_v4.py [STREAMS SEED] [--mutants K]
Checks: V1 to V30 and INV-029 at every barrier; a run resumed at random barriers from the table alone ends equal; term 3,660 at R = 4 equals R = 3;
HOLD_DAYS is not read at R = 3; flags 0 where LIFE-037 says so.  --mutants: which wrong expiries break an invariant, on K streams."""
import sys, random, collections
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from mutants_v4 import names
H = 3600 * 10 ** 9
def make(seed):
    """(kind, params, records); kind 'regular' keeps every premise of LIFE-037 and section 9's windows, 'hostile' none."""
    z = random.Random(f'v4 {seed}'); kind = 'regular' if z.random() < .3 else 'hostile'; hostile = kind == 'hostile'
    days = z.choice((3, 12, 34, 65, 100)); N = z.choice((2, 5, 9)); T = z.choice((1, 1, 2, 3, 7, 7, 10, days, 30)); A = 2
    p = Params(A, z.choice((21184, 21215, 21519, 21184 + z.randrange(700))), days, N, 2, 1, z.choice((0, 3000, 3000, 500)), z.choice((0, 4100)), T)
    t0, t1 = p.START_DAY * DAY_NS, (p.START_DAY + days) * DAY_NS; step = z.choice((1, 4, 6, 12, 24, 24)) if days < 40 else z.choice((6, 12, 24)); ev = []
    drop = z.choice((0, 0, .1, .5, .9)) if hostile else 0; off = hostile and z.random() < .3; ticks = []
    for k in range(days * 24 // step + 1):
        t = t0 + k * step * H
        if z.random() < drop and t not in (t1,): continue
        ticks.append(min(t1, t + z.choice((0, 0, 1, 10 ** 9 - 1, 900_000_000, 5 * 10 ** 9)) if off else t))
    ticks = sorted(set(ticks)); stamps = [(t, 0, 'T') for t in ticks]
    for t in ticks:
        if t % DAY_NS < 10 ** 10 and z.random() < (.9 if hostile else 1): stamps.append((t, 1, 'C'))
    if hostile:
        for _ in range(z.randrange(5)): stamps.append((z.randrange(t0, t1), 3, 'C'))
        if z.random() < .3: stamps.append((z.randrange(t0, t1), 3, 'late'))
    clamp = lambda t: max(t0 - DAY_NS, min(t1 - 1, t))
    import bisect
    for a in range(A):
        cyc = z.randint(1, 28); o = t0 - H if not hostile or z.random() < .9 else z.randrange(t0, t1)
        ev.append((o, 2, account_open(p, a, o, z.choice((99_999_999,)) if not hostile else z.choice((1_000, 50_000, 1_000_000)), cyc)))
        when = [clamp(z.randrange(t0 - (H // 2 if hostile else 0), t0 + max(1, days * z.choice((2, 5, 10)) // 10) * DAY_NS)) if z.random() < .8 else clamp(t0 + z.randrange(days) * DAY_NS + z.choice((0, -1, H, 23 * H))) for _ in range(N)]
        when = [max(t, t0) for t in when] if not hostile else when
        if not hostile or z.random() < .9: when.sort()                  # else later numbers come first and requests go unlogged
        for n, t in enumerate(when):
            x = z.choice((100, 6_000, 30_000, 45_000)); q = t
            ev.append((t, 2, auth_decide(p, a, n, t, x)))
            if hostile and z.random() < .1: q = clamp(t + z.randrange(-2 * DAY_NS, 4 * DAY_NS))
            if not hostile or z.random() < .94: ev.append((q, 2, auth_record(p, a, n, q, x)))
            # the step that confirms and the step that expires, on the TICKs that exist
            i = bisect.bisect_right(ticks, max(t, q)); c = ticks[i] if i < len(ticks) else None; e = None
            if c is not None:
                for j in range(i + 1, len(ticks)):
                    if ticks[j] // DAY_NS > ticks[j - 1] // DAY_NS and (ticks[j] - p.START_DAY * DAY_NS) // 10 ** 9 - (c - p.START_DAY * DAY_NS) // 10 ** 9 >= T * 86400: e = ticks[j]; break
            if z.random() < .75:
                near = [e, e - step * H, (c or t) + T * DAY_NS] if e else [t + DAY_NS]
                w = clamp(z.choice(near) + z.choice((-1, 0, 1, -H, H, -DAY_NS, DAY_NS, z.randrange(-DAY_NS, DAY_NS)))) if z.random() < .7 else clamp(t + z.randrange(20 * DAY_NS))
                if not hostile: w = max(t, min(w, (e or t1) - 1)); y = z.randint(1, x)
                else: y = z.choice((x, x, x + 1, x - 1, 2 * x, 60_000))
                ev.append((w, 2 if hostile else 2.5, clearing(p, a, n, w, y)))
                if hostile and z.random() < .25: w2 = clamp(w + z.randrange(-DAY_NS, 9 * DAY_NS)); ev.append((w2, 2, clearing(p, a, n, w2, z.choice((y, 7)))))
        num = 0
        for t in sorted(z.randrange(t0, t1) for _ in range(z.choice((0, 0, 2, 6)))):
            k = num if z.random() < .7 or not hostile else max(0, num + z.randint(-6, 6)); ev.append((t, 2, payment(p, a, k, t, z.choice((10, 2_500, 30_000))))); num = max(num, k + 1)
    if hostile:
        for _ in range(z.randrange(4)): t, k, b = z.choice(ev); ev.append((clamp(t + z.randrange(DAY_NS)), k, b))
        for _ in range(z.choice((0, 0, 2))): i = z.randrange(len(ev)); b = bytearray(ev[i][2]); b[z.choice((16, 20, 24, 68, 80))] ^= 1; seal(b); ev[i] = ev[i][:2] + (bytes(b),)
    ev = sorted(ev + stamps, key=lambda v: v[:2]); out = []; ep = 0
    for t, _, b in ev:
        if b == 'C': ep += 1; b = checkpoint(t, ep)
        elif b == 'T': b = tick(t)
        elif b == 'late': b = tick(z.choice((0, t0, t1 + 1)))
        out.append(b)
    return kind, p, out
def play(p, R, recs, mutate=(), cuts=()):
    m = Model(R, p, mutate); ck = Checker(); bad = set(); flag = False; n = 0
    for r in recs:
        if m.apply(r) == 'checkpoint':
            n += 1; bad |= {x[0] for x in ck.check(m)}
            if any(m.auth(a).window_next < m.auth(a).window_base for a in range(p.A)): bad.add('INV-029')
            flag |= any(m.approval(a, k).flags for a in range(p.A) for k in range(p.N))
            if n in cuts:                                   # another process: table, outputs up to here, the reader's epoch; V22's notes are the checker's
                q = Model(R, p, mutate); q.table = bytearray(m.table); q.egress, q.dead, q.last_epoch, q.payments_seen, q.clean = m.egress, m.dead, m.last_epoch, m.payments_seen, m.clean; m = q
    return m, bad, flag, n
def one(seed):
    kind, p, recs = make(seed); m, bad, flag, n = play(p, 4, recs); c = collections.Counter(streams=1, barriers=n); c[kind] += 1; msg = []
    if bad: msg.append((seed, kind, sorted(bad)))
    for a in range(p.A):
        for k in range(p.N): q = m.approval(a, k); c['expired'] += q.state == 4; c['late'] += q.flags & 4 == 4; c['late above'] += q.flags == 6; c['no approval'] += q.flags == 1; c['cleared'] += q.state == 2
        c['below limit 0'] += m.auth(a).open_to_buy < 0
    if kind == 'regular' and flag: msg.append((seed, 'LIFE-037: a flag'))
    z = random.Random(seed); r = play(p, 4, recs, (), {z.randint(1, max(1, n)) for _ in range(4)})[0]
    if (r.table, r.egress, r.dead) != (m.table, m.egress, m.dead): msg.append((seed, 'restart differs'))
    import dataclasses
    long, three, odd = dataclasses.replace(p, HOLD_DAYS=3660), dataclasses.replace(p, HOLD_DAYS=None), dataclasses.replace(p, HOLD_DAYS=99999)
    x, y, w = play(long, 4, recs), play(three, 3, recs), play(odd, 3, recs)
    if (x[0].table, x[0].egress, x[0].dead) != (y[0].table, y[0].egress, y[0].dead): msg.append((seed, 'R = 3 and R = 4 differ without an expiry'))
    if w[0].table != y[0].table: msg.append((seed, 'R = 3 reads HOLD_DAYS'))
    if x[1] | y[1]: msg.append((seed, 'invariant at term 3,660 or R = 3', sorted(x[1] | y[1])))
    if m.table == y[0].table: c['equal to version 3'] += 1
    return c, msg
def mutant(job):
    seed, name = job; kind, p, recs = make(seed); right = play(p, 4, recs)[0]; m, bad, _, _ = play(p, 4, recs, (name,))
    return name, (m.table, m.egress) != (right.table, right.egress), tuple(sorted(bad))
if __name__ == '__main__':
    a = sys.argv[1:]; K = int(a[a.index('--mutants') + 1]) if '--mutants' in a else 0; a = a[:a.index('--mutants')] if K else a
    n, s0 = (list(map(int, a)) + [2000, 0][len(a):])[:2]; tot = collections.Counter(); bad = []
    with Pool(6) as pool:
        for c, m in pool.imap_unordered(one, range(s0, s0 + n), 8): tot += c; bad += m
        print(dict(tot)); print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
        if K:
            d = collections.defaultdict(lambda: [0, 0, collections.Counter()])
            for name, diff, v in pool.imap_unordered(mutant, [(s, x) for x in names for s in range(s0, s0 + K)], 16):
                d[name][0] += diff; d[name][1] += bool(v); d[name][2].update(v)
            print(f'{"planted misreading":36} streams changed, streams with a violation, by invariant   ({K} streams)')
            for x in names: print(f'{x:36} {d[x][0]:4} {d[x][1]:4}  {dict(d[x][2].most_common(6))}{"   <-- SURVIVES" if d[x][0] and not d[x][1] else ""}')
