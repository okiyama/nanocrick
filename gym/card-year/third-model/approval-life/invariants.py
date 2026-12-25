"""The INV lines of rules-specs.md and LIFE-032 to -038, -100 to -115 as predicates over a Model's table at a barrier."""
from model_a import *


def check(m, earlier=None):
    """Names of violated lines. earlier: list of (snapshot, cycles) of earlier barriers."""
    bad = []
    R, A, C, N = m.R, m.A, m.C, m.N
    w = m.slot(0)
    p = w.last_settle_ns or m.START_NS
    D = m.sec(p // DAY_NS * DAY_NS)

    def need(ok, name, where=''):
        if not ok:
            bad.append('%s %s' % (name, where))
    need(w.days_closed == p // DAY_NS - m.START_DAY, 'INV-012')
    ids = []
    for a in range(A):
        s, l = m.auth(a), m.ledger(a)
        ap = [m.approval(a, n) for n in range(N)]
        k = min(l.cycles_closed, C)
        st = [m.statement(a, c) for c in range(k)]
        need(l.confirmed_holds == sum(q.hold for q in ap), 'INV-001', a)
        need(l.posted_balance == sum(q.posted for q in ap) - sum(t.payments - t.late_fee for t in st)
             - l.cycle_payments + l.cycle_late_fee, 'INV-002', a)
        prev = 0
        for c, t in enumerate(st):
            need(t.status == 1 and t.cycle_index == c and t.previous_balance == prev and
                 t.new_balance == prev + t.purchases - t.payments + t.late_fee, 'INV-003', (a, c))
            prev = t.new_balance
            need(R < 2 or t.minimum_due == minimum_due(t.new_balance, t.late_fee), 'INV-030', (a, c))
        need(l.posted_balance == prev + l.cycle_purchases - l.cycle_payments + l.cycle_late_fee, 'INV-004', a)
        need(all(not any(m.statement(a, c).b) for c in range(k, C)), 'INV-005', a)
        hi = 99_999_999 * N * (32 if R == 5 else 1) + (C * 65_535 if R >= 3 else 0)
        need(-65_535 * 99_999_999 <= l.posted_balance <= hi, 'LIFE-037', a)
        need(0 <= l.confirmed_holds <= N * 99_999_999, 'WIRE-023', a)
        if m.clean:
            need(s.open_to_buy == s.credit_limit - l.posted_balance - l.confirmed_holds, 'INV-014', a)
            need(s.decision_log == 0 and s.holds_window == 0 and s.window_base == s.window_next, 'INV-015', a)
            need(l.payments_window == 0, 'INV-032', a)
        need(sum(x for _, x in m.payments.get(a, [])) == l.payments_window + l.cycle_payments
             + sum(t.payments for t in st), 'INV-033', a)
        ids += [m.P0 + a * N + n for n in range(N) if ap[n].response == 1]
        ids += [m.P0 + a * N + s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 == 1]
        for n, q in enumerate(ap):
            at = (a, n, q.state)
            need((q.response != 0) == (n < s.window_base), 'INV-007', at)
            need(not any([q.b[1], *q.b[32:48], q.b[51]]), 'LIFE-115', at)
            need(R == 5 or not any(q.b[24:32]), 'LIFE-032', at)
            need(q.state <= {4: 4, 5: 5}.get(R, 3), 'LIFE-033', at)
            need(q.flags < (8 if R >= 4 else 4), 'LIFE-034', at)
            need(q.legs < (32 if R == 5 else 4), 'LIFE-035', at)
            stands = max(0, q.request_amount - q.reversed_amount)
            if q.state == 3:
                need(q.legs & 1 and q.response not in (0, 1) and (q.posted != 0) == bool(q.flags & 1), 'INV-010', at)
            if R >= 4:
                if q.state == 1:
                    need(D - q.settled_s < m.HOLD * 86_400, 'LIFE-100', at)
                if q.state in (4, 5):
                    need(q.legs & 1 and q.response == 1 and q.hold == 0 and not q.flags & 1, 'LIFE-104', at)
            if R <= 4:
                need((q.hold != 0) == (q.state == 1), 'INV-008', at)
                need(q.state != 1 or (q.legs & 1 and q.response == 1 and q.hold == q.request_amount), 'INV-008', at)
                need(q.posted in (0, q.clearing_amount) and not (q.state == 2 and not q.posted)
                     and not (q.state < 2 and q.posted), 'INV-009', at)
                if m.clean:
                    need((q.posted != 0) == bool(q.legs & 2), 'INV-016', at)
            if m.clean:
                need(not (q.state == 0 and q.legs & 1 and q.response), 'INV-016', at)
            if R == 4:
                need(bool(q.flags & 4) == (q.state == 4 and q.posted != 0), 'LIFE-103', at)
                if q.flags & 2:
                    need(q.state in (2, 4) and q.response == 1 and q.posted > q.request_amount and not q.flags & 1,
                         'LIFE-105', at)
            if R == 5:
                need((q.hold != 0) == (q.state == 1), 'LIFE-106', at)
                if q.state == 1:
                    need(q.legs & 1 and q.response == 1 and q.flags == 0
                         and q.hold + q.posted <= q.request_amount, 'LIFE-106', at)
                    if m.clean:
                        need(not q.legs & 4 and q.hold == q.request_amount - q.reversed_amount - q.posted,
                             'LIFE-107', at)
                need(q.posted <= q.clearing_amount and not (q.state == 0 and q.posted)
                     and not (q.state == 2 and not q.posted), 'LIFE-108', at)
                if m.clean:
                    need(q.posted == q.clearing_amount, 'LIFE-109', at)
                c = bin(q.parts).count('1')
                b1, b2, b3, b4 = (bool(q.legs & x) for x in (2, 4, 8, 16))
                need(c <= q.clearing_amount <= c * 99_999_999 and b1 == (c > 0) and (not b2 or b1)
                     and (not b3 or (b2 and c >= 2)) and b4 == (q.reversed_amount != 0), 'LIFE-110', at)
                if q.flags & 2:
                    need(q.state in (2, 4, 5) and q.response == 1 and not q.flags & 1 and q.posted > stands,
                         'LIFE-111', at)
                if m.clean and q.state in (2, 4, 5) and not q.flags & 1 and q.posted > stands:
                    need(q.flags & 2, 'LIFE-112', at)
                if q.flags & 4:
                    need(q.state in (2, 4, 5) and q.posted, 'LIFE-113', at)
                if q.state == 5:
                    need(q.reversed_amount >= q.request_amount and q.flags == (6 if q.posted else 0), 'LIFE-114', at)
    eg = [u(r, 68, 4) for r in m.egress]
    need(len(eg) == len(set(eg)) and set(eg) == set(ids), 'INV-017')
    now = snap(m)
    for old in earlier or []:
        for at, (state, settled) in old[0].items():
            s2, t2 = now[0][at]
            need(state == s2 or state == 0 or (state == 1 and s2 in {4: (2, 4), 5: (2, 4, 5)}.get(R, (2,))),
                 'LIFE-102', at)
            if R >= 4 and state == 1 and s2 == 4:
                need(t2 - settled >= m.HOLD * 86_400, 'LIFE-101', at)
            if R >= 4 and state == 1 and s2 == 1:
                need(t2 == settled, 'LIFE-119', at)
        need(all(now[1].get(i) == b for i, b in old[1].items()), 'LIFE-102 statement')
    return bad


def snap(m):
    return ({(a, n): (m.approval(a, n).state, m.approval(a, n).settled_s) for a in range(m.A) for n in range(m.N)},
            {(a, c): bytes(m.statement(a, c).b) for a in range(m.A) for c in range(m.C) if m.statement(a, c).status})
