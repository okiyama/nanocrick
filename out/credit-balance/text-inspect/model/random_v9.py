#!/usr/bin/env python3
"""Own random streams for rules version 9.  random_v9.py STREAMS SEED [--author DIR] [--procs N]
Requests, parts, reversals, limits and payments come from my version 7 stories, over 35 to 130 days with holds of 1 to 45 days so that parts cross cuts; refunds are aimed:
before the purchase, in its window, after it, around the cut, on the due day, the day after, in the window that ends the due day, two in one step in both number orders,
over the purchase by one cent, over everything owed, unnamed, for expired, reversed, declined or empty slots, repeated, with a payment in one window; TICKs missing around due days.
Per stream: my invariants at every barrier; a restart at every barrier and at extra unaligned CHECKPOINTs; F = 0 or no refund against version 7; the author's two models."""
import sys, random, collections, struct, argparse, os
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
import random_v7 as rv, inspect
S = 10 ** 9; H = 3600 * S; U = rv.U
src = inspect.getsource(rv.make).replace("def make(", "def base(").replace("z.choice((6, 9, 14, 35, 35, 70))", "z.choice((35, 66, 66, 100, 130))").replace("hold = z.randint(1, min(9, D))", "hold = z.choice((2, 7, 20, 45))").replace("A = z.randint(1, 3)", "A = z.randint(1, 2)").replace("99_999_999 if limit > 10 ** 9 else 500", "z.randint(2500, 9000)").replace("z.randint(1, N)", "z.randint(N // 2, N)").replace("N = z.choice((6, 9, 17, 24))", "N = z.choice((4, 6, 9))").replace("z.choice((0, 3000)), z.choice((0, 4100))", "z.choice((0, 3000, 3000, 60)), z.choice((0, 4100, 4100, 90))").replace("cd = z.randint(1, 28)", "cd = min(28, dom(start + z.randrange(0, 12)))").replace("od = z.choice((0, 0, 1))", "od = 0").replace("z.choice((0, 0, 1, 3))", "z.choice((0, 0, 0, 1))").replace("z.choice((90_000, 5_000_000, 10 ** 10, 10 ** 10))", "z.choice((90_000, 5_000_000, 99_999_999, 99_999_999))").replace("P = z.choice((6, 6, 12, 24))", "P = z.choice((12, 24, 24))").replace("return p, recs + [eos(end)], tags", "return p, recs, tags, P")
ns = dict(vars(rv)); exec(src, ns); base = ns['base']
def due_days(p, cd):
    out = []
    for d in range(p.START_DAY, p.START_DAY + p.DAYS):
        if dom(d) == cd and len(out) < p.C:
            e = cd + 23 if cd <= 5 else cd - 5; u = d + 1 + 21
            while dom(u) != e: u += 1
            out.append((d, u))
    return out
