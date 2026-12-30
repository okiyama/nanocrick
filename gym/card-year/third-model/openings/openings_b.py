"""Model B of rules version 18: version 7's model B (../approval-parts/parts_b.py) and another way to say version 18.

An account that no earlier step has met has no cycle to close, whatever days the step closes. It is registered when the step is
over, by the count of days closed so far: the day before the next one to close if the step stood at midnight, else that next day
itself. From then on its cycles close from the day after."""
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
        super().__init__(replace(p, rules_version=7 if v == 18 else v if v < 8 else 0))
        self.p, self.R = p, v

    def tick(self, S):
        settled = self.g(0, 16, 4)
        super().tick(S)
        if self.R < 18 or self.g(0, 16, 4) == settled:      # an ignored TICK settles nothing
            return
        for a in range(self.p.a):
            led = self.ledger(a)
            if self.g(self.auth(a), 0, 1) and not self.g(led, 30, 2):
                self.s(led, 30, 2, self.g(0, 20, 4) + (2 if S % DAY_NS else 1))

    def cycle_close(self, a, d, cut):
        if self.R >= 18:
            met = self.g(self.ledger(a), 30, 2)
            if not met or d - self.p.start_day < met - 1:
                return
        super().cycle_close(a, d, cut)
