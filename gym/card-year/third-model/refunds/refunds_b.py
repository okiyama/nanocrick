"""Model B of rules version 9: version 7's model B (../approval-parts/parts_b.py) and another way to say version 9.

Intake: version 7 dead-letters kind 11; version 9 takes back that dead letter when the record is good. Settlement: refunds are
credited where the last approval of an account has been settled, before its payments, which changes nothing. Each purchase is
two pots, what it had posted before the running cycle and what it has posted in it; every refund that names it empties the
first pot, then the second. A statement that lost ground to refunds asks for less, and version 7's due test does the rest."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_b as parts
from parts_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401


@dataclass
class Params(parts.Params):
    rules_version: int = 9
    f: int = 4


class Card(parts.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=7 if v == 9 else 0 if v == 8 else v))
        self.p, self.R, self.rf, self.f = p, v, self.slots, p.f if v == 9 else 0
        if not 0 <= self.f < 65_536 or self.slots + p.a * self.f >= 2**32:
            raise Refused("F")
        self.slots += p.a * self.f
        if self.slots < 2**24:                              # a greater table is accepted and not laid out
            self.t += bytes(64 * p.a * self.f)

    def push(self, rec):
        k = len(self.dlq)
        super().push(rec)
        if self.R < 9 or len(self.dlq) == k or rec[20:22] != b"\x0b\0" or self.dlq[k][45:48] != b"\0\x0b\0":
            return
        _, ts, h, _, _, _, val, sec = struct.unpack_from("<QQIHBBqQ", rec)
        acct, app, merchant = struct.unpack_from("<III", rec, 64)
        if not (rec[44] & 1 and self.open_ns <= ts < self.end_ns and 0 < val < 10**8 and not sec and not any(rec[80:])):
            return
        a, n = divmod(h - self.rf, self.f or 1)
        if h < self.rf or h >= self.slots or acct != a + 1 or app and app not in range(self.approval(a, 0), self.approval(a + 1, 0)):
            return
        self.dlq.pop()
        if self.g(h, 0, 1) == 0:
            struct.pack_into("<IIIII", self.t, 64 * h, 1, app, val, (ts - self.open_ns) // NS, merchant)

    def rows(self, a):
        """(slot, approval, amount, state, marks, cycle, new part) of every refund the account has received."""
        out = []
        for h in range(self.rf + a * self.f, self.rf + (a + 1) * self.f):
            legs, app, x = struct.unpack_from("<III", self.t, 64 * h)
            state, marks, cycle, _, _, new = struct.unpack_from("<BBBBII", self.t, 64 * h + 48)
            if legs:
                out.append((h, app, x, state, marks, cycle, new))
        return out

    def settle(self, a, h, now, closes_day):
        if self.R < 9:
            return super().settle(a, h, now, closes_day)
        led = self.ledger(a)
        c, before, was = self.g(led, 24, 2), self.g(h, 56, 4), self.g(h, 51, 1)
        super().settle(a, h, now, closes_day)               # writes byte 51 as version 7 does, with 0
        d = self.g(h, 56, 4) - before
        if d and was != c:
            self.s(h, 32, 4, 0)
        self.add(h, 32, 4, d)
        self.s(h, 51, 1, c if d else was)
        if h == self.approval(a, self.p.n - 1):
            self.credit(a, led, c)

    def credit(self, a, led, c):
        S = self.g(0, 8, 8)
        late = c and self.g(self.stmt(a, c - 1), 32, 4) < self.p.start_day + self.g(0, 20, 4)
        rows = self.rows(a)
        done = [r for r in rows if r[3]]
        for h, app, x, state, *_ in rows:
            if state:
                continue
            new, marks = 0, 4 if late else 0
            if app:
                same = [r for r in done if r[1] == app]
                now_new = sum(r[6] for r in same if r[5] == c)
                all_posted = self.g(app, 56, 4)
                second = self.g(app, 32, 4) if self.g(app, 51, 1) == c else 0
                first = all_posted - second - (sum(r[2] for r in same) - now_new)
                rest = x - max(0, min(x, first))            # what the first pot does not take
                new = min(rest, second - now_new)
                if sum(r[2] for r in same) + x > all_posted:
                    marks |= 1 if all_posted else 2
            self.add(led, 0, 8, -x)
            struct.pack_into("<BBBBII", self.t, 64 * h + 48, 1, marks, c, 0, (S - 1) // DAY_NS, new)
            done.append((h, app, x, 1, marks, c, new))

    def left_after_refunds(self, a, app):
        left = self.g(app, 56, 4)
        for r in self.rows(a):
            left -= min(left, r[2]) if r[1] == app and r[3] else 0
        return left

    def due_test(self, a, d):
        v = self.g(self.ledger(a), 24, 2)
        if self.R < 9 or not 1 <= v <= self.C:
            return super().due_test(a, d)
        z = self.stmt(a, v - 1)
        printed = self.g(z, 44, 4)
        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] == v)
        self.s(z, 44, 4, max(0, min(printed, left)))
        super().due_test(a, d)
        self.s(z, 44, 4, printed)
