"""The rules of the fixed base (cc/v11-text at d68ac8cf) put under my version 23: DISP-138, 139, 140, 141, 071, 076, 083, 084, 085, 092, 096 (and 143 through CHARGEBACK-075). `import fixbase` patches Book."""
from cardrules import *
from cardrules import v11, v23
from cardrules.v11 import Book, same_money, DAY_NS
def over(b, e, d):                                                                            # 138: e takes over from d
    if e.k == d.k or not same_money(e, d) or not (d.taken and e.again): return False
    if d.again and e.taken: return (e.opened_on, e.claim_s, e.k) > (d.opened_on, d.claim_s, d.k)
    return True
def held(b, d, i, t=None):                                                                    # 071
    if not (d.ended and d.taken): return d.disputed
    t = b.v if t is None else t
    return d.credited + max(0, d.disputed - d.credited - sum(b.LL(e, i, t) for e in b.ds if b.over(e, d)))
def LL(b, d, i, t):                                                                           # 139
    key = ('LL', d.k, i, t)
    if key not in b.c:
        b.c[key] = b.held(d, i, t) if b.counts(d, i) else d.credited if d.ended and i < d.closed_cycle <= t and d.shown_on <= i + (d.reason == 4) else 0
    return b.c[key]
def aside_on(b, d, q):                                                                        # 140
    if not d.opened or not d.aside or d.opened_on > q: return False
    if d.is_open: return True
    if d.state in (3, 4): return d.closed_cycle in (b.v, b.m.C) or q <= b.st[d.closed_cycle]['due_day']
    if d.state == 6: return q < max(d.opened_on, min(d.resolve_on, (b.m.OPEN_NS + d.verdict_s * 10**9) // DAY_NS))
    return False
def Y(b, e, q):                                                                               # 141
    r = 0
    for d in b.ds:
        if b.over(e, d) and b.aside_on(d, q):
            r = max(r, d.disputed - d.credited - sum(f.disputed for f in b.ds if f.k < e.k and b.over(f, d) and not b.over(e, f) and not b.over(f, e)))
    return r
def W(b, j, full, e, x, f, c):                                                                # 076
    t = 0
    for d, y in x:
        n = b.n(d, j, full, e) if y else 0
        if not n: continue
        if not any(b.over(d, o) for o in b.ds): t += y * n; continue
        lo = max(d.posted_on, b.first(j, full))
        if j > 0 and not full and d.reason == 4 and d.shown_on == j and d.posted_on <= b.st[j - 1]['due_day']: lo = b.st[j - 1]['cut_day']
        due = b.st[j - 1]['due_day'] if j > 0 and not full and (d.shown_on < j or d.reason == 4) else -1
        for q in range(lo, lo + n): t += max(0, y - b.Y(d, due if q < due else q))
    m = max(0, e - b.first(j, full) + 1)
    for h in range(j): t += c(h) * m + f(h) * (max(0, e - b.st[j - 1]['due_day']) if h == j - 1 else m)
    return t
def T(b, i, t):                                                                               # 084 and CHARGEBACK-080
    key = ('T', i, t)
    if key not in b.c:
        b.c[key] = b.st[i]['new_balance'] - sum(b.LL(d, i, t) for d in b.ds if d.shown_on <= i) - sum(b.K(j, i) - b.AF(i, j, t) for j in range(i)) - sum(b.J(j, i) - b.AJ(i, j, t) for j in range(i + 1))
    return b.c[key] - (b.L(i, t) if getattr(b, 'xs', None) else 0)
def AJ(b, i, j, t):                                                                           # 083
    key = ('AJ', i, j, t)
    if key not in b.c:
        cs = [d for d in b.ds if b.counts(d, i)]
        if not cs or b.S(j, t) == 0: r = b.J(j, t)
        else:
            w = b.W(j, b.G(j - 1, j), b.st[j]['closing_day'], [(d, b.held(d, i, t) - (d.credited if d.ended and d.closed_cycle <= t else 0)) for d in cs], lambda h: b.K(h, t) - b.AF(i, h, t), lambda h: b.J(h, t) - b.AJ(i, h, t))
            r = b.D1(max(0, b.S(j, t) - w))
        b.c[key] = r
    return b.c[key]
def Z(b, i, t): return sum(b.LL(d, i, t) for d in b.ds if d.reason == 4 and d.shown_on == i + 1)   # 085
def Dp(b, ap, i, t): return sum(b.LL(d, i, t) for d in b.ds if d.reason != 4 and d.approval_slot == ap and d.shown_on <= i)
def set_aside(b, d, day):                                                                     # 096
    if not b.aside_on(d, day): return 0
    if d.is_open: return d.disputed
    return max(0, d.disputed - d.credited - sum(b.set_aside(e, day) + e.credited for e in b.ds if b.over(e, d)))
_again0 = v11._again
def _again(m, a, before, e, old, d=None, credited=0):                                         # 092, last clause by W
    n0 = Book.n
    def n(b, x, j, full, en):
        return n0(b, x, j, full, en)
    l = m.ledger(a); g = old['grace']; af = Book(m, a); v = af.v
    if g and (af.G(v, v) or v and af.G(v - 1, v)) or g or not credited: return _again0(m, a, before, e, old, d, credited)
    if (v and af.G(v - 1, v)) or af.G(v, v): return _again0(m, a, before, e, old, d, credited)
    x = next(x for x in af.ds if x.k == d); s0 = l.interest_sum; r = _again0(m, a, before, e, old, d, credited)
    if x.shown_on == v and x.reason != 4: l.interest_sum = max(0, s0 - af.W(v, False, e, [(x, credited)], lambda h: 0, lambda h: 0))
    return r
v11._again = _again
for f in (over, held, LL, aside_on, Y, W, T, AJ, Z, Dp, set_aside): setattr(Book, f.__name__, f)
