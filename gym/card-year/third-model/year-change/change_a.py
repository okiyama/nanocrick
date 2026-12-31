"""Model A of a changed year: model A of version 6 (../stand-in/standin_a.py), one program that turns from the old rules to
the new ones at the CHECKPOINT of the epoch E, written from SWITCH-054 on of mid-year-rule-specs.md, line by line.

Model(PRIOR_R=5, PRIOR_TAG=1, CHANGE_EPOCH=9, R=6, RUN_TAG=2, ...).push(record); load(table, epoch) goes on from a table alone.
Without PRIOR_R it is the model of version 6 itself.  Levelling reads the tag in WORLD, as a program that resumes has to."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_a as standin
from standin_a import *  # noqa: F401,F403  the builders and constants of the versions before

PAIRS = ((4, 5), (5, 6))                                    # SWITCH-057


class Model(standin.Model):
    def __init__(self, PRIOR_R=None, PRIOR_TAG=1, CHANGE_EPOCH=1, R=6, RUN_TAG=2, **kw):
        if PRIOR_R is not None:                             # SWITCH-054 to -057
            if (PRIOR_R, R) not in PAIRS:
                raise Refused('the pair')
            if not 1 <= CHANGE_EPOCH < 2**64 or not 1 <= PRIOR_TAG < 2**64 or PRIOR_TAG == RUN_TAG:
                raise Refused('the change')
        super().__init__(R=R, RUN_TAG=RUN_TAG, **kw)
        self.parts = ((PRIOR_R, PRIOR_TAG), (R, RUN_TAG))
        self.PRIOR_R, self.E = PRIOR_R, CHANGE_EPOCH
        self.enter(PRIOR_R is None)

    def enter(self, second):
        self.second = bool(second)
        self.R, self.RUN_TAG = self.parts[self.second]

    def push(self, rec):
        did = super().push(rec)
        if did == 'checkpoint' and self.PRIOR_R and self.epoch == self.E:
            self.enter(True)                                # SWITCH-059: the CHECKPOINT itself is the last record of the first part
        return did

    def load(self, table, epoch):
        super().load(table, epoch)
        if self.PRIOR_R:
            self.enter(epoch >= self.E)
        return self

    def unlevelled(self):                                   # the unlevelled stretch: from E to the first accepted TICK
        return self.PRIOR_R == 5 and self.second and self.slot(0).run_tag != self.RUN_TAG

    def auth_decide(self, r):
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        s = self.auth(a)
        i = n - s.window_base
        if not self.unlevelled() or i > 15 or i >= 0 and not s.decision_log >> 4 * i & 15:
            return super().auth_decide(r)
        self.limit_test(s, n)                               # SWITCH-062, -063: the account drops it, the network has answered it
        if u(r, 78, 2) == 1 + a % self.I and u(r, 80, 4) > self.TIMER:
            self.network_answers(s, n, u(r, 24, 8))
        s.network_next = max(s.network_next, n + 1)
        return 'ignored'

    def tick(self, S):
        first = self.unlevelled()
        did = super().tick(S)
        if first:                                           # SWITCH-064: in both branches of the TICK, open accounts and others
            for a in range(self.A):
                self.auth(a).network_next = self.auth(a).window_next
        return did
