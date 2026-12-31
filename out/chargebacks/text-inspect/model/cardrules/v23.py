"""Rules version 23 (chargebacks), written from chargebacks-{design,specs}.md alone on top of v11.py; numbers are CHARGEBACK-nnn unless they say otherwise."""
import struct
from .records import DAY_NS
from .model import Model, minimum_due
from . import v11
from .v11 import Book, D_, OPENED, ENDED
WOA = 2
class X_:
    """A copy of an exchange."""
    def __init__(s, q, k):
        s.k = k
        for f in ('legs', 'reason', 'approval_slot', 'dispute_slot', 'amount', 'answer_amount', 'answer_approval_slot', 'state', 'marks', 'ended_cycle', 'answer_by', 'ended_day', 'credited', 'new_part'): setattr(s, f, getattr(q, f))
        s.out = [(getattr(q, f'left_out{i}'), getattr(q, f'left_of{i}')) for i in range(3)]
    is_open = property(lambda s: s.state == 1); ended = property(lambda s: s.state in (2, 3, 4))
    old_credit = property(lambda s: s.credited - s.new_part); after = property(lambda s: s.marks & 8)
    took = property(lambda s: {2: 0, 3: s.amount, 4: s.answer_amount}.get(s.state, 0))
def exchanges(m, a): return [x for k in range(m.p.H) for x in [X_(m.chargeback(a, k), k)] if x.state in (1, 2, 3, 4)] if m.R >= 23 else []
def withdrawn(x): return x.verdict == 3 and x.state in (2, 3, 6)                                                  # Words: ended by a verdict of 3; a lapse is not one
def disputes(m, a): return [x for k in range(m.p.D) for x in [D_(m.dispute(a, k), k, m.p.START_DAY)] if x.opened]

class Purchase:
    """038 to 041 for one approval as the table stands."""
    def __init__(s, m, a, ap):
        s.q = m.slot(ap); v = m.ledger(a).cycles_closed
        s.ds = [d for d in disputes(m, a) if d.reason != 4 and d.approval_slot == ap]; s.xs = [x for x in exchanges(m, a) if x.approval_slot == ap]
        s.posted = s.q.posted
        s.standing = sum(d.credited for d in s.ds if d.ended) + sum(x.credited for x in s.xs if x.ended)              # 038
        s.in_dispute = sum(d.disputed for d in s.ds if d.is_open)
        s.given = sum(x.amount - x.took for x in s.xs if x.ended); s.held = s.given + sum(x.amount for x in s.xs if x.is_open)     # 039
        s.left = s.posted - s.standing                                                                                # 040
        run = s.q.last_cycle_posted if s.q.last_cycle == v else 0
        nc = sum(d.credited for d in s.ds if d.shown_on == v) + sum(x.new_part for x in s.xs if x.ended and x.ended_cycle == v)
        s.new = max(0, run - nc); s.old = max(0, s.posted - run - (s.standing - nc))                                  # 041
def without_approval(q): return not q.legs & 4 and (q.response != 1 or not q.legs & 1)                                # 048
def contestable(m, q):                                                                                                # 047
    if without_approval(q): return q.posted
    s = max(0, q.request_amount - q.reversed_amount); ex = max(0, q.posted - s) if q.legs & 1 else 0
    return max(q.not_covered, ex if ex * 100 > s * m.p.TIP_PERCENT else 0)

# ---- intake ----
def _cb_ok(m, cat, domain, pl):                                                                                       # 016 to 021
    p = m.p; a, k = divmod(domain - p.chargeback(0, 0), p.H); acct, app, ds = struct.unpack_from('<III', pl); r = pl[12]
    if acct != p.auth(a) or not p.approval(a, 0) <= app < p.approval(a, 0) + p.N: return False
    if cat == 19: return not any(pl[8:])
    if any(pl[13:]) or r not in (1, 2): return False
    return p.dispute(a, 0) <= ds < p.dispute(a, 0) + p.D if r == 1 else ds == 0
def _cb_in(m, cat, domain, prim, pl, t):                                                                              # 034 to 037
    s = m.slot(domain); app, ds = struct.unpack_from('<II', pl, 4)
    if cat == 18:
        if not s.legs & 1: s.legs |= 1; s.reason = pl[12]; s.approval_slot = app; s.dispute_slot = ds; s.amount = prim; s.sent_s = t
    elif not s.legs & 2: s.legs |= 2; s.answer_amount = prim; s.answer_approval_slot = app; s.answer_s = t

