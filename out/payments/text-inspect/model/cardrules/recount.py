"""The recount of interest-specs.md, paragraph *The recount* (INTEREST-075, VI5): from the ingress, with a running sum nowhere.
m.log holds the accepted records with the number of effective TICKs before each; m.eff the timestamps of the effective TICKs.  Nothing else of the run is used."""
from .records import DAY_NS
def first_day(m, k): return (m.eff[k - 1] if k else m.START_NS) // DAY_NS           # first day closed by step k
def recount(m, a, k):
    """Yields (place, value on the table, Q)."""
    l = m.ledger(a); s = m.auth(a); n = len(m.eff)
    if l.cycles_closed > m.C or not n: return
    st = [m.statement(a, c) for c in range(k)]
    parts, pays, seen, taken, hi, opened = [], [], set(), set(), -1, None
    for kind, b, i, num, x, more in m.log:
        if b != a: continue
        if kind == 'open' and opened is None: opened = i
        elif kind == 'part':
            if (num, more) in seen: continue
            seen.add((num, more))
            if i < n: parts.append((i, (m.eff[i] - 1) // DAY_NS, x))
        elif kind == 'pay':
            ok = num > hi or (num not in taken and hi - num <= 5)
            hi = max(hi, num)
            if num in taken: ok = False
            if ok: taken.add(num)
            if ok and i < n: pays.append((i, first_day(m, i), x))
    last = m.eff[-1] // DAY_NS - 1                                                   # last closed day
    if opened is None or opened >= n:
        if k == 0: yield 'ledger', l.interest_sum, 0
        return
    begin = first_day(m, opened)
    charge = [(st[c - 1].due_day + 1, st[c].late_fee) for c in range(1, k)]          # late fees, from the day after the due day
    if k: charge.append((st[k - 1].due_day + 1, l.cycle_late_fee))
    charge += [(t.closing_day + 1, t.interest_sum * s.rate // 3_650_000) for t in st]
    def G(d): return max(0, sum(x for _, q, x in parts if q <= d) + sum(x for q, x in charge if q <= d) - sum(x for _, q, x in pays if q <= d))
    def cutter(t): return next(i for i in range(n) if first_day(m, i) <= t.closing_day < m.eff[i] // DAY_NS)
    lost = [False] * (k + 2)
    for c in range(k + 1):
        lo = st[c - 1].closing_day + 1 if c else m.p.START_DAY
        hi_ = st[c].closing_day if c < k else last
        days = [d for d in range(lo, hi_ + 1) if d >= begin]
        cut = cutter(st[c - 1]) if c else -1
        B = lambda d: sum(x for i, q, x in parts if q <= d and i > cut)
        K = 0
        if c:
            z = st[c - 1]; K = sum(x for i, q, x in pays if i > cut and q <= z.due_day)
            lost[c] = z.due_day <= hi_ and z.new_balance > K
        if c and lost[c - 1]: Q = sum(map(G, days))
        elif lost[c]: Q = (z.due_day + 1 - z.cut_day) * (z.new_balance - K) + sum(B(d) for d in days if d <= z.due_day) + sum(G(d) for d in days if d > z.due_day)
        else: Q = 0 if c < k else sum(map(B, days))
        yield (c if c < k else 'ledger'), (st[c].interest_sum if c < k else l.interest_sum), Q
