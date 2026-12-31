#!/usr/bin/env python3
"""Own random streams for rules version 24.   random_v24.py STREAMS SEED [--author DIR] [--pairs N] [--orders]
The base stream is that of random_v7.make (parts, reversals, limits, payments, damage) with openings at a low limit; numbered changes are then put into it at any
place: in order, late, twice, exchanged, with one, two and three numbers left out, one number with two contents, before the opening, in the window and the second of
a purchase, in the window that closes a cycle, removals and new request limits, malformed ones, and a LIMIT_SET between them.
For every stream: my invariants at every barrier; a restart at every barrier and at three; with --author DIR (the directory account-changes) the table after every TICK
and CHECKPOINT, egress and dead letters of changes_a and changes_b.  --pairs N: N streams that meet the premise of CHANGE-044, versions 7 and 24 byte for byte.
--orders: CHANGE-045, the accepted changes dealt out again."""
import sys, random, collections, struct, argparse
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
import random_v7 as base
U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def make(seed, changes=True):
    p, recs, tags = base.make(seed); z = random.Random(f'v24 mine {seed}'); p.Q = z.choice((0, 1, 2, 3, 8, 8, 8, 8, 12, 12, 40, 255)) if changes else z.choice((0, 8, 8, 255)); tags = collections.Counter()
    out = []
    for r in recs:                                          # openings that are accepted, with a limit that decides
        if r[22] == 1 and U(r, 20, 2) == 1 and U(r, 24, 8) > 99_999_999 and z.random() < .9: b = bytearray(r); b[24:32] = struct.pack('<q', z.choice((30_000, 90_000, 300_000, 99_999_999))); seal(b); r = bytes(b)
        out.append(r)
    recs = out; END = (p.START_DAY + p.DAYS) * DAY_NS; START = p.START_DAY * DAY_NS
    ts = []; last = START - DAY_NS + 1
    for r in recs:
        t = U(r, 8, 8)
        if r[22] != 1 and START <= t <= END: last = max(last, t)
        ts.append(min(max(last + 10 ** 9, START - DAY_NS), END - 1))
    new = []
    def put(i, rec): new.append((i, len(new), rec))
    opened = {a: next((i for i, r in enumerate(recs) if r[22] == 1 and U(r, 20, 2) == 1 and U(r, 16, 4) == 1 + a), 0) for a in range(p.A)}
    if changes and p.Q:
        for a in range(p.A):
            k = z.randint(0, min(p.Q, z.choice((2, 5, 8, 12)))); js = list(range(k)); mode = z.choice(('order', 'order', 'shuffled', 'gaps', 'gaps', 'random numbers', 'ahead'))
            if mode == 'random numbers': js = sorted(z.sample(range(min(p.Q, 14)), min(k, min(p.Q, 14))))
            if mode == 'gaps':
                js = []; j = -1
                while j < p.Q and len(js) < k: j += 1 + z.choice((0, 0, 1, 2, 2, 3, 3, 4)); js.append(j)
                js = [j for j in js if j < p.Q]
            pos = sorted(z.randrange(1, len(recs)) for _ in js)
            if z.random() < .35 and len(pos) > 1: w = z.randrange(len(pos)); pos = [pos[w]] * len(pos) if z.random() < .5 else [pos[w] if abs(i - w) < 2 else x for i, x in enumerate(pos)]; pos.sort()
            if mode == 'shuffled': z.shuffle(js)
            if mode == 'ahead' and js: js[z.randrange(len(js))] = min(p.Q - 1, max(js) + z.choice((1, 2, 3, 4, 9)))
            tags[mode] += 1
            for i, j in zip(pos, js):
                if z.random() < .12: i = z.randrange(0, opened[a] + 1); tags['before the opening'] += 1
                kind = z.choice((1, 1, 1, 2, 2)); value = z.choice((0, 1, 20_000, 40_000, 60_000, 90_000, 150_000, 99_999_999, z.randint(0, 200_000))) if kind == 1 else z.choice((1, 2, 3, 4, 7, 65_535, 65_535, 65_534, z.randint(1, 20)))
                t = ts[min(i, len(ts) - 1)] if i else START - DAY_NS + 5; rec = change(p, a, j, t, value, kind); put(i, rec)
                q = z.random()
                if q < .15: put(z.randrange(i, len(recs)), rec); tags['repeated'] += 1
                elif q < .30: put(z.randrange(i, len(recs)), change(p, a, j, t, max(1, value + z.choice((-1, 1, 5))) if z.random() < .6 and value < 65_000 else min(value, 65_535) or 1, kind if z.random() < .5 else 3 - kind)); tags['two contents'] += 1
                elif q < .36: bad = z.randrange(8); g = bytearray(rec); (g.__setitem__(slice(24, 32), struct.pack('<q', z.choice((-1, 10 ** 8, 65_536 if kind == 2 else 10 ** 9, 0 if kind == 2 else -5)))), g.__setitem__(68, z.choice((0, 3, 255))), g.__setitem__(69 + z.randrange(59), 1), g.__setitem__(64, U(rec, 64, 1) + 1), g.__setitem__(32, 1), g.__setitem__(slice(8, 16), struct.pack('<Q', z.choice((END, START - DAY_NS - 1)))), g.__setitem__(16, U(rec, 16, 1) ^ 1), g.__setitem__(20, z.choice((7, 9, 20, 22))))[bad]; seal(g); put(z.randrange(1, len(recs)), bytes(g)); tags['malformed'] += 1
                if z.random() < .25 and i < len(ts):                                        # a purchase of the account in the same window and second
                    tags['purchase beside'] += 1
            if z.random() < .4: i = z.randrange(1, len(recs)); put(i, limit_set(p, a, ts[i], z.choice((1, 2, 3, 5, 65_535)))); tags['LIMIT_SET'] += 1
    elif z.random() < .3:
        i = z.randrange(1, len(recs)); put(i, limit_set(p, z.randrange(p.A), ts[i], z.choice((2, 5, 65_534, 65_535))))
    if not changes and z.random() < .5:                     # kind 21 on slots that version 7 has, and slots behind both tables
        for _ in range(3): i = z.randrange(1, len(recs)); put(i, pack(0, ts[i], z.choice((0, 1, p.ledger(0), p.approval(0, 0), p.slot_count + p.A * p.Q, 2 ** 32 - 1)), z.choice((21, 21, 7)), 1, 0xA0, 500, struct.pack('<IB', 1, 1)))
    by = collections.defaultdict(list)
    for i, _, r in new: by[i].append(r)
    res = []
    for i, r in enumerate(recs): res += by.get(i, []); res.append(r)
    return p, res, tags
