"""How the version 9 model became the version 19 one: textual replacements in cardrules/, each must match exactly once."""
import re
f='cardrules/model.py'; s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r("HOLD_DAYS: int = None; F: int = 0\n","HOLD_DAYS: int = None; F: int = 0; Q: int = 3\n")
r("def slots(self, R): return self.slot_count + (self.A * self.F if R >= 9 else 0) ","def slots(self, R): return self.slot_count + (self.A * self.F if R >= 9 else 0) + (self.I + self.Q + 1 if R >= 19 else 0) ")
r("    def __post_init__(self)","""    # ---- version 19: ACQUIRER-008 and 'Words' of acquirers-specs.md ----
    def bank(self, merchant): return 1 + merchant % self.Q
    def issuer_party(self, i): return 1 + self.A * (2 + self._C + self.N + self.F) + i - 1
    def acquirer_party(self, q): return 1 + self.A * (2 + self._C + self.N + self.F) + self.I + q - 1
    def __post_init__(self)""")
r("last_cycle_posted=(32,'I'), last_cycle=(51,'B')","last_cycle_posted=(32,'I'), acquirer=(40,'H'), last_cycle=(51,'B')")
r(" 'REFUND': dict(legs=(0,'B'),"," 'PARTY': dict(position=(0,'q'), day_net=(8,'q'), last_net=(16,'q'), last_day=(24,'I')),\n 'REFUND': dict(legs=(0,'B'), wrong_bank=(2,'B'),")
r("if R not in (1, 2, 3, 4, 5, 7, 9)","if R not in (1, 2, 3, 4, 5, 7, 9, 19)")
r("        m.F = p.F if R >= 9 else 0;","        if R >= 19 and not 1 <= p.Q <= 65534: raise Refused('Q')              # ACQUIRER-001\n        m.F = p.F if R >= 9 else 0;")
r("        m.refunds_seen = {};","        m.bank_seen = {}                     # ghosts for VQ8 and my VQ9\n        m.refunds_seen = {};")
r("'APPROVAL' if i < p.slot_count else 'REFUND'","'APPROVAL' if i < p.slot_count else 'REFUND' if i < p.slots(9) else 'PARTY'")
r("    def stored(m, ts)","    def party(m, k): return Slot(m.table, m.p.issuer_party(1) + k, 'PARTY', m.R)      # k from 0: issuers, acquirers, unassigned\n    def stored(m, ts)")
r("        if ok:\n            acct, second = struct.unpack_from('<II', pl)","""        right = True; full = pl
        if ok and m.R >= 19 and cat in (2, 3, 4, 8, 11):              # ACQUIRER-009: two bytes are a field, the others stay as they were
            acq = struct.unpack_from('<H', pl, 36)[0]; right = acq == m.p.bank(struct.unpack_from('<I', pl, 8)[0])
            pl = pl[:36] + bytes(2) + pl[38:]
            if cat == 4 and not right and 'q-wrong charge taken' not in m.mutate: ok = False      # ACQUIRER-011
        if ok:
            acct, second = struct.unpack_from('<II', pl)""")
r("        m.clean = False\n        if cat == 1:","        m.clean = False\n        if cat in (2, 3, 4, 11): m.bank_seen.setdefault((cat, domain if cat != 2 else second), (m.steps, right, struct.unpack_from('<I', pl, 8)[0], struct.unpack_from('<H', pl, 14)[0]))\n        if cat == 1:")
r("m._refund_in(domain, second, prim, m.stored(ts), struct.unpack_from('<I', pl, 8)[0])","m._refund_in(domain, second, prim, m.stored(ts), struct.unpack_from('<I', pl, 8)[0], right)")
r("def _refund_in(m, dom_, ap, x, t, merchant):","def _refund_in(m, dom_, ap, x, t, merchant, right):")
r("s.refund_s = t; s.merchant = merchant\n    def _credit","s.refund_s = t; s.merchant = merchant\n        if m.R >= 19: s.wrong_bank = 0 if right else 1               # ACQUIRER-028\n    def _credit")
r("m._decide(a, n, prim, issuer, b)","m._decide(a, n, prim, issuer, b, right)")
r("def _decide(m, a, n, x, issuer, b):","def _decide(m, a, n, x, issuer, b, right=True):")
r("r = 4 if issuer != 1 + a % m.p.I else","r = 4 if issuer != 1 + a % m.p.I or not right else")     # ACQUIRER-024, 025
r("            l.posted_balance -= x\n            r.state = 1;","            l.posted_balance -= x\n            if m.R >= 19: m._book(a, m.p.bank(r.merchant), -x)       # ACQUIRER-036, 037\n            r.state = 1;")
r("            m.posts.append((m.steps,","""            if m.R >= 19:                                             # ACQUIRER-030 to 035
                a19 = (q.o // 64 - m.p.approval(0, 0)) // m.p.N
                if q.acquirer == 0: q.acquirer = m.p.bank(q.merchant) if q.legs & 1 else m.p.Q + 1
                m._book(a19, q.acquirer, d)
            m.posts.append((m.steps,""")
r("    def left(m, a, c, late_too=True):","""    # ---- version 19: acquirers-design 7.2, 7.3 ----
    def _book(m, a, q, x):
        for k, y in ((a % m.p.I, -x), (m.p.I + q - 1, x)):
            s = m.party(k); s.position += y; s.day_net += y
    def _banks_day(m, S):
        for k in range(m.p.I + m.p.Q + 1):                           # ACQUIRER-040
            s = m.party(k); s.last_net = s.day_net; s.day_net = 0; s.last_day = S // DAY_NS - 1
    def left(m, a, c, late_too=True):""")
