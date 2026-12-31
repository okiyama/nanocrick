"""Model A of the rules version of the complete statement: version 8's model A (../interest/interest_a.py) with a place for each
statement, written from statement-specs.md line by line: the record, the step with its passes, the right book that is told from the
table alone, the sums that a correction takes days out of, the notices of the minimum payment. Below R_STATEMENT it is version 8's."""
import functools
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a as before
from interest_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 8
from collections import namedtuple

R_STATEMENT = 22                                            # the one place where the models name the version
MAX = 99_999_999
WAIVER, CORRECTION = 1, 2                                   # reasons of the record
WAIVED = 1 << 31                                            # the bit of PAGE.asked that a waiver sets; below it the amount of a correction
FELL = 1 << 15                                              # the bit of PAGE.months that says that the fee has gone back whole
NONE, FULL, SHORT, NEVER, TOO_LONG = range(5)               # the notices of a page
LONGEST = 1_200
F['PAGE'] = dict(asked=(0, 4, 0), right_day=(4, 2, 0), entered_day=(6, 2, 0), waived=(8, 2, 0), waived_day=(10, 2, 0), corrected_day=(12, 2, 0),
                 months=(14, 2, 0), fees_back=(16, 4, 0), interest_back=(20, 4, 0), counted=(24, 8, 1), day_sum=(32, 8, 1), late_sum=(40, 8, 1),
                 months_cost=(48, 8, 1), payment_36=(56, 8, 1))
# For each cut statement: the late fee charged for missing it, the one that holds, whether its minimum was met and whether grace was
# lost at its test, the payments that count there and up to the next cut, its right balance and required amount; its right interest, what it should have shown;
# the sums of the cycles after them.
Book = namedtuple('Book', 'fee kept met lost count total balance required interest shown least day_sum late_sum')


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
    """(months, cost, payment in 36 months) for a new balance, its minimum and the rate; `notice_of` says which notice that is."""
    if b <= least:                                          # also every balance of 0 or less, whose minimum is 0
        return 0, 0, 0
    low, high = 0, b + b * rate // 120_000 + 1              # low does not repay, high repays at once
    while high - low > 1:
        mid = (low + high) // 2
        low, high = (low, mid) if repaid(b, rate, mid) else (mid, high)
    i, p, _ = month(b, rate)
    if p <= i:
        return 0, 0, high
    s, n, cost = b, 0, 0
    while s:
        if n == LONGEST:
            return LONGEST + 1, 0, 0
        _, p, s = month(s, rate)
        n, cost = n + 1, cost + p
    if n < 42 or high < least:
        return n, cost, 0
    return n, cost, high


