"""How the model of version 9 became this one (run once on a copy of out/v9/text-inspect/model)."""
import re
f='cardrules/model.py'; s=open(f).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1,(a,s.count(a)); s=s.replace(a,b,n)
sub("HOLD_DAYS: int = None; F: int = 0","HOLD_DAYS: int = None; F: int = 0; PD: int = 5; PC: int = 6")
sub("    def slots(self, R): return self.slot_count + (self.A * self.F if R >= 9 else 0)","""    @property
    def Ya(self): return -(-self.DAYS // (self.PD + 1))                            # PAYOUT-008
    @property
    def Yg(self): return -(-self._C // self.PC) if self.PC else 0
    @property
    def Y(self): return 1 + self.Ya + self.Yg
    def payout(self, a, y): return 1 + self.A * (2 + self._C + self.N + self.F) + a * self.Y + y      # PAYOUT-009
    def slots(self, R): return self.slot_count + (self.A * self.F if R >= 9 else 0) + (self.A * self.Y if R >= 14 else 0)""")
sub(" 'REFUND': dict(legs=(0,'B'),"," 'PLACE': dict(legs=(0,'B'), request_s=(4,'I'), state=(48,'B'), received_day=(52,'I'), ended=(56,'I')),\n 'PAYOUT': dict(state=(48,'B'), marks=(49,'B'), cycle=(50,'B'), day=(52,'I'), amount=(56,'Q')),\n 'REFUND': dict(reason=(1,'B'), take_back_s=(20,'I'), take_back_amount=(24,'I'), taken_back_cycle=(51,'B'), taken_back_day=(60,'I'), legs=(0,'B'),")
sub("if R not in (1, 2, 3, 4, 5, 7, 9)","if R not in (1, 2, 3, 4, 5, 7, 9, 14)")
sub("        m.F = p.F if R >= 9 else 0;","        if R >= 14 and not (0 <= p.PD <= 6 and (p.PC == 0 or 2 <= p.PC <= 255)): raise Refused('payout')      # PAYOUT-001, 002\n        m.F = p.F if R >= 9 else 0;")
sub("else 'APPROVAL' if i < p.slot_count else 'REFUND'\n","else 'APPROVAL' if i < p.slot_count else 'REFUND' if i < p.slot_count + p.A * m.F else 'PLACE' if (i - p.payout(0, 0)) % p.Y == 0 else 'PAYOUT'\n")
sub("    def stored(m, ts):","""    def place(m, a): return Slot(m.table, m.p.payout(a, 0), 'PLACE', m.R)
    def pay(m, a, y): return Slot(m.table, m.p.payout(a, y), 'PAYOUT', m.R)       # y from 1
    def stored(m, ts):""")
sub("else (1, 2, 3, 4, 5, 6, 8, 11))","else (1, 2, 3, 4, 5, 6, 8, 11) if m.R < 14 else (1, 2, 3, 4, 5, 6, 8, 11, 14, 15))")
sub("11: 'REFUND'}[cat]","11: 'REFUND', 14: 'PLACE', 15: 'REFUND'}[cat]")
sub("            elif cat == 5:\n","""            elif cat == 14: ok = acct == 1 + (domain - m.p.payout(0, 0)) // m.p.Y and prim == 1 and not any(pl[4:])      # PAYOUT-012 to 015
            elif cat == 15: ok = acct == 1 + (domain - m.p.refund(0, 0)) // m.F and not any(pl[5:])                       # PAYOUT-016 to 018
            elif cat == 5:\n""")