def make(seed, refunds=True, F=None):
    p0, recs, tags, P = base(f'9/{seed}'); z = random.Random(f'v9 mine {seed}')
    F = F if F is not None else z.choice((1, 2, 4, 6, 8)); p = Params(p0.A, p0.START_DAY, p0.DAYS, p0.N, p0.I, p0.RUN_TAG, p0.LATE_FEE_FIRST, p0.LATE_FEE_REPEAT, p0.HOLD_DAYS, F)
    t0 = p.START_DAY * DAY_NS; end = t0 + p.DAYS * DAY_NS; info = collections.defaultdict(list); req = {}; cds = {}
    for r in recs:
        if r[22] != 1: continue
        k, t = U(r, 20, 2), U(r, 8, 8); x = int.from_bytes(r[24:32], 'little', signed=True)
        if k == 1: cds.setdefault(U(r, 16, 4) - 1, r[64])
        if k == 4 and 0 < x < 10 ** 8: info[U(r, 68, 4)].append((t, x))
        if k == 2: req.setdefault(U(r, 68, 4), (t, x))
    new = []
    q = lambda t: (t // (P * H) + 1) * P * H
    if refunds:
        for a in range(p.A):
            dd = due_days(p, cds.get(a, 1)); k = 0; order = list(range(F)); z.random() < .5 and z.shuffle(order); last = None
            while k < F:
                own = [i for i in info if p.approval(a, 0) <= i < p.approval(a, 0) + p.N]; ap = z.choice(own) if own and z.random() < .85 else z.choice((0, z.randrange(p.approval(a, 0), p.approval(a, 0) + p.N)))
                parts = info.get(ap, []); tot = sum(x for _, x in parts) or req.get(ap, (0, z.randint(1, 60000)))[1]; tp = z.choice(parts)[0] if parts else t0 + z.randrange(p.DAYS * 86400) * S
                w = z.randrange(9)
                t = (tp + z.randrange(1, 40 * 86400) * S if w < 2 else tp - z.randrange(1, 3 * 86400) * S if w == 2 else tp + z.choice((0, 1, 60)) * S if w == 3 else tp + z.randrange(1, 9 * 86400) * S if w == 4
                     else z.choice(dd)[0] * DAY_NS + DAY_NS + z.choice((-1, 1)) * z.randrange(1, 30 * 3600) * S if w == 5 and dd
                     else z.choice(dd)[1] * DAY_NS + z.randrange(0, 86400) * S + z.choice((0, 0, DAY_NS)) if dd else tp)
                if last and z.random() < .35: t = last + z.choice((0, 0, 1, P * 3600)) * S; tags['two refunds near each other'] += 1
                t = min(max(t, t0), end - S); last = t
                x = z.choice((tot, tot, max(1, tot // 2), tot + 1, max(1, tot - 1), z.choice(parts)[1] if parts else tot, tot + z.randint(1, 10 ** 5), z.randint(1, 60000), 1)); x = min(x, 99_999_999)
                num = order[k]; new.append((t, refund(p, a, num, t, x, ap if z.random() > .12 else 0, merchant=z.randrange(9)))); tags['refunds'] += 1
                if z.random() < .15: t2 = min(end - S, t + z.choice((0, 1, 86400, 86400 * 30)) * S); new.append((t2, refund(p, a, num, t2, z.choice((x, 5)), z.choice((ap, 0))))); tags['repeats'] += 1
                if z.random() < .25: y = z.randint(1, 60000); n = 100 + k; new.append((t, payment(p, a, n, t, z.choice((y, 2500, x))))); tags['payment beside a refund'] += 1
                k += 1 + (z.random() < (.1 if seed % 2 else .5))
            for _ in range(z.random() < .15): new.append((t0 + H, refund(p, a, F + z.randint(0, 2), t0 + H, 5, 0))); tags['beyond the last place'] += 1
            if z.random() < .3:                         # damaged
                b = bytearray(z.choice(new)[1]) if new else None
                if b: o = z.choice((64, 68, 69, 80, 127, 16, 20, 24, 27)); b[o] ^= z.choice((1, 2, 128)); seal(b); new.append((U(b, 8, 8), bytes(b))); tags['damaged refund'] += 1
    # merge: a record stands after every TICK at or before its time
    out = []; z.random() < .5 and new.reverse(); new.sort(key=lambda e: e[0]); i = 0
    for r in recs:
        t = U(r, 8, 8)
        while i < len(new) and new[i][0] < t: out.append(new[i][1]); i += 1
        out.append(r)
    out += [b for _, b in new[i:]]
    # TICKs missing across a due day or a cut
    if z.random() < .5:
        a = z.randrange(p.A); dd = due_days(p, cds.get(a, 1))
        for c, u in dd:
            if z.random() < .5:
                m = z.choice((c, u, u)); lo, hi = m * DAY_NS - z.randrange(0, 3) * DAY_NS // 2, m * DAY_NS + z.randrange(1, 5) * DAY_NS; tags['TICKs missing'] += 1
                out = [r for r in out if not (r[22] == TICK and lo < U(r, 8, 8) < hi and U(r, 8, 8) not in (t0, end))]
    # extra CHECKPOINTs anywhere, epochs renumbered
    for _ in range(z.choice((0, 0, 6))):
        i = z.randrange(1, len(out)); out.insert(i, checkpoint(U(out[i - 1], 8, 8), 1)); tags['unaligned CHECKPOINT'] += 1
    # payments to the cent: what my own model requires on each due day, one less, or one more
    if refunds:
        m = Model(9, p); ins = []; seen = collections.Counter(); prev = {}
        for i, r in enumerate(out):
            if r[22] == TICK:
                for a in range(p.A):
                    v = m.ledger(a).cycles_closed
                    if 1 <= v <= m.C and (a, v) not in prev:
                        u = m.statement(a, v - 1).due_day; ts = U(r, 8, 8)
                        if ts // DAY_NS > u and m.world.last_settle_ns // DAY_NS <= u:
                            prev[a, v] = 1
                            # refunds that still wait count as well: settle a copy
                            w = resume(m); w.tick(max(m.world.last_settle_ns + 1, min(ts, (u + 1) * DAY_NS) - 1)); gap = w.required(a, v - 1) - w.ledger(a).cycle_payments
                            free = [k for k in range(p.F) if not w.refund(a, k).legs and not any(U(b, 16, 4) == p.refund(a, k) for _, b in new)]
                            if free and w.left(a, v - 1) and z.random() < .6:
                                lf = w.left(a, v - 1); x = lf + z.choice((-1, 0, 1, -2499, -2500, -2501, -w.ledger(a).cycle_payments, 1000))
                                olds = [n for n in range(p.N) if w.approval(a, n).posted and w.approval(a, n).last_cycle < v] + [n for n in range(p.N) if w.approval(a, n).posted]
                                if x > 0: ins.append((i, refund(p, a, free[0], max(t0, U(out[i - 1], 8, 8)), min(x, 99_999_999), p.approval(a, olds[0]) if olds and z.random() < .8 else 0))); tags['refund to the cent'] += 1; m.apply(ins[-1][1])
                                w = resume(m); w.tick(max(m.world.last_settle_ns + 1, min(ts, (u + 1) * DAY_NS) - 1)); gap = w.required(a, v - 1) - w.ledger(a).cycle_payments
                            if gap > 0 and z.random() < .7:
                                x = gap + z.choice((-1, 0, 0, 1)); seen[a] += 1
                                if x > 0: ins.append((i, payment(p, a, 1000 + v, max(t0, U(out[i - 1], 8, 8)), min(x, 99_999_999)))); tags['payment to the cent'] += 1; m.apply(ins[-1][1])
            if r[22] != CHECKPOINT: m.apply(r)
        for i, b in reversed(ins): out.insert(i, b)
    e = 0; fin = []
    for r in out:
        if r[22] == CHECKPOINT: e += 1; r = checkpoint(U(r, 8, 8), e)
        fin.append(r)
    return p, fin + [eos(end)], tags
def play(R, p, recs, check=False, every=False, mutate=()):
    m = Model(R, p, mutate); ctl = []; bad = {}; ck = Checker(); n = 0
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1
            if check:
                for x in ck.check(m): bad.setdefault(x[0], (n, x))
            if every: m = resume(m, R)
    return m, ctl, bad, n
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def one(job):
    seed, d = job; p, recs, tags = make(seed); c = collections.Counter(tags); msg = []
    m, ctl, bad, n = play(9, p, recs, check=True); c.update(streams=1, records=len(recs), barriers=n, dead=len(m.dead))
    if bad: msg.append((seed, 'invariants', bad))
    x = play(9, p, recs, every=True)
    if x[1] != ctl or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    for a in range(p.A):
        l = m.ledger(a)
        for k in range(p.F):
            r = m.refund(a, k)
            if r.state:
                c[f'marks {r.marks}'] += 1; c['new and old'] += 0 < r.new_part < r.refund_amount; c['all new'] += r.new_part == r.refund_amount
        for j in range(1, min(l.cycles_closed, m.C)):
            z, y = m.statement(a, j - 1), m.statement(a, j)
            if z.due_day < y.closing_day:
                rq = m.required(a, j - 1, False); c['due tests'] += 1; c['less required than the minimum'] += rq < z.minimum_due; c['fee'] += y.late_fee > 0; c['spared by a refund'] += rq < z.minimum_due and not y.flags & 1 and y.payments < z.minimum_due
        c['in credit at the end'] += l.posted_balance < 0
    # no refund: version 7 and version 9 differ in two fields
    p7, r7, _ = make(seed, refunds=False); q0 = Params(*(p7.A, p7.START_DAY, p7.DAYS, p7.N, p7.I, p7.RUN_TAG, p7.LATE_FEE_FIRST, p7.LATE_FEE_REPEAT, p7.HOLD_DAYS, 0))
    y = play(7, p7, r7); y9 = play(9, p7, r7); y0 = play(9, q0, r7); size = p7.slot_count * 64
    def f(t):
        t = bytearray(t)
        for i in range(p7.approval(0, 0), p7.slot_count): t[64 * i + 32:64 * i + 36] = bytes(4); t[64 * i + 51] = 0
        return bytes(t)
    if y[1] != [f(t[:size]) for t in y9[1]] or any(any(t[size:]) for t in y9[1]) or out(y[0])[1:] != out(y9[0])[1:]: msg.append((seed, 'REFUND-005'))
    if y[1] != [f(t) for t in y0[1]] or out(y[0])[1:] != out(y0[0])[1:]: msg.append((seed, 'REFUND-004'))
    p0 = q0; w7 = play(7, p, recs); w0 = play(9, Params(p.A, p.START_DAY, p.DAYS, p.N, p.I, p.RUN_TAG, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, p.HOLD_DAYS, 0), recs)
    if w7[1] != [f(t) for t in w0[1]] or out(w7[0])[1:] != out(w0[0])[1:]: msg.append((seed, 'REFUND-004 over refund records'))
    if d:
        for name, ctl2, o in theirs(p, recs, d):
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from refunds_{name}', i))
    return c, msg
def theirs(p, recs, d):
    for q in (d, d + '/../approval-parts', d + '/../mid-year-rule', d + '/..'):
        if q not in sys.path: sys.path.append(q)
    import adapter9
    yield from adapter9.run(p, recs)
def main(fn=one):
    q = argparse.ArgumentParser(); q.add_argument('n', type=int); q.add_argument('seed', type=int); q.add_argument('--author'); q.add_argument('--procs', type=int, default=3); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(a.procs) as pool:
        for c, m in pool.imap_unordered(fn, [(s, a.author) for s in range(a.seed, a.seed + a.n)], 4): tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:42} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
if __name__ == '__main__': main()
