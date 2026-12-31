#!/usr/bin/env python3
"""Own random streams for rules version 7.  random_v7.py [STREAMS SEED] [--author DIR] [--plain]
A small calendar (1 to 3 accounts, 6 to 70 days, a TICK every 6, 12 or 24 hours, holds of 1 to 9 days). Each approval draws a story aimed at one hard place;
the amounts sit on, one below and one above what the approval stands at. Then records are repeated, exchanged, dropped or damaged.
Mine, for every stream: the invariants at every barrier; a restart from the table alone at every barrier together and at three barriers singly.
--plain: only single final clearings and no reversal: 5 against 7 byte for byte but for `parts` and bit 3 of `legs`.
--author DIR: parts_a.py and parts_b.py of DIR on the same records: the table after every TICK and CHECKPOINT, egress, dead letters."""
import sys, random, collections, struct, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
S = 10 ** 9; H = 3600 * S; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
STORIES = ('one final', 'parts to the cent', 'parts one cent short', 'parts one cent over', 'part in the last window', 'part after expiry', 'reversal all', 'reversal in steps',
           'reversal too much', 'reversal after final', 'reversal after expiry', 'number used twice', 'overtaken part', 'two finals', 'part before request', 'reversal before request',
           'exact after reversal', 'never', 'thirty-two', 'late on declined', 'reversal and part in one window', 'two steps two purchases', 'across the cycle')
