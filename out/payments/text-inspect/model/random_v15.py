#!/usr/bin/env python3
"""Own random streams for rules version 15.   random_v15.py STREAMS SEED [--author DIR] [--wrong NAME]
Judged at every barrier: (1) the ghost: a day-by-day account, exact fractions, in which every payment returned so far was credited with 0 (balance, sum, marks, kept figures, the sum of every
cut statement as known at its cut); (2) my invariants of the sums, the held money and the bound; (3) with rates of the late fee 0 and a wide limit, the SAME stream without the returned payments
and without their returns, run through the same program: the equality the version rests on; (4) restarts; (5) with DIR the author's two models after every TICK and CHECKPOINT."""
import sys, random, collections, heapq
from fractions import Fraction
from multiprocessing import Pool
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import interest, minimum_due
from cardrules.pay import *
NS = 10 ** 9; H = 3600 * NS; D = DAY_NS
def opening(p, a, ts, limit, cyc, rate):
    b = bytearray(account_open(p, a, ts, limit, cyc)); b[66:68] = rate.to_bytes(2, 'little'); seal(b); return bytes(b)
HOW = ('full', 'full', 'full early', 'full last day', 'min', 'min', 'min less one', 'half twice', 'over', 'far over', 'late', 'none', 'balance now')
WHEN = ('same cycle', 'before due', 'after due', 'one close', 'two closes', 'three closes', '60', '61', '59', 'long', 'same step', 'before it', 'day of a close', 'due day after')
def make(seed):
    z = random.Random(f'v15 mine {seed}'); tags = collections.Counter(); T = lambda s: tags.update({s: 1})
    A = z.choice((1, 1, 1, 2)); days = z.choice((70, 100, 130, 160, 200, 260)); start = z.choice((21184, 21519, 21458, 21500, 20900)) + z.randrange(28); N = z.choice((4, 8, 12))
    aim = seed >= 9000                                          # seeds from 9000 on: payments on a closing day of January or February of a year without 29 February, back on the 60th day: three closes
    if aim: start = z.choice((20819, 21550)) + z.randrange(-6, 25); days = z.choice((100, 130, 160))
    clean = z.random() < .45                                    # late fees 0 and a wide limit: (3) can be asked
    p = Params15(A, start, days, N, 3, z.randrange(1, 2 ** 62), *((0, 0) if clean else z.choice(((3000, 4100), (0, 4100), (65535, 65535), (1, 2)))), z.randint(1, 9))
    if z.random() < .3: p = Params15(A, start, days, N, 3, p.RUN_TAG, p.LATE_FEE_FIRST, p.LATE_FEE_REPEAT, p.HOLD_DAYS, p.PLACES + z.randrange(40))
    t0, end = start * D, (start + days) * D; ticks = []; t = t0; gappy = z.random() < .5
    while t <= end:
        ticks.append(t); s = 24 * H if z.random() < .9 else 12 * H
        if gappy and z.random() < .04:
            s = z.choice((2, 3, 6, 11, 29, 35, 62)) * D; T('gap')
            if z.random() < .5 and t // D * D + s + 9 * H < end: ticks.append(t // D * D + s + z.choice((1, H, 9 * H))); T('step after midnight behind a gap'); s += D
        t = (t + s) // D * D if s >= D else t + s
    if ticks[-1] != end and z.random() < .8: ticks.append(end)
    m = Model15(p); recs = []; Q = []; k = 0; rate = []; opened = []
    def later(t, b):
        nonlocal k; k += 1; heapq.heappush(Q, (min(max(t, t0 - H), end - 1), k, b))
    acc = []
    for a in range(A):
        w = dict(cyc=z.choice((1, 1, 5, 6, 14, 27, 28, 28, z.randint(1, 28))), rate=z.choice((0, 1, 999, 2400, 2499, 3650, 9973, 10000, z.randrange(10001))), num=0, seen=0, sent=[], big=z.choice((400, 30000, 500000, 5_000_000)))
        w['open'] = t0 - H if z.random() < .8 else t0 + z.randrange(days * 43200) * NS; acc.append(w); w['open'] > t0 and T('opened late')
        later(w['open'], opening(p, a, w['open'], 99_999_999 if clean else z.choice((50_000, 1_000_000, 99_999_999)), w['cyc'], w['rate']))
        for n in range(N):
            t = t0 + int(z.random() ** 1.7 * days * 86400) * NS; x = z.randint(1, w['big']); q = z.randrange(0, 4 * 86400) * NS; st = z.choice(('whole', 'whole', 'whole', 'no request', 'over', 'two parts', 'reversed', 'never'))
            if clean and st == 'no request': st = 'whole'
            u = min(t + q, end - 1)
            if st != 'no request': later(t, auth_decide(p, a, n, t, x)); later(t, auth_record(p, a, n, t, x))
            if st in ('whole', 'no request'): later(u, part(p, a, n, u, x))
            elif st == 'over': later(u, part(p, a, n, u, x + 700))
            elif st == 'two parts': later(u, part(p, a, n, u, max(1, x // 3), 2, 1)); u2 = min(u + z.randrange(60) * D, end - 1); later(u2, part(p, a, n, u2, max(1, x - x // 3), 5, 0))
            elif st == 'reversed': later(u, reversal(p, a, n, u, x))
        if z.random() < .3:                                     # money before there is any statement, or before the account
            t = t0 + z.randrange(9 * 86400) * NS; send_early = (a, t, z.randint(1, w['big'])); acc[a]['early'] = send_early
    def back(a, n, t, x, how, close_days):
        """time of the return"""
        d = t // D; c = [e for e in close_days if e >= d]
        day = {'same cycle': d + z.randint(0, 6), 'before due': d + 1, 'after due': d + z.randint(3, 25), 'one close': (c[0] if c else d) + z.randint(1, 20), 'two closes': (c[1] if len(c) > 1 else d + 40) + z.randint(1, 9),
               'three closes': (c[2] if len(c) > 2 else d + 60) + 1, '60': d + 60, '61': d + 61, '59': d + 59, 'long': d + z.randint(61, 90), 'same step': d, 'before it': d, 'day of a close': (z.choice(c[:3]) if c else d) + z.randint(0, 1), 'due day after': d + z.randint(20, 58)}[how]
        return max(t, day * D + z.randrange(86400) * NS) if how != 'before it' else t
    def send(a, t, x):
        w = acc[a]
        if not 0 < x: return
        x = min(x, 99_999_999); n = w['num']; w['num'] += 1 if z.random() < .93 else z.randint(1, 5); t = min(max(t, t0 - H), end - 2)
        if z.random() < .06 and n: n = z.randrange(n); T('used number')
        if z.random() < .02: n = z.choice((p.PLACES, 65535, p.PLACES - 1)); T('number at or behind the last place')
        b = payment(p, a, n, t, x); arrive = t if z.random() < .93 else min(end - 1, t + z.randrange(6 * 86400) * NS); later(arrive, b); w['sent'].append((n, t, x)); T('payments')
        if z.random() < .05: later(arrive + z.randrange(9 * 86400) * NS, b); T('copy')
        if z.random() < w.setdefault('bad', z.choice((.2, .5, .9))):
            how = z.choice(WHEN); cd = [e for e in range(t // D, t // D + 100) if dom(e) == w['cyc']]; u = back(a, n, t, x, how, cd); T('return: ' + how)
            if how == 'before it' and arrive == t: u = t - z.randrange(1, 86400) * NS
            r = giveback(p, a, n, min(max(u, t0 - H), end - 1), x, t); later(u, r)
            if z.random() < .1: later(u + z.randrange(20 * 86400) * NS, giveback(p, a, n, min(u + H, end - 1), x, t)); T('returned twice')
            if z.random() < .5: later(u + z.choice((0, H, -H, 2 * D)), payment(p, a, w['num'], min(u + H, end - 1), x)); w['sent'].append((w['num'], u + H, x)); w['num'] += 1; T('replaced')
        if z.random() < .06:
            q = z.choice(('stamp', 'amount', 'nothing')); T('return that fits nothing: ' + q); u = min(end - 1, t + z.randrange(-5 * 86400, 30 * 86400) * NS); u = max(u, t0 - H)
            later(u, giveback(p, a, n, u, x, t + 1) if q == 'stamp' else giveback(p, a, n, u, x % 99_999_999 + 1, t) if q == 'amount' else giveback(p, a, w['num'] + 6, u, x, t))
    for a, w in enumerate(acc):
        if 'early' in w: send(*w['early'])
    ep = 0
    for t in ticks:
        while Q and Q[0][0] < t: b = heapq.heappop(Q)[2]; m.apply(b); recs.append(b)
        if z.random() < .02: b = tick(t0 - 1); m.apply(b); recs.append(b)
        for b in (tick(t), checkpoint(t, ep := ep + 1)): m.apply(b); recs.append(b)
        for a, w in enumerate(acc):
            v = m.ledger(a).cycles_closed
            if z.random() < .015: send(a, t + z.randrange(86400) * NS, z.choice((max(1, m.ledger(a).posted_balance), z.randint(1, w['big']), 99_999_999 if z.random() < .2 else 5)))
            d = t // D
            if aim and dom(d) == w['cyc'] and dom(d + 59) == w['cyc'] and d + 61 <= start + days and z.random() < .8:
                n = w['num']; w['num'] += 1; u = d * D + z.randrange(1, 86400) * NS; x = z.choice((max(1, m.ledger(a).posted_balance), z.randint(1, w['big']), max(1, m.ledger(a).posted_balance // 2)))
                later(u, payment(p, a, n, u, x)); q = (d + 60) * D + z.randrange(86000) * NS; later(q, giveback(p, a, n, q, x, u)); T('aimed at three closes')
            if v == w['seen'] or not v: continue
            w['seen'] = v; s = m.statement(a, v - 1); due = s.due_day; b = s.new_balance; cut = t; how = z.choice(HOW); T('pays: ' + how)
            if b <= 0: continue
            mid = cut + z.randrange(max(1, (due * D - cut) // NS)) * NS
            if how == 'full': send(a, mid, b)
            elif how == 'full early': send(a, cut + H, b)
            elif how == 'full last day': send(a, due * D + z.randrange(86400) * NS, b)
            elif how == 'min': send(a, mid, s.minimum_due)
            elif how == 'min less one': send(a, mid, s.minimum_due - 1)
            elif how == 'half twice': u = mid; send(a, u, b // 2); send(a, u + z.choice((0, H, 2 * D)), b - b // 2); T('two payments on a day')
            elif how == 'over': send(a, mid, b + z.randint(1, 60000))
            elif how == 'far over': send(a, mid, 3 * b)
            elif how == 'late': send(a, (due + 1) * D + z.randrange(5 * 86400) * NS, b)
            elif how == 'balance now': send(a, mid, max(1, m.ledger(a).posted_balance + m.ledger(a).confirmed_holds))
    while Q: b = heapq.heappop(Q)[2]; m.apply(b); recs.append(b)
    b = checkpoint(end, ep + 1); recs.append(b); recs.append(eos(end)); return p, recs, tags, clean
class Ghost:
    """One account, from what was posted and credited: a plain day-by-day account. `gone`: payments credited with 0."""
    def run(g, p, m, a, gone, eff):
        cyc, rate = m.auth(a).cycle_day, m.auth(a).rate; START = p.START_DAY; op = [i for kind, b, i, *_ in m.log if kind == 'open' and b == a]; op = op[0] if op else 1 << 60
        posts = collections.defaultdict(int); creds = collections.defaultdict(int); fees = {d: x for d, b, x in m.fees_due if b == a}; bfee = collections.defaultdict(int)
        for k, b, o, d in m.posts:
            if b == a: posts[k] += d
        for k, b, n, x in m.creds:
            if b == a and n not in gone: creds[k] += x
        for k, b, x in m.fees_back:
            if b == a: bfee[k] += x
        bal = pur = paid = 0; q = 0; g0 = g1 = False; st = []; H = {}; g.after = []; prev = START
        for k, S in enumerate(eff, 1):
            f = prev // D if k > 1 else START; bal += posts[k] - creds[k] + bfee[k]; pur += posts[k]; paid += creds[k]
            if st and f <= st[-1]['due']: st[-1]['miss'] -= creds[k]
            for d in range(f, S // D):
                fresh = 0 if S == (d + 1) * D else posts[k]
                if k - 1 < op: H[d] = (CLOSED, 0)
                else:
                    H[d] = (bal - fresh, max(0, pur - fresh)); q += max(0, H[d][0]) if g0 or g1 else H[d][1]
                if st and st[-1]['due'] == d:
                    if st[-1]['new'] > st[-1]['new'] - st[-1]['miss']:
                        if not g0: q += st[-1]['miss'] * (d + 1 - st[-1]['cut'])
                        g1 = True
                    bal += fees.get(d, 0)
                if k - 1 >= op and dom(d) == cyc:
                    due = S // D + 21; e = cyc + 23 if cyc <= 5 else cyc - 5
                    while dom(due) != e: due += 1
                    Qs = q if g0 or g1 else 0; i = (Fraction(Qs * rate, 3_650_000)).__floor__(); bal += i
                    st.append(dict(new=bal, miss=bal, cut=S // D, due=due, q=Qs, i=i, nx=int(g1), close=d)); q = 0; g0, g1 = g1, False; pur = 0; paid = 0
            g.after.append((bal, q, int(g0) | int(g1) << 1, len(st), dict(H) if False else None, [(s['q'], s['miss'], s['i'], s['nx']) for s in st[-4:]], [s['q'] for s in st])); prev = S
            g.H = H; g.hist = getattr(g, 'hist', {}); g.hist[k] = {d: H[d] for d in range(max(START, S // D - 92), S // D)}
        return g
def judge(m, p, a, k, ghost, cutq, bad, tags):
    l = m.ledger(a); bal, q, gr, ns, _, last4, allq = ghost.after[k - 1]
    if (l.posted_balance, l.interest_sum, l.grace) != (bal, q, gr): bad.add('VY9')
    if ns != l.cycles_closed: bad.add('closes')
    if any(m.day(a, d) != x for d, x in ghost.hist[k].items()): bad.add('VY7 days')
    for j, c in enumerate(range(ns - len(last4), ns)):
        if m.ent(a, c) != [last4[j][1], last4[j][2], last4[j][3]]: bad.add('VY7 statements')
def inv(m, p, a, bad):
    s, l = m.auth(a), m.ledger(a); v = l.cycles_closed; P = [m.pay(a, n) for n in range(p.PLACES)]; P = [q for q in P if q.legs]; st = [m.statement(a, c) for c in range(v)]; post = sum(m.approval(a, n).posted for n in range(p.N)); I = lambda t: interest(t.interest_sum, s.rate)
    got = [q for q in P if q.state == 2]
    if l.posted_balance != post - l.cycle_payments - sum(t.payments for t in st) + sum(t.late_fee + I(t) for t in st) + l.cycle_late_fee + sum(q.amount + q.interest_added for q in got): bad.add('V2')
    for c, t in enumerate(st):
        b = [q for q in got if q.returned_cycle == c]; ad = sum(q.interest_added for q in b)
        if t.new_balance != (st[c - 1].new_balance if c else 0) + t.purchases - t.payments + t.late_fee + I(t) + ad + sum(q.amount for q in b): bad.add('V3')
        if t.minimum_due != minimum_due(t.new_balance, t.late_fee, I(t) + ad): bad.add('V19')
        if t.payments != sum(q.amount for q in P if q.state and q.credited_cycle == c): bad.add('VY3')
    if l.cycle_payments != sum(q.amount for q in P if q.state and q.credited_cycle == v): bad.add('VY3')
    if l.returned_interest != sum(q.interest_added for q in got if q.returned_cycle == v) or any(q.interest_added < 0 or q.interest_added and q.credited_cycle == q.returned_cycle for q in P): bad.add('VY6')
    today = m.world.last_settle_ns // D
    if m.clean and s.open_to_buy != s.credit_limit - l.posted_balance - l.confirmed_holds - sum(q.held for q in P if q.state == 1 and today - q.credited_day <= 60): bad.add('VY4')
    L = lambda t: p.START_DAY + m.world.days_closed
    for c in range(1, v + 1):                                                # VY5
        z = st[c - 1]; run = c == v; made = z.due_day < L(0) if run else z.due_day <= st[c].closing_day; mark = l.past_due if run else st[c].flags & 1; fee = l.cycle_late_fee if run else st[c].late_fee
        inn = [q for q in P if q.state and q.credited_cycle == c]; tm = [q for q in inn if q.credited_day <= z.due_day]
        st1 = sum(q.amount for q in tm if not (q.state == 2 and q.returned_cycle <= c)); st2 = sum(q.amount for q in tm if not (q.state == 2 and q.returned_cycle <= c + 1)); mm = [q for q in inn if q.marks & 2]
        if mark != int(made and st1 < z.minimum_due): bad.add('VY5 mark')
        if len(mm) > 1 or (mark or bool(mm)) != (made and st2 < z.minimum_due): bad.add('VY5 missed')
        fc = [q.fee_charged for q in got if q.returned_cycle == c and q.fee_charged]; x = p.LATE_FEE_REPEAT if any(t.late_fee for t in st[max(0, c - 6):c]) else p.LATE_FEE_FIRST
        if len(fc) > 1 or fee != (fc[0] if fc else min(x, z.minimum_due) if mark else 0): bad.add('VY5 fee')
        if fee > x: bad.add('VY5 amount')
    if v == 0 and (l.past_due or l.cycle_late_fee): bad.add('VY5 first')
def nothing_vanishes(m, p, bad):
    for a in range(p.A):
        pays = [r for r in m.pays.get(a, []) if r[0] == 5]; places = [m.pay(a, n) for n in range(p.PLACES + 1)]; n = sum(q.legs & 1 for q in places) + sum(q.refused_count for q in places); x = sum(q.amount for q in places if q.legs & 1) + sum(q.refused_sum for q in places); first = {}; cn = cx = 0
        for _, num, prim, ts, _ in pays:
            if num < p.PLACES and first.setdefault(num, (prim, ts)) == (prim, ts) and first.get((num, 'x')): cn += 1; cx += prim
            if num < p.PLACES: first[(num, 'x')] = 1
        if n + cn != len(pays) or x + cx != sum(r[2] for r in pays): bad.add('VY1')
def one(job):
    seed, d, wrong = job; p, recs, tags, clean = make(seed); c = collections.Counter(tags); bad = set(); m = Model15(p, wrong); ctl = []; gone = [set() for _ in range(p.A)]; sets = [[] for _ in range(p.A)]; z = random.Random(seed); snaps = []; k0 = 0; bi = 0
    r2 = Model15(p, wrong); stops = z.random() < .5; every = []
    for r in recs:
        m.apply(r)
        if r[22] in (TICK, CHECKPOINT): ctl.append(bytes(m.table))
        if r[22] == CHECKPOINT: snaps.append((m.steps, bytes(m.table)))
    c.update(streams=1, records=len(recs), barriers=len(snaps), clean=clean, dead=len(m.dead))
    c['fell'] += getattr(m, 'fell', 0)
    if getattr(m, 'fell', 0): bad.add('PAY-072')
    v = Model15(p); eff = m.eff
    for a in range(p.A):
        backs = [(k, n) for k, b, n, x in m.back if b == a]; c['returns applied'] += len(backs); cuts = sorted({0} | {k for k, _ in backs}); gh = {}
        for q in cuts: gh[q] = Ghost().run(p, m, a, {n for k, n in backs if k <= q}, eff)
        for k, t in snaps:
            if not k: continue
            v.table = bytearray(t); v.world; v.clean = True; q = max(x for x in cuts if x <= k); judge(v, p, a, k, gh[q], None, bad, c); inv(v, p, a, bad)
        cl = {cy: k for b, cy, k, *_ in m.closed_at if b == a}
        for cy, k in cl.items():
            if m.statement(a, cy).interest_sum != gh[max(x for x in cuts if x <= k)].after[k - 1][6][cy]: bad.add('VY9 cut')
        for n in range(p.PLACES):
            q = m.pay(a, n)
            if q.state == 2:
                dv = q.returned_cycle - q.credited_cycle; c[f'back after {dv} closes'] += 1; c['interest added'] += q.interest_added > 0; c['held and back'] += q.held > 0; c['fee at a return'] += q.fee_charged > 0; c['two closes, interest'] += dv >= 2 and q.interest_added > 0
                c['returned after the last close'] += q.returned_cycle == m.ledger(a).cycles_closed
            c['too late'] += q.marks & 1; c['refused payments'] += q.refused_count; c['refused returns'] += q.returns_refused; c['waits for good'] += q.legs == 2
    nothing_vanishes(m, p, bad)
    x = Model15(p, wrong); out = []                                           # restart at every barrier
    for r in recs:
        o = x.apply(r)
        if r[22] in (TICK, CHECKPOINT): out.append(bytes(x.table))
        if o == 'checkpoint': x = resume15(x)
    if out != ctl or x.egress != m.egress or x.dead != m.dead: bad.add('restart')
    if clean:                                                                 # (3) the payments that came back were never made
        gone = {(a, n) for _, a, n, _ in m.back}; y = Model15(p, wrong); keep = {}
        for r in recs:
            cat = r[20] | r[21] << 8
            if r[22] == 1 and cat in (5, 20):
                a, n = r[64] - 1, r[68] | r[69] << 8
                if (a, n) in gone: continue
            y.apply(r)
        c['streams compared with the payment never made'] += bool(gone); same = True
        for a in range(p.A):
            u, w = m.ledger(a), y.ledger(a)
            if (u.posted_balance, u.interest_sum, u.grace, u.confirmed_holds) != (w.posted_balance, w.interest_sum, w.grace, w.confirmed_holds): bad.add('EQUALITY'); same = False
            if m.auth(a).open_to_buy != y.auth(a).open_to_buy: c['equality holds, but the room at the end differs'] += 1; c['  less room than never paid'] += m.auth(a).open_to_buy < y.auth(a).open_to_buy
    if d:
        for name, msg in author(p, recs, d, ctl, m): bad.add(f'author {name}: {msg}')
    return seed, sorted(bad), c
def author(p, recs, d, ctl, m):
    if d not in sys.path: sys.path.insert(0, d)
    import author15
    yield from author15.compare(p, recs, ctl, m)
if __name__ == '__main__':
    n, s = int(sys.argv[1]), int(sys.argv[2]); d = sys.argv[sys.argv.index('--author') + 1] if '--author' in sys.argv else None; wrong = (sys.argv[sys.argv.index('--wrong') + 1],) if '--wrong' in sys.argv else ()
    tot = collections.Counter(); msgs = collections.defaultdict(list)
    for j, i in enumerate(range(s, s + n), 1):
        seed, bad, c = one((i, d, wrong)); tot += c
        for b in bad: msgs[b].append(seed)
        if j % 25 == 0: print(j, 'streams', {k: (len(v), v[:6]) for k, v in msgs.items()} or 'no difference', file=sys.stderr, flush=True)
    for k in sorted(tot): print(f'  {k}: {tot[k]}')
    print({k: (len(v), v[:6]) for k, v in msgs.items()} or 'no difference')
