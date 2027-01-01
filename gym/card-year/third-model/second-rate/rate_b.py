"""Model B of the rules version with a second rate: version 8's model B (../interest/interest_b.py) and another way to say an offer.

Intake: one unpacking of the whole record. Settlement: the older version works on the whole balance and knows nothing of an offer.
At the first event after the payments of a step the offer balance is worked out at once: the cents of the last statement stand in a
row in the order in which money reaches them, the payments of the cycle are laid along that row, and what goes beyond it, with a
credit from before, along the row of the debits that no statement has. Interest is days times balance between two events, the offer
part of a day's balance being cut out of the whole."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_b as eight
from interest_b import DAY_NS, NS, YEAR, Refused, crc_of, envelope  # noqa: F401
from model_b import MAX, date, dom
from rate_a import RV

RUNNING, ENDED, NOT_OPEN, AT_NO_LOWER_RATE = 1, 2, 3, 4
TERMS = struct.Struct('<BBHIBB')                            # bytes 0 to 9 of an OFFER slot


@dataclass
class Params(eight.Params):
    rules_version: int = RV
    offers: int = 1


def months(d, day, n):
    """The day `day` of the month of d or of the next one, whichever is not before d; then n months later."""
    y, mo = date(d).year, date(d).month - 1 + n + (dom(d) > day)
    return (date(d).replace(year=y + mo // 12, month=mo % 12 + 1, day=day) - date(0)).days


def lay(row, supply):
    """Lays the supply along a row of (whose, cents); what is left of each owner's cents, and of the supply."""
    left = {'S': 0, 'O': 0}
    for whose, cents in row:
        x = min(cents, supply)
        supply -= x
        left[whose] += cents - x
    return left, supply


