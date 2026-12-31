"""Rules versions 8 (interest) and 11 (disputes), written from interest-{design,specs}.md and disputes-{design,specs}.md alone; line numbers are DISP-nnn unless they say otherwise."""
import struct
from .records import DAY_NS
from .model import Model, dom, civil, epoch_day, minimum_due, MAX_AMOUNT
OPENED = (1, 2, 3, 4, 5, 6); ENDED = (2, 3, 4, 5, 6)

class D_:
    """A read-only copy of a DISPUTE slot, days as epoch days."""
    def __init__(s, q, k, start):
        for f in ('legs','reason','verdict','part','approval_slot','claim_amount','claim_s','verdict_amount','verdict_s','shown_on','marks','disputed','interest_credited','state','closed_cycle','fee_credited','credited'): setattr(s, f, getattr(q, f))
        s.k = k; s.posted_on = q.posted_on + start; s.opened_on = q.opened_on + start; s.resolve_on = q.resolve_on + start; s.credited_on = q.credited_on + start
    opened = property(lambda s: s.state in OPENED); ended = property(lambda s: s.state in ENDED); is_open = property(lambda s: s.state == 1)
    aside = property(lambda s: s.marks & 1); taken = property(lambda s: s.marks & 2); again = property(lambda s: s.marks & 4)
def same_money(x, y):
    if x.reason != 4 and y.reason != 4: return (x.approval_slot, x.part) == (y.approval_slot, y.part)
    return x.reason == y.reason == 4 and (x.posted_on, x.claim_amount) == (y.posted_on, y.claim_amount)

