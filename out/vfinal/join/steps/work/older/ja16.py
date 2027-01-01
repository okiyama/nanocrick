import sys
p='line16/gym/card-year/third-model/joined/joined_a.py'; s=open(p).read()
def R(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a[:90]); s=s.replace(a,b)
R("VERSIONS = (*range(1, 16), 17, 20, 21)","VERSIONS = (*range(1, 18), 20, 21)")
R("('PLACES', 0, 0, 65_535, 15, TOP)]                                 # PLACES 0: the least","('PLACES', 0, 0, 65_535, 15, TOP), ('OFFERS', 0, 0, 1, 16, TOP)]       # PLACES 0: the least")
R("KEPT_DAYS, KEPT_STATEMENTS, HISTORY, SHUT = 92, 4, 24, -1 << 63                                # of HISTORY: PAY-035, -036\n",
"""KEPT_DAYS, KEPT_STATEMENTS, HISTORY, SHUT = 92, 4, 24, -1 << 63                                # of HISTORY: PAY-035, -036
IN_OFFER = 16                                               # APPROVAL.flags
PROMOTIONAL, DEFERRED = 1, 2                                # OFFER.offer_kind
RUNNING, OFFER_ENDED, REFUSED_NOT_OPEN, REFUSED_RATE = range(1, 5)                        # OFFER.state
""")
R("    'DISPUTE': {f: w for f","""    'OFFER': dict(received=(0, 1, 0), offer_kind=(1, 1, 0), rate=(2, 2, 0), least_amount=(4, 4, 0), window_cycles=(8, 1, 0), further_cycles=(9, 1, 0),
                  state=(10, 1, 0), grace=(11, 1, 0), first_day=(12, 2, 0), last_day=(14, 2, 0), end_day=(16, 2, 0), offer_interest_sum=(24, 8, 1),
                  offer_balance=(40, 8, 1), offer_purchases=(48, 8, 1), accrued_sum=(56, 8, 1)),                                                 # OFFER-027
    'OFFER_STATEMENT': dict(offer_balance=(0, 8, 1), offer_purchases=(8, 8, 1), offer_paid=(16, 8, 1), offer_interest_sum=(24, 8, 1), accrued_sum=(32, 8, 1),
                            status=(40, 1, 0), flags=(41, 1, 0)),                                                                                # OFFER-030
    'DISPUTE': {f: w for f""")
R("17: (17, 'AUTH', MOST, 'late_answer')}","16: (16, 'OFFER', MOST, 'rate_offer'),\n    17: (17, 'AUTH', MOST, 'late_answer')}")
R("    (20, 1, TOP, (70, 71, *range(80, 128)))]","    (20, 1, TOP, (70, 71, *range(80, 128))), (16, 1, TOP, range(73, 128))]")
R("""class Undecided(Exception):""","""def closing(d, day):
    \"\"\"The first day from d on whose day of the month is `day`.\"\"\"
    return next(k for k in range(d, d + 32) if date(k).day == day)


def later(d, day, n):
    \"\"\"The closing day n cycles after the closing day d.\"\"\"
    return later(closing(d + 1, day), day, n - 1) if n else d


def split(P, S, O, m, turned):
    \"\"\"What of the payments P of a cycle the offer part and the standard part of the last statement get: OFFER-046, -047.\"\"\"
    least = min(P, m)
    to_offer = min(least, O)
    to_standard, rest = least - to_offer, P - least
    if turned:
        x = min(rest, O - to_offer)
        return to_offer + x, to_standard + min(rest - x, S - to_standard)
    x = min(rest, S - to_standard)
    return to_offer + min(rest - x, O - to_offer), to_standard + x


class Undecided(Exception):""")
R("self.slot_count = self.H0 + self.A * HISTORY * (R >= 15)\n","""self.O0 = self.H0 + self.A * HISTORY * (R >= 15)    # the first OFFER slot
        self.Z0 = self.O0 + self.A * self.OFFERS            # the first OFFER_STATEMENT slot
        self.slot_count = self.Z0 + self.A * self.C * self.OFFERS
""")
R("('HISTORY', self.slot_count)) if h < end)","('HISTORY', self.O0), ('OFFER', self.Z0), ('OFFER_STATEMENT', self.slot_count)) if h < end)")
R("    def payout(self, a, y): return","    def offer(self, a): return Slot(self.t, self.O0 + a, 'OFFER')\n    def offer_statement(self, a, c): return Slot(self.t, self.Z0 + a * self.C + c, 'OFFER_STATEMENT')\n    def payout(self, a, y): return")
R("    def fits_11(self, r):","""    def fits_16(self, r):                                   # OFFER-013 to -018
        acc, kind = u(r, 64, 4), r[68]
        return (1 <= acc <= self.A and u(r, 16, 4) == self.O0 + acc - 1 and kind in (PROMOTIONAL, DEFERRED) and 1 <= r[69] <= 12 and 6 <= r[72] <= 36
                and u(r, 70, 2) <= 10_000 * (kind == PROMOTIONAL))

    def fits_11(self, r):""")
