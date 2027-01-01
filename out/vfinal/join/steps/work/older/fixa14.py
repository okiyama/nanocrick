p='gym/card-year/third-model/joined/joined_a.py'; s=open(p).read()
def ed(a,b,n=1):
    global s
    if s.count(a)!=n: print('ERR',s.count(a),a[:90]); return
    s=s.replace(a,b)
ed("(1 to 13, 17, 20, 21)","(1 to 14, 17, 20, 21)")
ed("VERSIONS = (*range(1, 14), 17, 20, 21)","VERSIONS = (*range(1, 15), 17, 20, 21)")
ed("('ESTIMATE_LIFE_DAYS', 90, 1, 3_660, 13, TOP)]","('ESTIMATE_LIFE_DAYS', 90, 1, 3_660, 13, TOP),\n    ('PAYOUT_DAYS', 5, 0, 6, 14, TOP), ('PAYOUT_CYCLES', 6, 0, 255, 14, TOP)]")
ed("    'REFUND': dict(legs=(0, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0),\n                   debit=(28, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0)),",
"""    'REFUND': dict(legs=(0, 1, 0), reason=(1, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0),
                   take_back_s=(20, 4, 0), take_back_amount=(24, 4, 0), debit=(28, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0),
                   taken_back_cycle=(51, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0), taken_back_day=(60, 4, 0)),
    'PAYOUT': dict(legs=(0, 1, 0), request_s=(4, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), cycle=(50, 1, 0), day=(52, 4, 0), amount=(56, 8, 0),
                   received_day=(52, 4, 0), ended=(56, 4, 0)),  # a request place has the last two, the others day and amount: PAYOUT-026, -027""")
ed("12: (12, 'AUTH', MOST, 'credential'), 17:","12: (12, 'AUTH', MOST, 'credential'),\n    14: (14, 'PAYOUT', 1, 'payout_request'), 15: (14, 'REFUND', MOST, 'take_back_record'), 17:")
ed("    (17, 1, TOP, range(84, 128))]","    (14, 1, TOP, range(68, 128)), (15, 1, TOP, range(69, 128)), (17, 1, TOP, range(84, 128))]")
ed("(11, TOP, 'silence'),\n    (1, TOP,","(11, TOP, 'silence'),\n    (14, TOP, 'asked_payout'), (1, TOP,")
ed("""        self.slot_count = self.D0 + self.A * self.D
""","""        self.Y0 = self.D0 + self.A * self.D                 # the first PAYOUT slot
        self.asked, aged = (-(-self.DAYS // (self.PAYOUT_DAYS + 1)), -(-self.C // self.PAYOUT_CYCLES) if self.PAYOUT_CYCLES else 0) if R >= 14 else (0, 0)
        self.Y = (1 + self.asked + aged) * (R >= 14)        # PAYOUT-008
        self.slot_count = self.Y0 + self.A * self.Y
""")
ed("        if R >= 12 and (self.A - 1)","        if R >= 14 and self.PAYOUT_CYCLES == 1:             # PAYOUT-002\n            raise Refused('PAYOUT_CYCLES')\n        if R >= 12 and (self.A - 1)")
ed("('REFUND', self.D0), ('DISPUTE', self.slot_count)) if","('REFUND', self.D0), ('DISPUTE', self.Y0), ('PAYOUT', self.slot_count)) if")
ed("for k in range(self.F)]\n\n    # -- a record","for k in range(self.F)]\n    def payout(self, a, y): return Slot(self.t, self.Y0 + a * self.Y + y, 'PAYOUT')\n\n    # -- a record")
ed("    def fits_11(self, r):","""    def fits_14(self, r):                                   # PAYOUT-012, -013
        return divmod(u(r, 16, 4) - self.Y0, self.Y) == (u(r, 64, 4) - 1, 0)

    def fits_15(self, r):                                   # PAYOUT-017
        return (u(r, 16, 4) - self.Q0) // self.F == u(r, 64, 4) - 1

    def fits_11(self, r):""")
