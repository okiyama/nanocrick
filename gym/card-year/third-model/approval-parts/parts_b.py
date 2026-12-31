"""Model B of rules version 7: version 5's model B (../mid-year-rule/limit_b.py) and another way to say version 7.

Intake: a part or a reversal is judged as the version 5 record it would be without what version 7 adds: a part without its two
bytes, a reversal as an AUTH_RECORD. Settlement: not five rules in turn but one question for each approval, "what does the slot
say after this step?", answered from what was claimed, what was taken back and what the approval was at the step's start."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_b as limit
from limit_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED = range(6)


@dataclass
class Params(limit.Params):
    rules_version: int = 7


class Card(limit.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=5 if v == 7 else 0 if v == 6 else v))
        if v == 7 and p.n > 65_535 // 32:
            raise Refused("N")
        self.p, self.R, self.held = p, v, None

    def push(self, rec):
        kind = int.from_bytes(rec[20:22], "little")
        if self.R < 7 or self.ended or rec[22] != 1 or kind not in (4, 8) or rec[44] & 1 and crc_of(rec) != int.from_bytes(rec[40:44], "little"):
            return super().push(rec)
        twin, part, more = bytearray(rec), rec[80], rec[81]
        if kind == 4 and part < 32 and more < 2:
            twin[80:82] = b"\0\0"
        if kind == 8:
            twin[20] = 3
        struct.pack_into("<I", twin, 40, crc_of(twin))
        k = len(self.dlq)
        self.held = part, more, kind
        super().push(bytes(twin))
        self.held = None
        if len(self.dlq) > k:                               # dead letters carry the bytes that arrived
            self.dlq[k] = bytes(rec[:45]) + self.dlq[k][45:48] + bytes(rec[48:])

    def record(self, h, ts, val, merchant, mcc):
        if self.R >= 7 and self.held and self.held[2] == 8:
            if val > self.g(h, 28, 4):
                self.s(h, 28, 4, val)
            self.bits(h, 32)
        else:
            super().record(h, ts, val, merchant, mcc)

    def bits(self, h, b):
        self.s(h, 0, 1, self.g(h, 0, 1) | b)

    def clearing(self, h, ts, val):
        if self.R < 7:
            return super().clearing(h, ts, val)
        part, more, _ = self.held
        word = self.g(h, 16, 12)                            # the sum, the second and the 32 bits of the parts, in one number
        if word >> 64 + part & 1:
            return
        total = word % 2**32 + val
        self.s(h, 16, 12, (word >> 64 | 1 << part) << 64 | (ts - self.open_ns) // NS << 32 | total)
        self.bits(h, 2 if more else 18 if self.g(h, 0, 1) & 8 else 10)

    def settle(self, a, h, now, closes_day):
        if self.R < 7:
            return super().settle(a, h, now, closes_day)
        led, legs = self.ledger(a), self.g(h, 0, 1)
        was, answer, flags, _, hold, posted, since = struct.unpack_from("<BBBBIII", self.t, 64 * h + 48)
        asked, claimed, back = self.g(h, 4, 4), self.g(h, 16, 4), self.g(h, 28, 4)
        if was == PENDING and legs & 1 and answer:
            was, since = OPEN if answer == 1 else DECLINED, now
        fresh = claimed - posted
        above = claimed + back > asked and claimed > 0      # more is posted than the approval stands at
        state, left = was, 0
        if was == OPEN:
            left = asked - back - claimed
            if legs & 8 or left <= 0:
                state = CLEARED if claimed else REVERSED
            elif closes_day and now - since >= self.p.hold_days * 86_400:
                state = EXPIRED
            if state != OPEN:
                left, since = 0, now
                flags |= 2 * above
        elif was in (PENDING, DECLINED):
            if fresh:
                flags |= 1
                since = now
                state = CLEARED if was == PENDING else DECLINED
        else:
            if fresh:
                flags |= 4
                since = now
            if above and not flags & 1:
                flags |= 2
        if fresh:
            self.post_amount(led, fresh)
        self.add(led, 8, 8, left - hold)
        self.t[64 * h + 48:64 * h + 64] = struct.pack("<BBBBIII", state, answer, flags, 0, left, claimed, since)