R("    def limit_set(self, r):","""    def rate_offer(self, r):                                # OFFER-023 to -025
        o = self.at(u(r, 16, 4))
        if not o.received:
            o.received, o.offer_kind, o.rate, o.least_amount, o.window_cycles, o.further_cycles = 1, r[68], u(r, 70, 2), u(r, 24, 8), r[69], r[72]

    def limit_set(self, r):""")
# the step
R("self.added, self.fresh_money, self.undone = self.rows(APPROVAL_RULES), {}, {}, {}","self.added, self.fresh_money, self.undone, self.new2, self.late2 = self.rows(APPROVAL_RULES), {}, {}, {}, {}, {}")
R("            if self.R >= 15:\n                self.payments_and_returns(a, led)","""            if self.runs(a):
                self.new_debits(a, led)
            if self.R >= 15:
                self.payments_and_returns(a, led)""")
R("            self.claims(a)\n        for d in","""            self.claims(a)
            if self.OFFERS:
                self.take_in(a)
                if self.offer(a).state in (RUNNING, OFFER_ENDED) and (self.disputed(a) or any(y.state == RETURNED for _, y in self.places(a))):
                    raise Undecided('a dispute or a returned payment beside an offer')                                    # OFFER-134
        for d in""")
R("        led.posted_balance, led.cycle_payments = led.posted_balance - x, led.cycle_payments + x\n","""        taken = self.taken(a)
        led.posted_balance, led.cycle_payments = led.posted_balance - x, led.cycle_payments + x
        self.less(a, led, x, taken)
""")
R("        s.posted += d\n        led.posted_balance += d\n","""        if self.runs(led.h - self.L0) and not s.posted and self.member(s):
            s.flags |= IN_OFFER
        s.posted += d
        led.posted_balance += d
""")
R("    # -- the approvals of a purchase together: KINDS","""    # -- an offer of the issuer: OFFER-034 to -083, -122 to -133.  `standard` is the balance of the account less the offer balance
    def runs(self, a):
        return self.OFFERS == 1 and self.offer(a).state == RUNNING

    def member(self, s):                                    # OFFER-040, -041
        o = self.offer((s.h - self.P0) // self.N)
        confirmed = s.legs & RECORDED and self.R >= CODE_OPENS.get(s.response, TOP) and (s.response != 6 or s.legs & ADVISED)
        second, amount = (s.request_s, s.request_amount) if confirmed else (s.clearing_s, s.clearing_amount)
        return o.first_day <= self.START_DAY - 1 + second // DAY <= o.last_day and amount >= o.least_amount

    def turned(self, a, day):                               # the last two cycles of deferred interest
        o, k = self.offer(a), self.auth(a).cycle_day
        return o.state == RUNNING and o.offer_kind == DEFERRED and o.end_day <= later(closing(day, k), k, 1)

    def of_offer(self, a, r):                               # a refund of a purchase of the running offer
        return self.runs(a) and r.approval_slot and not r.marks & NOT_POSTED and self.at(r.approval_slot).flags & IN_OFFER

    def parts_left(self, a, c, refunds):                    # OFFER-122: S, O and m of statement c less the old parts of refunds
        z = self.statement(a, c)
        O = self.offer_statement(a, c).offer_balance
        S = max(0, z.new_balance - O)
        for r in refunds:
            old = r.refund_amount - r.debit - r.new_part
            if self.of_offer(a, r):
                O -= old
            else:
                S -= old
        S, O = max(0, S + min(0, O)), max(0, O + min(0, S))
        return S, O, min(z.minimum_due, S + O)

    def taken(self, a):
        \"\"\"What the payments and the refunds of the cycle have taken from the offer part and the standard part of the last statement.\"\"\"
        led = self.ledger(a)
        v = led.cycles_closed
        if not self.runs(a) or not 1 <= v <= self.C:
            return 0, 0
        whole, left = self.parts_left(a, v - 1, []), self.parts_left(a, v - 1, self.credited(a, v))
        to_offer, to_standard = split(led.cycle_payments, *left, self.turned(a, self.first))
        return whole[1] - left[1] + to_offer, whole[0] - left[0] + to_standard

    def less(self, a, led, x, before, new=0, of_offer=False):
        \"\"\"The balance has fallen by x, `new` of it for a purchase of this cycle: OFFER-045, -050, -123, -124.\"\"\"
        if not self.runs(a):
            return
        o, now = self.offer(a), self.taken(a)
        standard = led.posted_balance + x - o.offer_balance
        b = {'standard': standard - (now[1] - before[1]), 'offer': o.offer_balance - (now[0] - before[0])}
        rest = x - sum(now) + sum(before) - new
        order = ('offer', 'standard') if self.turned(a, self.first) else ('standard', 'offer')
        for amount, names in (new, ('offer', 'standard') if of_offer else ('standard', 'offer')), (rest, order):
            for name in names:
                y = min(amount, max(0, b[name]))
                b[name], amount = b[name] - y, amount - y
            b['standard'] -= amount                         # a credit
        o.offer_balance = b['offer']
        assert sum(b.values()) == led.posted_balance and b['offer'] >= 0 and not (b['offer'] and b['standard'] < 0), b

    def debit(self, a, led, standard, offer):
        \"\"\"The balance has risen by new debits; a credit covers them, the dearer first, in the last two cycles the offer's first: OFFER-051.\"\"\"
        o = self.offer(a)
        credit = max(0, o.offer_balance + standard + offer - led.posted_balance)
        o.offer_balance += offer - min(offer, credit if self.turned(a, self.first) else max(0, credit - standard))

    def new_debits(self, a, led):
        o, mine = self.offer(a), [d for s, d in self.added.get(led.o, ()) if s.flags & IN_OFFER]
        o.offer_purchases += sum(mine)
        self.debit(a, led, sum(d for _, d in self.added.get(led.o, ())) - sum(mine), sum(mine))

    def take_in(self, a):                                   # OFFER-035 to -037
        o, s = self.offer(a), self.auth(a)
        if not o.received or o.state:
            return
        if s.status != 1:
            o.state = REFUSED_NOT_OPEN
        elif o.rate >= s.rate:
            o.state = REFUSED_RATE
        else:
            k = closing((self.S - 1) // DAY_NS, s.cycle_day)
            o.state, o.first_day = RUNNING, k + 1
            o.last_day = later(k, s.cycle_day, o.window_cycles)
            o.end_day = later(o.last_day, s.cycle_day, o.further_cycles)

    def two_sums(self, a, d, led, late):                    # OFFER-054 to -057, -125
        o, v = self.offer(a), led.cycles_closed
        u, w = self.new2[a] if late else (0, 0)
        gone, back = self.late2[a] if late else (0, 0)
        standing = self.credited(a, v) + [r for r in self.undone[a] * late if r.credited_cycle == v]
        x, y = led.posted_balance - o.offer_balance - u - gone, o.offer_balance - w - back
        x, y = max(0, x + min(0, y)), max(0, y + min(0, x))
        theirs = sum(r.new_part for r in standing if not self.of_offer(a, r))
        mine = sum(r.new_part for r in standing if self.of_offer(a, r))
        led.interest_sum += x if led.grace else max(0, led.cycle_purchases - o.offer_purchases - theirs - u)
        if o.offer_kind == DEFERRED:
            o.accrued_sum += y
        else:
            o.offer_interest_sum += y if o.grace else max(0, o.offer_purchases - mine - w)

    def two_tests(self, a, c, d):                           # OFFER-061 to -064, -126, -130
        led, o, z = self.ledger(a), self.offer(a), self.statement(a, c)
        gone = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and not r.marks & AFTER_TEST]
        stood = [r for r in self.credited(a, c + 1) if not r.marks & AFTER_TEST] + [r for r in gone if r.taken_back_day >= z.due_day]
        gone = [r for r in gone if r.taken_back_day < z.due_day]
        left = self.parts_left(a, c, stood)
        paid = split(led.cycle_payments, *left, self.turned(a, d))
        for slot, k, total in (led, 0, 'interest_sum'), (o, 1, 'offer_interest_sum'):
            unpaid = left[k] - paid[1 - k]
            if unpaid > 0 and (slot is led or o.offer_kind == PROMOTIONAL):
                if not slot.grace & FROM_START:
                    lent = sum(min(unpaid, left[k] - self.parts_left(a, c, stood + [r for r in gone if r.credited_day <= q < r.taken_back_day])[k])
                               for q in range(z.cut_day, d + 1)) if gone else 0
                    setattr(slot, total, getattr(slot, total) + unpaid * (z.due_day + 1 - z.cut_day) - lent)
                slot.grace |= NOT_IN_FULL

    def offer_close(self, a, c, d, led, i):
        \"\"\"The interest of the offer and, on its last day, its end -> the interest of the cycle: OFFER-067 to -079.\"\"\"
        o, z, rate = self.offer(a), self.offer_statement(a, c), self.auth(a).rate
        q = o.offer_interest_sum if o.grace else 0
        own, accrued = q * o.rate // 3_650_000, 0
        led.posted_balance += own
        o.offer_balance = max(0, o.offer_balance + min(own, led.posted_balance - o.offer_balance))                     # a credit takes i1 first, then i2
        left, ends = o.offer_balance, d == o.end_day
        if ends and left and o.offer_kind == DEFERRED:
            accrued = o.accrued_sum * rate // 3_650_000
            led.posted_balance += accrued
        if d >= o.first_day - 1:
            z.offer_balance, z.offer_purchases = 0 if ends else left, o.offer_purchases
            z.offer_paid = (self.offer_statement(a, c - 1).offer_balance if c else 0) + o.offer_purchases + own - left
            z.offer_interest_sum, z.accrued_sum, z.status, z.flags = q, o.accrued_sum, 1, o.grace >> 1
        o.offer_purchases = o.offer_interest_sum = 0
        o.grace >>= 1
        if ends:
            o.state, o.grace, o.offer_balance, o.accrued_sum = OFFER_ENDED, 0, 0, 0
            self.new2[a] = sum(self.new2[a]), 0             # OFFER-059
        return i + own + accrued

    # -- the approvals of a purchase together: KINDS""")
