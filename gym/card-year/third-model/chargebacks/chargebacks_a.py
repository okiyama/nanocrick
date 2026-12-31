"""Model A of rules version 23: version 11's model A (../disputes/disputes_a.py) with chargebacks, written from chargebacks-specs.md
alone, rule by rule in the order of the settlement step. What versions 9 and 19 bring is not here: no refund lowers what is left of
a purchase, and no bank has a position. Below version 23 it is version 11's model."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'disputes'))
import disputes_a as eleven
from disputes_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 11

F['APPROVAL'].update(last_cycle_posted=(32, 4, 0), not_covered=(36, 4, 0), last_cycle=(51, 1, 0))
F['CHARGEBACK'] = dict(legs=(0, 1, 0), reason=(1, 1, 0), approval_slot=(4, 4, 0), dispute_slot=(8, 4, 0), amount=(12, 4, 0),
                       answer_amount=(16, 4, 0), answer_approval_slot=(20, 4, 0), sent_s=(24, 4, 0), answer_s=(28, 4, 0),
                       left_out_0=(32, 4, 0), left_out_1=(36, 4, 0), left_out_2=(40, 4, 0),
                       left_of_0=(44, 1, 0), left_of_1=(45, 1, 0), left_of_2=(46, 1, 0),
                       state=(48, 1, 0), marks=(49, 1, 0), ended_cycle=(50, 1, 0), answer_by=(52, 2, 0), ended_day=(54, 2, 0),
                       credited=(56, 4, 0), new_part=(60, 4, 0))
NOTHING, OPEN_EXCHANGE, SILENT, ANSWERED, ANSWERED_PART, NO_RIGHT, TOO_LATE, TOO_MUCH = range(8)
FOR_DISPUTE, FOR_APPROVAL = 1, 2                            # reasons
SENT, REPLIED = 1, 2                                        # bits of legs
ANSWER_LATE, ANSWER_ABOVE, ANSWER_ELSEWHERE, AFTER_TEST = 1, 2, 4, 8    # bits of marks
FINAL_COMPLETE = 64                                         # bit 6 of APPROVAL.flags
STAND_IN = 4                                                # bit 2 of APPROVAL.legs, which version 6 sets
V11Book = eleven.Book


class Book(V11Book):
    """Version 11's kept book, in which a statement asks for less by what a due test left out for chargebacks."""
    def __init__(self, m, a):
        super().__init__(m, a)
        self.xs = m.exchanges(a) if m.R >= 23 else []

    def credited_since(self, i, app=None):                  # CHARGEBACK-081: old parts credited between the cut of i and its test
        return sum(x.credited - x.new_part for x in self.xs if x.credited and x.ended_cycle == i + 1 and not x.marks & AFTER_TEST
                   and app in (None, x.approval_slot))

    def by_disputes(self, app, i, t):                       # D(p, i, t): what the disputes about one purchase take off statement i
        counted = self.counts(i)
        mine = [d for d in self.ds if d.approval_slot == app and d.reason != NOT_CREDITED and d.shown_on <= i]
        return sum(self.held(d, i) if d in counted else self.given(d, t) if d.closed_cycle > i else 0 for d in mine)

    def left_out(self, i, t):                               # CHARGEBACK-079
        total = 0
        for x in self.xs:
            for j in range(3):
                e, app = getattr(x, 'left_out_%d' % j), x.approval_slot
                if e and getattr(x, 'left_of_%d' % j) == i + 1:
                    total += max(min(e, self.credited_since(i, app)), e - (self.by_disputes(app, i, t) - self.by_disputes(app, i, i)))
        return total

    def asked(self, i, t):
        return super().asked(i, t) - self.left_out(i, t)

    def regained(self, j, t):
        z = self.st[j - 1]
        return super().regained(j, t) + self.credited_since(j - 1) * (z.due_day - z.cut_day)


eleven.Book = Book


