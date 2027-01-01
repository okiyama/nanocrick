p='gym/card-year/third-model/joined/joined_b.py'; s=open(p).read()
def ed(a,b,n=1):
    global s
    if s.count(a)!=n: print('ERR',s.count(a),a[:110]); return
    s=s.replace(a,b)
ed("(1 to 13, 17, 20, 21)","(1 to 14, 17, 20, 21)")
ed("ESTIMATE_DAYS=30, ESTIMATE_LIFE_DAYS=90)\n","ESTIMATE_DAYS=30, ESTIMATE_LIFE_DAYS=90, PAYOUT_DAYS=5, PAYOUT_CYCLES=6)\nEVER = 1 << 40                                              # the day on which a refund is withdrawn that nobody withdraws\n")
ed("Back = namedtuple('Back', 'cycle item net new day gross mark')  # a credited refund; net: what it takes off",
   "Back = namedtuple('Back', 'cycle item net new day gross mark until gone')  # a refund that was credited; net: what it takes off; until, gone:\n                                                            # the day and the cycle from which on it no longer does")
ed("""    def returned(self, i, item=None):                       # DISP-161
        return sum(b.net - b.new for b in self.backs if b.cycle == i + 1 and not b.mark & 4 and item in (None, b.item))
""","""    def off(self, b, i, lenient=False):
        \"\"\"Whether the old part of b came off statement i before its tests; one withdrawn before the due day did for the minimum only.\"\"\"
        return b.cycle == i + 1 and not b.mark & 4 and (lenient or b.until >= self.st[i].due)

    def returned(self, i, item=None, lenient=False):        # DISP-161, PAYOUT-044, -137
        return sum(b.net - b.new for b in self.backs if self.off(b, i, lenient) and item in (None, b.item))

    def lent(self, i, d, rest):
        \"\"\"The cent-days, from the cut of statement i to day d, on which a refund stood that was withdrawn in time: PAYOUT-136.\"\"\"
        brief = [b for b in self.backs if self.off(b, i, True) and not self.off(b, i)]
        return sum(min(rest, sum(b.net - b.new for b in brief if b.day <= q < b.until)) for b in brief[:1] for q in range(self.st[i].cut, d + 1))
""")
ed("    def rest_of(self, c, i=None, d=-1):","    def rest_of(self, c, i=None, d=-1, lenient=False):")
ed("(b.day <= d or i is not None and b.cycle + (b.mark & 4 > 0) <= i + 1 and (b.cycle <= i or not b.mark & 4))\n",
   "(b.day <= d < b.until or i is not None and (b.cycle <= i < b.gone or self.off(b, i, lenient)))\n")
