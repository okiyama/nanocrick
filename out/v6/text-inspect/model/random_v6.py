#!/usr/bin/env python3
"""Own random streams for rules version 6.  random_v6.py [STREAMS SEED] [--author DIR]
Every stream: VS1 to VS6 and the changed V lines at every barrier; a run restarted from the table alone at every barrier; with --author DIR
the two models of DIR on the same records (table after every record, egress, dead letters, and restarts at every barrier with egress and dead letters
kept); the same stream without advices and answer times at versions 5 and 6 (equal but for network_next)."""
import sys, random, collections, struct, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
import random_v5 as v5
H = 3600 * 10 ** 9; U = lambda b, i, n: int.from_bytes(b[i:i + n], 'little')
def make(seed):
    z = random.Random(f'v6 {seed}'); q, recs, tags = v5.make(z.randrange(10 ** 9), edges=False)
    timer = z.choice((0, 1, 2000, 2000, 2 ** 32 - 2)); mx = z.choice((0, 100, 6000, 20000, 99_999_999)); ds = z.choice((0, 100, 12000, 50000, 99_999_999)); dc = z.choice((0, 1, 2, 5, 255))
    if z.random() < .7: mx, ds, dc = z.choice(((20000, 50000, 5), (6000, 12000, 3), (99_999_999, 99_999_999, 255), (100, 250, 4)))
    p = Params(q.A, q.START_DAY, q.DAYS, q.N, q.I, q.RUN_TAG, q.LATE_FEE_FIRST, q.LATE_FEE_REPEAT, q.HOLD_DAYS, timer, mx, ds, dc)
    out = []; later = []; rate = z.choice((.15, .5, .9))
    edge = [v for v in (mx - 1, mx, mx + 1, ds - 1, ds, ds + 1, ds // 2, ds // 2 + 1, ds // max(dc, 1), 1) if 1 <= v <= 99_999_999]
    for k, r in enumerate(recs):
        while later and later[0][0] <= k: out.append(later.pop(0)[1])
        cat = U(r, 20, 2)
        if r[22] == 1 and cat in (2, 3, 4) and not any(r[80:]) and r[44] & 1 and U(r, 40, 4) == crc(r):
            r = bytearray(r); app = U(r, 68, 4); s = random.Random(f'{seed} {app}')
            late = s.random() < rate
            if late and s.random() < .6: x = s.choice(edge); r[24:32] = struct.pack('<q', x)
            if cat in (2, 3):
                v = s.choice((timer + 1, 2 ** 32 - 1)) if late else s.choice((0, timer))
                if cat == 3 and z.random() < .15: v = z.choice((0, 7, 2 ** 32 - 1)); tags['RECORD with another answer'] += 1
                if cat == 2 and z.random() < .05: v = z.choice((0, 2 ** 32 - 1)); tags['repeat may differ in answer'] += 1
                r[80:84] = struct.pack('<I', v); tags['late legs' if v > timer else 'timely legs'] += cat == 2
                if cat == 2 and (late and z.random() < .7 or z.random() < .08):
                    b = bytearray(r); b[20] = 7; b[16:20] = b[68:72]; b[80:84] = bytes(4); how = z.random()
                    if how < .15: seal(b); out.append(bytes(b)); tags['advice before its request'] += 1
                    else:
                        d = z.choice((0, 1, 3, 20, 60, 400)); later.append((k + d, None)); seal(b); later[-1] = (k + d, bytes(b)); tags['advice'] += 1; tags['advice for a timely request'] += not late
                        if z.random() < .15: later.append((k + d + 5, bytes(b))); tags['repeated advice'] += 1
                        later.sort(key=lambda e: e[0])
                    if z.random() < .05:
                        w = bytearray(b); j = z.randrange(5); tags['broken advice'] += 1
                        if j == 0: w[80 + z.randrange(48)] = 1
                        elif j == 1: w[24:32] = struct.pack('<q', z.choice((0, -1, 100_000_000)))
                        elif j == 2: w[16:20] = struct.pack('<I', 1)
                        elif j == 3: w[64:68] = struct.pack('<I', z.choice((0, p.A + 1, 1 + (U(w, 64, 4)) % p.A)))
                        else: w[20] = 8
                        seal(w); out.append(bytes(w))
            seal(r); r = bytes(r)
        out.append(r)
        if r[22] == TICK and z.random() < .05: out.append(checkpoint(U(r, 8, 8), 0))        # a barrier inside a day, numbered below
    out[len(out) - 1:len(out) - 1] = [b for _, b in later]
    return p, out, tags
def number(recs):
    """Barriers in rising epochs: the streams above add some, so all are numbered again."""
    out = []; e = 0
    for r in recs:
        if r[22] == CHECKPOINT and (not r[44] & 1 or U(r, 40, 4) == crc(r) or U(r, 0, 8) == 0): e += 1; r = checkpoint(U(r, 8, 8), e)
        out.append(r)
    return out
def play(p, recs, R=6, restart=False, check=False, mutate=()):
    m = Model(R, p, mutate); ctl = []; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            if check:
                bad |= {x[0] for x in ck.check(m)}
            if restart: m = resume(m)
    return m, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def theirs(p, d):
    for x in (os.path.join(d, '..', 'approval-life'), os.path.join(d, '..', 'mid-year-rule'), d):
        if x not in sys.path: sys.path.insert(0, x)
    import standin_a, standin_b
    f = dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=6, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    s = dict(STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
    g = dict(a=p.A, start_day=p.START_DAY, days=p.DAYS, n=p.N, issuers=p.I, rules_version=6, run_tag=p.RUN_TAG, late_fee_first=p.LATE_FEE_FIRST, late_fee_repeat=p.LATE_FEE_REPEAT, hold_days=p.HOLD_DAYS)
    yield 'a', lambda: standin_a.Model(**f, **s)
    yield 'b', lambda: standin_b.Card(standin_b.Params(**g, **{k.lower(): v for k, v in s.items()}))
def whole(m): return bytes(m.table()) if callable(getattr(m, 'table', None)) else bytes(m.t)
def one(job):
    seed, d = job; p, recs, tags = make(seed); recs = number(recs); c = collections.Counter(tags); msg = []
    m, ctl, bad = play(p, recs, check=True); c.update(streams=1, records=len(recs), barriers=m.last_epoch); o = out(m)
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    m2, ctl2, _ = play(p, recs, restart=True); c['restarts'] += m.last_epoch
    if ctl2 != ctl or out(m2) != o: msg.append((seed, 'restart differs'))
    D = p.DAYS * 86400 + 0
    for t in ctl:
        for a in range(p.A):
            if U(t, 64 * p.auth(a) + 38, 1): c['control records with a counter above 0'] += 1
    for a in range(p.A):
        for n in range(p.N):
            q = m.approval(a, n); c[f'response {q.response}'] += 1
            if q.response == 6:
                c['6: never advised at the end'] += q.state == 0 and not q.legs & 4; c['6: cleared without an advice'] += q.state == 2 and bool(q.flags & 1); c['6: expired'] += q.state == 4
                c['6: on an account not open'] += m.auth(a).status == 0; c['6: over 7 days pending'] += q.state == 0 and bool(q.legs & 1) and p.DAYS * 86400 - q.request_s > p.HOLD_DAYS * 86400
        if m.auth(a).open_to_buy < 0: c['accounts over their limit'] += 1
        if m.auth(a).request_limit: c['accounts with a request limit'] += 1
    if d:
        for name, mk in theirs(p, d):
            for restart in (False, True):
                x = mk(); i = 0; diff = None; eg, dl = [], []
                for r in recs:
                    e = x.epoch if name == 'a' else x.ckpt
                    x.push(r)
                    if r[22] in (TICK, CHECKPOINT):
                        if whole(x) != ctl[i] and diff is None: diff = i
                        i += 1
                    e2 = x.epoch if name == 'a' else x.ckpt
                    if restart and r[22] == CHECKPOINT and e2 != e: t = whole(x); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
                if diff is not None or (whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from standin_' + name, restart, diff))
    rest = []
    for r in recs:
        if r[22] == 1 and U(r, 20, 2) in (7,): continue
        if r[22] == 1 and U(r, 20, 2) in (2, 3) and any(r[80:84]) and not any(r[84:]) and U(r, 40, 4) == crc(r): r = bytearray(r); r[80:84] = bytes(4); seal(r); r = bytes(r)
        rest.append(r)
    x, y = play(p, rest, 5), play(p, rest, 6)
    def cut(t):
        t = bytearray(t)
        for a in range(p.A): t[64 * p.auth(a) + 36:64 * p.auth(a) + 38] = bytes(2)
        return bytes(t)
    if [cut(t) for t in y[1]] != x[1] or out(x[0])[1:] != out(y[0])[1:]: msg.append((seed, '5 and 6 differ without anything late'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=400); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(6) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 2): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:42} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
