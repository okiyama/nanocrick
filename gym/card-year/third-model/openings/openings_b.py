"""Model B of rules version 18: version 7's model B (../approval-parts/parts_b.py) and another way to say version 18.

The day of the message is noted once the record is through, by the account that it has opened. In the step that meets an account for
the first time a day closes its cycle when it comes after the day of the message and after the day on which the step before stood.
The account is registered when the step is over, under the middle one of three days: that of the step before, that of the message
and the last one of the window, told by the count of days closed so far. From then on its cycles close from the day after."""
import os
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_b as parts
from parts_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401


@dataclass
class Params(parts.Params):
    rules_version: int = 18


class Card(parts.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=7 if v in (17, 18) else v if v < 8 else 0))
        self.p, self.R = p, v

    def day(self, ns):
        """The number that the two fields give to the day of a time."""
        return ns // DAY_NS - self.p.start_day + 2

    def push(self, rec):
        h = int.from_bytes(rec[16:20], 'little')
        shut = 1 <= h <= self.p.a and not self.g(h, 0, 1)
        super().push(rec)
        if self.R >= 18 and shut and self.g(h, 0, 1):
            self.s(h, 46, 2, self.day(int.from_bytes(rec[8:16], 'little')))

    def tick(self, S):
        settled = self.g(0, 16, 4)
        self.begun = self.day(self.g(0, 8, 8))
        super().tick(S)
        if self.R < 18 or self.g(0, 16, 4) == settled:      # an ignored TICK settles nothing
            return
        for a in range(self.p.a):
            led = self.ledger(a)
            if self.g(self.auth(a), 0, 1) and not self.g(led, 30, 2):
                last = self.g(0, 20, 4) + (2 if S % DAY_NS else 1)
                self.s(led, 30, 2, sorted((self.begun, self.g(self.auth(a), 46, 2), last))[1])

    def cycle_close(self, a, d, cut):
        if self.R >= 18:
            met = self.g(self.ledger(a), 30, 2)
            if not met:
                met = max(self.begun, self.g(self.auth(a), 46, 2))
            if d - self.p.start_day < met - 1:
                return
        super().cycle_close(a, d, cut)
