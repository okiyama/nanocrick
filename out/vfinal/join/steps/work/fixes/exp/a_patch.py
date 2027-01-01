"""Applied to joined_a.py and disputes_refunds.py as step 16 left them."""
import subprocess
W='/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/'; T='gym/card-year/third-model/'
def load(f): return subprocess.run(['git','-C',W,'show','HEAD:'+T+f],capture_output=True,text=True,check=True).stdout
def ed(t,*p):
    for a,b in p:
        assert t.count(a)==1,(t.count(a),a[:110]); t=t.replace(a,b)
    return t
t=load('disputes/disputes_refunds.py')
t=ed(t,("""            there = d.refunded and any(self.m.START_DAY + d.opened_on <= r.credited_day
                                       and (day is not None and r.credited_day <= day or i is not None and (r.credited_cycle <= i or r.credited_cycle == i + 1 and not r.marks & AFTER_TEST))
                                       for r in self.named(d.approval_slot))
            return min(x, d.disputed - d.refunded) if there and 'T7' not in WRONG else x
""","""            since = [r for r in self.named(d.approval_slot) if self.m.START_DAY + d.opened_on <= r.credited_day]
            there = [r for r in since if day is not None and r.credited_day <= day
                     or i is not None and (r.credited_cycle <= i or r.credited_cycle == i + 1 and not r.marks & AFTER_TEST)]
            return min(x, d.disputed - returned(d, since, there)) if d.refunded and there and 'T7' not in WRONG else x
"""),("def old_part(r):","""def returned(d, since, there):
    \"\"\"What the refunds that have come off there have returned of a dispute: all that is returned, less what the later ones take off (DISP-168).\"\"\"
    return max(0, d.refunded - (0 if 'T10' in WRONG else sum(net(r) for r in since if all(r is not s for s in there))))


def old_part(r):"""),("the joined rules that are left out: T1 to T9","the joined rules that are left out: T1 to T10"))
open(W+T+'disputes/disputes_refunds.py','w').write(t)

