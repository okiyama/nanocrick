#!/usr/bin/env python3
"""Own random streams for rules version 8.   random_v8.py [STREAMS SEED] [--author DIR] [--seven]
The stream is made while my model runs, so that payments land on the balance or the minimum, one cent beside them, in the last second of the due day or the first after it.
Judged: my invariants with the recount at every barrier; the interest of every cut statement against a sum of exact fractions, one per day; a restart from the table after
every barrier and after three of them alone; with DIR (the directory `interest`) the author's two models after every TICK and CHECKPOINT; with --seven versions 7 and 8 at rates of 0."""
import sys, random, collections, struct, argparse, heapq
from fractions import Fraction
from multiprocessing import Pool
from cardrules import *
from cardrules.records import *
from cardrules.model import interest, year
from cardrules import recount as rc
sys.dont_write_bytecode = True
S = 10 ** 9; H = 3600 * S; D = DAY_NS
def opening(p, a, ts, limit, cyc, rate, R=8):
    b = bytearray(account_open(p, a, ts, limit, cyc)); b[66:68] = rate.to_bytes(2, 'little') if R >= 8 else b'\0\0'; seal(b); return bytes(b)
PAYS = ('full last second', 'full one second late', 'full early', 'one cent short', 'one cent over', 'min', 'min less one', 'part', 'none', 'split out of turn', 'split late', 'lost', 'over', 'before the cut', 'on the close')
def make(seed, zero=False):
    z = random.Random(f'v8 mine {seed}'); tags = collections.Counter()
    A = z.choice((1, 1, 2)); days = z.choice((40, 75, 75, 100, 135, 200)); hold = z.randint(1, 9)
    start = z.choice((21184, 21215, 21458, 21500, 20900)) + z.randrange(28); N = z.choice((8, 16, 24))
    p = Params(A, start, days, N, 3, z.randrange(1, 2 ** 62), z.choice((0, 3000, 3000, 65535)), z.choice((0, 4100, 4100, 65535)), hold)
    P = z.choice((6, 12, 24, 24)); t0, end = start * D, (start + days) * D; ticks = []; t = t0; gappy = z.random() < .7
    while t <= end:
        ticks.append(t); s = P * H
        if gappy and z.random() < .05:
            s = z.choice((1, 2, 3, 6, 11, 29, 45)) * D; tags['gap'] += 1
            if z.random() < .6: x = t // D * D + s + D + z.choice((1, H, 5 * H + 1, 23 * H)); (x < end) and (ticks.append(x) or tags.update({'TICK after midnight behind a gap': 1})); s += 2 * D
        t = (t + s) // D * D if s >= D else t + s
    m = Model(8, p); recs = []
    def put(b): o = m.apply(b); recs.append(b); return o
    acc = []
    for a in range(A):
        w = dict(n=0, pn=0, cyc=z.choice((1, 5, 6, 14, 27, 28, z.randint(1, 28))), rate=0 if zero else z.choice((0, 1, 999, 1999, 2499, 3650, 9973, 10000, z.randrange(10001))), cut=0,
                 mix=z.choice((PAYS, ('full last second', 'full early', 'one cent short'), ('min', 'min less one', 'none'), ('full last second', 'none', 'full early'))), big=z.choice((400, 30000, 500000, 99_999_999)))
        w['open'] = z.choice((t0 - H, t0 - H, t0 - H, t0 + z.randrange(20 * 86400) * S)); acc.append(w)
    Q = []; k = 0
    def later(t, f): nonlocal k; k += 1; heapq.heappush(Q, (min(max(t, t0 - H), end - 1), k, f))
    for a, w in enumerate(acc):
        later(w['open'], opening(p, a, w['open'], z.choice((60000, 10 ** 7, 99_999_999)), w['cyc'], w['rate']))
        if z.random() < .25: later(w['open'], limit_set(p, a, max(w['open'], t0), z.choice((1, 2, 4)))); tags['request limit'] += 1
        for n in range(N):
            t = t0 + z.randrange(days * 86400) * S; c = acc[a]['cyc']
            if z.random() < .3: t = t // D * D + z.choice((0, D - S)); 
            x = z.randint(1, w['big']); st = z.choice(('whole', 'whole', 'two parts', 'parts over the hold', 'parts over days', 'reversed after a part', 'reversed', 'no request', 'never', 'number twice', 'over'))
            tags['purchase: ' + st] += 1
            if st != 'no request': later(t, auth_decide(p, a, n, t, x)); later(t, auth_record(p, a, n, t, x))
            C = lambda dt, x, no=0, more=0: x > 0 and later(t + dt, part(p, a, n, min(t + dt, end - S), x, no, more)); y = max(1, x // 3); q = z.randrange(1, 3 * 86400) * S
            if st == 'whole' or st == 'no request': C(q, x)
            elif st == 'over': C(q, min(99_999_999, x + 700))
            elif st == 'two parts': C(q, y, 3, 1); C(q + z.randrange(1, 50) * H, x - y, 7, 0)
            elif st == 'parts over the hold': C(q, y, 0, 1); C(q + (hold + z.randrange(1, 40)) * D, x - y, 1, 0)
            elif st == 'parts over days': [C(q + i * z.randrange(1, 12) * D, y, i, 1) for i in range(3)]
            elif st == 'reversed after a part': C(q, y, 0, 1); later(t + 2 * q, reversal(p, a, n, min(t + 2 * q, end - S), z.choice((x, x - y or 1, 1)))); C(3 * q, y, 1, 1)
            elif st == 'reversed': later(t + q, reversal(p, a, n, min(t + q, end - S), x))
            elif st == 'number twice': C(q, y, 0, 1); C(q + z.randrange(1, 90) * H, x, 0, 1); C(q + z.randrange(1, 90) * H, max(1, x - y), 1, 0)
    ep = 0
    for i, t in enumerate(ticks):
        while Q and Q[0][0] < t:                                             # what stands before this TICK
            _, _, f = heapq.heappop(Q); put(f)
        if z.random() < .02: put(tick(z.choice((t0 - 1, end + 1, max(t0, t - 1)))))
        put(tick(t))
        if t % D == 0 or z.random() < .1: ep += 1; put(checkpoint(t, ep))
        if z.random() < .02 and recs: r = z.choice(recs[-60:]); r[22] == 1 and put(r) and tags.update({'repeated record': 1})
        for a, w in enumerate(acc):
            l = m.ledger(a); v = l.cycles_closed
            if not v or v == w['cut']: continue
            w['cut'] = v; s = m.statement(a, v - 1); due = (s.due_day + 1) * D; full, least = s.new_balance, s.minimum_due
            if full <= 0: continue
            how = z.choice(w['mix']); tags['payment: ' + how] += 1; last = due - S
            def pay(t, x, number=None):
                while x > 0:
                    y = min(x, 99_999_999)
                    if number is None: later(t, payment(p, a, w['pn'], min(t, end - S), y)); w['pn'] += 1
                    else: later(t, payment(p, a, number, min(t, end - S), y))
                    x -= y
            if how == 'full last second': pay(last, full)
            elif how == 'full one second late': pay(due, full)
            elif how == 'full early': pay(t + z.randrange(1, 15 * 86400) * S, full)
            elif how == 'one cent short': pay(last, full - 1)
            elif how == 'one cent over': pay(last, full + 1)
            elif how == 'over': pay(last - 3 * D, full + 50_000)
            elif how == 'min': pay(last, least)
            elif how == 'min less one': pay(last, least - 1)
            elif how == 'part': pay(last - z.randrange(10 * 86400) * S, z.randint(1, full)); pay(last + z.randrange(1, 6 * 86400) * S, z.randint(1, full))
            elif how in ('split out of turn', 'split late', 'lost') and full < 99_999_999 and full > 1:
                g = {'lost': 7}.get(how, z.randint(1, 5)); n0 = w['pn']; w['pn'] += g + 1; x = z.randint(1, full - 1)
                pay(last - 4 * D, x, n0 + g); pay(due + H if how == 'split late' else last - D, full - x, n0)
            elif how == 'on the close': pay((s.closing_day + 32) * D, full)
            elif how == 'before the cut': pay(t + 26 * D, max(1, full // 2)); pay(last, full - full // 2)
    if z.random() < .3: put(payment(p, 0, acc[0]['pn'], end - S, 99))
    put(checkpoint(end, ep + 1)); put(eos(end))
    return p, recs, tags
def exact(m, a):
    """floor of a sum of exact daily fractions for each cut statement: a charge is Fraction(balance) * rate / (365 * 10000) for every day, by the recount's balances."""
    st = [m.statement(a, c) for c in range(m.ledger(a).cycles_closed)]; rate = m.auth(a).rate; out = []
    for c, (where, got, Q) in enumerate(list(rc.recount(m, a, len(st)))[:len(st)]): out.append(Fraction(Q * rate, 3_650_000))
    return st, out
def play(R, p, recs, stops=(), check=False, every=False):
    m = Model(R, p); at = []; ctl = []; n = 0; bad = set(); ck = Checker()
    for r in recs:
        o = m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if o == 'checkpoint':
            n += 1; at.append(bytes(m.table))
            if check: bad |= ck.check(m)
            if every or n in stops: m = resume(m)
    return m, at, ctl, bad
out = lambda m: (bytes(m.table), b''.join(m.egress), b''.join(m.dead))
def strip(t, p):
    t = bytearray(t)
    for a in range(p.A):
        i = 64 * p.ledger(a); t[i + 40:i + 48] = bytes(8); t[i + 57] = 0
        for c in range(p.C): i = 64 * p.statement(a, c); t[i + 56:i + 64] = bytes(8); t[i + 41] &= ~2
    return bytes(t)
def theirs(p, recs, d):
    if d not in sys.path: sys.path.insert(0, d)
    import interest_check as ic
    par = dict(R=8, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS)
    ms = ic.new_a(par), ic.new_b(par)
    for name, m in zip('ab', ms):
        ctl = []
        for r in recs:
            m.push(r)
            if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(ic.table(m)))
        yield name, ctl, (bytes(ic.table(m)), b''.join(m.egress), b''.join(m.dlq))
    yield 'text', ic.texts(*ms), None
def text(m, a):
    from cardrules.model import iso
    r = m.auth(a).rate; st = [m.statement(a, c) for c in range(m.ledger(a).cycles_closed)]; res = []
    for c, s in enumerate(st):
        y = sum(interest(x.interest_sum, r) for x in st[:c + 1] if year(x.closing_day) == year(s.closing_day))
        res.append(('%d.%02d%%' % divmod(r, 100), s.interest_sum, interest(s.interest_sum, r), y, None if s.new_balance <= 0 or not r else 'none' if s.flags & 2 else iso(s.due_day)))
    return res
def one(job):
    seed, d, seven = job; p, recs, tags = make(seed, zero=seven); c = collections.Counter(tags); msg = []; z = random.Random(seed)
    m, at, ctl, bad = play(8, p, recs, check=True); c.update({'streams': 1, 'records': len(recs), 'barriers': len(at), 'dead letters': len(m.dead)})
    if bad: msg.append((seed, 'invariants', sorted(map(str, bad))[:6]))
    for a in range(p.A):
        st, ex = exact(m, a); fl = [s.flags >> 1 for s in st]; rate = m.auth(a).rate; lost = Fraction(0)
        for j, (s, e) in enumerate(zip(st, ex)):
            i = interest(s.interest_sum, rate)
            if i != e.__floor__() or not 0 <= e - i < 1: msg.append((seed, 'exact fraction', a, j))
            lost += e - i; c['statements'] += 1; c['statements with interest'] += i > 0; c['grace lost'] += fl[j] and not (j and fl[j - 1]); c['failed again in a charged cycle'] += bool(j and fl[j] and fl[j - 1])
            c['paid in full in a charged cycle'] += bool(j and fl[j - 1] and not fl[j]); c['free after a regained one'] += bool(j > 1 and fl[j - 2] and not fl[j - 1] and not fl[j]); c['minimum decided by interest'] += 2500 < s.minimum_due < s.new_balance and i > 0
            c['late fee capped by a minimum with interest'] += bool(j and s.late_fee and s.late_fee == st[j - 1].minimum_due and st[j - 1].interest_sum); c['cut late'] += s.cut_day > s.closing_day + 1
        n = sum(1 for e in ex if e); c['max cents x1000 given away by one account'] = max(c['max cents x1000 given away by one account'], int(lost * 1000)); lost >= max(1, n) and msg.append((seed, 'bound', a))
    x = play(8, p, recs, every=True)
    if x[1] != at or x[2] != ctl or out(x[0]) != out(m): msg.append((seed, 'restart at every barrier'))
    x = play(8, p, recs, stops=z.sample(range(1, len(at) + 1), min(3, len(at))))
    if x[1] != at or out(x[0]) != out(m): msg.append((seed, 'restart at three'))
    if seven:
        y = play(7, p, recs); c['pairs 7 and 8'] += 1
        if [strip(t, p) for t in ctl] != y[2] or out(m)[1:] != out(y[0])[1:]: msg.append((seed, '7 and 8 differ'))
    if d:
        for name, ctl2, o in theirs(p, recs, d):
            if name == 'text': ctl2 == ([[*map(tuple, text(m, a))] for a in range(p.A)],) * 2 or msg.append((seed, 'text', ctl2[0] == ctl2[1])); continue
            i = next((i for i, (x, y) in enumerate(zip(ctl, ctl2)) if x != y), None)
            if i is not None or o != out(m): msg.append((seed, f'differs from interest_{name}', i))
    return c, msg
if __name__ == '__main__':
    q = argparse.ArgumentParser(); q.add_argument('n', nargs='?', type=int, default=200); q.add_argument('seed', nargs='?', type=int, default=0); q.add_argument('--author'); q.add_argument('--seven', action='store_true'); a = q.parse_args()
    tot = collections.Counter(); bad = []; top = 0
    with Pool(3) as pool:
        for c, m in pool.imap_unordered(one, [(s, a.author, a.seven) for s in range(a.seed, a.seed + a.n)], 2): top = max(top, c.pop('max cents x1000 given away by one account', 0)); tot += c; bad += m
    for k, v in sorted(tot.items()): print(f'{k:46} {v}')
    print('most given away by one account, thousandths of a cent', top); print(len(bad), 'faults'); [print('  ', b) for b in bad[:20]]