class Purchase:
    """What has happened to one approval, as the table says it now (CHARGEBACK-038 to -041)."""
    def __init__(self, m, a, h):
        self.s = s = m.slot(h)
        v = m.ledger(a).cycles_closed
        ds = [d for d in m.disputes(a) if d.approval_slot == h and OPENED <= d.state <= WITHDRAWN]
        self.ds, self.xs = ds, [x for x in m.exchanges(a) if x.approval_slot == h and OPEN_EXCHANGE <= x.state <= ANSWERED_PART]
        self.standing = sum(d.credited for d in ds) + sum(x.credited for x in self.xs)
        self.left = s.posted - self.standing
        self.in_dispute = sum(d.disputed for d in ds if d.state == OPENED)
        self.given_up = sum(x.amount - taken(x) for x in self.xs if x.state != OPEN_EXCHANGE)
        self.held = self.given_up + sum(x.amount for x in self.xs if x.state == OPEN_EXCHANGE)
        recent = s.last_cycle_posted if s.last_cycle == v else 0
        new = sum(d.credited for d in ds if d.shown_on == v) + sum(x.new_part for x in self.xs if x.credited and x.ended_cycle == v)
        self.left_new = max(0, recent - new)
        self.left_old = max(0, s.posted - recent - (self.standing - new))

    def owed_to_cardholder(self):                           # given up by the merchant's side and credited to nobody
        return max(0, self.given_up - self.standing)


def withdrawn(d):                                           # also one that credited what the merchant's side had given up
    return d.verdict == WITHDRAW and d.state in (CREDITED, CREDITED_PART, WITHDRAWN)


def taken(x):
    return min(x.answer_amount, x.amount) if x.state in (ANSWERED, ANSWERED_PART) else 0