ed("""            self.fresh_money[a] = self.kept(a, led)
""","""            q = self.payout(a, 0) if self.R >= 14 else None
            if q and q.legs and not q.state:                # PAYOUT-047
                q.state, q.received_day = 1, (S - 1) // DAY_NS
            self.undone[a] = [r for r in self.refunds(a) if r.legs & 2 and r.state != TAKEN_BACK and self.take_back(a, r, led)]
            self.fresh_money[a] = self.kept(a, led)
""")
ed("rules, self.added, self.fresh_money = self.rows(APPROVAL_RULES), {}, {}","rules, self.added, self.fresh_money, self.undone = self.rows(APPROVAL_RULES), {}, {}, {}")
ed("                if r.legs and r.state == 0:","                if r.legs & 1 and r.state == 0:")
ed("            r.marks = NOT_POSTED if","            r.marks |= NOT_POSTED if")
ed("""            h = sum(r.new_part for r in self.credited(a, self.step_cycle, s.o // 64))""","""            h = sum(r.new_part for r in self.credited(a, self.step_cycle, s.o // 64)) + sum(r.new_part for r in self.undone[a] if r.approval_slot == s.o // 64 and r.credited_cycle == self.step_cycle)""")
ed('''    def old_parts(self, a, c):
        """What the refunds credited since statement c was cut have taken from it."""
        return sum(r.refund_amount - r.debit - r.new_part for r in self.credited(a, c + 1))
''','''    def old_parts(self, a, c, least=False):
        """What the refunds credited since statement c was cut have taken from it; least: for the minimum (PAYOUT-044, -137)."""
        back = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and (least or r.taken_back_day >= self.statement(a, c).due_day)]
        return sum(r.refund_amount - r.debit - r.new_part for r in self.credited(a, c + 1) + back)

    def take_back(self, a, r, led):                         # PAYOUT-038 to -042, -099 to -106, -140
        s, off, today = self.auth(a), r.refund_amount - r.debit, (self.S - 1) // DAY_NS
        room = s.credit_limit - led.posted_balance - led.confirmed_holds
        if r.state != 1 or r.take_back_amount != r.refund_amount or r.reason not in (1, 2, 3) or today > r.credited_day + 1 or r.marks & PAID_SINCE or room < off:
            r.marks |= TAKE_BACK_REFUSED
            r.legs &= ~2
            return False
        led.posted_balance += off
        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today
        for d in self.disputes(a):
            if d.approval_slot == r.approval_slot and r.approval_slot and d.reason != NOT_CREDITED and d.state == DISPUTED:
                d.refunded = max(0, d.refunded - off)
        return True

    def lent(self, a, c, d, unpaid):
        """The cent-days of an unpaid rest on which a refund stood that was then taken back in time: PAYOUT-136."""
        z = self.statement(a, c)
        back = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and not r.marks & AFTER_TEST and r.taken_back_day < z.due_day]
        return sum(min(unpaid, sum(r.refund_amount - r.debit - r.new_part for r in back if r.credited_day <= q < r.taken_back_day)) for q in range(z.cut_day, d + 1)) if back else 0

    # -- payouts of a credit balance: PAYOUT-047 to -061
    def pay(self, a, y, d, x, marks=0):
        q, led = self.payout(a, y), self.ledger(a)
        if q.state:
            return False
        q.state, q.marks, q.cycle, q.day, q.amount = 1, marks, led.cycles_closed, d, x
        led.posted_balance += x
        for r in self.credited(a):
            r.marks |= PAID_SINCE
        return True

    def asked_payout(self, a, d, cut):
        q, s, led = self.payout(a, 0), self.auth(a), self.ledger(a)
        if not q.state or q.received_day + self.PAYOUT_DAYS > d:
            return
        credit = -led.posted_balance
        x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds)
        if s.status == 1 and x > 0 and not self.pay(a, 1 + (d - self.START_DAY) // (self.PAYOUT_DAYS + 1), d, x, HELD_BACK * (x < credit)):
            return
        q.legs = q.request_s = q.state = q.received_day = 0
        q.ended += 1

    def aged_payout(self, a, c, d):                         # at the close of cycle c, its interest posted
        s, led, k = self.auth(a), self.ledger(a), self.PAYOUT_CYCLES
        credit = -led.posted_balance
        if k and c >= k - 1 and credit > 0 and all(self.statement(a, j).new_balance < 0 for j in range(c - k + 1, c)) and led.confirmed_holds <= s.credit_limit:
            self.pay(a, 1 + self.asked + c // k, d, credit)
''')
ed("""            owed = led.posted_balance if led.grace else led.cycle_purchases - sum(r.new_part for r in self.credited(a, led.cycles_closed))
""","""            late = [] if self.S == (d + 1) * DAY_NS else self.undone[a]                       # PAYOUT-135
            owed = led.posted_balance - sum(r.refund_amount - r.debit for r in late) if led.grace else \\
                led.cycle_purchases - sum(r.new_part for r in self.credited(a, led.cycles_closed) + [r for r in late if r.credited_cycle == led.cycles_closed])
""")
ed("max(0, z.new_balance - self.old_parts(a, c))) if self.R >= 9","max(0, z.new_balance - self.old_parts(a, c, True))) if self.R >= 9")
ed("                led.interest_sum += (left - led.cycle_payments) * (z.due_day + 1 - z.cut_day)","                unpaid = left - led.cycle_payments\n                led.interest_sum += unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, c, d, unpaid)")
ed("""            led.posted_balance += i
        t.previous""","""            led.posted_balance += i
        if self.R >= 14:
            self.aged_payout(a, c, d)
        t.previous""")
