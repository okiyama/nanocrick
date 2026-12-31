"""Rules version 8 (interest) and version 22 (a page for each statement, waiver, correction), written from interest-{design,specs}.md and
statement-{design,specs}.md alone, before the author's models were read.  Line numbers are those of statement-specs.md (PAGE-...)."""
from .model import Model, Slot, minimum_due, dom, year, MAX_AMOUNT
from .records import DAY_NS
import functools

def month(x, r):
    """PAGE-063: one month of an estimate: (interest, payment, rest)."""
    i = (2 * x * r + 120_000) // 240_000
    pay = min(x + i, MAX_AMOUNT, max(2500, (x + i) // 100 + i))
    return i, pay, x + i - pay
def payment_36(b, r):
    """PAGE-068: least number of cents that leaves nothing after 36 months. Found by trying cents from a bound below, no formula."""
    def rest(p):
        x = b
        for _ in range(36):
            x += (2 * x * r + 120_000) // 240_000; x -= min(p, x)
        return x
    lo, hi = 0, b + (2 * b * r + 120_000) // 240_000
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if rest(mid) == 0: hi = mid
        else: lo = mid
    assert rest(hi) == 0 and rest(hi - 1) > 0; return hi
@functools.lru_cache(None)
def notice(b, q, r):
    """PAGE-064 to 070: (notice, months, months_cost, payment_36)."""
    if b <= q: return 0, 0, 0, 0
    i, pay, x = month(b, r)
    if pay <= i: return 3, 0, 0, payment_36(b, r)
    n = cost = 0; x = b
    while x > 0 and n < 1200: _, pay, x = month(x, r); n += 1; cost += pay
    if x > 0: return 4, 0, 0, 0
    p36 = payment_36(b, r)
    return (1, n, cost, p36) if n >= 42 and p36 >= q else (2, n, cost, 0)

class Model22(Model):
    def interest(m, a, c):
        """i(c) of a cut statement."""
        return m.statement(a, c).interest_sum * m.auth(a).rate // 3_650_000 if c >= 0 else 0
    # ---- intake, PAGE-024, 025 ----
    def _credit_in(m, a, j, reason, x):
        g = m.page(a, j)
        if g.asked & reason: return
        g.asked |= reason
        if reason == 2: g.interest_asked = x
    # ---- the judgement ----
    def charged(m, a, c):
        """The fee charged for missing statement(a, c)."""
        cc = m.ledger(a).cycles_closed
        return m.statement(a, c + 1).late_fee if c + 1 < cc else m.ledger(a).cycle_late_fee if c + 1 == cc else 0
    def judge(m, a, q=None, upto=None):
        """[(r, b, required, holds)] for the cut statements, by the numbered paragraphs 1 to 5."""
        cc = m.ledger(a).cycles_closed if upto is None else upto; st = [m.statement(a, c) for c in range(cc)]; pg = [m.page(a, c) for c in range(cc)]
        i = [m.interest(a, c) for c in range(cc)]
        by = lambda day, x=None: day != 0 and (x is None or day <= x) and (q is None or day <= q)
        r = [0] * cc
        for j in range(cc):                                              # 1
            if by(pg[j].interest_day):
                left = pg[j].interest_back
                for k in range(j + 1, cc): t = min(left, i[k] - r[k]); r[k] += t; left -= t
        h = []; out = []
        for c in range(cc):
            due = st[c].due_day; close = st[c].closing_day
            stands = [None] + [0 if by(pg[k - 1].waived_day, due) else h[k - 1] for k in range(1, c + 1)]          # 2
            wrong = sum(st[k].late_fee - stands[k] for k in range(1, c + 1)) + sum(r[:c + 1])                      # 3
            off = sum((g.waived if by(g.waived_day, close) else 0) + (g.fees_back if by(g.corrected_day, close) else 0) + (g.interest_back if by(g.interest_day, close) else 0) for g in pg)
            b = st[c].new_balance - wrong + off
            s = stands[c] if c else 0
            need = 0 if b <= 0 else min(b, MAX_AMOUNT, max(2500, b // 100 + s + i[c] - r[c]))                      # 4
            f = m.charged(a, c)                                                                                    # 5
            if f == 0 or by(pg[c].corrected_day) or pg[c].counted >= need: hold = 0
            else: hold = min(f, need, m.p.LATE_FEE_REPEAT if any(h[max(0, c - 6):c]) else m.p.LATE_FEE_FIRST)
            h.append(hold); out.append((r[c], b, need, hold))
        return out
    # ---- one pass over the places, PAGE-032 to 044 ----
    def _pass(m, a, t):
        l = m.ledger(a); cc = l.cycles_closed
        for j in range(cc):
            g = m.page(a, j); z = m.statement(a, j)
            if g.asked & 2 and z.due_day < t:
                did = False
                if g.interest_asked and g.interest_day == 0 and j + 1 < cc:                                         # 033, 034
                    room = min(sum(m.interest(a, c) for c in range(k + 1, cc)) - sum(m.page(a, c).interest_back for c in range(k, cc)) for k in range(j + 1))
                    g.interest_back = min(g.interest_asked, room); g.interest_day = t; l.posted_balance -= g.interest_back; did = True
                if g.corrected_day == 0: g.corrected_day = t; did = True                                            # 032
                if did:                                                                                             # 036
                    J = m.judge(a); x = sum(m.charged(a, c) - (J[c][3] if m.page(a, c).waived_day == 0 else 0) for c in range(cc)) - sum(m.page(a, c).waived + m.page(a, c).fees_back for c in range(cc))
                    if x < 0: m.negative = getattr(m, 'negative', 0) + 1
                    g.fees_back += x; l.posted_balance -= x
            if g.asked & 1 and g.waived_day == 0 and m.charged(a, j) > 0:                                            # 041
                x = m.judge(a)[j][3]; g.waived = x; g.waived_day = t; l.posted_balance -= x
    # ---- the days of a step ----
    def _days8(m, p, S):
        R, A = m.R, m.p.A; w = m.world; new = R >= 22
        if new:
            for a in range(A): m._pass(a, p // DAY_NS)
        for d in range(p // DAY_NS, S // DAY_NS):
            for a in range(A):                                                                                      # 6.2 of interest-design
                s, l = m.auth(a), m.ledger(a); u = 0 if S == (d + 1) * DAY_NS else m.fresh.get(a, 0)
                if s.status: l.interest_sum += max(0, (l.posted_balance if l.grace else l.cycle_purchases) - u)
            for a in range(A): m._due8(a, d, new)
            for a in range(A): m._close8(a, d, S // DAY_NS, new)
            if new:
                for a in range(A): m._pass(a, d + 1)
        for a in range(A): s, l = m.auth(a), m.ledger(a); s.open_to_buy = s.credit_limit - l.posted_balance - l.confirmed_holds
        w.days_closed += S // DAY_NS - p // DAY_NS; w.last_settle_ns = S; w.windows_settled += 1; m.clean = True
    def _due8(m, a, d, new):
        l = m.ledger(a); v = l.cycles_closed
        if v < 1 or m.statement(a, v - 1).due_day != d: return
        z = m.statement(a, v - 1); cp = l.cycle_payments; bal, need, amount = z.new_balance, z.minimum_due, None
        if new:
            m.page(a, v - 1).counted = cp                                                                           # 050
            J = m.judge(a); _, bal, need, _ = J[v - 1]; amount = m.p.LATE_FEE_REPEAT if any(x[3] for x in J[max(0, v - 7):v - 1]) else m.p.LATE_FEE_FIRST   # 053
        if cp < need:
            l.past_due = 1; f = min(amount, need) if new else m.fee(a, v); l.cycle_late_fee = f; l.posted_balance += f
        if cp < bal:                                                                                                # 056 to 058
            if not l.grace & 1: l.interest_sum += (bal - cp) * (z.due_day + 1 - z.cut_day)
            l.grace |= 2
    def _close8(m, a, d, cut, new):
        s, l = m.auth(a), m.ledger(a); c = l.cycles_closed
        if not (s.status == 1 and s.cycle_day == dom(d) and c < m.C): return
        if new: J = m.judge(a); f = 0 if c == 0 or m.page(a, c - 1).waived_day else J[c - 1][3]                      # 060
        q = l.interest_sum if l.grace else 0; i = q * s.rate // 3_650_000; l.posted_balance += i; g = l.grace; fee = l.cycle_late_fee
        m._close(a, d, cut)                                                                                         # fields of version 7
        t = m.statement(a, c); t.interest_sum = q; t.flags |= g & 2; t.minimum_due = minimum_due(t.new_balance, f if new else fee, i)
        l.interest_sum = 0; l.grace = g >> 1 & 1
        if new: x = m.page(a, c); x.notice, x.months, x.months_cost, x.payment_36 = notice(t.new_balance, t.minimum_due, s.rate)
    # ---- what a page shows, PAGE-083 to 105: the figures, not the wording ----
    def counts_as(m, a, c):
        g, z = m.page(a, c), m.statement(a, c); cc = m.ledger(a).cycles_closed
        if g.corrected_day: return 'corrected'
        if not m.tested(a, c): return 'not tested'
        return 'missed' if g.counted < m.judge(a)[c][2] else 'met'
    def tested(m, a, c):
        cc = m.ledger(a).cycles_closed; z = m.statement(a, c)
        return z.due_day <= m.statement(a, c + 1).closing_day if c + 1 < cc else z.due_day < m.p.START_DAY + m.world.days_closed
    def figures(m, a, c):
        t = m.statement(a, c); lo = m.statement(a, c - 1).cut_day if c else 0; lc = m.statement(a, c - 1).closing_day if c else 0; F = {}
        buys = []
        for n in range(m.p.N):
            q = m.approval(a, n); at = q.settled_s * 10 ** 9 + m.OPEN_NS
            if q.posted and q.state != 1 and lo * DAY_NS < at <= t.cut_day * DAY_NS: buys.append(((at - 1) // DAY_NS, q.merchant, q.mcc, q.posted))
        F['buys'] = sorted(buys); F['other parts'] = t.purchases - sum(b[3] for b in buys); cr = []
        for j in range(m.ledger(a).cycles_closed):
            g = m.page(a, j)
            for kind, x, day in (('late fee waived', g.waived, g.waived_day), ('late fees given back', g.fees_back, g.corrected_day), ('interest given back', g.interest_back, g.interest_day)):
                if x and lc < day <= t.closing_day: cr.append((day, kind, j, x))
        F['credits'] = sorted(cr); g = m.page(a, c); F['notice'] = g.notice
        if g.notice in (1, 2): F['time'] = f'{g.months} months' if g.months < 24 else f'{(g.months + 6) // 12} years'; F['cost'] = g.months_cost
        if g.notice in (1, 3): F['36'] = g.payment_36; F['saving'] = max(0, g.months_cost - 36 * g.payment_36) if g.notice == 1 else None
        F['in time'] = [j for j in range(c) if m.page(a, j).corrected_day and lc < m.page(a, j).corrected_day <= t.closing_day]
        F['adds up'] = t.previous_balance + sum(b[3] for b in buys) + F['other parts'] - t.payments - sum(x[3] for x in cr) + t.late_fee + m.interest(a, c) == t.new_balance
        F['fees this year'] = m.year_to_date(a, c)
        y = year(t.closing_day); F['interest this year'] = sum(m.interest(a, j) for j in range(c + 1) if year(m.statement(a, j).closing_day) == y)
        return F
