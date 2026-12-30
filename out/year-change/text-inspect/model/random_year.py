#!/usr/bin/env python3
"""Own random changed years.  random_year.py N SEED [--author DIR]
Each stream: the invariants with the bounds of SWITCH-072..075 at every barrier; restarts at every barrier; the first part against an ordinary run of the
older version; the whole year where SWITCH-068/-069 speak; what the network's number is before the levelling; what a closed E approves that the whole year
does not; with DIR the author's two models: the table after every TICK and CHECKPOINT, both outputs, restarts at every barrier."""
import sys, os, random, collections, struct, argparse
from multiprocessing import Pool
from yearmodel import *
import random_v6 as v6, random_v5 as v5
PRIOR, OWN = 3, 1                                                       # RUN_TAG of v5.make is kept as the second part's
def make(seed):
    z = random.Random(f'year {seed}'); s = z.randrange(10 ** 9); tags = collections.Counter()
    pair = (5, 6) if z.random() < .75 else (4, 5)
    if pair == (5, 6): p, recs, _ = v6.make(s)
    else: p, recs, _ = v5.make(s, edges=False)
    recs = [r for r in recs if r[22] != EOS]
    ts = [i for i, r in enumerate(recs) if r[22] == TICK]
    how = z.random()
    if ts and how < .6: at = z.choice(ts) + 1; tags['E behind a TICK'] += 1            # mostly closed
    else: at = z.randrange(len(recs) + 1); tags['E anywhere'] += 1
    first, second = recs[:at], recs[at:]
    if z.random() < .7:                                                  # nothing that the older version rejects for the newer one's sake
        tags['tidy first part'] += 1; f = []
        for r in first:
            c = U(r, 20, 2)
            if r[22] == 1 and c == (7 if pair[0] == 5 else 6): continue
            if pair[0] == 5 and r[22] == 1 and c in (2, 3) and any(r[80:84]) and not any(r[84:]) and U(r, 40, 4) == crc(r): r = bytearray(r); r[80:84] = bytes(4); seal(r); r = bytes(r)
            f.append(r)
        first = f
    dec = [r for r in first if r[22] == 1 and U(r, 20, 2) == 2 and U(r, 40, 4) == crc(r) and p.approval(0, 0) <= U(r, 68, 4) < p.slot_count]
    put = []
    if dec and z.random() < .7:
        for _ in range(z.choice((1, 2, 3, 6, 10))):
            r = bytearray(z.choice(dec[-15:])); a, n = divmod(U(r, 68, 4) - p.approval(0, 0), p.N); w = z.random()
            if w < .25: n = max(0, n - z.randint(1, 3)); tags['a lower number behind E'] += 1
            elif w < .4: n = min(p.N - 1, n + z.randint(1, 18)); tags['a higher number behind E'] += 1
            else: tags['a repeat behind E'] += 1
            r[68:72] = struct.pack('<I', p.approval(a, n))
            if pair[1] == 6: r[80:84] = struct.pack('<I', z.choice((2 ** 32 - 1, 2 ** 32 - 1, 2 ** 32 - 1, 0)))
            if z.random() < .3: r[24:32] = struct.pack('<q', z.choice((1, 100, 6000, 20000)))
            seal(r); put.append(bytes(r))
            if z.random() < .4: b = bytearray(r); b[20] = 3; b[16:20] = b[68:72]; seal(b); put.append(bytes(b))
    if z.random() < .3: put.insert(z.randrange(len(put) + 1), tick(z.choice((0, (p.START_DAY - 1) * DAY_NS, (p.START_DAY + p.DAYS) * DAY_NS + 1)))); tags['an ignored TICK in front'] += 1
    if z.random() < .25:
        for _ in range(z.randrange(1, 30)):
            k = next((i for i, r in enumerate(second) if r[22] == TICK), None)
            if k is None: break
            del second[k]
        tags['TICKs missing behind E'] += 1
    if z.random() < .15: put.insert(z.randrange(len(put) + 1), checkpoint(0, 9)); tags['a CHECKPOINT in front'] += 1
    x = v6.number(first + [checkpoint(0, 1)]); E = U(x[-1], 0, 8)
    rest = v6.number([checkpoint(0, 1)] * E + put + second)[E:]
    if z.random() < .2: rest.insert(z.randrange(min(6, len(rest)) + 1), checkpoint(0, z.randint(1, E))); tags['an old epoch behind E'] += 1
    return pair, p, x + rest, E, tags
