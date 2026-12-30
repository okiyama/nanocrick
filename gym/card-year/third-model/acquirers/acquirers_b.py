"""Model B of rules version 19: version 9's model B (../refunds/refunds_b.py) and another way to say version 19.

Intake: version 9 is given the record without its bank. What a wrong bank means is said in the words of version 9: a request goes
to an issuer that does not exist, a charge has a payload byte that is not read. Settlement: nothing is booked posting by posting.
When version 9's step is done, the sums over the table are taken again, and what a bank's sum grew by is what the step adds."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_b as refunds
from refunds_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401


@dataclass
class Params(refunds.Params):
    rules_version: int = 19
    q: int = 3


class Card(refunds.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=9 if v == 19 else 0 if v in (6, 8) or v > 9 else v))
        self.p, self.R, self.party, self.q = p, v, self.slots, p.q if v == 19 else 0
        if v == 19:
            more = p.issuers + p.q + 1
            if not 0 < p.q < 65_535 or self.slots + more >= 2**32:
                raise Refused("Q")
            self.slots += more
            if self.slots < 2**24:
                self.t += bytes(64 * more)

    def push(self, rec):
        kind, dom = struct.unpack_from("<H", rec, 20)[0], struct.unpack_from("<I", rec, 16)[0]
        if self.R < 19 or self.ended or rec[22] != 1 or kind not in (2, 3, 4, 8, 11) or rec[44] & 1 and crc_of(rec) != int.from_bytes(rec[40:44], "little"):
            return super().push(rec)
        merchant, bank = struct.unpack_from("<I", rec, 72)[0], struct.unpack_from("<H", rec, 100)[0]
        astray = bank != merchant % self.q + 1
        twin = bytearray(rec)
        twin[100:102] = b"\0\0"
        if kind == 2 and astray:
            struct.pack_into("<H", twin, 78, 0)
        if kind == 4 and astray or self.party <= dom < self.slots:
            twin[127] = 1
        struct.pack_into("<I", twin, 40, crc_of(twin))
        dead, sent = len(self.dlq), len(self.egress)
        fresh = kind == 11 and self.rf <= dom < self.party and self.g(dom, 0, 1) == 0
        super().push(bytes(twin))
        if len(self.dlq) > dead:                            # what leaves carries the bytes that arrived
            self.dlq[dead] = bytes(rec[:45]) + self.dlq[dead][45:48] + bytes(rec[48:])
        elif fresh:
            self.s(dom, 2, 1, int(astray))
        if len(self.egress) > sent:
            out = bytearray(rec)
            out[22] = 2
            struct.pack_into("<I", out, 40, crc_of(out))
            self.egress[sent] = bytes(out)

    def sums(self):
        """What each bank is owed by the table as it stands: issuers, acquirers, the unassigned one."""
        n, out = self.p.issuers, [0] * (self.slots - self.party)
        for a in range(self.p.a):
            for h in range(self.approval(a, 0), self.approval(a + 1, 0)):
                posted, bank = self.g(h, 56, 4), self.g(h, 40, 2)
                if posted:
                    if not bank:
                        bank = self.g(h, 12, 4) % self.q + 1 if self.g(h, 0, 1) & 1 else self.q + 1
                        self.s(h, 40, 2, bank)
                    out[a % n] -= posted
                    out[n + bank - 1] += posted
            for h in range(self.rf + a * self.f, self.rf + (a + 1) * self.f):
                if self.g(h, 48, 1):
                    x = self.g(h, 8, 4)
                    out[a % n] += x
                    out[n + self.g(h, 16, 4) % self.q] -= x
        return out

    def tick(self, S):
        if self.R < 19:
            return super().tick(S)
        old, steps, closed = self.sums(), self.g(0, 16, 4), self.g(0, 20, 4)
        super().tick(S)
        if self.g(0, 16, 4) == steps:
            return
        for h, was, now in zip(range(self.party, self.slots), old, self.sums()):
            net = self.g(h, 8, 8) + now - was
            self.add(h, 0, 8, now - was)
            if self.g(0, 20, 4) == closed:
                self.s(h, 8, 8, net)
            else:
                struct.pack_into("<qQI", self.t, 64 * h + 8, 0, net % 2**64, S // DAY_NS - 1)
