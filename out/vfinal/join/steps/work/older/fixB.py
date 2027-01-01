f='gym/card-year/third-model/joined/joined_b.py'; s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r('every rules version that the design has (1 to 14, 17, 20, 21)','every rules version that the design has (1 to 15, 17, 20, 21)')
r("replayed level by level, with the refunds of version 9 laid into it here.  ","replayed level by level, with the refunds of version 9 laid into it here.  When a payment comes back, the account's days are lived again one\nby one from the kept ones, as in ../payments/pay_b.py (relive).  ")
r("PAYOUT_DAYS=5, PAYOUT_CYCLES=6)\nEVER","PAYOUT_DAYS=5, PAYOUT_CYCLES=6, PLACES=0)         # PLACES 0: the least\nSHUT = -1 << 63                                             # HISTORY: the balance of a day before the account was open\nEVER")
r("class Damaged(Exception):\n    pass\n","class Damaged(Exception):\n    pass\n\n\nclass Undecided(Exception):\n    \"\"\"A payment came back to an account with a dispute: payments-design.md §19, questions 5 and 6.\"\"\"\n")
r("1 <= R <= 14 or R in (17, 20, 21)","1 <= R <= 15 or R in (17, 20, 21)")
r("""        self.slot_count = self.Y0 + self.A * self.Y
""","""        self.slot_count = self.M0 = self.Y0 + self.A * self.Y  # from version 15 on the first place of a payment
        self.M = 0
        if R >= 15:
            self.M = (p['PLACES'] or 2 * self.C + 51) + 1   # the places of an account, the one for all higher numbers included
            if not 2 * self.C + 52 <= self.M <= 65_536:
                raise Refused('PLACES')
            self.H0 = self.M0 + self.A * self.M             # the first HISTORY slot
            self.slot_count = self.H0 + 24 * self.A
""")
r("""        if kind == 5:
            return R >= 2 and""","""        if kind in (5, 20) and R >= 15:
            a, m = le(r, 64, 4), le(r, 68, 2)
            return 1 <= a <= self.A and h == self.M0 + (a - 1) * self.M + min(m, self.M - 1) and (zero_from(70) if kind == 5 else not le(r, 70, 2) and zero_from(80))
        if kind == 5:
            return R >= 2 and""")
