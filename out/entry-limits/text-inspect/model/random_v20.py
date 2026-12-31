#!/usr/bin/env python3
"""Own random streams for rules version 20.  random_v20.py STREAMS SEED [--author DIR(entry-limits)] [--count-author N]
Two halves: `wide`, the streams of random_v12 with small limits; `giving`, one or two accounts with a virtual card and few approvals whose legs, charges
(lower, equal, higher, repeated, none), steps and ends of holds come in any order.  Checked as in random_v12: invariants at every barrier, a restart from
the table alone at every barrier, the author's two models after every control record (also restarted), 12 against 20 (ENTRY-004, -005)."""
import sys, random, collections, struct, os, argparse
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from cardrules import front, cred
import dataclasses, random_v12 as v12, random_v6 as v6, stated_v12 as s12
U = v6.U; TOP = 99_999_999; H = 3600 * 10 ** 9; NAMES = ('ENTRY_MAX_SWIPED', 'ENTRY_MAX_KEYED', 'ENTRY_MAX_ON_FILE', 'ENTRY_MAX_ONLINE', 'ENTRY_POINTS')
def wide(seed):
    p, recs, tags = v12.make(seed); z = random.Random(f'v20 {seed}')
    amounts = sorted({U(r, 24, 8) for r in recs if r[22] == 1 and U(r, 20, 2) == 2}) or [1]; pick = lambda: z.choice((0, 1, TOP, z.choice(amounts), z.choice(amounts), max(1, z.choice(amounts) - 1)))
    d = dict(zip(NAMES, [pick() if z.random() < .6 else 0 for _ in range(4)] + [z.choice((0, 1, 2, 5, 20, 100, 254, 255))]))
    return dataclasses.replace(p, **d), recs, tags
