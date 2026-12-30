"""Model A of the rules version with a second rate: version 8's model A (../interest/interest_a.py) with an offer, written from
second-rate-specs.md alone, rule by rule: two balances that every debit, payment, fee and charge is put on as it comes.
With OFFERS = 0 it is version 8's model, and below its version the model of that version."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a as eight
from interest_a import *  # noqa: F401,F403  the builders and constants of versions 4 to 8

RV = 16                                                     # the number of the version: here and nowhere else
VERSIONS = 1, 2, 3, 4, 5, 7, 8, RV
F['OFFER'] = dict(received=(0, 1, 0), offer_kind=(1, 1, 0), rate=(2, 2, 0), least_amount=(4, 4, 0), window_cycles=(8, 1, 0),
                  further_cycles=(9, 1, 0), state=(10, 1, 0), grace=(11, 1, 0), first_day=(12, 2, 0), last_day=(14, 2, 0),
                  end_day=(16, 2, 0), offer_interest_sum=(24, 8, 1), offer_balance=(40, 8, 1), offer_purchases=(48, 8, 1),
                  accrued_sum=(56, 8, 1))
F['OFFER_STATEMENT'] = dict(offer_balance=(0, 8, 1), offer_purchases=(8, 8, 1), offer_paid=(16, 8, 1), offer_interest_sum=(24, 8, 1),
                            accrued_sum=(32, 8, 1), status=(40, 1, 0), flags=(41, 1, 0))
PROMOTIONAL, DEFERRED = 1, 2
RECEIVED, RUNNING, ENDED, REFUSED_NOT_OPEN, REFUSED_RATE = range(5)
IN_OFFER = 16                                               # bit 4 of APPROVAL.flags


def closing(d, day):
    """The first day from d on whose day of the month is `day`."""
    while dom(d) != day:
        d += 1
    return d


def later(d, day, n):
    """The closing day n cycles after the closing day d."""
    for _ in range(n):
        d = closing(d + 1, day)
    return d


def split(P, S, O, m, turned):
    """What of the payments P of a cycle the offer part and the standard part of the last statement get."""
    least = min(P, m)
    to_offer = min(least, O)
    to_standard = least - to_offer
    rest = P - least
    for part in ('offer', 'standard') if turned else ('standard', 'offer'):
        if part == 'offer':
            x = min(rest, O - to_offer)
            to_offer += x
        else:
            x = min(rest, S - to_standard)
            to_standard += x
        rest -= x
    return to_offer, to_standard


class Two:
    """The two balances of an account while a step works on them."""
    def __init__(self, whole, offer):
        self.offer, self.standard = offer, whole - offer

    def debit(self, standard, offer, turned=False):
        """New debits. A credit in the standard balance is used up by them, the dearer first, in the turn the offer's first."""
        credit = max(0, -self.standard)
        self.standard += standard
        self.offer += offer
        if offer and credit:
            x = min(offer, credit if turned else max(0, credit - standard))
            self.offer -= x
            self.standard += x

    def surplus(self, x, turned):
        for part in ('offer', 'standard') if turned else ('standard', 'offer'):
            y = min(x, max(0, getattr(self, part)))
            setattr(self, part, getattr(self, part) - y)
            x -= y
        self.standard -= x                                  # nothing is owed any more: a credit


