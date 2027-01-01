"""Model A of rules version 14: version 9's model A (../refunds/refunds_a.py) with the payout of a credit balance and the
take-back of a refund, written from credit-balance-specs.md alone, line by line in the order of the settlement step:
approvals, payments, the request, refunds, take-backs, then each closed day with its due test, its asked payout and its cycle
close. It knows no interest, no dispute and no kind of request, so that
version 13 is version 9 here. Below version 14 it is that model, and PAYOUT_DAYS and PAYOUT_CYCLES are not read."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_a as nine
from refunds_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5, 7 and 9

F['REFUND'].update(reason=(1, 1, 0), take_back_s=(20, 4, 0), take_back_amount=(24, 4, 0), taken_back_cycle=(51, 1, 0),
                   taken_back_day=(60, 4, 0), debit=(28, 4, 0), raised=(32, 4, 0), stays=(36, 4, 0))                         # debit, raised, stays: 0 without disputes
F['PAYOUT'] = dict(legs=(0, 1, 0), request_s=(4, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), cycle=(50, 1, 0), day=(52, 4, 0),
                   amount=(56, 8, 0), received_day=(52, 4, 0), ended=(56, 4, 0))
TAKE_BACK_REFUSED, PAID_SINCE = 8, 16                       # bits 3 and 4 of REFUND.marks
HELD_BACK = 1                                               # bit 0 of PAYOUT.marks


class Model(nine.Model):
    def __init__(self, R=14, PAYOUT_DAYS=5, PAYOUT_CYCLES=6, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 9, 13, 14):
            raise Refused('R')
        super().__init__(R=min(R, 9), **kw)
        self.R, self.Y0, self.Y = R, self.slot_count, 0     # first PAYOUT slot, or the end of the table
        if R < 14:
            return
        if not 0 <= PAYOUT_DAYS <= 6:
            raise Refused('PAYOUT_DAYS')
        if PAYOUT_CYCLES != 0 and not 2 <= PAYOUT_CYCLES <= 255:
            raise Refused('PAYOUT_CYCLES')
        self.WAIT, self.K = PAYOUT_DAYS, PAYOUT_CYCLES
        self.asked = -(-self.DAYS // (PAYOUT_DAYS + 1))
        self.aged = -(-self.C // PAYOUT_CYCLES) if PAYOUT_CYCLES else 0
        self.Y = 1 + self.asked + self.aged
        self.slot_count += self.A * self.Y
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        return 'PAYOUT' if s >= self.Y0 else super().kind(s)

    def payout(self, a, y):
        return self.slot(self.Y0 + a * self.Y + y)

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        cat = u(rec, 20, 2)
        if self.R < 14 or self.ended or rec[22] != 1 or cat not in (11, 14, 15) or self.host(rec):
            return super().push(rec)
        if not self.fits(rec, cat):
            return self.dead(rec, 11, 0)
        self.clean = False
        s = self.slot(u(rec, 16, 4))
        if cat == 11:                                       # a take-back can have come first
            if s.legs & 1:
                return 'ignored'
            s.legs |= 1
            s.approval_slot, s.refund_amount, s.refund_s = u(rec, 68, 4), u(rec, 24, 8), self.sec(u(rec, 8, 8))
            s.merchant = u(rec, 72, 4)
            return 'applied'
        if cat == 14:
            if s.legs & 1:
                return 'ignored'
            s.legs, s.request_s = 1, self.sec(u(rec, 8, 8))
            return 'applied'
        if s.legs & 2:
            return 'ignored'
        s.legs |= 2
        s.reason, s.take_back_s, s.take_back_amount = rec[68], self.sec(u(rec, 8, 8)), u(rec, 24, 8)
        return 'applied'

    def fits(self, r, cat):
        h, acc, x = u(r, 16, 4), u(r, 64, 4), int.from_bytes(r[24:32], 'little', signed=True)
        if not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or any(r[32:40]):
            return False
        if cat == 14:
            return (x == 1 and h >= self.Y0 and (h - self.Y0) % self.Y == 0 and acc == 1 + (h - self.Y0) // self.Y
                    and not any(r[68:]))
        if not self.Q0 <= h < self.Y0 or acc != 1 + (h - self.Q0) // self.F:
            return False
        if cat == 15:
            return 1 <= x <= 99_999_999 and not any(r[69:])
        return self.refund_fits(r)

    # -- the settlement step, whole
    def tick(self, S):
        if self.R < 14:
            return super().tick(S)
        w = self.slot(0)
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored += 1
            return 'tick ignored'
        p = w.last_settle_ns or self.START_NS
        first, last, now = p // DAY_NS, S // DAY_NS, self.sec(S)
        today = (S - 1) // DAY_NS
        for a in range(self.A):
            led = self.ledger(a)
            self.window_close(a, w)
            for n in range(self.N):
                s = self.slots.get(self.P0 + a * self.N + n)
                if s is not None:
                    self.settle_approval(s, led, now, last > first)
            x = self.window(led)
            led.posted_balance -= x
            led.cycle_payments += x
            led.payments_u48 -= x
            q = self.payout(a, 0)
            if q.legs & 1 and q.state == 0:
                q.state, q.received_day = 1, today
            for r in self.refunds(a):
                if r.legs & 1 and r.state == 0:
                    self.credit(a, r, led, today, first)
            for r in self.refunds(a):
                if r.legs & 2 and r.state != 2:
                    self.take_back(a, r, led, today)
        for d in range(first, last):
            for a in range(self.A):
                self.due_test(a, d)
            for a in range(self.A):
                self.asked_payout(a, d)
            for a in range(self.A):
                self.cycle_close(a, d, last)
        for a in range(self.A):
            self.auth(a).open_to_buy = self.room(a)
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def refunds(self, a):
        return [r for r in (self.slots.get(self.Q0 + a * self.F + k) for k in range(self.F)) if r is not None]

    def room(self, a):
        """The open-to-buy as it would be written now."""
        return self.auth(a).credit_limit - self.ledger(a).posted_balance - self.ledger(a).confirmed_holds

    def take_back(self, a, r, led, day):
        x = r.refund_amount
        if (r.state == 1 and r.take_back_amount == x and 1 <= r.reason <= 3 and day <= r.credited_day + 1
                and not r.marks & PAID_SINCE and self.room(a) - x >= 0):
            led.posted_balance += x
            r.state, r.taken_back_cycle, r.taken_back_day = 2, led.cycles_closed, day
        else:
            r.marks |= TAKE_BACK_REFUSED
            r.legs &= ~2

    def required(self, a, c):
        """A refund that was taken back goes on lowering what statement c asks for."""
        if self.R < 14:
            return super().required(a, c)
        z = self.statement(a, c)
        old = sum(r.refund_amount - r.new_part for r in self.refunds(a) if r.state and r.credited_cycle == c + 1)
        return min(z.minimum_due, max(0, z.new_balance - old))

    def pay(self, a, y, d, x, marks=0):
        q, led = self.payout(a, y), self.ledger(a)
        if q.state:                                         # no stream does this (PAYOUT-061)
            return False
        q.state, q.marks, q.cycle, q.day, q.amount = 1, marks, led.cycles_closed, d, x
        led.posted_balance += x
        for r in self.refunds(a):
            if r.state == 1:
                r.marks |= PAID_SINCE
        return True

    def asked_payout(self, a, d):
        q = self.payout(a, 0)
        if q.state != 1 or d < q.received_day + self.WAIT:
            return
        credit = -self.ledger(a).posted_balance
        x = min(credit, self.room(a))
        if self.auth(a).status == 1 and x > 0:
            if not self.pay(a, 1 + (d - self.START_DAY) // (self.WAIT + 1), d, x, HELD_BACK if x < credit else 0):
                return
        q.legs = q.request_s = q.state = q.received_day = 0
        q.ended += 1

    def cycle_close(self, a, d, cut):
        s, led = self.auth(a), self.ledger(a)
        c = led.cycles_closed
        if self.R >= 14 and self.K and s.status == 1 and s.cycle_day == dom(d) and self.K - 1 <= c < self.C:
            b = led.posted_balance
            if b < 0 and all(self.statement(a, j).new_balance < 0 for j in range(c - self.K + 1, c)) and self.room(a) + b >= 0:
                self.pay(a, 1 + self.asked + c // self.K, d, -b)
        super().cycle_close(a, d, cut)


def PAYOUT_REQUEST(slot, acc, t, x=1, tail=b'', seq=0):
    return data(14, slot, x, t, acc.to_bytes(4, 'little') + tail, seq)


def TAKE_BACK(slot, acc, x, t, reason=2, tail=b'', seq=0):
    return data(15, slot, x, t, acc.to_bytes(4, 'little') + bytes([reason]) + tail, seq)
