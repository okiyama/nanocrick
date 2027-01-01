f='gym/card-year/third-model/joined/joined_a.py'; s=open(f).read()
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a); s=s.replace(a,b)
r("VERSIONS = (*range(1, 15), 17, 20, 21)","VERSIONS = (*range(1, 16), 17, 20, 21)")
r("IN_DISPUTE = 4                                              # STATEMENT.flags\n","IN_DISPUTE = 4                                              # STATEMENT.flags\nRETURNED, OVERDUE, MISSED, RETURN_DAYS = 2, 1, 2, 60        # PAYMENT.state, its two marks TOO_LATE and MINIMUM_MISSED, PAY-043\nKEPT_DAYS, KEPT_STATEMENTS, HISTORY, SHUT = 92, 4, 24, -1 << 63                                # of HISTORY: PAY-035, -036\n")
r("('PAYOUT_CYCLES', 6, 0, 255, 14, TOP)]","('PAYOUT_CYCLES', 6, 0, 255, 14, TOP), ('PLACES', 0, 0, 65_535, 15, TOP)]                                 # PLACES 0: the least")
r("interest_sum=(40, 8, 1), cycle_payments=(48, 8, 1), past_due","returned_interest=(32, 8, 1),\n                   interest_sum=(40, 8, 1), cycle_payments=(48, 8, 1), past_due")
r("    'DISPUTE': {f: w","""    'PAYMENT': dict(legs=(0, 1, 0), returns_refused=(2, 2, 0), amount=(4, 4, 0), refused_count=(8, 4, 0), refused_sum=(16, 8, 0), paid_ns=(24, 8, 0),
                    held=(32, 4, 0), interest_added=(40, 8, 1), state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 2, 0), credited_day=(52, 2, 0),
                    returned_cycle=(54, 2, 0), returned_day=(56, 2, 0), fee_charged=(58, 2, 0)),                                                 # PAY-033, -034
    'HISTORY': {**{f'balance{k}': (16 * k, 8, 1) for k in range(4)}, **{f'purchases{k}': (16 * k + 8, 8, 1) for k in range(4)},
                **{f'missing{k}': (16 * k, 8, 1) for k in range(4)}, **{f'charged{k}': (16 * k + 8, 7, 0) for k in range(4)},
                **{f'next_charged{k}': (16 * k + 15, 1, 0) for k in range(4)}},
    'DISPUTE': {f: w""")
