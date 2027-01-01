"""Model A of payments completed (rules/payments-design.md): version 8's model A (../interest/interest_a.py) with a place for
each payment, returned payments and held money, written from payments-specs.md, rule by rule in the order of the settlement step.

After a return it works cycle by cycle: the day figures from the credit on rise, each cycle since is judged by its statement and
its sum formed anew by the case that it falls into. Below the version it is version 8's model."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a as interest_model
from interest_a import *  # noqa: F401,F403  the builders and constants of the versions before
from interest_a import DAY_NS, FROM_START, M32, NO_GRACE, NOT_IN_FULL, NS, OPEN, PAST_DUE, Refused, dom, interest, u

R_PAYMENTS = 15                                             # the number of the version: payments-design.md, section 1
RETURN_DAYS, KEPT_DAYS, KEPT_STATEMENTS, HISTORY = 60, 92, 4, 24
CREDITED, RETURNED = 1, 2                                   # PAYMENT.state
TOO_LATE, MINIMUM_MISSED = 1, 2                             # bits of PAYMENT.marks
NOT_OPEN = -2**63                                           # the balance figure of a day on which the account was not open

F['LEDGER'].update(returned_interest=(32, 8, 1))
F['PAYMENT'] = dict(legs=(0, 1, 0), returns_refused=(2, 2, 0), amount=(4, 4, 0), refused_count=(8, 4, 0), sum0=(12, 4, 0), sum1=(36, 4, 0), sum2=(60, 4, 0), refused_sum=(16, 8, 0),
                    paid_ns=(24, 8, 0), held=(32, 4, 0), interest_added=(40, 8, 1), state=(48, 1, 0), marks=(49, 1, 0),
                    credited_cycle=(50, 2, 0), credited_day=(52, 2, 0), returned_cycle=(54, 2, 0), returned_day=(56, 2, 0),
                    fee_charged=(58, 2, 0))
F['HISTORY'], F['PAYOUT'] = {}, {}
for _k in range(4):
    F['HISTORY'].update({f'balance{_k}': (16 * _k, 8, 1), f'purchases{_k}': (16 * _k + 8, 8, 1), f'missing{_k}': (16 * _k, 8, 1),
                         f'charged{_k}': (16 * _k + 8, 7, 0), f'next_charged{_k}': (16 * _k + 15, 1, 0)})


class Model(interest_model.Model):
    MINIMUM_HAS_ADDED = True                                # whether the minimum payment contains the interest added by returns

    def __init__(self, R=R_PAYMENTS, PLACES=None, **kw):
        super().__init__(R=8 if R == R_PAYMENTS else R, **kw)
        self.R = R
        if R != R_PAYMENTS:
            return
        self.PLACES = 2 * self.C + 51 if PLACES is None else PLACES
        if not 2 * self.C + 51 <= self.PLACES <= 65_535:
            raise Refused('PLACES')
        self.old = self.slot_count                          # between the slots of version 8 and the places stand the PAYOUT slots of
        self.Y0 = self.old + self.A * (1 - -self.DAYS // 6)  # version 14 with PAYOUT_DAYS 5 and PAYOUT_CYCLES 0, which nobody writes here
        self.H0 = self.Y0 + self.A * (self.PLACES + 1)      # first HISTORY slot
        self.slot_count = self.H0 + self.A * HISTORY
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        if self.R != R_PAYMENTS or s < self.old:
            return super().kind(s)
        if s < self.Y0:
            return 'PAYOUT'
        return 'PAYMENT' if s < self.H0 else 'HISTORY'

    def place(self, a, m): return self.slot(self.Y0 + a * (self.PLACES + 1) + min(m, self.PLACES))
    def places(self, a):
        """The touched places of the account in ascending number, without the last one, which credits nothing."""
        first = self.Y0 + a * (self.PLACES + 1)
        return [(m, self.slots[first + m]) for m in range(self.PLACES) if first + m in self.slots]

    # -- the kept figures
    def figure(self, a, d):
        """The slot and the position of closed day d."""
        i = d % KEPT_DAYS
        return self.slot(self.H0 + a * HISTORY + i // 4), i % 4

    def balance_on(self, a, d):
        s, k = self.figure(a, d)
        return getattr(s, f'balance{k}')

    def purchases_on(self, a, d):
        s, k = self.figure(a, d)
        return getattr(s, f'purchases{k}')

    def raise_balance(self, a, d, x):
        s, k = self.figure(a, d)
        if getattr(s, f'balance{k}') != NOT_OPEN:
            setattr(s, f'balance{k}', getattr(s, f'balance{k}') + x)

    def kept(self, a, c, f):
        return getattr(self.slot(self.H0 + a * HISTORY + HISTORY - 1), f'{f}{c % KEPT_STATEMENTS}')

    def keep(self, a, c, f, v):
        setattr(self.slot(self.H0 + a * HISTORY + HISTORY - 1), f'{f}{c % KEPT_STATEMENTS}', v)

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R != R_PAYMENTS or self.ended or rec[22] != 1 or kind not in (5, 20) or self.host(rec):
            return super().push(rec)
        if not self.names_a_place(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        m = u(rec, 68, 2)
        s, x = self.place(u(rec, 64, 4) - 1, m), u(rec, 24, 8)
        if kind == 5:
            return self.take_payment(s, x, u(rec, 8, 8), m >= self.PLACES)
        return self.take_return(s, x, u(rec, 72, 8), m >= self.PLACES)

    def names_a_place(self, r):
        acc, m = u(r, 64, 4), u(r, 68, 2)
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS
                    and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999 and not any(r[32:40])
                    and 1 <= acc <= self.A and u(r, 16, 4) == self.Y0 + (acc - 1) * (self.PLACES + 1) + min(m, self.PLACES)
                    and not any(r[70:72]) and not any(r[72 if u(r, 20, 2) == 5 else 80:]))

    def take_payment(self, s, x, t, beyond):
        if beyond or s.legs & 1 and (s.amount, s.paid_ns) != (x, t):
            s.refused_count += 1
            s.refused_sum += x
            return 'refused'
        if s.legs & 1:
            return 'ignored'
        if s.legs and (s.amount, s.paid_ns) != (x, t):      # the return that waits speaks of another payment
            s.returns_refused = min(65_535, s.returns_refused + 1)
            s.legs = 0
        s.legs, s.amount, s.paid_ns = s.legs | 1, x, t
        return 'applied'

    def take_return(self, s, x, t, beyond):
        if beyond or s.legs & 2 or s.legs and (s.amount, s.paid_ns) != (x, t):
            s.returns_refused = min(65_535, s.returns_refused + 1)
            return 'refused'
        s.legs, s.amount, s.paid_ns = s.legs | 2, x, t
        return 'applied'

    # -- the settlement step
    def tick(self, S):
        if self.R != R_PAYMENTS:
            return super().tick(S)
        w = self.slot(0)
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored += 1
            return 'tick ignored'
        first, last = (w.last_settle_ns or self.START_NS) // DAY_NS, S // DAY_NS
        self.S, self.fresh, now = S, {}, self.sec(S)
        for a in range(self.A):
            self.window_close(a, w)
            led = self.ledger(a)
            for n in range(self.N):
                s = self.slots.get(self.P0 + a * self.N + n)
                if s is not None:
                    self.settle_approval(s, led, now, last > first)
            back = self.take_back(a, first)                 # first what was credited before: new money is then weighed against it
            self.credit(a, first)
            back = sorted(back + self.take_back(a, first), key=lambda y: y[0])
            if back:
                back = [y for _, y in back]
                self.judge_again(a, first, back)
                self.test_minimum_again(a, first, back)
        for d in range(first, last):
            for a in range(self.A):
                self.due_test(a, d)
                self.cycle_close(a, d, last)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            held = sum(y.held for _, y in self.places(a) if y.state == CREDITED and last - y.credited_day <= RETURN_DAYS)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds - held
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def credit(self, a, f):
        led = self.ledger(a)
        v = led.cycles_closed
        for _, y in self.places(a):
            if not y.legs & 1 or y.state:
                continue
            owed = max(0, led.posted_balance + led.confirmed_holds)
            y.held = max(0, y.amount - owed)
            led.posted_balance -= y.amount
            led.cycle_payments += y.amount
            y.state, y.credited_cycle, y.credited_day = CREDITED, v, f
            if v and f <= self.statement(a, v - 1).due_day:
                self.keep(a, v - 1, 'missing', self.kept(a, v - 1, 'missing') - y.amount)

    def take_back(self, a, f):
        led, back = self.ledger(a), []
        for m, y in self.places(a):
            if y.state != CREDITED or not y.legs & 2 or y.marks & TOO_LATE:
                continue
            if f - y.credited_day > RETURN_DAYS:
                y.marks |= TOO_LATE
                continue
            y.state, y.returned_cycle, y.returned_day = RETURNED, led.cycles_closed, f
            led.posted_balance += y.amount
            back.append((m, y))
        return back

    # -- interest after a return
    def closing(self, a, c, f):
        """The last closed day of cycle c, when f is the first day that is not closed."""
        return self.statement(a, c).closing_day if c < self.ledger(a).cycles_closed else f - 1

    def counted_in(self, a, y, c):
        """Whether payment y had lowered what was missing on statement c: credited before its cut, or by its due day."""
        return y.credited_cycle <= c or y.credited_cycle == c + 1 and y.credited_day <= self.statement(a, c).due_day

    def judge_again(self, a, f, back):
        led, rate = self.ledger(a), self.auth(a).rate
        v, k0 = led.cycles_closed, min(y.credited_cycle for y in back)
        for y in back:
            for d in range(y.credited_day, f):
                self.raise_balance(a, d, y.amount)
            for c in range(max(0, k0 - 1), v):
                if self.counted_in(a, y, c):
                    self.keep(a, c, 'missing', self.kept(a, c, 'missing') + y.amount)
        began = k0 > 0 and self.kept(a, k0 - 1, 'next_charged') == 1
        added = 0
        for k in range(k0, v + 1):
            end = self.closing(a, k, f)
            z = self.statement(a, k - 1) if k else None
            fails = bool(z) and z.due_day <= end and self.kept(a, k - 1, 'missing') > 0
            days = range(max(z.closing_day + 1 if z else self.START_DAY, f - KEPT_DAYS), end + 1)
            if began:
                q = sum(max(0, self.balance_on(a, d)) for d in days)
            elif fails:
                q = self.kept(a, k - 1, 'missing') * (z.due_day + 1 - z.cut_day)
                q += sum(self.purchases_on(a, d) if d <= z.due_day else max(0, self.balance_on(a, d)) for d in days)
            else:
                q = 0 if k < v else sum(self.purchases_on(a, d) for d in days)
            if k == v:
                led.interest_sum, led.grace = q, FROM_START * began + NOT_IN_FULL * fails
                break
            self.sum_up(a, k, q)
            more = interest(q, rate) - self.kept(a, k, 'charged')
            self.keep(a, k, 'charged', interest(q, rate))
            self.keep(a, k, 'next_charged', int(fails))
            added += more
            for d in range(end + 1, f):
                self.raise_balance(a, d, more)
            for c in range(k, v):
                self.keep(a, c, 'missing', self.kept(a, c, 'missing') + more)
            began = fails
        led.posted_balance += added
        led.returned_interest += added
        if added:                                           # only one that a close had passed can have cost interest
            next(y for y in back if y.credited_cycle < v).interest_added = added

    def sum_up(self, a, k, q):
        """Keeps on each returned payment the cent-days of cycle k without the payments that came back."""
        for _, y in self.places(a):
            if y.state == RETURNED and y.credited_cycle <= k < y.returned_cycle:
                setattr(y, f'sum{k - y.credited_cycle}', min(q, 2**32 - 1))

    # -- the minimum payment
    def late_fee(self, a, limit):
        v = self.ledger(a).cycles_closed
        repeat = any(self.statement(a, j).late_fee for j in range(max(0, v - 6), v))
        return min(self.REPEAT if repeat else self.FIRST, limit)

    def test_minimum_again(self, a, f, back):
        led = self.ledger(a)
        v = led.cycles_closed
        for c in sorted({y.credited_cycle for y in back}):
            if c == 0 or c < v - 1:
                continue
            z = self.statement(a, c - 1)
            if z.due_day > self.closing(a, c, f):           # the test was not made
                continue
            came_back = [y for y in back if y.credited_cycle == c and y.credited_day <= z.due_day]
            own = [y for _, y in self.places(a) if y.state and y.credited_cycle == c]
            missed = led.past_due if c == v else self.statement(a, c).flags & PAST_DUE
            if not came_back or missed or any(y.marks & MINIMUM_MISSED for y in own):
                continue
            if sum(y.amount for y in own if y.state == CREDITED and y.credited_day <= z.due_day) >= z.minimum_due:
                continue
            came_back[0].marks |= MINIMUM_MISSED
            limit = z.minimum_due
            if c == v:
                led.past_due = 1
            elif self.statement(a, c).due_day < f:
                limit = min(limit, self.statement(a, c).minimum_due)
            if led.cycle_late_fee == 0:
                fee = self.late_fee(a, limit)
                came_back[0].fee_charged = led.cycle_late_fee = fee
                led.posted_balance += fee

    # -- the closed day
    def due_test(self, a, d):
        if self.R != R_PAYMENTS:
            return super().due_test(a, d)
        led = self.ledger(a)
        self.day(a, d)
        v = led.cycles_closed
        if not 1 <= v <= self.C or self.statement(a, v - 1).due_day != d:
            return
        z = self.statement(a, v - 1)
        stands = led.cycle_payments - sum(y.amount for _, y in self.places(a) if y.state == RETURNED and y.credited_cycle == v)
        missing = self.kept(a, v - 1, 'missing')
        if z.minimum_due > stands:
            led.past_due = 1
            if led.cycle_late_fee == 0:
                led.cycle_late_fee = self.late_fee(a, z.minimum_due)
                led.posted_balance += led.cycle_late_fee
        if missing > 0:
            if not led.grace & FROM_START:
                led.interest_sum += missing * (z.due_day + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL

    def day(self, a, d):
        if self.R != R_PAYMENTS:
            return super().day(a, d)
        led, late = self.ledger(a), 0
        if self.S != (d + 1) * DAY_NS:
            late = self.fresh.get(id(led), 0)
        s, k = self.figure(a, d)
        is_open = self.auth(a).status == 1
        setattr(s, f'balance{k}', led.posted_balance - late if is_open else NOT_OPEN)
        setattr(s, f'purchases{k}', max(0, led.cycle_purchases - late) if is_open else 0)
        super().day(a, d)

    def cycle_close(self, a, d, cut):
        led = self.ledger(a)
        c, failed, q = led.cycles_closed, led.grace >> 1, led.interest_sum if led.grace else 0
        super().cycle_close(a, d, cut)
        if self.R != R_PAYMENTS or led.cycles_closed == c:
            return
        t, i = self.statement(a, c), interest(q, self.auth(a).rate)
        if self.MINIMUM_HAS_ADDED:
            t.minimum_due = interest_model.minimum8(t.new_balance, t.late_fee, i + led.returned_interest)
        self.keep(a, c, 'missing', t.new_balance)
        self.keep(a, c, 'charged', i)
        self.keep(a, c, 'next_charged', failed)
        led.returned_interest = 0


def PAYMENT(g, acc, number, x, t, seq=0):
    """A payment to account slot acc under the version of model g."""
    if g.R != R_PAYMENTS:
        return data(5, acc + g.A, x, t, acc.to_bytes(4, 'little') + number.to_bytes(2, 'little'), seq)
    return data(5, g.Y0 + (acc - 1) * (g.PLACES + 1) + min(number, g.PLACES), x, t, acc.to_bytes(4, 'little') + number.to_bytes(2, 'little'), seq)


def RETURN(g, acc, number, x, paid_ns, t, seq=0):
    return data(20, g.Y0 + (acc - 1) * (g.PLACES + 1) + min(number, g.PLACES), x, t,
                acc.to_bytes(4, 'little') + number.to_bytes(2, 'little') + b'\0\0' + paid_ns.to_bytes(8, 'little'), seq)
