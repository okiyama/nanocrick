#!/usr/bin/env python3
"""Own random streams for rules version 18, aimed at openings.  random_v18.py N SEED --author DIR(openings)
Mine: invariants at every barrier; restart from the table alone at every barrier; the exact condition under which 18 equals 7 but for bytes 30..31, and the wording of OPEN-015 beside it;
versions 1 to 7 of my model against the author's two on the same records."""
import sys, random, collections, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
S = 10 ** 9; H = 3600 * S; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def make(seed):
    z = random.Random(f'v18 mine {seed}'); tg = collections.Counter()
    A = z.randint(1, 4); D = z.choice((5, 12, 33, 33, 64, 95, 95)); base = z.choice((21184, 21184, 21225, 21243, 20878, 21549)); start = base + z.randrange(31); N = z.choice((3, 5, 8))
    p = Params(A, start, D, N, z.randint(1, 3), z.randrange(1, 2 ** 63), z.choice((0, 100, 3000)), z.choice((0, 4100)), z.randint(1, min(9, D)))
    t0 = start * DAY_NS; end = t0 + D * DAY_NS; P = z.choice((6, 12, 24, 24)); out = []; seq = 0
    def put(t, rec, rank=1):
        nonlocal seq; seq += 1; out.append((t, rank, seq, rec))
    ticks = [t0 + i * P * H for i in range(D * 24 // P + 1)]; gone = set(); opens = {}
    lo = t0 - H
    for a in range(A):
        cd = z.randint(1, 28); w = z.randrange(10)
        near = [d for d in range(start, start + D) if dom(d) == cd]
        if w == 0: t = lo
        elif w == 1: continue
        elif w <= 6 and near: d = z.choice(near) + z.choice((-1, 0, 0, 1)); d = max(start, min(start + D - 1, d)); t = d * DAY_NS + z.choice((0, 1, 5 * H, 13 * H, DAY_NS - 1, DAY_NS - H))
        elif w == 7: t = end - z.choice((1, H, 20 * H, 30 * H))
        elif w == 8 and dom(start - 1) <= 28: cd = dom(start - 1); t = lo; tg['cycle day is the day before the range'] += 1
        else: t = t0 + z.randrange(D * 24) * H
        opens[a] = (t, cd); lim = z.choice((0, 100, 60_000, 60_000, 5_000_000, 10 ** 10 - 1))
        put(t, account_open(p, a, min(max(t0 - H, t + z.choice((0, 0, 0, -26 * H, 40 * H))), end - 1), lim, cd), 1 if t >= t0 else -5)
        for _ in range(z.choice((0, 0, 1, 2))):                        # again
            u = min(end - 1, t + z.choice((0, 0, 1, H, 30 * H, 33 * DAY_NS))); put(u, account_open(p, a, max(u, t0 - H), z.choice((lim, 777, 9_000_000)), z.randint(1, 28))); tg['opened again'] += 1
        if z.random() < .55:                                           # TICKs missing round the opening
            g0 = t - z.choice((0, 9, 26, 50, 24 * 12, 24 * 40)) * H; g1 = t + z.choice((1, 13, 26, 75, 24 * 20, 24 * 35)) * H; gone |= {x for x in ticks if g0 < x < g1 and x != end and (x != t0 or z.random() < .5)}; tg['gaps'] += 1
        if z.random() < .4: u = t + z.choice((-30, -2, 0, 0, 3, 50)) * H; put(max(t0, min(end - 1, u)), limit_set(p, a, max(t0, min(end - 1, u)), z.choice((1, 2, 3)))); tg['limit'] += 1
        for n in range(N):                                             # purchases round the opening, the first closes and the first due day
            u = t + z.choice((-3 * DAY_NS, -H, 0, 0, 1, H, 25 * H, z.randrange(1, 70 * 24) * H)); u = max(t0, min(end - 1, u)); x = z.choice((1, 90, 2_400, 2_600, 30_000, 59_999, 60_000, 400_000)); iss = None if z.random() > .05 else 60_000
            legs = [auth_decide(p, a, n, u, x, issuer=iss), auth_record(p, a, n, u, x, issuer=iss)]
            if z.random() < .05: legs.pop(z.randrange(2))
            if z.random() < .05: legs.reverse()
            for r in legs: put(u, r)
            if z.random() < .15: put(min(end - 1, u + 40 * H), legs[0]); tg['asked again'] += 1
            for k in range(z.choice((0, 1, 1, 1, 2, 3))):
                v = max(t0, min(end - 1, u + z.choice((-H, 0, H, 30 * H, 80 * H, 12 * DAY_NS)))); put(v, part(p, a, n, v, z.choice((x, x, max(1, x // 2), x + 1)), k, z.randint(0, 1)))
            if z.random() < .25: v = max(t0, min(end - 1, u + z.choice((-H, 0, H, 40 * H)))); put(v, reversal(p, a, n, v, z.choice((x, max(1, x // 2)))))
        for m in range(z.choice((0, 0, 1, 3))): v = max(t0, min(end - 1, t + z.choice((-40, -1, 0, 1, 200, 700, 1100, 1500)) * H)); put(v, payment(p, a, m, v, z.choice((1, 500, 2_500, 30_000)))); tg['payment'] += 1
    k = 0
    for t in ticks:
        k += 1
        if t not in gone and z.random() > .02 or t == end: put(t, tick(t, k), -2)
        elif z.random() < .1: put(t, tick(max(1, t - 40 * DAY_NS), k), -2); tg['ignored TICK'] += 1
        if t % DAY_NS == 0 and (z.random() < .7 or t == end): put(t, checkpoint(t, (t - t0) // DAY_NS + 1), -1 if z.random() < .8 else 2)
    out.sort(key=lambda e: e[:3]); recs = [e[3] for e in out]
    for _ in range(z.choice((0, 0, 2, 5))):                            # exchanges
        i, j = z.randrange(len(recs)), z.randrange(len(recs))
        if recs[i][22] == recs[j][22] == 1: recs[i], recs[j] = recs[j], recs[i]
    if z.random() < .3:
        i = z.randrange(len(recs)); recs[i][22] == 1 and recs.insert(z.randrange(len(recs)), recs[i])
    eps = 0; fixed = []
    for r in recs: fixed.append(r)
    return p, fixed + [eos(end)], tg
def play(R, p, recs, check=False, every=False):
    m = Model(R, p); at = []; ctl = []; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            at.append(bytes(m.table))
            if check: bad |= {x[0] for x in ck.check(m)}
            if every: m = resume(m, R)
    return m, at, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(R, p, recs, d):
    if d not in sys.path: sys.path.insert(0, d); sys.dont_write_bytecode = True
    import openings_check as oc
    par = dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    if R < 4: par.pop('HOLD_DAYS')
    if R < 3: par.pop('LATE_FEE_FIRST'); par.pop('LATE_FEE_REPEAT')
    for name, m in (('a', oc.new_a(par)), ('b', oc.new_b(par))):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(oc.table(m)))
        yield name, ctl, (bytes(oc.table(m)), b''.join(m.egress), b''.join(m.dlq))
def blank(p, t):
    t = bytearray(t)
    for a in range(p.A): i = 64 * p.ledger(a) + 30; t[i:i + 2] = bytes(2)
    return bytes(t)
def one(job):
    seed, d = job; p, recs, tg = make(seed); c = collections.Counter(tg); msg = []
    m, at, ctl, bad = play(18, p, recs, check=True); c.update({'streams': 1, 'records': len(recs), 'barriers': len(at), 'dead letters': len(m.dead)})
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    x = play(18, p, recs, every=True)
    if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart'))
    # the finding steps, from the records alone
    f = {}; g = Model(18, p); wait = {}; literal = exact = True; design = True
    for r in recs:
        last = g.world.last_settle_ns or p.START_DAY * DAY_NS; before = g.world.last_settle_ns; was = {a: g.auth(a).status for a in range(p.A)}
        g.apply(r)
        for a in range(p.A):
            if g.auth(a).status and not was[a]: wait[a] = 1
        if r[22] == TICK and g.world.last_settle_ns != before:
            T = g.world.last_settle_ns; Dd = (T - 1) // DAY_NS
            for a in list(wait):
                f[a] = (last // DAY_NS, T // DAY_NS, Dd); del wait[a]
    done = p.START_DAY + g.world.days_closed
    for a, (lo, hi, Dd) in f.items():
        cd = g.auth(a).cycle_day; c['found'] += 1; l = g.ledger(a); c['found with no closed day'] += lo >= hi; c['first cycle closed'] += l.cycles_closed > 0; c['found on own cycle day'] += dom(Dd) == cd
        c['a late fee'] += any(g.statement(a, k).late_fee for k in range(min(p.C, l.cycles_closed)))
        if any(dom(x) == cd for x in range(lo, hi)) or dom(Dd) == cd: design = False         # design section 1: a day the step closes, or the opening day
        if any(dom(x) == cd for x in range(max(lo, p.START_DAY), min(Dd + 1, done))): exact = False
        if lo < hi and any(dom(x) == cd for x in range(lo, Dd + 1)): literal = False          # OPEN-015, read where there is a first closed day
    y = play(7, p, recs); same = [blank(p, t) for t in ctl] == y[2] and out(y[0])[1:] == out(m)[1:]
    c[f'equal to 7 {same}, exact condition {exact}'] += 1; c[f'design 1 condition {design}, equal {same}'] += 1; c[f'OPEN-015 literally {literal}, equal {same}'] += 1
    if same != exact: msg.append((seed, 'exact condition', same))
    if d:
        for R in (18, 7) + ((1, 2, 3, 4, 5)[seed % 5],):
            if R == 18: b = ctl, out(m)
            elif R == 7: b = y[2], out(y[0])
            else: w = play(R, p, recs, check=True); b = w[2], out(w[0]); w[3] and msg.append((seed, 'invariants', R, sorted(w[3])))
            c[f'compared at R {R}'] += 1
            for name, c2, o in theirs(R, p, recs, d):
                i = next((i for i, (x, q) in enumerate(zip(b[0], c2)) if x != q), None)
                if i is not None or o != b[1]: msg.append((seed, f'differs from openings_{name} at R {R}', i))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(2) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 4): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:52} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
