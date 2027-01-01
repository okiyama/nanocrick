"""Model A of rules version 11: version 8's model A (../interest/interest_a.py) with disputes, written from disputes-specs.md
alone, rule by rule. What is judged again is a set of functions of a statement and a level, as the specs define them.
Below version 11 it is version 8's model."""
import functools
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a as eight
from interest_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 8

F['DISPUTE'] = dict(legs=(0, 1, 0), reason=(1, 1, 0), verdict=(2, 1, 0), part=(3, 1, 0), approval_slot=(4, 4, 0),
                    claim_amount=(8, 4, 0), claim_s=(12, 4, 0), verdict_amount=(16, 4, 0), verdict_s=(20, 4, 0),
                    posted_on=(24, 2, 0), shown_on=(26, 1, 0), marks=(27, 1, 0), disputed=(28, 4, 0),
                    turn=(32, 2, 0), beside=(34, 2, 0), interest_credited=(40, 8, 1),
                    state=(48, 1, 0), closed_cycle=(49, 1, 0), credited_on=(50, 2, 0), opened_on=(52, 2, 0),
                    resolve_on=(54, 2, 0), fee_credited=(56, 4, 0), credited=(60, 4, 0))
NO_CLAIM, OPENED, CREDITED, CREDITED_PART, DENIED, LAPSED, WITHDRAWN = range(7)
NOT_OPEN, NO_SUCH_POSTING, DUPLICATE, LATE, NOTHING_LEFT = range(7, 12)
UNAUTHORIZED, NOT_AS_AGREED, NOT_CREDITED = 1, 3, 4         # reasons
UPHELD, DENY, WITHDRAW = 1, 2, 3                            # verdicts
CLAIM, VERDICT, OTHER_CLAIM, OTHER_VERDICT = 1, 2, 4, 8     # bits of legs
SET_ASIDE = 1                                               # bit of marks
IN_DISPUTE = 4                                              # bit of STATEMENT.flags


def error_place(d):                                         # disputes with one of these are about the same money
    return (d.posted_on, d.claim_amount) if d.reason == NOT_CREDITED else (d.approval_slot, d.part, 'part')


class Place(eight.Slot):                                    # a DISPUTE slot that knows its number
    __slots__ = ('place',)

    def __init__(self, h):
        super().__init__('DISPUTE')
        object.__setattr__(self, 'place', h)


def takes_over(e, d):                                       # d had ended when e was opened, and both are about the same money (DISP-138)
    return error_place(e) == error_place(d) and d.turn < e.turn and d.turn != e.beside


def extent(whole, credits):
    """H of DISP-141: how much money some disputes about one part or one payment take up. A credit takes up its own for good; what a
    dispute left without a credit is free again for those that take over from it. The greatest total is reached at some opening."""
    some = list({id(d): d for d in (*whole, *credits)}.values())
    rest = {id(d): d.disputed - d.credited for d in whole}
    return max((sum(d.credited + (0 if takes_over(e, d) else rest.get(id(d), 0)) for d in some if d.turn <= e.turn) for e in some), default=0)


def total(whole, credits):                                  # the same over all the moneys that these disputes are about
    by = {}
    for n, ds in enumerate((whole, credits)):
        for d in ds:
            by.setdefault(error_place(d), ([], []))[n].append(d)
    return sum(extent(*pair) for pair in by.values())