def play(pair, p, recs, E, restart=False, check=False, mutate=(), make_year=Year):
    y = make_year(pair[0], pair[1], p, E, PRIOR, mutate); ctl = []; bad = set(); ck = YearChecker(); info = collections.Counter()
    for r in recs:
        st = y.stretch; o = y.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(y.m.table))
        if o == 'E' and check:
            m = Model(pair[0], y.p); m.table[:] = y.m.table; y.closed = all(y.m.auth(a).window_base == y.m.auth(a).window_next for a in range(p.A))
        if y.stretch:
            for a in range(p.A):
                if y.m.auth(a).network_next > y.m.auth(a).window_next: bad.add('network above window')
        if o == 'checkpoint':
            info['barriers after E' if y.part == 2 else 'barriers before E'] += 1
            if y.stretch: info['barriers in the stretch'] += 1; info['of them VS1 unequal'] += any(y.m.auth(a).network_next != y.m.auth(a).window_next for a in range(p.A))
            if check: bad |= {b[0] for b in ck.check(y.m, y)}
        if o == 'E' and check: pass
        if restart and o in ('checkpoint', 'E'): st = y.stretch; y.restart()
    return y, ctl, bad, info
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def codes(m):
    p = m.p; return {(a, n): m.approval(a, n).response for a in range(p.A) for n in range(p.N)}
def cut(t, p, tagged=True, net=False):
    t = bytearray(t)
    if tagged: t[:8] = bytes(8)
    if net:
        for a in range(p.A): t[64 * p.auth(a) + 36:64 * p.auth(a) + 38] = bytes(2)
    return bytes(t)
def theirs(d, pair, p, E):
    for x in (os.path.join(d, '..', 'approval-life'), os.path.join(d, '..', 'mid-year-rule'), os.path.join(d, '..', 'stand-in'), d):
        if x not in sys.path: sys.path.insert(0, x)
    import change_a, change_b
    base = dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=pair[1], RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    si = dict(STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT) if pair[1] == 6 else {}
    low = dict(a=p.A, start_day=p.START_DAY, days=p.DAYS, n=p.N, issuers=p.I, rules_version=pair[1], run_tag=p.RUN_TAG, late_fee_first=p.LATE_FEE_FIRST, late_fee_repeat=p.LATE_FEE_REPEAT, hold_days=p.HOLD_DAYS)
    yield 'a', lambda: change_a.Model(**base, **si, PRIOR_R=pair[0], PRIOR_TAG=PRIOR, CHANGE_EPOCH=E), 'epoch'
    yield 'b', lambda: change_b.Year(change_b.Params(**low, **{k.lower(): v for k, v in si.items()}, prior_version=pair[0], prior_tag=PRIOR, change_epoch=E)), 'ckpt'