def play(R, p, recs, stops=(), check=False, every=False, look=None):
    m = Model(R, p); at = []; ctl = []; n = 0; bad = set(); ck = Checker()
    for r in recs:
        if look: look(m, r, None)
        o = m.apply(r)
        if look: look(m, r, o)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1; at.append(bytes(m.table))
            if check: bad |= {x[0] for x in ck.check(m)}
            if every or n in stops: m = resume(m, R)
    return m, at, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(R, p, recs, d):
    if d not in sys.path: sys.path.insert(0, d)
    import changes_check as cc
    par = dict(R=R, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, Q=p.Q)
    for name, m in (('a', cc.new_a(par)), ('b', cc.new_b(par))):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(cc.table(m)))
        yield name, ctl, (bytes(cc.table(m)), b''.join(m.egress), b''.join(m.dlq))
def counter(c):
    pre = {}
    def look(m, r, o):
        if r[22] != 1 and r[22] != TICK: return
        if o is None:
            if r[22] == TICK: pre['st'] = [m.change(a, j).state for a in range(m.p.A) for j in range(m.Q)]
            elif U(r, 20, 2) == 2 and 1 <= U(r, 64, 4) <= m.p.A: s = m.auth(U(r, 64, 4) - 1); pre['lim'] = (s.request_limit, s.cycle_requests, s.open_to_buy)
            return
        if r[22] == TICK and o == 'tick':
            i = 0
            for a in range(m.p.A):
                for j in range(m.Q):
                    x = m.change(a, j)
                    if x.state != pre['st'][i]: c[f'state {x.state}, kind {x.kind}'] += 1; c['cut that leaves nothing'] += x.state == 1 and x.kind == 1 and m.auth(a).open_to_buy < 0; c['request limit now below the count'] += x.state == 1 and x.kind == 2 and m.auth(a).cycle_requests > x.value
                    i += 1
        if o == 'accepted' and U(r, 20, 2) == 2 and 'lim' in pre:
            s = m.auth(U(r, 64, 4) - 1); c['request with the count above the limit'] += pre['lim'][1] > pre['lim'][0] > 0; c['request with less than nothing left'] += pre['lim'][2] < 0; c['request without a limit after a removal'] += pre['lim'][0] == 65535
    return look
