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
        def need(v, ok, *what):
            nonlocal count; count += 1
            if not ok: bad.add((v,) + what)
        pd = w.last_settle_ns or m.START_NS
        need('V12', w.days_closed == pd // DAY_NS - p.START_DAY)
        need('V13', not any(w.raw()[32:]))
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
                if R >= 7:
                    st7 = max(0, q.request_amount - q.reversed_amount); m7 = True
                    need('V8', (q.hold != 0) == (q.state == 1) and (q.state != 1 or (q.legs & 1 and q.response == 1 and q.flags == 0 and q.hold + q.posted <= q.request_amount)), a, n)
                    need('V9', q.posted <= q.clearing_amount and (q.state != 2 or q.posted) and (q.state or not q.posted), a, n)
                    E13 = (2, 4, 5, 6) if R >= 13 else (2, 4, 5)
                    if q.flags & 2: need('V11', q.state in E13 and q.response == 1 and not q.flags & 1 and (q.posted > st7 or (R >= 13 and q.legs & 64)), a, n)
                    if q.flags & 4: need('V27', q.state in E13 and q.posted, a, n)
                    c.parts(m, q, a, n, st7, need)
                if R < 7: need('V8', (q.hold != 0) == (q.state == 1) and (q.state != 1 or (q.legs & 1 and q.response == 1 and q.hold == q.request_amount)), a, n)
                if R < 7: need('V9', q.posted in (0, q.clearing_amount) and (q.state != 2 or q.posted != 0) and (q.state not in (0, 1) or q.posted == 0), a, n)
                if q.state == 3: need('V10', q.legs & 1 and q.response not in (0, 1) and (q.posted != 0) == bool(q.flags & 1), a, n)
                if R < 7 and q.flags & 2: need('V11', q.state in ((2, 4) if R >= 4 else (2,)) and q.response == 1 and q.posted > q.request_amount and not q.flags & 1, a, n)
                if R >= 4:
                    term = p.HOLD_DAYS * 86400; D = pd // DAY_NS * DAY_NS
                    if q.state == 1 and not (R >= 13 and q.legs & 64): need('V26', (D - m.OPEN_NS) // 10 ** 9 - q.settled_s < term, a, n)
                    if q.state == 1 and R >= 13 and q.legs & 64: need('V26', (D - m.OPEN_NS) // 10 ** 9 - q.settled_s < p.ESTIMATE_DAYS * 86400 and (D - m.OPEN_NS) // 10 ** 9 < m.life_end(q), a, n)
                    if R < 7: need('V27', bool(q.flags & 4) == (q.state == 4 and q.posted != 0), a, n)
                    if q.state == 4: need('V28', q.legs & 1 and q.response == 1 and q.hold == 0 and not q.flags & 1, a, n)
                r = q.raw(); need('V13', not (r[1] or any(r[(32 if R >= 7 else 24):(44 if R >= 13 else 48)]) or r[51] or r[0] & (4 if R >= 13 else 0xC4 if R >= 7 else 0xFC) or r[50] & (0xF0 if R >= 13 else 0xF8)), a, n)
                if m.clean: need('V16', (q.posted != 0) == bool(q.legs & 2) and not (q.state == 0 and q.legs & 1 and q.response), a, n)
                if q.response == 1: eg.append(p.approval(a, n))
            r = s.raw(); need('V13', not (any(r[6:8]) or any(r[32:40]) or any(r[46:]) or (R < 5 and any(r[40:46]))), a)
            if R >= 5: c.limit(m, a, s, l, aps, need)
            r = l.raw(); need('V13', not (any(r[28:32]) or any(r[40:48]) or r[57] or any(r[60:]) or (R < 3 and any(r[58:60])) or (R < 2 and any(r[28:]))), a)
            for t in st:
                r = t.raw(); need('V13', not (any(r[56:]) or (R < 3 and any(r[42:44])) or (R < 2 and any(r[41:]))), a)
            if m.clean:
                need('V14', s.open_to_buy == s.credit_limit - l.posted_balance - l.confirmed_holds, a)
                need('V15', s.decision_log == 0 and s.holds_window == 0 and s.window_base == s.window_next, a)
            for i in range(16):
                if s.decision_log >> 4 * i & 15 == 1:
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
        if R >= 7:                                             # LIFE-097, 098 from the postings themselves
            prev = {}
            for a, cy, step, pu, cnt in m.closed_at:
                got = [d for t, b, o, d in m.posts if b == a and prev.get(a, 0) < t <= step]
                need('LIFE-097', pu == sum(got), a, cy); need('LIFE-098', cnt == len(got), a, cy); prev[a] = step
        if R >= 13: c.kinds(m, need)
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
                [m.approval(a, n).settled_s for a in range(p.A) for n in range(p.N)],
                [(q.legs, q.parts, q.flags, q.clearing_amount, q.reversed_amount, q.posted) for a in range(p.A) for n in range(p.N) for q in [m.approval(a, n)]],
                {(a, n): m.approval(a, n).fields() for a in range(p.A) for n in range(p.N)} if R >= 13 else None)
        if c.prev:
            o = c.prev[-1]
            for x, y in zip(o[1], snap[1]): need('V18', x == y or (x, y) in ((0, 1), (0, 2), (0, 3), (1, 2)) + (((0, 4), (1, 4)) if R >= 4 else ()) + (((0, 5), (1, 5)) if R >= 7 else ()) + (((0, 6), (1, 6)) if R >= 13 else ()))
            for i, b in o[2].items(): need('V18', snap[2].get(i) == b, i)
            if R >= 4:
                for x, y, sx, sy in zip(o[1], snap[1], o[3], snap[3]):
                    if R >= 13: break
                    if x == 1 and y == 4: need('V29', sy - sx >= p.HOLD_DAYS * 86400)
                    if x == 1 and y == 1: need('V30', sx == sy)
            if R >= 13:
                o5, n5 = o[5], snap[5]
                for (a, n), x in o5.items():
                    y = n5[a, n]
                    if x['state'] == 1 and y['state'] == 4:
                        ll = ((y['first_day'] or -(-x['settled_s'] // 86400)) + p.ESTIMATE_LIFE_DAYS) * 86400
                        need('V29', y['settled_s'] >= (min(x['settled_s'] + p.ESTIMATE_DAYS * 86400, ll) if x['legs'] & 64 else x['settled_s'] + p.HOLD_DAYS * 86400), a, n)
                    if x['state'] == 1 and y['state'] == 1:
                        served = lambda t: sum(1 for k in range(p.N) if t[a, k]['state'] == 6 and m.root(a, k) == m.root(a, n))
                        need('V30', x['settled_s'] == y['settled_s'] or (y['settled_s'] > x['settled_s'] and y['legs'] & 64 and y['first_day'] and served(n5) > served(o5)), a, n)
                    need('VK8', all(x[f] in (0, y[f]) for f in ('first_day', 'first_number')), a, n)
            if R >= 7:
                for x, y in zip(o[4], snap[4]): need('VP7', all(u & ~v == 0 for u, v in zip(x[:3], y[:3])) and all(u <= v for u, v in zip(x[3:], y[3:])) and (x[3] == y[3] or x[1] != y[1]))
            if R >= 2:
                for (cx, px), (cy, py) in zip(o[0], snap[0]): need('V23', not (cx == cy and px == 1 and py == 0))
        c.prev = [snap]
        c.count = getattr(c, 'count', 0) + count
        return bad
    def parts(c, m, q, a, n, st, need):
        k = bin(q.parts).count('1'); L = q.legs
        need('VP1', k <= q.clearing_amount <= k * 99999999 and bool(L & 2) == (k > 0) and (not L & 8 or L & 2) and (not L & 16 or (L & 8 and k >= 2)) and bool(L & 32) == (q.reversed_amount != 0), a, n)
        if q.state == 5 and m.R < 13: need('VP2', L & 1 and q.response == 1 and q.reversed_amount >= q.request_amount and q.flags == (6 if q.posted else 0), a, n)
        if q.state == 5 and m.R >= 13: need('VP2', L & 1 and q.response == 1 and q.reversed_amount and q.reversed_amount + q.posted >= q.request_amount and (q.posted or q.flags == 0) and (L & 64 or q.reversed_amount >= q.request_amount and (not q.posted or q.flags == 6)), a, n)
        if q.state == 2 and not q.flags & 1: need('VP3', L & 8 or q.posted >= st, a, n)
        if m.clean:
            if q.state == 1: need('VP4', not L & 8 and q.hold == q.request_amount - q.reversed_amount - q.posted, a, n)
            need('VP5', q.posted == q.clearing_amount, a, n)
            if q.state in (2, 4, 5, 6) and not q.flags & 1 and q.posted > (q.request_amount if m.R >= 13 and q.state == 4 and L & 64 else st): need('VP6', q.flags & 2, a, n)
        first = {}; last = 0
        for no, more, x, t in m.part_seen.get(q.o, []):
            if no not in first: first[no] = (more, x); last = t
        fin = sum(1 for f in first.values() if f[0] == 0)
        need('VP8', q.parts == sum(1 << i for i in first) and q.clearing_amount == sum(f[1] for f in first.values()) and q.clearing_s == last and bool(L & 8) == (fin >= 1) and bool(L & 16) == (fin >= 2) and q.reversed_amount == max(m.rev_seen.get(q.o, [0])), a, n)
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
    def kinds(c, m, need):
        """VK1 to VK7, VK9, VK10 of approval-kinds-design 10."""
        for a in range(m.p.A):
            g = m.purchases(a)
            for r, ns in g.items():
                aps = {n: m.approval(a, n) for n in ns}; shut = m.closed(a, ns); op = [n for n in ns if aps[n].state == 1]
                for n, q in aps.items():
                    L = q.legs
                    need('VK1', (not L & 128 or (L & 65 == 65 and q.first_number)) and (not L & 64 or L & 1) and q.first_number <= n, a, n)
                    if q.state == 6: need('VK2', L & 1 and q.response == 1 and q.hold == 0 and not q.flags & 1 and len(ns) >= 2, a, n)
                    if q.flags & 8: need('VK3', q.state == 6 and L & 128, a, n)
                    if q.first_day: need('VK4', L & 64 and q.state not in (0, 3) and q.first_day <= -(-q.settled_s // 86400) and any(k != n and aps[k].legs & 128 and aps[k].state == 6 for k in ns), a, n)
                    need('VK5', q.request_amount <= max(0 if q.state in (3, 4) and L & 64 else 99999999, q.clearing_amount + q.reversed_amount), a, n)
                    if m.clean and shut: need('VK6', q.state != 1, a, n)
                    if m.clean and op and q.state: need('VK7', q.clearing_amount + q.reversed_amount <= q.request_amount, a, n)
                    f = m.first_rec.get(q.o)
                    need('VK9', bool(L & 128) == bool(f and f[0] == 2) and (L & 64 if f and f[0] else not L & 64 or (q.state >= 2 and len(ns) >= 2)) and q.first_number == (m.first_two[q.o] + 1 if q.o in m.first_two else 0), a, n)
                    need('LIFE-139', q.request_amount <= 3299999967 and q.first_day <= m.p.DAYS + 1, a, n)
                if not any(q.state in (0, 3, 4) or q.flags & 1 for q in aps.values()): need('VK10', sum(q.request_amount for q in aps.values()) == sum(m.first_rec[q.o][2] for q in aps.values()), a, r)
