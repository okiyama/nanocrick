"""Model B of rules version 5: version 4's model B (../approval-life/model_b.py) and the request limit as a filter around it.

Version 4 judges every record first or last. A record of kind 6 is one that version 4 dead-letters with reason 11; version 5
takes back that dead letter when the record is good. A decision is version 4's unless the limit refuses the request and
version 4 would have asked for the money. The three fields of the limit are one number of 48 bits at byte 40:
request_limit + cycle_requests x 2^16 + limit_next x 2^32."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-life'))
import model_b as life
from model_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

ONE, HIGH = 1 << 16, 1 << 32


@dataclass
class Params(life.Params):
    rules_version: int = 5


class Card(life.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=4 if v == 5 else v))
        self.p, self.R = p, v

    def push(self, rec):
        k = len(self.dlq)
        super().push(rec)
        if self.R >= 5 and len(self.dlq) > k and rec[20:22] == b"\6\0" and self.dlq[k][45:48] == b"\0\x0b\0" and self.good(rec):
            self.dlq.pop()
            h, limit = struct.unpack_from("<I", rec, 16)[0], struct.unpack_from("<q", rec, 24)[0]
            if self.g(h, 40, 2) == 0:
                self.add(h, 40, 6, limit)

    def good(self, rec):
        _, ts, h, _, _, _, limit, second = struct.unpack_from("<QQIHBBqQ", rec)
        if not rec[44] & 1 or not self.open_ns <= ts < self.end_ns:
            return False
        return 1 <= h <= self.p.a and 0 < limit < 65_536 and second == 0 and not any(rec[64:])

    def refused(self, h, n):
        """Counts request n of the AUTH slot h; True when the limit refuses it."""
        word = self.g(h, 40, 6)
        limit, count, seen = word % ONE, word // ONE % ONE, word // HIGH
        if limit == 0:
            return False
        if n < seen:
            return True
        full = count == limit
        self.s(h, 40, 6, limit + (count if full else count + 1) * ONE + (n + 1) * HIGH)
        return full

    def decide(self, rec, a, n, x, issuer):
        h = self.auth(a)
        if self.R >= 5 and self.refused(h, n):
            i = n - self.g(h, 2, 2)
            free = 0 <= i < 16 and not self.g(h, 16, 8) >> 4 * i & 15
            if free and issuer == 1 + a % self.p.issuers and self.g(h, 0, 1) == 1:
                self.add(h, 16, 8, 5 << 4 * i)
                self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))
                return
        super().decide(rec, a, n, x, issuer)

    def cycle_close(self, a, d, cut):
        led, h = self.ledger(a), self.auth(a)
        c = self.g(led, 24, 2)
        super().cycle_close(a, d, cut)
        if self.R >= 5 and self.g(led, 24, 2) > c:
            word = self.g(h, 40, 6)
            self.s(h, 40, 6, word - word // ONE % ONE * ONE)

    def load(self, table, epoch):
        self.t[:], self.ckpt = table, epoch
        return self
