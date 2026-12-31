"""VI1 to VI6 and VA1 to VA7, from interest-design 8 and second-rate-design 9 with INTEREST-071 to 076 and OFFER-099 to 116.
one_table(m): what one table decides.  Recount: a second program that reads records only and keeps a list of debits."""
import struct
from .records import DAY_NS, TICK, CHECKPOINT
from .model import dom, minimum_due, civil, RV, MAX_AMOUNT
def cds(a_cd, day, n):
    while n:
        day += 1
        if dom(day) == a_cd: n -= 1
    return day
def turned(m, a, close):
    o = m.offer(a); return bool(o.received) and o.offer_kind == 2 and o.state in (1, 2) and close <= o.end_day <= cds(m.auth(a).cycle_day, close, 1)
def running_close(m, a):
    d = m.p.START_DAY + m.world.days_closed; cd = m.auth(a).cycle_day
    return d if dom(d) == cd else cds(cd, d, 1)
def split(P, S, O, mi, turn):
    """What stays of S and O, in the closed form (not the model's waterfall)."""
    P = min(P, S + O); g = min(P, mi); og = min(g, O); sg = g - og; e = P - g
    if turn: oo = min(e, O - og); return sg + e - oo, og + oo
    ss = min(e, S - sg); return sg + ss, og + e - ss