class Book:
    """The cut statements of an account judged again (DISP-070 to -089). Every function has the level t last: the credits given
    in the cycles up to t. All are worked out from the table as it stands when the Book is made."""
    def __init__(self, m, a):
        self.m, self.v = m, m.ledger(a).cycles_closed
        self.led = m.ledger(a)
        self.st = [m.statement(a, c) for c in range(min(self.v, m.C))]
        self.rate = m.auth(a).rate
        self.ds = [d for d in m.disputes(a) if 1 <= d.state <= 6]
        for f in ('K', 'J', 'S', 'mark', 'AF', 'AJ', 'B', 'Q', 'counts', 'left_out'):
            setattr(self, f, functools.lru_cache(None)(getattr(self, f)))

    # -- what the table says
    def fee(self, i): return self.st[i + 1].late_fee if i + 1 < self.v else self.led.cycle_late_fee
    def paid(self, i): return self.st[i + 1].payments if i + 1 < self.v else self.led.cycle_payments
    def day(self, x): return self.m.START_DAY + x

    def given(self, d, t):                                  # credited, as seen at level t
        return d.credited if d.state in (CREDITED, CREDITED_PART, LAPSED) and d.closed_cycle <= t else 0

    def bears(self, d, i):                                  # the disputed amount is in what statement i asks for
        return d.shown_on <= i or d.reason == NOT_CREDITED and d.shown_on == i + 1

    def counts(self, i):
        return [d for d in self.ds if self.bears(d, i) and self.day(d.opened_on) <= self.st[i].due_day
                and (d.state == OPENED or d.closed_cycle > i)]

    def credits(self, t):                                   # the disputes whose credits level t knows
        return [d for d in self.ds if self.given(d, t)]

    def left_out(self, i, t, missing=False):                # what statement i leaves out: withheld for a dispute, or credited since
        mine = (lambda d: d.reason == NOT_CREDITED and d.shown_on == i + 1) if missing else (lambda d: d.shown_on <= i)
        return total([d for d in self.counts(i) if mine(d)], [d for d in self.credits(t) if mine(d) and d.closed_cycle > i])

    def touches(self, d, i):
        return self.bears(d, i) and self.day(d.opened_on) > self.st[i].due_day

    # -- days
    def first(self, j, from_start):
        if j == 0:
            return self.m.START_DAY
        return self.st[j - 1].closing_day + 1 if from_start else self.st[j - 1].cut_day

    def in_sum(self, d, j, from_start, q):                  # the disputed amount belongs to the balance of day q of the charged cycle j
        first = self.first(j, from_start)
        if d.reason == NOT_CREDITED and d.shown_on == j and j and not from_start and self.day(d.posted_on) <= self.st[j - 1].due_day:
            return q >= first
        return d.shown_on <= j and q >= max(first, self.day(d.posted_on))

    def aside_on(self, d, day):                             # d kept its amount out of the balance of that day (DISP-140)
        if not d.marks & SET_ASIDE or self.day(d.opened_on) > day:
            return False
        if d.state == WITHDRAWN:
            return day < self.day(d.credited_on)
        return d.state == OPENED or d.closed_cycle >= len(self.st) or day <= self.st[d.closed_cycle].due_day

    def weighed(self, j, from_start, last, old, new, only=lambda d: True):
        """Cent-days by which the sum of cycle j falls when, beside what was set aside on each day, not `old` but `new` is left out; each
        is a pair: disputes left out whole, disputes left out by their credit. `only` takes the disputes that are looked at."""
        due, r, seen = self.st[j - 1].due_day if j and not from_start else 0, 0, {}
        some = list({id(d): d for ds in (*old, *new) for d in ds}.values())
        if not some:
            return 0
        some += [d for d in self.ds if d.marks & SET_ASIDE and all(d is not e for e in some)]
        for q in range(self.first(j, from_start), last + 1):
            here = [d for d in some if only(d) and self.in_sum(d, j, from_start, q)]
            aside = [d for d in here if self.aside_on(d, max(q, due) if d.shown_on < j or d.reason == NOT_CREDITED else q)]
            key = tuple(map(id, here)), tuple(map(id, aside))
            if key not in seen:
                at = lambda pair: total(aside + [d for d in pair[0] if any(d is e for e in here) and all(d is not e for e in aside)],
                                        [d for d in pair[1] if any(d is e for e in here)])
                seen[key] = at(new) - at(old)
            r += seen[key]
        return r

    def weigh(self, j, from_start, last, old, new, fees, costs):
        """Cent-days in the sum of cycle j: of disputed amounts, of fees and of interest by the statement they stand for."""
        r = self.weighed(j, from_start, last, old, new)
        all_days = max(0, last + 1 - self.first(j, from_start))
        for h, x in enumerate(fees):
            r += x * (all_days if h < j - 1 else max(0, last - self.st[j - 1].due_day))
        return r + sum(costs) * all_days

    # -- the kept book
    def mark(self, c, t):                                   # statement c - 1 fails its full-balance test
        if c == 0:
            return False
        is_set = bool(self.st[c].flags & NO_GRACE if c < self.v else self.led.grace & NOT_IN_FULL)
        if t == c < self.v or not is_set:
            return is_set
        i = c - 1
        return not (self.B(i, t) < self.B(i, i) and self.paid(i) >= self.B(i, t))

    def S(self, j, t):
        q = self.st[j].interest_sum
        if t == j or q == 0:
            return q
        before = self.mark(j - 1, j) if j else False
        first, second = self.mark(j - 1, t) if j else False, self.mark(j, t)
        if not first and not second:
            return 0
        r = self.weigh(j, before, self.st[j].closing_day,
                       ([], self.credits(j)), ([], self.credits(t)),
                       [self.K(h, j) - self.K(h, t) for h in range(j)], [self.J(h, j) - self.J(h, t) for h in range(j)])
        if before and not first:
            r += self.regained(j, t)
        return max(0, q - r)

    def regained(self, j, t):                               # grace at the start came back and is lost at the due day all the same
        z = self.st[j - 1]
        return self.paid(j - 1) * (z.due_day - z.cut_day) + max(0, self.owed(j - 1, t)) * (z.cut_day - z.closing_day - 1)

    def J(self, j, t): return interest(self.S(j, t), self.rate)

    def owed(self, i, t):                                   # the balance of statement i without what has been credited since
        return (self.st[i].new_balance - sum(self.given(d, t) for d in self.ds if d.shown_on <= i and d.closed_cycle > i)
                - sum(self.K(j, i) - self.K(j, t) for j in range(i)) - sum(self.J(j, i) - self.J(j, t) for j in range(i + 1)))

    def AF(self, i, j, t):                                  # what statement i asks for of the fee for missing statement j
        if any(self.touches(d, j) for d in self.counts(i)):
            return 0
        if any(self.touches(d, h) for d in self.counts(i) for h in range(j)):
            return min(self.K(j, t), self.m.FIRST)
        return self.K(j, t)

    def AJ(self, i, j, t):                                  # and of the interest of statement j
        q, counted = self.S(j, t), self.counts(i)
        if q == 0 or not counted:
            return self.J(j, t)
        r = self.weigh(j, self.mark(j - 1, j) if j else False, self.st[j].closing_day,
                       ([], self.credits(t)), (counted, self.credits(t)),
                       [self.K(h, t) - self.AF(i, h, t) for h in range(j)], [self.J(h, t) - self.AJ(i, h, t) for h in range(j)])
        return interest(max(0, q - r), self.rate)

    def credits_missing(self, i, t):                        # payments that are claimed or were found not credited, of cycle i + 1
        return self.left_out(i, t, True)

    def asked(self, i, t):                                  # the balance of statement i without what need not be paid
        return (self.st[i].new_balance - self.left_out(i, t)
                - sum(self.K(j, i) - self.AF(i, j, t) for j in range(i))
                - sum(self.J(j, i) - self.AJ(i, j, t) for j in range(i + 1)))

    def B(self, i, t): return self.asked(i, t) - self.credits_missing(i, t)
    def cap(self, i, t): return minimum8(self.asked(i, t), self.AF(i, i - 1, t) if i else 0, self.AJ(i, i, t))
    def Q(self, i, t): return self.cap(i, t) - self.credits_missing(i, t)

    def amount(self, i, t):
        return self.m.REPEAT if any(self.K(j, t) for j in range(max(0, i - 6), i)) else self.m.FIRST

    def K(self, i, t):
        if self.fee(i) == 0 or self.Q(i, t) < self.Q(i, i) and self.paid(i) >= self.Q(i, t):
            return 0
        return min(self.fee(i), self.amount(i, t), self.cap(i, t))

    def kept(self):
        """Fees and interest of the cut statements and the two marks of the running cycle, at the level of the running cycle."""
        v = min(self.v, self.m.C)
        return [self.K(i, v) for i in range(v)], [self.J(i, v) for i in range(v)], self.mark(v - 1, v) if v > 1 else False, self.mark(v, v)


