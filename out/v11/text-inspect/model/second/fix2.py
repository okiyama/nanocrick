"""My closing change for what is left of B1: `import fix2`. What was set aside on a day is added up over all earlier disputes about the money, and what other credits have already used of it is what they credited, not what they claimed."""
from cardrules.v11 import Book
def Y(b, e, q, used=()):
    ds = [d for d in b.ds if b.over(e, d) and b.aside_on(d, q)]
    if not ds: return 0
    a = sum(max(0, d.disputed - d.credited - sum(f.disputed for f in ds if b.over(f, d))) for d in ds); u = dict(used)
    for f in b.ds:
        if f.k != e.k and any(b.over(f, d) for d in ds) and f.k in u: a -= u[f.k]
    if e.k in u: a -= u[e.k]
    return max(0, a)
def W(b, j, full, e, x, f, c, t=None):
    """x: (dispute, amount). Credits already taken out of the sum are all credited amounts but those in x."""
    now = {d.k: y for d, y in x if y}; used = {d.k: (d.credited if t is None or d.closed_cycle <= t else 0) for d in b.ds if d.ended}
    if t is None or not b.adding: used = {k: v for k, v in used.items() if k not in now}
    r = 0
    for d, y in x:
        if not y: continue
        due = b.st[j - 1]['due_day'] if j > 0 and not full and (d.shown_on < j or d.reason == 4) else 0; memo = {}
        for q in b.n(d, j, full, e):
            z = max(q, due)
            if z not in memo: memo[z] = Y(b, d, z, used.items())
            r += max(0, y - memo[z])
        used[d.k] = used.get(d.k, 0) + y
    m = max(0, e - b.first(j, full) + 1)
    for h in range(j): r += c(h) * m + f(h) * (max(0, e - b.st[j - 1]['due_day']) if h == j - 1 else m)
    return r
oS, oAJ = Book.S, Book.AJ
def at(old, adding):
    def g(b, *k):
        keep = getattr(b, 'level', None), b.adding; b.level, b.adding = k[-1], adding
        try: return old(b, *k)
        finally: b.level, b.adding = keep
    return g
Book.adding = False; Book.level = None
Book.S, Book.AJ = at(oS, False), at(oAJ, True)
Book.W = lambda b, j, full, e, x, f, c: W(b, j, full, e, sorted(x, key=lambda p: (p[0].closed_cycle, p[0].credited_on, p[0].k)) if not b.adding else x, f, c, b.level)
