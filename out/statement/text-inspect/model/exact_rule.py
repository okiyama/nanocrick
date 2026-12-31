"""Fork 1, the exact rule, rebuilt by the inspector on version 8's sum of cent-days.
The correction names an amount x, the day t on which the payment should have counted and the day e on which it entered.
The place of statement j holds two sums of the cycle AFTER statement j (cycle c = j+1; so a run with cycles_closed == C has a place for its last cycle):
  free = the days of the new purchases alone;  lost = the same up to the due day of j, the whole balance after it.
The kept book is walked with levels: a cut cycle was booked with the corrections known at its close."""
import sys, random; sys.dont_write_bytecode = True
from collections import Counter, namedtuple
from gen import *
from cardrules.v22 import Model22, minimum_due
Kept = namedtuple('Kept', 'fee interest bal need lost sum counted')
class Exact(Model22):
    grace_back = True
    def __init__(m, R, p, mutate=()): super().__init__(R, p, mutate); m.x = {}; m.sums = {}; m.below = False
    def _credit_in(m, a, j, reason, x):
        g = m.page(a, j)
        if g.asked & reason: return
        g.asked |= reason
        if reason == 2: m.x[a, j] = x                                     # (amount, t, e), set by the test beside the record
    def S(m, a, c): return m.sums.setdefault((a, c), [0, 0])               # c = index of the running cycle
    def rate(m, a): return m.auth(a).rate
    def start(m, a, c): return m.statement(a, c - 1).closing_day + 1 if c else m.p.START_DAY
    def events(m, a, K, L):
        """What the book has too much, by the kept book K with the corrections L: (first day, day after the last, amount)."""
        cc = m.ledger(a).cycles_closed; out = [(t, e, x) for (b, j), (x, t, e) in m.x.items() if b == a and j in L]; end = 10 ** 9
        for c in range(cc):
            z, g = m.statement(a, c), m.page(a, c)
            if c < len(K.fee): out.append((z.due_day + 1, end, m.charged(a, c) - K.fee[c]))
            if g.waived_day: out.append((g.waived_day, end, -(g.waived - (K.fee[c] if c < len(K.fee) else 0))))
            if c < len(K.interest): out.append((z.closing_day + 1, end, m.interest(a, c) - K.interest[c]))
            if g.corrected_day: out.append((g.corrected_day, end, -(g.fees_back + g.interest_back)))
        return [e for e in out if e[2]]
    def D(m, a, K, L, d): return sum(x for s, e, x in m.events(a, K, L) if s <= d < e)
    def Dsum(m, a, K, L, lo, hi): return sum(x * max(0, min(hi, e - 1) - max(lo, s) + 1) for s, e, x in m.events(a, K, L))
    def kept(m, a, L, upto=None, memo=None):
        """The kept book with the corrections of the places L, for the cycles 0 to upto (the running one with upto = cycles_closed)."""
        memo = {} if memo is None else memo; cc = m.ledger(a).cycles_closed; upto = cc if upto is None else upto; key = (L, upto)
        if key in memo: return memo[key]
        K = Kept([], [], [], [], [], [], []); today = m.today
        for c in range(upto + 1):
            run = c == cc; last = today - 1 if run else m.statement(a, c).closing_day
            M = frozenset(j for j in L if m.page(a, j).corrected_day and m.page(a, j).corrected_day <= (today if run else m.statement(a, c).closing_day))
            KM = None if not M or M == L else m.kept(a, M, c, memo)
            lost = False; unpaid = 0; before = K.lost[c - 1] if c else False; due = None
            if c:
                z = m.statement(a, c - 1); due = z.due_day; j = c - 1
                b = z.new_balance - m.D(a, K, L, z.closing_day) - (m.interest(a, j) - K.interest[j])
                stands = 0
                if j: q = m.page(a, j - 1); stands = 0 if q.waived_day and q.waived_day <= due else K.fee[j - 1]
                need = minimum_due(b, stands, K.interest[j]); K.bal.append(b); K.need.append(need)
                tested = due <= last; count = m.page(a, j).counted
                for (o, k), (x, t, e) in m.x.items():
                    if o != a or k not in L: continue
                    if m.start(a, c) <= t <= due < e: count += x             # it should have counted here
                    if t < m.start(a, c) <= e <= due: count -= x             # it counted here and should have counted before
                K.counted.append(count); f = m.charged(a, j) if tested else 0
                K.fee.append(0 if not f or count >= need else min(f, need, m.p.LATE_FEE_REPEAT if any(K.fee[max(0, j - 6):j]) else m.p.LATE_FEE_FIRST))
                unpaid = b - count if tested else 0; lost = unpaid > 0
            Q = m.ledger(a).interest_sum if run else m.statement(a, c).interest_sum; s = m.start(a, c)
            more = lambda lo: 0 if M == L else m.Dsum(a, K, L, lo, last) - (m.Dsum(a, KM, M, lo, last) if KM else 0)   # booked at this level already
            if before: q = Q - more(s)
            elif lost: q = m.S(a, c)[1] - more(due + 1) + unpaid * (due + 1 - m.statement(a, c - 1).cut_day)
            else: q = m.S(a, c)[0] if run else 0
            K.lost.append(lost); K.sum.append(q)
            if not run: K.interest.append(q * m.rate(a) // 3_650_000)
        memo[key] = K; return K
    def _pass(m, a, t):
        l = m.ledger(a); cc = l.cycles_closed; m.today = t; new = [j for j in range(cc) if m.page(a, j).asked & 2 and not m.page(a, j).corrected_day and m.statement(a, j).due_day < t]
        old = frozenset(j for j in range(cc) if m.page(a, j).corrected_day)
        if new:
            L = old | frozenset(new); K = m.kept(a, L); over = m.D(a, K, L, t)
            if m.grace_back:
                before = K.lost[cc - 1] if cc else False; now = (2 if K.lost[cc] else 0) | (1 if before else 0)
                if cc:
                    due = m.statement(a, cc - 1).due_day; KM = m.kept(a, old) if old else None
                    m.S(a, cc)[1] -= m.Dsum(a, K, L, due + 1, t - 1) - (m.Dsum(a, KM, old, due + 1, t - 1) if old else 0)
                l.interest_sum = K.sum[cc]; l.grace = now
            for j in new: m.page(a, j).corrected_day = t
            if over < 0: m.negative = getattr(m, 'negative', 0) + 1
            g = m.page(a, new[0]); g.fees_back += over; l.posted_balance -= over
        for j in range(cc):
            g = m.page(a, j)
            if g.asked & 1 and not g.waived_day and m.charged(a, j) > 0:
                x = m.kept(a, frozenset(k for k in range(cc) if m.page(a, k).corrected_day)).fee[j]; g.waived = x; g.waived_day = t; l.posted_balance -= x
    def judge(m, a, q=None, upto=None):
        cc = m.ledger(a).cycles_closed
        K = m.kept(a, frozenset(j for j in range(cc) if m.page(a, j).corrected_day)); return [(0, K.bal[c], K.need[c], K.fee[c]) for c in range(cc)]
    def _due8(m, a, d, new):
        """The live test: a payment that a correction moved into an earlier cycle does not count here a second time."""
        l = m.ledger(a); v = l.cycles_closed; moved = 0
        if v and m.statement(a, v - 1).due_day == d and m.once:
            s0 = m.start(a, v); moved = sum(x for (b, j), (x, t, e) in m.x.items() if b == a and m.page(a, j).corrected_day and t < s0 <= e <= d)
        if not moved: return super()._due8(a, d, new)
        z = m.statement(a, v - 1); cp = l.cycle_payments; m.page(a, v - 1).counted = cp; J = m.judge(a); _, bal, need, _ = J[v - 1]
        if cp - moved < need:
            l.past_due = 1; f = min(m.p.LATE_FEE_REPEAT if any(q[3] for q in J[max(0, v - 7):v - 1]) else m.p.LATE_FEE_FIRST, need); l.cycle_late_fee = f; l.posted_balance += f
        if cp - moved < bal:
            if not l.grace & 1: l.interest_sum += (bal - cp + moved) * (z.due_day + 1 - z.cut_day)
            l.grace |= 2
    once = True
    def _days8(m, p, S):
        A = m.p.A; w = m.world; m.today = p // DAY_NS
        for a in range(A): m._pass(a, p // DAY_NS)
        for d in range(p // DAY_NS, S // DAY_NS):
            for a in range(A):
                s, l = m.auth(a), m.ledger(a); u = 0 if S == (d + 1) * DAY_NS else m.fresh.get(a, 0); c = l.cycles_closed
                if s.status:
                    whole, buys = max(0, l.posted_balance - u), max(0, l.cycle_purchases - u); m.below |= l.posted_balance - u < 0
                    l.interest_sum += whole if l.grace else buys; T = m.S(a, c); T[0] += buys; T[1] += whole if c and d > m.statement(a, c - 1).due_day else buys
            m.today = d + 1
            for a in range(A): m._due8(a, d, True)
            for a in range(A): m._close8(a, d, S // DAY_NS, True)
            for a in range(A): m._pass(a, d + 1)
        for a in range(A): s, l = m.auth(a), m.ledger(a); s.open_to_buy = s.credit_limit - l.posted_balance - l.confirmed_holds
        w.days_closed += S // DAY_NS - p // DAY_NS; w.last_settle_ns = S; w.windows_settled += 1; m.clean = True
def twin(seed, rule=Exact, after_cut=False, gaps=False, forget=False):
    g = random.Random(f'exact {seed}'); days = g.choice((130, 190, 260)); p = Params(1, 21184 + g.randrange(200), days, 14, 1, 1, 3000, 4100, 7); t0 = p.START_DAY * D8
    rate = g.choice((0, 999, 2400, 2400, 2999, 10000)); cyc = g.choice((1, 2, 9, 15, 28)); size = g.choice((60_000, 600_000)); H2 = H * 9
    buys = sorted((g.randrange(20) if n == 0 else g.randrange(days), g.randrange(size // 10, size)) for n in range(g.randrange(3, 14)))
    wrongs = {}; first = g.randrange(1, 3); wrongs[first] = g.randrange(1, 9)
    if g.random() < .5: wrongs[first + g.randrange(1, 3)] = g.randrange(1, 9)
    habit = [g.choice(('full', 'full', 'need', 'some', 'over')) for _ in range(20)]; early = [g.choice((0, 0, 1, 4, 11)) for _ in range(20)]; lag = [g.choice((0, 1, 6, 15, 33, 70)) for _ in range(20)]
    waive = {j: g.choice((2, 40)) for j in range(9) if g.random() < .12}
    ticks = [d for d in range(days + 1) if d in (0, days) or not gaps or g.random() > .12]; first_day = lambda q: p.START_DAY + max(d for d in ticks if d <= q - p.START_DAY)
    cyc0 = g.randrange(20, days)
    def play(cls, late, amounts, corrections, right=None):
        m = cls(22, p); m.apply(opening(p, 0, t0 - H, 99_999_999, cyc, rate)); plan = []; seen = 0; no = 0; tickets = []; used = {}
        for d in range(days + 1):
            today = p.START_DAY + d
            if d in ticks: m.apply(tick(t0 + d * D8))
            if forget and late and d >= cyc0 and not getattr(m, 'forgot', 0): m.forgot = 1; m.sums = {}
            if d == days: break
            T = t0 + d * D8 + H2; l = m.ledger(0); cc = l.cycles_closed
            for n, (q, x) in enumerate(buys):
                if q == d: m.apply(auth_decide(p, 0, n, T, x, issuer=1)); m.apply(auth_record(p, 0, n, T, x, issuer=1)); m.apply(part(p, 0, n, T, x, 0, 0, issuer=1))
            if cc and cc != seen:
                seen = cc; j = cc - 1; z = m.statement(0, j); _, b, need, _ = m.judge(0)[j]
                if j in amounts: x = amounts[j]
                elif amounts: x = 0
                else: x = max(0, {'full': b, 'need': need, 'some': (b + need) // 2, 'over': need + 1}[habit[j]]); 
                if j in wrongs and j not in amounts: x = max(x, need)
                used[j] = x; t = z.due_day - early[j]; e = z.due_day + wrongs[j] + (after_cut and 9) if late and j in wrongs else t
                if x > 0: plan.append((e, x))
                if j in wrongs and x > 0 and late: tickets.append((e + 1 + lag[j], j, x, t, e))
                if j in waive: tickets.append((z.due_day + waive[j], j, None, 0, 0))
            for e, x in [q for q in plan if q[0] == today]: plan.remove((e, x)); m.apply(payment(p, 0, no, T, x)); no += 1
            for q in [q for q in tickets if q[0] == today]:
                tickets.remove(q); _, j, x, t, e = q
                if x is None: m.apply(fee_credit(p, 0, j, T, 1)); continue
                if not corrections: continue
                if isinstance(m, Exact): m.page(0, j).asked |= 2; m.x[0, j] = (x, first_day(t), first_day(e)); m.clean = False
                else:
                    cc = m.ledger(0).cycles_closed; m.apply(fee_credit(p, 0, j, T, 2, max(0, sum(m.interest(0, c) - right.interest(0, c) for c in range(j + 1, cc)) - sum(m.page(0, c).interest_back for c in range(cc))) if right else 0))
        m.tickets = tickets; m.used = used; m.tail = plan; return m
    w1 = play(rule, True, {}, True); w0 = play(rule, False, w1.used, True)
    if rule is not Exact: w1 = play(rule, True, w1.used, True, w0)
    return p, w1, w0, wrongs
def measure(n, rule=Exact, after_cut=False, first=0, **kw):
    c = Counter(); bad = []; left = []
    for s in range(first, first + n) if not isinstance(first, list) else first:
        p, w1, w0, wrongs = twin(s, rule, after_cut, **kw); c['streams'] += 1
        if rule is Exact and getattr(w1, 'negative', 0): c['the kept book is worse than the booked one'] += 1; continue
        cross = rule is Exact and any(j + 1 < w1.ledger(0).cycles_closed and e > w1.statement(0, j + 1).closing_day for (a, j), (x, t, e) in w1.x.items()); K_ = 'entered after the next cut: ' if cross else 'entered before it: '
        if any(t[2] for t in w1.tickets) or w1.tail != w0.tail: c['left out: the range ends before the correction'] += 1; continue
        if rule is Exact and (w0.below or w1.below):
            x = w1.ledger(0).posted_balance - w0.ledger(0).posted_balance; c['apart: in credit on some day'] += 1; c['  of them ' + ('equal' if x == 0 else 'cardholder owes less' if x < 0 else 'cardholder owes more')] += 1; m_ = c['  greatest gap, cents']; c['  greatest gap, cents'] = max(m_, abs(x)); continue
        a, b = w1.ledger(0), w0.ledger(0); cc = a.cycles_closed; c['compared'] += 1; c[K_ + 'compared'] += 1; J, K = w1.judge(0), w0.judge(0)
        late = [j for j in wrongs if w1.page(0, j).corrected_day]; c['corrections'] += len(late)
        c['mistake cost something'] += any(w1.page(0, j).fees_back + w1.page(0, j).interest_back for j in late)
        q = max([w1.page(0, j).corrected_day for j in late] or [0])
        same = a.posted_balance == b.posted_balance and [x[1:] for x in J] == [x[1:] for x in K]
        if rule is Exact: same = same and (a.interest_sum if a.grace else 0, a.grace) == (b.interest_sum if b.grace else 0, b.grace) and all(w1.statement(0, k).interest_sum == w0.statement(0, k).interest_sum and w1.statement(0, k).new_balance == w0.statement(0, k).new_balance for k in range(cc) if w1.statement(0, k).closing_day >= q)
        c['statements after the last correction'] += sum(w1.statement(0, k).closing_day >= q for k in range(cc)); c['equal'] += same; c[K_ + 'equal'] += same
        if not same: bad.append((s, a.posted_balance - b.posted_balance, a.grace, b.grace, wrongs)); left.append(a.posted_balance - b.posted_balance)
        c['credit below 0'] += getattr(w1, 'negative', 0)
    print(rule.__name__, 'payment after the next cut' if after_cut else 'payment before the next cut', kw, dict(c)); 
    if left: left.sort(); print('  owed more than without the mistake:', len(left), 'accounts, least', left[0], 'median', left[len(left) // 2], 'greatest', left[-1])
    print('  ', bad[:6])
if __name__ == '__main__':
    n, f = int(sys.argv[1]), int(sys.argv[2]); measure(n, first=f); measure(n // 2, Exact, True, f)