# refunds
R("        c, x = led.cycles_closed, r.refund_amount\n        led.posted_balance -= x\n","        c, x, taken = led.cycles_closed, r.refund_amount, self.taken(a)\n        led.posted_balance -= x\n")
R("        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS\n","        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS\n        self.less(a, led, x - r.debit, taken, r.new_part, self.of_offer(a, r))\n")
R("""        total = 0
        for s, x in self.added.get(led.o, ()):""","""        total, self.new2[a] = 0, (0, 0)
        for s, x in self.added.get(led.o, ()):""")
R("            total += min(x, s.last_cycle_posted - h) if self.R >= 9 else x\n","""            x = min(x, s.last_cycle_posted - h) if self.R >= 9 else x
            total += x
            mine = x if self.runs(a) and s.flags & IN_OFFER else 0
            self.new2[a] = self.new2[a][0] + x - mine, self.new2[a][1] + mine
""")
R("""        led.posted_balance += off
        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today
""","""        taken, had, same = self.taken(a), self.offer(a).offer_balance if self.OFFERS else 0, r.credited_cycle == led.cycles_closed
        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today
        if self.runs(a):                                    # OFFER-127, -128: what it had taken from the statement comes back there, the rest is a new debit
            o, now = self.offer(a), self.taken(a)
            led.posted_balance += sum(taken) - sum(now)
            o.offer_balance += taken[0] - now[0]
            rest = off - sum(taken) + sum(now)
            led.posted_balance += rest
            self.debit(a, led, *((0, rest) if self.of_offer(a, r) else (rest, 0)))
            s_, o_ = self.late2.get(a, (0, 0))
            self.late2[a] = s_ + off - (o.offer_balance - had), o_ + o.offer_balance - had
        else:
            led.posted_balance += off
""")
R("self.undone[a] = [r for r in","self.late2[a] = 0, 0\n            self.undone[a] = [r for r in")
# the days
R("            led.interest_sum += max(0, balance) if led.grace else purchases\n","""            if self.runs(a):
                self.two_sums(a, d, led, not last)
            else:
                led.interest_sum += max(0, balance) if led.grace else purchases
""")
R("""        if c is None or self.disputed(a):
            return
        z = self.statement(a, c)
        unpaid""","""        if c is None or self.disputed(a):
            return
        if self.runs(a):
            return self.two_tests(a, c, d)
        z = self.statement(a, c)
        unpaid""")
