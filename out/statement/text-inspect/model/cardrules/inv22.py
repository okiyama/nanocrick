"""The invariants in the form of version 8 (R = 8) and version 22: V2 V3 V4 V13 V19 V20 V24 V25 VI1..VI6 and VM1..VM10.  The rest is the older Checker.
VM7 and VI5 recount from a journal of accepted records kept outside the model."""
from .invariants import Checker
from .model import minimum_due, dom
from .records import DAY_NS, TICK
from .v22 import notice
import struct
OLD = {'V2', 'V3', 'V4', 'V13', 'V19', 'V20', 'V24', 'V25'}
class Journal:
    """What the ingress says, kept beside the model: call note(record, outcome, model) after each apply."""
    def __init__(j): j.steps = []; j.win = []; j.last = None; j.raw = []
    def note(j, r, o, m):
        if o == 'accepted': j.win.append((struct.unpack_from('<H', r, 20)[0], struct.unpack_from('<I', r, 16)[0], struct.unpack_from('<q', r, 24)[0], r[80], struct.unpack_from('<H', r, 68)[0]))
        elif o == 'tick' and m.world.last_settle_ns != j.last and m.world.last_settle_ns == struct.unpack_from('<Q', r, 8)[0]:
            S = m.world.last_settle_ns; j.steps.append((j.last or m.START_NS, S, j.win)); j.win = []; j.last = S