def make(seed, plain=False):
    z = random.Random(f'v7 mine {seed}'); tags = collections.Counter()
    A = z.randint(1, 3); D = z.choice((6, 9, 14, 35, 35, 70)); hold = z.randint(1, min(9, D)); start = z.choice((21184, 21200, 21239, 20878)) + z.randrange(20)
    N = z.choice((6, 9, 17, 24)); p = Params(A, start, D, N, z.randint(1, 3), z.randrange(1, 2 ** 63), z.choice((0, 3000)), z.choice((0, 4100)), hold)
    P = z.choice((6, 6, 12, 24)); t0 = start * DAY_NS; end = t0 + D * DAY_NS; out = []; seq = 0
    def put(t, rec, rank=1): 
        nonlocal seq; seq += 1; out.append((min(max(t, t0), end - S) if rank == 1 else t, rank, seq, rec))
    t = t0; k = 0
    while t <= end:
        k += 1
        if t == t0 or t == end or z.random() > .03 or t % DAY_NS == 0 and z.random() > .3: put(t, tick(t, k), -2)
        if t % DAY_NS == 0: put(t, checkpoint(t, (t - t0) // DAY_NS + 1), -1)
        t += P * H
    q = lambda t: (t // (P * H) + 1) * P * H                             # the TICK that ends the window of t
    for a in range(A):
        limit = z.choice((90_000, 5_000_000, 10 ** 10, 10 ** 10)); od = z.choice((0, 0, 1)); cd = z.randint(1, 28)
        put(t0 + od * DAY_NS + 1, account_open(p, a, t0 + od * DAY_NS + 1, limit, cd))
        if z.random() < .35: x = t0 + z.randrange(D * 24) * H; put(x, limit_set(p, a, x, z.choice((1, 2, 3, 5)))); tags['limit'] += 1
        for m in range(z.choice((0, 0, 1, 3))): x = t0 + z.randrange(D * 86400) * S; put(x, payment(p, a, m, x, z.randint(1, 60000))); tags['payment'] += 1
        n = 0; tt = sorted(t0 + od * DAY_NS + 2 + z.randrange(max(1, (D - od) * 86400 - 10)) * S for _ in range(z.randint(1, N)))
        for t in tt:
            if n >= N: break
            x = z.choice((z.randint(1, 60000), z.randint(2, 9), 30000, 99_999_999 if limit > 10 ** 9 else 500)); st = z.choice(STORIES if not plain else ('one final', 'never', 'one final', 'one over'))
            tags[st] += 1; t = min(t, end - S); put(t, auth_decide(p, a, n, t, x))
            split = z.random() < .06; tr = t if not split else t + P * H; rec = auth_record(p, a, n, tr, x)
            if z.random() > .03: put(tr, rec)
            conf = q(tr); C = lambda t, x, k=0, more=0: put(t, part(p, a, n, min(max(t, t0), end - S), max(1, min(x, 99_999_999)), k, more)); R = lambda t, x: put(t, reversal(p, a, n, min(max(t, t0), end - S), max(1, min(x, 99_999_999))))
            dayend = lambda t: -(-t // DAY_NS) * DAY_NS
            exp = dayend(conf + hold * DAY_NS)                               # the TICK at which the hold ends
            soon = lambda: t + z.randrange(1, max(2, hold * 86400)) * S
            ks = z.sample(range(32), 32)
            def cut(total, m):
                m = min(m, total); c = sorted(z.sample(range(1, total), m - 1)) if m > 1 else []; return [b - a for a, b in zip([0] + c, c + [total])]
            if st == 'one final': C(soon(), x if z.random() < .8 else max(1, x - z.randint(0, x // 2)))
            elif st == 'one over': C(z.choice((soon(), exp + H)), x + 1)
            elif st in ('parts to the cent', 'parts one cent short', 'parts one cent over', 'thirty-two'):
                tot = x + {'parts one cent short': -1, 'parts one cent over': 1}.get(st, 0)
                if tot < 1: tot = 1
                m = min(32, tot) if st == 'thirty-two' else z.randint(1, 5); ps = cut(tot, m)
                for i, v in enumerate(ps): C(soon(), v, ks[i], int(i < len(ps) - 1 or z.random() < .5))
            elif st == 'part in the last window': C(exp - z.randrange(1, P * 3600) * S, max(1, x // 2), ks[0], 1); z.random() < .5 and C(exp + H, 7, ks[1], z.randint(0, 1))
            elif st == 'part after expiry': C(soon(), max(1, x // 3), ks[0], 1); C(exp + z.randrange(30) * H, z.choice((x, x - x // 3, x - x // 3 + 1, 5)), ks[1], z.randint(0, 1)); z.random() < .4 and C(exp + 40 * H, 9, ks[2], 1)
            elif st == 'reversal all': R(soon(), x); z.random() < .4 and C(soon(), z.choice((x, 1)), ks[0], z.randint(0, 1))
            elif st == 'reversal in steps':
                v = sorted(z.randint(1, x) for _ in range(3)); ts = sorted(soon() for _ in range(3)); z.random() < .4 and z.shuffle(ts)
                for i, y in zip(ts, v): R(i, y)
                z.random() < .5 and R(ts[0], v[0]); C(soon(), max(1, x - v[2] + z.choice((-1, 0, 1))), ks[0], z.randint(0, 1))
            elif st == 'reversal too much': C(soon(), max(1, x // 4), ks[0], 1); R(soon(), x + z.choice((1, 10 ** 6))); z.random() < .5 and C(soon(), 3, ks[1], 1)
            elif st == 'reversal after final': u = soon(); C(u, max(1, x - 2), ks[0], 0); R(u + z.randrange(200) * H, z.choice((1, 2, 3, x)))
            elif st == 'reversal after expiry': R(exp + z.randrange(-P, 40) * H, z.randint(1, x)); z.random() < .7 and C(exp + z.randrange(-P, 60) * H, x, ks[0], 1)
            elif st == 'number used twice':
                u = soon(); y = max(1, x // 2); C(u, y, ks[0], z.randint(0, 1)); C(u + z.randrange(60) * H, z.choice((y, y + 1, x)), ks[0], z.randint(0, 1)); z.random() < .5 and C(soon(), max(1, x - y), ks[1], z.randint(0, 1))
            elif st == 'overtaken part': u = soon(); y = max(1, x // 3); C(u, max(1, x - y), ks[0], 0); C(u + z.randrange(0, 50) * H + 1, y, ks[1], 1)
            elif st == 'two finals': u = soon(); C(u, max(1, x // 2), ks[0], 0); C(u + z.choice((0, 1, 3, 30)) * H, max(1, x // 3), ks[1], 0)
            elif st == 'part before request': C(t - z.randrange(1, 40) * H, z.choice((x, max(1, x // 2))), ks[0], z.randint(0, 1)); C(soon(), max(1, x // 2), ks[1], z.randint(0, 1))
            elif st == 'reversal before request': R(t - z.randrange(1, 40) * H, z.choice((x, max(1, x // 2), x + 1))); z.random() < .6 and C(soon(), max(1, x - x // 2), ks[0], 1)
            elif st == 'exact after reversal': y = z.randint(1, x); R(soon(), y); C(soon(), max(1, x - y), ks[0], 1)
            elif st == 'late on declined': C(soon(), x, ks[0], 1); C(soon(), x, ks[1], 1); R(soon(), 1)
            elif st == 'reversal and part in one window': u = soon(); w = q(u) - H; C(w, max(1, x // 2), ks[0], 1); R(w, x - x // 2 + z.choice((-1, 0, 1)))
            elif st == 'two steps two purchases': u = soon(); C(u, max(1, x // 4), ks[0], 1); C(u, max(1, x // 4), ks[1], 1); C(q(u) + 1, max(1, x // 4), ks[2], 1)
            elif st == 'across the cycle': 
                for i, v in enumerate(cut(x, 3)): C(t + i * hold * 86400 // 3 * S, v, ks[i], 1)
            n += 1
            if z.random() < .02: n += 1
    out.sort(key=lambda e: e[:3]); recs = [e[3] for e in out]
    if z.random() < .6:                                                      # damage
        for _ in range(z.randint(1, 6)):
            i = z.randrange(1, len(recs)); r = recs[i]; w = z.randrange(5); tags['damage'] += 1
            if r[22] != 1: continue
            if w == 0: recs.insert(z.randrange(i, len(recs)), r)
            elif w == 1: j = z.randrange(1, len(recs)); recs[j][22] == 1 and recs.__setitem__(slice(None), [recs[j] if k == i else recs[i] if k == j else y for k, y in enumerate(recs)])
            elif w == 2: recs.pop(i)
            elif w == 3 and U(r, 20, 2) in (4, 8) and not plain:
                b = bytearray(r); o = z.choice((80, 81, 82, 127, 32, 23, 21, 68, 64, 8)); b[o] ^= z.choice((1, 2, 32, 128)); z.random() < .8 and seal(b); recs[i] = bytes(b); tags['damaged part or reversal'] += 1
            elif w == 4 and U(r, 20, 2) in (4, 8): b = bytearray(r); b[24:32] = struct.pack('<q', z.choice((0, -1, 10 ** 8, 99_999_999, 1 << 40))); seal(b); recs[i] = bytes(b)
    return p, recs + [eos(end)], tags
def play(R, p, recs, stops=(), check=False, every=False):
    m = Model(R, p); at = []; ctl = []; n = 0; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1; at.append(bytes(m.table))
            if check: bad |= {x[0] for x in ck.check(m)}
            if every or n in stops: m = resume(m, R)
    return m, at, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(R, p, recs, d):
    if d not in sys.path: sys.path.insert(0, d); sys.dont_write_bytecode = True
    import parts_check as pc
    par = dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    for name, m in (('a', pc.new_a(par)), ('b', pc.new_b(par))):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(pc.table(m)))
        yield name, ctl, (bytes(pc.table(m)), b''.join(m.egress), b''.join(m.dlq))
def one(job):
    seed, d, plain = job; p, recs, tags = make(seed, plain); c = collections.Counter(tags); msg = []; z = random.Random(seed)
    m, at, ctl, bad = play(7, p, recs, check=True); c.update({'streams': 1, 'records': len(recs), 'barriers': len(at), 'dead letters': len(m.dead)})
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    for a in range(p.A):
        for n in range(p.N):
            q = m.approval(a, n)
            if q.legs or q.response: c[f'end state {q.state} flags {q.flags}'] += 1
    x = play(7, p, recs, every=True)
    if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    if at:
        x = play(7, p, recs, stops=z.sample(range(1, len(at) + 1), min(3, len(at))))
        if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at three'))
    if plain:
        y = play(5, p, recs); c['pairs 5 and 7'] += 1
        def f(t):
            t = bytearray(t)
            for a in range(p.A):
                for n in range(p.N): i = 64 * p.approval(a, n); t[i] &= ~8; t[i + 24:i + 28] = bytes(4)
            return bytes(t)
        if [f(t) for t in ctl] != y[2] or out(m)[1:] != out(y[0])[1:]: msg.append((seed, '5 and 7 differ'))
    else:                                                                    # the same records under versions 4, then 5: parts and reversals on both sides of the change
        k = next((i for i, r in enumerate(recs) if r[22] == 1 and U(r, 20, 2) == 6), len(recs)); e = sum(1 for r in recs[:k] if r[22] == CHECKPOINT)
        if e:
            w = Model(4, p); cut_ = z.randint(1, e); n = 0
            for r in recs:
                if w.apply(r) == 'checkpoint':
                    n += 1
                    if n == cut_: w = resume(w, 5)
            v = play(5, p, recs)[0]; c['changes 4 to 5 over parts and reversals'] += 1
            if out(w) != out(v): msg.append((seed, '4 to 5'))
    if d:
        for R, base in ((7, (ctl, out(m))),) + (((5, None),) if seed % 5 == 0 else ()):
            if base is None: y = play(5, p, recs); base = y[2], out(y[0])
            for name, ctl2, o in theirs(R, p, recs, d):
                i = next((i for i, (x, y) in enumerate(zip(base[0], ctl2)) if x != y), None)
                if i is not None or o != base[1]: msg.append((seed, f'differs from parts_{name} at R {R}', i))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=400); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); q.add_argument('--plain', action='store_true'); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(4) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author, a.plain) for s in range(a.seed, a.seed + a.n)], 4): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:42} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