def notice_of(g):
    n = g.months % FELL
    return (TOO_LONG if n > LONGEST else FULL if g.payment_36 else SHORT) if n else NEVER if g.payment_36 else NONE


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
        h, x, why, t, e = u(r, 16, 4), int.from_bytes(r[24:32], 'little', signed=True), r[68], u(r, 72, 4), u(r, 76, 4)
        named = 1 <= x <= MAX and self.START_DAY <= t < e < self.START_DAY + self.DAYS if why == CORRECTION else x == t == e == 0
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and self.kind(h) == 'PAGE'
                    and u(r, 64, 4) == 1 + (h - self.Q0) // self.C and why in (WAIVER, CORRECTION) and named
                    and not any(r[32:40]) and not any(r[69:72]) and not any(r[80:]))

    def fee_credit(self, r):
        s = self.slot(u(r, 16, 4))
        if r[68] == WAIVER:
            did = not s.asked & WAIVED
            s.asked |= WAIVED
        else:
            did = not s.asked & ~WAIVED
            if did:
                s.asked |= u(r, 24, 8)
                s.right_day, s.entered_day = u(r, 72, 4), u(r, 76, 4)
        return 'applied' if did else 'ignored'

    # -- the right book
    def moves(self, a, more=()):
        """(amount, day it should have counted, day it entered) of the corrections applied, and of the places `more`."""
        pg = [(j, self.page(a, j)) for j in range(self.ledger(a).cycles_closed)]
        return [(g.asked & ~WAIVED, g.right_day, g.entered_day) for j, g in pg if g.corrected_day or j in more]

    def judge(self, a, more=(), old=None, day=0):
        """The right book of the account, from the table alone. With `old`, the book before, the corrections of the places `more`
        come in and the days before `day` are taken out of the sums."""
        led, rate, n = self.ledger(a), self.auth(a).rate, self.ledger(a).cycles_closed
        st, pg = [self.statement(a, c) for c in range(n)], [self.page(a, c) for c in range(n)]
        moves = self.moves(a, more)
        fee = [t.late_fee for t in st[1:]] + [led.cycle_late_fee] * (n > 0)
        k = Book(fee, [], [], [], [], [], [], [], [], [], [], [], [])
        owed, out = 0, []                                   # out: (first day, day after the last, amount) that the old book had too much
        if old:
            out = [(g.right_day, g.entered_day, g.asked & ~WAIVED) for j, g in enumerate(pg) if j in more]

        def too_much(first, last):
            return sum(x * max(0, min(last + 1, e, day) - max(first, t)) for t, e, x in out)
        for c in range(n + 1):
            here, j, last = st[c] if c < n else led, c - 1, st[c].closing_day if c < n else M32
            if c:
                z, g, first = st[j], pg[j], st[j].closing_day + 1
                paid = here.payments if c < n else led.cycle_payments
                failed = bool(here.flags & NO_GRACE if c < n else led.grace & NOT_IN_FULL)
                count, total = g.counted, paid
                for x, t, e in moves:                       # what should have counted here comes in, what counted here in its place goes out
                    count += x * ((first <= t <= z.due_day) - (first <= e <= z.due_day))
                    total += x * ((first <= t <= last) - (first <= e <= last))
                k.count.append(count), k.total.append(total)
                k.met.append(g.months >= FELL or count >= k.required[j] or k.least[j] < z.minimum_due and total >= k.required[j])
                amount = self.REPEAT if any(k.kept[max(0, j - 6):]) else self.FIRST
                k.kept.append(0 if k.met[j] else min(fee[j], amount, k.required[j]))
                k.lost.append(failed and not (count >= k.balance[j] or k.shown[j] < z.new_balance and total >= k.balance[j]))
                q, late = g.day_sum if c < n else led.interest_sum, g.late_sum
                if old:
                    out.append((z.due_day + 1, g.waived_day or M32, old.kept[j] - k.kept[j]))
                    late -= too_much(z.due_day + 1, last)
                    if j and k.lost[j - 1]:
                        q -= too_much(first, last)
                    elif k.lost[j]:
                        q = min(q, late + (k.balance[j] - count) * (z.due_day + 1 - z.cut_day))
                    else:
                        q = 0 if c < n else g.day_sum
                k.day_sum.append(max(0, q))
                k.late_sum.append(max(0, late))
            if c < n:
                i = interest(k.day_sum[j], rate) if c else 0
                k.interest.append(i)
                if old:
                    out.append((here.closing_day + 1, M32, old.interest[c] - i))
                owed += here.purchases - here.payments + i
                right = owed - sum(x for x, t, e in moves if t <= here.closing_day < e)

                def asks(by):
                    stand = [0 if 0 < pg[i].waived_day <= by else k.kept[i] for i in range(c)]
                    b = right + sum(stand)
                    return b, minimum8(b, stand[-1] if c else 0, i)
                b, least = asks(here.closing_day)
                k.shown.append(b), k.least.append(least)
                b, least = asks(here.due_day)
                k.balance.append(b), k.required.append(least)
        return k

    def tested(self, a, c):
        due, n = self.statement(a, c).due_day, self.ledger(a).cycles_closed
        return due <= self.statement(a, c + 1).closing_day if c + 1 < n else c < n and due < self.START_DAY + self.slot(0).days_closed

    def missed(self, a, c):
        """Whether statement c counts as missed for a rule that asks."""
        return self.tested(a, c) and not self.judge(a).met[c]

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
            old = self.judge(a) if x else None              # the book before the payments of the window
            led.posted_balance -= x
            led.cycle_payments += x
            led.payments_u48 -= x
            self.give_back(a, first, old)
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

    def give_back(self, a, day, old=None):
        """A pass: applies the records whose time has come; what they give back counts from `day` on. old: the book before the
        payments that the step has credited."""
        led = self.ledger(a)
        n = led.cycles_closed
        pg = [self.page(a, j) for j in range(n)]
        new = [j for j, g in enumerate(pg) if g.asked & ~WAIVED and not g.corrected_day and self.statement(a, j).due_day < day and g.entered_day <= day]
        again = [j for j, g in enumerate(pg) if g.corrected_day > self.statement(a, n - 1).closing_day] if old else []
        if new or again:
            old = old or self.judge(a)
            got = self.judge(a, new, old, day)
            to = pg[(new or again)[0]]
            back = [was - now for was, now in zip(old.kept, got.kept)], [was - now for was, now in zip(old.interest, got.interest)]
            assert min(back[0] + back[1]) >= 0
            fees, cost = sum(x for x, g in zip(back[0], pg) if not g.waived_day), min(sum(back[1]), M32 - to.interest_back)
            to.fees_back += fees
            to.interest_back += cost
            led.posted_balance -= fees + cost
            for j, g in enumerate(pg):
                g.late_sum = got.late_sum[j]
                if j + 1 < n:
                    g.day_sum = got.day_sum[j]
                if got.fee[j] and not got.kept[j]:
                    g.months |= FELL
            led.interest_sum = got.day_sum[-1]
            led.grace = 2 * got.lost[-1] + (n > 1 and got.lost[-2])
            for j in new:
                pg[j].corrected_day = day
        for j, g in enumerate(pg):
            fee = self.statement(a, j + 1).late_fee if j + 1 < n else led.cycle_late_fee
            if g.asked & WAIVED and not g.waived_day and fee:
                g.waived, g.waived_day = self.judge(a).kept[j], day
                led.posted_balance -= g.waived

    def day(self, a, d):
        super().day(a, d)
        led = self.ledger(a)
        n = led.cycles_closed
        if self.R < R_STATEMENT or not n:
            return
        late = 0 if self.S == (d + 1) * DAY_NS else self.fresh.get(id(led), 0)
        g, bought = self.page(a, n - 1), max(0, led.cycle_purchases - late)
        g.day_sum += bought
        g.late_sum += max(0, led.posted_balance - late) if d > self.statement(a, n - 1).due_day else bought

    def due_test(self, a, d):
        if self.R < R_STATEMENT:
            return super().due_test(a, d)
        self.day(a, d)
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C or self.statement(a, v - 1).due_day != d:
            return
        z, g = self.statement(a, v - 1), self.page(a, v - 1)
        g.counted = led.cycle_payments
        got = self.judge(a)
        if not got.met[v - 1]:
            led.past_due = 1
            amount = self.REPEAT if any(got.kept[max(0, v - 7):v - 1]) else self.FIRST
            led.cycle_late_fee = min(amount, got.required[v - 1])
            led.posted_balance += led.cycle_late_fee
        unpaid = got.balance[v - 1] - got.count[v - 1]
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
        if c:
            self.page(a, c - 1).day_sum = t.interest_sum
            stands = 0 if self.page(a, c - 1).waived_day else self.judge(a).kept[c - 1]
        t.minimum_due = minimum8(t.new_balance, stands, interest(t.interest_sum, rate))
        g.months, g.months_cost, g.payment_36 = notices(t.new_balance, t.minimum_due, rate)


