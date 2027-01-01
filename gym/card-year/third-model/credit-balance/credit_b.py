"""Model B of rules version 14: version 9's model B (../refunds/refunds_b.py) and another way to say version 14.

Intake: version 9 dead-letters the kinds 14 and 15; version 14 takes back that dead letter when the record is good. A payout is
not an amount that is worked out and added, but a floor under the balance: the balance rises to the lower of 0 and what the
limit leaves beside the holds, and the difference is what was paid. A run of statements in credit is counted backwards from the
close. A purchase is seen without the refunds that were taken back; the due test of version 9 sees them still."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_b as nine
from refunds_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401


@dataclass
class Params(nine.Params):
    rules_version: int = 14
    payout_days: int = 5
    payout_cycles: int = 6


class Card(nine.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=9 if v in (13, 14) else 0 if v in (6, 8) or v > 9 else v))
        self.p, self.R, self.py, self.y = p, v, self.slots, 0
        if v < 14:
            return
        if p.payout_days not in range(7) or p.payout_cycles == 1 or not 0 <= p.payout_cycles < 256:
            raise Refused("payout")
        self.first_aged = 1 + (p.days + p.payout_days) // (p.payout_days + 1)
        self.y = self.first_aged + (0 if p.payout_cycles == 0 else 1 + (self.C - 1) // p.payout_cycles)
        self.slots += p.a * self.y
        if self.slots >= 2**32:
            raise Refused("slots")
        if self.slots < 2**24:
            self.t += bytes(64 * p.a * self.y)

    def place(self, a, i):
        return self.py + a * self.y + i

    def push(self, rec):
        if self.R < 14:
            return super().push(rec)
        k = len(self.dlq)
        kind = int.from_bytes(rec[20:22], "little")
        if kind == 11 and rec[22] == 1 and self.py <= int.from_bytes(rec[16:20], "little") < self.slots:
            twin = bytearray(rec)                           # no slot of a refund: judged as a refund for slot 0
            twin[16:20] = bytes(4)
            struct.pack_into("<I", twin, 40, crc_of(twin))
            if not rec[44] & 1 or crc_of(rec) == int.from_bytes(rec[40:44], "little"):
                super().push(bytes(twin))
                self.dlq[k] = bytes(rec[:45]) + self.dlq[k][45:48] + bytes(rec[48:])
                return
        first = 0
        h = int.from_bytes(rec[16:20], "little")
        if kind == 11 and rec[22] == 1 and self.rf <= h < self.py and self.g(h, 0, 1) != 1:     # a take-back came first
            first = self.g(h, 0, 4)
            self.s(h, 0, 4, first & 1)
        super().push(rec)
        if first:
            self.s(h, 0, 4, self.g(h, 0, 4) | first)
        if kind not in (14, 15) or len(self.dlq) == k or self.dlq[k][45:48] != b"\0\x0b\0":
            return
        _, ts, h, _, _, _, val, sec = struct.unpack_from("<QQIHBBqQ", rec)
        acct, reason = struct.unpack_from("<IB", rec, 64)
        if not (rec[44] & 1 and self.open_ns <= ts < self.end_ns and not sec and not any(rec[69:])):
            return
        when = (ts - self.open_ns) // NS
        if kind == 14:
            if val == 1 and not reason and 1 <= acct <= self.p.a and h == self.place(acct - 1, 0):
                self.dlq.pop()
                if self.g(h, 0, 1) == 0:
                    self.s(h, 0, 8, 1 + (when << 32))
        elif 0 < val < 10**8 and 1 <= acct <= self.p.a and self.rf + (acct - 1) * self.f <= h < self.rf + acct * self.f:
            self.dlq.pop()
            legs = self.g(h, 0, 1)
            if legs < 2:
                self.s(h, 0, 2, legs + 2 + (reason << 8))
                self.s(h, 20, 8, when + (val << 32))

    # ---- settlement: requests, refunds and take-backs of an account, after its last approval
    def credit(self, a, led, c):
        if self.R < 14:
            return super().credit(a, led, c)
        today = (self.g(0, 8, 8) - 1) // DAY_NS
        q = self.place(a, 0)
        if self.g(q, 0, 1) and not self.g(q, 48, 1):
            self.s(q, 48, 1, 1)
            self.s(q, 52, 4, today)
        window = self.g(led, 32, 6) & (1 << 43) - 1         # payments that this step credits after this
        late = c and self.g(self.stmt(a, c - 1), 32, 4) < self.p.start_day + self.g(0, 20, 4)
        mine = range(self.rf + a * self.f, self.rf + (a + 1) * self.f)
        for h in mine:
            if self.g(h, 0, 1) & 1 and not self.g(h, 48, 1):
                self.credit_one(h, led, c, today, late, mine)
        for h in mine:
            if self.g(h, 0, 1) & 2 and self.g(h, 48, 1) != 2:
                x, whole = self.g(h, 8, 4), self.g(h, 24, 4)
                floor = self.g(led, 0, 8, True) - window + self.g(led, 8, 8) + x
                fine = (self.g(h, 48, 1) == 1 and x == whole and self.g(h, 1, 1) in (1, 2, 3) and today - self.g(h, 52, 4) < 2
                        and self.g(h, 49, 1) < 16 and floor <= self.g(self.auth(a), 24, 4))
                if fine:
                    self.add(led, 0, 8, x)
                    self.s(h, 48, 1, 2)
                    self.s(h, 51, 1, c)
                    self.s(h, 60, 4, today)
                else:
                    self.s(h, 49, 1, self.g(h, 49, 1) | 8)
                    self.s(h, 0, 1, self.g(h, 0, 1) - 2)

    def credit_one(self, h, led, c, today, late, mine):
        app, x, new, marks = self.g(h, 4, 4), self.g(h, 8, 4), 0, self.g(h, 49, 1) | (4 if late else 0)
        if app:
            old_pot = self.g(app, 56, 4)
            all_posted, new_pot = old_pot, self.g(app, 32, 4) if self.g(app, 51, 1) == c else 0
            old_pot -= new_pot
            given = 0
            for o in mine:                                  # what other refunds took out of the two pots and still keep
                if self.g(o, 48, 1) == 1 and self.g(o, 4, 4) == app:
                    y, n = self.g(o, 8, 4), self.g(o, 56, 4) if self.g(o, 50, 1) == c else 0
                    new_pot, old_pot, given = new_pot - n, old_pot - (y - n), given + y
            new = min(max(0, x - max(0, old_pot)), new_pot)
            if given + x > all_posted:
                marks |= 1 if all_posted else 2
        self.add(led, 0, 8, -x)
        self.s(h, 48, 3, 1 + (marks << 8) + (c << 16))
        self.s(h, 52, 8, today + (new << 32))

    def lift(self, a, d, place, whole):
        """Raises a balance below 0 as far as the limit allows; only all the way when `whole`. False when its place is taken."""
        led = self.ledger(a)
        b, top = self.g(led, 0, 8, True), min(0, self.g(self.auth(a), 24, 4) - self.g(led, 8, 8))
        if top <= b or whole and top < 0:
            return True
        h = self.place(a, place)
        if self.g(h, 48, 1):
            return False
        self.s(h, 48, 8, 1 + ((1 if top < 0 else 0) << 8) + (self.g(led, 24, 2) << 16) + (d << 32))
        self.s(h, 56, 8, top - b)
        self.s(led, 0, 8, top)
        for r in range(self.rf + a * self.f, self.rf + (a + 1) * self.f):
            if self.g(r, 48, 1) == 1:
                self.s(r, 49, 1, self.g(r, 49, 1) | 16)
        return True

    def due_test(self, a, d):
        super().due_test(a, d)
        if self.R < 14:
            return
        q = self.place(a, 0)
        if self.g(q, 48, 1) and d - self.g(q, 52, 4) >= self.p.payout_days:
            if self.g(self.auth(a), 0, 1) and not self.lift(a, d, 1 + (d - self.p.start_day) // (self.p.payout_days + 1), False):
                return
            ended = self.g(q, 56, 4)
            self.t[64 * q:64 * q + 64] = bytes(56) + struct.pack("<I", ended + 1) + bytes(4)

    def cycle_close(self, a, d, cut):
        k, c, h = self.p.payout_cycles if self.R >= 14 else 0, self.g(self.ledger(a), 24, 2), self.auth(a)
        if k and c < self.C and self.g(h, 0, 1) and self.g(h, 1, 1) == nine.parts.limit.life.dom(d):
            run = 0
            while run < c and self.g(self.stmt(a, c - 1 - run), 16, 8, True) < 0:
                run += 1
            if run + 1 >= k:
                self.lift(a, d, self.first_aged + c // k, True)
        super().cycle_close(a, d, cut)