r("        w.days_closed += len(days);","        if R >= 19 and len(days): m._banks_day(S)\n        w.days_closed += len(days);")
r("    q.refunds_seen = m.refunds_seen;","    q.bank_seen = m.bank_seen; q.refunds_seen = m.refunds_seen;")
open(f,'w').write(s)
f='cardrules/invariants.py'; s=open(f).read()
r("any(r[(36 if R >= 9 else 32 if R >= 7 else 24):48])","any(r[(36 if R >= 9 else 32 if R >= 7 else 24):40]) or any(r[(42 if R >= 19 else 40):48])")
r("not (any(b[1:4])","not (b[1] or b[3] or b[2] & (0xFE if m.R >= 19 else 0xFF)")
r("        if R >= 9: c.refunds(m, need)\n","        if R >= 9: c.refunds(m, need)\n        if R >= 19: c.banks(m, need)\n")
r("    prev9 = None\n","""    prev9 = prev19 = None
    def banks(c, m, need):
        \"\"\"ACQUIRER-044 to 052 (VQ1 to VQ8), and VQ9, which the text does not have: a request with code 1 whose first accepted AUTH_DECIDE came from the wrong bank or issuer.\"\"\"
        p, w = m.p, m.world; P = [m.party(k) for k in range(p.I + p.Q + 1)]; acq = p.Q + 1
        for k, s in enumerate(P): need('V13', not any(s.raw()[28:]), 'party', k)
        aps = [(a, m.approval(a, n)) for a in range(p.A) for n in range(p.N)]; rs = [(a, m.refund(a, k)) for a in range(p.A) for k in range(m.F)]
        for a, q in aps:
            i = q.o // 64
            need('VQ1', (q.acquirer == 0) == (q.posted == 0) and q.acquirer <= acq, i)
            if 1 <= q.acquirer <= p.Q: need('VQ2', q.legs & 1 and q.acquirer == 1 + q.merchant % p.Q, i)
            if q.acquirer == acq: need('VQ2', q.flags & 1, i)
            first, rec = m.bank_seen.get((4, i)), m.bank_seen.get((3, i))
            want = 0 if first is None or first[0] == m.steps else acq if rec is None or rec[0] > first[0] else 1 + rec[2] % p.Q
            need('VQ8', q.acquirer == want, i)
            s = m.auth(a); n = i - p.approval(a, 0); e = n - s.window_base
            code = q.response or (s.decision_log >> 4 * e & 15 if 0 <= e < 16 else 0); d = m.bank_seen.get((2, i))
            if code == 1: need('VQ9', d is not None and d[1] and d[3] == 1 + a % p.I, i)
        for a, r in rs:
            if not r.legs & 1: need('V13', r.wrong_bank == 0, r.o // 64)
            seen = m.bank_seen.get((11, r.o // 64)); need('VQ8', r.wrong_bank == (0 if seen is None or seen[1] else 1), r.o // 64)
        for q in range(1, p.Q + 2): need('VQ3', P[p.I + q - 1].position == sum(x.posted for _, x in aps if x.acquirer == q) - sum(r.refund_amount for _, r in rs if r.state == 1 and 1 + r.merchant % p.Q == q), q)
        for i in range(1, p.I + 1): need('VQ4', P[i - 1].position == sum(r.refund_amount for a, r in rs if r.state == 1 and 1 + a % p.I == i) - sum(x.posted for a, x in aps if 1 + a % p.I == i), i)
        for f in ('position', 'day_net', 'last_net'): need('VQ5', sum(getattr(s, f) for s in P) == 0, f)
        for k, s in enumerate(P):
            if w.days_closed == 0: need('VQ6', s.last_day == 0 and s.last_net == 0 and s.day_net == s.position, k)
            else:
                need('VQ6', s.last_day == p.START_DAY + w.days_closed - 1, k)
                if w.days_closed == 1: need('VQ6', s.position == s.last_net + s.day_net, k)
                if w.last_settle_ns % DAY_NS == 0: need('VQ6', s.day_net == 0, k)
        snap = (w.days_closed, [(s.position, s.day_net, s.last_net) for s in P], [q.acquirer for _, q in aps], [(r.legs & 1, r.wrong_bank) for _, r in rs])
        for o in c.prev19 or []:
            need('VQ7', all(x == 0 or x == y for x, y in zip(o[2], snap[2])) and all(not x[0] or x[1] == y[1] for x, y in zip(o[3], snap[3])))
            for k, ((p0, d0, l0), (p1, d1, l1)) in enumerate(zip(o[1], snap[1])):
                if o[0] == snap[0]: need('VQ7', p1 - p0 == d1 - d0 and l1 == l0, k)
                elif snap[0] == o[0] + 1: need('VQ7', p1 - p0 == l1 + d1 - d0, k)
        c.prev19 = [o for o in c.prev19 or [] if o[0] >= snap[0] - 1][-8:] + [snap]
""")
open(f,'w').write(s)
f='cardrules/records.py'; s=open(f).read()
s+='''
def through(p, b, bank=None):
    """The record with its acquirer in payload bytes 36 and 37: the bank of the merchant it names, unless `bank` is given."""
    b = bytearray(b); b[100:102] = struct.pack('<H', p.bank(struct.unpack_from('<I', b, 72)[0]) if bank is None else bank); seal(b); return bytes(b)
'''
open(f,'w').write(s)
