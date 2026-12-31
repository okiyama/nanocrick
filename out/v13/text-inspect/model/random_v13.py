#!/usr/bin/env python3
"""Own random streams for rules version 13.  random_v13.py [STREAMS SEED] [--author DIR]
An account has purchases; each is a story aimed at one hard place: a first request (estimate or final) and requests that extend it, with parts and
reversals under any of their numbers, at moments chosen from the ends of the terms, the longest life, the windows of the requests, and just beside them.
For every stream: the invariants at every barrier; a restart from the table alone at every barrier; with --author DIR both of the author's models on the
same records: the whole table (held, posted, free credit of every account among it) after every TICK and CHECKPOINT, egress, dead letters."""
import sys, random, collections, struct, argparse
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
S = 10 ** 9; H = 3600 * S; M = 99_999_999
STORIES = ('extended in time', 'extended after the end', 'extension before its first record', 'extension first of all', 'same extension twice', 'for nothing', 'for nothing, nothing open',
           'declined for credit', 'after a final part', 'after reversal to zero', 'claim before the extension', 'chain', 'at the greatest amount', 'two that stand', 'claims under all numbers',
           'reversals under all numbers', 'late claims', 'final one extended', 'declined first', 'longest life', 'one window', 'reversal of an ended one, then anew', 'plain estimate', 'plain final')