class Model(eleven.Model):
    def __init__(self, R=23, H=16, SEND_DAYS=60, ANSWER_DAYS=30, TIP_PERCENT=30, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 8, 11, 23):
            raise Refused('R')
        super().__init__(R=min(R, 11), **kw)
        self.R, self.H, self.X0 = R, 0, self.slot_count
        if R >= 23:
            for what, x, lo, hi in (('H', H, 0, 65_535), ('SEND_DAYS', SEND_DAYS, 1, 366), ('ANSWER_DAYS', ANSWER_DAYS, 1, 50),
                                    ('TIP_PERCENT', TIP_PERCENT, 0, 100)):
                if not lo <= x <= hi:
                    raise Refused(what)
            self.H, self.SEND_DAYS, self.ANSWER_DAYS, self.TIP_PERCENT = H, SEND_DAYS, ANSWER_DAYS, TIP_PERCENT
            self.slot_count += self.A * H
            if self.slot_count > M32:
                raise Refused('slot_count')

    def kind(self, s): return 'CHARGEBACK' if s >= self.X0 else super().kind(s)
    def exchange(self, a, k): return self.slot(self.X0 + a * self.H + k)

    def exchanges(self, a):                                 # the slots that hold something, in ascending number
        return [self.slots[h] for h in range(self.X0 + a * self.H, self.X0 + (a + 1) * self.H) if h in self.slots]

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R < 23 or self.ended or rec[22] != 1 or self.host(rec):
            return super().push(rec)
        if kind in (18, 19):
            if not self.exchange_fits(rec, kind):
                return self.dead(rec, 11, 0)
            self.clean = False
            return (self.order if kind == 18 else self.answer)(rec)
        if u(rec, 16, 4) >= self.X0:
            return self.dead(rec, 11, 0)
        top, self.slot_count = self.slot_count, self.X0     # for the versions before, an address above the disputes is none
        try:
            return super().push(rec)
        finally:
            self.slot_count = top

    def exchange_fits(self, r, kind):                       # CHARGEBACK-016 to -021
        acc, h, app = u(r, 64, 4), u(r, 16, 4), u(r, 68, 4)
        if not (r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and not any(r[32:40])
                and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999
                and h >= self.X0 and (h - self.X0) // self.H == acc - 1
                and self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1):
            return False
        if kind == 19:
            return not any(r[72:])
        reason, dis = r[76], u(r, 72, 4)
        if any(r[77:]):
            return False
        if reason == FOR_APPROVAL:
            return dis == 0
        return reason == FOR_DISPUTE and self.Q0 <= dis < self.X0 and (dis - self.Q0) // self.D == acc - 1

    def order(self, r):                                     # CHARGEBACK-034, -035
        x = self.slot(u(r, 16, 4))
        if x.legs & SENT:
            return 'ignored'
        x.legs |= SENT
        x.reason, x.approval_slot, x.dispute_slot = r[76], u(r, 68, 4), u(r, 72, 4)
        x.amount, x.sent_s = u(r, 24, 8), self.sec(u(r, 8, 8))
        return 'applied'

    def answer(self, r):                                    # CHARGEBACK-036, -037
        x = self.slot(u(r, 16, 4))
        if x.legs & REPLIED:
            return 'ignored'
        x.legs |= REPLIED
        x.answer_amount, x.answer_approval_slot, x.answer_s = u(r, 24, 8), u(r, 68, 4), self.sec(u(r, 8, 8))
        return 'applied'

    # -- settlement: postings
    def post_parts(self, s, led, now):
        d = s.clearing_amount - s.posted
        if self.R < 23 or d == 0:
            return super().post_parts(s, led, now)
        term_over = s.state == EXPIRED or s.state in (CLEARED, REVERSED) and self.sec(self.p) - s.settled_s >= self.HOLD * 86_400
        late = term_over and not self.honours(self.who, d)
        after_final = bool(s.flags & FINAL_COMPLETE)
        super().post_parts(s, led, now)
        if late or after_final:                             # CHARGEBACK-042 to -045
            s.not_covered += d
        if s.legs & FINAL and s.parts & s.parts + 1 == 0:   # CHARGEBACK-046
            s.flags |= FINAL_COMPLETE
        s.last_cycle_posted = d + (s.last_cycle_posted if s.last_cycle == led.cycles_closed else 0)
        s.last_cycle = led.cycles_closed

    def honours(self, a, d):                                # the account as the step found it
        return not self.missed(a) or d <= self.auth(a).open_to_buy

    def missed(self, a):                                    # the last statement whose due day has passed was missed
        led = self.ledger(a)
        v = led.cycles_closed
        if v == 0:
            return False
        z = self.statement(a, v - 1)
        return bool(led.past_due if z.due_day < self.from_day else z.flags & PAST_DUE)

    def contestable(self, s):                               # CHARGEBACK-047, -048
        approved = s.response == 1 and s.legs & 1 or s.legs & STAND_IN
        if not approved:
            return s.posted
        stands = self.stands(s)
        above = max(0, s.posted - stands) if s.legs & 1 else 0    # what a report without its record approved is not known
        return max(above if above * 100 > stands * self.TIP_PERCENT else 0, s.not_covered)

    # -- settlement: exchanges
    def tick(self, S):
        w = self.slot(0)
        if self.R < 23 or not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            return super().tick(S)
        self.S, self.fresh, now = S, {}, self.sec(S)
        w.run_tag = self.RUN_TAG
        self.p = p = w.last_settle_ns or self.START_NS
        self.from_day, self.last_day = p // DAY_NS, (S - 1) // DAY_NS
        closes = range(self.from_day, S // DAY_NS)
        for a in range(self.A):
            self.who = a
            self.window_close(a, w)
            led = self.ledger(a)
            for n in range(self.N):
                if self.P0 + a * self.N + n in self.slots:
                    self.settle_approval(self.approval(a, n), led, now, len(closes) > 0)
            x = self.window(led)
            before = Book(self, a).kept() if x and self.credited_now(a) else None
            led.posted_balance -= x
            led.cycle_payments += x
            led.payments_u48 -= x
            if before:
                self.set_right(a, self.credited_now(a)[0], before, self.from_day - 1)
            self.settle_claims(a)
            for x in self.exchanges(a):                     # CHARGEBACK-049: orders and answers in ascending number
                self.apply(a, x, self.from_day, self.last_day)
        for d in closes:
            for a in range(self.A):
                for x in self.exchanges(a):                 # silence, before anything else of the day
                    if x.state == OPEN_EXCHANGE and self.START_DAY + x.answer_by == d:
                        self.finish(a, x, SILENT, d, d)
                self.due_test(a, d)
                for x in self.exchanges(a):                 # orders whose dispute has lapsed on this day
                    if x.state == NOTHING:
                        self.apply(a, x, d, d)
                self.cycle_close(a, d, S // DAY_NS)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += len(closes)
        self.clean = True
        return 'tick'

    def apply(self, a, x, first, day):
        """`first`: the first day that is not closed yet; `day`: the day on which this act happens."""
        if x.legs & SENT and x.state == NOTHING:
            d = self.slot(x.dispute_slot) if x.reason == FOR_DISPUTE else None
            if d and d.state == OPENED and d.approval_slot == x.approval_slot:
                return                                      # it waits: CHARGEBACK-053
            x.state = self.judge(a, x, d, first)
            if x.state == OPEN_EXCHANGE:
                x.answer_by = day + self.ANSWER_DAYS - self.START_DAY
        if not x.legs & REPLIED or x.state not in (OPEN_EXCHANGE, SILENT):
            return
        if x.answer_approval_slot != x.approval_slot:
            x.marks |= ANSWER_ELSEWHERE
        elif x.state == SILENT:
            x.marks |= ANSWER_LATE
        else:
            x.marks |= ANSWER_ABOVE if x.answer_amount > x.amount else 0
            self.finish(a, x, ANSWERED if x.answer_amount >= x.amount else ANSWERED_PART, day, first)

    def judge(self, a, x, d, first):                        # CHARGEBACK-054 to -060
        p = Purchase(self, a, x.approval_slot)
        room = p.s.posted - sum(y.amount for y in p.xs)
        if x.reason == FOR_DISPUTE:
            if d.approval_slot != x.approval_slot or not d.credited:
                return NO_RIGHT
            since = self.START_DAY + d.credited_on
            room = min(room, d.credited - sum(y.amount for y in p.xs if y.reason == FOR_DISPUTE and y.dispute_slot == x.dispute_slot),
                       p.standing - p.held)
        else:
            most = self.contestable(p.s)
            if not most:
                return NO_RIGHT
            since = (self.OPEN_NS // NS + p.s.settled_s - 1) // 86_400
            room = min(room, most - sum(y.amount for y in p.xs if y.reason == FOR_APPROVAL))
        if since + self.SEND_DAYS < first:
            return TOO_LATE
        return OPEN_EXCHANGE if x.amount <= room else TOO_MUCH

    def finish(self, a, x, state, day, first):              # CHARGEBACK-068 to -072
        led = self.ledger(a)
        v = led.cycles_closed
        x.state, x.ended_cycle, x.ended_day = state, v, day - self.START_DAY
        p = Purchase(self, a, x.approval_slot)
        g = min(p.owed_to_cardholder(), max(0, p.left - p.in_dispute))
        if g <= 0:
            return
        x.credited, x.new_part = g, max(0, g - p.left_old)
        if v and self.statement(a, v - 1).due_day < first:
            x.marks |= AFTER_TEST
        led.posted_balance -= g

    # -- settlement: disputes beside exchanges
    def open(self, a, d):
        before = [(e, e.marks) for e in self.disputes(a)]
        back = [(e, e.state) for e in self.disputes(a) if self.R >= 23 and withdrawn(e)]
        for e, _ in back:                                   # none of them stands in the way of the same claim: CHARGEBACK-128
            e.state = WITHDRAWN
        super().open(a, d)
        for e, state in back:
            e.state = state
        if self.R < 23 or d.state != OPENED or d.reason == NOT_CREDITED:
            return
        given = sum(x.credited for x in self.exchanges(a) if x.approval_slot == d.approval_slot)
        left = self.slot(d.approval_slot).posted - given - sum(
            e.disputed if e.state == OPENED else e.credited for e in self.disputes(a) if e is not d and OPENED <= e.state <= WITHDRAWN and e.approval_slot == d.approval_slot)
        if left > 0:                                        # DISP-052 with one term more: CHARGEBACK-074
            d.disputed = min(d.disputed, left)
            return
        d.state, d.disputed, d.opened_on, d.resolve_on = NOTHING_LEFT, 0, 0, 0
        for e, marks in before:
            e.marks = marks

    def end(self, a, d, state, x, day, summed):
        if self.R >= 23 and state != LAPSED and d.reason != NOT_CREDITED:    # CHARGEBACK-075
            least = min(d.disputed, Purchase(self, a, d.approval_slot).owed_to_cardholder())
            if least > x:
                x, state = least, CREDITED if least == d.disputed else CREDITED_PART
        super().end(a, d, state, x, day, summed)

    # -- settlement: a closed day
    def kept_aside(self, a, d, e):                          # CHARGEBACK-129
        return 0 if self.R >= 23 and withdrawn(e) else super().kept_aside(a, d, e)

    def net(self, a, d, wanted, limit):
        """What is set aside on day d for the disputes that `wanted` takes; of a purchase with a credit of this area at most `limit`."""
        total, groups = 0, {}
        for e in self.disputes(a):
            if wanted(e):
                x = self.kept_aside(a, d, e)
                total += x
                if e.reason != NOT_CREDITED and x:
                    groups[e.approval_slot] = groups.get(e.approval_slot, 0) + x
        for h, x in groups.items():
            if any(y.credited for y in self.exchanges(a) if y.approval_slot == h):
                total -= max(0, x - max(0, limit(Purchase(self, a, h))))
        return total

    def day(self, a, d):                                    # CHARGEBACK-083 to -085
        led = self.ledger(a)
        if self.R < 23 or not any(x.credited for x in self.exchanges(a)):
            return super().day(a, d)
        if self.auth(a).status != 1:
            return
        v = led.cycles_closed
        late = 0 if self.S == (d + 1) * DAY_NS else self.fresh.get(id(led), 0)
        if led.grace:
            owed = led.posted_balance - self.net(a, d, lambda e: True, lambda p: p.left)
        else:
            new = lambda e: e.shown_on == v and e.reason != NOT_CREDITED
            owed = led.cycle_purchases - self.net(a, d, new, lambda p: p.left_new) - sum(e.credited for e in self.disputes(a) if new(e)) \
                - sum(x.new_part for x in self.exchanges(a) if x.credited and x.ended_cycle == v)
        led.interest_sum += max(0, owed - late)

    def due_test(self, a, d):
        if self.R < 23 or not any(OPEN_EXCHANGE <= x.state <= ANSWERED_PART for x in self.exchanges(a)):
            return super().due_test(a, d)
        self.day(a, d)
        v = self.ledger(a).cycles_closed
        if 1 <= v <= self.C and self.statement(a, v - 1).due_day == d:
            self.leave_out(a, v - 1)
            self.tests(a, v - 1, d)
        for e in self.disputes(a):
            if e.state == OPENED and self.START_DAY + e.resolve_on == d:
                self.end(a, e, LAPSED, e.disputed, d, d)

    def leave_out(self, a, i):                              # CHARGEBACK-077, -078: what this test takes off for each purchase
        book, seen = Book(self, a), set()
        for x in self.exchanges(a):
            h = x.approval_slot
            fresh_credit = x.credited and x.ended_cycle == i + 1 and not x.marks & AFTER_TEST
            if h in seen or not (x.state == OPEN_EXCHANGE and x.reason == FOR_APPROVAL or fresh_credit):
                continue
            seen.add(h)
            p, counted = Purchase(self, a, h), [e for e in book.counts(i) if e.approval_slot == h and e.reason != NOT_CREDITED]
            contested = sum(y.amount for y in p.xs if y.state == OPEN_EXCHANGE and y.reason == FOR_APPROVAL)
            claimed = max(0, book.by_disputes(h, i, i) - sum(e.credited for e in counted))
            left = p.left_old + sum(e.credited for e in p.ds if e.shown_on <= i < e.closed_cycle and e not in counted)
            off = book.credited_since(i, h) + min(max(claimed, contested), left) - claimed
            if off > 0:
                j = next(j for j in range(3) if not getattr(x, 'left_of_%d' % j))
                setattr(x, 'left_out_%d' % j, off)
                setattr(x, 'left_of_%d' % j, i + 1)

    def tests(self, a, i, d):                               # as DISP-099 to -102, with two terms more in the unpaid part
        if self.R < 23 or not any(OPEN_EXCHANGE <= x.state <= ANSWERED_PART for x in self.exchanges(a)):
            return super().tests(a, i, d)
        led, book, z = self.ledger(a), Book(self, a), self.statement(a, i)
        paid, v = led.cycle_payments, i + 1
        missed = paid < book.Q(i, v)
        fee = min(book.cap(i, v), book.amount(i, v)) if missed else 0
        if paid < book.B(i, v):
            if not led.grace & FROM_START:
                old = lambda e: e.shown_on <= i or e.reason == NOT_CREDITED
                unpaid = book.owed(i, v) - paid - book.credited_since(i) - self.net(a, d, old, lambda p: p.left_old) \
                    - sum(e.credited for e in self.disputes(a) if e.reason == NOT_CREDITED and e.shown_on == v)
                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL
        if missed:
            led.past_due = 1
        led.cycle_late_fee = fee or led.cycle_late_fee
        led.posted_balance += fee


def ORDER(acc, slot, app, x, t, reason=2, dispute=0, tail=b'', seq=0):
    return data(18, slot, x, t, acc.to_bytes(4, 'little') + app.to_bytes(4, 'little') + dispute.to_bytes(4, 'little') + bytes([reason]) + tail, seq)


def REPLY(acc, slot, app, x, t, tail=b'', seq=0):
    return data(19, slot, x, t, acc.to_bytes(4, 'little') + app.to_bytes(4, 'little') + tail, seq)