def CREDIT(m, acc, j, why, x, t, days=(0, 0), tail=b'', seq=0):
    """The FEE_CREDIT for statement j of an account; m gives the places. days: when a payment should have counted, when it entered."""
    return data(22, m.Q0 + (acc - 1) * m.C + j, x, t, acc.to_bytes(4, 'little') + bytes([why, 0, 0, 0])
                + days[0].to_bytes(4, 'little') + days[1].to_bytes(4, 'little') + tail, seq)


# -- the figures of a page
def figures(m, a, c):
    """What the page of statement c shows and no slot holds as a field: which notice it has, the credits with their days, the time to
    repay, the purchases that can be named and the rest of their sum, the payments that a correction put on another day."""
    t, g = m.statement(a, c), m.page(a, c)
    start = m.statement(a, c - 1).closing_day if c else 0
    here = lambda day: start < day <= t.closing_day
    credits = []
    for j in range(c):
        q = m.page(a, j)
        credits += [(q.waived_day, 'waived', j, q.waived)] * (here(q.waived_day) and q.waived > 0)
        credits += [(q.corrected_day, 'fees', j, q.fees_back)] * (here(q.corrected_day) and q.fees_back > 0)
        credits += [(q.corrected_day, 'interest', j, q.interest_back)] * (here(q.corrected_day) and q.interest_back > 0)
    items, low, high = [], (m.statement(a, c - 1).cut_day if c else 0) * DAY_NS, t.cut_day * DAY_NS
    for n in range(m.N):
        q = m.approval(a, n)
        when = q.settled_s * NS + m.OPEN_NS
        if q.posted and q.state != 1 and low < when <= high:
            items.append((n, q.posted, date((q.request_s * NS + m.OPEN_NS) // DAY_NS).isoformat(), q.merchant, q.mcc))
    notice = notice_of(g)
    time = printed(g.months % FELL) if notice in (FULL, SHORT) else None
    saving = max(0, g.months_cost - 36 * g.payment_36) if notice == FULL else None
    in_time = [(j, m.page(a, j).asked & ~WAIVED, m.page(a, j).right_day) for j in range(c) if here(m.page(a, j).corrected_day)]
    return notice, time, saving, sorted(credits), items, t.purchases - sum(x[1] for x in items), in_time, m.missed(a, c)
