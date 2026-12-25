"""Invariants of one table (V1-V16, V19-V21, V24, V25, VS1-VS3) plus those that need the records (V17, V22).
VS4, VS5 and STANDIN-084 hold for well-formed streams only (stand-in-design.md section 7) and are evaluated on request."""
from model_a import *


def check(m, wellformed=False):
    p, W, bad = m.p, m.world, []
    v = lambda ok, name, at: ok or bad.append((name, at))
    R4, S = p.R == 4, W.last_settle_ns or p.START_NS
    v(W.days_closed == S // DAY_NS - p.START_DAY, "V12", 0)
    eg = [u(r, 68, 4) for r in m.egress]
    v(len(set(eg)) == len(eg), "V17", "dup")
    want = set()
    yes = (1, 5) if R4 else (1,)
    for a in range(p.A):
        A, L, Z, Q = m.auths[a], m.ledgers[a], m.stmts[a], m.apprs[a]
        k = min(L.cycles_closed, p.C)
        cut = Z[:k]
        v(L.confirmed_holds == sum(q.hold for q in Q), "V1", a)
        v(L.posted_balance == sum(q.posted for q in Q) - sum(z.payments for z in cut) - L.cycle_payments
          + sum(z.late_fee for z in cut) + L.cycle_late_fee, "V2", a)
        prev = 0
        for c, z in enumerate(cut):
            v(z.status == 1 and z.cycle_index == c and z.previous_balance == prev
              and z.new_balance == prev + z.purchases - z.payments + z.late_fee, "V3", (a, c))
            prev = z.new_balance
            v(z.minimum_due == (min_due(p.R, z.new_balance, z.late_fee) if p.R >= 2 else 0), "V19", (a, c))
            e = A.cycle_day + 23 if A.cycle_day <= 5 else A.cycle_day - 5
            v(dom(z.closing_day) == A.cycle_day and z.closing_day < z.cut_day and z.due_day >= z.cut_day + 21
              and dom(z.due_day) == e, "V6", (a, c))
            if p.R >= 3:
                again = any(y.late_fee for y in Z[max(0, c - 6):c])
                f = min(Z[c - 1].minimum_due, p.LATE_FEE_REPEAT if again else p.LATE_FEE_FIRST) if c and z.flags & 1 else 0
                v(z.late_fee == f, "V24", (a, c))
        v(L.posted_balance == prev + L.cycle_purchases - L.cycle_payments + L.cycle_late_fee, "V4", a)
        v(all(z.raw() == bytes(64) for z in Z[k:]), "V5", a)
        v(A.window_next >= A.window_base, "INV-029", a)
        if p.R >= 3:
            again = any(y.late_fee for y in Z[max(0, k - 6):k])
            f = min(Z[k - 1].minimum_due, p.LATE_FEE_REPEAT if again else p.LATE_FEE_FIRST) if k and L.past_due == 1 else 0
            v(L.cycle_late_fee == f, "V25", a)
        for n, q in enumerate(Q):
            adv = R4 and q.response == 5 and q.legs & 4
            v((q.response != 0) == (n < A.window_base), "V7", (a, n))
            v((q.hold != 0) == (q.state == 1), "V8", (a, n))
            v(q.state != 1 or q.legs & 1 and q.hold == q.request_amount and (q.response == 1 or adv), "V8", (a, n))
            v(q.posted in (0, q.clearing_amount) and (q.state != 2 or q.posted) and (q.state > 1 or not q.posted), "V9", (a, n))
            v(q.state != 3 or q.legs & 1 and q.response not in ((0, 1, 5) if R4 else (0, 1))
              and (q.posted != 0) == bool(q.flags & 1), "V10", (a, n))
            v(not q.flags & 2 or q.state == 2 and (q.response == 1 or adv) and q.posted > q.request_amount
              and not q.flags & 1, "V11", (a, n))
            if q.response in yes:
                want.add(p.approval(a, n))
            if m.clean:
                v((q.posted != 0) == bool(q.legs & 2), "V16", (a, n))
                v(not (q.state == 0 and q.legs & 1 and q.response) or R4 and q.response == 5 and not q.legs & 4, "V16", (a, n))
        for i in range(16):
            if (A.decision_log >> 4 * i) & 15 in yes:
                v(A.window_base + i < p.N, "V17", a)
                want.add(p.approval(a, A.window_base + i))
        if m.clean:
            v(A.open_to_buy == A.credit_limit - L.posted_balance - L.confirmed_holds, "V14", a)
            v(A.decision_log == A.holds_window == 0 and A.window_base == A.window_next, "V15", a)
            v(L.payments_window == 0, "V21", a)
        nxt = tot = 0
        for r in m.accepted:
            if u(r, 20, 2) == 5 and u(r, 64, 4) == 1 + a and u(r, 68, 2) >= nxt:
                nxt, tot = u(r, 68, 2) + 1, tot + u(r, 24, 8)
        v(L.payment_next == nxt and L.payments_window + L.cycle_payments + sum(z.payments for z in cut) == tot, "V22", a)
        if not R4:
            v(A.raw()[32:] == bytes(32), "V13", a)
            continue
        s, c = A.standin_sum, A.standin_count
        v(A.network_next == A.window_next, "VS1", a)
        v(s <= p.STANDIN_DAY_SUM and c <= p.STANDIN_DAY_COUNT and s <= c * p.STANDIN_MAX_AMOUNT and c <= s, "VS2", a)
        if m.clean and W.last_settle_ns > p.START_NS and W.last_settle_ns % DAY_NS == 0:
            v(s == c == 0, "VS3", a)
        if wellformed:
            by = {}
            for q in Q:
                if q.response == 5 and q.legs & 1:
                    by.setdefault(p.OPEN_NS // DAY_NS + q.request_s // 86400, []).append(q.request_amount)
            v(all(q.flags == 0 or q.flags == 1 and q.response == 5 for q in Q), "STANDIN-084", a)
            for d, xs in by.items():
                v(len(xs) <= p.STANDIN_DAY_COUNT and max(xs) <= p.STANDIN_MAX_AMOUNT and sum(xs) <= p.STANDIN_DAY_SUM, "VS4", (a, d))
            for n in range(A.window_base):
                if Q[n].response not in (4, 15):
                    v((Q[n].response in (5, 6)) == m._late.get((a, n), False), "VS5", (a, n))
    v(want == set(eg), "V17", "set")
    return bad
