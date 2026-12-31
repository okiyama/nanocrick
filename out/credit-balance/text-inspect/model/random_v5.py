#!/usr/bin/env python3
"""Own random streams for rules version 5.  random_v5.py [STREAMS SEED] [--author DIR] [--all] [--edges]
Mine: V1 to V30, INV-029, VL1 to VL5 at every barrier; a run restarted from the table alone; a change 4 -> 5 at early barriers (--all: every
one) against the run at 5 throughout; a change after the first LIMIT_SET; version 4 against 5 with the records of kind 6 taken out.
--author DIR: also limit_a.py and limit_b.py of DIR on the same records: the table after every TICK and CHECKPOINT, egress, dead letters."""
import sys, random, collections, struct, bisect, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
import random_v4 as old
H = 3600 * 10 ** 9; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def six(r): return r[22] == 1 and U(r, 20, 2) == 6
EDGES = False
def make(seed, edges=None):
    """A stream of random_v4 with requests, limits and repeats put in.  Returns params, records, tags of what was aimed at."""
    z = random.Random(f'v5 {seed}'); _, p, recs = old.make(z.randrange(10 ** 9)); edges = EDGES if edges is None else edges; tags = collections.Counter()
    N = z.choice((p.N, 20, 24, 40)) if not edges else 300; q = Params(p.A, p.START_DAY, p.DAYS, N, p.I, p.RUN_TAG, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, p.HOLD_DAYS)
    if N != p.N:                                                    # approvals of the old plan move to the new one
        out = []
        for r in recs:
            r = bytearray(r)
            if r[22] == 1 and r[20] in (2, 3, 4) and U(r, 68, 4) >= p.approval(0, 0) and U(r, 68, 4) < p.slot_count:
                a, n = divmod(U(r, 68, 4) - p.approval(0, 0), p.N); r[68:72] = struct.pack('<I', q.approval(a, n))
                if r[20] != 2: r[16:20] = r[68:72]
                seal(r)
            out.append(bytes(r))
        recs = out
    p = q; t0, t1 = p.START_DAY * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS
    if z.random() < .12:                                            # one account never opened, or opened late
        cut = [r for r in recs if r[22] == 1 and r[20] == 1 and U(r, 16, 4) == 1]; recs = [r for r in recs if r not in cut]
        if cut and z.random() < .6: recs.insert(z.randrange(len(recs)), cut[0]); tags['late opening'] += 1
    pos = lambda lo=0: z.randrange(lo, len(recs) + 1); put = []
    def now(i):
        for r in reversed(recs[:i]):
            if r[22] == TICK and t0 - DAY_NS <= U(r, 8, 8) < t1: return U(r, 8, 8)
        return t0
    first = pos() if z.random() < .8 else pos(len(recs) * 2 // 3)
    top = [0, 0]
    for a in range(p.A):
        L = z.choice((1, 1, 2, 3, 4, 6, 17, 65535)); have = z.random() < .85
        if have:
            i = max(first, pos()) if z.random() < .5 else first; put.append((i, z.random(), limit_set(p, a, now(i), L)))
            for _ in range(z.choice((0, 0, 1, 2))): j = pos(i); put.append((j, z.random(), limit_set(p, a, now(j), z.choice((L, 1, 9, 65535))))); tags['second limit'] += 1
        # runs of requests, in every order the text speaks of
        n = z.randrange(0, 4); i = pos() if z.random() < .4 else max(0, first - z.randrange(12)); seen = []
        for _ in range(z.choice((0, 5, 12, 25))):
            how = z.random()
            if how < .62: k = n; n += 1
            elif how < .72 and seen: k = z.choice(seen); tags['repeated leg'] += 1
            elif how < .80: k = max(0, n - z.randint(1, 4)); tags['overtaken'] += 1
            elif how < .86: n += z.randint(1, 3); k = n; n += 1; tags['gap'] += 1
            elif how < .90: k = n + z.choice((14, 15, 16, 17, 30)); tags['near or beyond the log'] += 1
            else: k = max(0, n - z.randint(14, 20)); tags['far behind'] += 1
            if k >= N: continue
            iss = None if z.random() < .9 else 7; x = z.choice((50, 6000, 45_000, 99_999_999)) if z.random() < .3 else 50
            put.append((i, z.random() * .5 if z.random() < .1 else .5 + len(put) * 1e-6, auth_decide(p, a, k, now(i), x, iss)))
            if z.random() < .8: put.append((i, .5 + len(put) * 1e-6, auth_record(p, a, k, now(i), x, iss)))
            if z.random() < .4: put.append((min(len(recs), i + z.randrange(1, 40)), .9, clearing(p, a, k, now(min(len(recs), i + 40)), x, iss)))
            seen.append(k); i = min(len(recs), i + z.choice((0, 0, 0, 0, 1, 2, 9)))
    for _ in range(z.choice((0, 1, 3))):                            # records of kind 6 that fail one check
        i = pos(first) if z.random() < .8 else pos(); a = z.randrange(p.A); b = bytearray(limit_set(p, a, now(i), z.choice((1, 3)))); k = z.randrange(11); tags['kind 6 broken'] += 1
        if k == 0: b[24:32] = struct.pack('<q', z.choice((0, -1, 65536, 1 << 62, -1 << 63, 65536 + 3)))
        elif k == 1: b[32 + z.randrange(8)] = 1
        elif k == 2: b[64 + z.randrange(64)] = 1
        elif k == 3: b[16:20] = struct.pack('<I', z.choice((0, p.ledger(a), p.statement(a, 0), p.approval(a, 0), p.slot_count - 1)))
        elif k == 4: b[8:16] = struct.pack('<Q', z.choice((0, t0 - DAY_NS - 1, t1, 2 ** 64 - 1)))
        elif k == 5: b[44] = 0; b[40:44] = bytes(4); put.append((i, z.random(), bytes(b))); continue
        elif k == 6: put.append((i, z.random(), bytes(b[:41] + bytes([b[41] ^ 4]) + b[42:]))); continue
        elif k == 7: b[22] = z.choice((0, 2, 0xEE, 0x7F))
        elif k == 8: b[23] = z.choice((0, 1, 5, 6, 0xA1))
        elif k == 9: b[21] = 1                                      # category 262
        else: b[16:20] = struct.pack('<I', z.choice((p.slot_count, 2 ** 32 - 1)))
        seal(b); put.append((i, z.random(), bytes(b)))
    if edges:                                                       # what no example, vector or stream of the author has
        a = z.randrange(p.A)
        if z.random() < .4: put.append((0, z.random(), limit_set(p, a, z.choice((t0 - DAY_NS, t0 - 1, t0 - H)), z.choice((1, 2, 3)))))      # the day before the range
        k = z.randrange(230, 260); i = pos(first)
        for q in range(k, min(N, k + z.randrange(5, 40))): put.append((i, .5 + len(put) * 1e-6, auth_decide(p, a, q, now(i), 50))); i = min(len(recs), i + (z.random() < .1))
        for _ in range(3): i = pos(); put.append((i, z.random(), checkpoint(now(i), z.choice((1, 2, 3)))))              # an epoch that stood before
        tags['edges'] += 1
    put.sort(key=lambda e: e[:2]); out = []; j = 0
    for i in range(len(recs) + 1):
        while j < len(put) and put[j][0] <= i: out.append(put[j][2]); j += 1
        if i < len(recs): out.append(recs[i])
    if edges: out += [eos(t1), limit_set(p, 0, t0, 5), limit_set(p, 1, t0, 5), auth_decide(p, 0, 0, t0, 50), checkpoint(t1, 10 ** 6)]
    return p, out, tags
def play(p, recs, lives, mutate=(), marks=False, check=False):
    """lives: [(R, barrier number after which it ends)], last None. Returns the final model, tables at barriers, tables at control records, violations."""
    m = Model(lives[0][0], p, mutate); k = n = 0; at = []; ctl = []; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if marks and r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1; at.append(bytes(m.table))
            if check:
                bad |= {x[0] for x in ck.check(m)}
                if any(m.auth(a).window_next < m.auth(a).window_base for a in range(p.A)): bad.add('INV-029')
            while k + 1 < len(lives) and lives[k][1] == n: k += 1; m = resume(m, lives[k][0])
    return m, at, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(p, recs, R, d):
    sys.path[:0] = [d, os.path.join(d, '..', 'approval-life')] if d not in sys.path else []
    import limit_a, limit_b, check as life
    par = dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    for name, m in (('a', limit_a.Model(**par)), ('b', limit_b.Card(limit_b.Params(**{life.NAMES[k]: v for k, v in par.items()})))):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(life.table(m)))
        yield name, ctl, (bytes(life.table(m)), b''.join(m.egress), b''.join(m.dlq))