r("""        elif kind == 5:
            self.payment(h, x, le(r, 68, 2))
""","""        elif kind in (5, 20) and R >= 15:
            self.place(h, kind == 5, x, le(r, 8 if kind == 5 else 72, 8), (h - self.M0) % self.M == self.M - 1)
        elif kind == 5:
            self.payment(h, x, le(r, 68, 2))
""")
r("""    def credential(self, r, h, x):
""","""    def place(self, h, pays, x, at, last):
        \"\"\"A payment or a return at a place: (amount, time) of the two records are compared, PAY-021 to -032.\"\"\"
        legs, there = self.g(h, 0, 1), (self.g(h, 4, 4), self.g(h, 24, 8))
        mine, other = (1, 2) if pays else (2, 1)
        fits = not last and (not legs or there == (x, at))
        if pays and not last and legs == 2 and not fits:    # a return waited for another payment
            self.s(h, 2, 2, min(self.g(h, 2, 2) + 1, 65_535))
            legs, fits = 0, True
        if fits and not (legs & mine and not pays):
            self.s(h, 0, 1, legs | mine)
            self.s(h, 4, 4, x)
            self.s(h, 24, 8, at)
        elif pays:
            self.add(h, 8, 4, 1)
            self.add(h, 16, 8, x)
        else:
            self.s(h, 2, 2, min(self.g(h, 2, 2) + 1, 65_535))

    def credential(self, r, h, x):
""")
r("""        word = self.g(led, 32, 6)
        paid = word & LOW43 if R >= 3 else word
        recent = [z for z, c in self.cases(a).items() if found(c) and c.closed == self.g(led, 24, 2)] if paid and R >= 11 else []
        book = recent and self.book(a)
        self.add(led, 32, 6, -paid)
        self.add(led, 48, 8, paid)
        self.add(led, 0, 8, -paid)
        if recent:
            self.correct(a, recent[0], book, self.first - 1)
""","""        if R >= 15:
            self.money(a, h, led)
        else:
            word = self.g(led, 32, 6)
            paid = word & LOW43 if R >= 3 else word
            self.add(led, 32, 6, -paid)
            if paid:
                self.paid_in(a, led, paid)
""")
r("""    def answers(self, a, h, led):
""","""    def paid_in(self, a, led, *sums):
        recent = [z for z, c in self.cases(a).items() if found(c) and c.closed == self.g(led, 24, 2)] if self.R >= 11 else []
        book = recent and self.book(a)
        self.add(led, 48, 8, sum(sums))
        self.add(led, 0, 8, -sum(sums))
        if recent:
            self.correct(a, recent[0], book, self.first - 1)

    # -- payments with places, from version 15 on
    def paid(self, a):
        return [h for h in range(self.M0 + a * self.M, self.M0 + (a + 1) * self.M - 1) if self.t[64 * h]] if self.R >= 15 else []

    def stuck(self, a, day):
        \"\"\"The held money of an account on a day.\"\"\"
        return sum(self.g(h, 32, 4) for h in self.paid(a) if self.g(h, 48, 1) == 1 and day <= self.g(h, 52, 2) + 60)

    def bounced(self, a, c):
        \"\"\"[(amount, fee charged at the return, cycle of the return)] of the payments of cycle c that came back.\"\"\"
        return [(self.g(h, 4, 4), self.g(h, 58, 2), self.g(h, 54, 2)) for h in self.paid(a) if self.g(h, 48, 1) == 2 and self.g(h, 50, 2) == c]

    def bill_at(self, a, c):
        return 4 * (self.H0 + 24 * a + 23) * 16 + c % 4 * 16

    def bill(self, a, c):
        \"\"\"What is missing on statement c, the interest charged for its cycle, and whether the next one began charged.\"\"\"
        o = self.bill_at(a, c)
        return [int.from_bytes(self.t[o:o + 8], 'little', signed=True), le(self.t, o + 8, 7), self.t[o + 15]]

    def set_bill(self, a, c, missing, charged, mark):
        o = self.bill_at(a, c)
        self.t[o:o + 16] = missing.to_bytes(8, 'little', signed=True) + charged.to_bytes(7, 'little') + bytes([mark])

    def less(self, a, c, x):
        \"\"\"x less is missing on statement c.\"\"\"
        missing, *rest = self.bill(a, c)
        self.set_bill(a, c, missing - x, *rest)

    def day_at(self, a, d):
        return 64 * (self.H0 + 24 * a) + d % 92 * 16

    def write_day(self, a, d, owed, bought):
        o = self.day_at(a, d)
        self.t[o:o + 16] = owed.to_bytes(8, 'little', signed=True) + bought.to_bytes(8, 'little', signed=True)

    def money(self, a, h, led):
        v, f = self.g(led, 24, 2), self.first
        gone = self.taken(a, led, v, f)                     # money that came back frees what it had paid before new money is weighed
        new = [m for m in self.paid(a) if self.g(m, 0, 1) & 1 and not self.g(m, 48, 1)]
        owed = self.g(led, 0, 8, True) + self.g(led, 8, 8, True)
        for m in new:
            x = self.g(m, 4, 4)
            self.s(m, 32, 4, max(0, x - max(0, owed)))
            self.s(m, 48, 6, 1 | v << 16 | f << 32)
            owed -= x
        if new:
            sums = [self.g(m, 4, 4) for m in new]
            if v and self.g(self.statement_slot(a, v - 1), 32, 4) >= f:
                self.less(a, v - 1, sum(sums))
            self.paid_in(a, led, *sums)
        gone = sorted(gone + self.taken(a, led, v, f))
        if gone:
            if self.file_of(a):
                raise Undecided
            self.relive(a, led, v, f, gone)
            self.missed_after_all(a, led, v, f, gone)

    def taken(self, a, led, v, f):
        gone = []
        for m in self.paid(a):
            day = self.g(m, 52, 2)
            if self.g(m, 0, 1) == 3 and self.g(m, 48, 1) == 1 and not self.g(m, 49, 1) & 1:
                if f > day + 60:
                    self.bits(m, 49, 1)
                else:
                    gone.append((m, self.g(m, 4, 4), self.g(m, 50, 2), day))
                    self.s(m, 48, 1, 2)
                    self.s(m, 54, 4, v | f << 16)
        self.add(led, 0, 8, sum(x for _, x, _, _ in gone))
        return gone

    def relive(self, a, led, v, f, gone):
        c = min(cycle for _, _, cycle, _ in gone)
        book, rate = self.book(a), self.g(1 + a, 6, 2)
        bills = {k: self.bill(a, k) for k in range(max(0, c - 1), v)}
        began = bills[c - 1][2] if c else 0
        failed = total = lifted = 0
        for k, b in bills.items():                          # a payment had counted for k before its cut, or after it up to the due day
            b[0] += sum(x for _, x, cycle, day in gone if day <= book.st[k].due and cycle < k + 2)
        for d in range(max(book.st[c - 1].closing + 1 if c else self.start, f - 92), f):
            o = self.day_at(a, d)
            owed, bought = (int.from_bytes(self.t[i:i + 8], 'little', signed=True) for i in (o, o + 8))
            if owed != SHUT:
                owed += lifted + sum(x for _, x, _, day in gone if day <= d)
                self.write_day(a, d, owed, bought)
                total += max(0, owed if began or failed else bought)
            if c and d == book.st[c - 1].due and bills[c - 1][0] > 0:
                failed, rest = 1, bills[c - 1][0]
                if not began:
                    total += rest * (d + 1 - book.st[c - 1].cut) - book.lent(c - 1, d, rest)
            if c < v and d == book.st[c].closing:
                due = total * rate // YEAR if began or failed else 0
                more = due - bills[c][1]
                assert more >= 0                            # PAY-072
                lifted += more
                bills[c][1:] = due, failed
                for k in range(c, v):
                    bills[k][0] += more
                began, failed, total, c = failed, 0, 0, c + 1
        for k, b in bills.items():
            self.set_bill(a, k, *b)
        self.s(led, 40, 8, total)
        self.s(led, 57, 1, began + 2 * failed)
        self.add(led, 0, 8, lifted)
        self.add(led, 32, 8, lifted)
        for m in [m for m, _, cycle, _ in gone if cycle < v][:1]:
            self.s(m, 40, 8, lifted)

    def missed_after_all(self, a, led, v, f, gone):
        book = self.book(a)
        for c in v - 1, v:                                  # the payments of the cycle before, then those of this one
            if c < 1:
                continue
            due, here = book.st[c - 1].due, c == v
            came = [m for m, _, cycle, day in gone if cycle == c and day <= due]
            if not came or due >= f or not here and due > book.st[c].closing:
                continue
            all_of = [m for m in self.paid(a) if self.g(m, 48, 1) and self.g(m, 50, 2) == c]
            known = self.g(led, 56, 1) if here else self.g(self.statement_slot(a, c), 41, 1) & 1
            stood = sum(self.g(m, 4, 4) for m in all_of if self.g(m, 48, 1) == 1 and self.g(m, 52, 2) <= due)
            least = self.least_of(a, c - 1, book)
            if known or stood >= least or any(self.g(m, 49, 1) & 2 for m in all_of):
                continue
            self.bits(came[0], 49, 2)
            if here:
                self.s(led, 56, 1, 1)
            elif book.st[v - 1].due < f:
                least = min(least, self.least_of(a, v - 1, book))
            if not self.g(led, 58, 2):
                self.charge(a, led, v - 1, least)
                self.s(came[0], 58, 2, self.g(led, 58, 2))

    def least_of(self, a, c, book):
        \"\"\"What has to be paid for statement c of an account without disputes: refunds of older purchases take from it.\"\"\"
        z = self.statement_slot(a, c)
        return min(self.g(z, 44, 4), max(0, self.g(z, 16, 8, True) - book.returned(c, None, True)))

    def charge(self, a, led, c, most):
        \"\"\"A late fee; c is the last statement.\"\"\"
        again = any(self.g(self.statement_slot(a, j), 42, 2) for j in range(c, max(-1, c - 6), -1))
        fee = min(most, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'])
        self.s(led, 58, 2, fee)
        self.add(led, 0, 8, fee)

    def answers(self, a, h, led):
""")
r("self.g(h, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True))\n        if days and 6","self.g(h, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True) - self.stuck(a, self.end))\n        if days and 6")
r("""            mark |= 4
        self.add(led, 0, 8, -x)
""","""            mark |= 4
        elif c and self.R >= 15:
            self.less(a, c - 1, x - new)
        self.add(led, 0, 8, -x)
""")
r("+ self.g(led, 8, 8, True) + net <= self.g(1 + a, 24, 4)):\n            was, item = self.back_of(z), self.g(z, 4, 4)\n","+ self.g(led, 8, 8, True) + net + self.stuck(a, self.first) <= self.g(1 + a, 24, 4)):\n            was, item = self.back_of(z), self.g(z, 4, 4)\n            if self.R >= 15 and was.cycle and was.cycle == self.g(led, 24, 2) and not mark & 4 and day < self.g(self.statement_slot(a, was.cycle - 1), 32, 4):\n                self.less(a, was.cycle - 1, was.new - net)\n")
r("min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True))","min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True) - self.stuck(a, d + 1))")
r("< 0 and self.g(led, 8, 8, True) <= self.g(1 + a, 24, 4):","< 0 and self.g(led, 8, 8, True) + self.stuck(a, d + 1) <= self.g(1 + a, 24, 4):")
r("""            q = self.g(z, 56, 8)
            st.append(""","""            if self.R >= 15:                                # PAY-188, -189: a payment that came back was none, and its fee is that of its statement
                back = self.bounced(a, c + 1)
                late = [x for h in self.paid(a) if self.g(h, 48, 1) == 2 and self.g(h, 54, 2) == c + 1 for x in [self.g(h, 58, 2)] if x]
                fee, paid = sum(x for _, x, _ in back) + (0 if late else fee), paid - sum(x for x, _, _ in back)
            q = self.g(z, 56, 8)
            st.append(""")