def make(seed):
    z = random.Random(f'v13 mine {seed}'); tags = collections.Counter()
    A = z.randint(1, 2); D = z.choice((8, 14, 20, 35, 35)); hold = z.randint(1, 4); est = z.randint(1, 7); life = z.choice((max(1, est - 1), est, est + 1, est + 2, 2 * est, 90))
    start = z.choice((21184, 21200, 21239, 20878)) + z.randrange(20); N = z.choice((6, 9, 17, 24))
    p = Params(A, start, D, N, z.randint(1, 3), z.randrange(1, 2 ** 63), z.choice((0, 3000)), z.choice((0, 4100)), hold, est, life)
    P = z.choice((6, 6, 12, 24)); t0 = start * DAY_NS; end = t0 + D * DAY_NS; out = []; seq = 0
    def put(t, rec, rank=1):
        nonlocal seq; seq += 1; out.append((min(max(t, t0), end - S) if rank == 1 else t, rank, seq, rec))
    t = t0; k = 0
    while t <= end:
        k += 1
        if t in (t0, end) or z.random() > .03 or t % DAY_NS == 0 and z.random() > .3: put(t, tick(t, k), -2)
        if t % DAY_NS == 0: put(t, checkpoint(t, (t - t0) // DAY_NS + 1), -1)
        t += P * H
    q = lambda t: (t // (P * H) + 1) * P * H
    up = lambda t: -(-t // DAY_NS) * DAY_NS
    near = lambda t: t + z.choice((-P * H - 1, -P * H + 1, -H, -1, 0, 1, H, P * H + 1, z.randrange(-30, 30) * H))
    for a in range(A):
        limit = z.choice((60_000, 5_000_000, M, M, M)); put(t0 + 1, account_open(p, a, t0 + 1, limit, z.randint(1, 28)))
        if z.random() < .3: x = t0 + z.randrange(D * 24) * H; put(x, limit_set(p, a, x, z.choice((2, 3, 5))))
        for m in range(z.choice((0, 0, 1, 3))): x = t0 + z.randrange(D * 86400) * S; put(x, payment(p, a, m, x, z.choice((z.randint(1, 60000), M))))
        reqs = []; later = []                                                   # request: dict(t, kind, x, first, split, lose)
        while len(reqs) < N:
            st = z.choice(STORIES); tags[st] += 1; big = limit == M
            x = z.choice((z.randint(1, 60000), z.randint(2, 9), 30000, 30000)); b = t0 + 2 + z.randrange(max(1, (D - 3) * 86400)) * S
            new = lambda t, kind, x, first=None, **k: (reqs.append(dict(t=min(max(t, t0 + 2), end - S), kind=kind, x=min(M, x), first=first, **k)), reqs[-1])[1]
            C = lambda r, t, x, k=0, more=0: later.append((r, t, 'c', max(1, min(M, x)), k, more)); R = lambda r, t, x: later.append((r, t, 'r', max(1, min(M, x))))
            term = est * DAY_NS; ks = z.sample(range(32), 32); add = lambda: z.choice((0, 0, 1, x // 3 + 1, x)); f = z.randint(0, 1)
            if st == 'plain final': r = new(b, 0, x); C(r, near(up(q(b) + hold * DAY_NS)), x, ks[0], f); continue
            if st == 'plain estimate': r = new(b, 1, x); C(r, near(up(q(b) + min(est, life) * DAY_NS)), z.choice((x, x // 2, x + 1)), ks[0], f); z.random() < .4 and C(r, near(up(q(b) + est * DAY_NS)) + DAY_NS, 5, ks[1], 1); continue
            root = 0 if st == 'final one extended' or z.random() < .12 else 1
            if st in ('at the greatest amount', 'two that stand') and big: x = z.choice((M, M - 1, M - 2, 50_000_000))
            if st == 'declined first': x = min(M, limit + 1) if not big else x
            r = new(b, root, x); T = term if root else hold * DAY_NS; e1 = up(q(b) + T); le = up(up(q(b)) + life * DAY_NS); inside = lambda: b + z.randrange(1, max(2, (e1 - b) // S)) * S
            if st in ('extended in time', 'final one extended', 'declined first'):
                v = r; tt = b
                for i in range(z.randint(1, 3)): tt = z.choice((inside(), near(e1))) if i == 0 else tt + z.randrange(1, est * 86400) * S; v = new(tt, 2, add(), z.choice((r, r, v)))
                for i in range(z.randint(0, 3)): C(r, z.choice((tt + H, near(up(q(tt) + term)), inside())), z.choice((x, x // 2, x // 3, 2 * x)), ks[i], z.randint(0, 1))
                z.random() < .3 and R(r, tt + 3 * H, z.choice((x, x // 2, 1)))
            elif st in ('extended after the end', 'late claims'):
                if z.random() < .6: C(r, z.choice((inside(), near(e1))), x // 3, ks[0], z.choice((1, 1, 1, 0)))
                tt = e1 + z.randrange(-P, 50) * H + 1; v = new(tt, 2, z.choice((x, x, x + 7, x // 2, 0)), r)
                if st == 'late claims': C(r, near(q(tt)), x, ks[1], 1); C(z.choice((r, v)), up(q(tt) + term) + z.randrange(40) * H, z.choice((5, x)), ks[2], f)
                else: C(z.choice((r, r, v)), tt + z.randrange(1, est * 24 + 30) * H, z.choice((x, x - x // 3, x - x // 3 + 1)), ks[3], f)
                z.random() < .3 and R(z.choice((r, v)), tt + 5 * H, z.choice((x, x // 2, 1)))
            elif st == 'extension before its first record': r['split'] = z.randrange(1, 4) * P * H; v = new(b + H, 2, add(), r); z.random() < .5 and C(z.choice((r, v)), b + z.randrange(1, 60) * H, x, ks[0], f); z.random() < .3 and R(v, b + 9 * H, 3)
            elif st == 'extension first of all': r['lose'] = z.choice((2, 3, 5)); v = new(b + z.randrange(1, 90) * H, 2, z.choice((x, 0, 4)), r); C(z.choice((r, v)), near(q(v['t'])), z.choice((x, x // 2)), ks[0], f); z.random() < .5 and C(r, near(q(v['t'])) + 9 * H, 2, ks[1], f)
            elif st == 'same extension twice': tt = inside(); v = new(tt, 2, add(), r); v['again'] = z.randrange(0, 60) * H; C(r, tt + 40 * H, x, ks[0], f)
            elif st == 'for nothing': v = new(z.choice((inside(), near(e1))), 2, 0, r); z.random() < .5 and new(near(up(q(v['t']) + term)), 2, 0, r); C(r, near(up(q(v['t']) + term)), x, ks[0], f)
            elif st == 'for nothing, nothing open':
                w = z.randrange(4)
                if w == 0: C(r, b + 1, x, ks[0], f)
                elif w == 1: R(r, b + 1, x)
                elif w == 2: r['lose'] = 5
                v = new(b + (P + 1) * H if w < 3 else e1 + H, 2, 0, r); z.random() < .6 and C(z.choice((r, v)), v['t'] + 20 * H, 3, ks[1], f); z.random() < .5 and new(v['t'] + 30 * H, 2, x, r)
            elif st == 'declined for credit': v = new(z.choice((inside(), near(e1))), 2, z.choice((M, limit if limit < M else M)), r); C(z.choice((r, v)), v['t'] + z.randrange(1, 70) * H, x, ks[0], f); z.random() < .5 and new(v['t'] + 9 * H, 2, 0, z.choice((r, v)))
            elif st == 'after a final part': u = inside(); C(r, u, z.choice((x, x // 2)), ks[0], 0); v = new(u + z.choice((0, 1, P * H, 40 * H)), 2, add(), r); z.random() < .5 and C(z.choice((r, v)), v['t'] + 9 * H, z.choice((3, x)), ks[1], f)
            elif st == 'after reversal to zero': u = inside(); R(r, u, x); v = new(u + z.choice((0, 1, P * H, 40 * H)), 2, z.choice((x, 0, 3)), r); z.random() < .7 and C(z.choice((r, v)), v['t'] + z.randrange(60) * H, z.choice((3, x)), ks[1], f)
            elif st == 'claim before the extension': u = inside(); v = new(u, 2, add(), r); v['split'] = z.randrange(0, 3) * P * H; C(v, u - z.choice((1, 1, P * H, 30 * H)), z.choice((x, x // 2, 2)), ks[0], f); z.random() < .5 and C(r, u + 9 * H, x // 2, ks[1], f); z.random() < .3 and R(v, u - 2, 2)
            elif st == 'chain':
                v = r; tt = b
                for i in range(z.randint(2, 4)): tt += z.randrange(1, est * 26) * H; v = new(tt, 2, add(), v)
                C(z.choice((r, v)), tt + 9 * H, x, ks[0], f); z.random() < .5 and C(v, tt + 50 * H, 2, ks[1], f)
            elif st == 'at the greatest amount':
                for i in range(z.randint(1, 3)): v = new(b + z.randrange(1, est * 26) * H, 2, z.choice((0, 1, 2, 3, M - x, M - x + 1)), r)
                C(r, near(e1), z.choice((x, M)), ks[0], f); C(v, near(e1) + 3 * H, 2, ks[1], f)
            elif st == 'two that stand':
                for i in range(2): v = new(b + z.randrange(1, est * 26) * H, 2, z.choice((x, 2, M)), r)
                z.random() < .5 and new(b + z.randrange(20, 90) * H, 2, z.choice((0, 1)), v); C(r, near(e1), x, ks[0], 1); C(z.choice((r, v)), near(e1) + H, x, ks[1], f); R(z.choice((r, v)), near(e1), z.choice((3, x)))
            elif st in ('claims under all numbers', 'reversals under all numbers'):
                g = [r] + [new(z.choice((inside(), near(e1))), 2, add(), r) for _ in range(z.randint(1, 3))]
                for i in range(z.randint(1, 5)):
                    g1 = z.choice(g); (C(g1, near(e1), z.choice((x, x // 3, 2)), ks[i], z.choice((1, 1, 0))) if st[0] == 'c' or z.random() < .3 else R(g1, near(e1), z.choice((x, x // 2, 2, 2 * x))))
            elif st == 'longest life':
                tt = b
                while tt < le + 2 * DAY_NS and len(reqs) < N: tt = min(near(up(q(tt) + term)) - P * H, le + 3 * DAY_NS) if z.random() < .6 else tt + z.randrange(1, est * 24) * H; new(tt, 2, z.choice((0, 0, x)), r)
                C(r, near(le), z.choice((x, x // 2)), ks[0], f)
            elif st == 'one window':
                u = z.choice((b, inside(), e1 - H, e1 + H, le - H)); w = u // (P * H) * P * H; m = lambda: w + z.randrange(1, P * 3600) * S
                v = new(m(), 2, add(), r); z.random() < .5 and new(m(), 2, add(), z.choice((r, v)))
                for i in range(z.randint(1, 3)): z.random() < .7 and C(z.choice((r, v)), m(), z.choice((x, x // 2, 1, x + 1)), ks[i], z.randint(0, 1))
                z.random() < .5 and R(z.choice((r, v)), m(), z.choice((x, x // 2, 1)))
            elif st == 'reversal of an ended one, then anew':
                z.random() < .3 and C(r, inside(), x // 4, ks[0], 1); R(r, e1 + z.randrange(-P, 20) * H, z.choice((x, x // 2))); v = new(e1 + z.randrange(0, 60) * H, 2, z.choice((x, x + 4)), r)
                C(r, v['t'] + z.randrange(-10, 40) * H, z.choice((x, x // 2)), ks[1], f)
        reqs = sorted(reqs, key=lambda r: r['t'])
        for n, r in enumerate(reqs): r['n'] = n
        for r in reqs[:N]:
            n = r['n']; fi = r['first']['n'] if r['first'] else 0; w = z.random()
            if r['first'] and w < .03: fi = z.choice((n, z.randrange(max(1, n)), N, N + 3))
            tr = r['t'] + r.get('split', 0); lose = r.get('lose', 0)
            d, e = leg(DECIDE, p, a, n, r['t'], r['x'], r['kind'], fi), leg(RECORD, p, a, n, tr, r['x'], r['kind'], fi)
            if z.random() < .02: e = leg(RECORD, p, a, n, tr, max(1, r['x']), z.choice((0, 1, 2)), z.choice((0, fi)))   # legs that disagree
            if lose in (0, 3): put(r['t'], d)
            if lose in (0, 2): put(tr, e)
            if 'again' in r: put(r['t'] + r['again'], d); put(r['t'] + r['again'], e)
        for r, t, *w in later:
            if r['n'] >= N: continue
            put(t, part(p, a, r['n'], min(max(t, t0), end - S), w[1], w[2], w[3]) if w[0] == 'c' else reversal(p, a, r['n'], min(max(t, t0), end - S), w[1]))
    out.sort(key=lambda e: e[:3]); recs = [e[3] for e in out]
    if z.random() < .4:
        for _ in range(z.randint(1, 6)):
            i = z.randrange(1, len(recs)); r = recs[i]; w = z.randrange(4); tags['damage'] += 1
            if r[22] != 1: continue
            if w == 0: recs.insert(z.randrange(i, len(recs)), r)
            elif w == 1:
                j = z.randrange(1, len(recs))
                if recs[j][22] == 1: recs[i], recs[j] = recs[j], recs[i]
            elif w == 2: recs.pop(i)
            else:
                b = bytearray(r); o = z.choice((80, 95, 96, 97, 97, 97, 98, 98, 99, 100, 127, 24, 68)); b[o] ^= z.choice((1, 2, 3, 128)); z.random() < .85 and seal(b); recs[i] = bytes(b)
    return p, recs + [eos(end)], tags
def play(R, p, recs, check=False, every=False):
    m = Model(R, p); ctl = []; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            if check: bad |= {x[0] for x in ck.check(m)}
            if every: m = resume(m, R)
    return m, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def par(R, p): return dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, ESTIMATE_DAYS=p.ESTIMATE_DAYS, ESTIMATE_LIFE_DAYS=p.ESTIMATE_LIFE_DAYS)
def theirs(R, p, recs, d):
    if d not in sys.path: sys.path.insert(0, d)
    import kinds_check as kc
    for name, m in (('a', kc.new_a(par(R, p))), ('b', kc.new_b(par(R, p)))):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(kc.table(m)))
        yield name, ctl, (bytes(kc.table(m)), b''.join(m.egress), b''.join(m.dlq))
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter({'story ' + k: v for k, v in tags.items()}); msg = []
    m, ctl, bad = play(13, p, recs, check=True); c.update({'streams': 1, 'records': len(recs), 'steps and barriers compared': len(ctl), 'dead letters': len(m.dead)})
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    for a in range(p.A):
        for n in range(p.N):
            q = m.approval(a, n)
            if q.legs or q.response: c[f'end state {q.state} flags {q.flags}'] += 1
        c['purchases of two or more'] += sum(len(v) > 1 for v in m.purchases(a).values())
    x = play(13, p, recs, every=True)
    if x[1] != ctl or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    if d:
        for name, ctl2, o in theirs(13, p, recs, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from kinds_{name}', i, [x == y for x, y in zip(o, out(m))]))
    return c, msg
if __name__ == '__main__':
    g = argparse.ArgumentParser(); g.add_argument('n', nargs='?', type=int, default=400); g.add_argument('seed', nargs='?', type=int, default=0); g.add_argument('--author'); g.add_argument('-j', type=int, default=2); a = g.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(a.j) as pool:
        for i, (c, m) in enumerate(pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 2)):
            tot += c; bad += m
            if m: print(m, flush=True)
    for k, v in sorted(tot.items()): print(f'{k:52} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:30]]
