"""V1 to V25 of rules-design 7 and V26 to V30 of approval-life-design 6, evaluated on a table."""
from .records import DAY_NS
from .model import dom, minimum_due
import struct

class Checker:
    """Call `check(model)` at every accepted CHECKPOINT; returns the names of violated invariants."""
    def __init__(c): c.prev = []; c.limits = []; c.tabs = []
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
                    if q.flags & 2: need('V11', q.state in (2, 4, 5) and q.response == 1 and not q.flags & 1 and q.posted > st7, a, n)
                    if q.flags & 4: need('V27', q.state in (2, 4, 5) and q.posted, a, n)
                    c.parts(m, q, a, n, st7, need)
                if R < 7: need('V8', (q.hold != 0) == (q.state == 1) and (q.state != 1 or (q.legs & 1 and q.response == 1 and q.hold == q.request_amount)), a, n)
                if R < 7: need('V9', q.posted in (0, q.clearing_amount) and (q.state != 2 or q.posted != 0) and (q.state not in (0, 1) or q.posted == 0), a, n)
                if q.state == 3: need('V10', q.legs & 1 and q.response not in (0, 1) and (q.posted != 0) == bool(q.flags & 1), a, n)
                if R < 7 and q.flags & 2: need('V11', q.state in ((2, 4) if R >= 4 else (2,)) and q.response == 1 and q.posted > q.request_amount and not q.flags & 1, a, n)
                if R >= 4:
                    term = p.HOLD_DAYS * 86400; D = pd // DAY_NS * DAY_NS
                    if q.state == 1: need('V26', (D - m.OPEN_NS) // 10 ** 9 - q.settled_s < term, a, n)
                    if R < 7: need('V27', bool(q.flags & 4) == (q.state == 4 and q.posted != 0), a, n)
                    if q.state == 4: need('V28', q.legs & 1 and q.response == 1 and q.hold == 0 and not q.flags & 1, a, n)
                r = q.raw(); need('V13', not (r[1] or any(r[(32 if R >= 7 else 24):48]) or r[51] or r[0] & (0xC4 if R >= 7 else 0xFC)), a, n)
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
        lim = {a: (m.auth(a).request_limit, m.auth(a).limit_next, m.auth(a).cycle_requests, m.ledger(a).cycles_closed) for a in range(p.A)}
        if R >= 5:
            for a in range(p.A):
                for old in c.limits:
                    (l0, n0, q0, c0), (l1, n1, q1, c1) = old[a], lim[a]
                    need('VL4', (l0 == 0 or (l1 != 0 if R >= 24 else l1 == l0)) and n1 >= n0 and (c1 != c0 or q1 >= q0), a)
        if R >= 24: c.changes(m, need)
        c.limits = [lim]                                    # >= and 'does not change' are transitive but for the count within one cycle, which only two neighbours can break
        snap = ([(m.ledger(a).cycles_closed, m.ledger(a).past_due) for a in range(p.A)],
                [m.approval(a, n).state for a in range(p.A) for n in range(p.N)],
                {i: m.slot(i).raw() for i in range(1 + 2 * p.A, 1 + 2 * p.A + p.A * C) if m.slot(i).status == 1},
                [m.approval(a, n).settled_s for a in range(p.A) for n in range(p.N)],
                [(q.legs, q.parts, q.flags, q.clearing_amount, q.reversed_amount, q.posted) for a in range(p.A) for n in range(p.N) for q in [m.approval(a, n)]])
        if c.prev:
            o = c.prev[-1]
            for x, y in zip(o[1], snap[1]): need('V18', x == y or (x, y) in ((0, 1), (0, 2), (0, 3), (1, 2)) + (((0, 4), (1, 4)) if R >= 4 else ()) + (((0, 5), (1, 5)) if R >= 7 else ()))
            for i, b in o[2].items(): need('V18', snap[2].get(i) == b, i)
            if R >= 4:
                for x, y, sx, sy in zip(o[1], snap[1], o[3], snap[3]):
                    if x == 1 and y == 4: need('V29', sy - sx >= p.HOLD_DAYS * 86400)
                    if x == 1 and y == 1: need('V30', sx == sy)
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
        if q.state == 5: need('VP2', L & 1 and q.response == 1 and q.reversed_amount >= q.request_amount and q.flags == (6 if q.posted else 0), a, n)
        if q.state == 2 and not q.flags & 1: need('VP3', L & 8 or q.posted >= st, a, n)
        if m.clean:
            if q.state == 1: need('VP4', not L & 8 and q.hold == q.request_amount - q.reversed_amount - q.posted, a, n)
            need('VP5', q.posted == q.clearing_amount, a, n)
            if q.state in (2, 4, 5) and not q.flags & 1 and q.posted > st: need('VP6', q.flags & 2, a, n)
        first = {}; last = 0
        for no, more, x, t in m.part_seen.get(q.o, []):
            if no not in first: first[no] = (more, x); last = t
        fin = sum(1 for f in first.values() if f[0] == 0)
        need('VP8', q.parts == sum(1 << i for i in first) and q.clearing_amount == sum(f[1] for f in first.values()) and q.clearing_s == last and bool(L & 8) == (fin >= 1) and bool(L & 16) == (fin >= 2) and q.reversed_amount == max(m.rev_seen.get(q.o, [0])), a, n)
    def limit(c, m, a, s, l, aps, need):
        """VL1, VL2, VL3 and VL5 of mid-year-rule-design 7."""
        L, q, nx = s.request_limit, s.cycle_requests, s.limit_next
        need('VL1', L != 0 or (q == 0 and nx == 0), a)
        if m.R >= 24: L2 = max([L] + [x.old_value for x in (m.change(a, j) for j in range(m.Q)) if x.kind == 2 and x.state == 1])       # CHANGE-053
        need('VL2', q <= (L2 if m.R >= 24 else L) and q <= nx and nx <= s.window_next, a)
        five = [n for n, x in enumerate(aps) if x.response == 5] + [s.window_base + j for j in range(16) if s.decision_log >> 4 * j & 15 == 5]
        for n in five: need('VL3', L != 0 and s.status == 1 and n < nx, a, n)
        if m.R >= 24: return
        value, legs = m.limit_seen.get(a, (None, [])); hi = -1; count = 0; now = m.closes_seen.get(a, 0)
        for n, at in legs:
            if n > hi: hi = n; count += at == now
        need('VL5', L == (value or 0) and nx == hi + 1 and q == min(L, count), a)
    def changes(c, m, need):
        """VG1 to VG7, and VL5 in version 24 (CHANGE-046 to 055), from the bytes and from the ghost log of records and TICKs."""
        p, w, Q, N = m.p, m.world, m.Q, m.p.N; now = []
        for a in range(p.A):
            s = m.auth(a); cs = [m.change(a, j) for j in range(Q)]; now.append((s.status, s.credit_limit, s.request_limit, [x.raw() for x in cs]))
            for j, x in enumerate(cs):
                r = x.raw(); U = lambda i, n: int.from_bytes(r[i:i + n], 'little')
                need('V13', not (any(r[2:4]) or any(r[8:12]) or any(r[16:40]) or any(r[49:52]) or any(r[62:])), a, j)
                if not r[0] & 1: need('VG1', not any(r), a, j); continue
                k, v, st, d, old, h = r[1], x.value, r[48], x.day, x.old_value, x.held_before
                need('VG1', r[0] < 4 and (k == 1 and v <= 99999999 and old <= 99999999 or k == 2 and 1 <= v <= 65535 and old <= 65535) and st <= 3 and (s.status or st == 0), a, j)
                need('VG1', (d == 0) if st == 0 else p.START_DAY - 1 <= d <= p.START_DAY + w.days_closed, a, j, 'day')
                need('VG1', (st == 1 or old == h == 0) and 0 <= h <= N * 99999999 and (k == 1 or h == 0), a, j, 'old')
                need('VG1', x.next_request <= (s.window_next if st == 1 and k == 1 else 0), a, j, 'next')          # CHANGE-071
                if m.clean and s.status == 1: need('VG2', st != 0, a, j)
            for k, term in ((1, s.credit_limit), (2, s.request_limit)):
                ap = [j for j, x in enumerate(cs) if x.kind == k and x.state == 1]
                if ap: need('VG3', term == cs[ap[-1]].value, a, k)
                for i, j in zip(ap, ap[1:]): need('VG3', cs[j].old_value == cs[i].value and cs[j].day >= cs[i].day, a, j); need('VG3', k == 2 or cs[j].next_request >= cs[i].next_request, a, j)          # CHANGE-072
                for j, x in enumerate(cs):
                    if x.kind == k and x.state == 2: need('VG3', any(i > j for i in ap), a, j)
            top = -1
            for j, x in enumerate(cs):
                if x.state in (1, 2): need('VG4', sum(not y.legs & 1 for y in cs[top + 1:j]) <= 2, a, j); top = j
            for old in c.tabs:
                st0, cr0, rq0, raws = old[a]
                for j, (u, v) in enumerate(zip(raws, now[a][3])):
                    need('VG5', u[0] & ~v[0] == 0 and (not u[0] & 1 or u[1:16] == v[1:16]) and (not u[48] or u[40:] == v[40:]), a, j)
                for k, v0, v1, on in ((1, cr0, s.credit_limit, st0 == 1), (2, rq0, s.request_limit, rq0 != 0)):
                    if not on: continue
                    since = [j for j, x in enumerate(cs) if x.kind == k and x.state == 1 and raws[j][48] != 1]
                    need('VG6', (cs[since[0]].old_value if since else v1) == v0, a, k)
        c.tabs.append(now)
        if len(c.tabs) > 6: c.tabs.pop(1)
        # VG7 and VL5: a replay with dictionaries, no slot read
        st = [dict(open=False, term={1: 0, 2: 0}, put={}, two=set(), out={}, cnt=0, nx=0, closes=0, top=0) for _ in range(p.A)]; last = m.START_NS
        for e in m.change_log:
            if e[0] == 't':
                S = e[1]
                for a, z in enumerate(st):
                    if e[2][a] != z['closes']: z['closes'] = e[2][a]; z['cnt'] = 0
                    if not z['open']: continue
                    ok = {j for j, o in z['out'].items() if o[0] in (1, 2)}; fresh = []
                    for j in sorted(set(z['put']) - set(z['out'])):
                        t = max(ok, default=-1)
                        if len([i for i in range(t + 1, j) if i not in z['put']]) > 2: z['out'][j] = (3, (S - 1) // DAY_NS, 0)
                        else: ok.add(j); fresh.append(j)
                    for k in (1, 2):
                        f = [j for j in fresh if z['put'][j][0] == k]
                        if not f: continue
                        for j in f: z['out'][j] = (2, (S - 1) // DAY_NS, 0)
                        if all(i < f[-1] for i, o in z['out'].items() if o[0] == 1 and z['put'][i][0] == k): z['out'][f[-1]] = (1, (S - 1) // DAY_NS, z['term'][k], z['top'] if k == 1 else 0); z['term'][k] = z['put'][f[-1]][1]
                continue
            z = st[e[1]]
            if e[0] == 'r': z['top'] = max(z['top'], e[2] + 1)
            if e[0] == 'o' and not z['open']: z['open'] = True; z['term'][1] = e[2]
            elif e[0] == 'l' and z['term'][2] == 0: z['term'][2] = e[2]
            elif e[0] == 'r' and z['term'][2] not in (0, 65535) and e[2] >= z['nx']: z['nx'] = e[2] + 1; z['cnt'] += z['cnt'] < z['term'][2]
            elif e[0] == 'c':
                if e[2] not in z['put']: z['put'][e[2]] = e[3:]
                elif z['put'][e[2]][:2] != e[3:5]: z['two'].add(e[2])
        for a, z in enumerate(st):
            for j in range(Q):
                x = m.change(a, j); g = (x.legs, x.kind, x.value, x.change_s, x.state, x.day, x.old_value, x.next_request)
                if j not in z['put']: h = (0,) * 8
                else: h = (1 | 2 * (j in z['two']), *z['put'][j], *(z['out'].get(j, (0, 0, 0)) + (0,))[:4])
                need('VG7', g == h, a, j)
            s = m.auth(a); need('VL5', (s.request_limit, s.cycle_requests, s.limit_next) == (z['term'][2], z['cnt'], z['nx']), a)
