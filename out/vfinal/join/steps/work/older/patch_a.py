import re
U='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/gym/card-year/third-model/'
p=U+'joined/joined_a.py'
t=open(p,encoding='utf-8').read()
k=open(U+'approval-kinds/kinds_joined.py',encoding='utf-8').read()
def sub(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a)
    t=t.replace(a,b)
sub('(1 to 10, 12, 17, 20, 21) and a changed year, driven by tables.','(1 to 13, 17, 20, 21) and a changed year, driven by tables.')
sub('''requirement lines of docs/intent/gym/card-year/rules/, whose numbers stand beside them.  Integers only, standard library only.
''','''requirement lines of docs/intent/gym/card-year/rules/, whose numbers stand beside them.  Integers only, standard library only.
From version 13 on a step takes the approvals of a purchase together (settle_account).  What is judged again after a dispute is worked
out by the Book of ../disputes/disputes_refunds.py, which reads the table alone; the step around it stands here.
''')
sub("VERSIONS = (*range(1, 11), 12, 17, 20, 21)","VERSIONS = (*range(1, 14), 17, 20, 21)")
sub("import zlib\nsys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path'))\nimport evidence_a\n",
"import zlib\nfor _d in 'disputes', 'front-of-path':\n    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', _d))\nimport evidence_a\nimport disputes_refunds\n")
sub("PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED = range(6)\n","PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)\n")
sub("RECORDED, TAKEN, ADVISED, FINAL, SECOND_FINAL, BACK = 1, 2, 4, 8, 16, 32                  # APPROVAL.legs\nNO_APPROVAL, OVER_CLEARED, AFTER_END, UNREPORTED = 1, 2, 4, 32                            # APPROVAL.flags\n",
"RECORDED, TAKEN, ADVISED, FINAL, SECOND_FINAL, BACK, ESTIMATE, EXTENDING = (1 << k for k in range(8))                 # APPROVAL.legs\nNO_APPROVAL, OVER_CLEARED, AFTER_END, UNMATCHED, UNREPORTED = 1, 2, 4, 8, 32              # APPROVAL.flags\nDAY = 86_400\n")
sub("NEVER_ISSUED, ACTIVE, ENDED = range(3)\n","NEVER_ISSUED, ACTIVE, ENDED = range(3)\nENDS = CLEARED, EXPIRED, REVERSED, SERVED                   # the states of an approval that is over and was not declined\nDISPUTED, CREDITED, CREDITED_PART, DENIED, LAPSED, WITHDRAWN = range(1, 7)                # DISPUTE.state\nNOT_OPEN, NO_SUCH_POSTING, DUPLICATE, TOO_LATE, NOTHING_LEFT = range(7, 12)\nUPHELD, DENY, WITHDRAW = 1, 2, 3                            # DISPUTE.verdict\nUNAUTHORIZED, NOT_AS_AGREED, NOT_CREDITED = 1, 3, 4         # DISPUTE.reason\nIN_DISPUTE = 4                                              # STATEMENT.flags\nBOOK = disputes_refunds.Book\n")
sub("('ENTRY_MAX_ONLINE', 50_000, 0, MOST, 20, TOP), ('ENTRY_POINTS', 100, 0, 255, 20, TOP)]","('ENTRY_MAX_ONLINE', 50_000, 0, MOST, 20, TOP), ('ENTRY_POINTS', 100, 0, 255, 20, TOP),\n    ('D', 8, 0, 65_535, 11, TOP), ('ESTIMATE_DAYS', 30, 1, 3_660, 13, TOP), ('ESTIMATE_LIFE_DAYS', 90, 1, 3_660, 13, TOP)]")
sub("last_cycle_posted=(32, 4, 0), state=","last_cycle_posted=(32, 4, 0), first_number=(44, 2, 0), first_day=(46, 2, 0), state=")
sub("refund_s=(12, 4, 0), merchant=(16, 4, 0),\n                   state=(48, 1, 0), marks","refund_s=(12, 4, 0), merchant=(16, 4, 0),\n                   debit=(28, 4, 0), state=(48, 1, 0), marks")
sub("credited_day=(52, 4, 0), new_part=(56, 4, 0)),\n}","credited_day=(52, 4, 0), new_part=(56, 4, 0)),\n    'DISPUTE': {f: w for f, w in disputes_refunds.F['DISPUTE'].items()},                  # DISP-011 to -019\n}")
sub("    12: (12, 'AUTH', MOST, 'credential')","    9: (11, 'DISPUTE', MOST, 'claim'), 10: (11, 'DISPUTE', MOST, 'verdict'), 12: (12, 'AUTH', MOST, 'credential')")
sub("*((k, 10, TOP, (86, 87, *range(96, 128))) for k in LEGS),","*((k, 10, 12, (86, 87, *range(96, 128))) for k in LEGS),\n    *((k, 13, TOP, (86, 87, 96, *range(100, 128))) for k in LEGS), (9, 1, TOP, (75, *range(80, 128))), (10, 1, TOP, (*range(68, 72), *range(73, 128))),")
sub("    (2, 1, TOP, lambda f: f.amount > f.left),","    (2, 1, TOP, lambda f: f.amount > f.left and f.amount),                                # an amount of 0 asks for no credit: KINDS of version 13")
sub("(8, TOP, 'full_balance_test'), (1, TOP, 'cycle_close')]","(8, TOP, 'full_balance_test'), (11, TOP, 'silence'),\n    (1, TOP, 'cycle_close')]")
sub("        self.slot_count = self.Q0 + self.A * self.F\n","        self.D0 = self.Q0 + self.A * self.F                 # the first DISPUTE slot\n        self.slot_count = self.D0 + self.A * self.D\n        self.cases = {}\n")
sub("('APPROVAL', self.Q0), ('REFUND', self.slot_count))","('APPROVAL', self.Q0), ('REFUND', self.D0), ('DISPUTE', self.slot_count))")
sub("        first, slot, most, _ = RECORDS.get(k, (TOP, None, 0, None))\n        if self.R < first or not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or not 1 <= x <= most",
"        first, slot, most, _ = RECORDS.get(k, (TOP, None, 0, None))\n        least = 0 if self.R >= 13 and (k in LEGS and r[97] == 2 or k == 7) else 1\n        if self.R < first or not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or not least <= x <= most")
sub("        if k in LEGS and self.R >= 10 and not self.presented(r)","        if k in LEGS and self.R >= 13 and not (r[97] < 2 and u(r, 98, 2) == 0 or r[97] == 2 and u(r, 98, 2) < (app - self.P0) % self.N):\n            return False\n        if k in LEGS and self.R >= 10 and not self.presented(r)")
sub("    def fits_11(self, r):\n","""    def fits_9(self, r):
        h, acc, app, reason, part = u(r, 16, 4), u(r, 64, 4), u(r, 68, 4), r[72], r[73]
        if (h - self.D0) // self.D != acc - 1 or r[74] > self.C or not self.START_DAY <= u(r, 76, 4) < self.START_DAY + self.DAYS:
            return False
        if reason == NOT_CREDITED:
            return app == part == 0
        return reason in (UNAUTHORIZED, NOT_AS_AGREED) and part <= 31 and self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1

    def fits_10(self, r):
        return (u(r, 16, 4) - self.D0) // self.D == u(r, 64, 4) - 1 and r[72] in (UPHELD, DENY, WITHDRAW)

    def fits_11(self, r):
""")
sub("            s.presentation = r[84] + 8 * (r[85] >> 1) + 32 * result(r) + MARK * marked\n","""            s.presentation = r[84] + 8 * (r[85] >> 1) + 32 * result(r) + MARK * marked
        if self.R >= 13:
            s.legs |= (0, ESTIMATE, ESTIMATE | EXTENDING)[r[97]]
""")
# first number is taken also when the record is a second one
sub("        s = self.at(u(r, 16, 4))\n        if s.legs & RECORDED:\n            return\n        s.legs |= RECORDED\n","        s = self.at(u(r, 16, 4))\n        if self.R >= 13 and r[97] == 2 and s.first_number == 0:\n            s.first_number = u(r, 98, 2) + 1\n        if s.legs & RECORDED:\n            return\n        s.legs |= RECORDED\n")
sub("    def limit_set(self, r):\n","""    def claim(self, r):
        d = self.at(u(r, 16, 4))
        said = dict(reason=r[72], part=r[73], approval_slot=u(r, 68, 4), claim_amount=u(r, 24, 8), shown_on=r[74], posted_on=u(r, 76, 4) - self.START_DAY)
        if d.legs & 1:
            d.legs |= 4 * any(getattr(d, f) != x for f, x in said.items())
            return
        d.legs, d.claim_s = d.legs | 1, self.sec(r)
        for f, x in said.items():
            setattr(d, f, x)

    def verdict(self, r):
        d = self.at(u(r, 16, 4))
        if d.legs & 2:
            d.legs |= 8 * ((d.verdict, d.verdict_amount) != (r[72], u(r, 24, 8)))
            return
        d.legs, d.verdict, d.verdict_amount, d.verdict_s = d.legs | 2, r[72], u(r, 24, 8), self.sec(r)

    def limit_set(self, r):
""")
sub("""            self.window_close(a, w, led)
            for n in range(self.N):
""","""            self.window_close(a, w, led)
            if self.R >= 13:
                self.settle_account(a, led)
            for n in range(self.N if self.R < 13 else 0):
""")
sub("            x = self.window(led)                            # the payments\n","""            x = self.window(led)                            # the payments
            again = self.credited_now(a) if x and self.R >= 11 else []
            before = self.book(a).kept() if again else None
""")
sub("led.payments_u48 - x\n            self.step_cycle","led.payments_u48 - x\n            if again:                                       # a payment after a credit of the same cycle: judged again\n                self.set_right(a, again[0], before, self.first - 1)\n            self.step_cycle")
sub("            self.fresh_money[a] = self.kept(a, led)\n","            self.fresh_money[a] = self.kept(a, led)\n            self.claims(a)\n")
sub("""            r.new_part = max(0, min(in_cycle - T_new, x - max(0, q.posted - in_cycle - (T - T_new))))
""","""            if self.R >= 11:                                # DISP-156, -165: with no dispute the same as below
                won = [(d.credited, d.shown_on == c) for d in self.disputes(a) if d.approval_slot == r.approval_slot]
                taken = sum(o.debit for o in self.credited(a, None, r.approval_slot))
                standing = sum(y for y, _ in won) - taken
                r.debit = min(standing, max(0, T + x + standing - q.posted))
                led.posted_balance += r.debit
                e = q.posted - in_cycle - (T - taken - T_new) - sum(y for y, new in won if not new)
                r.new_part = max(0, min(in_cycle - T_new - sum(y for y, new in won if new), x - r.debit - max(0, e)))
            else:
                r.new_part = max(0, min(in_cycle - T_new, x - max(0, q.posted - in_cycle - (T - T_new))))
""")
sub("return sum(r.refund_amount - r.new_part for","return sum(r.refund_amount - r.debit - r.new_part for")
i=k.index("    def stands(self, s)"); j=k.index("\n\ndef chip(rec)")
kinds=k[i:j].replace(' in ENDED',' in ENDS').replace('*ENDED','*ENDS').replace('<= MAX','<= MOST').rstrip()+'\n'
assert 'super()' not in kinds
t=t.replace("    # -- refunds\n    def credited(","    # -- the approvals of a purchase together: KINDS of version 13\n"+kinds+"\n    # -- refunds\n    def credited(")
# days
sub("        if self.auth(a).status == 1:\n            u = 0","        if self.disputed(a):\n            return self.disputed_day(a, d)\n        if self.auth(a).status == 1:\n            u = 0")
sub("        led, c = self.ledger(a), self.last_statement(a, d)\n        if c is None:\n            return\n        z = self.statement(a, c)\n        asked","        led, c = self.ledger(a), self.last_statement(a, d)\n        if c is None:\n            return\n        if self.disputed(a):\n            return self.disputed_tests(a, c, d)\n        z = self.statement(a, c)\n        asked")
sub("        led, c = self.ledger(a), self.last_statement(a, d)\n        if c is None:\n            return\n        z = self.statement(a, c)\n        left","        led, c = self.ledger(a), self.last_statement(a, d)\n        if c is None or self.disputed(a):\n            return\n        z = self.statement(a, c)\n        left")
sub("        t, i = self.statement(a, c), 0\n","        kept = self.book(a).K(c - 1, c) if c and self.disputed(a) else None\n        t, i = self.statement(a, c), 0\n")
sub("max(2_500, b // 100 + t.late_fee + i))\n","max(2_500, b // 100 + (t.late_fee if kept is None else kept) + i))\n            t.flags |= IN_DISPUTE * any(d.state == DISPUTED for d in self.disputes(a))\n")
sub("    # -- the end of a step for an account\n",'''    # -- disputes: DISP-040 to -165
    def disputes(self, a):
        """The DISPUTE slots that hold something; each is one object for the whole run, since a Book tells them apart by it."""
        out = []
        for h in range(self.D0 + a * self.D, self.D0 + (a + 1) * self.D):
            if self.t[64 * h]:
                out.append(self.cases.setdefault(h, Slot(self.t, h, 'DISPUTE')))
        return out

    def disputed(self, a):
        return self.R >= 11 and any(DISPUTED <= d.state <= WITHDRAWN for d in self.disputes(a))

    def book(self, a):
        return BOOK(Reading(self), a)

    def credited_now(self, a):
        v = self.ledger(a).cycles_closed
        return [d for d in self.disputes(a) if disputes_refunds.found(d) and d.state != DISPUTED and d.closed_cycle == v]

    def takes_off(self, a, app, by=None):
        """What the credited refunds that name an approval take off: DISP-157."""
        return sum(r.refund_amount - r.debit for r in self.credited(a, None, app))

    def left(self, a, app):                                 # DISP-142
        won = sum(d.credited for d in self.disputes(a) if d.reason != NOT_CREDITED and d.approval_slot == app)
        return max(0, self.at(app).posted - self.takes_off(a, app) - won)

    def day_of(self, second):
        return max(self.first, min((self.S - 1) // DAY_NS, self.START_DAY - 1 + second // DAY))

    def claims(self, a):                                    # the claims of a step, then its verdicts
        ds = self.disputes(a)
        for d in ds:
            if d.legs & 1 and d.state == 0:
                self.open_dispute(a, d)
        for d in ds:
            if d.state == DISPUTED and d.legs & 2 and self.day_of(d.verdict_s) <= self.START_DAY + d.resolve_on:
                x = min(d.verdict_amount, d.disputed) if d.verdict == UPHELD else 0
                state = {UPHELD: CREDITED if x == d.disputed else CREDITED_PART, DENY: DENIED, WITHDRAW: WITHDRAWN}[d.verdict]
                self.end_dispute(a, d, state, x, (self.S - 1) // DAY_NS, self.first - 1)
                if state == WITHDRAWN:
                    d.credited_on = self.day_of(d.verdict_s) - self.START_DAY

    def open_dispute(self, a, d):
        led, r, day, g = self.ledger(a), self.day_of(d.claim_s), self.START_DAY + d.posted_on, d.shown_on
        v, of_purchase = led.cycles_closed, d.reason != NOT_CREDITED
        others = [e for e in self.disputes(a) if e is not d and DISPUTED <= e.state <= WITHDRAWN]
        about = disputes_refunds.error_place
        again = [e for e in others if e.state != WITHDRAWN and e.reason == d.reason and about(e) == about(d)]
        shown = g <= v and day <= (self.S - 1) // DAY_NS and (g == 0 or day >= self.statement(a, g - 1).cut_day) \\
            and (g == v or day <= self.statement(a, g).cut_day)
        posting = not of_purchase or self.at(d.approval_slot).posted and self.at(d.approval_slot).parts >> d.part & 1
        room = d.claim_amount if not of_purchase else self.left(a, d.approval_slot) \\
            - sum(e.disputed for e in others if e.state == DISPUTED and e.approval_slot == d.approval_slot)
        for state, applies in ((NOT_OPEN, self.auth(a).status != 1), (NO_SUCH_POSTING, not shown or not posting), (DUPLICATE, again),
                               (TOO_LATE, d.reason != UNAUTHORIZED and g < v and r > self.statement(a, g).cut_day + 60), (NOTHING_LEFT, room <= 0)):
            if applies:
                d.state = state
                return
        d.state, d.disputed, d.opened_on = DISPUTED, min(d.claim_amount, room), r - self.START_DAY
        cuts = [k for k in range(r, r + 124) if date(k).day == self.auth(a).cycle_day]        # the close of the cycle of the receipt and the two after it
        d.resolve_on = min(r + 90, cuts[2]) - self.START_DAY
        d.marks = 0 if led.grace else disputes_refunds.A.SET_ASIDE
        file = [e for e in others if about(e) == about(d)]
        d.turn, d.beside = len(file) + 1, sum(e.turn for e in file if e.state == DISPUTED)

    def end_dispute(self, a, d, state, wrong, day, summed):
        """Ends a dispute of which `wrong` was found wrong; `summed`: the last day whose addition is in LEDGER.interest_sum."""
        led = self.ledger(a)
        x = min(wrong, self.left(a, d.approval_slot)) if d.reason != NOT_CREDITED else wrong                # DISP-143
        before = self.book(a).kept() if wrong else None
        d.state, d.closed_cycle = state, led.cycles_closed
        if wrong:
            d.credited, d.credited_on = x, day - self.START_DAY
            led.posted_balance -= x
            self.set_right(a, d, before, summed, d)

    def set_right(self, a, d, before, summed, new=None):
        """The fees and the interest that the cut statements no longer bear go back, and the running cycle is made to fit: DISP-085 to -094."""
        led, now = self.ledger(a), self.book(a)
        (fees0, costs0, first0, second0), (fees1, costs1, first1, second1) = before, now.kept()
        fees, costs = ([x - y for x, y in zip(*pair)] for pair in ((fees0, fees1), (costs0, costs1)))
        d.fee_credited += sum(fees)
        d.interest_credited += sum(costs)
        led.posted_balance -= sum(fees) + sum(costs)
        v = led.cycles_closed
        every = now.credits(v)
        older = [e for e in every if e is not new]
        if first1 or second1:
            fall = now.weigh(v, first0, summed, ([], older), ([], every), fees, costs) + (now.regained(v, v) if first0 and not first1 else 0)
        elif first0 or second0:
            fall = led.interest_sum
        else:
            fall = now.weighed(v, False, summed, ([], older), ([], every), lambda e: e.shown_on == v and e.reason != NOT_CREDITED)
        led.interest_sum, led.grace = max(0, led.interest_sum - fall), first1 * FROM_START | second1 * NOT_IN_FULL

    def set_aside(self, a, d, ds, most, below):
        """What the disputes ds keep out of the balance of day d: at most `most(approval)` of a purchase; `below`: beside what they have credited."""
        book, found = self.book(a), disputes_refunds.found
        out = disputes_refunds.left_out([e for e in ds if book.aside_on(e, d)], [e for e in ds if found(e) and e.state != DISPUTED], lambda app: most(book, app))
        won = lambda app: sum(e.credited for e in ds if (e.approval_slot if e.reason != NOT_CREDITED else 0) == app) if below else 0
        return sum(max(0, x - won(app)) for app, x in out.items())

    def disputed_day(self, a, d):                           # DISP-097, -098
        led = self.ledger(a)
        if self.auth(a).status != 1:
            return
        v, ds = led.cycles_closed, [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
        u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]
        if led.grace:
            owed = led.posted_balance - self.set_aside(a, d, ds, lambda book, app: book.on_day(v, True, app, d), True)
        else:
            new = [e for e in ds if e.shown_on == v and e.reason != NOT_CREDITED]
            owed = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v)) \\
                - self.set_aside(a, d, new, lambda book, app: book.on_day(v, False, app, d, True), False)
        led.interest_sum += max(0, owed - u)

    def disputed_tests(self, a, i, d):
        """Both tests of a due day for an account with a dispute: the minimum, then the whole balance."""
        led, book, z, v = self.ledger(a), self.book(a), self.statement(a, i), i + 1
        paid, fee = led.cycle_payments, 0
        if paid < book.Q(i, v):
            fee = min(book.cap(i, v), book.amount(i, v))
            led.past_due = 1
        if paid < book.B(i, v):
            if not led.grace & FROM_START:
                ds = [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
                missing = sum(e.credited for e in ds if e.reason == NOT_CREDITED and e.shown_on == v)
                shown = [e for e in ds if e.shown_on <= i or e.reason == NOT_CREDITED]
                unpaid = book.owed(i, v) - paid - missing - self.set_aside(a, d, shown, lambda book, app: book.charged(i, app), True)
                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL
        led.cycle_late_fee = fee or led.cycle_late_fee
        led.posted_balance += fee

    def silence(self, a, d, cut):                           # DISP-063: nobody decided until the last day
        for e in self.disputes(a):
            if e.state == DISPUTED and self.START_DAY + e.resolve_on == d:
                self.end_dispute(a, e, LAPSED, e.disputed, d, d)

    # -- the end of a step for an account
''')
sub("class Model:\n",'''class Reading:
    """A table as the Book of ../disputes/disputes_refunds.py reads it."""

    def __init__(self, m):
        self.C, self.START_DAY, self.FIRST, self.REPEAT = m.C, m.START_DAY, m.LATE_FEE_FIRST, m.LATE_FEE_REPEAT
        self.ledger, self.statement, self.auth, self.disputes, self.credited, self.slot = m.ledger, m.statement, m.auth, m.disputes, m.credited, m.at


class Model:
''')
t=t.replace("def takes_off(self, a, app, by=None)","def takes_off(self, a, app)")
open(p,'w',encoding='utf-8').write(t)
t=open(p,encoding='utf-8').read()
sub("""        before, was = s.hold + s.posted, s.state
        self.confirmed = False
        for rule in rules:
            rule(s, led)
        if self.R >= 20 and s.presentation & MARK:          # ENTRY-029
            self.give_back(self.auth(a), before + (s.request_amount if self.confirmed else 0) - s.hold - s.posted)
""","""        self.confirmed = False
        for rule in rules:
            rule(s, led)
""")
sub("""        if self.R >= 20:
            for s in every:
""","""        if self.R >= 20:                                    # ENTRY-029
            for s in every:
""")
open(p,'w',encoding='utf-8').write(t)
