import re
f='cardrules/model.py'; s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r("HOLD_DAYS: int = None\n","HOLD_DAYS: int = None; F: int = 0\n")
r("    def __post_init__(self): self._C","    def refund(self, a, k): return 1 + self.A * (2 + self._C + self.N) + a * self.F + k\n    def slots(self, R): return self.slot_count + (self.A * self.F if R >= 9 else 0)      # REFUND-008; F is not read below 9 (REFUND-006)\n    def __post_init__(self): self._C")
r("flags=(50,'B'), hold=","flags=(50,'B'), last_cycle_posted=(32,'I'), last_cycle=(51,'B'), hold=")
r("settled_s=(60,'I')),\n","settled_s=(60,'I')),\n 'REFUND': dict(legs=(0,'B'), approval_slot=(4,'I'), refund_amount=(8,'I'), refund_s=(12,'I'), merchant=(16,'I'), state=(48,'B'), marks=(49,'B'), credited_cycle=(50,'B'), credited_day=(52,'I'), new_part=(56,'I')),\n")
r("(1, 2, 3, 4, 5, 7): raise","(1, 2, 3, 4, 5, 7, 9): raise")
r("        if p.slot_count > 2 ** 32 - 1: raise","        if R >= 9 and not 0 <= p.F <= 65535: raise Refused('F')              # REFUND-001\n        m.F = p.F if R >= 9 else 0; m.slot_count = p.slots(R)\n        if m.slot_count > 2 ** 32 - 1: raise")
r("m.table = bytearray(p.slot_count * 64)","m.table = bytearray(m.slot_count * 64 if m.slot_count < 1 << 22 else 0)")
r("m.clean = True; m.renewed","m.refunds_seen = {}; m.clean = True; m.renewed")
r("+ p.A * m.C else 'APPROVAL'","+ p.A * m.C else 'APPROVAL' if i < p.slot_count else 'REFUND'")
r("    def stored(m, ts)","    def refund(m, a, k): return Slot(m.table, m.p.refund(a, k), 'REFUND', m.R)\n    def stored(m, ts)")
r("domain >= m.p.slot_count","domain >= m.slot_count")
r("else (1, 2, 3, 4, 5, 6, 8))","else (1, 2, 3, 4, 5, 6, 8) if m.R < 9 else (1, 2, 3, 4, 5, 6, 8, 11))")
r("8: 'APPROVAL'}[cat]","8: 'APPROVAL', 11: 'REFUND'}[cat]")
r("            elif cat == 5:\n","            elif cat == 11:                                     # REFUND-012 to 015\n                own = (domain - m.p.refund(0, 0)) // m.F; ap = second - m.p.approval(0, 0)\n                ok = acct == 1 + own and (second == 0 or 0 <= ap < m.p.A * m.p.N and ap // m.p.N == own) and not any(pl[16:])\n            elif cat == 5:\n")
r("        elif cat == 6: m._limit_set","        elif cat == 11: m._refund_in(domain, second, prim, m.stored(ts), struct.unpack_from('<I', pl, 8)[0])\n        elif cat == 6: m._limit_set")
r("    def _open(m, a, limit, cyc):",'''    # ---- version 9: refunds-design 6 and 7 ----
    def _refund_in(m, dom_, ap, x, t, merchant):
        m.refunds_seen.setdefault(dom_, (ap, x, t, merchant))         # ghost for VR8
        s = m.slot(dom_)
        if s.legs & 1: return
        s.legs = 1; s.approval_slot = ap; s.refund_amount = x; s.refund_s = t; s.merchant = merchant
    def _credit(m, a, S, p):
        """REFUND-034 to 045, account a, after its payments and before the first closed day."""
        l = m.ledger(a); cyc = l.cycles_closed; done = [r for r in (m.refund(a, k) for k in range(m.F)) if r.state == 1]
        for k in range(m.F):
            r = m.refund(a, k)
            if not r.legs & 1 or r.state: continue
            x = r.refund_amount; new = marks = 0
            if r.approval_slot:
                q = m.slot(r.approval_slot); same = [d for d in done if d.approval_slot == r.approval_slot]
                T = sum(d.refund_amount for d in same); Tn = sum(d.new_part for d in same if d.credited_cycle == cyc)
                late = q.last_cycle_posted if q.last_cycle == cyc else 0; early = q.posted - late
                new = max(0, min(late - Tn, x - max(0, early - (T - Tn))))
                if q.posted == 0: marks |= 2
                elif q.posted < T + x: marks |= 1
            if 1 <= cyc <= m.C and m.statement(a, cyc - 1).due_day < p // DAY_NS: marks |= 4
            l.posted_balance -= x
            r.state = 1; r.credited_cycle = cyc; r.credited_day = (S - 1) // DAY_NS; r.new_part = new; r.marks = marks
            done.append(r)
    def left(m, a, c, late_too=True):
        """What is left of statement(a, c): the refunds credited in cycle c + 1 less their new parts."""
        old = 0
        for k in range(m.F):
            r = m.refund(a, k)
            if r.state == 1 and r.credited_cycle == c + 1 and (late_too or not r.marks & 4): old += r.refund_amount - r.new_part
        return max(0, m.statement(a, c).new_balance - old)
    def required(m, a, c, late_too=True):
        z = m.statement(a, c)
        return z.minimum_due if m.R < 9 else min(z.minimum_due, m.left(a, c, late_too))
    def _open(m, a, limit, cyc):''')
