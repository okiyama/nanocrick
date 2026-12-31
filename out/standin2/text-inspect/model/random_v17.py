#!/usr/bin/env python3
"""Own random streams for rules version 17.  random_v17.py N SEED [--author DIR] [--mutate NAME]
Few accounts, 7 to 12 days, requests in time, late and never answered, in clumps; late answers right, for exactly what is left, one cent more, for another
amount, twice, before the request, behind the step, forged, beyond the log; reports right, wrong, twice, early, days late, lost, of refusals; clearings,
payments, request limits, accounts opened late or never; midnight steps missing, steps over several days, barriers anywhere.
Every stream: my invariants at every barrier; a run resumed from the table alone at every barrier; versions 6 and 17 on the stream made timely; with DIR
the author's two models (every table at a control record, egress, dead letters, and restarts at every barrier)."""
import sys, os, random, collections, argparse, struct
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
H = 3600 * 10 ** 9; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def make(seed):
    z = random.Random(f'v17 {seed}'); c = collections.Counter(); D0 = 21184 + z.randrange(60)
    base = z.choice(((20000, (50000, 75000, 75000, 75000), (5, 8, 8, 8)), (300, (700, 700, 900, 1000), (3, 4, 4, 6)), (99_999_999, (99_999_999,) * 4, (31,) * 4), (100, (100, 200, 300, 400), (1, 2, 3, 4)), (1, (3, 5, 9, 31), (31, 31, 31, 31)), (0, (0, 0, 0, 5), (0, 0, 1, 1)), (500, (1000, 1000, 1000, 1000), (2, 2, 2, 2))))
    mx, S, K = base; timer = z.choice((0, 2000, 2000, 2 ** 32 - 2))
    p = Params(A=z.choice((1, 2, 3)), START_DAY=D0, DAYS=z.choice((7, 9, 12)), N=z.choice((30, 60, 200)), I=z.choice((1, 2, 4)), RUN_TAG=7, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, HOLD_DAYS=z.choice((1, 2, 7)),
               STANDIN_TIMER_MS=timer, STANDIN_MAX_AMOUNT=mx, STANDIN_DAY_SUM=S[0], STANDIN_DAY_COUNT=K[0], STANDIN_DAY2_SUM=S[1], STANDIN_DAY3_SUM=S[2], STANDIN_DAY4_SUM=S[3], STANDIN_DAY2_COUNT=K[1], STANDIN_DAY3_COUNT=K[2], STANDIN_DAY4_COUNT=K[3])
    m = Model(17, p); recs = []; epoch = 0; nxt = [0] * p.A; pays = [0] * p.A; later = []; live = [[] for _ in range(p.A)]
    def push(r): recs.append(r); return m.apply(r)
    silent = [z.random() < .5 for _ in range(p.A)]; t = m.OPEN_NS + 1
    for a in range(p.A):
        if z.random() < .85: push(account_open(p, a, t, z.choice((400, 5000, 30000, 100000, 99_999_999)), z.randint(1, 28)))
        if z.random() < .35: push(limit_set(p, a, t, z.choice((1, 2, 4, 20))))
        if z.random() < .3: push(payment(p, a, 0, t, z.choice((100, 30000)))); pays[a] = 1
    miss = z.choice((0, .1, .5)); late_ok = z.random() < .5
    for h in range(-20, 24 * p.DAYS + 1, z.choice((1, 3, 5))):
        T = m.START_NS + h * H
        for _ in range(z.choice((0, 0, 1, 2, 3)) + 18 * (z.random() < .02)):
            a = z.randrange(p.A); s = m.auth(a)
            if z.random() < .08: silent[a] = not silent[a]
            n = nxt[a]; q = z.random()
            if q < .05 and n: n = z.randrange(max(0, n - 6), n); c['a number again'] += 1
            elif q < .1: nxt[a] += 2
            else: nxt[a] += 1
            if n >= p.N: continue
            left = s.open_to_buy - s.holds_window
            x = z.choice((1, mx, mx + 1, m.SUM[1] // 2, 100, 250, 4000, left, left + 1)); x = min(max(x, 1), 99_999_999)
            if z.random() < .4: x = min(x, max(mx, 1))
            ans = (2 ** 32 - 1 if z.random() < .4 and silent[a] else min(timer + z.choice((1, 7000)), 2 ** 32 - 1)) if silent[a] or z.random() < .15 else z.choice((0, timer))
            iss = None if z.random() < .95 else 9; ts = T + z.randrange(H // 2)
            r = dict(issuer=iss, merchant=5, mcc=9, answer=ans); late = ans > timer
            rec_x = x if z.random() < .95 else x % 99_999_998 + 1; rec = z.random() < .95
            if late and z.random() < .04: push(late_answer(p, a, n, ts, x, **r)); c['late answer before its request'] += 1
            if z.random() < .02: push(advice(p, a, n, ts, x if z.random() < .5 else x % 9 + 1)); c['report before the record leg'] += 1
            if rec and z.random() < .1: push(auth_record(p, a, n, ts, rec_x, **r)); rec = False
            push(auth_decide(p, a, n, ts, x, **r)); live[a].append((n, x))
            if rec: push(auth_record(p, a, n, ts, rec_x, **r))
            if late and z.random() < .75 or z.random() < .03:
                for _ in range(z.choice((1, 1, 1, 2, 3))):
                    s = m.auth(a); left = max(1, min(s.open_to_buy - s.holds_window, 99_999_998)); y = z.choice((x, x, x, x, left, left + 1, 1, max(1, min(s.open_to_buy, 99_999_999))))
                    b = late_answer(p, a, n, min(ts + 9 * 10 ** 9, m.END_NS - 1), y, **dict(r, issuer=iss if z.random() < .93 else 1 + (a + 1) % p.I))
                    if z.random() < .03: b = bytearray(b); j = z.choice((84, 127, 24, 32, 16, 64, 68, 44)); b[j] = z.choice((0, 1, 2, 200)); seal(b) if b[44] & 1 else None; b = bytes(b); c['odd late answer'] += 1
                    if z.random() < .12: later.append((h + z.choice((1, 5, 24)), b)); c['late answer behind a step'] += 1
                    elif z.random() < .1: push(tick(ts)) ; push(b); c['late answer after an extra step'] += 1
                    else: push(b); c['late answer'] += 1
                    if z.random() < .15: epoch += 1; push(checkpoint(ts, epoch))
            if late and z.random() < .7 or z.random() < .03:
                y = x if z.random() < .85 else z.choice((max(1, x - 1), min(99_999_999, x + 1)))
                for _ in range(z.choice((1, 1, 1, 2))): later.append((h + z.choice((0, 0, 1, 4, 30, 80, 150)), advice(p, a, n, min(ts + H, m.END_NS - 1), y)))
            if z.random() < .3: later.append((h + z.choice((0, 1, 20, 60, 100)), clearing(p, a, n, min(ts + H, m.END_NS - 1), min(99_999_999, x + z.choice((0, 0, 0, 1, 50))))))
        if z.random() < .05: a = z.randrange(p.A); push(payment(p, a, pays[a], min(T, m.END_NS - 1), 700)); pays[a] += 1
        if z.random() < .01: push(account_open(p, z.randrange(p.A), min(T, m.END_NS - 1), 50000, 9))
        for e in [e for e in later if e[0] <= h]: later.remove(e); push(e[1])
        if z.random() < .06: epoch += 1; push(checkpoint(T, epoch))
        if z.random() >= (miss if h % 24 == 0 or miss == .5 else .1): push(tick(T))
        if z.random() < (.5 if h % 24 == 0 else .05): epoch += 1; push(checkpoint(T, epoch))
    push(tick(m.END_NS)); epoch += 1; push(checkpoint(m.END_NS, epoch))
    return p, recs, c
def play(p, recs, R=17, restart=False, check=False, mutate=()):
    m = Model(R, p, mutate); ctl = []; bad = {}; ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            if check:
                for v in ck.check(m): bad.setdefault(v[0], v)
            if restart: m = resume(m)
    return m, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(p, d, R=17):
    for x in (d, os.path.join(d, '..', 'approval-life'), os.path.join(d, '..', 'mid-year-rule'), os.path.join(d, '..', 'stand-in')):
        if x not in sys.path: sys.path.insert(0, x)
    import complete_a, complete_b
    f = {k: getattr(p, k) for k in p.__dataclass_fields__}
    g = {dict(A='a', START_DAY='start_day', DAYS='days', N='n', I='issuers').get(k, k.lower()): v for k, v in f.items()}
    yield 'a', lambda: complete_a.Model(R=R, **f)
    yield 'b', lambda: complete_b.Card(complete_b.Params(rules_version=R, **g))
def whole(m): return bytes(m.table()) if callable(getattr(m, 'table', None)) else bytes(m.t)
def one(job):
    seed, d, mu = job; p, recs, c = make(seed); msg = []
    m, ctl, bad = play(p, recs, check=True); o = out(m); c.update(streams=1, records=len(recs), barriers=m.last_epoch, breaks=m.world.standin_breaks, dead=len(m.dead), recon=m.world.recon_breaks)
    if bad: msg.append((seed, 'invariants', bad))
    m2, ctl2, _ = play(p, recs, restart=True); c['restarts'] += m.last_epoch
    if ctl2 != ctl or out(m2) != o: msg.append((seed, 'restart differs'))
    top = 0
    for t in ctl:
        for a in range(p.A):
            b = t[64 * p.auth(a) + 38]; c[f'block value {b >> 5} at a control record'] += 1; top = max(top, b & 31)
            lg = U(t, 64 * p.auth(a) + 16, 8); c['control records with a 12 in a log'] += any(lg >> 4 * i & 15 == 12 for i in range(16))
    c['streams with a count of 31'] += top == 31
    for a in range(p.A):
        for n in range(p.N): q = m.approval(a, n); c[f'end: response {q.response:2} flags {q.flags:2}'] += q.response in (6, 7, 12)
    if d:
        for name, mk in theirs(p, d):
            for restart in (False, True):
                x = mk(); i = 0; diff = None; eg, dl = [], []
                for r in recs:
                    e = x.epoch if name == 'a' else x.ckpt; x.push(r)
                    if r[22] in (TICK, CHECKPOINT):
                        if whole(x) != ctl[i] and diff is None: diff = i
                        i += 1
                    e2 = x.epoch if name == 'a' else x.ckpt
                    if restart and r[22] == CHECKPOINT and e2 != e: t = whole(x); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
                if diff is not None or (whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from complete_' + name, restart, diff))
    rest = []
    for r in recs:
        if r[22] == 1 and U(r, 20, 2) in (7, 17): continue
        if r[22] == 1 and U(r, 20, 2) == 2 and U(r, 80, 4) > p.STANDIN_TIMER_MS and U(r, 78, 2) == 1 + (U(r, 64, 4) - 1) % p.I: r = bytearray(r); r[80:84] = bytes(4); seal(r); r = bytes(r)
        rest.append(r)
    x, y = play(p, rest, 6), play(p, rest, 17); c['streams at 6 and 17, byte for byte'] += 1
    if x[1] != y[1] or out(x[0]) != out(y[0]): msg.append((seed, '6 and 17 differ without anything late'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=200); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(2) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author, ()) for s in range(a.seed, a.seed + a.n)], 2): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:44} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
