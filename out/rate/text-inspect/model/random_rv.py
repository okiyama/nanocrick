#!/usr/bin/env python3
"""Own streams for the second rate.  random_rv.py [N SEED] [--author DIR] [--late] [--none]
The generator runs my model as it writes, so it can aim: it pays what the table says is owed, to the cent, one short, one over.  --late: TICKs missing or off midnight.
--none: streams without an offer, version 8 against RV (byte for byte).  Counts are read from the tables, not from what the generator meant."""
import sys, random, struct, collections, argparse
sys.dont_write_bytecode = True
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from cardrules import va
S = 10 ** 9; H = 3600 * S
def make(seed, late=False, none=False):
    z = random.Random(f'rate inspect {seed} {late} {none}'); A = z.choice((1, 1, 2)); start = 21184 + z.randrange(-900, 700); days = z.choice((222, 236, 245, 250, 262, 310)) if not none else z.choice((62, 95, 130))
    N = z.randint(8, 18); p = Params(A, start, days, N, z.randint(1, 3), z.randrange(1, 2 ** 60), z.choice((0, 2000, 3000)), z.choice((0, 4100)), z.choice((3, 7, 30)), 1); C = collections.Counter()
    q = Params(A, start, days, N, p.I, p.RUN_TAG, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, p.HOLD_DAYS, 1)
    m = Model(RV, p); recs = []; t0 = p.START_DAY * DAY_NS; end = t0 + days * DAY_NS
    def put(b): recs.append(b); m.apply(b)
    ac = {}
    for a in range(A):
        cd = z.randint(1, 28); rate = z.choice((3650, 3650, 2499, 1999, 2999, 10000, z.randint(1, 10000))); od = t0 - H + a if z.random() < .85 else t0 + z.randrange(3 * 24) * H + 7 * a
        kind = z.choice((2, 2, 2, 1)); ot = max(od + 5, t0) + z.randrange(1, 30 if kind == 2 else 400) * H; orate = 0 if kind == 2 else z.choice((0, 199, 730, max(0, rate - 1), rate // 2, rate if z.random() < .15 else rate // 3))
        ac[a] = dict(cd=cd, rate=rate, od=od, kind=kind, ot=ot, orate=orate, win=z.choice((1, 1, 1, 1, 2)) if kind == 2 else z.choice((1, 2, 3)), fur=6 if z.random() < .92 else 7, least=z.choice((1, 1, 1000, 5000, 10000)), n=0, pay=0, style=z.choice(('to the cent', 'to the cent', 'one cent left', 'one cent left', 'whole left', 'minimum', 'grace', 'mixed', 'mixed', 'surplus')), parts=[])
    pend = []                                                     # (time, record maker)
    for a, c in ac.items():
        pend.append((c['od'], lambda a=a, c=c: account_open(p, a, c['od'], 99_999_999 if z.random() < .9 else 60000, c['cd'], rate=c['rate'])))
        if not none:
            pend.append((c['ot'], lambda a=a, c=c: rate_offer(p, a, c['ot'], c['least'], c['kind'], c['win'], c['orate'], c['fur'])))
            if z.random() < .1: pend.append((c['ot'] + 9 * H, lambda a=a, c=c: rate_offer(p, a, c['ot'] + 9 * H, 1, 1, 1, 0, 6)))
    for a, c in ac.items():                                        # cycle days early enough that the offer ends inside the run
        pass
    k = 0; ep = 0; day = p.START_DAY; skip = 0
    def buy(a, c, t, x):
        n = c['n']
        if n >= N: return
        c['n'] += 1; conf = z.random() < .9; r = lambda t, f: pend.append((t, f))
        if conf: r(t, lambda: auth_decide(p, a, n, t, x)); r(t, lambda: auth_record(p, a, n, t, x))
        mode = z.randrange(10); w = t + z.randrange(60, 4 * 86400) * S
        if mode < 5: r(w, lambda: part(p, a, n, w, x))
        elif mode < 8:
            ps = z.randint(2, 3); xs = [max(1, x // ps)] * ps
            for i in range(ps): tt = w + z.randrange(0, z.choice((3, 40, 230)) * 86400) * S; r(tt, lambda i=i, tt=tt: part(p, a, n, tt, xs[i], i, int(i < ps - 1)))
        elif mode == 8: r(w, lambda: part(p, a, n, w, max(1, x // 2), 0, 1)); r(w + H, lambda: reversal(p, a, n, w + H, x - x // 2))
        elif not conf and z.random() < .8: r(w, lambda: part(p, a, n, w, x)); r(w + 30 * H, lambda: auth_record(p, a, n, w + 30 * H, x))
        if not conf and mode < 9 and z.random() < .3: r(w + 50 * H, lambda: auth_record(p, a, n, w + 50 * H, x + 1))
    def pay(a, c, t, x):
        if x >= 1: n = c['pay']; c['pay'] += 1; x = min(x, 99_999_999); pend.append((t, lambda: payment(p, a, n, t, x)))
    while True:
        T = day * DAY_NS
        # the instant of the step
        if late and skip == 0 and T > t0 and T < end and z.random() < .12: skip = z.randint(1, 5 if z.random() < .8 else 26)
        if skip == 0 or T in (t0, end): k += 1; put(tick(T, k)); skip = 0 if T == end else skip
        elif z.random() < .2 and T < end: u = T + z.randrange(1, 23) * H; pend.append((u, lambda u=u: tick(u, 0)))
        skip = max(0, skip - 1); ep += 1; put(checkpoint(T, ep))
        if T == end: break
        for a, c in ac.items():
            s = m.auth(a)
            if s.status != 1: continue
            o = m.offer(a); l = m.ledger(a); dm = dom(day); inwin = o.state == 1 and o.first_day <= day <= o.last_day; near = o.state == 1 and day in (o.first_day - 1, o.first_day, o.last_day, o.last_day + 1)
            pr = .3 if near else .12 if inwin else .045; pr = 1 if inwin and day == o.last_day - 6 and not c.get('sure') else pr; c['sure'] = c.get('sure') or inwin and day == o.last_day - 6
            if z.random() < pr and (c['n'] < N - 5 or o.state == 2 or z.random() < .25): buy(a, c, T + z.choice((0, 1, z.randrange(86400), 86399)) * S, z.choice((z.randint(1, 60000), c['least'], max(1, c['least'] - 1), z.randint(c['least'], c['least'] + 40000), z.randint(100, 3000))))
            SS, O, mi = m.parts_of(a); P = l.cycle_payments + l.payments_window; c['due'] = m.statement(a, l.cycles_closed - 1).due_day if l.cycles_closed else 0
            pre = o.state == 1 and dom(day) == c['cd']                                                    # the closing day: pay before the statement
            ends = o.state == 1 and o.offer_kind == 2
            lastc = ends and o.end_day - 27 <= day <= o.end_day
            if lastc and day >= o.end_day - z.choice((0, 0, 1, 5)) and not c.get('endpaid') and c['style'] != 'whole left':
                # how much clears the offer in the turned order: the waterfall with what is new
                bal = o.offer_balance; std = l.posted_balance - bal; have = min(max(0, O - P), bal); need = 0
                if bal: 
                    lo, hi = 0, bal + max(0, std) + 5
                    def leaves(x):
                        g1, g0 = m.divide(l.cycle_payments + x, SS, O, mi, True), m.divide(l.cycle_payments, SS, O, mi, True); sur = max(0, l.cycle_payments + x - SS - O) - max(0, l.cycle_payments - SS - O); return bal - (g1[1] - g0[1]) - min(sur, bal - (g1[1] - g0[1]))
                    while lo < hi: mid = (lo + hi) // 2; lo, hi = (lo, mid) if leaves(mid) == 0 else (mid + 1, hi)
                    x = lo + {'one cent left': -1, 'to the cent': 0}.get(c['style'], z.choice((-1, 0, 0, 1)))
                    t = T + z.randrange(1, 86400) * S; c['endpaid'] = 1
                    if z.random() < .4 and x > 3: h = z.randint(1, x - 1); pay(a, c, t, h); pay(a, c, t + (0 if t % DAY_NS > 86398 * S else 1), x - h)
                    else: pay(a, c, t, x)
            elif c['style'] == 'whole left': pass
            elif c['style'] in ('minimum', 'to the cent', 'one cent left', 'grace'):
                if day == c['due'] - 2 and z.random() < .92 and SS + O:
                    x = mi if c['style'] != 'grace' else z.choice((SS + min(mi, O), SS + min(mi, O), SS + min(mi, O) - 1, SS + min(mi, O) + 1)); x -= P; t = T + z.randrange(86400) * S
                    if x > 2 and z.random() < .4: h = z.randint(1, x - 1); pay(a, c, t, h); pay(a, c, t if z.random() < .5 else t + z.randrange(86400) * S, x - h)
                    else: pay(a, c, t, x)
            elif c['due'] - 24 <= day <= c['due'] + 1 and SS + O and z.random() < .07 or pre and z.random() < .25:
                newo, news = o.offer_purchases, l.cycle_purchases - o.offer_purchases
                x = z.choice((mi, mi - 1, SS, SS + min(mi, O), SS + min(mi, O) - 1, SS + O, SS + O - 1, SS + O + 1, SS + O + max(0, news), SS + O + news + max(1, newo // 2), O, O + mi, z.randint(1, max(2, SS + O)), 1, SS + O + 20000 if c['style'] == 'surplus' else mi)) - (P if z.random() < .5 else 0)
                t = T + z.choice((0, z.randrange(86400), 86399)) * S
                if x > 1 and z.random() < .35: h = z.randint(1, x - 1); pay(a, c, t, h); pay(a, c, t if z.random() < .5 else t + z.randrange(0, 5 * 86400) * S, x - h)
                else: pay(a, c, t, x)
        pend.sort(key=lambda e: e[0]); lim = T + DAY_NS
        while True:
            i = next((i for i, e in enumerate(pend) if e[0] < lim), None)
            if i is None: break
            t, f = pend.pop(i)
            if t >= end: continue
            if t < T: t = T
            put(f())
            pend.sort(key=lambda e: e[0])
        day += 1
    if z.random() < .35 and not none or none and z.random() < .5:                                                     # damage
        C['damaged streams'] += 1
        for _ in range(z.randint(1, 5)):
            i = z.randrange(2, len(recs)); r = recs[i]; w = z.randrange(5)
            if r[22] != 1: continue
            if w == 0: recs.insert(z.randrange(i, len(recs)), r)
            elif w == 1: recs.insert(z.randrange(1, len(recs)), recs.pop(i))
            elif w == 2: recs.pop(i)
            elif w == 3: b = bytearray(r); b[z.choice((64, 66, 68, 70, 72, 16, 21, 23, 24, 32, 8, 90))] ^= 1 << z.randrange(8); z.random() < .8 and seal(b); recs[i] = bytes(b)
            else: b = bytearray(r); b[24:32] = struct.pack('<q', z.choice((0, -1, 10 ** 8, 99_999_999, 1))); seal(b); recs[i] = bytes(b)
    return p, recs, C
def play(p, recs, R=RV, judge=True, every=False, stops=(), mutate=(), M=Model):
    m = M(R, p, mutate); j = va.Judge(m) if judge else None; ck = Checker(); bad = collections.OrderedDict(); at = []; n = 0
    for r in recs:
        o = m.apply(r)
        if j: j.record(m, r, o)
        if r[22] == TICK:
            if j: j.tick(m, struct.unpack_from('<Q', r, 8)[0])
            at.append(bytes(m.table))
        elif o == 'checkpoint':
            n += 1
            if j:
                for x in ck.check(m) | j.barrier(m): bad.setdefault(x, n)
            if every or n in stops: m = resume(m)
    return m, at, bad, j
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def events(m, C):
    """What happened, read from the last table and the payments that were taken."""
    p = m.p
    for a in range(p.A):
        o, l, s = m.offer(a), m.ledger(a), m.auth(a); C[f'offer state {o.state} kind {o.offer_kind}'] += 1
        for c in range(l.cycles_closed):
            t, w = m.statement(a, c), m.offer_statement(a, c); z, zw = (m.statement(a, c - 1), m.offer_statement(a, c - 1)) if c else (None, None); O = zw.offer_balance if c else 0; SS = max(0, z.new_balance - O) if c else 0; mi = z.minimum_due if c else 0; P = t.payments
            if not w.status: continue
            C['offer cycles'] += 1; tu = va.turned(m, a, t.closing_day); C['turned cycles'] += tu
            C['  both parts above 0, P above the minimum'] += bool(SS and O and P > mi); C['  the same in a turned cycle'] += bool(SS and O and P > mi and tu)
            C['P above S + O (surplus)'] += P > SS + O; so, sn = w.offer_purchases, t.purchases - w.offer_purchases
            C['  surplus with new debits of both balances'] += bool(P > SS + O and so and sn); C['  surplus that reached a new offer purchase'] += bool(P > SS + O and w.offer_paid > O + m.interest_of(a, c, 1)); C['payment without any statement balance'] += bool(P and not SS + O)
            C['P exactly S + min(m, O)'] += bool(SS and O and P == SS + min(mi, O)); C['  one cent less'] += bool(SS and O and P == SS + min(mi, O) - 1); C['P exactly S + O'] += bool(P and P == SS + O)
            C['statement with a credit'] += t.new_balance - w.offer_balance < 0; C['only the standard part lost grace'] += bool(t.flags & 2 and not w.flags & 1 and o.offer_kind == 1); C['only the offer part lost grace'] += bool(w.flags & 1 and not t.flags & 2)
            C['late cut'] += t.cut_day != t.closing_day + 1
            if o.offer_kind == 2 and t.closing_day == o.end_day:
                left = O + w.offer_purchases - w.offer_paid; C['deferred offers ended'] += 1; i3 = m.interest_of(a, c, 2)
                bought = sum(m.offer_statement(a, x).offer_purchases for x in range(c + 1)); C['  with purchases of the offer'] += bool(bought); C['  left: exactly 1 cent'] += left == 1; C['  left: the whole, nothing ever paid on it'] += bool(left and left == bought); C['  left: other'] += bool(left > 1 and left != bought)
                C['  left 0, paid off in the last cycle'] += bool(not left and w.offer_paid); C['  accrued interest charged above 0'] += i3 > 0; C['  new offer debit in the last cycle'] += bool(w.offer_purchases); C['  and an i3 that decides the minimum'] += bool(i3 and t.minimum_due != minimum_due(t.new_balance, t.late_fee + m.interest_of(a, c, 0)))
        for n in range(p.N):
            f = m.approval(a, n).flags; C['approvals IN_OFFER'] += bool(f & 16); C['  with NO_APPROVAL'] += f & 17 == 17
def pay_events(p, recs, C):
    """Payments: two or more credited in one cycle; before their statement (on the closing day); two in one window."""
    m = Model(RV, p); per = collections.Counter(); win = collections.Counter()
    for r in recs:
        o = m.apply(r)
        if o == 'accepted' and r[20] == 5:
            a = struct.unpack_from('<I', r, 16)[0] - 1 - p.A; l = m.ledger(a); per[a, l.cycles_closed] += 1; win[a, m.world.windows_settled] += 1
            d = m.p.START_DAY + m.world.days_closed; C['payment on a closing day, before its statement'] += m.auth(a).status == 1 and dom(d) == m.auth(a).cycle_day and m.offer(a).state == 1
            C['payment while a balance exists that no statement has'] += m.offer(a).state == 1 and l.cycle_purchases > 0
    C['cycles with two payments or more'] += sum(v > 1 for v in per.values()); C['windows with two payments or more'] += sum(v > 1 for v in win.values())
def one(job):
    seed, late, none, author = job; p, recs, C = make(seed, late, none); msg = []; z = random.Random(seed)
    m, at, bad, j = play(p, recs); C.update({'streams': 1, 'records': len(recs), 'barriers': m.last_epoch, 'dead letters': len(m.dead), 'values recounted': j.r.values})
    if bad: msg.append((seed, 'invariants', list(bad.items())[:4]))
    events(m, C); pay_events(p, recs, C)
    x = play(p, recs, judge=False, every=True)
    if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    if none:
        import dataclasses; p8 = dataclasses.replace(p, OFFERS=None); y, at8, bad8, _ = play(p8, recs, R=8); p0 = dataclasses.replace(p, OFFERS=0); w, at0, bad0, _ = play(p0, recs)
        big = 64 * p.old_count; C['pairs 8 and RV'] += 1; hit = any(struct.unpack_from('<I', r, 16)[0] >= p.old_count or r[20] == 16 and r[22] == 1 for r in recs)
        C['  streams with a record of kind 16 or a domain behind the table'] += hit
        if bad8 or bad0: msg.append((seed, 'invariants at 8 or OFFERS 0', list(bad8)[:3], list(bad0)[:3]))
        if at8 != at0 or out(y) != out(w): msg.append((seed, '8 and OFFERS 0 differ'))
        if not hit and ([t[:big] for t in at] != at8 or any(any(t[big:]) for t in at) or out(m)[1:] != out(y)[1:]): msg.append((seed, '8 and OFFERS 1 differ'))
    if author:
        from theirs import theirs
        for name, at2, o2 in theirs(p, recs, author):
            i = next((i for i, (x, y) in enumerate(zip(at, at2)) if x != y), None)
            if i is not None or len(at) != len(at2) or o2 != out(m): msg.append((seed, f'differs from the author\'s {name}', i))
        C['compared with the author'] += 1
    return C, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=60); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); q.add_argument('--late', action='store_true'); q.add_argument('--none', action='store_true'); q.add_argument('-j', type=int, default=3); a = q.parse_args()
    tot = collections.Counter(); bad = []
    with Pool(a.j) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.late, a.none, a.author) for s in range(a.seed, a.seed + a.n)], 2): tot.update(c); bad += m
    for k, v in tot.items(): print(f'{k:62} {v}')
    print(len(bad), 'faults'); [print('  ', b) for b in bad[:12]]