class Model(eight.Model):
    Book = Book

    def __init__(self, R=11, D=8, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 8, 11):
            raise Refused('R')
        super().__init__(R=min(R, 8), **kw)
        self.R, self.D, self.Q0 = R, 0, self.slot_count
        self.P1 = self.Q0                                   # the end of the approvals: with no place for a refund the disputes follow
        if R >= 11:
            if not 0 <= D <= 65_535:
                raise Refused('D')
            self.D = D
            self.slot_count += self.A * D
            if self.slot_count > M32:
                raise Refused('slot_count')

    def kind(self, s): return 'DISPUTE' if s >= self.Q0 else super().kind(s)

    def slot(self, s):
        if s >= self.Q0 and s < self.slot_count and s not in self.slots:
            self.slots[s] = Place(s)
        return super().slot(s)

    def dispute(self, a, k): return self.slot(self.Q0 + a * self.D + k)

    def disputes(self, a):                                  # the slots that hold something, in ascending number
        return [self.slots[h] for h in range(self.Q0 + a * self.D, self.Q0 + (a + 1) * self.D) if h in self.slots]

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R < 11 or self.ended or rec[22] != 1 or self.host(rec):
            return super().push(rec)
        if kind in (9, 10):
            if not self.dispute_fits(rec, kind):
                return self.dead(rec, 11, 0)
            self.clean = False
            return (self.claim if kind == 9 else self.verdict)(rec)
        top, self.slot_count = self.slot_count, self.P1     # for the versions before, an address above the approvals is none
        try:
            if u(rec, 16, 4) >= self.P1:
                return self.dead(rec, 11, 0)
            return super().push(rec)
        finally:
            self.slot_count = top

    def dispute_fits(self, r, kind):
        acc, h = u(r, 64, 4), u(r, 16, 4)
        if not (r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and not any(r[32:40])
                and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999
                and h >= self.Q0 and (h - self.Q0) // self.D == acc - 1):
            return False
        if kind == 10:
            return not any(r[68:72]) and r[72] in (1, 2, 3) and not any(r[73:])
        app, reason, part, shown, day = u(r, 68, 4), r[72], r[73], r[74], u(r, 76, 4)
        if any(r[75:76]) or any(r[80:]) or shown >= self.C + 1 or not self.START_DAY <= day < self.START_DAY + self.DAYS:
            return False
        if reason == NOT_CREDITED:
            return app == 0 and part == 0
        return reason in (UNAUTHORIZED, NOT_AS_AGREED) and part <= 31 and self.P0 <= app < self.P1 and (app - self.P0) // self.N == acc - 1

    def claim(self, r):
        d = self.slot(u(r, 16, 4))
        said = dict(reason=r[72], part=r[73], approval_slot=u(r, 68, 4), claim_amount=u(r, 24, 8), shown_on=r[74],
                    posted_on=u(r, 76, 4) - self.START_DAY)
        if d.legs & CLAIM:
            if any(getattr(d, f) != x for f, x in said.items()):
                d.legs |= OTHER_CLAIM
            return 'ignored'
        d.legs |= CLAIM
        for f, x in said.items():
            setattr(d, f, x)
        d.claim_s = self.sec(u(r, 8, 8))
        return 'applied'

    def verdict(self, r):
        d = self.slot(u(r, 16, 4))
        if d.legs & VERDICT:
            if (d.verdict, d.verdict_amount) != (r[72], u(r, 24, 8)):
                d.legs |= OTHER_VERDICT
            return 'ignored'
        d.legs |= VERDICT
        d.verdict, d.verdict_amount, d.verdict_s = r[72], u(r, 24, 8), self.sec(u(r, 8, 8))
        return 'applied'

    # -- settlement
    def tick(self, S):
        w = self.slot(0)
        if self.R < 11 or not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            return super().tick(S)
        self.S, self.fresh, now = S, {}, self.sec(S)
        w.run_tag = self.RUN_TAG
        p = w.last_settle_ns or self.START_NS
        self.from_day, self.last_day = p // DAY_NS, (S - 1) // DAY_NS
        closes = range(self.from_day, S // DAY_NS)
        for a in range(self.A):
            self.window_close(a, w)
            led = self.ledger(a)
            for n in range(self.N):
                if self.P0 + a * self.N + n in self.slots:
                    self.settle_approval(self.approval(a, n), led, now, len(closes) > 0)
            x = self.window(led)
            before = self.Book(self, a).kept() if x and self.credited_now(a) else None
            led.posted_balance -= x
            led.cycle_payments += x
            led.payments_u48 -= x
            if before:                                      # a payment after a credit of the same cycle: judged again
                self.set_right(a, self.credited_now(a)[0], before, self.from_day - 1)
            self.settle_refunds(a)
            self.settle_claims(a)
        for d in closes:
            for a in range(self.A):
                self.due_test(a, d)
                self.cycle_close(a, d, S // DAY_NS)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += len(closes)
        self.clean = True
        return 'tick'

    def settle_refunds(self, a): pass                       # disputes_refunds.py has them

    def credited_now(self, a):                              # the disputes credited in the running cycle
        v = self.ledger(a).cycles_closed
        return [d for d in self.disputes(a) if d.credited and d.closed_cycle == v]

    def settle_claims(self, a):                             # claims, then verdicts
        ds = self.disputes(a)
        for d in ds:
            if d.legs & CLAIM and d.state == NO_CLAIM:
                self.open(a, d)
        for d in ds:
            if d.state == OPENED and d.legs & VERDICT and self.day_of(d.verdict_s) <= self.START_DAY + d.resolve_on:
                x = {UPHELD: min(d.verdict_amount, d.disputed), DENY: 0, WITHDRAW: 0}[d.verdict]
                state = {UPHELD: CREDITED if x == d.disputed else CREDITED_PART, DENY: DENIED, WITHDRAW: WITHDRAWN}[d.verdict]
                self.end(a, d, state, x, self.last_day, self.from_day - 1)
                if state == WITHDRAWN:                      # its day is kept in the place of that of a credit (DISP-154)
                    d.credited_on = self.day_of(d.verdict_s) - self.START_DAY

    def left(self, a, h):                                   # of a posting after refunds, dispute credits and other credits (DISP-142)
        return max(0, self.slot(h).posted - sum(e.credited for e in self.disputes(a) if 2 <= e.state <= 6 and e.reason != NOT_CREDITED and e.approval_slot == h))

    def day_of(self, second):                               # the day of a stored second, inside the window of this step
        return max(self.from_day, min(self.last_day, self.START_DAY - 1 + second // 86_400))

    def returned_of(self, d): return 0                      # `refunded` of DISP-052; without refunds there is none

    def open(self, a, d):
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        r, day, g = self.day_of(d.claim_s), self.START_DAY + d.posted_on, d.shown_on
        others = [e for e in self.disputes(a) if e is not d and 1 <= e.state <= 6]
        item = self.slot(d.approval_slot) if d.reason != NOT_CREDITED else None
        fits = g <= v and day <= self.last_day and (g == 0 or day >= self.statement(a, g - 1).cut_day) \
            and (g == v or day <= self.statement(a, g).cut_day)
        same = [e for e in others if e.state != WITHDRAWN and e.reason == d.reason and (e.approval_slot, e.part) == (d.approval_slot, d.part)
                and (item or (e.posted_on, e.claim_amount) == (d.posted_on, d.claim_amount))]
        left = d.claim_amount if item is None else self.left(a, d.approval_slot) - sum(
            e.disputed - self.returned_of(e) for e in others if e.state == OPENED and e.approval_slot == d.approval_slot)
        if self.auth(a).status != 1:
            d.state = NOT_OPEN
        elif not fits or item and not (item.posted and item.parts >> d.part & 1):
            d.state = NO_SUCH_POSTING
        elif same:
            d.state = DUPLICATE
        elif d.reason != UNAUTHORIZED and g < v and r > self.statement(a, g).cut_day + 60:
            d.state = LATE
        elif left <= 0:
            d.state = NOTHING_LEFT
        else:
            d.state, d.disputed, d.opened_on = OPENED, min(d.claim_amount, left), r - self.START_DAY
            d.resolve_on = self.resolve_by(r, self.auth(a).cycle_day) - self.START_DAY
            d.marks = 0 if led.grace else SET_ASIDE
            before = [e for e in others if error_place(e) == error_place(d)]
            d.turn = len(before) + 1
            d.beside = sum(e.turn for e in before if e.state == OPENED)     # one of them at most

    @staticmethod
    def resolve_by(r, cycle_day):
        e = r
        while dom(e) != cycle_day:
            e += 1
        closes = 0
        q = e
        while closes < 2:                                   # the two cycles that begin after the one of the receipt
            q += 1
            closes += dom(q) == cycle_day
        return min(r + 90, q)

    def end(self, a, d, state, x, day, summed):
        """Ends a dispute with the credit x; `summed` is the last day whose addition is in LEDGER.interest_sum."""
        led = self.ledger(a)
        if d.reason != NOT_CREDITED:                        # changes nothing while only disputes credit a purchase
            x = min(x, self.left(a, d.approval_slot))
        before = self.Book(self, a).kept() if x else None
        d.state, d.closed_cycle = state, led.cycles_closed
        if x:
            d.credited, d.credited_on = x, day - self.START_DAY
            led.posted_balance -= x
            self.set_right(a, d, before, summed, d)

    def set_right(self, a, d, before, summed, fresh=None):
        led, now = self.ledger(a), self.Book(self, a)
        fees0, costs0, first0, second0 = before
        fees1, costs1, first1, second1 = now.kept()
        fee, cost = sum(fees0) - sum(fees1), sum(costs0) - sum(costs1)
        d.fee_credited += fee
        d.interest_credited += cost
        led.posted_balance -= fee + cost
        v, new = led.cycles_closed, now.credits(led.cycles_closed)
        old = [e for e in new if e is not fresh]
        if first1 or second1:
            r = now.weigh(v, first0, summed, ([], old), ([], new), [x - y for x, y in zip(fees0, fees1)], [x - y for x, y in zip(costs0, costs1)])
            r += now.regained(v, v) if first0 and not first1 else 0
        elif first0 or second0:
            r = led.interest_sum
        else:                                               # a free cycle holds its own purchases only
            r = now.weighed(v, False, summed, ([], old), ([], new), lambda e: e.shown_on == v and e.reason != NOT_CREDITED)
        led.interest_sum = max(0, led.interest_sum - r)
        led.grace = first1 * FROM_START | second1 * NOT_IN_FULL

    def due_test(self, a, d):
        if self.R < 11 or not any(1 <= e.state <= 6 for e in self.disputes(a)):     # without a dispute every rule is version 8's
            return super().due_test(a, d)
        self.day(a, d)
        led = self.ledger(a)
        v = led.cycles_closed
        if 1 <= v <= self.C and self.statement(a, v - 1).due_day == d:
            self.tests(a, v - 1, d)
        for e in self.disputes(a):
            if e.state == OPENED and self.START_DAY + e.resolve_on == d:
                self.end(a, e, LAPSED, e.disputed, d, d)

    def aside(self, a, d, wanted):                          # what is set aside on day d of the disputes that `wanted` takes
        ds, book = [e for e in self.disputes(a) if 1 <= e.state <= 6 and wanted(e)], self.Book(self, a)
        credits = [e for e in ds if e.credited]
        return total([e for e in ds if book.aside_on(e, d)], credits) - sum(e.credited for e in credits)

    def day(self, a, d):
        led = self.ledger(a)
        if self.R < 11:
            return super().day(a, d)
        if self.auth(a).status != 1:
            return
        v = led.cycles_closed
        late = 0 if self.S == (d + 1) * DAY_NS else self.fresh.get(id(led), 0)
        if led.grace:
            owed = led.posted_balance - self.aside(a, d, lambda e: True)
        else:
            new = lambda e: e.shown_on == v and e.reason != NOT_CREDITED
            owed = led.cycle_purchases - self.aside(a, d, new) - sum(e.credited for e in self.disputes(a) if new(e))
        led.interest_sum += max(0, owed - late)

    def tests(self, a, i, d):
        led, book, z = self.ledger(a), self.Book(self, a), self.statement(a, i)
        paid, v = led.cycle_payments, i + 1
        if paid < book.Q(i, v):
            led.past_due = 1
        fee = min(book.cap(i, v), book.amount(i, v)) if paid < book.Q(i, v) else 0
        if paid < book.B(i, v):
            if not led.grace & FROM_START:
                unpaid = book.owed(i, v) - paid - self.aside(a, d, lambda e: e.shown_on <= i or e.reason == NOT_CREDITED) \
                    - sum(e.credited for e in self.disputes(a) if e.reason == NOT_CREDITED and e.shown_on == v)
                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL
        led.cycle_late_fee = fee or led.cycle_late_fee
        led.posted_balance += fee

    def cycle_close(self, a, d, cut):
        led, c = self.ledger(a), self.ledger(a).cycles_closed
        kept = 0
        if self.R >= 11 and 1 <= c < self.C and self.auth(a).cycle_day == dom(d):
            kept = self.Book(self, a).K(c - 1, c)
        super().cycle_close(a, d, cut)
        if self.R >= 11 and led.cycles_closed > c:
            t = self.statement(a, c)
            t.flags |= IN_DISPUTE if any(e.state == OPENED for e in self.disputes(a)) else 0
            t.minimum_due = minimum8(t.new_balance, kept, interest(t.interest_sum, self.auth(a).rate))


def CLAIMED(acc, slot, app, x, day, t, reason=3, part=0, shown=0, tail=b'', seq=0):
    return data(9, slot, x, t, acc.to_bytes(4, 'little') + app.to_bytes(4, 'little') + bytes([reason, part, shown, 0])
                + day.to_bytes(4, 'little') + tail, seq)


def FOUND(acc, slot, what, x, t, tail=b'', seq=0):
    return data(10, slot, x, t, acc.to_bytes(4, 'little') + bytes(4) + bytes([what]) + tail, seq)
