"""Model A of the rules version of the complete statement: version 8's model A (../interest/interest_a.py) with a place for each
statement, written from statement-specs.md line by line: the record, the step with its passes, the judgement of all late fees
from the table, the bound of the interest given back, the notices of the minimum payment. Below R_STATEMENT it is version 8's."""
import functools
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a as before
from interest_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 8
from collections import namedtuple

R_STATEMENT = 22                                            # the one place where the models name the version
MAX = 99_999_999
WAIVER, CORRECTION = 1, 2                                   # reasons of the record; also the bits of PAGE.asked
NONE, FULL, SHORT, NEVER, TOO_LONG = range(5)               # PAGE.notice
LONGEST = 1_200
F['PAGE'] = dict(asked=(0, 1, 0), waived=(2, 2, 0), interest_asked=(4, 4, 0), interest_back=(8, 4, 0), fees_back=(12, 4, 0),
                 waived_day=(16, 4, 0), corrected_day=(20, 4, 0), interest_day=(24, 4, 0), notice=(28, 1, 0), months=(30, 2, 0),
                 counted=(32, 8, 1), months_cost=(40, 8, 1), payment_36=(48, 8, 1))
Judged = namedtuple('Judged', 'fee kept interest returned balance required')


# -- the notices of the minimum payment
def month(s, rate, pay=None):
    """(interest, payment, what is left) of one month of a balance s; pay: a payment other than the minimum."""
    i = (2 * s * rate + 120_000) // 240_000
    b = s + i
    p = min(b, pay if pay else min(MAX, max(2_500, b // 100 + i)))
    return i, p, b - p


def repaid(s, rate, pay):
    for _ in range(36):
        s = month(s, rate, pay)[2]
    return s == 0


@functools.lru_cache(maxsize=20_000)
def notices(b, least, rate):
    """(notice, months, cost, payment in 36 months) for a new balance, its minimum and the rate."""
    if b <= least:                                          # also every balance of 0 or less, whose minimum is 0
        return NONE, 0, 0, 0
    low, high = 0, b + b * rate // 120_000 + 1              # low does not repay, high repays at once
    while high - low > 1:
        mid = (low + high) // 2
        low, high = (low, mid) if repaid(b, rate, mid) else (mid, high)
    i, p, _ = month(b, rate)
    if p <= i:
        return NEVER, 0, 0, high
    s, n, cost = b, 0, 0
    while s:
        if n == LONGEST:
            return TOO_LONG, 0, 0, 0
        _, p, s = month(s, rate)
        n, cost = n + 1, cost + p
    if n < 42 or high < least:
        return SHORT, n, cost, 0
    return FULL, n, cost, high


def printed(n):
    """The time as it is printed: months below two years, else years to the nearest whole."""
    return '%d months' % n if n < 24 else '%d years' % ((n + 6) // 12)


class Model(before.Model):
    def __init__(self, R=R_STATEMENT, LATE_FEE_FIRST_MAX=3_000, LATE_FEE_REPEAT_MAX=4_100, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 8, R_STATEMENT):
            raise Refused('R')
        super().__init__(R=min(R, 8), **kw)
        self.R = R
        self.Q0 = self.slot_count                           # first PAGE slot
        if R < R_STATEMENT:
            return
        for name, amount, most in ('FIRST', self.FIRST, LATE_FEE_FIRST_MAX), ('REPEAT', self.REPEAT, LATE_FEE_REPEAT_MAX):
            if not 0 <= most <= 65_535 or amount > most:
                raise Refused('LATE_FEE_%s_MAX' % name)
        self.slot_count += self.A * self.C
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        return 'PAGE' if s >= self.Q0 else super().kind(s)

    def page(self, a, c): return self.slot(self.Q0 + a * self.C + c)

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        if self.R < R_STATEMENT or self.ended or rec[22] != 1 or u(rec, 20, 2) != 22 or self.host(rec):
            return super().push(rec)
        if not self.credit_fits(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.fee_credit(rec)

    def credit_fits(self, r):
        h, x, why = u(r, 16, 4), int.from_bytes(r[24:32], 'little', signed=True), r[68]
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and self.kind(h) == 'PAGE'
                    and u(r, 64, 4) == 1 + (h - self.Q0) // self.C and why in (WAIVER, CORRECTION)
                    and 0 <= x <= (MAX if why == CORRECTION else 0) and not any(r[32:40]) and not any(r[69:]))

    def fee_credit(self, r):
        s, why = self.slot(u(r, 16, 4)), r[68]
        if s.asked & why:
            return 'ignored'
        s.asked |= why
        if why == CORRECTION:
            s.interest_asked = u(r, 24, 8)
        return 'applied'

    # -- the judgement
    def judge(self, a, by=M64):
        """Every late fee of the account judged again, from the table alone and from the credits of the days up to `by`."""
        led, rate, n = self.ledger(a), self.auth(a).rate, self.ledger(a).cycles_closed
        st, pg = [self.statement(a, c) for c in range(n)], [self.page(a, c) for c in range(n)]
        on = lambda day, x: x if 0 < day <= by else 0
        fee = [t.late_fee for t in st] + [led.cycle_late_fee]
        billed = [interest(t.interest_sum, rate) for t in st]
        returned = [0] * n
        for j in range(n):                                  # each place fills the first statements after it that have interest left
            x = on(pg[j].interest_day, pg[j].interest_back)
            for c in range(j + 1, n):
                y = min(x, billed[c] - returned[c])
                returned[c], x = returned[c] + y, x - y
        kept, balance, required = [0] * (n + 1), [0] * n, [0] * n
        for c in range(n):
            by_test = min(by, st[c].due_day)
            stands = [0 if on(pg[k - 1].waived_day, 1) and pg[k - 1].waived_day <= by_test else kept[k] for k in range(1, c + 1)]
            back = sum(on(p.waived_day, p.waived) * (p.waived_day <= st[c].closing_day)
                       + on(p.corrected_day, p.fees_back) * (p.corrected_day <= st[c].closing_day)
                       + on(p.interest_day, p.interest_back) * (p.interest_day <= st[c].closing_day) for p in pg)
            wrong = sum(fee[1:c + 1]) - sum(stands) + sum(returned[:c + 1])
            b = balance[c] = st[c].new_balance + back - wrong
            required[c] = minimum8(b, stands[-1] if c else 0, billed[c] - returned[c])
            corrected = on(pg[c].corrected_day, 1)
            if fee[c + 1] and not corrected and pg[c].counted < required[c]:
                amount = self.REPEAT if any(kept[max(0, c - 5):c + 1]) else self.FIRST
                kept[c + 1] = min(fee[c + 1], amount, required[c])
        return Judged(fee, kept, billed, returned, balance, required)

    def tested(self, a, c):
        due, n = self.statement(a, c).due_day, self.ledger(a).cycles_closed
        return due <= self.statement(a, c + 1).closing_day if c + 1 < n else c < n and due < self.START_DAY + self.slot(0).days_closed

    def missed(self, a, c):
        """Whether statement c counts as missed for a rule that asks."""
        return self.tested(a, c) and not self.page(a, c).corrected_day and self.page(a, c).counted < self.judge(a).required[c]

    # -- the settlement step
    def tick(self, S):
        if self.R < R_STATEMENT:
            return super().tick(S)
        self.S, self.fresh = S, {}
        w = self.slot(0)
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored += 1
            return 'tick ignored'
        p = w.last_settle_ns or self.START_NS
        first, last = p // DAY_NS, S // DAY_NS
        for a in range(self.A):
            self.window_close(a, w)
            led = self.ledger(a)
            for n in range(self.N):
                s = self.slots.get(self.P0 + a * self.N + n)
                if s is not None:
                    self.settle_approval(s, led, self.sec(S), last > first)
            x = self.window(led)
            led.posted_balance -= x
            led.cycle_payments += x
            led.payments_u48 -= x
            self.give_back(a, first)
        for d in range(first, last):
            for a in range(self.A):
                self.due_test(a, d)
                self.cycle_close(a, d, last)
                self.give_back(a, d + 1)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def give_back(self, a, day):
        """Applies the records whose time has come; what they give back counts from `day` on."""
        led = self.ledger(a)
        n = led.cycles_closed
        for j in range(n):
            g, z = self.page(a, j), self.statement(a, j)
            if g.asked & CORRECTION and z.due_day < day:
                news = not g.corrected_day
                if g.interest_asked and not g.interest_day and j + 1 < n:
                    g.interest_back = min(g.interest_asked, self.room(a, j))
                    g.interest_day = day
                    led.posted_balance -= g.interest_back
                    news = True
                if news:
                    g.corrected_day = g.corrected_day or day
                    due = self.fees_due(a)
                    g.fees_back += due
                    led.posted_balance -= due
            fee = self.statement(a, j + 1).late_fee if j + 1 < n else led.cycle_late_fee
            if g.asked & WAIVER and not g.waived_day and fee:
                g.waived, g.waived_day = self.judge(a).kept[j + 1], day
                led.posted_balance -= g.waived

    def room(self, a, j):
        """The most interest that place j may give back: no k up to j gives back more than was billed after statement k."""
        got = self.judge(a)
        pg = [self.page(a, c) for c in range(len(got.interest))]
        return min(sum(got.interest[k + 1:]) - sum(g.interest_back for g in pg[k:]) for k in range(j + 1))

    def fees_due(self, a):
        got, n = self.judge(a), self.ledger(a).cycles_closed
        pg = [self.page(a, c) for c in range(n)]
        whole = sum(got.fee[c + 1] if pg[c].waived_day else got.fee[c + 1] - got.kept[c + 1] for c in range(n))
        return whole - sum(g.waived + g.fees_back for g in pg)

    def due_test(self, a, d):
        if self.R < R_STATEMENT:
            return super().due_test(a, d)
        self.day(a, d)
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C or self.statement(a, v - 1).due_day != d:
            return
        z, g, got = self.statement(a, v - 1), self.page(a, v - 1), self.judge(a)
        g.counted = led.cycle_payments
        if led.cycle_payments < got.required[v - 1]:
            led.past_due = 1
            amount = self.REPEAT if any(got.kept[max(0, v - 6):v]) else self.FIRST
            led.cycle_late_fee = min(amount, got.required[v - 1])
            led.posted_balance += led.cycle_late_fee
        unpaid = got.balance[v - 1] - led.cycle_payments
        if unpaid > 0:
            if not led.grace & FROM_START:
                led.interest_sum += unpaid * (z.due_day + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL

    def cycle_close(self, a, d, cut):
        c = self.ledger(a).cycles_closed
        super_r, self.R = self.R, min(self.R, 8)
        super().cycle_close(a, d, cut)
        self.R = super_r
        if self.R < R_STATEMENT or self.ledger(a).cycles_closed == c:
            return
        t, g, rate = self.statement(a, c), self.page(a, c), self.auth(a).rate
        stands = 0
        if c and not self.page(a, c - 1).waived_day:
            stands = self.judge(a).kept[c]
        t.minimum_due = minimum8(t.new_balance, stands, interest(t.interest_sum, rate))
        g.notice, g.months, g.months_cost, g.payment_36 = notices(t.new_balance, t.minimum_due, rate)


def CREDIT(m, acc, j, why, x, t, tail=b'', seq=0):
    """The FEE_CREDIT for statement j of an account; m gives the places."""
    return data(22, m.Q0 + (acc - 1) * m.C + j, x, t, acc.to_bytes(4, 'little') + bytes([why]) + tail, seq)


# -- the figures of a page
def figures(m, a, c):
    """What the page of statement c shows and no slot holds as a field: the credits with their days, the time to repay, the
    purchases that can be named and the rest of their sum, whether an earlier page's payment was in time after all."""
    t, g = m.statement(a, c), m.page(a, c)
    start = m.statement(a, c - 1).closing_day if c else 0
    here = lambda day: start < day <= t.closing_day
    credits = []
    for j in range(c):
        q = m.page(a, j)
        credits += [(q.waived_day, 'waived', j, q.waived)] * (here(q.waived_day) and q.waived > 0)
        credits += [(q.corrected_day, 'fees', j, q.fees_back)] * (here(q.corrected_day) and q.fees_back > 0)
        credits += [(q.interest_day, 'interest', j, q.interest_back)] * (here(q.interest_day) and q.interest_back > 0)
    items, low, high = [], (m.statement(a, c - 1).cut_day if c else 0) * DAY_NS, t.cut_day * DAY_NS
    for n in range(m.N):
        q = m.approval(a, n)
        when = q.settled_s * NS + m.OPEN_NS
        if q.posted and q.state != 1 and low < when <= high:
            items.append((n, q.posted, date((when - 1) // DAY_NS).isoformat(), q.merchant, q.mcc))
    time = printed(g.months) if g.months else None
    saving = max(0, g.months_cost - 36 * g.payment_36) if g.notice == FULL else None
    in_time = [j for j in range(c) if here(m.page(a, j).corrected_day)]
    return time, saving, sorted(credits), items, t.purchases - sum(x[1] for x in items), in_time, m.missed(a, c)
