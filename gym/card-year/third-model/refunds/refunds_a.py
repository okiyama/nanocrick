"""Model A of rules version 9: version 7's model A (../approval-parts/parts_a.py) with merchant refunds, written from
refunds-specs.md alone, line by line in the order of the settlement step: approvals, payments, refunds one by one, then the
closed days. Below version 9 it is version 7's model, and `F` is not read.
It has nothing of stand-in or interest: `network_next`, the sums of daily balances and the marks of grace stay 0."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_a as parts
from parts_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5 and 7

F['APPROVAL'].update(last_cycle_posted=(32, 4, 0), last_cycle=(51, 1, 0))
F['REFUND'] = dict(legs=(0, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0),
                   state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0))
OVER_REFUNDED, NOT_POSTED, AFTER_TEST = 1, 2, 4


class Model(parts.Model):
    def __init__(self, R=9, F=4, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 9):
            raise Refused('R')
        super().__init__(R=min(R, 7), **kw)
        self.R, self.Q0 = R, self.slot_count                # first REFUND slot, or the end of the table
        self.F = F if R >= 9 else 0
        if not 0 <= self.F <= 65_535:
            raise Refused('F')
        self.slot_count += self.A * self.F
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        return 'REFUND' if s >= self.Q0 else super().kind(s)

    def refund(self, a, k):
        return self.slot(self.Q0 + a * self.F + k)

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 9 or self.ended or rec[22] != 1 or u(rec, 20, 2) != 11 or self.host(rec):
            return super().push(rec)
        if not self.refund_fits(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        s = self.slot(u(rec, 16, 4))
        if s.legs & 1:
            return 'ignored'
        s.legs, s.approval_slot, s.refund_amount = 1, u(rec, 68, 4), u(rec, 24, 8)
        s.refund_s, s.merchant = self.sec(u(rec, 8, 8)), u(rec, 72, 4)
        return 'applied'

    def refund_fits(self, r):
        h, acc, app = u(r, 16, 4), u(r, 64, 4), u(r, 68, 4)
        if not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or any(r[32:40]) or any(r[80:]):
            return False
        if not 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999:
            return False
        if not self.Q0 <= h < self.slot_count or acc != 1 + (h - self.Q0) // self.F:
            return False
        return app == 0 or self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1

    # -- the settlement step, whole
    def tick(self, S):
        if self.R < 9:
            return super().tick(S)
        w = self.slot(0)
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored += 1
            return 'tick ignored'
        p = w.last_settle_ns or self.START_NS
        first, last, now = p // DAY_NS, S // DAY_NS, self.sec(S)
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
            for k in range(self.F):
                r = self.slots.get(self.Q0 + a * self.F + k)
                if r is not None and r.legs & 1 and r.state == 0:
                    self.credit(a, r, led, (S - 1) // DAY_NS, first)
        for d in range(first, last):
            for a in range(self.A):
                self.due_test(a, d)
            for a in range(self.A):
                self.cycle_close(a, d, last)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def post_parts(self, s, led, now):
        d = s.clearing_amount - s.posted
        super().post_parts(s, led, now)
        if self.R >= 9 and d:
            s.last_cycle_posted = d + (s.last_cycle_posted if s.last_cycle == led.cycles_closed else 0)
            s.last_cycle = led.cycles_closed

    def credited(self, a):
        return [r for r in (self.slots.get(self.Q0 + a * self.F + k) for k in range(self.F)) if r is not None and r.state == 1]

    def credit(self, a, r, led, day, open_day):
        """open_day: the first day that no step before this one closed."""
        c = led.cycles_closed
        led.posted_balance -= r.refund_amount
        if r.approval_slot:
            q = self.slot(r.approval_slot)
            others = [o for o in self.credited(a) if o.approval_slot == r.approval_slot]
            T = sum(o.refund_amount for o in others)
            T_new = sum(o.new_part for o in others if o.credited_cycle == c)
            in_cycle = q.last_cycle_posted if q.last_cycle == c else 0
            earlier = q.posted - in_cycle
            r.new_part = max(0, min(in_cycle - T_new, r.refund_amount - max(0, earlier - (T - T_new))))
            if q.posted == 0:
                r.marks |= NOT_POSTED
            elif T + r.refund_amount > q.posted:
                r.marks |= OVER_REFUNDED
        if 1 <= c <= self.C and self.statement(a, c - 1).due_day < open_day:
            r.marks |= AFTER_TEST
        r.state, r.credited_cycle, r.credited_day = 1, c, day

    def left_after_refunds(self, a, app):
        """What later areas read of a purchase; no rule of version 9 does."""
        return max(0, self.slot(app).posted - sum(r.refund_amount for r in self.credited(a) if r.approval_slot == app))

    def required(self, a, c):
        """What statement c still asks for: refunds of the cycle after it count by their old parts."""
        z = self.statement(a, c)
        old = sum(r.refund_amount - r.new_part for r in self.credited(a) if r.credited_cycle == c + 1)
        return min(z.minimum_due, max(0, z.new_balance - old))

    def due_test(self, a, d):
        if self.R < 9:
            return super().due_test(a, d)
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C or self.statement(a, v - 1).due_day != d:
            return
        ask = self.required(a, v - 1)
        if ask <= led.cycle_payments:
            return
        led.past_due = 1
        repeat = any(self.statement(a, j).late_fee for j in range(max(0, v - 6), v))
        led.cycle_late_fee = min(ask, self.REPEAT if repeat else self.FIRST)
        led.posted_balance += led.cycle_late_fee


def REFUND(slot, acc, app, x, t, merchant=77, mcc=5411, issuer=None, I=4, tail=b'', seq=0):
    """`app` 0: the refund names no purchase."""
    issuer = 1 + (acc - 1) % I if issuer is None else issuer
    p = b''.join(v.to_bytes(n, 'little') for v, n in ((acc, 4), (app, 4), (merchant, 4), (mcc, 2), (issuer, 2)))
    return data(11, slot, x, t, p + tail, seq)