class Book:
    """The values of 070 to 089 for one account as the table stands now."""
    def __init__(b, m, a):
        b.m, b.a, b.mu = m, a, m.mutate; s, l = m.auth(a), m.ledger(a)
        b.v = l.cycles_closed; b.rate = s.rate; b.start = m.p.START_DAY
        b.st = [m.statement(a, c).fields() for c in range(min(b.v, m.C))]
        b.l = dict(late_fee=l.cycle_late_fee, payments=l.cycle_payments, grace=l.grace)
        b.ds = [x for k in range(m.p.D) for x in [D_(m.dispute(a, k), k, b.start)] if x.opened]
        b.c = {}; b.hc = {}; b.by = {d.k: d for d in b.ds}
    def memo(name):
        def deco(f):
            def g(b, *k):
                key = (name,) + k
                if key not in b.c: b.c[key] = f(b, *k)
                return b.c[key]
            return g
        return deco
    def D1(b, q): return q * b.rate // 3650000
    def F(b, i): return b.st[i + 1]['late_fee'] if i + 1 < b.v else b.l['late_fee']
    def P(b, i): return b.st[i + 1]['payments'] if i + 1 < b.v else b.l['payments']
    def counts(b, d, i):                                                                      # 070
        return d.opened and d.opened_on <= b.st[i]['due_day'] and (d.is_open or d.closed_cycle > i) and d.shown_on <= i + (d.reason == 4)
    def last(b, d):                                                                           # 138, the last day of an ended dispute
        return d.resolve_on if d.state == 5 else min(max((b.m.OPEN_NS + d.verdict_s * 10 ** 9) // DAY_NS, d.opened_on), d.resolve_on)
    def over(b, e, d):                                                                        # 138
        if e.k == d.k or not same_money(e, d) or not (d.taken and e.again and d.ended): return False
        if not e.marks & 8: return True                                                      # closing change: bit 3, BESIDE: another one was open when e was opened; it is the one of those before e that ended last
        f = max((x for x in b.ds if x.k != e.k and same_money(x, e) and (x.opened_on, x.claim_s, x.k) < (e.opened_on, e.claim_s, e.k)), key=lambda x: (not x.ended, x.ended and b.last(x), x.verdict_s, x.k))
        return f.k != d.k and (b.last(d), d.verdict_s) <= (e.opened_on, e.claim_s)
    def H(b, w, g):                                                                           # 141
        ks = sorted(w | g)
        if not ks: return 0
        key = (tuple(sorted(w)), tuple(sorted(g)))
        if key in b.hc: return b.hc[key]
        ds = [b.by[k] for k in ks]; done = set(); tot = 0; pos = lambda d: (d.opened_on, d.claim_s, d.k)
        for x in ds:
            if x.k in done: continue
            group = [d for d in ds if d.k == x.k or same_money(d, x)]; done |= {d.k for d in group}
            tot += max(sum(d.credited + (d.disputed - d.credited if d.k in w and not b.over(e, d) else 0) for d in group if pos(d) <= pos(e)) for e in group)
        b.hc[key] = tot; return tot
    def counting(b, i, ok=lambda d: True): return frozenset(d.k for d in b.ds if ok(d) and b.counts(d, i))          # 071
    def givens(b, t, above=-1, ok=lambda d: True): return frozenset(d.k for d in b.ds if ok(d) and d.ended and d.credited and above < d.closed_cycle <= t)
    def L(b, i, t):                                                                           # 139
        ok = lambda d: d.shown_on <= i
        return b.H(b.counting(i, ok), b.givens(t, i, ok))
    def aside_on(b, d, q):                                                                    # 140
        if not d.aside or d.opened_on > q: return False
        if d.is_open: return True
        if d.state == 6: return q < b.last(d)
        return d.closed_cycle in (b.v, b.m.C) or q <= b.st[d.closed_cycle]['due_day']
    def touches(b, d, j): return d.opened and d.opened_on > b.st[j]['due_day'] and d.shown_on <= j + (d.reason == 4)   # 072
    def given(b, d, lo, t): return d.credited if d.ended and lo < d.closed_cycle <= t else 0
    def first(b, j, full): return b.start if j == 0 else b.st[j - 1]['closing_day'] + 1 if full else b.st[j - 1]['cut_day']
    def insum(b, d, j, full, q):                                                              # 074, 075
        if d.shown_on > j: return False
        if q >= max(d.posted_on, b.first(j, full)): return True
        return j > 0 and not full and d.reason == 4 and d.shown_on == j and d.posted_on <= b.st[j - 1]['due_day'] and q >= b.first(j, full)
    def W(b, j, full, e, w, g, old, f, c, ok=lambda d: True):                                 # 076
        a = b.first(j, full); r = 0; m = max(0, e - a + 1); ds = [d for d in b.ds if ok(d)]; due = b.st[j - 1]['due_day'] if j > 0 else 0
        if w or g:
            for q in range(a, e + 1):
                inn = frozenset(d.k for d in ds if b.insum(d, j, full, q))
                aside = frozenset(d.k for d in ds if d.k in inn and b.aside_on(d, due if j > 0 and not full and q < due and (d.shown_on < j or d.reason == 4) else q))
                r += b.H(aside | w & inn, (old | g) & inn) - b.H(aside, old & inn)
        for h in range(j): r += c(h) * m + f(h) * (max(0, e - due) if h == j - 1 else m)
        return r
    @memo('G')
    def G(b, c, t):                                                                           # 077
        if c <= 0: return False
        bit = b.st[c]['flags'] & 2 if c < b.v else b.l['grace'] & 2
        if c < b.v and t == c: return bool(bit)
        return bool(bit) and not (b.B(c - 1, t) < b.B(c - 1, c - 1) and b.P(c - 1) >= b.B(c - 1, t))
    @memo('S')
    def S(b, j, t):                                                                           # 078
        q = b.st[j]['interest_sum']
        if t == j or q == 0: return q
        if not b.G(j - 1, t) and not b.G(j, t): return 0
        full = b.G(j - 1, j)
        w = b.W(j, full, b.st[j]['closing_day'], frozenset(), b.givens(t, j), b.givens(j), lambda h: b.K(h, j) - b.K(h, t), lambda h: b.J(h, j) - b.J(h, t))
        if full and not b.G(j - 1, t): w += b.E(j, t)
        return max(0, q - w)
    def E(b, j, t):                                                                           # 079
        z = b.st[j - 1]; return b.P(j - 1) * (z['due_day'] - z['cut_day']) + max(0, b.O(j - 1, t)) * (z['cut_day'] - z['closing_day'] - 1)
    def J(b, j, t): return b.D1(b.S(j, t))                                                    # 080
    @memo('O')
    def O(b, i, t):                                                                           # 081
        return b.st[i]['new_balance'] - sum(b.given(d, i, t) for d in b.ds if d.shown_on <= i) - sum(b.K(j, i) - b.K(j, t) for j in range(i)) - sum(b.J(j, i) - b.J(j, t) for j in range(i + 1))
    @memo('AF')
    def AF(b, i, j, t):                                                                       # 082
        cs = [d for d in b.ds if b.counts(d, i)]
        if any(b.touches(d, j) for d in cs): return 0
        if any(b.touches(d, h) for d in cs for h in range(j)): return min(b.K(j, t), b.m.p.LATE_FEE_FIRST)
        return b.K(j, t)
    @memo('AJ')
    def AJ(b, i, j, t):                                                                       # 083
        cs = [d for d in b.ds if b.counts(d, i)]
        if not cs or b.S(j, t) == 0: return b.J(j, t)
        w = b.W(j, b.G(j - 1, j), b.st[j]['closing_day'], b.counting(i), frozenset(), b.givens(t),
                lambda h: b.K(h, t) - b.AF(i, h, t), lambda h: b.J(h, t) - b.AJ(i, h, t))
        return b.D1(max(0, b.S(j, t) - w))
    @memo('T')
    def T(b, i, t):                                                                           # 084
        x = b.st[i]['new_balance'] - b.L(i, t)
        return x - sum(b.K(j, i) - b.AF(i, j, t) for j in range(i)) - sum(b.J(j, i) - b.AJ(i, j, t) for j in range(i + 1))
    @memo('Z')
    def Z(b, i, t):                                                                           # 085
        ok = lambda d: d.reason == 4 and d.shown_on == i + 1
        return b.H(b.counting(i, ok), b.givens(t, i, ok))
    def B(b, i, t): return b.T(i, t) - b.Z(i, t)                                              # 086
    def U(b, i, t): return minimum_due(b.T(i, t), (b.AF(i, i - 1, t) if i else 0) + b.AJ(i, i, t))   # 087
    def Q(b, i, t): return b.U(i, t) - b.Z(i, t)
    def V(b, i, t): return b.m.p.LATE_FEE_REPEAT if any(b.K(j, t) for j in range(max(0, i - 6), i)) else b.m.p.LATE_FEE_FIRST   # 088
    @memo('K')
    def K(b, i, t):                                                                           # 089
        assert t > i
        if b.Q(i, t) < b.Q(i, i) and b.P(i) >= b.Q(i, t): return 0
        return min(b.F(i), b.V(i, t), b.U(i, t))
    def kept(b): return [b.K(i, b.v) for i in range(b.v)], [b.J(i, b.v) for i in range(b.v)]
    # 096
    def off(b, day, ok=lambda d: True):                                                       # H(w, g) and the credits of g (096)
        ds = [d for d in b.ds if ok(d)]; g = frozenset(d.k for d in ds if d.credited)
        return b.H(frozenset(d.k for d in ds if b.aside_on(d, day)), g), sum(b.by[k].credited for k in g)
    def aside_sum(b, day, ok=lambda d: True): h, g = b.off(day, ok); return h - g

def _dispute_ok(m, cat, domain, pl):
    p = m.p; a, k = divmod(domain - p.dispute(0, 0), p.D); acct, app = struct.unpack_from('<II', pl); r, part, shown, z = pl[8:12]; day = int.from_bytes(pl[12:16], 'little')
    if acct != p.auth(a): return False                                                        # 019
    if cat == 10: return app == 0 and r in (1, 2, 3) and not any(pl[9:])                      # 024, 025
    if z or any(pl[16:]) or r not in (1, 3, 4): return False                                  # 025, 022
    if r == 4: ok = app == 0 and part == 0                                                    # 021
    else: ok = p.approval(a, 0) <= app < p.approval(a, 0) + p.N and part <= 31                # 020
    return ok and shown <= m.C and p.START_DAY <= day < p.START_DAY + p.DAYS                  # 023
def _dispute_in(m, cat, domain, prim, pl, t):
    s = m.slot(domain); app = int.from_bytes(pl[4:8], 'little'); r, part, shown = pl[8:11]; day = int.from_bytes(pl[12:16], 'little') - m.p.START_DAY
    if cat == 9:                                                                              # 038, 039
        if not s.legs & 1: s.legs |= 1; s.reason = r; s.part = part; s.approval_slot = app; s.shown_on = shown; s.claim_amount = prim; s.claim_s = t; s.posted_on = day
        elif (s.reason, s.part, s.approval_slot, s.shown_on, s.claim_amount, s.posted_on) != (r, part, app, shown, prim, day): s.legs |= 4
    else:                                                                                     # 040, 041
        if not s.legs & 2: s.legs |= 2; s.verdict = r; s.verdict_amount = prim; s.verdict_s = t
        elif (s.verdict, s.verdict_amount) != (r, prim): s.legs |= 8
def record_day(m, sec):
    """'The day of a record': of its stored second, clamped into the days of the step."""
    d = (m.OPEN_NS + sec * 10 ** 9) // DAY_NS
    return min(max(d, m.p0 // DAY_NS), (m.S - 1) // DAY_NS)
def resolve(r, cd):                                                                           # 055
    e = r
    while dom(e) != cd: e += 1
    y, mo, _ = civil(e); mo += 2
    if mo > 12: y += 1; mo -= 12
    return min(r + 90, epoch_day(y, mo, cd))
def _again(m, a, before, e, old, d=None, credited=0):
    """090 to 092: `before` is the book before; the slots hold the state after."""
    l = m.ledger(a); g = old['grace']; af = Book(m, a); K0, J0 = before.kept(); K1, J1 = af.kept(); v = af.v
    dk = [x - y for x, y in zip(K0, K1)]; dj = [x - y for x, y in zip(J0, J1)]
    l.posted_balance -= sum(dk) + sum(dj)
    n0, n1 = bool(v and af.G(v - 1, v)), bool(af.G(v, v))
    if n0 or n1:
        low = af.W(v, before.G(v - 1, v), e, frozenset(), frozenset([d]) if credited else frozenset(), af.givens(v) - {d}, lambda h: dk[h], lambda h: dj[h])
        if g & 1 and not n0: low += af.E(v, v)
        l.interest_sum = max(0, l.interest_sum - low)
    elif g: l.interest_sum = 0
    elif credited:
        x = next(x for x in af.ds if x.k == d)
        if x.shown_on == v and x.reason != 4: l.interest_sum = max(0, l.interest_sum - af.W(v, False, e, frozenset(), frozenset([d]), af.givens(v) - {d}, lambda h: 0, lambda h: 0, lambda y: y.reason != 4 and y.shown_on == v))
    l.grace = n0 | n1 << 1
    m.trace.append((a, d, credited, dk, dj))
    return sum(dk), sum(dj)
def _end(m, a, k, state, credited, day, e):
    s = m.dispute(a, k); before = Book(m, a); l = m.ledger(a); old = dict(grace=l.grace)
    s.closed_cycle = l.cycles_closed; s.state = state                                         # 065
    if credited:
        s.credited = credited; s.credited_on = day - m.p.START_DAY; l.posted_balance -= credited
        f, i = _again(m, a, before, e, old, k, credited); s.fee_credited += f; s.interest_credited += i
def _credit_payments(m, a, x):
    l = m.ledger(a); v = l.cycles_closed; w = [k for k in range(m.p.D) if m.dispute(a, k).state in (2, 3, 5) and m.dispute(a, k).credited and m.dispute(a, k).closed_cycle == v]
    if not (x and w): l.posted_balance -= x; l.cycle_payments += x; return
    before = Book(m, a); old = dict(grace=l.grace); l.posted_balance -= x; l.cycle_payments += x
    f, i = _again(m, a, before, m.p0 // DAY_NS - 1, old); s = m.dispute(a, w[0]); s.fee_credited += f; s.interest_credited += i
def _take_disputes(m, a):
    p = m.p; au, l = m.auth(a), m.ledger(a); v = l.cycles_closed; last = (m.S - 1) // DAY_NS
    for k in range(p.D):                                                                      # 047 to 059
        s = m.dispute(a, k)
        if not s.legs & 1 or s.state: continue
        me = D_(s, k, p.START_DAY); others = [D_(m.dispute(a, j), j, p.START_DAY) for j in range(p.D) if j != k]; others = [o for o in others if o.opened]
        g, q = me.shown_on, me.posted_on; day = record_day(m, s.claim_s); st = lambda c: m.statement(a, c); left = None
        def finding():
            nonlocal left
            if au.status == 0: return 7
            if g > v or q > last or (g > 0 and q < st(g - 1).cut_day) or (g < v and q > st(g).cut_day): return 8
            if me.reason != 4:
                ap = m.slot(me.approval_slot)
                if ap.posted == 0 or not ap.parts >> me.part & 1: return 8
            if any(o.state != 6 and o.reason == me.reason and same_money(o, me) for o in others): return 9
            if me.reason != 1 and g < v and day > st(g).cut_day + 60: return 10
            if me.reason != 4:
                left = ap.posted - sum(o.disputed if o.is_open else o.credited for o in others if o.reason != 4 and o.approval_slot == me.approval_slot)
                if left <= 0: return 11
            return 1
        r = finding(); s.state = r
        if r != 1: continue
        s.disputed = me.claim_amount if me.reason == 4 else min(me.claim_amount, left); s.opened_on = day - p.START_DAY; s.resolve_on = resolve(day, au.cycle_day) - p.START_DAY
        mk = 0 if l.grace else 1
        for o in others:
            if o.ended and same_money(o, me) and o.credited < o.disputed: mk |= 4; m.dispute(a, o.k).marks |= 2
            if o.is_open and same_money(o, me): mk |= 8
        s.marks = mk
    for k in range(p.D):                                                                      # 060 to 062
        s = m.dispute(a, k)
        if s.state != 1 or not s.legs & 2 or record_day(m, s.verdict_s) > s.resolve_on + p.START_DAY: continue
        c = min(s.verdict_amount, s.disputed) if s.verdict == 1 else 0
        _end(m, a, k, {1: 2 if c == s.disputed else 3, 2: 4, 3: 6}[s.verdict], c, last, m.p0 // DAY_NS - 1)
def _day8(m, a, d):
    au, l = m.auth(a), m.ledger(a); R11 = m.R >= 11; v = l.cycles_closed
    u = 0 if m.S == (d + 1) * DAY_NS else m.fresh.get(a, 0)
    has = R11 and any(m.dispute(a, k).state in OPENED for k in range(m.p.D)); bk = Book(m, a) if has else None
    if au.status:
        if l.grace: l.interest_sum += max(0, l.posted_balance - u - (bk.aside_sum(d) if has else 0))
        else: l.interest_sum += max(0, l.cycle_purchases - u - (bk.off(d, lambda x: x.reason != 4 and x.shown_on == v)[0] if has else 0))
    if v >= 1:
        i = v - 1; z = m.statement(a, i)
        if z.due_day == d:
            pay = l.cycle_payments; q, full, fee, unpaid = z.minimum_due, z.new_balance, m.fee(a, v), z.new_balance - pay
            if has:
                q, full = bk.Q(i, v), bk.B(i, v); fee = min(bk.U(i, v), bk.V(i, v))
                unpaid = max(0, bk.O(i, v) - pay - bk.aside_sum(d, lambda x: x.shown_on <= i or x.reason == 4) - sum(x.credited for x in bk.ds if x.reason == 4 and x.shown_on == v))
            if pay < q: l.past_due = 1; l.cycle_late_fee = fee; l.posted_balance += fee
            if pay < full:
                if not l.grace & 1: l.interest_sum += unpaid * (d + 1 - z.cut_day)
                l.grace |= 2
    if R11:
        for k in range(m.p.D):
            s = m.dispute(a, k)
            if s.state == 1 and s.resolve_on + m.p.START_DAY == d: _end(m, a, k, 5, s.disputed, d, d)
    if not (au.status == 1 and au.cycle_day == dom(d) and l.cycles_closed < m.C): return
    c = l.cycles_closed; q = l.interest_sum if l.grace else 0; i = q * au.rate // 3650000; keep = None; opened = False
    if R11:
        b2 = Book(m, a); keep = b2.K(c - 1, c) if c else 0; opened = any(x.is_open for x in b2.ds)
    l.posted_balance += i; g = l.grace; R = m.R; ls = l.interest_sum
    m._close(a, d, m.S // DAY_NS)
    t = m.statement(a, c); t.interest_sum = q; t.flags |= (g & 2) | (4 if opened else 0)
    t.minimum_due = minimum_due(t.new_balance, (t.late_fee if keep is None else keep) + i)
    l.interest_sum = 0; l.grace = 1 if g & 2 else 0
for f in (_dispute_ok, _dispute_in, _credit_payments, _take_disputes, _day8): setattr(Model, f.__name__, f)
Model.trace = property(lambda m: m.__dict__.setdefault('_tr', []))
