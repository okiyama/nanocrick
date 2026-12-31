"""Model B of the rules version of the complete statement: version 8's model B (../interest/interest_b.py) and another way to
say the same.

What an account owes is told once from the beginning (`story`): purchases, less each payment in the cycle in which it should have
counted, the interest on the sums that are right, and the late fees that hold. A correction sets the posted balance to that. What
the sums lose by it is counted day by day. The due test is version 8's own, made on a statement and a total of payments that for
this moment show what is right. The day of a credit comes from a formula. The payment that repays in 36 months is found from the
other end: the greatest balance that a payment can repay."""
import collections
import datetime
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_b as before
from interest_b import DAY_NS, MAX, NS, YEAR, Refused, crc_of, envelope  # noqa: F401

NEW = 22                                                    # the version, for this model
YEARLY = 120_000                                            # twelve months of hundredths of a percent


@dataclass
class Params(before.Params):
    rules_version: int = NEW
    late_fee_first_max: int = 3_000
    late_fee_repeat_max: int = 4_100


def cents(s, rate):
    whole, rest = divmod(s * rate, YEARLY)
    return whole + (2 * rest >= YEARLY)


def before_a_month(left, pay, rate):
    """The greatest balance of which not more than `left` is left after one month and one payment."""
    s = (left + pay) * YEARLY // (YEARLY + rate) + 2
    while s + cents(s, rate) > left + pay:
        s -= 1
    return s


def in_36(b, rate):
    def reach(pay):
        s = 0
        for _ in range(36):
            s = before_a_month(s, pay, rate)
        return s
    grown = (1 + rate / YEARLY) ** 36
    pay = max(1, int(b / 36 if not rate else b * rate / YEARLY / (1 - 1 / grown)))
    while reach(pay) >= b:
        pay -= 1
    while reach(pay) < b:
        pay += 1
    return pay


def in_words(months):
    years = months // 12 + (months % 12 >= 6)
    return f'{months} months' if months < 24 else f'{years} years'