r("""        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
""","""        if self.R >= 15:
            return self.keep(a, led, self.g(h, 0, 1), range(d + 1 - n, d + 1))
        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
""")
r("""    def stands(self, charged, v):  ""","""    def keep(self, a, led, is_open, days):
        \"\"\"Version 15: both figures of each closed day go into HISTORY, and the one that counts joins the sum.\"\"\"
        file, v = self.file_of(a), self.g(led, 24, 2)
        book = self.book(a) if file else None
        for q in days:
            if not is_open:
                self.write_day(a, q, SHUT, 0)
                continue
            early = self.S != (q + 1) * DAY
            owed, bought = self.g(led, 0, 8, True), self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == v)
            if file:
                own = book.of_cycle(v)
                owed -= self.idle(book, q, file, lambda item: book.most(v, True, q, item))
                bought -= self.idle(book, q, own.cs, lambda item: own.most(v, False, q, item), False)
            owed, bought = owed - (self.unsettled + self.stands(1, v)) * early, max(0, bought - (self.unsettled + self.stands(0, v)) * early)
            self.write_day(a, q, owed, bought)
            self.add(led, 40, 8, max(0, owed) if self.g(led, 57, 1) else bought)

    def stands(self, charged, v):  """)
r("""        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True)
        if self.file_of(a):
""","""        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True) - sum(x for x, _, _ in self.bounced(a, c + 1))
        if self.file_of(a):
""")
r("""            if self.R >= 3:
                again = any(self.g(self.statement_slot(a, j), 42, 2) for j in range(c, max(-1, c - 6), -1))
                fee = min(least, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'])
                self.s(led, 58, 2, fee)
                self.add(led, 0, 8, fee)
""","""            if self.R >= 3 and not (self.R >= 15 and self.g(led, 58, 2)):                   # one fee in a cycle
                self.charge(a, led, c, least)
        if self.R >= 15:
            assert max(0, self.bill(a, c)[0]) == max(0, balance - paid)                     # PAY-187
""")
r("""            self.s(led, 56, 1, 1)
            self.s(led, 58, 2, fee)
            self.add(led, 0, 8, fee)
""","""            self.s(led, 56, 1, 1)
            if not (self.R >= 15 and self.g(led, 58, 2)):
                self.s(led, 58, 2, fee)
                self.add(led, 0, 8, fee)
""")
r("(kept[-1] if kept else fee) + i)))\n","(kept[-1] if kept else fee) + i + (self.g(led, 32, 8) if self.R >= 15 else 0))))\n")
r("""        for o, n in (16, 8), (26, 2), (40, 8),""","""        if self.R >= 15:
            self.set_bill(a, c, balance, i, marks // 2)
            self.s(led, 32, 8, 0)
        for o, n in (16, 8), (26, 2), (40, 8),""")
open(f,'w').write(s)
