"""Model A of rules version 18: version 7's model A (../approval-parts/parts_a.py) with the two days of an opening, written from
account-openings-specs.md alone: the opening writes the day that its message states, the first effective step after it holds that
day inside its window and stores it, and a closed day closes a cycle only when it is after the stored one. Below version 18 it is
version 7's model, and 17 is read as 7: nothing that versions 8 to 17 add is here. ../joined/ has version 18 on top of them."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_a as parts
from parts_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5 and 7

F['LEDGER'].update(opening_day=(30, 2, 0))
F['AUTH'].update(stated_day=(46, 2, 0))


class Model(parts.Model):
    def __init__(self, R=18, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 17, 18):
            raise Refused('R')
        super().__init__(R=min(R, 7), **kw)                 # the ranges of version 7
        self.R = R

    def account_open(self, r):
        did = super().account_open(r)
        if self.R >= 18 and did == 'applied':
            self.slot(u(r, 16, 4)).stated_day = u(r, 8, 8) // DAY_NS - self.START_DAY + 2
        return did

    def day_of(self, S, a):
        """The opening day of an account that the step at S finds."""
        first, last = self.slot(0).last_settle_ns // DAY_NS, (S - 1) // DAY_NS
        return min(last, max(first, self.START_DAY + self.auth(a).stated_day - 2))

    def tick(self, S):
        if self.R >= 18 and self.START_NS <= S <= self.END_NS and S > self.slot(0).last_settle_ns:
            for a in range(self.A):                         # before the first closed day
                led = self.ledger(a)
                if self.auth(a).status == 1 and led.opening_day == 0:
                    led.opening_day = self.day_of(S, a) - self.START_DAY + 2
        return super().tick(S)

    def cycle_close(self, a, d, cut):
        if self.R >= 18:
            v = self.ledger(a).opening_day
            if v == 0 or d <= self.START_DAY + v - 2:
                return
        super().cycle_close(a, d, cut)