r("17: (17, 'AUTH', MOST, 'late_answer')}\n","17: (17, 'AUTH', MOST, 'late_answer')}\nPLACED = {5: (15, 'PAYMENT', MOST, 'placed_payment'), 20: (15, 'PAYMENT', MOST, 'payment_return')}              # from version 15 on\n")
r("(17, 1, TOP, range(84, 128))]","(17, 1, TOP, range(84, 128)),\n    (20, 1, TOP, (70, 71, *range(80, 128)))]")
r("""        self.refunds = m.refunds

""","""        self.refunds, self.places, self.R = m.refunds, m.places, m.R

""")
r("""        self.back_ = [r for r in m.refunds(a) if r.state == TAKEN_BACK]
""","""        self.back_ = [r for r in m.refunds(a) if r.state == TAKEN_BACK]
        self.bounced = [y for _, y in m.places(a) if y.state == RETURNED]

    def fee(self, i):                                       # PAY-188
        late = any(y.fee_charged for y in self.bounced if y.returned_cycle == i + 1)
        return sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1) + (0 if late else super().fee(i))

    def paid(self, i):                                      # PAY-189
        return super().paid(i) - sum(y.amount for y in self.bounced if y.credited_cycle == i + 1)
""")
r("""        self.slot_count = self.Y0 + self.A * self.Y
""","""        self.M0 = self.Y0 + self.A * self.Y                 # the first PAYMENT slot: BASE
        if R >= 15:
            self.PLACES = self.PLACES or 2 * self.C + 51
            if self.PLACES < 2 * self.C + 51:
                raise Refused('PLACES')
        self.H0 = self.M0 + self.A * (self.PLACES + 1) * (R >= 15)
        self.slot_count = self.H0 + self.A * HISTORY * (R >= 15)
        self.records = {**RECORDS, **PLACED} if R >= 15 else RECORDS
""")
r("('PAYOUT', self.slot_count)) if h < end)","('PAYOUT', self.M0), ('PAYMENT', self.H0),\n                                     ('HISTORY', self.slot_count)) if h < end)")
r("""    def payout(self, a, y): return Slot(self.t, self.Y0 + a * self.Y + y, 'PAYOUT')
""","""    def payout(self, a, y): return Slot(self.t, self.Y0 + a * self.Y + y, 'PAYOUT')

    def places(self, a):
        \"\"\"[(number, place)] of the payments of an account that have come, or whose return has.\"\"\"
        first = self.M0 + a * (self.PLACES + 1)
        return [(m, Slot(self.t, first + m, 'PAYMENT')) for m in range(self.PLACES) if self.t[64 * (first + m)]] if self.R >= 15 else []

    def figure(self, a, d): return Slot(self.t, self.H0 + a * HISTORY + d % KEPT_DAYS // 4, 'HISTORY'), d % KEPT_DAYS % 4
    def figures(self, a): return Slot(self.t, self.H0 + a * HISTORY + HISTORY - 1, 'HISTORY')
    def known(self, a, c, f): return getattr(self.figures(a), f'{f}{c % KEPT_STATEMENTS}')
    def note(self, a, c, f, v): setattr(self.figures(a), f'{f}{c % KEPT_STATEMENTS}', v)

    def held(self, a, day):                                 # the held money of an account on a day
        return sum(y.held for _, y in self.places(a) if y.state == 1 and day - y.credited_day <= RETURN_DAYS)
""")
r("first, slot, most, _ = RECORDS.get(","first, slot, most, _ = self.records.get(")
s=s.replace("getattr(self, RECORDS[","getattr(self, self.records[")
r("""        return getattr(self, 'fits_%d' % k, lambda r: True)(r)
""","""        if slot == 'PAYMENT':
            m = u(r, 68, 2)
            return 1 <= acc <= self.A and h == self.M0 + (acc - 1) * (self.PLACES + 1) + min(m, self.PLACES)
        return getattr(self, 'fits_%d' % k, lambda r: True)(r)
""")
r("""    def window(self, led):
        return""","""    def placed_payment(self, r):                            # PAY-021 to -027
        y, x, t = self.at(u(r, 16, 4)), u(r, 24, 8), u(r, 8, 8)
        same = (y.amount, y.paid_ns) == (x, t)
        if u(r, 68, 2) >= self.PLACES or y.legs & 1 and not same:
            y.refused_count, y.refused_sum = y.refused_count + 1, y.refused_sum + x
        elif not y.legs & 1:
            if y.legs and not same:                         # the return that waits speaks of another payment
                y.returns_refused, y.legs = min(65_535, y.returns_refused + 1), 0
            y.legs, y.amount, y.paid_ns = y.legs | 1, x, t

    def payment_return(self, r):                            # PAY-028 to -031
        y, x, t = self.at(u(r, 16, 4)), u(r, 24, 8), u(r, 72, 8)
        if u(r, 68, 2) >= self.PLACES or y.legs & 2 or y.legs and (y.amount, y.paid_ns) != (x, t):
            y.returns_refused = min(65_535, y.returns_refused + 1)
        else:
            y.legs, y.amount, y.paid_ns = y.legs | 2, x, t

    def window(self, led):
        if self.R >= 15:
            return 0                                        # bytes 32 to 39 are the interest that returns added
        return""")