def one_table(m):
    p, C, R, bad = m.p, m.C, m.R, set()
    def need(v, ok, *w): ok or bad.add((v,) + w)
    offers = p.OFFERS == 1; D = p.START_DAY + m.world.days_closed; last = m.world.last_settle_ns
    for a in range(p.A):
        s, l = m.auth(a), m.ledger(a); k = min(l.cycles_closed, C); st = [m.statement(a, j) for j in range(k)]
        need('VI1', l.interest_sum >= 0, a)
        for j, t in enumerate(st): need('VI1', t.interest_sum >= 0 and (t.interest_sum == 0 or t.flags & 2 or j and st[j - 1].flags & 2), a, j)
        need('VI2', l.grace < 4 and all(t.flags < 4 for t in st) and (k or l.grace == 0) and (not k or not st[0].flags & 2) and (not k or l.grace & 1 == st[-1].flags >> 1), a)
        need('VI4', s.rate <= 10000 and (s.status or s.rate == 0), a)
        if not offers:
            for j in range(k):
                z = st[j]; nxt = st[j + 1] if j + 1 < k else None
                mark, cred, tested = (nxt.flags >> 1 & 1, nxt.payments, z.due_day < nxt.closing_day) if nxt else (l.grace >> 1 & 1, l.cycle_payments, z.due_day < D)
                need('VI2', (not mark or tested and z.new_balance > 0) and (not (tested and cred < z.new_balance) or mark), a, j)
                if not nxt and last == (z.due_day + 1) * DAY_NS: need('VI2', bool(mark) == (cred < z.new_balance), a, j)
            need('VI3', all(not t.flags & 1 or t.flags & 2 for t in st) and (l.past_due != 1 or l.grace & 2), a)
            continue
        o = m.offer(a); os = [m.offer_statement(a, j) for j in range(C)]; kind = o.offer_kind
        # VA1
        for j in range(k + 1):
            zS, zO, zm, credit = 0, 0, 0, 0
            if j: z = st[j - 1]; zO = os[j - 1].offer_balance; zS = max(0, z.new_balance - zO); zm = z.minimum_due; credit = max(0, -(z.new_balance - zO))
            if j < k: P, q, turn = st[j].payments, os[j].offer_paid, turned(m, a, st[j].closing_day)
            elif l.cycles_closed <= C and s.status: P, q, turn = l.cycle_payments, zO + o.offer_purchases - o.offer_balance, o.state == 1 and turned(m, a, running_close(m, a))
            else: continue
            if j == k and o.state != 1: q = 0; need('VA3', o.offer_balance == o.offer_purchases == 0 and (not k or os[k - 1].offer_balance == 0), a, 'running')
            g, og = min(P, zm), min(P, zm, zO)
            if P <= zS + zO and not credit:
                need('VA1', q >= og and P - q >= g - og, a, j, 'share'); need('VA1', q <= zO and P - q <= zS, a, j, 'new debit first')
                need('VA1', (P - q <= g - og or q == zO) if turn else (q <= og or P - q == zS), a, j, 'order')
            else: need('VA1', zO <= q <= zO + max(0, P - zS - zO) + credit, a, j, 'range')
        for j in range(k):
            t, w = st[j], os[j]; i2 = m.interest_of(a, j, 1); i3 = m.interest_of(a, j, 2)
            left = (os[j - 1].offer_balance if j else 0) + w.offer_purchases + i2 - w.offer_paid if w.status else 0
            need('VA1', left >= 0 and (left == 0 or t.new_balance - i3 - left >= 0), a, j, 'sign')
            if w.status: need('VA3', left == w.offer_balance if t.closing_day != o.end_day else left >= 0 and w.offer_balance == 0, a, j)
        need('VA1', o.offer_balance >= 0 and (o.offer_balance == 0 or l.posted_balance >= o.offer_balance), a, 'sign now')
        # VA2, one table
        aps = [m.approval(a, n) for n in range(p.N)]; inn = [q for q in aps if q.flags & 16]
        for q in inn:
            need('VA2', q.posted and o.state in (1, 2), q.o // 64)
            if not q.flags & 1: need('VA2', o.first_day <= p.START_DAY - 1 + q.request_s // 86400 <= o.last_day and q.request_amount >= o.least_amount, q.o // 64)
        have, want = sum(w.offer_purchases for w in os) + o.offer_purchases, sum(q.posted for q in inn)
        need('VA2', have == want or o.state == 2 and have < want, a, 'sum')
        # VA4
        def some(P, z, zO, marks, prom, exact):
            zS = max(0, z.new_balance - zO); turn = marks[3]
            def f(x): r = split(x, zS, zO, z.minimum_due, turn); return (x < z.minimum_due, r[0] < zS, r[1] < zO if prom else False)
            if exact: xs = [P]
            else:                                        # the three answers change only at a few amounts
                pts = {0, P, z.minimum_due, zS, zO, zS + zO, zS + min(z.minimum_due, zO), zO + min(z.minimum_due, zS), zO + max(0, z.minimum_due - zO)}
                xs = sorted({y for x in pts for y in (x - 1, x, x + 1) if 0 <= y <= P})
            return any(f(x) == marks[:3] for x in xs)
        for j in range(1, k):
            z, t, w = st[j - 1], st[j], os[j]; prom = kind == 1 and w.status == 1
            mk = (bool(t.flags & 1), bool(t.flags & 2), bool(w.flags & 1), turned(m, a, t.closing_day))
            if z.due_day >= t.closing_day: need('VA4', not any(mk[:3]), a, j)
            else: need('VA4', some(t.payments, z, os[j - 1].offer_balance, mk, prom, False), a, j)
        if k and l.cycles_closed <= C:
            z = st[-1]; mk = (l.past_due == 1, bool(l.grace & 2), bool(o.grace & 2), turned(m, a, running_close(m, a)))
            if z.due_day >= D: need('VA4', not any(mk[:3]), a, k)
            else: need('VA4', some(l.cycle_payments, z, os[k - 1].offer_balance, mk, kind == 1 and o.state == 1, last == (z.due_day + 1) * DAY_NS), a, k)
        if o.state == 1: need('VA4', o.grace & 1 == (os[k - 1].flags & 1 if k else 0), a, 'bit 0')
        # VA6
        seq = [w.accrued_sum for w in os if w.status] + ([o.accrued_sum] if o.state == 1 else []); need('VA6', seq == sorted(seq), a)
        # VA7
        r = o.raw(); need('V13', not any(r[18:24]) and not any(r[32:40]), a, 'offer'); need('VA7', o.grace < 4, a)
        if not o.received: need('VA7', not any(r), a)
        else:
            need('VA7', o.received == 1 and kind in (1, 2) and o.rate <= (10000 if kind == 1 else 0) and 1 <= o.window_cycles <= 12 and 6 <= o.further_cycles <= 36 and 1 <= o.least_amount <= MAX_AMOUNT and o.state <= 4, a)
            if o.state in (0, 3, 4): need('VA7', not any(r[11:]), a)
            if o.state == 2: need('VA7', not r[11] and not any(r[18:]), a)
            if o.state in (1, 2):
                cd = s.cycle_day; need('VA7', s.status == 1 and o.rate < s.rate and dom(o.first_day - 1) == cd and o.last_day == cds(cd, o.first_day - 1, o.window_cycles) and o.end_day == cds(cd, o.last_day, o.further_cycles) and (o.state == 2) == (o.end_day < D), a)
            if o.state == 4: need('VA7', s.status == 1 and o.rate >= s.rate, a)
            if m.clean: need('VA7', o.state != 0, a)
        for j, w in enumerate(os):
            need('VA7', w.status == int(j < k and o.state in (1, 2) and o.first_day - 1 <= st[j].closing_day <= o.end_day), a, j)
            if not w.status: need('VA7', not any(w.raw()), a, j)
            need('V13', not any(w.raw()[42:]), a, j, 'os')
            need('VA7', w.flags < 2 and (kind != 1 or w.accrued_sum == 0) and (kind != 2 or w.offer_interest_sum == 0 and w.flags == 0) and (w.offer_interest_sum == 0 or w.flags & 1 or j and os[j - 1].flags & 1) and w.offer_interest_sum >= 0, a, j)
        need('VA7', (kind != 1 or o.accrued_sum == 0) and (kind != 2 or o.offer_interest_sum == 0 and o.grace == 0) and o.offer_interest_sum >= 0, a)
    return bad

class Recount:
    """VA5 (and VI5) from the records alone: a list of debits, each [first day owed, standard 0 / offer 1, amount, left, cycle it stands on the statement of, or None].
    Approvals, payments and openings are read again here, in my own words; nothing of the table is read."""
    def __init__(r, p, R):
        r.p, r.R = p, R; r.acc = {}; r.last = None; r.off = p.OFFERS == 1; r.days = 0
        for a in range(p.A): r.acc[a] = dict(open=None, ap={}, pay={}, payn=0, owed=set(), win=0, offer=None, debits=[], credit=0, cyc=[], P=0, sum=[0, 0], acc_sum=0, buys=[0, 0], charged=[False, False], lost=[False, False], due=False, fee=0, paid=0)
    def read(r, b):
        """One accepted record, as the messages say it."""
        cat = struct.unpack_from('<H', b, 20)[0]; x = struct.unpack_from('<q', b, 24)[0]; dm = struct.unpack_from('<I', b, 16)[0]; ts = struct.unpack_from('<Q', b, 8)[0]; p = r.p; pl = b[64:]
        if cat == 1:
            g = r.acc[dm - 1]
            if not g['open']: g['open'] = (x, pl[0], struct.unpack_from('<H', pl, 2)[0])
        elif cat == 5:
            g = r.acc[dm - 1 - p.A]; n = struct.unpack_from('<H', pl, 4)[0]; nx = g['payn']
            if n >= nx: g['owed'] |= set(range(nx, n)); g['payn'] = n + 1; g['win'] += x; g['owed'] = {q for q in g['owed'] if q >= n - 5}
            elif n in g['owed']: g['owed'].discard(n); g['win'] += x
        elif cat == 16:
            g = r.acc[dm - p.old_count]
            if g['offer'] is None: k, w, rt, f = struct.unpack_from('<BBHB', pl, 4); g['offer'] = dict(kind=k, win=w, rate=rt, further=f, least=x, state=0)
        elif cat in (3, 4):
            a, n = divmod(dm - p.approval(0, 0), p.N); q = r.acc[a]['ap'].setdefault(n, dict(req=None, parts={}, last=0, posted=0, side=None))
            day = ts // DAY_NS
            if cat == 3:
                if q['req'] is None: q['req'] = (day, x)
            elif pl[16] not in q['parts']: q['parts'][pl[16]] = x; q['last'] = day
    def pay_off(r, g, x, turn):
        """Puts x on the debits by the words of 1026.53 with the statement's balances; one bucket after another."""
        P0 = g['P']; g['P'] += x; c = len(g['cyc']); mi = g['cyc'][-1]['min'] if c else 0
        old = lambda side: [d for d in g['debits'] if d[4] is not None and d[1] == side and d[3]]
        new = lambda side: [d for d in g['debits'] if d[4] is None and d[1] == side and d[3]]
        first, second = (1, 0) if turn else (0, 1); m_left = max(0, mi - P0); part = min(x, m_left)
        def put(y, lst):
            for d in lst:
                t = min(y, d[3]); d[3] -= t; y -= t
                if d[1]: g['paid'] += t
            return y
        left = put(put(part, old(1)), old(0)); y = left + x - part
        y = put(put(y, old(first)), old(second)); y = put(put(y, new(first)), new(second)); g['credit'] += y
    def debit(r, g, day, side, amt, stand=None):
        d = [day, side, amt, amt, stand]; g['debits'].append(d); return d
    def use_credit(r, g, ds):
        for d in ds: t = min(g['credit'], d[3]); d[3] -= t; g['credit'] -= t; g['paid'] += t if d[1] else 0
    def step(r, S, decided):
        """decided: approval numbers approved by the issuer among those whose window has ended."""
        p = r.p; prev = r.last if r.last is not None else p.START_DAY * DAY_NS; pd = (S - 1) // DAY_NS; days = range(prev // DAY_NS, S // DAY_NS)
        for a, g in r.acc.items():
            o = g['offer']; run = r.off and o and o['state'] == 1; cd = g['open'][1] if g['open'] else None
            def last2(day):
                if not (r.off and g['offer'] and g['offer']['state'] == 1 and g['offer']['kind'] == 2): return False
                e = day if dom(day) == cd else cds(cd, day, 1); return g['offer']['end'] in (e, cds(cd, e, 1))
            turn = run and last2(prev // DAY_NS); fresh = []
            for n, q in sorted(g['ap'].items()):
                amt = sum(q['parts'].values()) - q['posted']
                if amt <= 0: continue
                if q['posted'] == 0:
                    if not run: q['side'] = 0
                    else:
                        day, x = q['req'] if q['req'] and decided(a, n) else (q['last'], sum(q['parts'].values()))
                        q['side'] = int(o['first'] <= day <= o['last'] and x >= o['least'])
                q['posted'] += amt; side = q['side'] if run else 0; g['buys'][side] += amt; fresh.append(r.debit(g, pd, side, amt))
            r.use_credit(g, sorted(fresh, key=lambda d: d[1] != (1 if turn else 0)))
            r.pay_off(g, g['win'], turn); g['win'] = 0
            if r.off and o and o['state'] == 0:
                if not g['open']: o['state'] = 3
                elif o['rate'] >= g['open'][2]: o['state'] = 4
                else: k = pd if dom(pd) == cd else cds(cd, pd, 1); o.update(state=1, first=k + 1, last=cds(cd, k, o['win'])); o['end'] = cds(cd, o['last'], o['further'])
            if not g['open']: continue
            for d in days: r.day(a, g, d, S, cd, last2)
        r.last = S; r.days += len(days)
    def owed(r, g, day):
        """(standard, offer) at the end of `day`: a debit counts from its day; a payment counts on every day that is closed now; a payment
        that already sits on a debit not yet owed counts against the rest."""
        s = [0, 0]; over = g['credit']
        for d in g['debits']:
            if d[0] <= day: s[d[1]] += d[3]
            else: s[d[1]] -= d[2] - d[3]
        s[0] -= over
        if s[0] < 0 < s[1]: s = [0, max(0, s[1] + s[0])]
        elif s[1] < 0 < s[0]: s = [max(0, s[0] + s[1]), 0]
        return [max(0, v) for v in s]
    def day(r, a, g, d, S, cd, last2):
        o = g['offer']; run = r.off and o and o['state'] == 1; w = r.owed(g, d); rate = g['open'][2]
        new = [sum(x[2] for x in g['debits'] if x[4] is None and x[1] == i and x[0] <= d and not any(x is y for y in g.get('notbuy', []))) for i in (0, 1)]
        g['sum'][0] += w[0] if g['charged'][0] or g['lost'][0] else new[0]
        if run and o['kind'] == 1: g['sum'][1] += w[1] if g['charged'][1] or g['lost'][1] else new[1]
        if run and o['kind'] == 2: g['acc_sum'] += w[1]
        c = g['cyc']
        if c and c[-1]['due'] == d:
            z = c[-1]; un = [sum(x[3] for x in g['debits'] if x[4] is not None and x[1] == i) for i in (0, 1)]; days = z['due'] + 1 - z['cut']
            if g['P'] < z['min']:
                g['due'] = True; lately = any(x['fee'] for x in c[-6:]); f = min(r.p.LATE_FEE_REPEAT if lately else r.p.LATE_FEE_FIRST, z['min']); g['fee'] = f
                if f: x = r.debit(g, d + 1, 0, f); g.setdefault('notbuy', []).append(x)
            for i in (0, 1):
                if i and not (run and o['kind'] == 1): continue
                if un[i] > 0:
                    if not g['charged'][i]: g['sum'][i] += un[i] * days
                    g['lost'][i] = True
        if dom(d) == cd and len(c) < r.p.C:
            ch = [g['charged'][i] or g['lost'][i] for i in (0, 1)]; q = [g['sum'][i] if ch[i] else 0 for i in (0, 1)]
            # the exact fraction, rounded down
            from fractions import Fraction as F; from math import floor
            i1 = floor(F(q[0], 365) * F(rate, 10000)); i2 = floor(F(q[1], 365) * F(o['rate'], 10000)) if run else 0; i3 = 0; mv = []
            e1 = r.debit(g, d + 1, 0, i1); r.use_credit(g, [e1]); e2 = r.debit(g, d + 1, 1, i2) if run else None
            if e2: r.use_credit(g, [e2])
            left = sum(x[3] for x in g['debits'] if x[1] == 1); ends = run and o['end'] == d
            if ends:
                if o['kind'] == 2 and left > 0: i3 = floor(F(g['acc_sum'], 365) * F(rate, 10000)); r.debit(g, d + 1, 0, i3)
            total = sum(x[3] for x in g['debits']) - g['credit']; f = g['fee']
            mi = 0 if total <= 0 else min(total, MAX_AMOUNT, max(2500, total // 100 + f + i1 + i2 + i3))
            u = S // DAY_NS + 21; e = cd + 23 if cd <= 5 else cd - 5
            while dom(u) != e: u += 1
            rec = dict(sum=q[0], bal=total, min=mi, cut=S // DAY_NS, due=u, fee=f, day=d, P=g['P'], buys=sum(g['buys']), fl=int(g['due']) | 2 * g['lost'][0], os=None)
            if run and d >= o['first'] - 1: rec['os'] = (0 if ends else left, g['buys'][1], g['paid'], q[1], g['acc_sum'], 1, int(g['lost'][1]))
            c.append(rec)
            for x in g['debits']:
                x[4] = len(c) - 1
                if ends: x[1] = 0                     # joins the standard balance
            if ends: o['state'] = 2; g['acc_sum'] = 0; g['lost'][1] = False
            g['debits'] = [x for x in g['debits'] if x[3] or x[0] > d]                          # what is paid and owed already says nothing any more
            g['notbuy'] = []; g['P'] = 0; g['paid'] = 0; g['buys'] = [0, 0]; g['sum'] = [0, 0]; g['fee'] = 0; g['due'] = False; g['charged'] = g['lost']; g['lost'] = [False, False]
    def judge(r, m):
        """VA5: every field against the table."""
        bad = set(); n = 0
        for a, g in r.acc.items():
            l = m.ledger(a); c = g['cyc']
            def eq(w, x, y): x == y or bad.add(('VA5', a, w, x, y))
            eq('cycles', l.cycles_closed, len(c))
            for j, z in enumerate(c[:l.cycles_closed]):
                t = m.statement(a, j); eq(f'S{j}', (t.interest_sum, t.new_balance, t.minimum_due, t.late_fee, t.flags, t.due_day, t.payments, t.purchases), (z['sum'], z['bal'], z['min'], z['fee'], z['fl'], z['due'], z['P'], z['buys'])); n += 8
                if r.off: w = m.offer_statement(a, j); eq(f'O{j}', (w.offer_balance, w.offer_purchases, w.offer_paid, w.offer_interest_sum, w.accrued_sum, w.status, w.flags), z['os'] or (0,) * 7); n += 7
            ofr = sum(x[3] for x in g['debits'] if x[1]); tot = sum(x[3] for x in g['debits']) - g['credit']
            eq('sum', l.interest_sum, g['sum'][0]); eq('balance', l.posted_balance, tot); n += 2
            if r.off:
                o = m.offer(a); run = g['offer'] and g['offer']['state'] == 1
                eq('offer', (o.offer_balance, o.offer_purchases, o.offer_interest_sum, o.accrued_sum), (ofr, g['buys'][1], g['sum'][1], g['acc_sum']) if run else (0,) * 4); n += 4
        r.values = getattr(r, 'values', 0) + n
        return bad
    def bits(r, m):
        """VA2 with the ingress."""
        return {('VA2', a, k) for a, g in r.acc.items() for k, q in g['ap'].items() if r.off and q['posted'] and bool(m.approval(a, k).flags & 16) != bool(q['side'])}
class Judge:
    """Follows a stream beside a model."""
    def __init__(j, m): j.r = Recount(m.p, m.R); j.at = None; j.snap = None
    def record(j, m, b, o):
        if o == 'accepted': j.r.read(b)
    def before_tick(j, m, S): pass
    def tick(j, m, S):
        if j.r.last is not None and S <= j.r.last or not m.START_NS <= S <= m.END_NS: return
        # issuer's approval is an egress record (the `response` that the messages carry)
        ok = {struct.unpack_from('<I', e, 68)[0] for e in m.egress}; j.r.step(S, lambda a, n: m.p.approval(a, n) in ok)
    def barrier(j, m):
        bad = one_table(m) | j.r.judge(m) | j.r.bits(m)
        sn = [(m.ledger(a).cycles_closed, m.ledger(a).grace & 2, m.offer(a).grace & 2 if j.r.off else 0, m.offer(a).state if j.r.off else 0) for a in range(m.p.A)]
        for x, y in zip(j.snap or sn, sn):
            if x[0] == y[0] and (x[1] > y[1] or x[2] > y[2]): bad.add(('VI6',))
            if (x[3], y[3]) not in ((0, 0), (0, 1), (0, 3), (0, 4), (1, 1), (1, 2), (2, 2), (3, 3), (4, 4), (0, 2)): bad.add(('VA7', 'state'))
        j.snap = sn; return bad
