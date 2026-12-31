"""Model B of rules version 8: version 7's model B (../approval-parts/parts_b.py) and another way to say interest.

Intake: an opening with a rate is judged as the version 7 opening without it; the rate is written when the slot was empty.
Settlement: nothing is added day by day. Between two events of an account (a due day, a close, the end of the step) its balance
stands still, so the days since the last event are added at once, as days times balance; the one day on which the purchases of
the step are owed already, the day that ends with the step, is added by itself. The division is done in two terms, without a
product above 64 bits."""
import datetime
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_b as parts
from parts_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401
from model_b import MAX, dom

YEAR = 3_650_000


@dataclass
class Params(parts.Params):
    rules_version: int = 8


class Card(parts.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=7 if v == 8 else v))
        self.p, self.R, self.since, self.fresh, self.S = p, v, {}, {}, 0

    def push(self, rec):
        if self.R < 8 or self.ended or rec[22] != 1 or rec[20:22] != b'\1\0' or rec[44] & 1 and crc_of(rec) != int.from_bytes(rec[40:44], 'little'):
            return super().push(rec)
        h, rate = struct.unpack_from('<I', rec, 16)[0], struct.unpack_from('<H', rec, 66)[0]
        twin = bytearray(rec)
        if rate <= 10_000:
            twin[66:68] = b'\0\0'
        struct.pack_into('<I', twin, 40, crc_of(twin))
        k, was = len(self.dlq), h < self.slots and self.g(h, 0, 1)
        super().push(bytes(twin))
        if len(self.dlq) > k:                               # dead letters carry the bytes that arrived
            self.dlq[k] = bytes(rec[:45]) + self.dlq[k][45:48] + bytes(rec[48:])
        elif not was:
            self.s(h, 6, 2, rate)

    # -- settlement
    def tick(self, S):
        last = self.g(0, 8, 8)
        first = (last or self.start_ns) // DAY_NS
        self.S, self.fresh, self.since = S, {}, dict.fromkeys(range(self.p.a), first)
        super().tick(S)
        if self.R >= 8 and self.g(0, 8, 8) != last:
            for a in range(self.p.a):
                self.run_to(a, S // DAY_NS - 1)

    def post_amount(self, led, d):
        self.fresh[led] = self.fresh.get(led, 0) + d
        super().post_amount(led, d)

    def run_to(self, a, d):
        """Adds the days since the account's last event up to and including d."""
        n, led = d + 1 - self.since[a], self.ledger(a)
        self.since[a] = d + 1
        if n < 1 or not self.g(self.auth(a), 0, 1):
            return
        owed = self.g(led, 0, 8, True) if self.g(led, 57, 1) else self.g(led, 16, 8, True)
        before, after = max(0, owed - self.fresh.get(led, 0)), max(0, owed)
        ends_here = self.S == (d + 1) * DAY_NS
        self.add(led, 40, 8, before * (n - ends_here) + after * ends_here)

    def due_test(self, a, d):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        z = self.stmt(a, v - 1)
        if self.R < 8 or not 1 <= v <= self.C or self.g(z, 32, 4) != d:
            return super().due_test(a, d)
        self.run_to(a, d)
        super().due_test(a, d)
        unpaid = self.g(z, 16, 8, True) - self.g(led, 48, 8, True)
        if unpaid > 0:
            marks = self.g(led, 57, 1)
            if marks % 2 == 0:
                self.add(led, 40, 8, unpaid * (d + 1 - self.g(z, 28, 4)))
            self.s(led, 57, 1, marks | 2)

    def cycle_close(self, a, d, cut):
        au, led = self.auth(a), self.ledger(a)
        c = self.g(led, 24, 2)
        if self.R < 8 or self.g(au, 0, 1) != 1 or self.g(au, 1, 1) != dom(d) or c >= self.C:
            return super().cycle_close(a, d, cut)
        self.run_to(a, d)
        marks, rate = self.g(led, 57, 1), self.g(au, 6, 2)
        q = self.g(led, 40, 8, True) * (marks > 0)
        years, rest = divmod(q, YEAR)
        i = years * rate + rest * rate // YEAR
        self.add(led, 0, 8, i)
        super().cycle_close(a, d, cut)
        z = self.stmt(a, c)
        self.s(z, 56, 8, q)
        self.add(z, 41, 1, marks // 2 * 2)
        b, least = self.g(z, 16, 8, True), 2_500
        if b > 0:
            self.s(z, 44, 4, min(MAX, b, max(least, i + self.g(z, 42, 2) + b // 100)))
        self.s(led, 40, 8, 0)
        self.s(led, 57, 1, marks // 2)

    # -- a statement shown as text
    def texts(self, a):
        """For each cut statement: rate, sum of the daily balances, interest, interest of the year to date, date or words."""
        out, year, total, rate = [], None, 0, self.g(self.auth(a), 6, 2)
        for c in range(min(self.C, self.g(self.ledger(a), 24, 2))):
            z = self.stmt(a, c)
            closing, due = (datetime.date(1970, 1, 1) + datetime.timedelta(self.g(z, o, 4)) for o in (24, 32))
            q = self.g(z, 56, 8, True)
            i = q * rate // YEAR
            if closing.year != year:
                year, total = closing.year, 0
            total += i
            said = None
            if rate and self.g(z, 16, 8, True) > 0:
                said = 'none' if self.g(z, 41, 1) & 2 else due.isoformat()
            out.append((f'{rate / 100:.2f}%', q, i, total, said))
        return out