r("""            x = self.window(led)                            # the payments
            again = self.credited_now(a) if x and self.R >= 11 else []
            before = self.book(a).kept() if again else None
            led.posted_balance, led.cycle_payments, led.payments_u48 = led.posted_balance - x, led.cycle_payments + x, led.payments_u48 - x
            if again:                                       # a payment after a credit of the same cycle: judged again
                self.set_right(a, again[0], before, self.first - 1)
""","""            if self.R >= 15:
                self.payments_and_returns(a, led)
            elif x := self.window(led):                     # the payments
                led.payments_u48 -= x
                self.pay_in(a, led, x)
""")
r("""    def window_close(self, a, w, led):
""","""    def pay_in(self, a, led, x):
        again = self.credited_now(a) if self.R >= 11 else []
        before = self.book(a).kept() if again else None
        led.posted_balance, led.cycle_payments = led.posted_balance - x, led.cycle_payments + x
        if again:                                           # a payment after a credit of the same cycle: judged again
            self.set_right(a, again[0], before, self.first - 1)

    # -- payments with a place each: PAY-039 to -048, -060 to -074
    def payments_and_returns(self, a, led):
        f, v = self.first, led.cycles_closed
        back = self.back(a, led, f)                         # first what was credited before: new money is then weighed against it
        for _, y in self.places(a):
            if y.legs & 1 and not y.state:
                y.held = max(0, y.amount - max(0, led.posted_balance + led.confirmed_holds))
                y.state, y.credited_cycle, y.credited_day = 1, v, f
                if v and f <= self.statement(a, v - 1).due_day:
                    self.note(a, v - 1, 'missing', self.known(a, v - 1, 'missing') - y.amount)
                self.pay_in(a, led, y.amount)
        back = [y for _, y in sorted(back + self.back(a, led, f), key=lambda p: p[0])]
        if back:
            if self.disputed(a):
                raise Undecided('a payment came back to an account with a dispute')
            self.judge_again(a, f, back)
            self.test_minimum_again(a, f, back)

    def back(self, a, led, f):
        back = []
        for m, y in self.places(a):
            if y.state == 1 and y.legs == 3 and not y.marks & OVERDUE:
                if f - y.credited_day > RETURN_DAYS:
                    y.marks |= OVERDUE
                else:
                    y.state, y.returned_cycle, y.returned_day = RETURNED, led.cycles_closed, f
                    led.posted_balance += y.amount
                    back.append((m, y))
        return back

    def shift(self, a, d, x):
        s, k = self.figure(a, d)
        if getattr(s, f'balance{k}') != SHUT:
            setattr(s, f'balance{k}', getattr(s, f'balance{k}') + x)

    def judge_again(self, a, f, back):
        led, rate = self.ledger(a), self.auth(a).rate
        v, k0 = led.cycles_closed, min(y.credited_cycle for y in back)
        on = lambda d, name: getattr(self.figure(a, d)[0], f'{name}{self.figure(a, d)[1]}')
        for y in back:
            for d in range(y.credited_day, f):
                self.shift(a, d, y.amount)
            for c in range(max(0, k0 - 1), v):              # it had lowered what was missing: credited before the cut, or by the due day
                if y.credited_cycle <= c or y.credited_cycle == c + 1 and y.credited_day <= self.statement(a, c).due_day:
                    self.note(a, c, 'missing', self.known(a, c, 'missing') + y.amount)
        began, added = k0 > 0 and self.known(a, k0 - 1, 'next_charged') == 1, 0
        for k in range(k0, v + 1):
            end = self.statement(a, k).closing_day if k < v else f - 1
            z = self.statement(a, k - 1) if k else None
            unpaid = self.known(a, k - 1, 'missing') if z and z.due_day <= end else 0
            days = range(max(z.closing_day + 1 if z else self.START_DAY, f - KEPT_DAYS), end + 1)
            if began:
                q = sum(max(0, on(d, 'balance')) for d in days)
            elif unpaid > 0:                                # PAY-142
                q = unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, k - 1, z.due_day, unpaid)
                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(on(d, 'purchases') for d in days)
            if k == v:
                led.interest_sum, led.grace = q, FROM_START * began + NOT_IN_FULL * (unpaid > 0)
                break
            i = q * rate // 3_650_000
            more = i - self.known(a, k, 'charged')
            self.note(a, k, 'charged', i)
            self.note(a, k, 'next_charged', int(unpaid > 0))
            added += more
            for d in range(end + 1, f):
                self.shift(a, d, more)
            for c in range(k, v):
                self.note(a, c, 'missing', self.known(a, c, 'missing') + more)
            began = unpaid > 0
        led.posted_balance += added
        led.returned_interest += added
        if added:                                           # only one that a close had passed can have cost interest
            next(y for y in back if y.credited_cycle < v).interest_added = added

    def needed(self, a, c):
        \"\"\"U of a statement of an account without a dispute: its minimum, or what the refunds have left of it.\"\"\"
        z = self.statement(a, c)
        return min(z.minimum_due, max(0, z.new_balance - self.old_parts(a, c, True)))

    def late_fee(self, a, c, limit):                        # c is the last statement
        repeat = any(self.statement(a, j).late_fee for j in range(max(0, c - 5), c + 1))
        return min(limit, self.LATE_FEE_REPEAT if repeat else self.LATE_FEE_FIRST)

    def test_minimum_again(self, a, f, back):
        led = self.ledger(a)
        v = led.cycles_closed
        for c in sorted({y.credited_cycle for y in back}):
            z = self.statement(a, c - 1) if c and c >= v - 1 else None
            if z is None or z.due_day > (self.statement(a, c).closing_day if c < v else f - 1):                      # or the test was not made
                continue
            came_back = [y for y in back if y.credited_cycle == c and y.credited_day <= z.due_day]
            own = [y for _, y in self.places(a) if y.state and y.credited_cycle == c]
            missed = led.past_due if c == v else self.statement(a, c).flags & 1
            limit = self.needed(a, c - 1)
            if not came_back or missed or any(y.marks & MISSED for y in own) or sum(y.amount for y in own if y.state == 1 and y.credited_day <= z.due_day) >= limit:
                continue
            came_back[0].marks |= MISSED
            if c == v:
                led.past_due = 1
            elif self.statement(a, c).due_day < f:
                limit = min(limit, self.needed(a, c))
            if led.cycle_late_fee == 0:
                came_back[0].fee_charged = led.cycle_late_fee = self.late_fee(a, v - 1, limit)
                led.posted_balance += led.cycle_late_fee

    def counted(self, a):
        \"\"\"The payments of the running cycle that count for a due test.\"\"\"
        led = self.ledger(a)
        return led.cycle_payments - sum(y.amount for _, y in self.places(a) if y.state == RETURNED and y.credited_cycle == led.cycles_closed)

    def window_close(self, a, w, led):
""")
r("s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds\n","s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.last)\n")
r("            r.marks |= AFTER_TEST\n        r.state,","            r.marks |= AFTER_TEST\n        elif c and self.R >= 15:                            # PAY-190\n            self.note(a, c - 1, 'missing', self.known(a, c - 1, 'missing') - (x - r.debit - r.new_part))\n        r.state,")
r("room = s.credit_limit - led.posted_balance - led.confirmed_holds\n","room = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.first)\n")
r("        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today\n","""        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today
        c = r.credited_cycle
        if self.R >= 15 and c and c == led.cycles_closed and not r.marks & AFTER_TEST and today < self.statement(a, c - 1).due_day:                # PAY-191
            self.note(a, c - 1, 'missing', self.known(a, c - 1, 'missing') + off - r.new_part)
""")
r("x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds)","x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, d + 1))")
r("led.confirmed_holds <= s.credit_limit:","led.confirmed_holds + self.held(a, d + 1) <= s.credit_limit:")
r("""        led = self.ledger(a)
        if self.disputed(a):
            return self.disputed_day(a, d)
        if self.auth(a).status == 1:
""","""        led = self.ledger(a)
        if self.R >= 15:
            return self.kept_day(a, d, led)
        if self.disputed(a):
            return self.disputed_day(a, d)
        if self.auth(a).status == 1:
""")
r("""    def due_test(self, a, d, cut):      ""","""    def kept_day(self, a, d, led):
        \"\"\"Both figures of the day go into HISTORY, and the one that the running cycle is charged by joins the sum: PAY-049, -133.\"\"\"
        s, k = self.figure(a, d)
        balance, purchases = SHUT, 0
        if self.auth(a).status == 1:
            v, last = led.cycles_closed, self.S == (d + 1) * DAY_NS
            u, late = (0, []) if last else (self.fresh_money[a], self.undone[a])
            balance = led.posted_balance - sum(r.refund_amount - r.debit for r in late) - u
            purchases = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v) + [r for r in late if r.credited_cycle == v]) - u
            if ds := [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]:
                balance -= self.set_aside(a, d, ds, lambda book, app: book.on_day(v, True, app, d), True)
                new = [e for e in ds if e.shown_on == v and e.reason != NOT_CREDITED]
                purchases -= self.set_aside(a, d, new, lambda book, app: book.on_day(v, False, app, d, True), False)
            purchases = max(0, purchases)
            led.interest_sum += max(0, balance) if led.grace else purchases
        setattr(s, f'balance{k}', balance)
        setattr(s, f'purchases{k}', purchases)

    def due_test(self, a, d, cut):      """)
