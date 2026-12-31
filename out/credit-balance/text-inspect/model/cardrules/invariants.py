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
            al = [m.refund(a, i) for i in range(m.F)]; rs = [r for r in al if r.state == 1]; ps = [q for q in (m.pay(a, y) for y in range(1, p.Y)) if q.state] if R >= 14 else []
            back = lambda j: sum(r.refund_amount for r in al if r.state and r.credited_cycle == j) - sum(r.take_back_amount for r in al if r.state == 2 and r.taken_back_cycle == j) - sum(q.amount for q in ps if q.cycle == j)
            need('V2', l.posted_balance == sum(q.amount for q in ps) - sum(r.refund_amount for r in rs) + sum(q.posted for q in aps) - cp + cf - sum(map(pay, st[:k])) + sum(map(fee, st[:k])), a)
            need('V3', cc <= C, a)
            for j in range(k):
                t = st[j]; pb = st[j - 1].new_balance if j else 0
                need('V3', t.status == 1 and t.cycle_index == j and t.previous_balance == pb and t.new_balance == pb + t.purchases - pay(t) + fee(t) - back(j), a, j)
            need('V4', l.posted_balance == (st[k - 1].new_balance if k else 0) + l.cycle_purchases - cp + cf - back(k), a)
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
                r = q.raw(); need('V13', not (r[1] or any(r[(36 if R >= 9 else 32 if R >= 7 else 24):48]) or (r[51] and R < 9) or r[0] & (0xC4 if R >= 7 else 0xFC)), a, n)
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
                tst = lambda j: m.required(a, j, late_too=False)       # the tested amount, REFUND-066
                for j in range(k):
                    z = st[j]
                    if j + 1 < k: mark, cred, tested = st[j + 1].flags & 1, st[j + 1].payments, z.due_day < st[j + 1].closing_day
                    else: mark, cred, tested = l.past_due, l.cycle_payments, z.due_day < p.START_DAY + w.days_closed
                    need('V20', not mark or (tested and tst(j) > 0), a, j)
                    need('V20', not (tested and cred < tst(j)) or mark == 1, a, j)
                if k and w.last_settle_ns == (st[k - 1].due_day + 1) * DAY_NS:
                    need('V20', (l.past_due == 1) == (l.cycle_payments < tst(k - 1)), a, 'due')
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
                    return min(amt, tst(j - 1))
                for j in range(k): need('V24', st[j].late_fee == (0 if j == 0 or not st[j].flags & 1 else v24(j)), a, j)
                need('V25', l.cycle_late_fee == (0 if cc == 0 or l.past_due != 1 else v24(k)), a)
        need('V17', sorted(ids) == sorted(eg))
        if R >= 7:                                             # LIFE-097, 098 from the postings themselves
            prev = {}
            for a, cy, step, pu, cnt in m.closed_at:
                got = [d for t, b, o, d in m.posts if b == a and prev.get(a, 0) < t <= step]
                need('LIFE-097', pu == sum(got), a, cy); need('LIFE-098', cnt == len(got), a, cy); prev[a] = step
        if R >= 9: c.refunds(m, need)
        if R >= 14: c.credit(m, need)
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
    prev9 = None; prev14 = None
    def credit(c, m, need):
        """VC1 to VC12, PAYOUT-081 to 092."""
        p, w = m.p, m.world; last = w.last_settle_ns; DC = w.days_closed; START = p.START_DAY; snap = {}
        for a in range(p.A):
            s, l, q = m.auth(a), m.ledger(a), m.place(a); b = q.raw(); cc = l.cycles_closed
            al = [m.refund(a, k) for k in range(m.F)]
            need('VC1', q.legs <= 1 and (q.legs or not q.request_s) and q.state <= q.legs and (START - 1 <= q.received_day <= (last - 1) // DAY_NS if q.state else q.received_day == 0) and not (any(b[1:4]) or any(b[8:48]) or any(b[49:52]) or any(b[60:])), a, 0)
            pays = []
            for y in range(1, p.Y):
                t = m.pay(a, y); b = t.raw(); aged = y > p.Ya
                if not any(b): continue
                need('VC1', t.state == 1 and t.marks <= (0 if aged else 1) and 1 <= t.amount <= (65535 + p.F) * 99999999 and t.cycle <= cc and START <= t.day <= START + DC - 1 and not any(b[:48]) and b[51] == 0, a, y)
                pays.append((aged, y, t)); snap[a, 'p', y] = b
                need('VC2', y == (1 + p.Ya + t.cycle // p.PC if aged else 1 + (t.day - START) // (p.PD + 1)), a, y)
                j = t.cycle
                need('VC2', (not 1 <= j <= m.C or t.day > m.statement(a, j - 1).closing_day) and (j >= cc or t.day <= m.statement(a, j).closing_day), a, y)
                if aged: need('VC3', j < cc and m.statement(a, j).closing_day == t.day and m.statement(a, j).new_balance == 0 and all(m.statement(a, i).new_balance < 0 for i in range(j - p.PC + 1, j)) and j >= p.PC - 1, a, y)
                elif last == (t.day + 1) * DAY_NS: free = s.credit_limit - l.confirmed_holds; need('VC5', l.posted_balance == min(0, free) and bool(t.marks & 1) == (free < 0), a, y)
            asked = [t for g, y, t in pays if not g]; agd = [t for g, y, t in pays if g]
            for u, v in zip(asked, asked[1:]): need('VC2', v.day - u.day > p.PD, a)
            for u, v in zip(agd, agd[1:]): need('VC2', v.cycle - u.cycle >= p.PC, a)
            if q.state == 1: need('VC4', max(START, q.received_day + p.PD) >= START + DC, a)
            if m.clean: need('VC4', not (q.legs & 1 and not q.state) and not any(r.legs & 2 and r.state != 2 for r in al), a, 'clean')
            if p.PC and s.status == 1 and p.PC <= cc and last == (m.statement(a, cc - 1).closing_day + 1) * DAY_NS:
                need('VC6', not all(m.statement(a, j).new_balance < 0 for j in range(cc - p.PC, cc)) or l.confirmed_holds > s.credit_limit, a)
            for k, r in enumerate(al):
                if not r.legs & 2 and not r.marks & 8: need('VC7', not (r.reason or r.take_back_s or r.take_back_amount), a, k)
                else: need('VC7', 1 <= r.take_back_amount <= 99999999, a, k)
                if r.state == 2:
                    need('VC7', r.legs == 3 and r.reason in (1, 2, 3) and r.take_back_amount == r.refund_amount and not r.marks & 16 and r.taken_back_day - r.credited_day in (0, 1) and r.taken_back_cycle - r.credited_cycle in (0, 1) and r.taken_back_cycle <= cc, a, k)
                    snap[a, 'r', k] = r.raw()
                else: need('VC7', not (r.taken_back_cycle or r.taken_back_day), a, k)
                if r.state == 1:
                    if any(t.day >= r.credited_day for _, _, t in pays): need('VC8', r.marks & 16, a, k)
                    if not pays: need('VC8', not r.marks & 16, a, k)
                seen = m.takes.get(p.refund(a, k), []); t3 = r.reason, r.take_back_s, r.take_back_amount
                need('VC11', t3 in seen if seen else t3 == (0, 0, 0), a, k)
            if w.recon_breaks == 0:
                fees = l.cycle_late_fee + sum(m.statement(a, j).late_fee for j in range(m.C))
                need('VC9', l.posted_balance + l.confirmed_holds - s.credit_limit <= sum(z.posted for z in (m.approval(a, n) for n in range(p.N)) if z.flags) + fees, a)
            # VC11 for the request place, from the requests and the TICKs alone
            legs = rs = st = rd = en = 0; asks = list(m.asks.get(p.payout(a, 0), []))
            for step, S, prev in m.tickday + [(None, None, None)]:
                while asks and (step is None or asks[0][0] < step):
                    _, t = asks.pop(0)
                    if not legs: legs = 1; rs = t
                if step is None: break
                if legs and not st: st = 1; rd = (S - 1) // DAY_NS
                if st and max(prev // DAY_NS, rd + p.PD) < S // DAY_NS: legs = rs = st = rd = 0; en += 1
            need('VC11', (q.legs, q.request_s, q.state, q.received_day, q.ended) == (legs, rs, st, rd, en), a)
            snap[a, 'e'] = q.ended
            need('VC12', sum(t.amount for _, _, t in pays) <= sum(m.statement(a, j).payments for j in range(m.C)) + l.cycle_payments + sum(r.refund_amount for r in al if r.state == 1), a)
        if c.prev14 is not None:
            for k, v in c.prev14.items(): need('VC10', snap[k] >= v if k[1] == 'e' else snap.get(k) == v, k)
        c.prev14 = snap
    def refunds(c, m, need):
        """VR1 to VR8, REFUND-068 to 075; and 076, 077 where the caller says so."""
        p, w = m.p, m.world; pd = w.last_settle_ns
        for a in range(p.A):
            l = m.ledger(a); cc = l.cycles_closed; rs = [m.refund(a, k) for k in range(m.F)]; aps = [m.approval(a, n) for n in range(p.N)]
            for k, r in enumerate(rs):
                b = r.raw(); need('V13', not (any(b[2:4]) or any(b[28:48])) if m.R >= 14 else not (any(b[1:4]) or any(b[20:48]) or b[51] or any(b[60:])), 'refund', a, k)
                if m.R >= 14: b = bytearray(b); t14 = b[0], b[49]; b[0] &= 1; b[1] = 0; b[20:28] = bytes(8); b[49] &= 7; b[51] = 0; b[60:64] = bytes(4); need('VR1', t14[0] <= 3 and t14[1] < 32 and (t14[0] & 1 or not t14[1] & 16) and (r.state or not t14[1] & 16), a, k, '14')
                if not r.legs & 1: need('VR1', not any(b), a, k)
                else:
                    i = r.approval_slot
                    need('VR1', r.legs & 1 and (m.R >= 14 or r.legs == 1) and 1 <= r.refund_amount <= 99999999 and (i == 0 or p.approval(a, 0) <= i < p.approval(a, 0) + p.N) and r.state in ((0, 1, 2) if m.R >= 14 else (0, 1)) and (r.state or not any(b[49:60])) and b[49] < 8 and r.marks & 3 != 3 and r.new_part <= r.refund_amount and r.credited_cycle <= cc, a, k)
                    if r.state: need('VR1', p.START_DAY - 1 <= r.credited_day <= (pd - 1) // DAY_NS, a, k, 'day')
                if m.clean: need('VR6', not (r.legs & 1 and not r.state), a, k)
                seen = m.refunds_seen.get(p.refund(a, k))
                need('VR8', (r.legs & 1, r.approval_slot, r.refund_amount, r.refund_s, r.merchant) == ((1,) + seen if seen else (0,) * 5), a, k)
            sm = lambda cy: sum(q.last_cycle_posted for q in aps if q.last_cycle == cy)
            need('VR2', l.cycle_purchases == sm(cc), a)
            for j in range(min(cc, m.C)): need('VR2', sm(j) <= m.statement(a, j).purchases, a, j)
            for q in aps: need('VR2', q.last_cycle <= cc and q.last_cycle_posted <= q.posted and (q.last_cycle_posted == 0) == (q.posted == 0), a)
            cr = [r for r in rs if r.state == 1]
            for r in cr:
                if r.approval_slot == 0 or r.marks & 2: need('VR3', r.new_part == 0, a)
                if r.approval_slot == 0: need('VR4', not r.marks & 3, a)
                elif m.slot(r.approval_slot).posted == 0: need('VR4', r.marks & 2, a)
                if r.marks & 4: need('VR4', r.credited_cycle >= 1 and r.credited_day > m.statement(a, r.credited_cycle - 1).due_day, a)
            for q in aps:
                mine = [r for r in cr if r.approval_slot == q.o // 64]
                need('VR3', sum(r.new_part for r in mine) <= q.posted, a)
                for cy in {r.credited_cycle for r in mine}:
                    t = sum(r.new_part for r in mine if r.credited_cycle == cy)
                    if cy == q.last_cycle: need('VR3', t <= q.last_cycle_posted, a, cy)
                    if cy > q.last_cycle: need('VR3', t == 0, a, cy)
                if sum(r.refund_amount for r in mine) > q.posted: need('VR4', any(r.marks & 3 for r in mine), a)
            if l.cycle_late_fee and cc and pd == (m.statement(a, min(cc, m.C) - 1).due_day + 1) * DAY_NS: need('VR5', l.posted_balance > l.cycle_late_fee, a)
        snap = ([m.refund(a, k).raw() for a in range(p.A) for k in range(m.F)], [m.approval(a, n).last_cycle for a in range(p.A) for n in range(p.N)])
        if c.prev9:
            for x, y in zip(c.prev9[0], snap[0]): need('VR7', (x[0] & 1 == 0 or (y[0] & 1 and x[4:20] == y[4:20])) and (x[48] == 0 or x == y if m.R < 14 else x[48] == 0 or (x[50] == y[50] and x[52:60] == y[52:60] and (x[49] ^ y[49]) & 7 == 0 and y[48] >= x[48] and x[49] & ~y[49] == 0)))
            need('VR7', all(x <= y for x, y in zip(c.prev9[1], snap[1])))
        c.prev9 = snap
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
        need('VL2', q <= L and q <= nx and nx <= s.window_next, a)
        five = [n for n, x in enumerate(aps) if x.response == 5] + [s.window_base + j for j in range(16) if s.decision_log >> 4 * j & 15 == 5]
        for n in five: need('VL3', L != 0 and s.status == 1 and n < nx, a, n)
        value, legs = m.limit_seen.get(a, (None, [])); hi = -1; count = 0; now = m.closes_seen.get(a, 0)
        for n, at in legs:
            if n > hi: hi = n; count += at == now
        need('VL5', L == (value or 0) and nx == hi + 1 and q == min(L, count), a)