ed("    def book(self, a):\n        return BOOK(Reading(self), a)","    def book(self, a):\n        return (TakenBack if self.R >= 14 else BOOK)(Reading(self), a)")
ed("self.ledger, self.statement, self.auth, self.disputes, self.credited, self.slot = m.ledger, m.statement, m.auth, m.disputes, m.credited, m.at",
   "self.ledger, self.statement, self.auth, self.disputes, self.credited, self.slot = m.ledger, m.statement, m.auth, m.disputes, m.credited, m.at\n        self.refunds = m.refunds")
ed("""class Model:
    def __init__(self, R=21""",'''class TakenBack(BOOK):
    """The Book with refunds that were taken back: they came off for the statements and the days on which they stood (PAYOUT-137, -138), and
    `least` is the reading for the minimum (PAYOUT-044)."""

    def __init__(self, m, a):
        super().__init__(m, a)
        self.back_ = [r for r in m.refunds(a) if r.state == TAKEN_BACK]

    def off(self, i, least):                                # the refunds whose old part is off statement i
        rs = self.rs + [r for r in self.back_ if least or r.taken_back_day >= self.st[i].due_day]
        return [r for r in rs if r.credited_cycle == i + 1 and not r.marks & AFTER_TEST]

    def old(self, i, app=None, least=False):
        return sum(r.refund_amount - r.debit - r.new_part for r in self.off(i, least) if app in (None, r.approval_slot))

    def charged(self, i, app, least=False):
        before = [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i and r.approval_slot == app]
        if not self.named(app) and not before and not any(r.approval_slot == app for r in self.off(i, least)):
            return None
        q = self.m.slot(app)
        return max(0, q.posted - (q.last_cycle_posted if q.last_cycle > i else 0) - sum(r.refund_amount - r.debit for r in before) - self.old(i, app, least))

    def lives(self, i=None, day=None, least=False):
        def rest(d, x):
            there = day is not None and [r for r in self.on(day) if r.credited_day <= day] or []
            if i is not None:
                there = there + [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i] + self.off(i, least)
            there = [r for r in there if r.approval_slot == d.approval_slot and r.credited_day >= self.m.START_DAY + d.opened_on]
            return min(x, d.disputed - d.refunded) if d.refunded and there else x
        return rest

    def on(self, day): return self.rs + [r for r in self.back_ if r.credited_day <= day < r.taken_back_day]

    def fresh_left(self, j, app, day):
        keep, self.rs = self.rs, self.on(day)
        x = super().fresh_left(j, app, day)
        self.rs = keep
        return x

    def on_day(self, j, from_start, app, day, new_only=False):
        if new_only or self.back(j, from_start, day) is None:
            keep, self.rs = self.rs, self.on(day)
            x = super().on_day(j, from_start, app, day, new_only)
            self.rs = keep
            return x
        was = self.charged(j - 1, app)
        return None if was is None and not any(r.approval_slot == app for r in self.on(day)) else \\
            (self.m.slot(app).posted if was is None else was) + self.fresh_left(j, app, day)

    def left_out(self, i, t, missing=False, least=False):
        mine = (lambda d: d.reason == NOT_CREDITED and d.shown_on == i + 1) if missing else (lambda d: d.shown_on <= i)

        def most(app):
            x = self.charged(i, app, least)
            return None if x is None else max(0, x - sum(d.credited for d in self.ds if d.approval_slot == app and d.credited and d.closed_cycle <= i))
        return sum(disputes_refunds.left_out([d for d in self.counts(i) if mine(d)], [d for d in self.credits(t) if mine(d) and d.closed_cycle > i], most,
                                             lives=self.lives(i, least=least)).values())

    def cap(self, i, t):
        x, r = self.asked(i, t) + self.old(i) + self.left_out(i, t), self.old(i, least=True)
        x -= r + self.left_out(i, t, least=True)
        return max(0, min(x, disputes_refunds.minimum8(x + r, self.AF(i, i - 1, t) if i else 0, self.AJ(i, i, t))))


class Model:
    def __init__(self, R=21''')