def giving(seed):
    z = random.Random(f'giving {seed}'); A = z.choice((1, 1, 2)); I = z.choice((1, 3)); N = z.choice((20, 40)) if seed % 4 == 1 else z.choice((20, 40)) * 5; hold = z.choice((1, 1, 2, 7)); off = z.random() < .5
    d = dict(zip(NAMES, (0, 0, 0, 0, 0) if off else (50000, 20000, 100000, 50000, z.choice((20, 100, 255)))))
    size = {}; p = Params(A, 21184, z.choice((20, 31, 60)), N, I, seed + 1, 3000, 4100, hold, 2000, 20000, 50000, 5, **d); T0 = p.START_DAY * DAY_NS
    big = z.random() < .2; out = []; ev = []
    for a in range(A):
        if z.random() < .95: out.append(account_open(p, a, T0 - 3 * H, z.choice((50000, TOP, TOP)), z.choice((1, 5, 15))))
        if z.random() < .93:
            L = size[a] = TOP if big else z.choice((100, 10000, 10000, 60000)); out.append(v12.credential(p, a, 3, 1, T0 - 2 * H, z.choice((4, 4, 4, 5)), z.choice((0, 1)), 0, L))
            if z.random() < .1: ev.append((z.randrange(24 * 10), z.random(), v12.credential(p, a, 3, 2, T0)))
        elif z.random() < .5: ev.append((z.randrange(24 * 8), z.random(), v12.credential(p, a, 3, 1, T0, 4, 0, 0, 10000)))
    calm = z.random() < .25; hours = 24 * z.choice((4, 9, 16)); step = z.choice((1, 1, 6, 24))
    for a in range(A):
        for n in range(z.randint(2, N - 1) if big else z.randint(2, min(N - 1, hours // 24 * 2))):
            L = size.get(a, 10000); x = z.choice((TOP, TOP, TOP - 1, 100)) if big else z.choice((1, L // 5, L // 4, L // 3, L // 2, L // 2, L * 4 // 5, L, L + 1)); t = z.randrange(hours); c = 3 if z.random() < .9 else 0; mode = z.choice(('on file', 'on file', 'keyed', 'chip'))
            if c and mode == 'chip': mode = 'keyed'
            same = dict(iss=None if z.random() < .97 else 99, ans=5000 if z.random() < .06 else 0); y, c2 = x, c
            if not calm and z.random() < .12: y = z.choice((1, 100, 9000, TOP))
            if not calm and z.random() < .1: c2 = 3 - c
            t2 = t if calm or z.random() < .7 else max(0, t + z.choice((-30, -1, 1, 2, 60, 24 * hold + 30))); k = z.random()
            ev.append((t, k, ('leg', auth_decide, a, n, x, mode, c, same)))
            if calm or z.random() < .95: ev.append((t2, k + 1e-6 if t2 == t and (calm or z.random() < .7) else z.random(), ('leg', auth_record, a, n, y, mode, c2, same)))
            for _ in range(0 if z.random() < .25 else 1 if calm or z.random() < .9 else 2):
                w = z.choice((0, 0, 1, 5, 24 * hold - 2, 24 * hold + 26, 24 * hold + 60)); u = t + w if z.random() < .92 or calm else max(0, t - z.choice((0, 1, 5)))
                ev.append((u, k + 2e-6 + z.random() * (1 - k) if u == t and (calm or z.random() < .8) else z.random(), ('charge', a, n, x if calm else z.choice((x, x, x, max(1, x // 2), max(1, x // 4), max(1, x - 1), min(TOP, x * 5 // 4 + 1), TOP if big else x)))))
            if z.random() < .05: ev.append((t + z.choice((0, 1, 30)), z.random(), ('leg', z.choice((auth_decide, auth_record)), a, n, x, mode, c, same)))
    ev.sort(key=lambda e: (e[0], e[1])); e = 1; m = Model(20, p); fed = 0; yes = set()       # most charges are for approved requests, by this model
    last = max([v[0] for v in ev] + [0]); i = 0; out.append(tick(T0))
    for h in range(min(24 * p.DAYS, last + 24 * hold + 60)):
        while i < len(ev) and ev[i][0] <= h:
            _, _, q = ev[i]; i += 1; t = T0 + h * H + 1000
            if isinstance(q, bytes): b = bytearray(q); b[8:16] = struct.pack('<Q', t); seal(b); out.append(bytes(b))
            elif q[0] == 'leg': _, f, a, n, x, mode, c, kw = q; out.append(s12.leg(p, f, a, n, t, x, mode, c, **kw))
            else:
                _, a, n, x = q
                while fed < len(out):
                    m.apply(out[fed]); fed += 1
                    if m.egress: yes.add(U(m.egress[-1], 68, 4))
                if p.approval(a, n) not in yes and z.random() < .9 and m.auth(a).status and any(U(r, 68, 4) == p.approval(a, n) and U(r, 20, 2) == 2 for r in out if r[22] == 1): continue
                out.append(clearing(p, a, n, t, x, merchant=77, mcc=5411))
        if (h + 1) % step == 0:
            S = T0 + (h + 1) * H
            if i and z.random() < .15: out.append(checkpoint(S, e)); e += 1
            if z.random() < .98 or (h + 1) % 24 == 0: out.append(tick(S))
            if i and (len(out) and U(out[-2], 20, 2) or z.random() < .1): out.append(checkpoint(S, e)); e += 1
    out.append(checkpoint(T0 + (h + 1) * H, e)); return p, out, collections.Counter(giving=1)
def within(p, recs):
    """The stream without the requests that are out of reach in it: ENTRY-004 and -005 speak of no other."""
    m = Model(20, p); out = []
    for r in recs:
        k = getattr(m, 'dropped', 0); m.apply(r); out += [r] if getattr(m, 'dropped', 0) == k else []
    return out
def leaps(seed, p, recs):
    """Moves some requests of a stream to other numbers near or beyond the reach, all legs of one request alike."""
    z = random.Random(f'leaps {seed}'); m = Model(20, p); to = {}; out = []
    for r in recs:
        if r[22] == 1 and U(r, 20, 2) in (2, 3, 4, 7) and p.approval(0, 0) <= U(r, 68, 4) < p.slot_count:
            a, n = divmod(U(r, 68, 4) - p.approval(0, 0), p.N)
            if (a, n) not in to: to[a, n] = min(p.N - 1, max(n, m.auth(a).network_next + z.choice((15, 15, 16, 16, 17, 18)))) if z.random() < .3 else n
            k = p.approval(a, to[a, n]); b = bytearray(r); own = U(r, 16, 4) == U(r, 68, 4); b[68:72] = struct.pack('<I', k)
            if own: b[16:20] = struct.pack('<I', k)
            if to[a, n] != n: seal(b) if r[45] & 1 else None; r = bytes(b)
        out.append(r); m.apply(r)
    return out
def make(seed):
    p, recs, tags = giving(seed) if seed % 2 else wide(seed)
    return p, leaps(seed, p, recs) if seed % 4 > 1 else recs, tags
def before(m, r):
    """For VE7 to VE9: the account, the number and the slot before a decision leg."""
    if r[22] != 1 or U(r, 20, 2) != 2: return None
    a, n = divmod(U(r, 68, 4) - m.p.approval(0, 0), m.p.N); return a, n, bytes(m.table)
def steps(m, r, w, old_table):
    """VE7 to VE9 from design section 8, over one accepted record."""
    out = []; sl = lambda t, a: t[64 * (1 + a):64 * (2 + a)]
    if w is None: return [] if r[22] == TICK else ['VE7' for a in range(m.p.A) if sl(old_table, a)[39] != sl(bytes(m.table), a)[39]]
    a, n, old = w; o, w_ = sl(old, a), sl(bytes(m.table), a); res = front.result(r); x = U(r, 24, 8); far = res != 1 and n >= U(o, 36, 2) + 16
    if far: return ['VE9'] if bytes(m.table) != old else []
    used = w_[39] - o[39]; cost = 1 + x // 10000; top = m.p.__dict__[NAMES[r[84] - 3]] if 3 <= r[84] <= 6 else 0; P = m.p.ENTRY_POINTS; i = n - U(o, 2, 2)
    if used and (used != cost or not P or res != 2 or n < U(o, 36, 2) or top and x > top or w_[39] > P or U(r, 80, 4) > m.p.STANDIN_TIMER_MS): out.append('VE7')
    if 0 <= i < 16 and U(o, 16, 8) >> 4 * i & 15 == 0:
        k = U(w_, 16, 8) >> 4 * i & 15; hit = top and x > top or P and (n < U(o, 36, 2) or o[39] + cost > P)
        if k == 11 and (res != 2 or not hit) or res == 2 and hit and k in (1, 2, 10) and U(r, 80, 4) <= m.p.STANDIN_TIMER_MS: out.append('VE8')
        if res == 2 and k in (1, 2, 10) and P and U(r, 80, 4) <= m.p.STANDIN_TIMER_MS and used != cost: out.append('VE7')
    return out
def theirs(p, d):
    list(v12.theirs(p, os.path.join(d, '..', 'tokens')))
    if d not in sys.path: sys.path.insert(0, d)
    import entry_a, entry_b
    f = dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=20, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    s = {k: getattr(p, k) for k in ('STANDIN_TIMER_MS', 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM', 'STANDIN_DAY_COUNT') + NAMES}
    g = dict(a=p.A, start_day=p.START_DAY, days=p.DAYS, n=p.N, issuers=p.I, rules_version=20, run_tag=p.RUN_TAG, late_fee_first=p.LATE_FEE_FIRST, late_fee_repeat=p.LATE_FEE_REPEAT, hold_days=p.HOLD_DAYS)
    yield 'a', lambda: entry_a.Model(**f, **s)
    yield 'b', lambda: entry_b.Card(entry_b.Params(**g, **{k.lower(): v for k, v in s.items()}))
class Watch(Model):
    """Counts the places that the brief calls hard, seen from this model."""
    def _give(m, a, v):
        s = m.auth(a); b = s.card_left; k = s.card_word & 7; super()._give(a, v); n = s.card_left
        if v: m.c['a sum on an account never issued' if not k else 'lower stop' if b + v < -2 ** 31 else 'upper stop' if b + v > TOP else 'gives back' if v > 0 else 'takes more'] += 1; m.c['given to a card that has ended'] += k > 0 and s.card_word >> 3 & 3 == 2; m.c['left below 0'] += n < 0
    def _decide20(m, a, n, x, issuer, b, answer, res):
        s = m.auth(a); p0 = s.entry_points; nn = s.network_next; left = s.card_left; super()._decide20(a, n, x, issuer, b, answer, res); r, lim, cost, taken, i = m.note; c = m.c
        if lim:
            top = m.p.__dict__[NAMES[b[84] - 3]]; k = 1 + x // 10000; P = m.p.ENTRY_POINTS
            c['limited'] += 1; c['at the ceiling'] += x == top; c['one cent above it'] += x == top + 1 and top > 0
            if P: c['points just fit'] += p0 + k == P and not n < nn; c['points one too many'] += p0 + k == P + 1; c['passed number'] += n < nn; c['sum above 255'] += p0 + k > 255
            c['limited, beyond the log'] += i > 15; c['limited, points used, then code %d' % r] += bool(cost) and r != 1 and i < 16
        if i >= 0 and not taken and i < 16: c['code %d' % r] += 1
        c['card asked with a negative amount left'] += left < 0 and U(b, 32, 8) != 0
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter(tags); msg = []
    m = Watch(20, p); m.c = c; ck = Checker(); ctl = []; bad = set(); top = 0; reg = seed % 2 and False
    for r in recs:
        w = before(m, r); was = bytes(m.table); k0 = getattr(m, 'dropped', 0); nd = len(m.dead); o = m.apply(r)
        if len(m.dead) == nd: bad |= set(steps(m, r, w, was)); c['steps judged by VE7 to VE9'] += w is not None
        c['dropped, out of reach'] += getattr(m, 'dropped', 0) - k0; c['approvals beyond the reach, proven'] += w is not None and len(m.dead) == nd and front.result(r) == 1 and w[1] >= U(w[2], 64 * (1 + w[0]) + 36, 2) + 16
        if o == 'checkpoint': bad |= {x[0] for x in ck.check(m)}
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
    for a in range(p.A):
        for n in range(p.N):
            q = m.approval(a, n); c['marked'] += q.presentation >> 7; c['approval by a clearing ahead of the record leg'] += bool(q.legs & 1 and q.legs & 2 and not q.presentation >> 7)
    o = v6.out(m); c.update(streams=1, records=len(recs), barriers=m.last_epoch)
    if bad: msg.append((seed, 'invariants', sorted(bad)))
    m2, ctl2, _ = v6.play(p, recs, 20, restart=True)
    if ctl2 != ctl or v6.out(m2) != o: msg.append((seed, 'restart differs'))
    for name, mk in theirs(p, d) if d else ():
        for restart in (False, True):
            x = mk(); i = 0; diff = None; eg, dl = [], []
            for r in recs:
                e = x.epoch if name == 'a' else x.ckpt; x.push(r)
                if r[22] in (TICK, CHECKPOINT):
                    if v6.whole(x) != ctl[i] and diff is None: diff = i
                    i += 1
                e2 = x.epoch if name == 'a' else x.ckpt
                if restart and r[22] == CHECKPOINT and e2 != e: t = v6.whole(x); eg += x.egress; dl += x.dlq; x = mk().load(t, e2)
            if diff is not None or (v6.whole(x), b''.join(eg + x.egress), b''.join(dl + x.dlq)) != o: msg.append((seed, 'differs from entry_' + name, restart, diff))
            c['runs held against the author'] += 1
    off = dataclasses.replace(p, **{k: 0 for k in NAMES}); nocard = [r for r in recs if not (r[22] == 1 and U(r, 20, 2) in (2, 3, 12) and U(r, 32, 8) // 10 ** 14 % 10 == 3)]
    nocard = within(p, nocard); x, y = v6.play(off, nocard, 20), v6.play(off, nocard, 12); c['ENTRY-004'] += 1
    if x[1] != y[1] or v6.out(x[0]) != v6.out(y[0]): msg.append((seed, 'ENTRY-004'))
    calm = [r for r in nocard if not (r[22] == 1 and U(r, 20, 2) == 2 and not front.malformed(r) and front.result(r) == 2 and U(r, 80, 4) <= p.STANDIN_TIMER_MS)]
    calm = within(p, calm); x, y = v6.play(p, calm, 20), v6.play(p, calm, 12); c['ENTRY-005'] += 1
    if x[1] != y[1] or v6.out(x[0]) != v6.out(y[0]): msg.append((seed, 'ENTRY-005'))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); q.add_argument('--every', type=int, default=1); a = q.parse_args(); tot = collections.Counter(); bad = []
    for s in range(a.seed, a.seed + a.n * a.every, a.every):
        c, m = one((s, a.author)); tot += c; bad += m
        if m: print(m, flush=True)
        if (s - a.seed) % 20 == 19: print(s, len(bad), flush=True)
    for k, v in sorted(tot.items()): print(f'{k:62} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
