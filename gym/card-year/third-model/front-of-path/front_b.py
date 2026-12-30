"""Model B of rules version 10: version 6's model B (../stand-in/standin_b.py) behind a door that looks at the card.

Version 6 never hears of a presentation. A leg is cut down to one of version 6 before that version sees it, and a request whose
presentation is refused is not shown to its decision at all: the door gives the answer, and it does the bookkeeping that every
request brings, whoever answers. What a presentation has to carry is one table, and the value is checked with the hash that is
written out by hand (evidence_b.py)."""
import os
import sys
from dataclasses import dataclass, replace
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in')]
import evidence_b
import standin_b as standin
from standin_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

NEXT = 1 << 32
VALUE, BARE = 1, 2                                          # what an honest leg brings: a value, or none; also the result it gets
HONEST = {(1, 0): VALUE, (2, 0): VALUE, (3, 0): BARE, (4, 0): BARE, (5, 0): BARE, (6, 0): BARE, (6, 1): BARE, (6, 2): VALUE}
NO = 8


@dataclass
class Params(standin.Params):
    rules_version: int = 10


class Card(standin.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=6 if v == 10 else v))
        self.p, self.R, self.byte = p, v, 0

    def seen(self, rec):
        """The byte of the approval: mode, authentication, result."""
        mode, online, given = rec[84], rec[85] // 2, rec[85] % 2
        due = HONEST.get((mode, online))
        good = due == BARE and not given or due == VALUE and given and rec[88:96] == evidence_b.value(rec)
        return mode + 8 * online + 32 * (due if good else 3)

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        if self.R == 10 and cat in (2, 3):
            word = int.from_bytes(rec[84:96], "little")     # mode, evidence, two bytes kept, value
            mode, evidence, value = word % 256, word >> 8 & 255, word >> 32
            if mode - 1 not in range(6) or evidence not in range(6) or word >> 16 & 65_535 or value and evidence % 2 == 0:
                return False
            self.byte = self.seen(rec)
            rec = rec[:84] + bytes(12) + rec[96:]
        return super().app_ok(rec, ts, dom_id, cat, val, sec, flags)

    def decide(self, rec, a, n, x, issuer):
        if self.R < 10 or self.byte < 96:
            return super().decide(rec, a, n, x, issuer)
        h = self.auth(a)
        place, late = n - self.g(h, 2, 2), int.from_bytes(rec[80:84], "little") > self.p.standin_timer_ms
        if issuer != 1 + a % self.p.issuers or not late and not self.g(h, 0, 1):
            return super().decide(rec, a, n, x, issuer)     # answered before anybody looks at the card
        self.refused(h, n)                                  # a request all the same
        if place < 0 or place < 16 and self.g(h, 16, 8) >> 4 * place & 15:
            return
        for off, size in ((4, 2), (36, 2)):                 # window_next, network_next
            self.s(h, off, size, max(self.g(h, off, size), n + 1))
        if place < 16:
            self.add(h, 16, 8, NO << 4 * place)

    def record(self, h, ts, val, merchant, mcc):
        if self.R == 10 and not self.g(h, 0, 1) & 1:
            self.s(h, 1, 1, self.byte)
        super().record(h, ts, val, merchant, mcc)
