#!/usr/bin/env python3
"""Own random streams for rules version 10.  random_v10.py STREAMS SEED --author DIR(front-of-path)
VF1 to VF4 and all older invariants at every barrier; restart at every barrier; the author's two models after every control record, with restarts;
6 against 10 and 5 against 10 on honest streams (FRONT-003, -004); the bare stream at 10."""
import sys, random, collections, struct, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from cardrules import front
import random_v6 as v6
U = v6.U; CRC = crc
HONEST = [(1, 1), (2, 1), (3, 0), (4, 0), (5, 0), (6, 0), (6, 2), (6, 5)]
KINDS = 'bit other-account other-amount other-merchant other-number other-mode swapped-label zero absent contradiction random late-to-claim'.split()
def leg(r): return r[22] == 1 and U(r, 20, 2) in (2, 3) and not any(r[84:]) and r[44] & 1 and U(r, 40, 4) == crc(r)
def dress(r, z, kind):
    if kind is None: m, e = z.choice(HONEST); return present(None, r, m, e)
    m, e = z.choice(((1, 1), (2, 1), (6, 5))); g = bytearray(present(None, r, m, e)); v = lambda b: front.value(b)
    if kind == 'bit': k = z.randrange(64); g[88 + k // 8] ^= 1 << k % 8
    elif kind.startswith('other'):
        c = bytearray(g); o, n = {'other-account': (64, 4), 'other-amount': (24, 8), 'other-merchant': (72, 4), 'other-number': (68, 4), 'other-mode': (84, 1)}[kind]
        w = U(c, o, n); w = (3 - w if w < 3 else 1) if kind == 'other-mode' else w + 1 if w + 1 < 1 << 8 * n else w - 1; c[o:o + n] = w.to_bytes(n, 'little'); g[88:96] = v(c)
    elif kind == 'swapped-label':
        import hmac, hashlib
        q = (b'CARD\0\0\0\0' if m == 6 else b'ONLINE\0\0') + front.message(g)[8:]; g[88:96] = hmac.new(front.KEY, q, hashlib.sha256).digest()[:8]
    elif kind == 'zero': g[88:96] = bytes(8)
    elif kind == 'absent': g[85] &= 6; g[88:96] = bytes(8)
    elif kind == 'random': g[88:96] = z.randbytes(8)
    elif kind == 'contradiction':
        m, e = z.choice([(m, e) for m in range(1, 7) for e in range(6) if (m, e) not in HONEST]); return present(None, r, m, e)
    elif kind == 'late-to-claim': return present(None, r, 3, 0)
    seal(g); return bytes(g)
def spoil(r, z):
    g = bytearray(r); k = z.randrange(7)
    if k == 0: g[84] = z.choice((0, 7, 255))
    elif k == 1: g[85] = z.choice((6, 7, 8, 16, 128))
    elif k == 2: g[86 + z.randrange(2)] = 1
    elif k == 3: g[84] = 4; g[85] = 0; g[88:96] = bytes(7) + b'\x80'
    elif k == 4: g[96 + z.randrange(32)] = 1
    elif k == 5: g[84:96] = bytes(12)
    else: g[24:32] = bytes(8)
    seal(g); return bytes(g)
def make(seed):
    p, recs, tags = v6.make(seed); recs = v6.number(recs); z = random.Random(f'v10 {seed}'); rate = z.choice((0, .1, .4, .8)); told = {}; out = []
    burst = z.random() < .3
    for r in recs:
        if leg(r):
            app = U(r, 68, 4)
            if app not in told or z.random() < .06: told[app] = (z.choice(KINDS) if z.random() < rate else None, z.randrange(1 << 60))
            k, s = told[app]; q = dress(r, random.Random(s), k); tags['forged legs'] += k is not None
            if z.random() < .03: q = spoil(q, z); tags['spoiled legs'] += 1
            out.append(q)
            if U(r, 20, 2) == 2 and k and z.random() < .1: out.append(dress(r, z, None)); tags['the genuine request after a forged one'] += 1
            if burst and U(r, 20, 2) == 2 and z.random() < .05:             # a run beyond the log, late and forged among them, a barrier behind it
                a, n = divmod(app - p.approval(0, 0), p.N); s = p.STANDIN_TIMER_MS + 1
                for j in range(z.choice((17, 20, 25))):
                    if n + 1 + j < p.N:
                        b = bytearray(r); b[68:72] = struct.pack('<I', app + 1 + j); b[80:84] = struct.pack('<I', z.choice((0, s, s))); seal(b); out.append(dress(bytes(b), z, z.choice((None, 'bit', 'absent')))); tags['burst'] += 1
                out.append(checkpoint(U(r, 8, 8), 0))
        else: out.append(r)
    return p, v6.number(out), tags
def theirs(p, d, R=10):
    for x in ('approval-life', 'mid-year-rule', 'stand-in', 'front-of-path'):
        x = os.path.join(d, '..', x)
        if x not in sys.path: sys.path.insert(0, x)
    import front_a, front_b
    f = dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=R, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    s = dict(STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
    g = dict(a=p.A, start_day=p.START_DAY, days=p.DAYS, n=p.N, issuers=p.I, rules_version=R, run_tag=p.RUN_TAG, late_fee_first=p.LATE_FEE_FIRST, late_fee_repeat=p.LATE_FEE_REPEAT, hold_days=p.HOLD_DAYS)
    yield 'a', lambda: front_a.Model(**f, **s)
    yield 'b', lambda: front_b.Card(front_b.Params(**g, **{k.lower(): v for k, v in s.items()}))
def blank(m, t, net=False):
    t = bytearray(t); p = m.p
    for h in range(p.approval(0, 0), p.slot_count): t[64 * h + 1] = 0
    if net:
        for a in range(p.A): t[64 * p.auth(a) + 36:64 * p.auth(a) + 38] = bytes(2)
    return bytes(t)
def strip(e):
    out = []
    for r in e: r = bytearray(r); r[84:96] = bytes(12); r[40:44] = bytes(4); out.append(bytes(r))
    return out
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter(tags); msg = []
    m = Model(10, p); ck = Checker(); ctl = []; bad = set()
    for r in recs:
        if r[22] == 1 and U(r, 20, 2) == 2 and not (U(r, 40, 4) != CRC(r)) and p.approval(0, 0) <= U(r, 68, 4) < p.slot_count:
            a, n = divmod(U(r, 68, 4) - p.approval(0, 0), p.N); s = m.auth(a); before = (s.standin_sum, s.standin_count, s.network_next, s.open_to_buy, s.holds_window, s.limit_next); e0 = len(m.egress); base = s.window_base; next_ = s.network_next
            taken = 0 <= n - base < 16 and s.decision_log >> 4 * (n - base) & 15
            k0 = len(m.refused); tab = bytes(m.table); o = m.apply(r)
            if len(m.refused) > k0:
                late = U(r, 80, 4) > p.STANDIN_TIMER_MS; routed = U(r, 78, 2) == 1 + a % p.I; i = n - base
                c['refused legs'] += 1; c['refused, late'] += late; c['refused, late, beyond the log'] += late and i > 15; c['refused, in time, beyond the log'] += (not late) and i > 15; c['refused, late, behind the window'] += late and i < 0
                c['refused, late, overtaken'] += late and n < next_ ; c['refused, not open, late'] += late and s.status == 0 and routed; c['refused, not open, in time'] += (not late) and s.status == 0 and routed
                c['refused, wrong route'] += not routed; c['refused, over the request limit'] += bool(s.request_limit) and s.cycle_requests >= s.request_limit
                if bytes(m.table) != tab or len(m.egress) != e0 or m.dead[-1][45:48] != b'\0\x0b\0': msg.append((seed, 'a refused leg left something'))
            if o == 'accepted': c['repeat after an answer'] += bool(taken)
        else: o = m.apply(r)
        if o == 'checkpoint': bad |= {x[0] for x in ck.check(m)}
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
    kept = set(m.refused); rest = [r for r in recs if r not in kept]; y = Model(10, p); yc = []                       # FRONT-038
    for r in rest:
        y.apply(r)
        if r[22] in (TICK, CHECKPOINT): yc.append(bytes(y.table))
    c['refused legs, both kinds'] += len(m.refused); c['streams with a refused leg'] += bool(kept); c['accepted record legs without an accepted decision leg'] += sum(k not in m.front_decides for k in m.front_records)
    if yc != ctl or bytes(y.table) != bytes(m.table) or y.egress != m.egress or len(recs) - len(rest) != len(m.refused): msg.append((seed, 'FRONT-038'))
    drop = lambda ds: [bytes(d[:40] + d[44:45] + d[48:]) for d in ds]; lost = {bytes(q[:40] + q[44:45] + q[48:]) for q in kept}
    if [d for d in drop(m.dead) if d not in lost] != drop(y.dead): msg.append((seed, 'FRONT-038, dead letters'))
    o = v6.out(m); c.update(streams=1, records=len(recs), barriers=m.last_epoch)
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    m2, ctl2, _ = v6.play(p, recs, 10, restart=True)
    if ctl2 != ctl or v6.out(m2) != o: msg.append((seed, 'restart differs'))
    for a in range(p.A):
        for n in range(p.N): c[f'response {m.approval(a, n).response}'] += 1
    for name, mk in theirs(p, d):
        for restart in (False, True):
            x = mk(); i = 0; diff = None; eg, dl = [], []
            for r in recs:
                e = x.epoch if name == 'a' else x.ckpt; x.push(r)
                if r[22] in (TICK, CHECKPOINT):
                    if v6.whole(x) != ctl[i] and diff is None: diff = i
                    i += 1
                e2 = x.epoch if name == 'a' else x.ckpt
                if restart and r[22] == CHECKPOINT and e2 != e: t = v6.whole(x); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
            if diff is not None or (v6.whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from front_' + name, restart, diff))
    z = random.Random(seed); told = {}; ten = []; bare = []; ten5 = []; bare5 = []                     # honest streams
    src = v6.number(v6.make(seed)[1])
    for r in src:
        if leg(r):
            q = dress(r, random.Random(told.setdefault(U(r, 68, 4), z.randrange(1 << 60))), None); ten.append(q); bare.append(r)
            g = bytearray(r); g[80:84] = bytes(4); seal(g); g = bytes(g); ten5.append(dress(g, random.Random(told[U(r, 68, 4)]), None)); bare5.append(g)
        else:
            ten.append(r); bare.append(r)
            if not (r[22] == 1 and U(r, 20, 2) == 7): ten5.append(r); bare5.append(r)
    x, y = v6.play(p, ten, 10)[0], v6.play(p, bare, 6)[0]
    if blank(x, x.table) != bytes(y.table) or strip(x.egress) != strip(y.egress) or len(x.dead) != len(y.dead): msg.append((seed, '6 and 10 differ'))
    x, y = v6.play(p, ten5, 10)[0], v6.play(p, bare5, 5)[0]
    if blank(x, x.table, True) != bytes(y.table) or strip(x.egress) != strip(y.egress): msg.append((seed, '5 and 10 differ'))
    x = v6.play(p, bare, 10)[0]; c['bare stream at 10: authorization legs dead-lettered'] += sum(1 for q in x.dead if U(q, 20, 2) in (2, 3) and U(q, 46, 2) == 11)
    if any(x.approval(a, n).legs & 1 or x.approval(a, n).response not in (0,) for a in range(p.A) for n in range(p.N)): msg.append((seed, 'the bare stream has a request at 10'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); a = q.parse_args(); tot = collections.Counter(); bad = []
    with Pool(3) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 2): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:52} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