ed("""    def charged(self, i, item):                             # DISP-162 without its term for disputes
        if item in self.named:
            return max(0, self.posted(item, i) - sum(b.net for b in self.backs if b.item == item and b.cycle <= i) - self.returned(i, item))
""","""    def charged(self, i, item, lenient=False):              # DISP-162 without its term for disputes
        if item in self.named:
            return max(0, self.posted(item, i) - sum(b.net for b in self.backs if b.item == item and b.cycle <= i < b.gone) - self.returned(i, item, lenient))
""")
ed("if b.cycle == j and b.day <= d)","if b.cycle == j and b.day <= d < b.until)")
ed("sum(b.net for b in mine if b.day <= d))","sum(b.net for b in mine if b.day <= d < b.until))")
ed("""        def most(item):
            cap = self.charged(i, item)
""","""        def most(item, lenient=False):
            cap = self.charged(i, item, lenient)
""")
ed("""        out = lambda mine: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], most, lambda c: self.rest_of(c, i)).values())
""","""        out = lambda mine, soft=False: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], lambda item: most(item, soft),
                                                   lambda c: self.rest_of(c, i, lenient=soft)).values())
""")
ed("""        cap = max(0, min(asked, least(asked + self.returned(i), costs[i] + (fees[-1] if i else 0))))
""","""        soft = bare + self.returned(i) + sum(fees) + sum(costs) - out(lambda c: c.g <= i, True)         # what the minimum is taken of
        cap = max(0, min(soft - self.returned(i, None, True), least(soft, costs[i] + (fees[-1] if i else 0))))
""")
ed("if not (1 <= R <= 13 or R in (17, 20, 21)):","if not (1 <= R <= 14 or R in (17, 20, 21)):")
ed("        ok &= R < 13 or within(1, 3_660, 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')\n","        ok &= R < 13 or within(1, 3_660, 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')\n        ok &= R < 14 or within(0, 6, 'PAYOUT_DAYS') and within(0, 255, 'PAYOUT_CYCLES') and p['PAYOUT_CYCLES'] != 1\n")
ed("""        self.slot_count = self.D0 + self.A * self.D
""","""        self.Y0 = self.D0 + self.A * self.D                 # the first PAYOUT slot: one that waits, those asked for, those of age
        self.late_places = 1 + (p['DAYS'] + p['PAYOUT_DAYS']) // (p['PAYOUT_DAYS'] + 1)
        self.Y = 0 if R < 14 else self.late_places + (p['PAYOUT_CYCLES'] and 1 + (self.C - 1) // p['PAYOUT_CYCLES'])
        self.slot_count = self.Y0 + self.A * self.Y
""")
ed("return R >= 11 and h >= self.D0 and account","return R >= 11 and self.D0 <= h < self.Y0 and account")
ed("""        own = 0 <= approval - self.approval_slot(account - 1, 0) < self.N
""","""        if kind == 14:
            return R >= 14 and amount == 1 and h == self.Y0 + (account - 1) * self.Y and zero_from(68)
        if kind == 15:
            return R >= 14 and 0 <= h - self.Q0 - (account - 1) * self.F < self.F and zero_from(69)
        own = 0 <= approval - self.approval_slot(account - 1, 0) < self.N
""")
ed("""            if not self.g(h, 0, 1):
                self.s(h, 0, 20, 1 | le(r, 68, 4) << 32 | x << 64 | second << 96 | le(r, 72, 4) << 128)
""","""            if not self.g(h, 0, 1) & 1:
                self.bits(h, 0, 1)
                self.s(h, 4, 16, le(r, 68, 4) | x << 32 | second << 64 | le(r, 72, 4) << 96)
        elif kind == 14:
            if not self.g(h, 0, 1):
                self.s(h, 0, 8, 1 | second << 32)
        elif kind == 15:
            if not self.g(h, 0, 1) & 2:
                self.bits(h, 0, 2)
                self.s(h, 1, 1, r[68])
                self.s(h, 20, 8, second | x << 32)
""")
ed("""            if self.g(z, 0, 1) and not self.g(z, 48, 1):
                self.credit(a, led, z)
""","""            if self.g(z, 0, 1) & 1 and not self.g(z, 48, 1):
                self.credit(a, led, z)
        self.gone = [b for b in (self.withdraw(a, led, self.Q0 + a * self.F + k) for k in range(self.F)) if b] if R >= 14 else []
        if R >= 14 and self.g(self.Y0 + a * self.Y, 0, 1) and not self.g(self.Y0 + a * self.Y, 48, 1):
            self.s(self.Y0 + a * self.Y, 48, 8, 1 | (S_of(self) - 1) // DAY << 32)
""".replace("S_of(self)","self.S"))
ed("self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1)]","self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1) == 1]")
ed("if self.g(o, 48, 1) and self.g(o, 4, 4) == q)","if self.g(o, 48, 1) == 1 and self.g(o, 4, 4) == q)",2)
ed("        self.s(z, 48, 3, 1 | mark << 8 | c << 16)\n","        self.s(z, 48, 3, 1 | (mark | self.g(z, 49, 1)) << 8 | c << 16)\n")
ed("""    # -- the dispute desk
""","""    # -- what version 14 adds: a refund is withdrawn, and a credit balance is paid out
    def withdraw(self, a, led, z):
        \"\"\"Judges the take-back that waits for a refund -> the refund as it stood, when it is accepted.\"\"\"
        legs, state, mark, day = self.g(z, 0, 1), self.g(z, 48, 1), self.g(z, 49, 1), (self.S - 1) // DAY
        if not legs & 2 or state == 2:
            return None
        net = self.g(z, 8, 4) - self.g(z, 28, 4)
        if (state and self.g(z, 24, 4) == self.g(z, 8, 4) and 0 < self.g(z, 1, 1) < 4 and day - self.g(z, 52, 4) < 2 and not mark & 16
                and self.g(led, 0, 8, True) + self.g(led, 8, 8, True) + net <= self.g(1 + a, 24, 4)):
            was, item = self.back_of(z), self.g(z, 4, 4)
            self.add(led, 0, 8, net)
            self.s(z, 48, 1, 2)
            self.s(z, 51, 1, self.g(led, 24, 2))
            self.s(z, 60, 4, day)
            for k, c in self.cases(a).items():
                if item and c.item == item and c.state == 1 and c.reason != 4:
                    self.put(k, refunded=max(c.refunded, net) - net)
            return was
        self.s(z, 0, 1, legs - 2)
        self.bits(z, 49, 8)

    def back_of(self, z):
        over = self.g(z, 48, 1) == 2
        return Back(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4), self.g(z, 52, 4), self.g(z, 8, 4), self.g(z, 49, 1),
                    self.g(z, 60, 4) if over else EVER, self.g(z, 51, 1) if over else EVER)

    def hand_out(self, a, led, y, d, x, kept_back):
        z = self.Y0 + a * self.Y + y
        if self.g(z, 48, 1):
            return False
        self.s(z, 48, 16, 1 | kept_back << 8 | self.g(led, 24, 2) << 16 | d << 32 | x << 64)
        self.add(led, 0, 8, x)
        for k in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F):
            if self.g(k, 48, 1) == 1:
                self.bits(k, 49, 16)
        return True

    def asked_for(self, a, led, d):
        \"\"\"The request that ends with day d: the balance rises to 0, or to what the limit and the holds leave.\"\"\"
        z, h = self.Y0 + a * self.Y, 1 + a
        if self.R < 14 or not self.g(z, 48, 1) or self.g(z, 52, 4) + self.p['PAYOUT_DAYS'] > d:
            return
        self.run_to(a, d)
        now, top = self.g(led, 0, 8, True), min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True))
        if self.g(h, 0, 1) != 1 or top <= now or self.hand_out(a, led, 1 + (d - self.start) // (self.p['PAYOUT_DAYS'] + 1), d, top - now, top < 0):
            self.s(z, 0, 60, self.g(z, 56, 4) + 1 << 448)

    def of_age(self, a, led, c, d):
        k, now = self.p['PAYOUT_CYCLES'] if self.R >= 14 else 0, self.g(led, 0, 8, True)
        if k and now < 0 and c + 1 >= k and max(self.g(self.statement_slot(a, j), 16, 8, True) for j in range(c + 1 - k, c)) < 0 and self.g(led, 8, 8, True) <= self.g(1 + a, 24, 4):
            self.hand_out(a, led, self.late_places + c // k, d, -now, 0)

    # -- the dispute desk
""")
ed("""        backs = [Back(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4), self.g(z, 52, 4), self.g(z, 8, 4), self.g(z, 49, 1))
                 for z in range""","""        backs = [self.back_of(z) for z in range""")