def estimate(b, least, rate):
    if b <= 0 or least == b:
        return 0, 0, 0
    paid, s, k = [], b, 0
    while s > 0 and k <= 1_200:
        i = cents(s, rate)
        s += i
        pay = max(2_500, i + s // 100)
        pay = s if pay > s else pay
        pay = MAX if pay > MAX else pay
        if not paid and pay <= i:
            return 0, 0, in_36(b, rate)
        paid.append(pay)
        s -= pay
        k += 1
    if k > 1_200:
        return 1_201, 0, 0
    pay = in_36(b, rate)
    shown = k >= 42 and pay >= least
    return k, sum(paid), pay * shown


Told = collections.namedtuple('Told', 'shown asked holds missed marks early sums late charges')

class Card(before.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=8 if v == NEW else v))
        self.p, self.R, self.was = p, v, {}
        self.pages = self.slots
        if v == NEW:
            if not (p.late_fee_first <= p.late_fee_first_max <= 65_535 and p.late_fee_repeat <= p.late_fee_repeat_max <= 65_535):
                raise Refused('ceiling')
            self.slots += p.a * self.C
            if self.slots >= 1 << 32:
                raise Refused('slots')
            self.t = bytearray(64 * self.slots)

    def page(self, a, c):
        return self.pages + a * self.C + c

    # -- intake: a record that version 8 refuses with reason 11 is taken back when it is a good one of kind 22
    def push(self, rec):
        k = len(self.dlq)
        super().push(rec)
        if self.R == NEW and len(self.dlq) == k + 1 and rec[20:22] == b'\x16\0' and self.dlq[k][45:48] == b'\0\x0b\0' and self.credit_good(rec):
            self.dlq.pop()
            h, why = struct.unpack_from('<I', rec, 16)[0], rec[68]
            had = self.g(h, 0, 4)
            if why == 1:
                self.s(h, 0, 4, had | 1 << 31)
            elif had % (1 << 31) == 0:
                self.s(h, 0, 4, had + struct.unpack_from('<I', rec, 24)[0])
                self.t[64 * h + 4:64 * h + 8] = rec[72:74] + rec[76:78]

    def credit_good(self, rec):
        _, ts, h, _, _, _, x, second = struct.unpack_from('<QQIHBBqQ', rec)
        acc, why, right, came = struct.unpack_from('<IIII', rec, 64)
        if rec[44] % 2 == 0 or second or any(rec[80:]) or not self.open_ns <= ts < self.end_ns:
            return False
        if acc not in range(1, self.p.a + 1) or h not in range(self.page(acc - 1, 0), self.page(acc, 0)):
            return False
        if why == 1:
            return x == right == came == 0
        return why == 2 and 0 < x <= MAX and self.p.start_day <= right < came <= self.p.start_day + self.p.days - 1

    # -- what is right
    def story(self, a, new=(), was=None, today=0):
        """Tells the account from the beginning, with the corrections that were applied. With `was`, what was told before, those of
        the places `new` come in too, and what is told less is taken out of the sums of the days before `today`."""
        led, rate, n = self.ledger(a), self.g(self.auth(a), 6, 2), self.g(self.ledger(a), 24, 2)
        z, q = [self.stmt(a, c) for c in range(n)], [self.page(a, c) for c in range(n)]
        closing, due = [self.g(h, 24, 4) for h in z], [self.g(h, 32, 4) for h in z]
        gone = [self.g(h, 10, 2) or 10**9 for h in q]       # the day of a waiver
        paid = []                                           # of each cycle: what came by the due day, what came after it
        for c in range(n + 1):
            whole = self.g(z[c], 48, 8, True) if c < n else self.g(led, 48, 8, True)
            by = self.g(q[c - 1], 24, 8, True) if c else 0
            paid.append([by, whole - by])
        less = collections.Counter()                        # by day: what was told too much
        for j in range(n):
            if self.g(q[j], 12, 2) or j in new:
                x, right, came = self.g(q[j], 0, 4) % (1 << 31), self.g(q[j], 4, 2), self.g(q[j], 6, 2)
                for day, y in (right, x), (came, -x):
                    c = sum(day > k for k in closing)
                    paid[c][not c or day > due[c - 1]] += y
                if was and j in new:
                    less.update(dict.fromkeys(range(right, came), x))
        told = Told([], [], [], [], [], [], [], [], [])
        owed = 0
        for c in range(n + 1):
            i = 0
            if c:
                k, early, both = c - 1, paid[c][0], sum(paid[c])
                (b, least), (b0, least0) = told.asked[k], told.shown[k]
                fee = self.g(z[c], 42, 2) if c < n else self.g(led, 58, 2)
                mark = self.g(z[c], 41, 1) // 2 if c < n else self.g(led, 57, 1) // 2
                missed = early < least and not (least0 < self.g(z[k], 44, 4) and both >= least)
                again = [f for f in told.holds[-6:] if f]
                hold = min(fee, least, self.p.late_fee_repeat if again else self.p.late_fee_first) if missed else 0
                mark = mark and early < b and not (b0 < self.g(z[k], 16, 8, True) and both >= b)
                was_charged = c > 1 and told.marks[-1]
                missed = missed and not self.g(q[k], 14, 2) >> 15
                hold *= missed
                told.early.append(early), told.missed.append(missed), told.holds.append(hold), told.marks.append(bool(mark))
                day_sum, late_sum = self.g(q[k], 32, 8, True), self.g(q[k], 40, 8, True)
                total = day_sum if c < n else self.g(led, 40, 8, True)
                if was:
                    stop = closing[c] + 1 if c < n else today
                    for d in range(due[k] + 1, min(gone[k], today)):
                        less[d] += was.holds[k] - hold
                    late = late_sum - sum(less[d] for d in range(due[k] + 1, stop))
                    late_sum = max(0, late)
                    if was_charged:
                        total -= sum(less[d] for d in range(closing[k] + 1, stop))
                    elif mark:
                        total = min(total, late + (b - early) * (due[k] + 1 - self.g(z[k], 28, 4)))
                    else:
                        total = 0 if c < n else day_sum
                told.sums.append(max(0, total)), told.late.append(late_sum)
                i = told.sums[-1] * rate // YEAR
            if c == n:
                break
            told.charges.append(i)
            if was:
                for d in range(closing[c] + 1, today):
                    less[d] += was.charges[c] - i
            owed += self.g(z[c], 8, 8, True) - sum(paid[c]) + i
            for by, to in (closing[c], told.shown), (due[c], told.asked):
                stand = [f * (gone[k] > by) for k, f in enumerate(told.holds)]
                b = owed + sum(stand)
                to.append((b, min(MAX, b, max(2_500, b // 100 + (stand[-1] if stand else 0) + i)) if b > 0 else 0))
        return told

    # -- settlement
    def tick(self, S):
        if self.R != NEW:
            return super().tick(S)
        last = self.g(0, 8, 8)
        self.first = (last or self.start_ns) // DAY_NS
        self.was = {a: (self.story(a), self.g(self.ledger(a), 48, 8)) for a in range(self.p.a) if any(self.g(self.page(a, j), 12, 2) for j in range(self.C))}
        super().tick(S)
        if self.g(0, 8, 8) != last and self.first == S // DAY_NS:    # no day was closed: the credits of the window come now
            for a in range(self.p.a):
                self.add(self.auth(a), 8, 8, self.settle_credits(a, self.first))

    def run_to(self, a, d):
        days, led, n = d + 1 - self.since[a], self.ledger(a), self.g(self.ledger(a), 24, 2)
        if self.R == NEW and n and days > 0:                # no due day and no close lies between two events
            late, ends = self.fresh.get(led, 0), self.S == (d + 1) * DAY_NS
            bought, all_ = ((days - ends) * max(0, x - late) + ends * max(0, x) for x in (self.g(led, 16, 8, True), self.g(led, 0, 8, True)))
            q = self.page(a, n - 1)
            self.add(q, 32, 8, bought)
            self.add(q, 40, 8, all_ if d > self.g(self.stmt(a, n - 1), 32, 4) else bought)
        super().run_to(a, d)

    def settle_credits(self, a, today):
        """Gives back what is due on `today` or was before; -> the sum."""
        led, total = self.ledger(a), 0
        n, (was, paid) = self.g(led, 24, 2), self.was.pop(a, (None, 0))
        was = was if paid != self.g(led, 48, 8) else None  # what was told before the payments of this step, if there are any
        q, z = [self.page(a, j) for j in range(n)], [self.stmt(a, j) for j in range(n)]
        if not any(self.g(h, 0, 4) for h in q):
            return 0
        self.run_to(a, today - 1)
        new = [j for j in range(n) if self.g(q[j], 0, 4) % (1 << 31) and not self.g(q[j], 12, 2)
               and max(self.g(z[j], 32, 4) + 1, self.g(q[j], 6, 2)) <= today]
        here = [j for j in range(n) if self.g(q[j], 12, 2) > self.g(z[-1], 24, 4)]
        if new or here and was:
            was = was or self.story(a)
            told, to = self.story(a, new, was, today), q[new[0] if new else here[0]]
            fees = [self.g(h, 42, 2) for h in z[1:]] + [self.g(led, 58, 2)]
            total = sum(f - hold * (not self.g(h, 10, 2)) for f, hold, h in zip(fees, told.holds, q)) - sum(self.g(h, 8, 2) + self.g(h, 16, 4) for h in q)
            cost = min(sum(was.charges) - sum(told.charges), (1 << 32) - 1 - self.g(to, 20, 4))
            self.add(to, 16, 4, total)
            self.add(to, 20, 4, cost)
            total += cost
            self.add(led, 0, 8, -total)
            for j in new:
                self.s(q[j], 12, 2, today)
            for j in range(n):
                self.s(q[j], 40, 8, told.late[j])
                if fees[j] and not told.holds[j]:
                    self.s(q[j], 14, 2, self.g(q[j], 14, 2) | 1 << 15)
                if j < n - 1:
                    self.s(q[j], 32, 8, told.sums[j])
            self.s(led, 40, 8, told.sums[-1])
            self.s(led, 57, 1, 2 * told.marks[-1] + (n > 1 and told.marks[-2]))
        for j in range(n):
            charged = self.g(z[j + 1], 42, 2) if j + 1 < n else self.g(led, 58, 2)
            if self.g(q[j], 0, 4) >> 31 and charged and self.g(q[j], 10, 2) == 0:
                x = self.story(a).holds[j]
                self.s(q[j], 8, 2, x)
                self.s(q[j], 10, 2, today)
                self.add(led, 0, 8, -x)
                total += x
        return total

    def due_test(self, a, d):
        if self.R != NEW:
            return super().due_test(a, d)
        if d == self.first:
            self.settle_credits(a, d)
        led, n = self.ledger(a), self.g(self.ledger(a), 24, 2)
        z = self.stmt(a, n - 1)
        if n == 0 or self.g(z, 32, 4) != d:
            return super().due_test(a, d)
        self.run_to(a, d)
        paid = self.g(led, 48, 8, True)
        self.s(self.page(a, n - 1), 24, 8, paid)
        keep = {self.stmt(a, c): self.slot(self.stmt(a, c)) for c in range(n)}
        told = self.story(a)
        for c in range(1, n):
            self.s(self.stmt(a, c), 42, 2, told.holds[c - 1])
        self.s(z, 16, 8, told.asked[-1][0])
        self.s(z, 44, 4, told.asked[-1][1])
        self.s(led, 48, 8, told.early[-1])
        super().due_test(a, d)
        self.s(led, 48, 8, paid)
        for h, b in keep.items():
            self.t[64 * h:64 * h + 64] = b

    def cycle_close(self, a, d, cut):
        c = self.g(self.ledger(a), 24, 2)
        super().cycle_close(a, d, cut)
        if self.R != NEW:
            return
        if self.g(self.ledger(a), 24, 2) > c:
            z, q = self.stmt(a, c), self.page(a, c)
            if c:
                self.s(self.page(a, c - 1), 32, 8, self.g(z, 56, 8, True))
            if self.g(z, 42, 2):                            # as it is told now, before the next due day
                gone = self.g(self.page(a, c - 1), 10, 2)
                fee, i = 0 if gone else self.story(a).holds[c - 1], self.g(z, 56, 8, True) * self.g(self.auth(a), 6, 2) // YEAR
                b = self.g(z, 16, 8, True)
                self.s(z, 44, 4, max(0, min(b, MAX, max(2_500, b // 100 + fee + i))))
            months, cost, pay = estimate(self.g(z, 16, 8, True), self.g(z, 44, 4), self.g(self.auth(a), 6, 2))
            self.s(q, 14, 2, months)
            self.t[64 * q + 48:64 * q + 64] = struct.pack('<qq', cost, pay)
        self.settle_credits(a, d + 1)

    # -- the figures of the pages
    def pages_of(self, a):
        n, out = self.g(self.ledger(a), 24, 2), []
        missed = self.story(a).missed
        given = []
        for j in range(n):
            q = self.page(a, j)
            for day, word, off, size in (10, 'waived', 8, 2), (12, 'fees', 16, 4), (12, 'interest', 20, 4):
                if self.g(q, day, 2) and self.g(q, off, size):
                    given.append((self.g(q, day, 2), word, j, self.g(q, off, size)))
        begin, cut = 0, 0
        for c in range(n):
            z, q = self.stmt(a, c), self.page(a, c)
            closing, at = self.g(z, 24, 4), self.g(z, 28, 4)
            months, cost, pay = self.g(q, 14, 2) % (1 << 15), self.g(q, 48, 8), self.g(q, 56, 8)
            time = in_words(months) if 0 < months <= 1_200 else None
            kind = 4 if months > 1_200 else (2 - (pay > 0)) if months else 3 * (pay > 0)
            items, rest = [], self.g(z, 8, 8, True)
            for k in range(self.p.n):
                h = self.approval(a, k)
                second = self.g(h, 60, 4) + self.open_ns // NS
                if self.g(h, 56, 4) and self.g(h, 48, 1) != 1 and cut * 86_400 < second <= at * 86_400:
                    day = datetime.date(1970, 1, 1) + datetime.timedelta((self.g(h, 8, 4) + self.open_ns // NS) // 86_400)
                    items.append((k, self.g(h, 56, 4), day.isoformat(), self.g(h, 12, 4), self.g(h, 2, 2)))
                    rest -= self.g(h, 56, 4)
            days = self.g(0, 20, 4) + self.p.start_day
            due = self.g(z, 32, 4)
            tested = due < (self.g(self.stmt(a, c + 1), 24, 4) + 1 if c + 1 < n else days)
            out.append((kind, time, (cost - min(36 * pay, cost)) if kind == 1 else None,
                        sorted(x for x in given if begin < x[0] <= closing), items, rest,
                        [(j, self.g(self.page(a, j), 0, 4) % (1 << 31), self.g(self.page(a, j), 4, 2)) for j in range(c)
                         if begin < self.g(self.page(a, j), 12, 2) <= closing],
                        tested and missed[c]))
            begin, cut = closing, at
        return out
