"""Step 19: both joined models learn version 19.  usage: model.py CLONE"""
import sys
D=sys.argv[1]+'/gym/card-year/third-model/joined/'; bad=0
def ed(f,*p):
    global bad
    t=open(D+f,encoding='utf-8').read()
    for a,b in p:
        if t.count(a)!=1: bad+=1; print('!!',f,t.count(a),a[:120]); continue
        t=t.replace(a,b)
    open(D+f,'w',encoding='utf-8').write(t)
ed('joined_a.py',
('(1 to 18, 20, 21) and a changed year','(1 to 21) and a changed year'),
('VERSIONS = (*range(1, 19), 20, 21)','VERSIONS = range(1, 22)'),
("('OFFERS', 0, 0, 1, 16, TOP)]       # PLACES 0: the least","('OFFERS', 0, 0, 1, 16, TOP), ('Q', 3, 1, 65_534, 19, TOP)]       # PLACES 0: the least"),
('first_number=(44, 2, 0), first_day=(46, 2, 0), state','acquirer=(40, 2, 0), first_number=(44, 2, 0), first_day=(46, 2, 0), state'),
("'REFUND': dict(legs=(0, 1, 0), reason=(1, 1, 0), approval_slot","'REFUND': dict(legs=(0, 1, 0), reason=(1, 1, 0), wrong_bank=(2, 1, 0), approval_slot"),
("    'DISPUTE': {f: w for","    'PARTY': dict(position=(0, 8, 1), day_net=(8, 8, 1), last_net=(16, 8, 1), last_day=(24, 4, 0)),      # ACQUIRER-019\n    'DISPUTE': {f: w for"),
('NAMES_AN_APPROVAL = 2, 3, 4, 7, 8, 17\n','NAMES_AN_APPROVAL = 2, 3, 4, 7, 8, 17\nNAMES_A_BANK = 2, 3, 4, 8, 11                              # from version 19 on: ACQUIRER-009\n'),
("    (20, 1, TOP, (70, 71, *range(80, 128))), (16, 1, TOP, range(73, 128))]\n","    (20, 1, TOP, (70, 71, *range(80, 128))), (16, 1, TOP, range(73, 128))]\nBANK = 100, 101                                             # the record bytes that version 19 takes from ZERO\n"),
('        self.slot_count = self.Z0 + self.A * self.C * self.OFFERS\n','        self.PARTIES = self.Z0 + self.A * self.C * self.OFFERS                            # the first PARTY slot\n        self.slot_count = self.PARTIES + (self.I + self.Q + 1) * (R >= 19)\n'),
("('OFFER_STATEMENT', self.slot_count)) if h < end)","('OFFER_STATEMENT', self.PARTIES), ('PARTY', self.slot_count)) if h < end)"),
("    def payout(self, a, y):","    def party(self, k): return Slot(self.t, self.PARTIES + k, 'PARTY')                   # the issuers from 0 on, then the acquirers\n    def payout(self, a, y):"),
("        if any(any(r[b] for b in places) for kind,","        free = BANK if self.R >= 19 and k in NAMES_A_BANK else ()\n        if any(any(r[b] for b in places if b not in free) for kind,"),
('    def fits_4(self, r):\n        return self.R < 7 or r[80] <= 31 and r[81] <= 1\n','    def fits_4(self, r):\n        return (self.R < 7 or r[80] <= 31 and r[81] <= 1) and self.right_bank(r)           # ACQUIRER-011\n\n    def bank_of(self, merchant): return 1 + merchant % self.Q\n\n    def right_bank(self, r): return self.R < 19 or u(r, 100, 2) == self.bank_of(u(r, 72, 4))\n'),
("self.sec(r), u(r, 72, 4)\n\n    def take_back_record","self.sec(r), u(r, 72, 4)\n            s.wrong_bank = not self.right_bank(r)           # ACQUIRER-028\n\n    def take_back_record"),
('f.routed, f.late = u(r, 78, 2) == 1 + a % self.I, R >= 6','f.routed, f.late = u(r, 78, 2) == 1 + a % self.I and self.right_bank(r), R >= 6'),
('        w.last_settle_ns, w.windows_settled, w.days_closed = S,','        if closed and self.R >= 19:                         # ACQUIRER-040, -041\n            for p in map(self.party, range(self.I + self.Q + 1)):\n                p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1\n        w.last_settle_ns, w.windows_settled, w.days_closed = S,'),
('    def post(self, s, led, d):\n','    def owe(self, a, bank, d):\n        """The issuer of account a owes an acquirer d more, or the unassigned bank: ACQUIRER-034 to -037, -061, -062."""\n        for p, x in ((self.party(a % self.I), -d), (self.party(self.I + bank - 1), d)) if self.R >= 19 else ():\n            p.position, p.day_net = p.position + x, p.day_net + x\n\n    def post(self, s, led, d):\n'),
('            s.flags |= IN_OFFER\n        s.posted += d\n','            s.flags |= IN_OFFER\n        if self.R >= 19 and not s.acquirer:                 # ACQUIRER-030, -031\n            s.acquirer = self.bank_of(s.merchant) if s.legs & RECORDED else self.Q + 1\n        self.owe(led.o // 64 - self.L0, s.acquirer, d)\n        s.posted += d\n'),
('        c, x, had = led.cycles_closed, r.refund_amount, self.taken(a)\n        led.posted_balance -= x\n','        c, x, had = led.cycles_closed, r.refund_amount, self.taken(a)\n        led.posted_balance -= x\n        self.owe(a, self.R >= 19 and self.bank_of(r.merchant), -x)\n'),
('        r.state, r.taken_back_cycle, r.taken_back_day, r.stays = TAKEN_BACK, led.cycles_closed, today, stays\n','        r.state, r.taken_back_cycle, r.taken_back_day, r.stays = TAKEN_BACK, led.cycles_closed, today, stays\n        self.owe(a, self.R >= 19 and self.bank_of(r.merchant), r.refund_amount)            # the whole of it, whatever stays\n'))
ed('joined_b.py',
('(1 to 18, 20, 21) and a changed year','(1 to 21) and a changed year'),
('A record of version 21 is turned','The banks of version 19 are added up again from the whole table when a step is over,\nand what a sum has moved is the net (banks).  A record of version 21 is turned'),
('PLACES=0, OFFERS=0)      # PLACES','PLACES=0, OFFERS=0, Q=3)      # PLACES'),
('if not (1 <= R <= 18 or R in (20, 21)):','if not 1 <= R <= 21:'),
("        ok &= R < 16 or within(0, 1, 'OFFERS')\n","        ok &= R < 16 or within(0, 1, 'OFFERS')\n        ok &= R < 19 or within(1, 65_534, 'Q')\n"),
('        if self.slot_count >= 2**32:\n','        self.bank0, self.banks_sum = self.slot_count, []    # one slot for each issuer, one for each acquirer, one for nobody\n        if R >= 19:\n            self.banks_sum = [0] * (self.I + p[\'Q\'] + 1)\n            self.slot_count += len(self.banks_sum)\n        if self.slot_count >= 2**32:\n'),
('        """The application\'s checks, kind by kind."""\n','        """The application\'s checks, kind by kind."""\n        if self.R >= 19 and r[20] in (2, 3, 4, 8, 11) and not r[21]:\n            if r[20] == 4 and self.astray(r):\n                return False\n            r = r[:100] + bytes(2) + r[102:]                # read; what follows is the form of version 18\n'),
('    def dispute_form(self, r, a, kind):','    def astray(self, r):\n        """Does it come through a bank that is not its merchant\'s?"""\n        return self.R >= 19 and le(r, 100, 2) - 1 != le(r, 72, 4) % self.p[\'Q\']\n\n    def dispute_form(self, r, a, kind):'),
("                self.s(h, 4, 16, le(r, 68, 4) | x << 32 | second << 64 | le(r, 72, 4) << 96)\n","                self.s(h, 4, 16, le(r, 68, 4) | x << 32 | second << 64 | le(r, 72, 4) << 96)\n                self.s(h, 2, 1, self.astray(r))\n"),
('        if le(r, 78, 2) != 1 + (h - 1) % self.I:\n            return 4\n','        if le(r, 78, 2) != 1 + (h - 1) % self.I or self.astray(r):\n            return 4\n'),
('                self.account(a)\n            self.s(0, 8, 8, S)\n','                self.account(a)\n            if R19(self):\n                self.banks(self.end > self.first)\n            self.s(0, 8, 8, S)\n'),
('    def numbered(self, ns):\n','''    def banks(self, closes):
        """What each bank is owed, from nothing but the approvals and the refunds as this step leaves them."""
        owed, Q = [0] * len(self.banks_sum), self.p['Q']
        for q in range(self.P0, self.Q0):
            if posted := self.g(q, 56, 4):
                if not self.g(q, 40, 2):
                    self.s(q, 40, 2, 1 + (self.g(q, 12, 4) % Q if self.g(q, 0, 1) & 1 else Q))
                owed[(q - self.P0) // self.N % self.I] -= posted
                owed[self.I + self.g(q, 40, 2) - 1] += posted
        for z in range(self.Q0, self.D0):
            if self.g(z, 48, 1) == 1:                       # one that was taken back is gone from both sides
                owed[(z - self.Q0) // self.F % self.I] += self.g(z, 8, 4)
                owed[self.I + self.g(z, 16, 4) % Q] -= self.g(z, 8, 4)
        for h, now in enumerate(owed, self.bank0):
            net = self.g(h, 8, 8) + now - self.g(h, 0, 8)
            self.s(h, 0, 8, now)
            self.s(h, 8, 8, 0 if closes else net)
            if closes:
                self.s(h, 16, 12, net % 2**64 | self.end - 1 << 64)

    def numbered(self, ns):
'''))
t=open(D+'joined_b.py').read()
t=t.replace('if R19(self):','if self.banks_sum:').replace('self.banks_sum','self.parties'); open(D+'joined_b.py','w').write(t)
import re
for f in 'joined_a.py','joined_b.py':
    for n,l in enumerate(open(D+f),1):
        if len(l)>200: print(f,n,len(l))
print('bad',bad)