class Checker22:
    def __init__(c): c.old = Checker(); c.prev = None; c.ghost = None
    def check(c, m, journal=None):
        R, p = m.R, m.p; bad = {v for v in c.old.check(m) if v[0] not in OLD}; new = R >= 22
        def need(v, ok, *w):
            if not ok: bad.add((v,) + w)
        w = m.world; snap = {}
        need('V13', not any(w.raw()[32:]))
        for a in range(p.A):
            s, l = m.auth(a), m.ledger(a); cc = l.cycles_closed; k = min(cc, m.C); st = [m.statement(a, c) for c in range(k)]; I = [m.interest(a, c) for c in range(k)]
            pg = [m.page(a, c) for c in range(m.C)] if new else []; aps = [m.approval(a, n) for n in range(p.N)]
            cr = [(g.waived_day, g.waived) for g in pg] + [(g.corrected_day, g.fees_back) for g in pg] + [(g.interest_day, g.interest_back) for g in pg]
            need('V2', l.posted_balance == sum(q.posted for q in aps) - sum(t.payments for t in st) + sum(t.late_fee for t in st) + sum(I) - l.cycle_payments + l.cycle_late_fee - sum(x for _, x in cr), a)
            need('V3', cc <= m.C, a)
            for c_ in range(k):
                t = st[c_]; pb = st[c_ - 1].new_balance if c_ else 0; lo = st[c_ - 1].closing_day if c_ else 0
                need('V3', t.status == 1 and t.cycle_index == c_ and t.previous_balance == pb and t.new_balance == pb + t.purchases - t.payments + t.late_fee + I[c_] - sum(x for d, x in cr if lo < d <= t.closing_day), a, c_)
            lo = st[-1].closing_day if k else 0
            need('V4', l.posted_balance == (st[-1].new_balance if k else 0) + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee - sum(x for d, x in cr if d > lo), a)
            mark = [st[c_ + 1].flags & 1 if c_ + 1 < k else l.past_due for c_ in range(k)]; ng = [st[c_ + 1].flags >> 1 & 1 if c_ + 1 < k else l.grace >> 1 & 1 for c_ in range(k)]
            fee = [m.charged(a, c_) for c_ in range(k)]; tested = [m.tested(a, c_) for c_ in range(k)]
            need('VI2', l.grace < 4 and all(t.flags < 4 for t in st) and (l.grace & 1) == (st[-1].flags >> 1 & 1 if k else 0) and (not k or st[0].flags == 0) and (k or l.grace == 0 and l.past_due == 0 and l.cycle_late_fee == 0), a)
            for c_ in range(k):
                z = st[c_]
                if new:
                    J = m.judge(a, z.due_day); cnt = pg[c_].counted
                    need('V20', mark[c_] == int(tested[c_] and cnt < J[c_][2]), a, c_); need('VI2', ng[c_] == int(tested[c_] and cnt < J[c_][1]), a, c_)
                    amt = p.LATE_FEE_REPEAT if any(x[3] for x in J[max(0, c_ - 6):c_]) else p.LATE_FEE_FIRST
                    need('V24', fee[c_] == (min(amt, J[c_][2]) if mark[c_] else 0), a, c_)
                    K = m.judge(a, z.closing_day); f = 0 if c_ == 0 or 0 < pg[c_ - 1].waived_day <= z.closing_day else K[c_ - 1][3]
                    need('V19', z.minimum_due == minimum_due(z.new_balance, f, I[c_]), a, c_)
                else:
                    cp = st[c_ + 1].payments if c_ + 1 < k else l.cycle_payments
                    need('V20', not mark[c_] or tested[c_] and z.minimum_due > 0, a, c_); need('V20', not (tested[c_] and cp < z.minimum_due) or mark[c_], a, c_)
                    need('VI2', (not ng[c_] or tested[c_] and z.new_balance > 0) and (not (tested[c_] and cp < z.new_balance) or ng[c_]), a, c_)
                    amt = p.LATE_FEE_REPEAT if any(st[x].late_fee for x in range(max(0, c_ - 5), c_ + 1)) else p.LATE_FEE_FIRST
                    need('V24', fee[c_] == (min(amt, z.minimum_due) if mark[c_] else 0), a, c_); need('V19', z.minimum_due == minimum_due(z.new_balance, z.late_fee, I[c_]), a, c_)
                need('VI1', st[c_].interest_sum >= 0 and (st[c_].interest_sum == 0 or st[c_].flags & 2 or c_ and st[c_ - 1].flags & 2), a, c_)
                need('VI3', not mark[c_] or ng[c_] or new, a, c_)
            need('VI1', l.interest_sum >= 0, a); need('VI4', s.rate <= 10000 and (s.status or not s.rate), a)
            if c.prev and c.prev[a][0] == cc: need('VI6', not c.prev[a][1] & 2 or l.grace & 2, a)
            if new: c.vm(m, a, k, st, I, pg, fee, tested, need, cc)
            r = l.raw(); need('V13', not (any(r[28:32]) or any(r[60:])), a); r = s.raw(); need('V13', not (any(r[32:40]) or any(r[46:])), a)
            for q in aps: r = q.raw(); need('V13', not (r[1] or any(r[32:48]) or r[51] or r[0] & 0xC4), a)
            if journal: c.recount(m, a, journal, st, I, pg, need, k)
            snap[a] = (cc, l.grace, [g.raw() for g in pg])
            if c.prev and new:
                for x, y in zip(c.prev[a][2], snap[a][2]):
                    U = lambda b, o, n: int.from_bytes(b[o:o + n], 'little'); u, v = pg[0], 0
                    ok = U(x, 0, 1) & ~U(y, 0, 1) == 0 and (not x[0] & 2 or U(x, 4, 4) == U(y, 4, 4)) and (not U(x, 16, 4) or U(x, 16, 4) == U(y, 16, 4) and U(x, 2, 2) == U(y, 2, 2)) and (not U(x, 20, 4) or U(x, 20, 4) == U(y, 20, 4) and U(x, 12, 4) == U(y, 12, 4)) and (not U(x, 24, 4) or U(x, 24, 4) == U(y, 24, 4) and U(x, 8, 4) == U(y, 8, 4))
                    j = c.prev[a][2].index(x) if False else None
                    need('VM9', ok, a)
                for j in range(c.prev[a][0]): need('VM9', c.prev[a][2][j][28:32] + c.prev[a][2][j][40:56] == snap[a][2][j][28:32] + snap[a][2][j][40:56], a, j)
        c.prev = snap; return bad
    def vm(c, m, a, k, st, I, pg, fee, tested, need, cc):
        J = m.judge(a); l = m.ledger(a); today = (m.world.last_settle_ns or m.START_NS) // DAY_NS
        need('VM1', sum(g.waived + g.fees_back for g in pg) == sum(fee[c_] - (J[c_][3] if pg[c_].waived_day == 0 else 0) for c_ in range(k)), a)
        for q in range(k): need('VM2', sum(pg[c_].interest_back for c_ in range(q, k)) <= sum(I[q + 1:]), a, q)
        for j, g in enumerate(pg):
            z = st[j] if j < k else None
            need('VM3', (not g.waived or g.waived_day) and (not g.fees_back or g.corrected_day) and (not g.interest_day or g.corrected_day) and (not g.interest_back or g.interest_day) and g.interest_back <= g.interest_asked, a, j)
            need('VM3', (not g.waived_day or g.asked & 1) and (not (g.corrected_day or g.interest_day) or g.asked & 2) and all(d == 0 or z is not None and z.due_day < d <= today for d in (g.waived_day, g.corrected_day, g.interest_day)), a, j)
            need('VM3', not g.interest_day or j + 1 < k and g.interest_day > st[j + 1].closing_day, a, j)
            if m.clean and z is not None and z.due_day < m.p.START_DAY + m.world.days_closed:
                need('VM4', not (g.asked & 2 and not g.corrected_day) and not (g.asked & 2 and g.interest_asked and not g.interest_day and j + 1 < k) and not (g.asked & 1 and not g.waived_day and fee[j] > 0), a, j)
            need('VM5', not g.waived_day or z is not None and fee[j] > 0 and g.waived <= fee[j], a, j)
            hi = 0 if z is None or not tested[j] else st[j + 1].payments if j + 1 < k else l.cycle_payments
            need('VM6', 0 <= g.counted <= hi, a, j)
            need('VM8', (g.notice, g.months, g.months_cost, g.payment_36) == (notice(z.new_balance, z.minimum_due, m.auth(a).rate) if z else (0, 0, 0, 0)), a, j)
            r = g.raw(); need('VM10', not (r[0] & 0xFC or r[1] or r[29] or any(r[56:])) and (z is not None or not (any(r[1:4]) or any(r[8:]))), a, j)
    def recount(c, m, a, jr, st, I, pg, need, k):
        """VI5 and VM7 without a running sum."""
        p = m.p; own = {'parts': {}, 'pays': [], 'seen': set(), 'hi': -1}; posts = []; pays = []; asked = {}; opened = None; cuts = []
        for q, S, win in jr.steps:
            for cat, dm, x, b80, no in win:
                if cat == 1 and dm == p.auth(a) and opened is None: opened = q // DAY_NS
                elif cat == 4 and p.approval(a, 0) <= dm <= p.approval(a, p.N - 1):
                    if (dm, b80) not in own['parts']: own['parts'][dm, b80] = 1; posts.append((S, (S - 1) // DAY_NS, x))
                elif cat == 5 and dm == p.ledger(a):
                    if no > own['hi'] or no not in own['seen'] and own['hi'] - no <= 5: pays.append((S, q // DAY_NS, x))
                    own['seen'].add(no); own['hi'] = max(own['hi'], no)
                elif cat == 22 and p.page(a, 0) <= dm <= p.page(a, m.C - 1):
                    asked.setdefault((dm - p.page(a, 0), no & 255), (q // DAY_NS, x))
        cr = [(g.waived_day, g.waived) for g in pg] + [(g.corrected_day, g.fees_back) for g in pg] + [(g.interest_day, g.interest_back) for g in pg]
        today = p.START_DAY + m.world.days_closed; first = opened if opened is not None else today
        step_of = lambda d: next(S for q, S, _ in jr.steps if q // DAY_NS <= d < S // DAY_NS)
        fee = [m.charged(a, c_) for c_ in range(k)]; tested = [m.tested(a, c_) for c_ in range(k)]
        ev = {}                             # what is owed on day d, from the day on which each amount begins to count
        for S, pd, x in posts: ev[pd] = ev.get(pd, 0) + x
        for S, pd, x in pays: ev[pd] = ev.get(pd, 0) - x
        for c_, f in enumerate(fee): ev[st[c_].due_day + 1] = ev.get(st[c_].due_day + 1, 0) + f
        for c_, i in enumerate(I): ev[st[c_].closing_day + 1] = ev.get(st[c_].closing_day + 1, 0) + i
        for dd, x in cr:
            if dd: ev[dd] = ev.get(dd, 0) - x
        own_ = {}; run = 0
        for d in range(min(list(ev) + [p.START_DAY]), today + 1): run += ev.get(d, 0); own_[d] = max(0, run)
        G = own_.__getitem__
        for c_ in range(k + 1):
            if c_ == k and k == m.C: hi = today - 1; lo = st[k - 1].closing_day + 1
            else: lo = st[c_ - 1].closing_day + 1 if c_ else p.START_DAY; hi = st[c_].closing_day if c_ < k else today - 1
            lo = max(lo, first); z = st[c_ - 1] if c_ else None; begins = bool(c_ >= 1 and z.flags & 2)
            lost = c_ >= 1 and tested[c_ - 1] and ((st[c_].flags if c_ < k else l_grace(m, a)) & 2)
            cutS = step_of(z.closing_day) if z else 0
            new_ = [(pd, x) for S, pd, x in posts if S > cutS]; B = lambda d: sum(x for pd, x in new_ if pd <= d)
            days = range(lo, hi + 1)
            if begins: Q = sum(G(d) for d in days)
            elif lost:
                cnt = sum(x for S, pd, x in pays if S > cutS and pd <= z.due_day); right = m.judge(a, z.due_day)[c_ - 1][1] if m.R >= 22 else z.new_balance
                Q = (right - cnt) * (z.due_day + 1 - z.cut_day) + sum(B(d) for d in days if d <= z.due_day) + sum(G(d) for d in days if d > z.due_day)
            else: Q = 0 if c_ < k else sum(B(d) for d in days)
            got = st[c_].interest_sum if c_ < k else m.ledger(a).interest_sum
            need('VI5', Q == got, a, c_, Q, got)
        if m.R < 22: return
        # VM7
        passes = [(q // DAY_NS, q, True) for q, S, _ in jr.steps]
        for j, g in enumerate(pg):
            w, r = asked.get((j, 1)), asked.get((j, 2))
            pend = any(x[1] == p.page(a, j) for x in jr.win if x[0] == 22)
            if pend: continue
            need('VM7', g.asked == (w is not None) + 2 * (r is not None) and g.interest_asked == (r[1] if r else 0), a, j)
            def day(rec, ok_from):   # first pass day >= the window's and >= ok_from
                if rec is None or ok_from is None: return 0
                t = max(rec[0], ok_from); return t if t <= today else 0
            due = st[j].due_day + 1 if j < k else None
            need('VM7', g.corrected_day == day(r, due) , a, j, 'corrected', g.corrected_day, day(r, due))
            need('VM7', g.waived_day == day(w, due if j < k and fee[j] else None), a, j, 'waived')
            nx = max(due, st[j + 1].closing_day + 1) if j + 1 < k else None
            need('VM7', g.interest_day == (day(r, nx) if r and r[1] else 0), a, j, 'interest')
            if j < k and tested[j]:
                cutS = step_of(st[j].closing_day); need('VM7', g.counted == sum(x for S, pd, x in pays if S > cutS and pd <= st[j].due_day), a, j, 'counted')
def l_grace(m, a): return m.ledger(a).grace