class Model(eight.Model):
    def __init__(self, R=RV, OFFERS=1, **kw):
        if R not in VERSIONS or R == RV and OFFERS not in (0, 1):
            raise Refused('R or OFFERS')
        super().__init__(R=min(R, 8), **kw)
        self.R, self.OFFERS = R, OFFERS if R == RV else 0
        self.O0 = self.slot_count                           # first OFFER slot: after every slot of the version below
        self.Z0 = self.O0 + self.A * self.OFFERS            # first OFFER_STATEMENT slot
        self.slot_count = self.Z0 + self.A * self.C * self.OFFERS
        if self.slot_count > M32:
            raise Refused('slot_count')

    def kind(self, s):
        return super().kind(s) if s < self.O0 else 'OFFER' if s < self.Z0 else 'OFFER_STATEMENT'

    def offer(self, a): return self.slot(self.O0 + a)
    def offer_statement(self, a, c): return self.slot(self.Z0 + a * self.C + c)

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        if self.R < RV or self.ended or rec[22] != 1 or u(rec, 20, 2) != 16 or self.host(rec):
            return super().push(rec)
        if not self.OFFERS or not self.offer_fits(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        s = self.slot(u(rec, 16, 4))
        if s.received:
            return 'ignored'
        s.received, s.offer_kind, s.rate = 1, rec[68], u(rec, 70, 2)
        s.least_amount, s.window_cycles, s.further_cycles = u(rec, 24, 8), rec[69], rec[72]
        return 'applied'

    def offer_fits(self, r):
        acc = u(r, 64, 4)
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and not any(r[32:40])
                    and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999
                    and 1 <= acc <= self.A and u(r, 16, 4) == self.O0 + acc - 1
                    and r[68] in (PROMOTIONAL, DEFERRED) and 1 <= r[69] <= 12 and 6 <= r[72] <= 36
                    and u(r, 70, 2) <= (10_000 if r[68] == PROMOTIONAL else 0) and not any(r[73:]))

    # -- the settlement step
    def tick(self, S):
        w = self.slot(0)
        if not self.OFFERS or not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            return super().tick(S)
        w.run_tag, self.S, self.fresh = self.RUN_TAG, S, {}
        p = w.last_settle_ns or self.START_NS
        first, last, now = p // DAY_NS, S // DAY_NS, self.sec(S)
        for a in range(self.A):
            led, o = self.ledger(a), self.offer(a)
            self.window_close(a, w)
            debits = [0, 0]                                 # standard, offer
            for n in range(self.N):
                s = self.slots.get(self.P0 + a * self.N + n)
                if s is not None:
                    was = s.state, s.posted
                    self.settle_approval(s, led, now, last > first)
                    if s.posted != was[1]:
                        if was[1] == 0 and self.member(o, s):
                            s.flags |= IN_OFFER
                        debits[bool(s.flags & IN_OFFER) and o.state == RUNNING] += s.posted - was[1]
            z = self.running(a, first)
            two = Two(led.posted_balance - sum(debits), o.offer_balance)
            two.debit(*debits, z[4])
            o.offer_purchases += debits[1]
            pay = self.window(led)
            before, after = (split(led.cycle_payments + x, *z[:3], z[4]) for x in (0, pay))
            two.offer -= after[0] - before[0]
            two.standard -= after[1] - before[1]
            two.surplus(pay - sum(after) + sum(before), z[4])
            led.posted_balance -= pay
            led.cycle_payments += pay
            led.payments_u48 -= pay
            o.offer_balance = two.offer
            assert two.offer + two.standard == led.posted_balance and two.offer >= 0 and not (two.offer and two.standard < 0)
            self.fresh[a] = debits
            self.take_in(a, (S - 1) // DAY_NS)
        for d in range(first, last):
            for a in range(self.A):
                if self.auth(a).status == 1:
                    self.day2(a, d)
                self.tests(a, d)
                self.close(a, d, last)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def member(self, o, s):
        """Whether an approval that is first posted now belongs to the offer: by its request, or by the clearing alone."""
        if o.state != RUNNING:
            return False
        if s.legs & 1 and s.response == 1:
            second, amount = s.request_s, s.request_amount
        else:
            second, amount = s.clearing_s, s.clearing_amount
        return o.first_day <= self.START_DAY - 1 + second // 86_400 <= o.last_day and amount >= o.least_amount

    def running(self, a, first):
        """S, O and m of the last statement, that statement, and whether this is one of the last two cycles of deferred interest;
        `first` is the first day that is not closed yet."""
        v, o, s = self.ledger(a).cycles_closed, self.offer(a), self.auth(a)
        z = self.statement(a, v - 1) if 1 <= v <= self.C else None
        O = self.offer_statement(a, v - 1).offer_balance if z else 0
        turned = o.state == RUNNING and o.offer_kind == DEFERRED and o.end_day <= later(closing(first, s.cycle_day), s.cycle_day, 1)
        return max(0, z.new_balance - O) if z else 0, O, z.minimum_due if z else 0, z, turned

    def take_in(self, a, w):
        o, s = self.offer(a), self.auth(a)
        if not o.received or o.state != RECEIVED:
            return
        if s.status != 1:
            o.state = REFUSED_NOT_OPEN
        elif o.rate >= s.rate:
            o.state = REFUSED_RATE
        else:
            k = closing(w, s.cycle_day)
            o.state, o.first_day = RUNNING, k + 1
            o.last_day = later(k, s.cycle_day, o.window_cycles)
            o.end_day = later(o.last_day, s.cycle_day, o.further_cycles)

    def day2(self, a, d):
        led, o = self.ledger(a), self.offer(a)
        late = [0, 0] if self.S == (d + 1) * DAY_NS else self.fresh[a]
        x, y = led.posted_balance - o.offer_balance - late[0], o.offer_balance - late[1]
        x, y = max(0, x + min(0, y)), max(0, y + min(0, x))
        led.interest_sum += x if led.grace else max(0, led.cycle_purchases - o.offer_purchases - late[0])
        if o.state != RUNNING:
            return
        if o.offer_kind == DEFERRED:
            o.accrued_sum += y
        else:
            o.offer_interest_sum += y if o.grace else max(0, o.offer_purchases - late[1])

    def tests(self, a, d):
        S, O, m, z, turned = self.running(a, d)
        led, o = self.ledger(a), self.offer(a)
        if z is None or z.due_day != d:
            return
        to_offer, to_standard = split(led.cycle_payments, S, O, m, turned)
        days = z.due_day + 1 - z.cut_day
        parts_due = [(led, S - to_standard, 'interest_sum')]
        if o.state == RUNNING and o.offer_kind == PROMOTIONAL:
            parts_due.append((o, O - to_offer, 'offer_interest_sum'))
        for slot, unpaid, total in parts_due:
            if unpaid > 0:
                if not slot.grace & FROM_START:
                    setattr(slot, total, getattr(slot, total) + unpaid * days)
                slot.grace |= NOT_IN_FULL
        eight.parts.Model.due_test(self, a, d)              # the minimum and its late fee, which joins the standard balance

    def close(self, a, d, cut):
        s, led, o = self.auth(a), self.ledger(a), self.offer(a)
        c = led.cycles_closed
        if s.status != 1 or s.cycle_day != dom(d) or c >= self.C:
            return
        q, marks = led.interest_sum if led.grace else 0, led.grace
        i = interest(q, s.rate)
        two, own = Two(led.posted_balance, o.offer_balance), 0
        shown_ = o.state == RUNNING and o.first_day <= d + 1
        if o.state == RUNNING:
            z = self.offer_statement(a, c)
            q2 = o.offer_interest_sum if o.grace else 0
            own = interest(q2, o.rate)
        two.debit(i, own)
        i += own
        if o.state == RUNNING:
            left, accrued = two.offer, o.accrued_sum
            if d == o.end_day:
                if left and o.offer_kind == DEFERRED:
                    extra = interest(accrued, s.rate)
                    two.standard += extra
                    i += extra
                two.standard, two.offer = two.standard + left, 0
            if shown_:
                before = self.offer_statement(a, c - 1).offer_balance if c else 0
                z.offer_balance, z.offer_purchases = two.offer, o.offer_purchases
                z.offer_paid = before + o.offer_purchases + own - left
                z.offer_interest_sum, z.accrued_sum = q2, accrued
                z.status, z.flags = 1, o.grace >> 1
            o.offer_balance, o.offer_purchases, o.offer_interest_sum, o.grace = two.offer, 0, 0, o.grace >> 1
            if d == o.end_day:
                o.state, o.grace, o.accrued_sum = ENDED, 0, 0
                self.fresh[a] = [sum(self.fresh[a]), 0]     # what was posted to it is standard from now on
        led.posted_balance = two.standard + two.offer
        eight.parts.Model.cycle_close(self, a, d, cut)
        t = self.statement(a, c)
        t.interest_sum = q
        t.flags |= NO_GRACE if marks & NOT_IN_FULL else 0
        t.minimum_due = minimum8(t.new_balance, t.late_fee, i)
        led.interest_sum, led.grace = 0, marks >> 1


def OFFER(acc, first_offer, least, kind, rate, window, further, t, tail=b'', seq=0):
    """first_offer: the id of the OFFER slot of account 0."""
    return data(16, first_offer + acc - 1, least, t, acc.to_bytes(4, 'little') + bytes([kind, window]) + rate.to_bytes(2, 'little')
                + bytes([further]) + tail, seq)


def charges(m, a, c):
    """What a cut statement charges: (standard, offer, accrued) interest."""
    t, rate = m.statement(a, c), m.auth(a).rate
    if not m.OFFERS or not m.offer_statement(a, c).status:
        return interest(t.interest_sum, rate), 0, 0
    z, o = m.offer_statement(a, c), m.offer(a)
    own = interest(z.offer_interest_sum, o.rate)
    before = m.offer_statement(a, c - 1).offer_balance if c else 0
    left = before + z.offer_purchases + own - z.offer_paid
    cliff = t.closing_day == o.end_day and o.offer_kind == DEFERRED and left > 0
    return interest(t.interest_sum, rate), own, interest(z.accrued_sum, rate) if cliff else 0


def shown(m, a, c):
    """The figures of a statement shown as text: those of version 8, and those of the offer where the statement has one."""
    if not m.OFFERS:
        return eight.shown(m, a, c)
    rate, t, o, z = m.auth(a).rate, m.statement(a, c), m.offer(a), m.offer_statement(a, c)
    year = date(t.closing_day).year
    total = sum(sum(charges(m, a, j)) for j in range(c + 1) if date(m.statement(a, j).closing_day).year == year)
    own = charges(m, a, c)
    O, S = z.offer_balance, t.new_balance - z.offer_balance
    due = str(date(t.due_day))
    last_two = z.status and o.offer_kind == DEFERRED and later(t.closing_day, m.auth(a).cycle_day, 2) >= o.end_day > t.closing_day
    avoid = None if S <= 0 or rate == 0 else 'none' if t.flags & NO_GRACE else due
    need = None if avoid in (None, 'none') else S + O if last_two else S + min(t.minimum_due, O)
    out = '%d.%02d%%' % divmod(rate, 100), t.interest_sum, own[0], total, avoid
    if not z.status:
        return out
    kind = 'promotional' if o.offer_kind == PROMOTIONAL else 'deferred'
    if kind == 'promotional':
        whole = O > 0 and o.rate > 0 and not z.flags & 1
        return out + (need, kind, '%d.%02d%%' % divmod(o.rate, 100), O, z.offer_purchases, z.offer_paid, z.offer_interest_sum, own[1],
                      due if whole and O else None, str(date(o.end_day)))
    pending = interest(z.accrued_sum, rate) if t.closing_day != o.end_day else 0
    return out + (need, kind, None, O, z.offer_purchases, z.offer_paid, pending, own[2], bool(last_two and O > 0), str(date(o.end_day)))