def one(job):
    seed, d = job; pair, p, recs, E, tags = make(seed); c = collections.Counter(tags); msg = []
    p = replace(p, RUN_TAG=5)
    y, ctl, bad, info = play(pair, p, recs, E, check=True); c.update(info); c[f'{pair[0]} to {pair[1]}'] += 1; c['records'] += len(recs); o = out(y.m)
    if y.part == 1: return collections.Counter({'E never reached': 1}), [(seed, 'no E')]
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    y2, ctl2, _, _ = play(pair, p, recs, E, restart=True)
    if ctl2 != ctl or out(y2.m) != o: msg.append((seed, 'restart differs'))
    i = 0; k = next(j for j, r in enumerate(recs) if r[22] == CHECKPOINT and U(r, 0, 8) == E)
    m0 = Model(pair[0], replace(p, RUN_TAG=PRIOR)); [m0.apply(r) for r in recs[:k + 1]]
    if bytes(m0.table) != y.at_E or b''.join(m0.egress) != b''.join(y.m.egress[:y.eg_E]) or b''.join(m0.dead) != b''.join(y.m.dead[:y.dl_E]): msg.append((seed, 'SWITCH-067'))
    # witness: the newer version with the older one's tag up to E
    n0 = Model(pair[1], replace(p, RUN_TAG=PRIOR)); [n0.apply(r) for r in recs[:k + 1]]
    wit = bytes(n0.table) != y.at_E or n0.egress != m0.egress or n0.dead != m0.dead
    acc = any(m0.auth(a).window_next for a in range(p.A)); leg = any(1 for a in range(p.A) for n in range(p.N) if m0.approval(a, n).legs & 1)
    c[f'{pair[0]}: witness'] += wit
    if pair[0] == 5:
        c['5: with an accepted AUTH_DECIDE before E'] += acc
        if acc and not wit: msg.append((seed, 'no witness'))
        if not acc and leg: c['5: a record leg and no decision before E'] += 1; c['5:   of them without a witness'] += not wit
    # the whole year
    w = Model(pair[1], p); wt = []; cond = True; st = False; pr = Model(pair[0], replace(p, RUN_TAG=PRIOR)); 
    for j, r in enumerate(recs):
        dec = r[22] == 1 and U(r, 20, 2) == 2
        if j <= k:
            e = len(pr.egress), len(w.egress); x, v = pr.apply(r), w.apply(r)
            if (x if isinstance(x, tuple) else 'ok') != (v if isinstance(v, tuple) else 'ok'): cond = False
            if pair[0] == 5 and dec and v == 'accepted' and U(r, 80, 4) > p.STANDIN_TIMER_MS: cond = False
            if j == k: st = pair[0] == 5
        else:
            if st and dec:
                a = U(r, 16, 4) - 1; b4 = w.auth(a).window_next if 0 <= a < p.A else 0
                v = w.apply(r)
                if v == 'accepted':
                    n = U(r, 68, 4) - p.approval(a, 0)
                    if U(r, 80, 4) > p.STANDIN_TIMER_MS and U(r, 78, 2) == 1 + a % p.I and n < b4: cond = False
            else:
                v = w.apply(r)
                if v == 'tick': st = False
        if r[22] in (TICK, CHECKPOINT): wt.append((bytes(w.table), j >= k and st or j == k))
    if cond:
        c[f'{pair[0]}: whole year compared'] += 1
        for q, (t, net) in zip(ctl, wt):
            pass
        for i, (q, (t, net)) in enumerate(zip(ctl, wt)):
            before = sum(1 for r in recs[:k] if r[22] in (TICK, CHECKPOINT))
            if pair[0] == 5 and i < before: continue                     # the first part, network_next of the older version
            if cut(q, p, net=net) != cut(t, p, net=net): msg.append((seed, 'whole year', i)); break
        if o[1:] != out(w)[1:]: msg.append((seed, 'whole year, outputs'))
    elif pair[0] == 5:
        A, B = codes(y.m), codes(w)
        if y.closed and all(True for _ in [0]):
            tidy = tags['tidy first part']
            if tidy:
                c['closed E, tidy, whole year not equal in bytes'] += 1
                more = [q for q in A if A[q] in (1, 6) and B[q] not in (1, 6)]; less = [q for q in A if B[q] in (1, 6) and A[q] not in (1, 6)]
                c['closed E: requests approved that the whole year refuses'] += len(more); c['closed E: requests refused that the whole year approves'] += len(less)
                c['closed E: streams with the first of these'] += bool(more)
                if more: c[f'example seed {seed}'] += 1
    if d:
        for name, mk, ep in theirs(d, pair, p, E):
            for rs in (False, True):
                x = mk(); i = 0; diff = None; eg, dl = [], []
                for r in recs:
                    e = getattr(x, ep); x.push(r)
                    if r[22] in (TICK, CHECKPOINT):
                        if diff is None and v6.whole(x) != ctl[i]: diff = i
                        i += 1
                    if rs and r[22] == CHECKPOINT and getattr(x, ep) != e: t, e2 = v6.whole(x), getattr(x, ep); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
                if diff is not None or (v6.whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from change_' + name, rs, diff))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(2) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 2): tot += c; bad += m
    ex = [k for k in tot if k.startswith('example')]
    for k, v in sorted(tot.items()):
        if k not in ex: print(f'{k:62} {v}')
    print('seeds with one approved that the whole year refuses:', [k.split()[-1] for k in ex][:12])
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:25]]
