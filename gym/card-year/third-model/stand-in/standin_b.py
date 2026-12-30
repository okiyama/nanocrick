"""Model B of rules version 6: version 5's model B (../mid-year-rule/limit_b.py) inside a network that may answer first.

Version 5 is asked what it always was; stand-in is built around it. The network keeps one number of 56 bits at byte 32 of the
AUTH slot: standin_sum + network_next x 2^32 + standin_count x 2^48. A record of version 6 is translated into one that version 5
knows: the answer time is cut out of a leg and an ADVICE is judged as a CLEARING. In settlement an approval of the network is
shown to version 5 as an approval (1) when it is advised and as one without its record leg when it is not."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_b as limit
from limit_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

NEXT, COUNT = 1 << 32, 1 << 48
YES, NO = 6, 7


@dataclass
class Params(limit.Params):
    rules_version: int = 6
    standin_timer_ms: int = 2_000
    standin_max_amount: int = 20_000
    standin_day_sum: int = 50_000
    standin_day_count: int = 5


class Card(limit.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=5 if v == 6 else v))
        self.p, self.R, self.advice = p, v, False
        if v == 6 and not (0 <= p.standin_timer_ms < 2**32 - 1 and 0 <= p.standin_day_count < 256
                           and max(p.standin_max_amount, p.standin_day_sum) < 10**8 and min(p.standin_max_amount, p.standin_day_sum) >= 0):
            raise Refused("stand-in")

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        self.advice = self.R >= 6 and cat == 7
        if self.advice:
            cat = 4
        elif self.R >= 6 and cat in (2, 3):
            rec = rec[:80] + rec[84:]
        return super().app_ok(rec, ts, dom_id, cat, val, sec, flags)

    def clearing(self, h, ts, val):
        if not self.advice:
            return super().clearing(h, ts, val)
        self.s(h, 0, 1, self.g(h, 0, 1) | 4)

    def decide(self, rec, a, n, x, issuer):
        if self.R < 6:
            return super().decide(rec, a, n, x, issuer)
        h = self.auth(a)
        place = n - self.g(h, 2, 2)
        fresh = place > 15 or place >= 0 and not self.g(h, 16, 8) >> 4 * place & 15
        word = self.g(h, 32, 7)
        total, known, count = word % NEXT, word // NEXT % 65_536, word // COUNT
        if fresh:
            self.s(h, 32, 7, total + max(known, n + 1) * NEXT + count * COUNT)
        asked = issuer == 1 + a % self.p.issuers
        if not (fresh and asked and struct.unpack_from("<I", rec, 80)[0] > self.p.standin_timer_ms):
            return super().decide(rec, a, n, x, issuer)     # the issuer answers in time, nobody is asked, or it is answered
        self.refused(h, n)                                  # the issuer's own count goes on whatever it says
        p = self.p
        yes = n >= known and x <= p.standin_max_amount and x <= p.standin_day_sum - total and count < p.standin_day_count
        if yes:
            self.add(h, 32, 7, x + COUNT)
        self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))
        if place > 15:
            return
        self.add(h, 16, 8, (YES if yes else NO) << 4 * place)
        if yes:
            out = bytearray(rec)
            out[22] = 2
            struct.pack_into("<I", out, 40, crc_of(out))
            self.egress.append(bytes(out))

    def settle(self, a, h, now, closes_day):
        if self.R < 6 or self.g(h, 49, 1) != YES or self.g(h, 48, 1):
            return super().settle(a, h, now, closes_day)
        legs = self.g(h, 0, 1)
        if legs & 4:
            self.s(h, 49, 1, 1)
        else:
            self.s(h, 0, 1, legs & 2)
        super().settle(a, h, now, closes_day)
        self.s(h, 49, 1, YES)
        self.s(h, 0, 1, legs)

    def tick(self, S):
        closed = self.g(0, 20, 4)
        super().tick(S)
        if self.R >= 6 and self.g(0, 20, 4) > closed:
            for a in range(self.p.a):
                self.s(self.auth(a), 32, 7, self.g(self.auth(a), 36, 2) * NEXT)