R("            led.posted_balance += i\n        if self.R >= 14:","            led.posted_balance += i\n            if self.runs(a):\n                i = self.offer_close(a, c, d, led, i)\n        if self.R >= 14:")
R("""    def texts(self, a):
        \"\"\"For each cut""","""    def texts(self, a):
        return self.texts_2(a) if self.OFFERS else self.texts_1(a)

    def texts_2(self, a):                                   # OFFER-084 to -091, -121
        \"\"\"The same, and where the statement has an offer: the amount for that date, and the figures of the offer.\"\"\"
        rate, o, out, total, year = self.auth(a).rate, self.offer(a), [], 0, None
        percent = lambda r: '%d.%02d%%' % divmod(r, 100)
        for c in range(min(self.C, self.ledger(a).cycles_closed)):
            t, z = self.statement(a, c), self.offer_statement(a, c)
            own, due = [q * r // 3_650_000 for q, r in ((t.interest_sum, rate), (z.offer_interest_sum, o.rate), (z.accrued_sum, rate))], str(date(t.due_day))
            left = (self.offer_statement(a, c - 1).offer_balance if c else 0) + z.offer_purchases + own[1] - z.offer_paid
            ends = z.status and t.closing_day == o.end_day
            pending, charged = (0, own[2] if left > 0 and o.offer_kind == DEFERRED else 0) if ends else (own[2], 0)
            total = (total if date(t.closing_day).year == year else 0) + own[0] + own[1] + charged
            year = date(t.closing_day).year
            O, S = z.offer_balance, t.new_balance - z.offer_balance
            ahead = z.status and o.offer_kind == DEFERRED and t.closing_day < o.end_day <= later(t.closing_day, self.auth(a).cycle_day, 2)
            avoid = None if S <= 0 or rate == 0 else 'none' if t.flags & NOT_IN_FULL else due
            line = (percent(rate), t.interest_sum, own[0], total, avoid)
            if z.status:
                need = None if avoid in (None, 'none') else S + O if ahead else S + min(t.minimum_due, O)
                line += (need, 'deferred', None) if o.offer_kind == DEFERRED else (need, 'promotional', percent(o.rate))
                line += O, z.offer_purchases, z.offer_paid
                line += (pending, charged, bool(ahead and O)) if o.offer_kind == DEFERRED else \\
                    (z.offer_interest_sum, own[1], due if O and o.rate and not z.flags & 1 else None)
                line += str(date(o.end_day)),
            out.append(line)
        return out

    def texts_1(self, a):
        \"\"\"For each cut""")
R("taken, had, same = self.taken(a), self.offer(a).offer_balance if self.OFFERS else 0, r.credited_cycle == led.cycles_closed","taken, had = self.taken(a), self.offer(a).offer_balance if self.OFFERS else 0")
open(p,'w').write(s)