def one(job):
    seed, d, every = job; p, recs, tags = make(seed); z = random.Random(seed); c = collections.Counter(tags); msg = []
    m, at, ctl, bad = play(p, recs, [(5, None)], marks=True, check=True); c.update(streams=1, records=len(recs), barriers=len(at))
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    for a in range(p.A):
        c['accounts limited'] += m.auth(a).request_limit > 0
        for n in range(p.N): c[f'response {m.approval(a, n).response}'] += 1
    c['kind 6 dead'] += sum(r[20:22] == b'\6\0' for r in m.dead)
    if d:
        for name, ctl2, o in theirs(p, recs, 5, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, 'differs from limit_' + name, i))
    six_at = next((i for i, r in enumerate(recs) if six(r)), len(recs)); early = late = n = 0; last = 0
    for i, r in enumerate(recs):
        if r[22] == CHECKPOINT and U(r, 0, 8) > last and not (r[44] & 1 and U(r, 40, 4) != crc(r)):
            last = U(r, 0, 8); n += 1; early += i < six_at
    pick = range(1, early + 1) if every else z.sample(range(1, early + 1), min(3, early))
    for E in pick:
        x = play(p, recs, [(4, E), (5, None)]); c['changes'] += 1; t = at[E - 1]; f = lambda s, o, k: U(t, 64 * s + o, k)
        c['changes in a window'] += any(f(p.auth(a), 16, 8) for a in range(p.A)); c['changes with a payment owed'] += any(f(p.ledger(a), 32, 6) >> 43 for a in range(p.A))
        c['changes with a hold that expires later'] += any(f(p.approval(a, k), 48, 1) == 1 and m.approval(a, k).state == 4 for a in range(p.A) for k in range(p.N))
        c['changes with a late fee in the cycle'] += any(f(p.ledger(a), 58, 2) for a in range(p.A))
        if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'change differs', E))
    if early and early < len(at):
        e = sorted(z.sample(range(1, early + 1), min(3, early))); l = sorted(z.sample(range(early + 1, len(at) + 1), min(3, len(at) - early)))
        x = play(p, recs, [((4, 5)[i % 2], v) for i, v in enumerate(e)] + [(5, v) for v in l] + [(5, None)]); c['back and forth, restarts after'] += 1
        if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'back and forth differs', e, l))
        x = play(p, recs, [(4, l[0]), (5, None)]); c['changes after the first kind 6'] += 1; c['  of them other bytes'] += x[1] != at or out(x[0]) != out(m)
    rest = [r for r in recs if not six(r)]; x, y = play(p, rest, [(4, None)]), play(p, rest, [(5, None)])
    if x[1] != y[1] or out(x[0]) != out(y[0]): msg.append((seed, '4 and 5 differ without kind 6'))
    x = play(p, recs, [(4, None)]); n4 = sum(1 for a, b in zip(x[1], at) if a == b)
    if x[1][:early] != at[:early]: msg.append((seed, 'SWITCH-001'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=500); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); q.add_argument('--all', action='store_true'); q.add_argument('--edges', action='store_true'); a = q.parse_args()
    EDGES = a.edges; tot = collections.Counter(); bad = []
    with Pool(4) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author, a.all) for s in range(a.seed, a.seed + a.n)], 4): tot += c; bad += m
    for k, v in tot.items(): print(f'{k:42} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