t=load('joined/joined_a.py')
t=ed(t,
("take_back_s=(20, 4, 0), take_back_amount=(24, 4, 0), debit=(28, 4, 0), state","take_back_s=(20, 4, 0), take_back_amount=(24, 4, 0), debit=(28, 4, 0), raised=(32, 4, 0), stays=(36, 4, 0), state"),
("returns_refused=(2, 2, 0), amount=(4, 4, 0), refused_count=(8, 4, 0), refused_sum","returns_refused=(2, 2, 0), amount=(4, 4, 0), refused_count=(8, 4, 0), sum0=(12, 4, 0), sum1=(36, 4, 0), sum2=(60, 4, 0), refused_sum"),
# what a Book reads
("""        self.refunds, self.places, self.R = m.refunds, m.places, m.R

""","""        self.places, self.R, self.went_back, self.unjudged, self.payouts = m.places, m.R, m.went_back, m.unjudged, m.payouts


class Judged:
    \"\"\"A cut statement as it would be without the payments that came back (PAY-195 to -198): the fields are worked out when the Book asks for them.\"\"\"

    def __init__(self, book, k, z, sum_):
        self.book, self.k, self.z, self.interest_sum = book, k, z, sum_

    def __getattr__(self, name):
        if name == 'new_balance':
            x = self.book.recount(self.k)
        elif name == 'flags':
            x = self.z.flags & ~NOT_IN_FULL | NOT_IN_FULL * self.book.failed(self.k)
        else:
            return getattr(self.z, name)
        setattr(self, name, x)
        return x


class Piece:
    \"\"\"One of the two refunds that a refund counts as when a part of it stays (PAYOUT-144).\"\"\"

    def __init__(self, r, amount, new, **more):
        self.r = r
        self.__dict__.update(refund_amount=amount, debit=0, new_part=new, **more)

    def __getattr__(self, name): return getattr(self.r, name)

"""),
("self.stand, self.back_ = self.rs, [r for r in m.refunds(a) if r.state == TAKEN_BACK]\n        self.bounced = [y for _, y in m.places(a) if y.state == RETURNED]\n",
"""self.stand, self.back_ = self.rs, m.went_back(a)
        self.kept_payments = [y for _, y in m.places(a) if y.state]
        self.bounced = [y for y in self.kept_payments if y.state == RETURNED and all(y is not x and y.o != x.o for x in m.unjudged)]
        self.payouts = [y for y in m.payouts(a) if y.state] if self.bounced else []
        for k in range(min((y.credited_cycle for y in self.bounced), default=self.v), len(self.st)):
            of = [y for y in self.bounced if y.credited_cycle <= k < y.returned_cycle]
            if of:                                          # each has the same sum
                self.st[k] = Judged(self, k, self.st[k], getattr(of[0], 'sum%d' % (k - of[0].credited_cycle)))

    def recount(self, k):                                   # PAY-196
        st = self.st
        return (sum(st[c].purchases for c in range(k + 1)) - sum(y.amount for y in self.kept_payments if y.credited_cycle <= k and all(y is not x for x in self.bounced))
                - sum(r.refund_amount - r.debit for r in self.stand if r.credited_cycle <= k)
                - sum(r.refund_amount - r.debit for r in self.back_ if r.credited_cycle <= k < r.taken_back_cycle)
                - sum(d.credited for d in self.ds if d.credited and d.closed_cycle <= k) + sum(y.amount for y in self.payouts if y.cycle <= k)
                + sum(self.J(h, k) for h in range(k + 1)) + sum(self.K(h, k) for h in range(k)))

    def failed(self, k):                                    # PAY-197: the whole-balance test of cycle k, without the payments that came back
        if not k:
            return False
        i, due = k - 1, self.st[k - 1].due_day
        in_time = sum(y.amount for y in self.kept_payments if y.credited_cycle == k and y.credited_day <= due and all(y is not x for x in self.bounced))
        return in_time < self.B(i, k) and not (self.B(i, k) < self.B(i, i) and super().paid(i) - self.came_back(i) >= self.B(i, k))

    def came_back(self, i): return sum(y.amount for y in self.bounced if y.credited_cycle == i + 1)
"""),
("        return super().paid(i) - sum(y.amount for y in self.bounced if y.credited_cycle == i + 1)\n","        return super().paid(i) - self.came_back(i)\n"),
("""            there = day is not None and [r for r in self.on(day) if r.credited_day <= day] or []
            if i is not None:
                there = there + [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i] + self.off(i, least)
            there = [r for r in there if r.approval_slot == d.approval_slot and r.credited_day >= self.m.START_DAY + d.opened_on]
            return min(x, d.disputed - d.refunded) if d.refunded and there else x
""","""            there = day is not None and [r for r in self.on(day) if r.credited_day <= day] or []
            if i is not None:
                there = there + [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i] + self.off(i, least)
            since = lambda rs: [r for r in rs if r.approval_slot == d.approval_slot and r.credited_day >= self.m.START_DAY + d.opened_on]
            there = since(there)
            return min(x, d.disputed - disputes_refunds.returned(d, since(self.stand), there)) if d.refunded and there else x
"""),
("""        late = any(y.fee_charged for y in self.bounced if y.returned_cycle == i + 1)
        return sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1)""","""        late = any(y.fee_charged for y in self.bounced if y.returned_cycle == i + 1 and not y.marks & FEE_AGAIN)
        return sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1 and not y.marks & FEE_AGAIN)"""),
("RETURNED, OVERDUE, MISSED, RETURN_DAYS = 2, 1, 2, 60        # PAYMENT.state, its two marks TOO_LATE and MINIMUM_MISSED, PAY-043","RETURNED, OVERDUE, MISSED, FEE_AGAIN, RETURN_DAYS = 2, 1, 2, 4, 60                         # PAYMENT.state, its marks TOO_LATE, MINIMUM_MISSED and FEE_AGAIN, PAY-043"),
("        self.cases = {}\n","        self.cases, self.unjudged = {}, []\n"),
("    def refunds(self, a): return [Slot(self.t, self.Q0 + a * self.F + k, 'REFUND') for k in range(self.F)]\n",
"""    def refunds(self, a): return [Slot(self.t, self.Q0 + a * self.F + k, 'REFUND') for k in range(self.F)]
    def payouts(self, a): return [self.payout(a, y) for y in range(1, self.Y)]

    def went_back(self, a):
        \"\"\"What refunds were taken back of: of one of which a part stays only the rest (PAYOUT-144).\"\"\"
        return [Piece(r, x, min(r.new_part, x)) if r.stays else r for r in self.refunds(a) if r.state == TAKEN_BACK and (x := r.refund_amount - r.debit - r.stays)]
"""),
("""        return [r for r in self.refunds(a) if r.state == 1 and (cycle is None or r.credited_cycle == cycle)
                and (approval is None or r.approval_slot == approval)]
""","""        rs = [r if r.state == 1 else Piece(r, r.stays, r.new_part - min(r.new_part, r.refund_amount - r.debit - r.stays), state=1)
              for r in self.refunds(a) if r.state == 1 or r.state == TAKEN_BACK and r.stays]
        return [r for r in rs if (cycle is None or r.credited_cycle == cycle) and (approval is None or r.approval_slot == approval)]
"""),
("""                if d.approval_slot == r.approval_slot and d.state == DISPUTED and d.disputed - left > d.refunded:
                    d.refunded = d.disputed - left
""","""                if d.approval_slot == r.approval_slot and d.state == DISPUTED and d.disputed - left > d.refunded:
                    if self.R >= 14:                        # PAYOUT-142
                        r.raised = max(r.raised, d.disputed - left - d.refunded)
                    d.refunded = d.disputed - left
"""),
("back = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and (least","back = [r for r in self.went_back(a) if r.credited_cycle == c + 1 and (least"),
("back = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and not r.marks","back = [r for r in self.went_back(a) if r.credited_cycle == c + 1 and not r.marks"),
("""        room = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.first)
        if r.state != 1""","""        room = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.first)
        about = [d for d in self.disputes(a) if r.approval_slot and d.approval_slot == r.approval_slot and d.reason != NOT_CREDITED and DISPUTED <= d.state <= WITHDRAWN]
        own, bare = {}, self.left(a, r.approval_slot) + off if about else 0                   # PAYOUT-146: what was found wrong, and only the refund has returned; what is left without it
        for d in about:
            if d.state != DISPUTED and disputes_refunds.found(d) and self.START_DAY + d.credited_on >= r.credited_day:
                own[d.o] = max(0, min(bare, min(disputes_refunds.found(d), d.disputed - max(0, d.refunded - r.raised)) - d.credited))
        stays = min(off, sum(own.values()))
        off -= stays
        if r.state != 1"""),
("        r.state, r.taken_back_cycle, r.taken_back_day = TAKEN_BACK, led.cycles_closed, today\n","        r.state, r.taken_back_cycle, r.taken_back_day, r.stays = TAKEN_BACK, led.cycles_closed, today, stays\n"),
("self.known(a, c - 1, 'missing') + off - r.new_part)","self.known(a, c - 1, 'missing') + off - min(r.new_part, off))"),
("""        for d in self.disputes(a):
            if d.approval_slot == r.approval_slot and r.approval_slot and d.reason != NOT_CREDITED and d.state == DISPUTED:
                d.refunded = max(0, d.refunded - off)
        return True
""","""        stands, carried = [e for e in self.refunds(a) if r.approval_slot and e.state == 1 and e.approval_slot == r.approval_slot], 0
        for d in about:                                     # PAYOUT-140, -147
            rest = max(0, d.refunded - r.raised)
            if d.state == DISPUTED or d.o in own:
                there = max(rest, d.disputed - self.left(a, r.approval_slot) if d.state == DISPUTED else d.disputed - d.credited - bare)
                carried = max(carried, there - rest)
                d.refunded = min(d.refunded, there + own.get(d.o, 0))
        if stands and carried:                              # PAYOUT-150: what another refund returns as well is from now on raised by that one
            e = max(stands, key=lambda e: (e.credited_day, e.o))
            e.raised = min(e.refund_amount, e.raised + carried)
        return True
"""),
("self.undone[a] = [r for r in self.refunds(a) if r.legs & 2 and r.state != TAKEN_BACK and self.take_back(a, r, led)]","done = [r.o for r in self.refunds(a) if r.legs & 2 and r.state != TAKEN_BACK and self.take_back(a, r, led)]\n            self.undone[a] = [r for r in self.went_back(a) if r.o in done]"),
("        for r in self.credited(a):\n            r.marks |= PAID_SINCE\n","        for r in self.refunds(a):\n            r.marks |= PAID_SINCE * (r.state == 1)\n"),
("        x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, d + 1))\n","        x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, d + 1) - self.unknown(s))\n"),
("and led.confirmed_holds + self.held(a, d + 1) <= s.credit_limit:","and led.confirmed_holds + self.held(a, d + 1) + self.unknown(s) <= s.credit_limit:"),
("    def asked_payout(self, a, d, cut):\n","    def unknown(self, s): return s.standin_sum if self.R >= 17 else 0                         # PAYOUT-145: what the network approved in the block\n\n    def asked_payout(self, a, d, cut):\n"),
# 15-1 and 15-2
("""        back = self.back(a, led, f)                         # first what""","""        self.unjudged = []
        back = self.back(a, led, f)                         # first what"""),
("""            if self.disputed(a):
                raise Undecided('a payment came back to an account with a dispute')
            self.judge_again(a, f, back)
            self.test_minimum_again(a, f, back)
""","""            if self.disputed(a):
                self.judge_disputed(a, f, back)
            else:
                self.judge_again(a, f, back)
            self.test_minimum_again(a, f, back)
"""),
("""                    led.posted_balance += y.amount
                    back.append((m, y))
""","""                    led.posted_balance += y.amount
                    back.append((m, y))
                    self.unjudged.append(y)
"""),
("""            i = q * rate // 3_650_000
            more = i - self.known(a, k, 'charged')
""","""            self.sum_up(a, k, q)
            i = q * rate // 3_650_000
            more = i - self.known(a, k, 'charged')
"""),
("""        if added:                                           # only one that a close had passed can have cost interest
            next(y for y in back if y.credited_cycle < v).interest_added = added
""","""        if added:                                           # only one that a close had passed can have cost interest
            next(y for y in back if y.credited_cycle < v).interest_added = added
        self.unjudged = []

    def sum_up(self, a, k, q):                              # PAY-195
        for _, y in self.places(a):
            if y.state == RETURNED and y.credited_cycle <= k < y.returned_cycle:
                setattr(y, 'sum%d' % (k - y.credited_cycle), min(q, 2**32 - 1))

    # -- and where the account is disputed: PAY-198 to -204
    def levels(self, a):
        \"\"\"{(h, c): interest and fee of statement h as judged with the credits given up to cycle c}\"\"\"
        b, v = self.book(a), self.ledger(a).cycles_closed
        return {(h, c): (b.J(h, c), b.K(h, c) if h < c else 0) for c in range(v + 1) for h in range(min(c + 1, v))}

    def withheld(self, a, k, f):
        \"\"\"{day: what the disputes keep out of its two figures} from cycle k on, each day with the credits given up to its cycle\"\"\"
        b, v, out = self.book(a), self.ledger(a).cycles_closed, {}
        for j in range(k, v + 1):
            for q in range(self.statement(a, j - 1).closing_day + 1 if j else self.START_DAY, self.statement(a, j).closing_day + 1 if j < v else f):
                out[q] = b.out_of(j, q, b.credits(j)), b.out_of(j, q, b.credits(j), True)
        return out

    def move(self, a, d, owed, bought):
        s, k = self.figure(a, d)
        if getattr(s, f'balance{k}') != SHUT:
            setattr(s, f'balance{k}', getattr(s, f'balance{k}') + owed)
            setattr(s, f'purchases{k}', getattr(s, f'purchases{k}') + bought)

    def judge_disputed(self, a, f, back):
        led, old = self.ledger(a), self.levels(a)
        v, k0 = led.cycles_closed, min(y.credited_cycle for y in back)
        on = lambda d, name: getattr(self.figure(a, d)[0], f'{name}{self.figure(a, d)[1]}')
        for y in back:
            for d in range(y.credited_day, f):
                self.shift(a, d, y.amount)
        for k in range(v):                                  # until it is judged a statement stands as the return before has left it
            self.sum_up(a, k, self.book(a).st[k].interest_sum)
        self.unjudged = []
        for k in range(k0, v + 1):
            b, z = self.book(a), self.statement(a, k - 1) if k else None
            new = [(b.J(h, k), b.K(h, k)) for h in range(k)]
            more = sum(x + y - sum(old[h, k]) for h, (x, y) in enumerate(new))
            first, end = z.closing_day + 1 if z else self.START_DAY, self.statement(a, k).closing_day if k < v else f - 1
            for d in range(first, end + 1):
                self.shift(a, d, more)
            if k:
                paid = sum(y.amount for y in back if y.credited_cycle < k or y.credited_cycle == k and y.credited_day <= z.due_day)
                self.note(a, k - 1, 'missing', self.known(a, k - 1, 'missing') + paid + more)
            began, fails = k > 0 and b.mark(k - 1, k), k > 0 and z.due_day <= end and b.failed(k)
            for e in self.disputes(a):                      # PAY-201: opened while no interest ran, or not
                r = self.START_DAY + e.opened_on
                if DISPUTED <= e.state <= WITHDRAWN and first <= r <= (end if k < v else f):
                    was, mark = self.withheld(a, k, f), 0 if began or fails and z.due_day < r else disputes_refunds.A.SET_ASIDE
                    if mark != e.marks & disputes_refunds.A.SET_ASIDE:
                        e.marks ^= disputes_refunds.A.SET_ASIDE
                        for d, x in self.withheld(a, k, f).items():
                            self.move(a, d, was[d][0] - x[0], was[d][1] - x[1])
            days = range(first, end + 1)
            if began:
                q = sum(max(0, on(d, 'balance')) for d in days)
            elif fails:
                unpaid = max(0, self.known(a, k - 1, 'missing'))
                q = unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, k - 1, z.due_day, unpaid)
                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(on(d, 'purchases') for d in days)
            q = max(0, q)
            if k < v:
                self.sum_up(a, k, q)
        led.interest_sum, led.grace = q, FROM_START * bool(began) + NOT_IN_FULL * bool(fails)
        interest, fees = (sum(x[n] - old[h, v][n] for h, x in enumerate(new)) for n in (0, 1))
        led.posted_balance += interest + fees
        led.returned_interest += interest
        if interest:
            next(y for y in back if y.credited_cycle < v).interest_added = interest
        assert fees >= 0
        if fees:                                            # PAY-203: a fee that a dispute had given back is charged again
            first = min(back, key=lambda y: y.credited_cycle)                                 # the one that was credited in the earliest cycle
            first.fee_charged, first.marks = fees, first.marks | FEE_AGAIN
"""),
("""            limit = self.needed(a, c - 1)
            if not came_back or missed""","""            book = self.book(a) if self.disputed(a) else None                                     # PAY-204
            limit, cap = (book.Q(c - 1, v), book.cap(c - 1, v)) if book else (self.needed(a, c - 1),) * 2
            if not came_back or missed"""),
("""                limit = min(limit, self.needed(a, c))
""","""                cap = min(cap, book.cap(c, v) if book else self.needed(a, c))
"""),
("""                came_back[0].fee_charged = led.cycle_late_fee = self.late_fee(a, v - 1, limit)
""","""                came_back[0].fee_charged = led.cycle_late_fee = min(cap, book.amount(v - 1, v)) if book else self.late_fee(a, v - 1, cap)
"""),
("""        d.interest_credited += sum(costs)
""","""        d.interest_credited += sum(costs)
        if self.R >= 15:                                    # PAY-199, -200: the days of the running cycle that are closed
            bought = [now.out_of(led.cycles_closed, q, x, True) for q in range(self.first_day(a), summed + 1) for x in (older_credits(now, new), now.credits(led.cycles_closed))]
            for n, q in enumerate(range(self.first_day(a), summed + 1)):
                due = self.statement(a, led.cycles_closed - 1).due_day if led.cycles_closed else 0
                owed = now.out_of(led.cycles_closed, q, now.credits(led.cycles_closed)) - now.out_of(led.cycles_closed, q, older_credits(now, new))
                self.move(a, q, -owed - sum(x for h, x in enumerate(fees) if h < len(fees) - 1 or q > due) - sum(costs), bought[2 * n] - bought[2 * n + 1])
"""),
("""        if any(y.state == RETURNED for _, y in self.places(a)):
            raise Undecided('a due day of an account with a dispute and a payment that came back')
""",""),
("""                ds = [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
                missing = sum(e.credited for e in ds if e.reason == NOT_CREDITED and e.shown_on == v)
                shown = [e for e in ds if e.shown_on <= i or e.reason == NOT_CREDITED]
                unpaid = book.owed(i, v) - paid - missing - self.set_aside(a, d, shown, lambda book, app: book.charged(i, app), True, i)
                led.interest_sum""","""                led.interest_sum"""),
("""        paid, fee = self.counted(a), 0
        if paid < book.Q(i, v):""","""        paid, fee, unpaid = self.counted(a), 0, self.unpaid(a, i, d)
        if self.R >= 15:
            self.note(a, i, 'missing', unpaid)              # PAY-205
        if paid < book.Q(i, v):"""),
("""    def disputed_tests(self, a, i, d):
""","""    def unpaid(self, a, i, d):                              # what DISP-102 multiplies, also below 0
        v, book = i + 1, self.book(a)
        ds = [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
        missing = sum(e.credited for e in ds if e.reason == NOT_CREDITED and e.shown_on == v)
        shown = [e for e in ds if e.shown_on <= i or e.reason == NOT_CREDITED]
        return book.owed(i, v) - self.counted(a) - missing - self.set_aside(a, d, shown, lambda book, app: book.charged(i, app), True, i)

    def first_day(self, a):                                 # of the running cycle
        v = self.ledger(a).cycles_closed
        return self.statement(a, v - 1).closing_day + 1 if v else self.START_DAY

    def disputed_tests(self, a, i, d):
"""),
("""        before = self.book(a).kept() if wrong else None
        d.state, d.closed_cycle = state, led.cycles_closed
""","""        before = self.book(a).kept() if wrong else None
        v = led.cycles_closed
        due = self.statement(a, v - 1).due_day if v and self.R >= 15 else summed + 1
        was = self.unpaid(a, v - 1, due) if wrong and due <= summed else 0
        d.state, d.closed_cycle = state, led.cycles_closed
"""),
("""            self.set_right(a, d, before, summed, d)
""","""            self.set_right(a, d, before, summed, d)
            if due <= summed:                               # PAY-206
                self.note(a, v - 1, 'missing', self.known(a, v - 1, 'missing') + self.unpaid(a, v - 1, due) - was)
"""),
("""class TakenBack(BOOK):
""","""def older_credits(book, new): return [e for e in book.credits(book.v) if e is not new]


class TakenBack(BOOK):
"""),
("""    def disputed(self, a):
        return self.R >= 11""","""    def disputed(self, a):
        return self.R >= 11"""),
)
t=ed(t,("""    def left_out(self, i, t, missing=False, least=False):
""","""    def out_of(self, j, q, credits, bought=False):
        \"\"\"What the disputes keep out of a figure of day q of cycle j: of its balance, or of its purchases.\"\"\"
        mine = lambda d: not bought or d.shown_on == j and d.reason != NOT_CREDITED
        some = [d for d in credits if mine(d)] + [d for d in self.ds if d.marks & disputes_refunds.A.SET_ASIDE and mine(d) and all(d is not e for e in credits)]
        here = [d for d in some if self.in_sum(d, j, not bought, q)]
        due = self.st[j - 1].due_day if j and bought else 0
        aside = [d for d in here if self.aside_on(d, max(q, due) if d.shown_on < j or d.reason == NOT_CREDITED else q)]
        return sum(disputes_refunds.left_out(aside, [d for d in credits if any(d is e for e in here)], lambda app: self.on_day(j, not bought, app, q, bought),
                                             lives=self.lives(None if bought else self.back(j, not bought, q), q)).values())

    def left_out(self, i, t, missing=False, least=False):
"""),("        self.t[:], self.epoch = table, epoch\n","        self.t[:], self.epoch = table, epoch\n") )
open(W+T+'joined/joined_a.py','w').write(t)