r("l.payments_window = 0\n        days","l.payments_window = 0\n            if R >= 9: m._credit(a, S, p)\n        days")
r("            m.posts.append(","            if m.R >= 9:                                              # REFUND-030 to 032\n                q.last_cycle_posted = d + (q.last_cycle_posted if q.last_cycle == l.cycles_closed else 0); q.last_cycle = l.cycles_closed\n            m.posts.append(")
r("m.p.LATE_FEE_FIRST, z.minimum_due)","m.p.LATE_FEE_FIRST, m.required(a, v - 1))")
r("z.due_day == d and l.cycle_payments < z.minimum_due:","z.due_day == d and l.cycle_payments < m.required(a, v - 1):")
r("q.egress, q.dead, q.payments_seen","q.refunds_seen = m.refunds_seen; q.egress, q.dead, q.payments_seen")
open(f,'w').write(s)
f='cardrules/records.py'; s=open(f).read()
s+='''
def refund(p, a, k, ts, amount, approval=0, account_slot=None, slot=None, merchant=0, mcc=0, issuer=None, seq=0, cat=11, tail=b''):
    """approval: a slot id, 0 for none."""
    return pack(seq, ts, p.refund(a, k) if slot is None else slot, cat, 1, 0xA0, amount,
                struct.pack('<IIIHH', p.auth(a) if account_slot is None else account_slot, approval, merchant, mcc, issuer if issuer is not None else 1 + a % p.I) + tail)
'''
open(f,'w').write(s)
f='cardrules/invariants.py'; s=open(f).read()
r("            need('V2', l.posted_balance == sum(","            rs = [r for r in (m.refund(a, i) for i in range(m.F)) if r.state == 1]; back = lambda j: sum(r.refund_amount for r in rs if r.credited_cycle == j)\n            need('V2', l.posted_balance == - sum(r.refund_amount for r in rs) + sum(")
r("t.purchases - pay(t) + fee(t), a, j)","t.purchases - pay(t) + fee(t) - back(j), a, j)")
r("+ l.cycle_purchases - cp + cf, a)","+ l.cycle_purchases - cp + cf - back(k), a)")
r("r = q.raw(); need('V13', not (r[1] or any(r[(32 if R >= 7 else 24):48]) or r[51] or","r = q.raw(); need('V13', not (r[1] or any(r[(36 if R >= 9 else 32 if R >= 7 else 24):48]) or (r[51] and R < 9) or")
r("                for j in range(k):\n                    z = st[j]\n","                tst = lambda j: m.required(a, j, late_too=False)       # the tested amount, REFUND-066\n                for j in range(k):\n                    z = st[j]\n")
r("(tested and z.minimum_due > 0)","(tested and tst(j) > 0)"); r("cred < z.minimum_due)","cred < tst(j))"); r("l.cycle_payments < st[k - 1].minimum_due)","l.cycle_payments < tst(k - 1))")
r("return min(amt, st[j - 1].minimum_due)","return min(amt, tst(j - 1))")
r("        lim = {a:","        if R >= 9: c.refunds(m, need)\n        lim = {a:")
r("    def parts(c, m, q, a, n, st, need):",'''    prev9 = None
    def refunds(c, m, need):
        """VR1 to VR8, REFUND-068 to 075; and 076, 077 where the caller says so."""
        p, w = m.p, m.world; pd = w.last_settle_ns
        for a in range(p.A):
            l = m.ledger(a); cc = l.cycles_closed; rs = [m.refund(a, k) for k in range(m.F)]; aps = [m.approval(a, n) for n in range(p.N)]
            for k, r in enumerate(rs):
                b = r.raw(); need('V13', not (any(b[1:4]) or any(b[20:48]) or b[51] or any(b[60:])), 'refund', a, k)
                if not r.legs & 1: need('VR1', not any(b), a, k)
                else:
                    i = r.approval_slot
                    need('VR1', r.legs == 1 and 1 <= r.refund_amount <= 99999999 and (i == 0 or p.approval(a, 0) <= i < p.approval(a, 0) + p.N) and r.state in (0, 1) and (r.state or not any(b[49:60])) and r.marks < 8 and r.marks & 3 != 3 and r.new_part <= r.refund_amount and r.credited_cycle <= cc, a, k)
                    if r.state: need('VR1', p.START_DAY - 1 <= r.credited_day <= (pd - 1) // DAY_NS, a, k, 'day')
                if m.clean: need('VR6', not (r.legs and not r.state), a, k)
                seen = m.refunds_seen.get(p.refund(a, k))
                need('VR8', (r.legs, r.approval_slot, r.refund_amount, r.refund_s, r.merchant) == ((1,) + seen if seen else (0,) * 5), a, k)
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
            for x, y in zip(c.prev9[0], snap[0]): need('VR7', (x[0] == 0 or x[:20] == y[:20]) and (x[48] == 0 or x == y))
            need('VR7', all(x <= y for x, y in zip(c.prev9[1], snap[1])))
        c.prev9 = snap
    def parts(c, m, q, a, n, st, need):''')
open(f,'w').write(s)
