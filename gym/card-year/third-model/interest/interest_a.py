"""Model A of rules version 8: version 7's model A (../approval-parts/parts_a.py) with interest, written from interest-specs.md
alone, line by line and day by day: the day's addition, the due test with its late fee, the full-balance test, the close.
Below version 8 it is version 7's model, and like that one it has nothing of stand-in."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_a as parts
from parts_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 7

F['AUTH'].update(rate=(6, 2, 0))
F['LEDGER'].update(interest_sum=(40, 8, 1), grace=(57, 1, 0))
F['STATEMENT'].update(interest_sum=(56, 8, 1))
FROM_START, NOT_IN_FULL = 1, 2                              # bits of LEDGER.grace
PAST_DUE, NO_GRACE = 1, 2                                   # bits of STATEMENT.flags
DENOMINATOR = 365 * 10_000


def interest(q, rate):
    return abs(q) * rate // DENOMINATOR * (1 if q > 0 else -1)   # truncated; the rules have no negative sum, a wrong table can


def minimum8(b, f, i):
    return 0 if b <= 0 else min(b, 99_999_999, max(2_500, b // 100 + f + i))


class Model(parts.Model):
    def __init__(self, R=8, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 8):
            raise Refused('R')
        super().__init__(R=min(R, 7), **kw)
        self.R = R

    # -- intake
    def application(self, r):
        if self.R < 8 or u(r, 20, 2) != 1:
            return super().application(r)
        bare = r[:66] + b'\0\0' + r[68:]                    # byte 65 and the bytes from 68 on stay with the older rule
        return u(r, 66, 2) <= 10_000 and super().application(bare)

    def account_open(self, r):
        did = super().account_open(r)
        if self.R >= 8 and did == 'applied':
            self.slot(u(r, 16, 4)).rate = u(r, 66, 2)
        return did

    # -- settlement
    def tick(self, S):
        self.S, self.fresh = S, {}                          # by LEDGER slot: what this step adds to `posted`
        return super().tick(S)

    def post_parts(self, s, led, now):
        self.fresh[id(led)] = self.fresh.get(id(led), 0) + s.clearing_amount - s.posted
        super().post_parts(s, led, now)

    def due_test(self, a, d):
        if self.R < 8:
            return super().due_test(a, d)
        self.day(a, d)
        super().due_test(a, d)
        self.full_balance_test(a, d)

    def day(self, a, d):
        led = self.ledger(a)
        if self.auth(a).status != 1:
            return
        late = 0 if self.S == (d + 1) * DAY_NS else self.fresh.get(id(led), 0)
        owed = led.posted_balance if led.grace else led.cycle_purchases
        led.interest_sum += max(0, owed - late)

    def full_balance_test(self, a, d):
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C:
            return
        z = self.statement(a, v - 1)
        if z.due_day != d or z.new_balance <= led.cycle_payments:
            return
        if not led.grace & FROM_START:
            led.interest_sum += (z.new_balance - led.cycle_payments) * (z.due_day + 1 - z.cut_day)
        led.grace |= NOT_IN_FULL

    def cycle_close(self, a, d, cut):
        s, led = self.auth(a), self.ledger(a)
        c = led.cycles_closed
        if self.R < 8 or s.status != 1 or s.cycle_day != dom(d) or c >= self.C:
            return super().cycle_close(a, d, cut)
        q = led.interest_sum if led.grace else 0
        i = interest(q, s.rate)
        led.posted_balance += i
        super().cycle_close(a, d, cut)
        t = self.statement(a, c)
        t.interest_sum = q
        t.flags |= NO_GRACE if led.grace & NOT_IN_FULL else 0
        t.minimum_due = minimum8(t.new_balance, t.late_fee, i)
        led.interest_sum, led.grace = 0, led.grace >> 1


def OPENRATE(acc, limit, cycle_day, rate, t, tail=b'', seq=0):
    return data(1, acc, limit, t, bytes([cycle_day, 0]) + rate.to_bytes(2, 'little') + tail, seq)


def shown(m, a, c):
    """The figures of a statement shown as text that interest brings: rate, sum, interest, year to date, date or words."""
    rate, t = m.auth(a).rate, m.statement(a, c)
    year = date(t.closing_day).year
    total = sum(interest(x.interest_sum, rate) for x in (m.statement(a, j) for j in range(c + 1)) if date(x.closing_day).year == year)
    avoid = None if t.new_balance <= 0 or rate == 0 else 'none' if t.flags & NO_GRACE else str(date(t.due_day))
    return '%d.%02d%%' % divmod(rate, 100), t.interest_sum, interest(t.interest_sum, rate), total, avoid