# ---- postings ----
_settle_old = Model._settle_approval
def _settle_approval(m, l, q, S, closes):
    if m.R < 23: return _settle_old(m, l, q, S, closes)
    st, sec, was, fin = q.state, q.settled_s, q.posted, q.flags & 64
    _settle_old(m, l, q, S, closes); x = q.posted - was
    if x <= 0: return
    a = (q.o // 64 - m.p.approval(0, 0)) // m.p.N; v = l.cycles_closed; otb, past = m.found
    q.last_cycle_posted = (q.last_cycle_posted if q.last_cycle == v else 0) + x; q.last_cycle = v                     # 032
    late = st == 4 or st in (2, 5) and sec <= m.stored(m.p0) - m.p.HOLD_DAYS * 86400                                  # 042
    good = True                                                                                                       # 043
    if v: z = m.statement(a, v - 1); good = not (past if z.due_day < m.p0 // DAY_NS else z.flags & 1)
    if late and not (good or x <= otb) or fin: q.not_covered += x                                                     # 044, 045
    if q.legs & 8 and q.parts & 1 and not q.parts & q.parts + 1: q.flags |= 64                                        # 046

# ---- orders and answers ----
def _judge(m, a, k, first, last):
    """053 to 061; first: the first day not closed yet, last: the day on which it is applied."""
    s = m.chargeback(a, k); p = m.p
    if not s.legs & 1 or s.state: return
    P = Purchase(m, a, s.approval_slot); q = P.q
    if s.reason == 1:
        d = m.slot(s.dispute_slot)
        if d.state == 1 and d.approval_slot == s.approval_slot: return                                                # 053
        right = d.approval_slot == s.approval_slot and d.credited > 0; cause = d.credited_on + p.START_DAY
        top = min(d.credited - sum(x.amount for x in P.xs if x.reason == 1 and x.dispute_slot == s.dispute_slot), P.standing - P.held) if right else 0     # 058
    else:
        c = contestable(m, q); right = c > 0; cause = (m.OPEN_NS + (q.settled_s - 1) * 10 ** 9) // DAY_NS              # 056, 057
        top = c - sum(x.amount for x in P.xs if x.reason == 2)                                                        # 059
    top = min(top, P.posted - sum(x.amount for x in P.xs))
    s.state = 5 if not right else 6 if cause + p.SEND_DAYS < first else 7 if s.amount > top else 1
    if s.state == 1: s.answer_by = last + p.ANSWER_DAYS - p.START_DAY                                                 # 060
def _finish(m, a, k, state, day, first):
    s = m.chargeback(a, k); l = m.ledger(a); v = l.cycles_closed; before = Purchase(m, a, s.approval_slot)
    s.state = state; s.ended_cycle = v; s.ended_day = day - m.p.START_DAY                                             # 068
    P = Purchase(m, a, s.approval_slot); c = max(0, min(P.given - P.standing, P.left - P.in_dispute))                 # 069
    s.credited = c; l.posted_balance -= c
    if c:
        s.new_part = max(0, c - before.old)                                                                           # 070
        if v and m.statement(a, v - 1).due_day < first: s.marks |= 8                                                  # 071
def _answer(m, a, k, first, last):                                                                                    # 062 to 066
    s = m.chargeback(a, k)
    if not s.legs & 2 or s.state not in (1, 2): return
    if s.answer_approval_slot != s.approval_slot: s.marks |= 4; return
    if s.state == 2: s.marks |= 1; return
    if s.answer_amount > s.amount: s.marks |= 2
    _finish(m, a, k, 3 if s.answer_amount >= s.amount else 4, last, first)
def _cb_step(m, a):
    for k in range(m.p.H): _judge(m, a, k, m.p0 // DAY_NS, (m.S - 1) // DAY_NS); _answer(m, a, k, m.p0 // DAY_NS, (m.S - 1) // DAY_NS)

# ---- what a statement asks for ----
_binit, _T, _E = Book.__init__, Book.T, Book.E
def _init(b, m, a): _binit(b, m, a); b.xs = exchanges(m, a)
def Dp(b, ap, i, t):
    return sum(b.held(d, i) if b.counts(d, i) else b.given(d, i, t) for d in b.ds if d.reason != 4 and d.approval_slot == ap and d.shown_on <= i)
def cred(b, i, ap=None): return sum(x.old_credit for x in b.xs if x.ended and x.ended_cycle == i + 1 and not x.after and (ap is None or x.approval_slot == ap))
def L(b, i, t):                                                                                                       # 079
    r = 0
    for x in b.xs:
        for e, of in x.out:
            if of == i + 1: r += max(e - (b.Dp(x.approval_slot, i, t) - b.Dp(x.approval_slot, i, i)), min(e, b.cred(i, x.approval_slot)))
    return r
Book.__init__ = _init; Book.Dp = Dp; Book.cred = cred; Book.L = L
Book.T = lambda b, i, t: _T(b, i, t) - (b.L(i, t) if b.xs else 0)                                                     # 080
Book.E = lambda b, j, t: _E(b, j, t) + b.cred(j - 1) * (b.st[j - 1]['due_day'] - b.st[j - 1]['cut_day'])             # 081
def _leave_out(m, a, i):                                                                                              # 077, 078
    b = Book(m, a)
    for ap in sorted({x.approval_slot for x in b.xs}):
        xs = [x for x in b.xs if x.approval_slot == ap]; mine = [x for x in xs if x.is_open and x.reason == 2 or x.credited and x.ended and x.ended_cycle == i + 1 and not x.after]
        if not mine: continue
        P = Purchase(m, a, ap); c = b.cred(i, ap); x = sum(y.amount for y in xs if y.is_open and y.reason == 2)
        h = max(0, b.Dp(ap, i, i) - sum(d.credited for d in P.ds if b.counts(d, i)))
        o = P.old + sum(d.credited for d in P.ds if d.shown_on <= i < d.closed_cycle and d.ended and not b.counts(d, i))
        e = c + min(max(h, x), o) - h
        if e > 0:
            s = m.chargeback(a, mine[0].k); f = next(f for f in range(3) if not getattr(s, f'left_of{f}'))
            setattr(s, f'left_out{f}', e); setattr(s, f'left_of{f}', i + 1)
def aside(m, a, b, d, keep, bound):
    """What is set aside on d for the disputes that `keep` takes, by 085 at most `bound` of a purchase with a credit of an exchange."""
    r = 0; by = {}
    for x in b.ds:
        if keep(x):
            y = b.set_aside(x, d)
            if x.reason == 4: r += y
            else: by[x.approval_slot] = by.get(x.approval_slot, 0) + y
    for ap, y in by.items(): r += min(y, getattr(Purchase(m, a, ap), bound)) if any(x.approval_slot == ap and x.credited for x in b.xs) else y
    return r

# ---- a closed day ----
_day_old = Model._day8
def _day8(m, a, d):
    if m.R < 23: return _day_old(m, a, d)
    au, l = m.auth(a), m.ledger(a); v = l.cycles_closed; p = m.p
    for k in range(p.H):
        s = m.chargeback(a, k)
        if s.state == 1 and s.answer_by + p.START_DAY == d: _finish(m, a, k, 2, d, d)                                 # 067
    u = 0 if m.S == (d + 1) * DAY_NS else m.fresh.get(a, 0); bk = Book(m, a)
    if au.status:
        if l.grace: l.interest_sum += max(0, l.posted_balance - u - aside(m, a, bk, d, lambda x: True, 'left'))
        else:
            now = lambda x: x.reason != 4 and x.shown_on == v
            l.interest_sum += max(0, l.cycle_purchases - u - aside(m, a, bk, d, now, 'new') - sum(x.credited for x in bk.ds if now(x)) - sum(x.new_part for x in bk.xs if x.ended and x.ended_cycle == v))    # 084
    if v:
        i = v - 1; z = m.statement(a, i)
        if z.due_day == d:
            _leave_out(m, a, i); bk = Book(m, a); pay = l.cycle_payments; q, full, fee = bk.Q(i, v), bk.B(i, v), min(bk.U(i, v), bk.V(i, v))
            unpaid = max(0, bk.O(i, v) - pay - aside(m, a, bk, d, lambda x: x.shown_on <= i or x.reason == 4, 'old') - sum(x.credited for x in bk.ds if x.reason == 4 and x.shown_on == v) - bk.cred(i))       # 082
            if pay < q: l.past_due = 1; l.cycle_late_fee = fee; l.posted_balance += fee
            if pay < full:
                if not l.grace & 1: l.interest_sum += unpaid * (d + 1 - z.cut_day)
                l.grace |= 2
    for k in range(p.D):
        s = m.dispute(a, k)
        if s.state == 1 and s.resolve_on + p.START_DAY == d: v11._end(m, a, k, 5, s.disputed, d, d)
    for k in range(p.H):
        s = m.chargeback(a, k)
        if s.legs & 1 and s.state == 0: _judge(m, a, k, d, d); _answer(m, a, k, d, d)
    if not (au.status == 1 and au.cycle_day == v11.dom(d) and l.cycles_closed < m.C): return
    c = l.cycles_closed; q = l.interest_sum if l.grace else 0; i = q * au.rate // 3650000; b2 = Book(m, a); keep = b2.K(c - 1, c) if c else 0; opened = any(x.is_open for x in b2.ds)
    l.posted_balance += i; g = l.grace; m._close(a, d, m.S // DAY_NS)
    t = m.statement(a, c); t.interest_sum = q; t.flags |= (g & 2) | (4 if opened else 0); t.minimum_due = minimum_due(t.new_balance, keep + i)
    l.interest_sum = 0; l.grace = 1 if g & 2 else 0

# ---- disputes beside exchanges ----
def _take_disputes(m, a):
    """v11's, with 074 and 075: `left` and the credit of an ending."""
    p = m.p; au, l = m.auth(a), m.ledger(a); v = l.cycles_closed; last = (m.S - 1) // DAY_NS; record_day, same_money, resolve = v11.record_day, v11.same_money, v11.resolve
    for k in range(p.D):
        s = m.dispute(a, k)
        if not s.legs & 1 or s.state: continue
        me = D_(s, k, p.START_DAY); others = [o for o in disputes(m, a) if o.k != k]
        g, q = me.shown_on, me.posted_on; day = record_day(m, s.claim_s); st = lambda c: m.statement(a, c); left = None
        def finding():
            nonlocal left
            if au.status == 0: return 7
            if g > v or q > last or (g > 0 and q < st(g - 1).cut_day) or (g < v and q > st(g).cut_day): return 8
            if me.reason != 4:
                ap = m.slot(me.approval_slot)
                if ap.posted == 0 or not ap.parts >> me.part & 1: return 8
            if any(not withdrawn(o) and o.reason == me.reason and same_money(o, me) for o in others): return 9
            if me.reason != 1 and g < v and day > st(g).cut_day + 60: return 10
            if me.reason != 4:
                P = Purchase(m, a, me.approval_slot); left = P.left - P.in_dispute                                    # 074
                if left <= 0: return 11
            return 1
        r = finding(); s.state = r
        if r != 1: continue
        s.disputed = me.claim_amount if me.reason == 4 else min(me.claim_amount, left); s.opened_on = day - p.START_DAY; s.resolve_on = resolve(day, au.cycle_day) - p.START_DAY
        mk = 0 if l.grace else 1
        for o in others:
            if o.ended and same_money(o, me) and o.credited < o.disputed: mk |= 4; m.dispute(a, o.k).marks |= 2
        s.marks = mk
    for k in range(p.D):
        s = m.dispute(a, k)
        if s.state != 1 or not s.legs & 2 or record_day(m, s.verdict_s) > s.resolve_on + p.START_DAY: continue
        c = min(s.verdict_amount, s.disputed) if s.verdict == 1 else 0
        if s.reason != 4: P = Purchase(m, a, s.approval_slot); c = max(c, min(s.disputed, P.given - P.standing))     # 075
        v11._end(m, a, k, 2 if c == s.disputed else 3 if c else {2: 4, 3: 6}[s.verdict], c, last, m.p0 // DAY_NS - 1)
_take_old = Model._take_disputes
Model._take_disputes = lambda m, a: (_take_disputes if m.R >= 23 else _take_old)(m, a)
for f in (_cb_ok, _cb_in, _settle_approval, _cb_step, _day8): setattr(Model, f.__name__, f)

_aside11 = Book.set_aside
Book.set_aside = lambda b, d, day: 0 if b.m.R >= 23 and withdrawn(d) else _aside11(b, d, day)                         # 129; what 096 reads of others is this figure too
