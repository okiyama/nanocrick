"""V1 to V25 of rules-design 7 and V26 to V30 of approval-life-design 6, evaluated on a table."""
from .records import DAY_NS
from .model import dom, minimum_due
from . import cred, front
import struct

class Checker:
    """Call `check(model)` at every accepted CHECKPOINT; returns the names of violated invariants."""
    def __init__(c): c.prev = []; c.limits = []
    def check(c, m):
        R, p, C, bad, count = m.R, m.p, m.C, set(), 0
        w = m.world
        good = lambda q: q.response == 1 or (R >= 6 and q.response == 6 and q.legs & 4)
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
                need('V8', (q.hold != 0) == (q.state == 1) and (q.state != 1 or (q.legs & 1 and good(q) and q.hold == q.request_amount)), a, n)
                need('V9', q.posted in (0, q.clearing_amount) and (q.state != 2 or q.posted != 0) and (q.state not in (0, 1) or q.posted == 0), a, n)
                if q.state == 3: need('V10', q.legs & 1 and q.response not in ((0, 1) if R < 6 else (0, 1, 6)) and (q.posted != 0) == bool(q.flags & 1), a, n)
                if q.flags & 2: need('V11', q.state in ((2, 4) if R >= 4 else (2,)) and good(q) and (R < 6 or q.response == 1 or q.legs & 1) and q.posted > q.request_amount and not q.flags & 1, a, n)
                if R >= 4:
                    term = p.HOLD_DAYS * 86400; D = pd // DAY_NS * DAY_NS
                    if q.state == 1: need('V26', (D - m.OPEN_NS) // 10 ** 9 - q.settled_s < term, a, n)
                    need('V27', bool(q.flags & 4) == (q.state == 4 and q.posted != 0), a, n)
                    if q.state == 4: need('V28', q.legs & 1 and good(q) and q.hold == 0 and not q.flags & 1, a, n)
                r = q.raw(); need('V13', not ((R < 10 and r[1]) or any(r[24:48]) or r[51]), a, n)
                if m.clean: need('V16', (q.posted != 0) == bool(q.legs & 2) and not (q.state == 0 and q.legs & 1 and q.response and not (R >= 6 and q.response == 6 and not q.legs & 4)), a, n)
                if q.response in ((1, 6) if R >= 6 else (1,)): eg.append(p.approval(a, n))
            r = s.raw(); need('V13', not (any(r[6:8]) or any(r[32:40] if R < 6 else r[39:40] if R < 20 else b'') or any(r[46:48]) or (R < 12 and any(r[48:])) or (R < 5 and any(r[40:46]))), a)
            if R >= 5: c.limit(m, a, s, l, aps, need)
            if R >= 6: c.standin(m, a, s, aps, need, pd)
            if R >= 10: c.front(m, a, s, aps, need)
            if R >= 12: c.tokens(m, a, s, need)
            if R >= 20: c.entry(m, a, s, l, aps, need)
            r = l.raw(); need('V13', not (any(r[28:32]) or any(r[40:48]) or r[57] or any(r[60:]) or (R < 3 and any(r[58:60])) or (R < 2 and any(r[28:]))), a)
            for t in st:
                r = t.raw(); need('V13', not (any(r[56:]) or (R < 3 and any(r[42:44])) or (R < 2 and any(r[41:]))), a)
            if m.clean:
                need('V14', s.open_to_buy == s.credit_limit - l.posted_balance - l.confirmed_holds, a)
                need('V15', s.decision_log == 0 and s.holds_window == 0 and s.window_base == s.window_next, a)
            for i in range(16):
                if s.decision_log >> 4 * i & 15 in ((1, 6) if R >= 6 else (1,)):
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
            if len(l) == 1 and n < s.window_base and aps[n].response not in ((4, 15) if m.R < 10 else (4, 8, 15) if m.R < 12 else (4, 8, 9, 15)): need('VS5', (aps[n].response in (6, 7)) == l[0], a, n)
        if getattr(c, 'well_formed', False):
            days = {}
            for q in aps:
                if q.response == 6 and q.legs & 1: days.setdefault(q.request_s // 86400, []).append(q.request_amount)
            for v in days.values(): need('VS4', len(v) <= p.STANDIN_DAY_COUNT and max(v) <= p.STANDIN_MAX_AMOUNT and sum(v) <= p.STANDIN_DAY_SUM, a)
    def front(c, m, a, s, aps, need):
        """VF1 to VF4 of front-of-path-design 7 (FRONT-046 to -049)."""
        for n, q in enumerate(aps):
            v, leg = q.presentation & (127 if m.R >= 20 else 255), q.legs & 1; mo, co, re = v & 7, v >> 3 & 3, v >> 5 & 3
            need('VF1', (v == 0) if not leg else (1 <= mo <= 6 and co <= 2 and 1 <= re <= 3 and v < 128
                 and (re != 1 or (mo in (1, 2) and co == 0) or (mo == 6 and co == 2)) and (re != 2 or (mo in (3, 4, 5) and co == 0) or (mo == 6 and co in (0, 1)))), a, n)
            code = q.response
            if code == 0 and 0 <= n - s.window_base <= 15: code = s.decision_log >> 4 * (n - s.window_base) & 15
            need('VF3', v == m.front_records.get((a, n), 0), a, n)
            legs = m.front_legs.get((a, n), []); d = [x for k, x in legs if k == 2]; rr = [x for k, x in legs if k == 3]
            if leg and len(d) == 1 and len(rr) == 1 and d == rr: need('VF2', code in ((0, 3, 4, 8, 15) if m.R < 12 else (0, 3, 4, 8, 9, 15)) if re == 3 else code != 8, a, n)
            f = m.front_decides.get((a, n), [])
            if len(f) == 1 and code not in ((0, 15) if m.R < 12 else (0, 9, 15)):
                routed, refused, late = f[0]; need('VF4', (code == 8) == (routed and refused and (late or code != 3)), a, n)

    def tokens(c, m, a, s, need):
        """VT1 to VT7 of tokens-design 8 (TOKEN-066 to -072), from the image, the ingress, the egress and the image before."""
        I = m.p.I; W = {k: getattr(s, f) for k, f in cred.FIELD.items()}; left = s.card_left
        for k, w in W.items():
            K, st = cred.kind(w), cred.state(w)
            need('VT1', w == 0 or (st in (1, 2) and (w == 16 if K == 0 else K in ((4, 5, 6, 7) if k == 3 else (1, 2, 3))) and (cred.merchant(w) == 0 or K in (2, 6, 7))), a, k)
        if m.R < 20: need('VT1', left <= cred.TOP and (cred.kind(W[3]) != 0 or left == 0), a, 'left')
        last = m.world.last_settle_ns; now = m.month_of(last) if last else -1
        nums = {cred.number(k, a, I): k for k in (1, 2, 3)}; seen = {1: [], 2: [], 3: []}; U = struct.unpack_from
        for i, b in enumerate(m.ing):
            if U('<H', b, 20)[0] == 12 and U('<I', b, 16)[0] == 1 + a: seen[nums[U('<Q', b, 32)[0]]].append((i, b))
        out = {1: [], 2: [], 3: []}
        for i in m.eg_at:
            b = m.ing[i]; v = U('<Q', b, 32)[0]
            if U('<I', b, 64)[0] == 1 + a and v: out[nums[v]].append((i, b))
        for k, w in W.items():
            ends = [i for i, b in seen[k] if b[64] == 2]; first_end = min(ends, default=1 << 60)
            iss = next(((i, b) for i, b in seen[k] if b[64] == 1 and i < first_end), None)
            want = (0, 0, 0) if iss is None else (iss[1][65], iss[1][66], U('<I', iss[1], 68)[0])
            need('VT2', (cred.kind(w), cred.month(w), cred.merchant(w)) == want, a, k)
            need('VT2', (cred.state(w) == 0) == (not seen[k]), a, k, 'state')
            if ends: need('VT2', cred.state(w) == 2, a, k, 'ended')
            if cred.state(w) == 2: need('VT2', bool(ends) or (want[0] in (5, 7) and out[k]) or (iss is not None and want[1] < now), a, k, 'reason')
            for i, b in out[k]:
                ok = iss is not None and iss[0] < i < first_end and cred.good(want[0] | 8 | want[2] << 12, k, b[84], U('<I', b, 72)[0]) and (want[0] < 6 or want[2] == U('<I', b, 72)[0])
                need('VT4', ok, a, k, i)
            if k == 3 and iss is not None:
                if m.R < 20: need('VT3', U('<q', iss[1], 24)[0] - left == sum(U('<q', b, 24)[0] for _, b in out[3]), a)
                if want[0] in (5, 7): need('VT3', len(out[3]) <= 1 and (not out[3] or cred.state(w) == 2), a)
            if m.clean and last: need('VT5', cred.state(w) != 1 or cred.month(w) >= now, a, k)
        old = getattr(c, 'words', {}).get(a)
        if old:
            for k, w in W.items(): need('VT6', cred.state(w) >= cred.state(old[0][k]) and (cred.state(old[0][k]) == 0 or w & ~24 == old[0][k] & ~24), a, k)
            if m.R < 20: need('VT6', cred.state(old[0][3]) == 0 or left <= old[1], a, 'left')
        if not hasattr(c, 'words'): c.words = {}
        c.words[a] = (W, left)
        legs = {}
        for b in m.ing:
            if U('<H', b, 20)[0] == 2 and U('<I', b, 64)[0] == 1 + a: legs.setdefault(U('<I', b, 68)[0] - m.p.approval(a, 0), []).append(U('<Q', b, 32)[0])
        for n, l in legs.items():
            if len(l) != 1: continue
            q = m.approval(a, n).response
            if q == 0 and 0 <= n - s.window_base <= 15: q = s.decision_log >> 4 * (n - s.window_base) & 15
            k = nums.get(l[0], 0); need('VT7', q not in {0: (9, 10), 1: (10,), 2: (10,), 3: (6,)}[k], a, n)

    def entry(c, m, a, s, l, aps, need):
        """VE1 to VE6 of entry-limits-design 8 (ENTRY-042 to -047).  VE5 only when `well_formed` is set."""
        p = m.p; U = struct.unpack_from; P0 = p.approval(a, 0); left = s.card_left; points = s.entry_points
        need('VE1', points <= p.ENTRY_POINTS and left <= cred.TOP and (cred.kind(s.card_word) != 0 or left == 0), a)
        for n, q in enumerate(aps): need('VE1', q.legs & 1 or not q.presentation & 128, a, n)
        charged, first = set(), {}
        for b in m.ing:
            k = U('<H', b, 20)[0]
            if k in (3, 4) and P0 <= U('<I', b, 16)[0] < P0 + p.N:
                n = U('<I', b, 16)[0] - P0
                if k == 4: charged.add(n)
                elif n not in first: first[n] = cred.class_of(U('<Q', b, 32)[0], a, p.I) == 3 and n not in charged
        for n, q in enumerate(aps): need('VE2', bool(q.presentation & 128) == first.get(n, False), a, n)
        top = {3: p.ENTRY_MAX_SWIPED, 4: p.ENTRY_MAX_KEYED, 5: p.ENTRY_MAX_ON_FILE, 6: p.ENTRY_MAX_ONLINE}; paid = 0; now = m.closes_seen.get(a, 0)
        for i, at in zip(m.eg_at, m.eg_closes):
            b = m.ing[i]
            if U('<I', b, 64)[0] != 1 + a or U('<I', b, 80)[0] > p.STANDIN_TIMER_MS or front.result(b) != 2: continue
            x = U('<q', b, 24)[0]; need('VE3', not top[b[84]] or x <= top[b[84]], a, i)
            if at == now: paid += 1 + x // 10000
        if p.ENTRY_POINTS: need('VE3', paid <= points, a, 'points')
        legs = {}
        for b in m.ing:
            if U('<H', b, 20)[0] == 2 and U('<I', b, 64)[0] == 1 + a: legs.setdefault(U('<I', b, 68)[0] - P0, []).append(b)
        for n, z in legs.items():
            q = m.approval(a, n).response
            if q == 0 and 0 <= n - s.window_base <= 15: q = s.decision_log >> 4 * (n - s.window_base) & 15
            if len(z) == 1 and q == 11: need('VE4', U('<H', z[0], 78)[0] == 1 + a % p.I and U('<I', z[0], 80)[0] <= p.STANDIN_TIMER_MS and front.result(z[0]) == 2, a, n)
        if getattr(c, 'well_formed', False) and m.clean and a not in m.stopped_left and s.card_word & 7:
            iss = next(b for b in m.ing if U('<H', b, 20)[0] == 12 and U('<I', b, 16)[0] == 1 + a and b[64] == 1 and cred.class_of(U('<Q', b, 32)[0], a, p.I) == 3)
            need('VE5', U('<q', iss, 24)[0] - left == sum(q.hold + q.posted for q in aps if q.presentation & 128), a)
        old = getattr(c, 'marks', {}).get(a)
        if old:
            for n, (g, k) in enumerate(old[0]): need('VE6', not g or k == aps[n].presentation & 128, a, n)
            need('VE6', old[2] != l.cycles_closed or points >= old[1], a, 'points')
        if not hasattr(c, 'marks'): c.marks = {}
        c.marks[a] = ([(q.legs & 1, q.presentation & 128) for q in aps], points, l.cycles_closed)