ed("""        if led.grace:
            owed = led.posted_balance - self.set_aside(""","""        late = [] if self.S == (d + 1) * DAY_NS else self.undone[a]                           # PAYOUT-135
        if led.grace:
            owed = led.posted_balance - sum(r.refund_amount - r.debit for r in late) - self.set_aside(""")
ed("owed = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v)) \\","owed = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v) + [r for r in late if r.credited_cycle == v]) \\")
ed("                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day)\n","                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day) - self.lent(a, i, d, max(0, unpaid))\n")
ed("""        if s.legs == 0:
            s.legs, s.approval_slot, s.refund_amount""","""        if not s.legs & 1:                                  # a take-back may have come first
            s.legs, s.approval_slot, s.refund_amount""")
ed("s.merchant = 1, u(r, 68, 4), u(r, 24, 8), self.sec(r), u(r, 72, 4)\n","""s.merchant = s.legs | 1, u(r, 68, 4), u(r, 24, 8), self.sec(r), u(r, 72, 4)

    def take_back_record(self, r):                          # PAYOUT-031, -032
        s = self.at(u(r, 16, 4))
        if not s.legs & 2:
            s.legs, s.reason, s.take_back_s, s.take_back_amount = s.legs | 2, r[68], self.sec(r), u(r, 24, 8)

    def payout_request(self, r):                            # PAYOUT-029, -030
        s = self.at(u(r, 16, 4))
        if not s.legs:
            s.legs, s.request_s = 1, self.sec(r)
""")
ed("OVER_REFUNDED, NOT_POSTED, AFTER_TEST = 1, 2, 4             # REFUND.marks","OVER_REFUNDED, NOT_POSTED, AFTER_TEST, TAKE_BACK_REFUSED, PAID_SINCE = 1, 2, 4, 8, 16         # REFUND.marks\nTAKEN_BACK, HELD_BACK = 2, 1                                # REFUND.state, PAYOUT.marks")
open(p,'w').write(s)
