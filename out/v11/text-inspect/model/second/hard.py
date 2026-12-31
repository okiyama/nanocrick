"""hard.py N FIRST [--author] [--repeat-below]: my own streams, two to five statements, one or two accounts' worth of trouble on one account.
Checks: the three models (with --author); restarts; twins to the end of the year (the same stream without the contested postings, or with the
missing payments credited, at version 8); the same stream without any claim; the bound per approval; no fee on a fee."""
import sys, random, collections
sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.v11 import Book
S0 = 21184
def gen(seed, repeat_below=False, same_money=None, gaps=True):
    r = random.Random(990_000_000 + seed); days = r.choice((62, 75, 95, 125, 160)); start = S0 + r.choice((0, 0, r.randrange(366))); cyc = r.choice((1, 1, 1, 5, 6, 15, 28, r.randint(1, 28)))
    fees = (r.choice((3000, 3000, 2500, 800, 65535)), r.choice((4100, 4100, 9000, 65535)))
    if fees[1] < fees[0]: fees = fees[::-1]
    if repeat_below: fees = (4100, r.choice((3000, 0, 500)))
    p = Params(A=1, START_DAY=start, DAYS=days, N=8, I=1, RUN_TAG=5, LATE_FEE_FIRST=fees[0], LATE_FEE_REPEAT=fees[1], HOLD_DAYS=7, D=8)
    ev = []; add = lambda d, sec, b, tag=None: ev.append(((d * 86400 + sec) * 10 ** 9, b, tag)); T = lambda d, sec: (d * 86400 + sec) * 10 ** 9
    add(start, 0, account_open(p, 0, T(start, 0), 99999999, cyc, rate=r.choice((0, 2499, 7300, 7300, 10000))), 'open')
    ticks = [d for d in range(start + 1, start + days + 1)]
    if gaps and r.random() < .3:
        for _ in range(r.choice((1, 2, 3))):
            g = r.randrange(start + 2, start + days); w = r.choice((1, 2, 4, 10, 35)); ticks = [d for d in ticks if not g <= d < g + w or d == start + days]
    # a dry run of version 8 tells the statements
    items = []; k = r.choice((1, 2, 2, 3, 4))
    for n in range(k):
        d = start + r.choice((0, 0, 1, r.randrange(6), r.randrange(min(70, days - 3)))); x = r.choice((1500, 2600, 30000, 60000, 100000, 250000, 300000, 600000, r.randint(1, 500000)))
        if r.random() < .3:
            y = max(1, x // 3); d2 = min(start + days - 1, d + r.choice((0, 1, 5, 20, 33)))
            items += [(n, 0, d, y, 1), (n, 1, d2, max(1, x - y), 0)]
        else: items.append((n, 0, d, x, 0))
    for n, pt, d, x, more in items: add(d, 43200 + pt, part(p, 0, n, T(d, 43200 + pt), x, pt, more), ('part', n, pt))
    return p, r, ev, ticks, items, start, days, cyc
def play(p, ev, ticks, R=11, each=None, restart=False):
    m = Model(R, p); q = sorted(ev, key=lambda e: e[0]); i = 0; e = 0; out = {}
    for d in ticks:
        t = d * DAY_NS
        while i < len(q) and q[i][0] < t:
            o = m.apply(q[i][1])
            if isinstance(o, tuple) and R == 11: raise SystemExit(('dead', q[i][2], o))
            i += 1
        m.apply(tick(t)); e += 1; m.apply(checkpoint(t, e)); out[d] = (m.ledger(0).posted_balance, m.ledger(0).interest_sum if m.ledger(0).grace else 0, m.ledger(0).grace, m.ledger(0).cycles_closed)
        if each: each(m, d)
        if restart: m = resume(m)
    return m, out
def build(seed, **kw):
    """The stream grows day by day: payments aimed at what a statement asks for, claims and verdicts placed by what the table says."""
    p, r, ev, ticks, items, start, days, cyc = gen(seed, **kw); T = lambda d, sec: (d * 86400 + sec) * 10 ** 9
    style = r.choice(('upheld', 'upheld', 'mixed', 'again')); pay = 0; k = 0; claims = []; m, _ = play(p, ev, ticks); st = [m.statement(0, c).fields() for c in range(m.ledger(0).cycles_closed)]
    cut = lambda d, sec=43200: next((t for t in ticks if T(t, 0) > T(d, sec)), None)
    def shown(d):                                                     # the posting day (that of the step) and the statement
        t = cut(d); q = t - 1; return q, next((c for c, s in enumerate(st) if q < s['cut_day']), len(st))
    # payments, aimed with the undisputed rest of a statement
    for c, s in enumerate(st):
        if r.random() < .75 and s['due_day'] < start + days:
            z = play(p, ev, [t for t in ticks if t <= s['cut_day']])[0].statement(0, c).fields() if c else s
            it = r.choice(items)[3]; x = r.choice((z['new_balance'], z['new_balance'] - it, z['new_balance'] - it, z['new_balance'] - it - z['late_fee'], z['minimum_due'], minimum_due(z['new_balance'] - it), 2500, r.randint(1, 90000))) + r.choice((0, 0, 0, 1, -1))
            d = min(start + days - 1, max(s['cut_day'], s['due_day'] + r.choice((-15, -2, 0, 0, 1, 3, 8))))
            if 1 <= x <= 99999999: ev.append((T(d, 40000 + c), payment(p, 0, pay, T(d, 40000 + c), x), ('pay', pay))); pay += 1
    pool = [i for i in items if cut(i[2], 43200 + i[1])]; r.shuffle(pool)
    for n, pt, d, x, more in pool[:r.choice((1, 1, 2, 2, 3))]:
        q, g = shown(d); lim = start + days - 1; first = cut(d) - 1
        if g > p.C or first >= lim: continue
        near = [s['cut_day'] + z for s in st for z in (-1, 0, 22, 23, 30)] ; cd = r.choice([y for y in near if first < y < lim] or [first]) if r.random() < .5 else r.randint(first, lim)
        reason = r.choice((1, 1, 3)); vd = r.choice((cd, cd + r.randrange(1, 40), cd + r.randrange(1, 95), None))
        v = 1 if style == 'upheld' or r.random() < .5 else r.choice((1, 2, 2, 3)); a = x if r.random() < .8 or style in ('upheld', 'again') else max(1, x // 2)
        if style == 'again': v = r.choice((2, 2, 3)); vd = cd + r.randrange(0, 30)
        claims.append((k, 'item', n, pt, x, cd, reason, vd, v)); add = lambda dd, sec, b, tag: ev.append((T(dd, sec), b, tag))
        add(cd, 50000 + k, claim(p, 0, k, T(cd, 50000 + k), a, reason, n, pt, g, q), ('claim', k))
        if vd is not None and vd <= lim: add(vd, 60000 + k, verdict(p, 0, k, T(vd, 60000 + k), a if r.random() < .85 or style in ('upheld', 'again') else max(1, a // 3), v), ('verdict', k))
        k += 1
        if style == 'again' and vd <= lim - 2:                       # the same money again, for the other error, or after a withdrawal
            c2 = r.randint(vd + 1, lim); v2 = r.choice((c2, c2 + r.randrange(40)))
            claims.append((k, 'again', n, pt, x, c2, 4 - reason, v2, 1)); add(c2, 50000 + k, claim(p, 0, k, T(c2, 50000 + k), x, 4 - reason if v == 2 else reason, n, pt, g, q), ('claim', k))
            if v2 <= lim: add(v2, 60000 + k, verdict(p, 0, k, T(v2, 60000 + k), x, 1), ('verdict', k))
            k += 1
    return p, ev, ticks, items, claims
def twin(p, ev, ticks, items, m):
    """The parts credited in full (not merely disputed) leave the twin; None when a dispute was credited in part."""
    gone = set()
    for k in range(p.D):
        s = m.dispute(0, k)
        if s.state in (2, 5) and s.reason != 4:
            n = s.approval_slot - p.approval(0, 0); x = next(i[3] for i in items if i[:2] == (n, s.part))
            if s.credited != x: return None
            gone.add((n, s.part))
        elif s.state == 3 or s.state in (2, 5): return None
    if not gone: return None
    return gone, [e for e in ev if e[2] == 'open' or e[2][0] not in ('claim', 'verdict') and not (e[2][0] == 'part' and e[2][1:] in gone)]
if __name__ == '__main__':
    N, F = int(sys.argv[1]), int(sys.argv[2]); auth = '--author' in sys.argv; low = '--repeat-below' in sys.argv; C = collections.Counter(); worse = []; diff = []; less = []; noclaim = []
    if auth: import cmp_author as ca
    for seed in range(F, F + N):
        p, ev, ticks, items, claims = build(seed, repeat_below=low); C['streams'] += 1; last = {}
        def each(m, d):
            for k in range(p.D):
                s = m.dispute(0, k)
                if s.state in (2, 5): last['day'] = max(last.get('day', 0), d if last.get(k) is None else last[k]); last.setdefault(k, d)
            for n in range(p.N):
                got = sum(m.dispute(0, k).disputed if m.dispute(0, k).state == 1 else m.dispute(0, k).credited for k in range(p.D) if m.dispute(0, k).approval_slot == p.approval(0, n))
                if got > m.approval(0, n).posted: raise SystemExit(('bound', seed))
        m, out = play(p, ev, ticks, each=each); m2, _ = play(p, ev, ticks, restart=True)
        if bytes(m.table) != bytes(m2.table): diff.append((seed, 'restart'))
        for k in range(p.D):
            s = m.dispute(0, k); C[f'state {s.state}'] += s.legs > 0; C['with fee'] += s.fee_credited > 0; C['with interest'] += s.interest_credited > 0; C['set aside'] += s.marks & 1; C['again'] += s.marks >> 2 & 1
            ncl = s.fee_credited < 0 or s.interest_credited < 0
            if ncl: raise SystemExit(('negative credit', seed))
        if auth:
            q = sorted(ev, key=lambda e: e[0]); recs = []; i = 0; e = 0
            for d in ticks:
                while i < len(q) and q[i][0] < d * DAY_NS: recs.append(q[i][1]); i += 1
                recs.append(tick(d * DAY_NS)); e += 1; recs.append(checkpoint(d * DAY_NS, e))
            r = ca.run(dict(R=11, A=1, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=1, D=p.D, RUN_TAG=5, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=7), recs)
            C['compared with a and b'] += 1
            if r: diff.append((seed,) + r[:4])
        # beside the same year in which nobody complained
        plain = [e for e in ev if e[2] == 'open' or e[2][0] not in ('claim', 'verdict')]; _, base = play(p, plain, ticks, 8)
        for d in ticks:
            if out[d][0] > base[d][0]: noclaim.append((seed, d - p.START_DAY, out[d][0] - base[d][0])); break
        C['beside no claim'] += 1
        w = twin(p, ev, ticks, items, m)
        if w and 'day' in last:
            C['twins'] += 1; _, tw = play(p, w[1], ticks, 8); at = max(v for k, v in last.items() if k != 'day'); kind = 'same'
            for d in ticks:
                if d < at: continue
                x, y = out[d][0], tw[d][0]
                if x > y or (x == y and d == ticks[-1] and out[d][1] > tw[d][1]): worse.append((seed, d - p.START_DAY, x - y)); kind = 'WORSE'; break
                if x < y: kind = 'less'
            C['twin ' + kind] += 1
            if out[at][0] < tw[at][0]: less.append((tw[at][0] - out[at][0], seed))
    print(dict(C)); print('models differ', len(diff), diff[:6]); print('owes more than the twin', len(worse), worse[:10]); print('owes more than without a claim', len(noclaim), noclaim[:10]); print('largest less', sorted(less)[::-1][:6])