r("""        if asked <= led.cycle_payments:
            return
        led.past_due = 1
        if self.R >= 3:
            repeat = any(self.statement(a, j).late_fee for j in range(max(0, c - 5), c + 1))
            led.cycle_late_fee = min(asked, self.LATE_FEE_REPEAT if repeat else self.LATE_FEE_FIRST)
            led.posted_balance += led.cycle_late_fee
""","""        if asked <= self.counted(a):
            return
        led.past_due = 1
        if self.R >= 3 and not (self.R >= 15 and led.cycle_late_fee):                       # PAY-054
            led.cycle_late_fee = self.late_fee(a, c, asked)
            led.posted_balance += led.cycle_late_fee
""")
r("""        left = max(0, z.new_balance - self.old_parts(a, c))
        if left > led.cycle_payments:
            if not led.grace & FROM_START:
                unpaid = left - led.cycle_payments
""","""        unpaid = max(0, self.known(a, c, 'missing')) if self.R >= 15 else max(0, z.new_balance - self.old_parts(a, c)) - led.cycle_payments       # PAY-187
        if unpaid > 0:
            if not led.grace & FROM_START:
""")
r("(t.late_fee if kept is None else kept) + i))","(t.late_fee if kept is None else kept) + i + (led.returned_interest if self.R >= 15 else 0)))")
r("""        led.interest_sum, led.grace = 0, led.grace >> 1
        if self.R >= 5:""","""        if self.R >= 15:
            for name, x in ('missing', t.new_balance), ('charged', i), ('next_charged', led.grace >> 1):
                self.note(a, c, name, x)
            led.returned_interest = 0
        led.interest_sum, led.grace = 0, led.grace >> 1
        if self.R >= 5:""")
r("        paid, fee = led.cycle_payments, 0\n","        paid, fee = self.counted(a), 0\n")
r("            fee = min(book.cap(i, v), book.amount(i, v))\n            led.past_due = 1\n","            fee = 0 if self.R >= 15 and led.cycle_late_fee else min(book.cap(i, v), book.amount(i, v))\n            led.past_due = 1\n")
r("class Damaged(Exception):\n","class Undecided(Exception):\n    \"\"\"What a run asks for that no line says: payments-design.md §19, questions 5 and 6.\"\"\"\n\n\nclass Damaged(Exception):\n")
open(f,'w').write(s)