sub("        elif cat == 6: m._limit_set(domain - 1, prim)\n","""        elif cat == 6: m._limit_set(domain - 1, prim)
        elif cat == 14:                                           # PAYOUT-029, 030
            q = m.slot(domain); m.asks.setdefault(domain, []).append((m.steps, m.stored(ts)))
            if not q.legs & 1: q.legs = 1; q.request_s = m.stored(ts)
        elif cat == 15:                                           # PAYOUT-031, 032
            q = m.slot(domain); m.takes.setdefault(domain, []).append((pl[4], m.stored(ts), prim))
            if not q.legs & 2: q.legs |= 2; q.reason = pl[4]; q.take_back_s = m.stored(ts); q.take_back_amount = prim
""")
sub("m.renewed = {}; m.confirmed_ns = {}\n","m.renewed = {}; m.confirmed_ns = {}\n        m.asks = {}; m.takes = {}; m.tickday = []; m.noted = []; m.mu14 = set(mutate)\n")
sub("        s.legs = 1; s.approval_slot = ap;","        s.legs |= 1; s.approval_slot = ap;")
sub("r.new_part = new; r.marks = marks\n","r.new_part = new; r.marks |= marks           # PAYOUT-045 keeps bit 3\n")
sub("            if R >= 9: m._credit(a, S, p)\n","""            if R >= 14:                                          # PAYOUT-047
                q = m.place(a)
                if q.legs & 1 and q.state == 0: q.state = 1; q.received_day = (S - 1) // DAY_NS
            if R >= 9: m._credit(a, S, p)
            if R >= 14: m._take_backs(a, S)
""")
sub("            for a in range(A): m._close(a, d, S // DAY_NS)","            if R >= 14:\n                for a in range(A): m._end_request(a, d)\n            for a in range(A): m._close(a, d, S // DAY_NS)")
sub("r.state == 1 and r.credited_cycle == c + 1 and (late_too","r.state and r.credited_cycle == c + 1 and (late_too")
sub("    def left(m, a, c, late_too=True):","""    # ---- version 14: credit-balance-design 7 ----
    def room(m, a): s, l = m.auth(a), m.ledger(a); return s.credit_limit - l.posted_balance - l.confirmed_holds
    def _take_backs(m, a, S):
        day = (S - 1) // DAY_NS; l = m.ledger(a)
        for k in range(m.F):
            r = m.refund(a, k)
            if not r.legs & 2 or r.state == 2: continue
            x = r.take_back_amount
            why = 'no refund' if r.state != 1 else 'amount' if x != r.refund_amount else 'reason' if r.reason not in (1, 2, 3) else 'late' if day > r.credited_day + 1 else 'paid' if r.marks & 16 else 'room' if m.room(a) - x < 0 else None
            m.noted.append(('take', a, k, day, why))
            if why: r.marks |= 8; r.legs &= ~2; continue
            l.posted_balance += x; r.state = 2; r.taken_back_cycle = l.cycles_closed; r.taken_back_day = day
    def _pay(m, a, q, d, x, held):
        l = m.ledger(a); q.state = 1; q.marks = held; q.cycle = l.cycles_closed; q.day = d; q.amount = x; l.posted_balance += x
        for k in range(m.F):
            r = m.refund(a, k)
            if r.state == 1: r.marks |= 16
        m.noted.append(('pay', a, d, x, held))
    def _end_request(m, a, d):
        q = m.place(a)
        if q.state != 1 or q.received_day + m.p.PD > d: return
        l = m.ledger(a); credit = max(0, -l.posted_balance); x = min(credit, m.room(a)) if m.auth(a).status == 1 else 0
        if x > 0:
            t = m.pay(a, 1 + (d - m.p.START_DAY) // (m.p.PD + 1))
            if t.state: return                                    # PAYOUT-061
            m._pay(a, t, d, x, int(x < credit))
        else: m.noted.append(('none', a, d, credit))
        q.legs = 0; q.request_s = 0; q.state = 0; q.received_day = 0; q.ended += 1
    def _aged(m, a, c, d):
        k = m.p.PC; l = m.ledger(a); cr = -l.posted_balance
        if not k or c < k - 1 or cr <= 0 or m.auth(a).status != 1 or any(m.statement(a, j).new_balance >= 0 for j in range(c - k + 1, c)): return
        if m.room(a) - cr < 0: m.noted.append(('off', a, d, cr)); return
        t = m.pay(a, 1 + m.p.Ya + c // k)
        if not t.state: m._pay(a, t, d, cr, 0)
    def left(m, a, c, late_too=True):""")
sub("        t = m.statement(a, c)\n        t.previous_balance","        if m.R >= 14: m._aged(a, c, d)\n        t = m.statement(a, c)\n        t.previous_balance")
sub("    q.refunds_seen = m.refunds_seen;","    q.asks, q.takes, q.tickday, q.noted = m.asks, m.takes, m.tickday, m.noted\n    q.refunds_seen = m.refunds_seen;")
sub("        m.steps += 1\n","        m.steps += 1; m.tickday.append((m.steps, S, p))\n")
open(f,'w').write(s)

