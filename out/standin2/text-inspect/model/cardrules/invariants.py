"""V1 to V25 of rules-design 7 and V26 to V30 of approval-life-design 6, evaluated on a table."""
from .records import DAY_NS
from .model import dom, minimum_due
import struct

class Checker:
    """Call `check(model)` at every accepted CHECKPOINT; returns the names of violated invariants."""
    def __init__(c): c.prev = []; c.limits = []
    def check(c, m):
        R, p, C, bad, count = m.R, m.p, m.C, set(), 0
        w = m.world
        T = R >= 17; good = lambda q: q.response == 1 or (T and q.response == 12) or (R >= 6 and q.response == 6 and q.legs & 4)
        def need(v, ok, *what):
            nonlocal count; count += 1
            if not ok: bad.add((v,) + what)
        pd = w.last_settle_ns or m.START_NS
        need('V12', w.days_closed == pd // DAY_NS - p.START_DAY)
        need('V13', not any(w.raw()[36 if T else 32:]))
        eg = []
        ids = [struct.unpack_from('<I', e, 68)[0] for e in m.egress]
        for a in range(p.A):
            s, l = m.auth(a), m.ledger(a); aps = [m.approval(a, n) for n in range(p.N)]
            cc = l.cycles_closed; k = min(cc, C); st = [m.statement(a, j) for j in range(C)]
            pay = lambda t: t.payments if R >= 2 else 0
            fee = lambda t: t.late_fee if R >= 3 else 0
            cp = l.cycle_payments if R >= 2 else 0; cf = l.cycle_late_fee if R >= 3 else 0
            need('V1', l.confirmed_holds == sum(q.hold for q in aps), a)
            need('V2', l.posted_balance == sum(q.posted for q in aps) - cp + cf - sum(map(pay, st[:k])) + sum(map(fee, st[:k])), a)
            need('V3', cc <= C, a)
            for j in range(k):
                t = st[j]; pb = st[j - 1].new_balance if j else 0
                need('V3', t.status == 1 and t.cycle_index == j and t.previous_balance == pb and t.new_balance == pb + t.purchases - pay(t) + fee(t), a, j)
            need('V4', l.posted_balance == (st[k - 1].new_balance if k else 0) + l.cycle_purchases - cp + cf, a)
            for j in range(cc, C): need('V5', not any(st[j].raw()), a, j)
            e = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
            for t in st[:k]: need('V6', dom(t.closing_day) == s.cycle_day and t.closing_day < t.cut_day and t.due_day >= t.cut_day + 21 and dom(t.due_day) == e, a)
            for n, q in enumerate(aps):
                need('V7', (q.response != 0) == (n < s.window_base), a, n)
                need('V8', (q.hold != 0) == (q.state == 1) and (q.state != 1 or (q.legs & 1 and good(q) and q.hold == q.request_amount)), a, n)
                need('V9', q.posted in (0, q.clearing_amount) and (q.state != 2 or q.posted != 0) and (q.state not in (0, 1) or q.posted == 0), a, n)
                if q.state == 3: need('V10', q.legs & 1 and q.response not in ((0, 1) if R < 6 else (0, 1, 6, 12) if T else (0, 1, 6)) and (q.posted != 0) == bool(q.flags & 1), a, n)
                if q.flags & 2: need('V11', q.state in ((2, 4) if R >= 4 else (2,)) and good(q) and (R < 6 or q.response in (1, 12) or q.legs & 1) and q.posted > q.request_amount and not q.flags & 1, a, n)
                if R >= 4:
                    term = p.HOLD_DAYS * 86400; D = pd // DAY_NS * DAY_NS
                    if q.state == 1: need('V26', (D - m.OPEN_NS) // 10 ** 9 - q.settled_s < term, a, n)
                    need('V27', bool(q.flags & 4) == (q.state == 4 and q.posted != 0), a, n)
                    if q.state == 4: need('V28', q.legs & 1 and good(q) and q.hold == 0 and not q.flags & 1, a, n)
                r = q.raw(); need('V13', not (r[1] or any(r[24:48]) or r[51]), a, n); need('bits', not q.flags & ~(39 if T else 7), a, n)
                if m.clean: need('V16', (q.posted != 0) == bool(q.legs & 2) and not (q.state == 0 and q.legs & 1 and q.response and not (R >= 6 and q.response == 6 and not q.legs & 4)), a, n)
                if q.response in ((1, 6, 12) if T else (1, 6) if R >= 6 else (1,)): eg.append(p.approval(a, n))
            r = s.raw(); need('V13', not (any(r[6:8]) or any(r[32:40] if R < 6 else r[39:40]) or any(r[46:]) or (R < 5 and any(r[40:46]))), a)
            if R >= 5: c.limit(m, a, s, l, aps, need)
            if T: c.block(m, a, s, l, aps, need)
            elif R >= 6: c.standin(m, a, s, aps, need, pd)
            r = l.raw(); need('V13', not (any(r[30 if T else 28:32]) or any(r[40:48]) or r[57] or any(r[60:]) or (R < 3 and any(r[58:60])) or (R < 2 and any(r[28:]))), a)
            for t in st:
                r = t.raw(); need('V13', not (any(r[56:]) or (R < 3 and any(r[42:44])) or (R < 2 and any(r[41:]))), a)
            if m.clean:
                need('V14', s.open_to_buy == s.credit_limit - l.posted_balance - l.confirmed_holds, a)
                need('V15', s.decision_log == 0 and s.holds_window == 0 and s.window_base == s.window_next, a)
            for i in range(16):
                if s.decision_log >> 4 * i & 15 in ((1, 6, 12) if T else (1, 6) if R >= 6 else (1,)):
                    need('V17', s.window_base + i < p.N, a, i); eg.append(p.approval(a, s.window_base + i))
            if R >= 2:
                for t in st[:k]: need('V19', t.minimum_due == minimum_due(t.new_balance, fee(t)), a)
                need('V20', l.past_due in (0, 1) and all(t.flags in (0, 1) for t in st[:k]) and (not k or st[0].flags == 0) and (cc or l.past_due == 0), a)
                for j in range(k):
                    z = st[j]
                    if j + 1 < k: mark, cred, tested = st[j + 1].flags & 1, st[j + 1].payments, z.due_day < st[j + 1].closing_day
                    else: mark, cred, tested = l.past_due, l.cycle_payments, z.due_day < p.START_DAY + w.days_closed
                    need('V20', not mark or (tested and z.minimum_due > 0), a, j)
                    need('V20', not (tested and cred < z.minimum_due) or mark == 1, a, j)
                if k and w.last_settle_ns == (st[k - 1].due_day + 1) * DAY_NS:
                    need('V20', (l.past_due == 1) == (l.cycle_payments < st[k - 1].minimum_due), a, 'due')
                if m.clean: need('V21', l.payments_window == 0, a)
                seen, hi, total = set(), -1, 0           # V22 from the ingress alone
                for num, x in m.payments_seen.get(a, []):
                    if num > hi or (R >= 3 and num not in seen and hi - num <= 5): total += x
                    hi = max(hi, num); seen.add(num)
                need('V22', l.payment_next == hi + 1, a, 'next')
                need('V22', l.payments_window + l.cycle_payments + sum(t.payments for t in st[:k]) == total, a, 'sum')
                if R >= 3:
                    for b in range(5):
                        q = l.payment_next - 2 - b
                        need('V22', (l.payments_owed >> b & 1) == (q >= 0 and q not in seen), a, 'owed', b)
            if R >= 3:
                def v24(j):
                    amt = p.LATE_FEE_REPEAT if any(st[i].late_fee for i in range(max(0, j - 6), j)) else p.LATE_FEE_FIRST
                    return min(amt, st[j - 1].minimum_due)
                for j in range(k): need('V24', st[j].late_fee == (0 if j == 0 or not st[j].flags & 1 else v24(j)), a, j)
                need('V25', l.cycle_late_fee == (0 if cc == 0 or l.past_due != 1 else v24(k)), a)
        need('V17', sorted(ids) == sorted(eg))
        if T and not m.notes17['beyond']: need('VS11', w.standin_breaks == c.replay(m)[1], w.standin_breaks, c.replay(m)[1])
        if T and getattr(c, 'orderly', False):
            for a in range(p.A):
                for n in range(p.N): q = m.approval(a, n); need('flags', q.flags in ((0, 1, 32, 33) if q.response == 6 else (0,)), a, n)
        lim = {a: (m.auth(a).request_limit, m.auth(a).limit_next, m.auth(a).cycle_requests, m.ledger(a).cycles_closed) for a in range(p.A)}
        if R >= 5:
            for a in range(p.A):
                for old in c.limits:
                    (l0, n0, q0, c0), (l1, n1, q1, c1) = old[a], lim[a]
                    need('VL4', (l0 == 0 or l1 == l0) and n1 >= n0 and (c1 != c0 or q1 >= q0), a)
        c.limits = [lim]                                    # >= and 'does not change' are transitive but for the count within one cycle, which only two neighbours can break
        snap = ([(m.ledger(a).cycles_closed, m.ledger(a).past_due) for a in range(p.A)],
                [m.approval(a, n).state for a in range(p.A) for n in range(p.N)],
                {i: m.slot(i).raw() for i in range(1 + 2 * p.A, 1 + 2 * p.A + p.A * C) if m.slot(i).status == 1},
                [m.approval(a, n).settled_s for a in range(p.A) for n in range(p.N)])
        if c.prev:
            o = c.prev[-1]
            for x, y in zip(o[1], snap[1]): need('V18', x == y or (x, y) in ((0, 1), (0, 2), (0, 3), (1, 2)) + (((0, 4), (1, 4)) if R >= 4 else ()))
            for i, b in o[2].items(): need('V18', snap[2].get(i) == b, i)
            if R >= 4:
                for x, y, sx, sy in zip(o[1], snap[1], o[3], snap[3]):
                    if x == 1 and y == 4: need('V29', sy - sx >= p.HOLD_DAYS * 86400)
                    if x == 1 and y == 1: need('V30', sx == sy)
            if R >= 2:
                for (cx, px), (cy, py) in zip(o[0], snap[0]): need('V23', not (cx == cy and px == 1 and py == 0))
        c.prev = [snap]
        c.count = getattr(c, 'count', 0) + count
        return bad
    def limit(c, m, a, s, l, aps, need):
        """VL1, VL2, VL3 and VL5 of mid-year-rule-design 7."""
        L, q, nx = s.request_limit, s.cycle_requests, s.limit_next
        need('VL1', L != 0 or (q == 0 and nx == 0), a)
        need('VL2', q <= L and q <= nx and nx <= s.window_next, a)
        five = [n for n, x in enumerate(aps) if x.response == 5] + [s.window_base + j for j in range(16) if s.decision_log >> 4 * j & 15 == 5]
        for n in five: need('VL3', L != 0 and s.status == 1 and n < nx, a, n)
        value, legs = m.limit_seen.get(a, (None, [])); hi = -1; count = 0; now = m.closes_seen.get(a, 0)
        for n, at in legs:
            if n > hi: hi = n; count += at == now
        need('VL5', L == (value or 0) and nx == hi + 1 and q == min(L, count), a)
    def standin(c, m, a, s, aps, need, pd):
        """VS1 to VS6 of stand-in-design 9.  VS4 and VS5 only when `well_formed` is set on the checker."""
        p = m.p; S, k = s.standin_sum, s.standin_count
        need('VS1', s.network_next == s.window_next, a)
        need('VS2', S <= p.STANDIN_DAY_SUM and k <= p.STANDIN_DAY_COUNT and S <= k * p.STANDIN_MAX_AMOUNT and (S == 0) == (k == 0)
             and k >= sum(s.decision_log >> 4 * j & 15 == 6 for j in range(16)), a)
        if m.clean and pd % DAY_NS == 0 and pd > m.START_NS: need('VS3', S == 0 and k == 0, a)
        now = [x for x in m.standin_seen.get(a, []) if x[4] == m.day_steps and x[1]]
        K = [x[2] for x in now if x[5]]
        if any(x[3] >= 16 for x in now): need('VS6', k >= len(K) and S >= sum(K), a)
        else: need('VS6', k == len(K) and S == sum(K), a)
        first = {}
        for x in m.standin_seen.get(a, []): first.setdefault(x[0], []).append(x[1])
        for n, l in first.items():                                                    # VS5: a request with one decision leg only
            if len(l) == 1 and n < s.window_base and aps[n].response not in (4, 15): need('VS5', (aps[n].response in (6, 7)) == l[0], a, n)
        if getattr(c, 'well_formed', False):
            days = {}
            for q in aps:
                if q.response == 6 and q.legs & 1: days.setdefault(q.request_s // 86400, []).append(q.request_amount)
            for v in days.values(): need('VS4', len(v) <= p.STANDIN_DAY_COUNT and max(v) <= p.STANDIN_MAX_AMOUNT and sum(v) <= p.STANDIN_DAY_SUM, a)

    # ---- version 17: stand-in-complete-design 13 ----
    def replay(c, m):
        """The blocks played again from ingress, egress and steps (STANDIN-160, 162): {a: (sum, count, block)}, breaks."""
        if getattr(c, 'memo', (None, 0))[0] == (id(m.notes17['log']), len(m.notes17['log']), m.table[:]): return c.memo[1]
        A = m.p.A; st = {a: [0, 0, 0] for a in range(A)}; mem = {a: [] for a in range(A)}; told = set(); breaks = 0
        for e in m.notes17['log']:
            if e[0] == 'decide':
                _, a, n, x, routed, late, out, higher = e; b = st[a]
                if late and routed and out: b[0] += x; b[1] += 1; b[2] = b[2] or 1; mem[a].append((n, x))
                elif routed and not late and higher and 1 <= b[2] <= 3: b[2] += 4
            elif e[0] == 'report':
                if e[3]: told.add((e[1], e[2]))
            elif e[0] == 'step' and e[1]:
                for a in range(A):
                    b = st[a]
                    if not b[2]: continue
                    if b[2] <= 4 and b[2] + e[1] <= 4: b[2] += e[1]; continue
                    kn = [n for n, _ in mem[a] if (a, n) in told or m.approval(a, n).response == 12]
                    breaks += len(kn) != b[1] or sum(e[2].get((a, n), 0) for n in kn) != b[0]
                    st[a] = [0, 0, 0]; mem[a] = []
        r = ({a: tuple(v) for a, v in st.items()}, breaks); c.memo = ((id(m.notes17['log']), len(m.notes17['log']), m.table[:]), r); return r
    def block(c, m, a, s, l, aps, need):
        p = m.p; S, k, b, f = s.standin_sum, s.standin_count, s.standin_block, l.block_first; d = b - 4 if b > 4 else b
        need('VS1', s.network_next == s.window_next, a)
        need('VS7', (S == 0) == (k == 0) == (b == 0) and (S == 0) == (b == 0) and (d == 0 or (S <= m.SUM[d] and k <= m.COUNT[d])) and S <= k * p.STANDIN_MAX_AMOUNT and k <= S
             and k >= sum(s.decision_log >> 4 * j & 15 in (6, 12) for j in range(16)), a)
        need('VS8', (b != 0 or f == 0) and f <= s.window_base and (not m.clean or b == 0 or f != 0), a)
        if a not in m.notes17['beyond']: need('VS9', (S, k, b) == c.replay(m)[0][a], a, (S, k, b), c.replay(m)[0][a])
        e = f - 1 if f else s.window_base
        for n, q in enumerate(aps):
            need('VS10', bool(q.flags & 32) == (n < e and q.response == 6 and not q.legs & 4) or (q.flags & 32 and n < e and q.response == 6), a, n)
        first = {}; answered = {(x[1], x[2]) for x in m.notes17['log'] if x[0] == 'answer'}
        for x in m.standin_seen.get(a, []): first.setdefault(x[0], []).append(x[1])
        for n, v in first.items():
            if len(v) == 1 and n < s.window_base and aps[n].response not in (4, 15): need('VS5', (aps[n].response in (6, 7, 12)) == v[0] and (aps[n].response != 12 or (a, n) in answered), a, n)
