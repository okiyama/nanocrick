"""The fix tried for F1: `import fix` changes Book in two places.
1. held() of a dispute whose money was claimed again also gives up what is credited at the level for the later dispute.
2. n() leaves out the days on which an earlier dispute about the same money had set it aside."""
from cardrules.v11 import Book, same_money, record_day
def held(b, d, i, t=None):
    if not (d.ended and d.taken): return d.disputed
    x = 0
    for o in b.ds:
        if o.k != d.k and same_money(o, d) and o.again: x += o.disputed if b.counts(o, i) else (b.given(o, i, t) if t is not None else 0)
    return d.credited + max(0, d.disputed - d.credited - x)
def T(b, i, t):
    key = ('T', i, t)
    if key not in b.c:
        x = b.st[i]['new_balance']
        for d in b.ds:
            if d.shown_on <= i: x -= b.held(d, i, t) if b.counts(d, i) else b.given(d, i, t)
        b.c[key] = x - sum(b.K(j, i) - b.AF(i, j, t) for j in range(i)) - sum(b.J(j, i) - b.AJ(i, j, t) for j in range(i + 1))
    return b.c[key]
def aside_days(b, o):
    if not o.aside or not o.ended: return None
    if o.state in (4, 3): last = b.st[o.closed_cycle]['due_day'] if o.closed_cycle < b.v else 10**9
    else: last = max(o.opened_on, (b.m.OPEN_NS + o.verdict_s * 10**9) // (86400 * 10**9)) - 1
    return o.opened_on, last
old = Book.n
def n(b, d, j, full, e):
    x = old(b, d, j, full, e)
    if not x: return 0
    lo = max(d.posted_on, b.first(j, full)); hi = min(e, d.opened_on - 1) if d.aside else e; off = set()
    for o in b.ds:
        if o.k == d.k or not same_money(o, d) or o.opened_on > d.opened_on or not d.again: continue
        r = aside_days(b, o)
        if r:
            off |= set(range(max(lo, r[0]), min(hi, r[1]) + 1))
            if j > 0 and not full and o.shown_on < j and r[0] <= b.st[j - 1]['due_day'] <= r[1]: off |= set(range(lo, min(hi, b.st[j - 1]['due_day']) + 1))
    return max(0, x - len(off))
Book.held, Book.T, Book.n = held, T, n
