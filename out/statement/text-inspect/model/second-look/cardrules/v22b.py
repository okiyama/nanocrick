"""Version 22 at 0e396988, written from statement-specs.md alone (the judgement, the sums set right, PAGE-024 to 044, 050 to 067, 130 to 140), before the
author's changed models were opened.  What did not change (estimates, version 8's days) is taken from v22.py."""
from .v22 import Model22, notice
from .model import minimum_due, dom, year, MAX_AMOUNT
from .records import DAY_NS
from collections import namedtuple
AMT = (1 << 31) - 1
Row = namedtuple('Row', 'p b need hold lost i q b0 m0')
MUT = set()                                                              # wrong programs of design section 11, for silent.py alone
class Model22b(Model22):
    before = None                                                        # account -> payments credited by this step
    def _credit_in(m, a, j, reason, x, right=0, entered=0):              # PAGE-024, 025
        g = m.page(a, j)
        if reason == 1: g.asked |= 1 << 31
        elif g.asked & AMT == 0: g.asked |= x; g.right_day = right; g.entered_day = entered
    def wrong(m, sum_, a): return sum_ * m.auth(a).rate // 3_650_000
    def judgement(m, a, less=0, places=None, step=None):
        """The rows of the cut statements. less: payments of this step taken out of q. places: the corrected ones. step(c, rows): called after row c."""
        l = m.ledger(a); n = l.cycles_closed; st = [m.statement(a, c) for c in range(n)]; pg = [m.page(a, c) for c in range(n)]
        if places is None: places = [j for j in range(n) if pg[j].corrected_day]
        moved = [(pg[j].asked & AMT, pg[j].right_day, pg[j].entered_day) for j in places]; rows = []; w = 0
        for c in range(n):
            z = st[c]; due, close = z.due_day, z.closing_day
            end = st[c + 1].closing_day if c + 1 < n else 1 << 40
            p = pg[c].counted + sum(x * ((close < r <= due) - (close < e <= due)) for x, r, e in moved)                                  # 1
            q = (st[c + 1].payments if c + 1 < n else l.cycle_payments - less) + sum(x * ((close < r <= end) - (close < e <= end)) for x, r, e in moved)
            i = m.wrong(pg[c - 1].day_sum, a) if c else 0                                                                                # 2
            w += z.purchases - z.payments + i                                                                                            # 3
            wc = w - sum(x for x, r, e in moved if r <= close < e)
            stands = lambda k, x: 0 if 0 < pg[k].waived_day <= x else rows[k].hold
            bal = lambda x: wc + sum(stands(k, x) for k in range(c))
            need = lambda b, x: minimum_due(b, stands(c - 1, x) if c else 0, i)                                                          # 4
            b, b0 = bal(due), bal(close); mc, m0 = need(b, due), need(b0, close)
            met = pg[c].months >> 15 or p >= mc or m0 < z.minimum_due and q >= mc                                                        # 5
            fixed = c in places
            if 'met whatever' in MUT and fixed or 'late for itself' in MUT and fixed and q >= mc or 'no less asked' in MUT and q >= mc and not fixed: met = True
            hold = 0 if met else min(m.charged(a, c), mc, m.p.LATE_FEE_REPEAT if any(r.hold for r in rows[max(0, c - 6):]) else m.p.LATE_FEE_FIRST)   # 6
            bit = (st[c + 1].flags if c + 1 < n else l.grace) & 2
            lost = bool(bit and p < b and not (b0 < z.new_balance and q >= b))                                                           # 7
            rows.append(Row(p, b, mc, hold, lost, i, q, b0, m0))
            if step: step(c, rows)
        return rows
    def judge(m, a, q=None, upto=None): return [(0, r.b, r.need, r.hold) for r in m.judgement(a)]
    def _pass(m, a, t, less=0):
        l = m.ledger(a); n = l.cycles_closed
        if not n: return
        st = [m.statement(a, c) for c in range(n)]; pg = [m.page(a, c) for c in range(n)]
        due = [j for j in range(n) if pg[j].asked & AMT and not pg[j].corrected_day and st[j].due_day < t and pg[j].entered_day <= t]     # 032
        again = [j for j in range(n) if pg[j].corrected_day > st[-1].closing_day] if less else []                                        # 135
        def waivers():
            for j in range(n):                                                                                                           # 041 to 044
                if pg[j].asked >> 31 and not pg[j].waived_day and m.charged(a, j) > 0:
                    x = m.judgement(a)[j].hold; pg[j].waived = x; pg[j].waived_day = t; l.posted_balance -= x
        if 'waiver first' in MUT: waivers()
        if due or again:
            have = [j for j in range(n) if pg[j].corrected_day]; old = m.judgement(a, less if again else 0, have)
            for j in due: pg[j].corrected_day = t
            new_moved = [(pg[j].asked & AMT, pg[j].right_day, pg[j].entered_day) for j in due]
            def right(c, rows):                                                                                                           # the sums set right
                r = rows[c]; first = st[c].closing_day + 1; last = min(t - 1, st[c + 1].closing_day if c + 1 < n else t - 1)
                def excess(d):
                    return sum(x for x, rd, ed in new_moved if rd <= d < ed) + sum(old[k].hold - rows[k].hold for k in range(c + 1) if st[k].due_day < d and not 0 < pg[k].waived_day <= d) + sum(old[k].i - rows[k].i for k in range(c + 1) if st[k].closing_day < d)
                E = {d: excess(d) for d in range(first, last + 1)}; lc = pg[c].late_sum - sum(v for d, v in E.items() if d > st[c].due_day)
                pg[c].late_sum = max(0, lc); was = pg[c].day_sum if c + 1 < n else l.interest_sum
                if c and rows[c - 1].lost: s = max(0, was - sum(E.values()))
                elif r.lost: s = max(0, min(was, lc + (r.b - r.p) * (st[c].due_day + 1 - st[c].cut_day)))
                else: s = 0 if c + 1 < n else pg[c].day_sum
                if c + 1 < n: pg[c].day_sum = s
                else: l.interest_sum = s
            new = m.judgement(a, 0, None, right); g = pg[min(due or again)]
            fees = sum(old[c].hold - new[c].hold for c in range(n) if not pg[c].waived_day); ints = sum(old[c].i - new[c].i for c in range(n))   # 034, 036
            if fees < 0 or ints < 0 or any(o.hold < x.hold or o.i < x.i for o, x in zip(old, new)): m.negative = getattr(m, 'negative', 0) + 1
            room = 2 ** 32 - 1 - g.interest_back; ints = min(ints, room); g.fees_back += fees; g.interest_back += ints; l.posted_balance -= fees + ints
            for c in range(n):
                if m.charged(a, c) and not new[c].hold: pg[c].months |= 1 << 15                                                           # 136
            l.grace = 2 * new[-1].lost + (new[-2].lost if n > 1 else 0)                                                                   # 059
        waivers()
    def _days8(m, p, S):
        if m.R < 22: return super()._days8(p, S)
        A = m.p.A; w = m.world
        for a in range(A): m._pass(a, p // DAY_NS, m.credited.get(a, 0))
        for d in range(p // DAY_NS, S // DAY_NS):
            for a in range(A):
                s, l = m.auth(a), m.ledger(a); u = 0 if S == (d + 1) * DAY_NS else m.fresh.get(a, 0); n = l.cycles_closed
                if not s.status: continue
                whole, buys = max(0, l.posted_balance - u), max(0, l.cycle_purchases - u); m.below = getattr(m, 'below', False) or l.posted_balance < u; l.interest_sum += whole if l.grace else buys
                if n: g = m.page(a, n - 1); g.day_sum += buys; g.late_sum += buys if d <= m.statement(a, n - 1).due_day else whole       # 033, 132
            for a in range(A): m._due8(a, d, True)
            for a in range(A): m._close8(a, d, S // DAY_NS, True)
            for a in range(A): m._pass(a, d + 1)
        for a in range(A): s, l = m.auth(a), m.ledger(a); s.open_to_buy = s.credit_limit - l.posted_balance - l.confirmed_holds
        w.days_closed += S // DAY_NS - p // DAY_NS; w.last_settle_ns = S; w.windows_settled += 1; m.clean = True
    def _due8(m, a, d, new):
        if not new: return super()._due8(a, d, new)
        l = m.ledger(a); v = l.cycles_closed
        if v < 1 or m.statement(a, v - 1).due_day != d: return
        z = m.statement(a, v - 1); m.page(a, v - 1).counted = l.cycle_payments; J = m.judgement(a); r = J[-1]                              # 050 to 058
        if r.p < r.need:
            l.past_due = 1; f = min(r.need, m.p.LATE_FEE_REPEAT if any(x.hold for x in J[max(0, v - 7):v - 1]) else m.p.LATE_FEE_FIRST); l.cycle_late_fee = f; l.posted_balance += f
        if r.p < r.b:
            if not l.grace & 1: l.interest_sum += (r.b - r.p) * (z.due_day + 1 - z.cut_day)
            l.grace |= 2
    def _close8(m, a, d, cut, new):
        if not new: return super()._close8(a, d, cut, new)
        s, l = m.auth(a), m.ledger(a); c = l.cycles_closed
        if not (s.status == 1 and s.cycle_day == dom(d) and c < m.C): return
        f = 0 if c == 0 or m.page(a, c - 1).waived_day else m.judgement(a)[c - 1].hold                                                    # 060
        q = l.interest_sum if l.grace else 0; i = q * s.rate // 3_650_000; l.posted_balance += i; g = l.grace
        m._close(a, d, cut); t = m.statement(a, c); t.interest_sum = q; t.flags |= g & 2; t.minimum_due = minimum_due(t.new_balance, f, i)
        l.interest_sum = 0; l.grace = g >> 1 & 1
        if c: m.page(a, c - 1).day_sum = q                                                                                                # 133
        x = m.page(a, c); k, mo, cost, p36 = notice(t.new_balance, t.minimum_due, s.rate); x.months |= 1201 if k == 4 else mo; x.months_cost = cost; x.payment_36 = p36
    def notice_of(m, a, c):                                                                                                               # 013
        g = m.page(a, c); k = g.months & 0x7FFF; return 4 if k == 1201 else (1 if g.payment_36 else 2) if k else 3 if g.payment_36 else 0
    def counts_as(m, a, c):
        r = m.judgement(a)[c]; g = m.page(a, c)
        if not m.tested(a, c): return 'not tested'
        met = g.months >> 15 or r.p >= r.need or r.m0 < m.statement(a, c).minimum_due and r.q >= r.need
        return ('corrected' if g.corrected_day else 'met') if met else 'missed'
    def figures(m, a, c):
        t = m.statement(a, c); lo = m.statement(a, c - 1).cut_day if c else 0; lc = m.statement(a, c - 1).closing_day if c else 0; F = {}; buys = []
        for n in range(m.p.N):
            q = m.approval(a, n); at = q.settled_s * 10 ** 9 + m.OPEN_NS
            if q.posted and q.state != 1 and lo * DAY_NS < at <= t.cut_day * DAY_NS: buys.append(((q.request_s * 10 ** 9 + m.OPEN_NS) // DAY_NS, q.merchant, q.mcc, q.posted))   # 086
        F['buys'] = sorted(buys); F['other parts'] = t.purchases - sum(b[3] for b in buys); cr = []; n = m.ledger(a).cycles_closed
        for j in range(n):
            g = m.page(a, j)
            for kind, x, day in (('late fee waived', g.waived, g.waived_day), ('late fees given back', g.fees_back, g.corrected_day), ('interest given back', g.interest_back, g.corrected_day)):
                if x and lc < day <= t.closing_day: cr.append((day, kind, j, x))
        F['credits'] = sorted(cr); g = m.page(a, c); k = g.months & 0x7FFF; F['notice'] = m.notice_of(a, c)
        if F['notice'] in (1, 2): F['time'] = f'{k} months' if k < 24 else f'{(k + 6) // 12} years'; F['cost'] = g.months_cost
        if F['notice'] in (1, 3): F['36'] = g.payment_36; F['saving'] = max(0, g.months_cost - 36 * g.payment_36) if F['notice'] == 1 else None
        F['in time'] = [(j, m.page(a, j).asked & AMT, m.page(a, j).right_day) for j in range(c) if m.page(a, j).corrected_day and lc < m.page(a, j).corrected_day <= t.closing_day]
        F['adds up'] = t.previous_balance + sum(b[3] for b in buys) + F['other parts'] - t.payments - sum(x[3] for x in cr) + t.late_fee + m.interest(a, c) == t.new_balance
        F['fees this year'] = m.year_to_date(a, c); y = year(t.closing_day); F['interest this year'] = sum(m.interest(a, j) for j in range(c + 1) if year(m.statement(a, j).closing_day) == y)
        return F