def eligible(p, recs):
    m = Model(24, p); lo, hi = p.slot_count, p.slot_count + p.A * p.Q
    for r in recs:
        if r[22] == 1 and lo <= U(r, 16, 4) < hi: return False
        if m.apply(r) == 'accepted' and U(r, 20, 2) == 6 and U(r, 24, 8) == 65_535: return False
    return True
def one(job):
    mode, seed, d = job; c = collections.Counter(); msg = []; z = random.Random(seed)
    if mode == 'pair':
        p, recs, _ = make(seed, False); ok = eligible(p, recs); a = play(7, p, recs); b = play(24, p, recs); k = len(a[0].table)
        same = out(a[0])[1:] == out(b[0])[1:] and all(x == y[:k] and not any(y[k:]) for x, y in zip(a[2], b[2], strict=True))
        c['eligible pairs' if ok else 'pairs that are not eligible'] += 1; c[('eligible' if ok else 'not eligible') + (', equal' if same else ', differ')] += 1; c['barriers'] += len(a[1]); c['records'] += len(recs); c['pairs with a dead letter of kind 21 on an old slot or behind the table'] += ok and any(U(x, 20, 2) == 21 for x in b[0].dead)
        if ok and not same: msg.append((seed, 'CHANGE-044'))
        return c, msg
    p, recs, tags = make(seed); c.update(tags)
    m, at, ctl, bad = play(24, p, recs, check=True, look=counter(c)); c.update({'streams': 1, 'records': len(recs), 'barriers': len(at), 'dead letters': len(m.dead)})
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    x = play(24, p, recs, every=True)
    if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    if at:
        x = play(24, p, recs, stops=z.sample(range(1, len(at) + 1), min(3, len(at))))
        if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at three'))
    if mode == 'order':                                     # one content per place, dealt out again
        first = {}; rest = []
        for i, r in enumerate(recs):
            if r[22] == 1 and U(r, 20, 2) == 21: first.setdefault(U(r, 16, 4), r) if Model(24, p).apply(r) == 'accepted' else rest.append(r)
            else: rest.append(r)
        end = max((i for i, r in enumerate(rest) if r[22] == TICK), default=0); seen = None
        for _ in range(6):
            w = list(rest)
            for r in sorted(first.values(), key=lambda _: z.random()): w.insert(z.randrange(0, end), r)
            y = play(24, p, w)[0]
            if any(y.change(a, j).state == 3 for a in range(p.A) for j in range(p.Q)): c['orders with a refused change'] += 1; continue
            lim = [(y.auth(a).credit_limit, y.auth(a).request_limit) if y.auth(a).status else None for a in range(p.A)]; c['orders compared'] += 1; c['orders with an overtaken change'] += any(y.change(a, j).state == 2 for a in range(p.A) for j in range(p.Q))
            if seen is not None and lim != seen: msg.append((seed, 'CHANGE-045', seen, lim))
            seen = lim
        return c, msg
    if d:
        for name, ctl2, o in theirs(24, p, recs, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from changes_{name}', i))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); q.add_argument('--pairs', action='store_true'); q.add_argument('--orders', action='store_true'); a = q.parse_args()
    tot = collections.Counter(); bad = []; mode = 'pair' if a.pairs else 'order' if a.orders else 'run'
    with Pool(3) as pool:
        for k, (c, m) in enumerate(pool.imap_unordered(one, [(mode, s, a.author) for s in range(a.seed, a.seed + a.n)], 4)):
            tot += c; bad += m
            if k % 200 == 199: print(k + 1, len(bad), flush=True)
    for k, v in sorted(tot.items()): print(f'{k:60} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
