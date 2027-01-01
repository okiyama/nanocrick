"""Model B of rules version 17: version 6's model B (../stand-in/standin_b.py) asked about one day at a time.

Version 6 is never told of a block. Before a decision byte 38 is cut down to the count and version 6 is given the limits of the
block's day as its own; what it answers is read off its count. At a step version 6 sees counters that are put away before and
brought back after, moved on or ended. A late yes is shown to it as an approval of the issuer. The block is one number: day plus
4 when an answer came in time, at bit 5 of byte 38; the comparison takes the network's figures and strikes off what is known."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_b as standin
from standin_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

V, BOTH, MARK = 17, 12, 32


@dataclass
class Params(standin.Params):
    rules_version: int = V
    standin_day2_sum: int = 75_000
    standin_day3_sum: int = 75_000
    standin_day4_sum: int = 75_000
    standin_day2_count: int = 8
    standin_day3_count: int = 8
    standin_day4_count: int = 8


class Card(standin.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=6 if v == V else 0 if v > 6 else v))
        self.true, self.late = p, False
        self.sums = p.standin_day_sum, p.standin_day2_sum, p.standin_day3_sum, p.standin_day4_sum
        self.numbers = p.standin_day_count, p.standin_day2_count, p.standin_day3_count, p.standin_day4_count
        self.v17 = v == V
        if self.v17 and (list(self.sums) != sorted(self.sums) or list(self.numbers) != sorted(self.numbers)
                         or not 0 <= self.sums[0] <= self.sums[3] < 10**8 or not 0 <= self.numbers[0] <= self.numbers[3] < 32):
            raise Refused("block")

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        self.late, self.wrote = self.v17 and cat == V, struct.unpack_from("<H", rec, 78)[0]
        return super().app_ok(rec, ts, dom_id, 2 if self.late else cat, val or int(self.late), sec, flags)

    def clearing(self, h, ts, val):
        if self.late:                                       # checked as a leg of its request, and no leg of it
            return self.answer(h, val)
        if self.v17 and self.advice and self.g(h, 0, 1) & 1 and self.g(h, 4, 4) != val:
            return
        super().clearing(h, ts, val)

    def answer(self, h, val):
        a, n = divmod(h - self.ap0, self.p.n)
        w = self.auth(a)
        place = n - self.g(w, 2, 2)
        if place not in range(16) or self.g(w, 16, 8) // 16**place % 16 != 6 or self.wrote != 1 + a % self.p.issuers:
            return
        word = self.g(w, 40, 6)
        full = 0 < word % 65_536 == word // 65_536 % 65_536
        if self.g(w, 0, 1) and not full and val + self.g(w, 28, 4) <= self.g(w, 8, 8, True):
            self.add(w, 16, 8, 6 * 16**place)
            self.add(w, 28, 4, val)

    def decide(self, rec, a, n, x, issuer):
        if not self.v17:
            return super().decide(rec, a, n, x, issuer)
        h = self.auth(a)
        block, count = divmod(self.g(h, 38, 1), 32)
        day = (block or 1) - (4 if block > 4 else 0)
        new = n >= self.g(h, 36, 2)
        self.s(h, 38, 1, count)
        self.p = replace(self.true, standin_day_sum=self.sums[day - 1], standin_day_count=self.numbers[day - 1], rules_version=6)
        super().decide(rec, a, n, x, issuer)
        self.p = self.true
        if self.g(h, 38, 1) > count:
            block = block or 1
        elif new and block in (1, 2, 3) and issuer == 1 + a % self.p.issuers and struct.unpack_from("<I", rec, 80)[0] <= self.p.standin_timer_ms:
            block += 4
        self.add(h, 38, 1, 32 * block)

    def window_close(self, a):
        if not self.v17:
            return super().window_close(a)
        h, led = self.auth(a), self.ledger(a)
        base, log = self.g(h, 2, 2), self.g(h, 16, 8)
        if self.g(h, 38, 1) > 31 and not self.g(led, 28, 2):
            self.s(led, 28, 2, base + 1)
        both = [i for i in range(16) if log >> 4 * i & 15 == BOTH]
        self.s(h, 16, 8, log - sum(11 << 4 * i for i in both))  # yes from both is a yes of the issuer's in its own books
        super().window_close(a)
        for i in both:
            if base + i < self.p.n:
                self.s(self.approval(a, base + i), 49, 1, BOTH)

    def settle(self, a, h, now, closes_day):
        code, mark = self.g(h, 49, 1), self.g(h, 50, 1) & MARK
        shown = self.v17 and code == BOTH
        if shown:
            self.s(h, 49, 1, 1)
        if mark:
            self.add(h, 50, 1, -MARK)
        super().settle(a, h, now, closes_day)
        if shown:
            self.s(h, 49, 1, code)
        if mark:
            self.add(h, 50, 1, MARK)

    def tick(self, S):
        if not self.v17:
            return super().tick(S)
        closed, away = self.g(0, 20, 4), [(self.g(self.auth(a), 32, 4), self.g(self.auth(a), 38, 1)) for a in range(self.p.a)]
        super().tick(S)
        k = self.g(0, 20, 4) - closed
        for a, (total, byte) in enumerate(away):
            block, count = divmod(byte, 32)
            if k and block and (block > 4 or block + k > 4):
                self.compare(a, total, count)
                total = byte = 0
            elif block:
                byte += 32 * k
            self.s(self.auth(a), 32, 4, total)
            self.s(self.auth(a), 38, 1, byte)

    def compare(self, a, total, count):
        led = self.ledger(a)
        for n in range(self.g(led, 28, 2) - 1, self.g(self.auth(a), 2, 2)):
            h = self.approval(a, n)
            code, told = self.g(h, 49, 1), self.g(h, 0, 1) & 4
            if code == 6 and not told:
                self.add(h, 50, 1, MARK)
            elif code in (6, BOTH):
                total, count = total - self.g(h, 4, 4), count - 1
        self.add(0, 32, 4, bool(total or count))
        self.s(led, 28, 2, 0)