class Card(eight.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=8 if v == RV else 0 if 8 < v < RV or v > RV else v))
        self.p, self.R = p, v
        if v == RV and p.offers not in (0, 1):
            raise Refused('offers')
        self.on = p.offers if v == RV else 0
        self.o0 = self.slots
        self.z0 = self.o0 + p.a
        self.slots += self.on * p.a * (1 + self.C)
        if self.slots > 2**32 - 1:
            raise Refused('slots')
        self.t.extend(bytes(64 * self.slots - len(self.t)))
        self.side, self.new, self.done = 0, {}, set()

    def push(self, rec):
        k = len(self.dlq)
        super().push(rec)
        if self.on and len(self.dlq) > k and rec[20:22] == b'\x10\0' and self.dlq[k][45:48] == b'\0\x0b\0':
            _, ts, h, _, _, _, least, second = struct.unpack_from('<QQIHBBqQ', rec)
            acc, kind, window, rate, further = struct.unpack_from('<IBBHB', rec, 64)
            if (rec[44] & 1 and self.open_ns <= ts < self.end_ns and second == 0 and 0 < least <= MAX and 0 < acc <= self.p.a
                    and h == self.o0 + acc - 1 and (kind == 1 and rate <= 10_000 or kind == 2 and rate == 0)
                    and window in range(1, 13) and further in range(6, 37) and rec[73:] == bytes(55)):
                self.dlq.pop()
                if not self.g(h, 0, 1):
                    TERMS.pack_into(self.t, 64 * h, 1, kind, rate, least, window, further)

    # -- the offer of an account
    def state(self, a):
        return self.g(self.o0 + a, 10, 1)

    def ostmt(self, a, c):
        return self.z0 + a * self.C + c

    def row(self, a, first):
        """The cents of the last statement in the order in which payments reach them, and the order of the new debits."""
        v, o = self.g(self.ledger(a), 24, 2), self.o0 + a
        turn = self.state(a) == RUNNING and self.g(o, 1, 1) == 2 and self.g(o, 16, 2) <= months(first, self.g(self.auth(a), 1, 1), 1)
        order = 'OS' if turn else 'SO'
        if not 1 <= v <= self.C:
            return [], order
        z = self.stmt(a, v - 1)
        part = {'O': self.g(self.ostmt(a, v - 1), 0, 8)}
        part['S'] = max(0, self.g(z, 16, 8, True) - part['O'])
        least = self.g(z, 44, 4)
        lead = min(least, part['O'])
        row = [('O', lead), ('S', least - lead)]
        part['O'] -= lead
        part['S'] -= least - lead
        return row + [(w, part[w]) for w in order], order

    # -- settlement
    def tick(self, S):
        self.new, self.done = {}, set()
        was = self.g(0, 8, 8)
        if self.on:
            self.before = [(self.g(self.ledger(a), 0, 8, True), self.g(self.o0 + a, 40, 8), self.g(self.ledger(a), 48, 8)) for a in range(self.p.a)]
            self.first = (was or self.start_ns) // DAY_NS
        super().tick(S)
        if self.on and self.g(0, 8, 8) != was:
            for a in range(self.p.a):
                self.divide(a)

    def settle(self, a, h, now, closes_day):
        self.side = 0
        if self.on and self.state(a) == RUNNING:
            legs, asked, at, claimed, by = self.g(h, 0, 1), self.g(h, 4, 4), self.g(h, 8, 4), self.g(h, 16, 4), self.g(h, 20, 4)
            if self.g(h, 56, 4):
                self.side = self.g(h, 50, 1) >> 4
            elif claimed:
                x, s = (asked, at) if legs & 1 and self.g(h, 49, 1) == 1 else (claimed, by)
                o = self.o0 + a
                self.side = int(x >= self.g(o, 4, 4) and self.g(o, 12, 2) <= self.p.start_day - 1 + s // 86_400 <= self.g(o, 14, 2))
                if self.side:
                    self.s(h, 50, 1, self.g(h, 50, 1) | 16)
        super().settle(a, h, now, closes_day)

    def post_amount(self, led, d):
        super().post_amount(led, d)
        if self.side:
            self.new[led] = self.new.get(led, 0) + d

    def divide(self, a):
        """The offer balance after the approvals and the payments of the step, and the taking in of an offer."""
        if not self.on or a in self.done:
            return
        self.done.add(a)
        led, o = self.ledger(a), self.o0 + a
        whole, offer, had = self.before[a]
        paid = self.g(led, 48, 8) - had
        mine = self.new.get(led, 0)
        others = self.fresh.get(led, 0) - mine
        if self.state(a) == RUNNING:
            self.add(o, 48, 8, mine)
            row, order = self.row(a, self.first)
            then, _ = lay(row, had)
            now, _ = lay(row, had + paid)
            over = paid - sum(then.values()) + sum(now.values()) + max(0, offer - whole)
            open_ = {'O': offer - then['O'] + mine, 'S': max(0, whole - offer) - then['S'] + others}
            rest, _ = lay([(w, open_[w]) for w in order], over)
            self.s(o, 40, 8, now['O'] + rest['O'])
        elif self.g(o, 0, 1) and not self.state(a):
            au, w = self.auth(a), (self.S - 1) // DAY_NS
            if not self.g(au, 0, 1):
                self.s(o, 10, 1, NOT_OPEN)
            elif self.g(au, 6, 2) <= self.g(o, 2, 2):
                self.s(o, 10, 1, AT_NO_LOWER_RATE)
            else:
                day, n, f = self.g(au, 1, 1), self.g(o, 8, 1), self.g(o, 9, 1)
                self.s(o, 10, 1, RUNNING)
                self.s(o, 12, 6, months(w, day, 0) + 1 | months(w, day, n) << 16 | months(w, day, n + f) << 32)

    def run_to(self, a, d):
        if not self.on or self.state(a) != RUNNING:
            return super().run_to(a, d)
        n, led, o = d + 1 - self.since[a], self.ledger(a), self.o0 + a
        self.since[a] = d + 1
        if n < 1:
            return
        ends_here = self.S == (d + 1) * DAY_NS
        fresh, mine = self.fresh.get(led, 0), self.new.get(led, 0)
        whole, offer = self.g(led, 0, 8, True), self.g(o, 40, 8)
        for days, late, late_mine in (n - ends_here, fresh, mine), (int(ends_here), 0, 0):
            all_ = max(0, whole - late)
            its = min(all_, max(0, offer - late_mine))
            bought = self.g(led, 16, 8) - self.g(o, 48, 8) - late + late_mine
            self.add(led, 40, 8, days * (all_ - its if self.g(led, 57, 1) else max(0, bought)))
            if self.g(o, 1, 1) == 2:
                self.add(o, 56, 8, days * its)
            else:
                self.add(o, 24, 8, days * (its if self.g(o, 11, 1) else max(0, self.g(o, 48, 8) - late_mine)))

    def due_test(self, a, d):
        if not self.on:
            return super().due_test(a, d)
        self.divide(a)
        led, o, v = self.ledger(a), self.o0 + a, self.g(self.ledger(a), 24, 2)
        z = self.stmt(a, v - 1)
        if not 1 <= v <= self.C or self.g(z, 32, 4) != d:
            return
        self.run_to(a, d)
        left, _ = lay(self.row(a, d)[0], self.g(led, 48, 8))
        eight.parts.Card.due_test(self, a, d)
        for unpaid, h, mark, total in (left['S'], led, 57, 40), (left['O'], o, 11, 24):
            if unpaid and (h == led or self.state(a) == RUNNING and self.g(o, 1, 1) == 1):
                if self.g(h, mark, 1) % 2 == 0:
                    self.add(h, total, 8, unpaid * (d + 1 - self.g(z, 28, 4)))
                self.s(h, mark, 1, self.g(h, mark, 1) | 2)

    def cost(self, h, total, mark, rate):
        q = self.g(h, total, 8) * (self.g(h, mark, 1) > 0)
        years, rest = divmod(q, YEAR)
        return q, years * rate + rest * rate // YEAR

    def cycle_close(self, a, d, cut):
        if not self.on:
            return super().cycle_close(a, d, cut)
        self.divide(a)
        au, led, o = self.auth(a), self.ledger(a), self.o0 + a
        c = self.g(led, 24, 2)
        if self.g(au, 0, 1) != 1 or self.g(au, 1, 1) != dom(d) or c >= self.C:
            return
        self.run_to(a, d)
        rate, marks = self.g(au, 6, 2), self.g(led, 57, 1)
        q, i = self.cost(led, 40, 57, rate)
        self.add(led, 0, 8, i)
        if self.state(a) == RUNNING:
            q2, own = self.cost(o, 24, 11, self.g(o, 2, 2))
            whole, offer = self.g(led, 0, 8, True), self.g(o, 40, 8)
            offer = max(0, min(offer + own, whole + own))    # a credit takes it off
            whole += own
            i += own
            left, saved = offer, self.g(o, 56, 8)
            if d == self.g(o, 16, 2):
                offer = 0
                if left and saved:
                    due = saved // YEAR * rate + saved % YEAR * rate // YEAR
                    whole += due
                    i += due
            self.s(led, 0, 8, whole)
            if d + 1 >= self.g(o, 12, 2):
                had = self.g(self.ostmt(a, c - 1), 0, 8) if c else 0
                bought = self.g(o, 48, 8)
                struct.pack_into('<qqqqqBB', self.t, 64 * self.ostmt(a, c), offer, bought, had + bought + own - left, q2, saved, 1, self.g(o, 11, 1) >> 1)
            struct.pack_into('<qqq', self.t, 64 * o + 40, offer, 0, saved)
            self.s(o, 24, 8, 0)
            self.s(o, 11, 1, self.g(o, 11, 1) >> 1)
            if d == self.g(o, 16, 2):
                self.s(o, 10, 2, ENDED)
                self.s(o, 56, 8, 0)
                self.new[led] = 0
        eight.parts.Card.cycle_close(self, a, d, cut)
        z = self.stmt(a, c)
        self.s(z, 56, 8, q)
        self.add(z, 41, 1, marks // 2 * 2)
        b = self.g(z, 16, 8, True)
        if b > 0:
            self.s(z, 44, 4, min(MAX, b, max(2_500, i + self.g(z, 42, 2) + b // 100)))
        self.s(led, 40, 8, 0)
        self.s(led, 57, 1, marks // 2)

    # -- a statement shown as text
    def texts(self, a):
        if not self.on:
            return super().texts(a)
        out, year, total, rate, o = [], None, 0, self.g(self.auth(a), 6, 2), self.o0 + a
        kind, low, end = self.g(o, 1, 1), self.g(o, 2, 2), self.g(o, 16, 2)
        for c in range(min(self.C, self.g(self.ledger(a), 24, 2))):
            z, y = self.stmt(a, c), self.ostmt(a, c)
            day, due = self.g(z, 24, 4), date(self.g(z, 32, 4)).isoformat()
            q, b, marks = self.g(z, 56, 8), self.g(z, 16, 8, True), self.g(z, 41, 1)
            offer, bought, paid, q2, saved, there, mark = struct.unpack_from('<qqqqqBB', self.t, 64 * y)
            i, own, whole = q * rate // YEAR, q2 * low // YEAR, saved * rate // YEAR
            had = self.g(self.ostmt(a, c - 1), 0, 8) if c else 0
            due_now = whole if there and day == end and had + bought + own > paid else 0
            if date(day).year != year:
                year, total = date(day).year, 0
            total += i + own + due_now
            said = need = None
            ahead = there and kind == 2 and day < end <= months(day + 1, self.g(self.auth(a), 1, 1), 1)
            if rate and b > offer:
                said = 'none' if marks & 2 else due
                if said == due:
                    need = b if ahead else b - offer + min(offer, self.g(z, 44, 4))
            line = f'{rate / 100:.2f}%', q, i, total, said
            if there and kind == 1:
                line += (need, 'promotional', f'{low / 100:.2f}%', offer, bought, paid, q2, own, due if offer and low and not mark else None, date(end).isoformat())
            elif there:
                line += (need, 'deferred', None, offer, bought, paid, whole if day < end else 0, due_now, bool(ahead and offer), date(end).isoformat())
            out.append(line)
        return out