ed("""        for k, q, _, new in given:
            took[q] += new if k == c else 0
""","""        for k, q, _, new in given + [(b.cycle, b.item, b.net, b.new) for b in self.gone]:
            took[q] += new if k == c else 0
""")
ed("""            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8:
""","""            self.asked_for(a, led, d)
            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8:
""")
ed("""                self.add(led, 40, 8, max(0, owed - self.unsettled * (self.S != (q + 1) * DAY)))
""","""                early = self.S != (q + 1) * DAY             # before the last day what the step withdrew still stands
                self.add(led, 40, 8, max(0, owed - (self.unsettled + self.stands(charged, v)) * early))
""")
ed("""        self.add(led, 40, 8, max(0, owed - self.unsettled) * (n - whole) + max(0, owed) * whole)
""","""        self.add(led, 40, 8, max(0, owed - self.unsettled - self.stands(self.g(led, 57, 1), self.g(led, 24, 2))) * (n - whole) + max(0, owed) * whole)

    def stands(self, charged, v):                           # PAYOUT-135
        return sum(b.net if charged else b.new * (b.cycle == v) for b in self.gone)
""")
ed("""        if self.R >= 9:                                     # refunds of older purchases take from the statement
            balance = max(0, balance - sum(x - new for k, _, x, new in self.given_back(a) if k == c + 1))
            least = min(least, balance)
""","""        book = self.book(a) if self.R >= 9 else None
        if book:                                            # refunds of older purchases take from the statement
            least = min(least, max(0, balance - book.returned(c, None, True)))
            balance = max(0, balance - book.returned(c))
""")
ed("""                self.add(led, 40, 8, (balance - paid) * (d + 1 - self.g(z, 28, 4)))
""","""                self.add(led, 40, 8, (balance - paid) * (d + 1 - self.g(z, 28, 4)) - (book.lent(c, d, balance - paid) if book else 0))
""")
ed("                self.add(led, 40, 8, max(0, unpaid) * (d + 1 - book.st[c].cut))\n","                self.add(led, 40, 8, max(0, unpaid) * (d + 1 - book.st[c].cut) - book.lent(c, d, max(0, unpaid)))\n")
ed("""        balance = self.g(led, 0, 8, True) + i
        self.s(led, 0, 8, balance)
""","""        self.add(led, 0, 8, i)
        self.of_age(a, led, c, d)
        balance = self.g(led, 0, 8, True)
""")
open(p,'w').write(s)
