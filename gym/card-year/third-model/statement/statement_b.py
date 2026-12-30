"""Model B of the rules version of the complete statement: version 8's model B (../interest/interest_b.py) and another way to
say the same.

What an account owes is told once from the beginning (`story`): purchases less payments, the interest that was not given back, and
the late fees that hold. A correction gives back what the posted balance is above that. The due test is version 8's own, made on
a statement that for this moment shows the right balance, minimum and fees. The day of a credit comes from a formula. The payment
that repays in 36 months is found from the other end: the greatest balance that a payment can repay."""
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
        return 0, 0, 0, 0
    paid, s, k = [], b, 0
    while s > 0 and k <= 1_200:
        i = cents(s, rate)
        s += i
        pay = max(2_500, i + s // 100)
        pay = s if pay > s else pay
        pay = MAX if pay > MAX else pay
        if not paid and pay <= i:
            return 3, 0, 0, in_36(b, rate)
        paid.append(pay)
        s -= pay
        k += 1
    if k > 1_200:
        return 4, 0, 0, 0
    pay = in_36(b, rate)
    shown = k >= 42 and pay >= least
    return 1 if shown else 2, k, sum(paid), pay * shown


class Card(before.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=8 if v == NEW else v))
        self.p, self.R, self.credit = p, v, None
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
            had = self.g(h, 0, 1)
            if had & why == 0:
                self.s(h, 0, 1, had + why)
                if why == 2:
                    self.t[64 * h + 4:64 * h + 8] = rec[24:28]

    def credit_good(self, rec):
        _, ts, h, _, _, _, x, second = struct.unpack_from('<QQIHBBqQ', rec)
        acc, why = struct.unpack_from('<IB', rec, 64)
        if rec[44] % 2 == 0 or second or any(rec[69:]) or not self.open_ns <= ts < self.end_ns:
            return False
        if acc not in range(1, self.p.a + 1) or h not in range(self.page(acc - 1, 0), self.page(acc, 0)):
            return False
        return why == 1 and x == 0 or why == 2 and 0 <= x <= MAX

    # -- what is right
    def story(self, a, more=(None, 0)):
        """Tells the account from the beginning. more: (place, interest) that is about to be given back.
        -> balances and minimums of the cut statements, the fee that holds for each cycle, what of `more` finds no interest."""
        led, rate, n = self.ledger(a), self.g(self.auth(a), 6, 2), self.g(self.ledger(a), 24, 2)
        owed = pool = 0
        balances, minimums, holds = [], [], [0]
        for c in range(n):
            z, q = self.stmt(a, c), self.page(a, c)
            i = self.g(z, 56, 8, True) * rate // YEAR
            gone = min(i, pool)
            pool -= gone
            owed += self.g(z, 8, 8, True) - self.g(z, 48, 8, True) + i - gone
            due = self.g(z, 32, 4)
            stand = [f if not 0 < self.g(self.page(a, k - 1), 16, 4) <= due else 0 for k, f in enumerate(holds) if k]
            b = owed + sum(stand)
            least = min(MAX, b, max(2_500, (b // 100 if b > 0 else 0) + (stand[-1] if stand else 0) + i - gone)) if b > 0 else 0
            charged = self.g(self.stmt(a, c + 1), 42, 2) if c + 1 < n else self.g(led, 58, 2)
            again = [f for f in holds[-6:] if f]
            hold = min(charged, least, self.p.late_fee_repeat if again else self.p.late_fee_first)
            holds.append(0 if self.g(q, 20, 4) or self.g(q, 32, 8, True) >= least else hold)
            balances.append(b)
            minimums.append(least)
            pool += self.g(q, 8, 4) + more[1] * (more[0] == c)
        owed += self.g(led, 16, 8, True) - self.g(led, 48, 8, True)
        owed += sum(f for k, f in enumerate(holds) if k and not self.g(self.page(a, k - 1), 16, 4))
        return balances, minimums, holds, pool, owed

    # -- settlement
    def tick(self, S):
        if self.R != NEW:
            return super().tick(S)
        last = self.g(0, 8, 8)
        self.first = (last or self.start_ns) // DAY_NS
        super().tick(S)
        if self.g(0, 8, 8) != last and self.first == S // DAY_NS:    # no day was closed: the credits of the window come now
            for a in range(self.p.a):
                self.add(self.auth(a), 8, 8, self.settle_credits(a, self.first))

    def settle_credits(self, a, today):
        """Gives back what is due on `today` or was before; -> the sum."""
        led, total = self.ledger(a), 0
        n = self.g(led, 24, 2)
        if not any(self.g(self.page(a, j), 0, 1) for j in range(n)):
            return 0
        self.run_to(a, today - 1)
        for j in range(n):
            q, z = self.page(a, j), self.stmt(a, j)
            asked, wish = self.g(q, 0, 1), self.g(q, 4, 4)
            if self.g(z, 32, 4) >= today:
                continue
            if asked & 2:
                new = self.g(q, 20, 4) == 0
                self.s(q, 20, 4, self.g(q, 20, 4) or today)
                if wish and j + 1 < n and self.g(q, 24, 4) == 0:
                    new = True
                    self.s(q, 8, 4, wish - self.story(a, (j, wish))[3])
                    self.s(q, 24, 4, today)
                if new:
                    above = self.g(led, 0, 8, True) - self.story(a)[4]
                    self.add(q, 12, 4, above - (self.g(q, 8, 4) if self.g(q, 24, 4) == today else 0))
                    self.add(led, 0, 8, -above)
                    total += above
            charged = self.g(self.stmt(a, j + 1), 42, 2) if j + 1 < n else self.g(led, 58, 2)
            if asked & 1 and charged and self.g(q, 16, 4) == 0:
                x = self.story(a)[2][j + 1]
                self.s(q, 2, 2, x)
                self.s(q, 16, 4, today)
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
        keep = {self.stmt(a, c): self.slot(self.stmt(a, c)) for c in range(n)}
        balances, minimums, holds = self.story(a)[:3]
        for c in range(n):
            self.s(self.stmt(a, c), 42, 2, holds[c])
        self.s(z, 16, 8, balances[-1])
        self.s(z, 44, 4, minimums[-1])
        self.s(self.page(a, n - 1), 32, 8, self.g(led, 48, 8, True))
        super().due_test(a, d)
        for h, b in keep.items():
            self.t[64 * h:64 * h + 64] = b

    def cycle_close(self, a, d, cut):
        c = self.g(self.ledger(a), 24, 2)
        super().cycle_close(a, d, cut)
        if self.R != NEW:
            return
        if self.g(self.ledger(a), 24, 2) > c:
            z, q = self.stmt(a, c), self.page(a, c)
            if self.g(z, 42, 2):                            # as it is told now, before the next due day
                gone = self.g(self.page(a, c - 1), 16, 4)
                fee, i = 0 if gone else self.story(a)[2][c], self.g(z, 56, 8, True) * self.g(self.auth(a), 6, 2) // YEAR
                b = self.g(z, 16, 8, True)
                self.s(z, 44, 4, max(0, min(b, MAX, max(2_500, b // 100 + fee + i))))
            kind, months, cost, pay = estimate(self.g(z, 16, 8, True), self.g(z, 44, 4), self.g(self.auth(a), 6, 2))
            self.t[64 * q + 28:64 * q + 32] = struct.pack('<BxH', kind, months)
            self.t[64 * q + 40:64 * q + 56] = struct.pack('<qq', cost, pay)
        self.settle_credits(a, d + 1)

    # -- the figures of the pages
    def pages_of(self, a):
        n, out = self.g(self.ledger(a), 24, 2), []
        minimums = self.story(a)[1]
        given = []
        for j in range(n):
            q = self.page(a, j)
            for day, word, off, size in (16, 'waived', 2, 2), (20, 'fees', 12, 4), (24, 'interest', 8, 4):
                if self.g(q, day, 4) and self.g(q, off, size):
                    given.append((self.g(q, day, 4), word, j, self.g(q, off, size)))
        begin, cut = 0, 0
        for c in range(n):
            z, q = self.stmt(a, c), self.page(a, c)
            closing, at = self.g(z, 24, 4), self.g(z, 28, 4)
            kind, months = self.g(q, 28, 1), self.g(q, 30, 2)
            time = in_words(months) if months else None
            items, rest = [], self.g(z, 8, 8, True)
            for k in range(self.p.n):
                h = self.approval(a, k)
                second = self.g(h, 60, 4) + self.open_ns // NS
                if self.g(h, 56, 4) and self.g(h, 48, 1) != 1 and cut * 86_400 < second <= at * 86_400:
                    day = datetime.date(1970, 1, 1) + datetime.timedelta((second - 1) // 86_400)
                    items.append((k, self.g(h, 56, 4), day.isoformat(), self.g(h, 12, 4), self.g(h, 2, 2)))
                    rest -= self.g(h, 56, 4)
            days = self.g(0, 20, 4) + self.p.start_day
            due = self.g(z, 32, 4)
            tested = due < (self.g(self.stmt(a, c + 1), 24, 4) + 1 if c + 1 < n else days)
            out.append((time, (self.g(q, 40, 8) - min(36 * self.g(q, 48, 8), self.g(q, 40, 8))) if kind == 1 else None,
                        sorted(x for x in given if begin < x[0] <= closing), items, rest,
                        [j for j in range(c) if begin < self.g(self.page(a, j), 20, 4) <= closing],
                        tested and not self.g(q, 20, 4) and self.g(q, 32, 8, True) < minimums[c]))
            begin, cut = closing, at
        return out