f='cardrules/invariants.py'; s=open(f).read()
sub("rs = [r for r in (m.refund(a, i) for i in range(m.F)) if r.state == 1]; back = lambda j: sum(r.refund_amount for r in rs if r.credited_cycle == j)",
"""al = [m.refund(a, i) for i in range(m.F)]; rs = [r for r in al if r.state == 1]; ps = [q for q in (m.pay(a, y) for y in range(1, p.Y)) if q.state] if R >= 14 else []
            back = lambda j: sum(r.refund_amount for r in al if r.state and r.credited_cycle == j) - sum(r.take_back_amount for r in al if r.state == 2 and r.taken_back_cycle == j) - sum(q.amount for q in ps if q.cycle == j)""")
sub("need('V2', l.posted_balance == - sum","need('V2', l.posted_balance == sum(q.amount for q in ps) - sum")
sub("need('V13', not (any(b[1:4]) or any(b[20:48]) or b[51] or any(b[60:])), 'refund', a, k)","need('V13', not (any(b[2:4]) or any(b[28:48])) if m.R >= 14 else not (any(b[1:4]) or any(b[20:48]) or b[51] or any(b[60:])), 'refund', a, k)")
sub("                if not r.legs & 1: need('VR1', not any(b), a, k)\n","                if m.R >= 14: b = bytearray(b); t14 = b[0], b[49]; b[0] &= 1; b[1] = 0; b[20:28] = bytes(8); b[49] &= 7; b[51] = 0; b[60:64] = bytes(4); need('VR1', t14[0] <= 3 and t14[1] < 32 and (t14[0] & 1 or not t14[1] & 16) and (r.state or not t14[1] & 16), a, k, '14')\n                if not r.legs & 1: need('VR1', not any(b), a, k)\n")
sub("need('VR1', r.legs == 1 and","need('VR1', r.legs & 1 and (m.R >= 14 or r.legs == 1) and")
sub("r.state in (0, 1) and (r.state or not any(b[49:60])) and r.marks < 8 and","r.state in ((0, 1, 2) if m.R >= 14 else (0, 1)) and (r.state or not any(b[49:60])) and b[49] < 8 and")
sub("need('VR6', not (r.legs and not r.state), a, k)","need('VR6', not (r.legs & 1 and not r.state), a, k)")
sub("need('VR8', (r.legs, r.approval_slot","need('VR8', (r.legs & 1, r.approval_slot")
sub("(x[48] == 0 or x == y))\n","(x[48] == 0 or x == y if m.R < 14 else x[48] == 0 or (x[50] == y[50] and x[52:60] == y[52:60] and (x[49] ^ y[49]) & 7 == 0 and y[48] >= x[48] and x[49] & ~y[49] == 0)))\n")
sub("(x[0] == 0 or x[:20] == y[:20])","(x[0] & 1 == 0 or (y[0] & 1 and x[4:20] == y[4:20]))")
sub("        if R >= 9: c.refunds(m, need)\n","        if R >= 9: c.refunds(m, need)\n        if R >= 14: c.credit(m, need)\n")
s=s.replace("    prev9 = None\n","""    prev9 = None; prev14 = None
    def credit(c, m, need):
        \"\"\"VC1 to VC12, PAYOUT-081 to 092.\"\"\"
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
""",1)
open(f,'w').write(s)
f='cardrules/records.py'; s=open(f).read()
s+='''
def ask(p, a, ts, x=1, slot=None, account_slot=None, cat=14, tail=b''):
    return pack(0, ts, p.payout(a, 0) if slot is None else slot, cat, 1, 0xA0, x, struct.pack('<I', p.auth(a) if account_slot is None else account_slot) + tail)
def take(p, a, k, ts, x, reason=2, slot=None, account_slot=None, cat=15, tail=b''):
    return pack(0, ts, p.refund(a, k) if slot is None else slot, cat, 1, 0xA0, x, struct.pack('<IB', p.auth(a) if account_slot is None else account_slot, reason) + tail)
'''
open(f,'w').write(s)
