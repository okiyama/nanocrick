"""V1 to V30 of the rules (the INV lines of rules-specs.md, LIFE-027 to -033 of approval-life-specs.md) and the ranges and
codes of the slot fields, as predicates over a Model's table at a barrier.  A name is that of the violated line."""
from model_a import *


def check(m, earlier=None):
    """Names of violated lines. earlier: list of snapshots of earlier barriers."""
    bad = []
    R, A, C, N = m.R, m.A, m.C, m.N
    w = m.slot(0)
    p = w.last_settle_ns or m.START_NS
    D = m.sec(p // DAY_NS * DAY_NS)

    def need(ok, name, where=''):
        if not ok:
            bad.append('%s %s' % (name, where))

    def zero(b, *spans):
        return not any(any(b[i:j + 1]) for i, j in spans)

    def fee(due, before):
        return min(due, m.REPEAT if any(t.late_fee for t in before[-6:]) else m.FIRST)

    def marked(mark, last, limit, paid):                    # V20: a mark needs a due day before limit and a minimum
        over = last.due_day < limit
        return mark <= 1 and (not mark or over and last.minimum_due > 0) and (
            mark or not over or paid >= last.minimum_due)
    need(w.days_closed == p // DAY_NS - m.START_DAY, 'INV-012')
    need(zero(w.b, (32, 63)), 'INV-013', 'WORLD')
    ids = []
    for a in range(A):
        s, l = m.auth(a), m.ledger(a)
        ap = [m.approval(a, n) for n in range(N)]
        k = min(l.cycles_closed, C)
        st = [m.statement(a, c) for c in range(k)]
        window = m.window(l)
        need(l.confirmed_holds == sum(q.hold for q in ap), 'INV-001', a)
        need(l.posted_balance == sum(q.posted for q in ap) - sum(t.payments - t.late_fee for t in st)
             - l.cycle_payments + l.cycle_late_fee, 'INV-002', a)
        need(l.cycles_closed <= C, 'INV-003', a)
        prev = 0
        for c, t in enumerate(st):
            need(t.status == 1 and t.cycle_index == c and t.previous_balance == prev and
                 t.new_balance == prev + t.purchases - t.payments + t.late_fee, 'INV-003', (a, c))
            prev = t.new_balance
            e = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
            need(dom(t.closing_day) == s.cycle_day and t.closing_day < t.cut_day and t.due_day >= t.cut_day + 21
                 and dom(t.due_day) == e, 'INV-006', (a, c))
            if R >= 2:
                need(t.minimum_due == minimum_due(t.new_balance, t.late_fee), 'INV-030', (a, c))
                need(marked(t.flags, st[c - 1], t.closing_day, t.payments) if c else t.flags == 0, 'INV-031', (a, c))
            if R >= 3:
                need(t.late_fee == (fee(st[c - 1].minimum_due, st[:c]) if c and t.flags & 1 else 0), 'INV-036', (a, c))
        if R >= 2:
            need(marked(l.past_due, st[-1], m.START_DAY + w.days_closed, l.cycle_payments) if k else l.past_due == 0,
                 'INV-031', a)
            if k and w.last_settle_ns == (st[-1].due_day + 1) * DAY_NS:
                need(l.past_due == (l.cycle_payments < st[-1].minimum_due), 'INV-031', a)
        if R >= 3:
            need(l.cycle_late_fee == (fee(st[-1].minimum_due, st) if k and l.past_due == 1 else 0), 'INV-037', a)
        need(l.posted_balance == prev + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee, 'INV-004', a)
        need(all(not any(m.statement(a, c).b) for c in range(k, C)), 'INV-005', a)
        need(zero(s.b, (6, 7), (32, 63)), 'INV-013', a)
        need(zero(l.b, (28, 31), (40, 47), (57, 57), (60, 63)) and (R >= 3 or zero(l.b, (58, 59)))
             and (R >= 2 or zero(l.b, (28, 63))), 'INV-013', a)
        need(all(zero(t.b, (56, 63)) and (R >= 3 or zero(t.b, (42, 43))) and (R >= 2 or zero(t.b, (41, 63)))
                 for t in st), 'INV-013', a)
        need((0 if R == 1 else -65_535 * 99_999_999) <= l.posted_balance
             <= 99_999_999 * N + (C * 65_535 if R >= 3 else 0), 'WIRE-023', a)
        need(0 <= l.confirmed_holds <= N * 99_999_999, 'WIRE-023', a)
        need(s.window_next >= s.window_base, 'INV-029', a)
        if m.clean:
            need(s.open_to_buy == s.credit_limit - l.posted_balance - l.confirmed_holds, 'INV-014', a)
            need(s.decision_log == 0 and s.holds_window == 0 and s.window_base == s.window_next, 'INV-015', a)
            need(window == 0, 'INV-032', a)
        if R >= 2:
            got = m.payments.get(a, {})
            top = max(got, default=-1)
            need(l.payment_next == top + 1 and sum(got.values()) == window + l.cycle_payments
                 + sum(t.payments for t in st), 'INV-033', a)
            if R >= 3:
                need(all((l.payments_u48 >> 43 + i & 1) == (top - 1 - i >= 0 and top - 1 - i not in got)
                         for i in range(5)), 'INV-033', a)
        ids += [m.P0 + a * N + n for n in range(N) if ap[n].response == 1]
        ids += [m.P0 + a * N + s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 == 1]
        for n, q in enumerate(ap):
            at = (a, n, q.state)
            need((q.response != 0) == (n < s.window_base), 'INV-007', at)
            need(zero(q.b, (1, 1), (24, 47), (51, 51)), 'INV-013', at)
            need(q.state <= (4 if R >= 4 else 3), 'LIFE-007' if R >= 4 else 'WIRE-108', at)
            need(q.flags < (8 if R >= 4 else 4), 'LIFE-008' if R >= 4 else 'WIRE-111', at)
            need(q.legs < 4, 'WIRE-110', at)
            need((q.hold != 0) == (q.state == 1), 'INV-008', at)
            need(q.state != 1 or (q.legs & 1 and q.response == 1 and q.hold == q.request_amount), 'INV-008', at)
            need(q.posted in (0, q.clearing_amount) and not (q.state == 2 and not q.posted)
                 and not (q.state < 2 and q.posted), 'INV-009', at)
            if q.state == 3:
                need(q.legs & 1 and q.response not in (0, 1) and (q.posted != 0) == bool(q.flags & 1), 'INV-010', at)
            if q.flags & 2:
                need(q.state in ((2, 4) if R >= 4 else (2,)) and q.response == 1 and q.posted > q.request_amount
                     and not q.flags & 1, 'LIFE-027' if R >= 4 else 'INV-011', at)
            if m.clean:
                need((q.posted != 0) == bool(q.legs & 2)
                     and not (q.state == 0 and q.legs & 1 and q.response), 'INV-016', at)
            if R >= 4:
                need(q.state != 1 or D - q.settled_s < m.HOLD * 86_400, 'LIFE-029', at)
                need(bool(q.flags & 4) == (q.state == 4 and q.posted != 0), 'LIFE-030', at)
                need(q.state != 4 or (q.legs & 1 and q.response == 1 and q.hold == 0 and not q.flags & 1),
                     'LIFE-031', at)
    eg = [u(r, 68, 4) for r in m.egress]
    need(len(eg) == len(set(eg)) and set(eg) == set(ids), 'INV-017')
    now = snap(m)
    v18 = 'LIFE-028' if R >= 4 else 'INV-018'
    for old in earlier or []:
        for at, (state, settled) in old[0].items():
            s2, t2 = now[0][at]
            need(state == s2 or state == 0 or (state == 1 and s2 in ((2, 4) if R >= 4 else (2,))), v18, at)
            if R >= 4 and state == 1 and s2 == 4:
                need(t2 - settled >= m.HOLD * 86_400, 'LIFE-032', at)
            if R >= 4 and state == 1 and s2 == 1:
                need(t2 == settled, 'LIFE-033', at)
        need(all(now[1].get(i) == b for i, b in old[1].items()), v18, 'statement')
        need(R < 2 or all(now[2][a][0] != c or now[2][a][1] or not due for a, (c, due) in old[2].items()), 'INV-034')
    return bad


def snap(m):
    return ({(a, n): (m.approval(a, n).state, m.approval(a, n).settled_s) for a in range(m.A) for n in range(m.N)},
            {(a, c): bytes(m.statement(a, c).b) for a in range(m.A) for c in range(m.C) if m.statement(a, c).status},
            {a: (m.ledger(a).cycles_closed, m.ledger(a).past_due) for a in range(m.A)})
