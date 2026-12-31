"""Model A of rules versions 1 to 7 and of a changed year, joined of the authors' A models: reversal and clearing in parts
(../approval-parts/parts_a.py) over a changed year (../year-change/change_a.py), which stands on stand-in and the request limit.

Each version is played by the class that its author wrote. What stands here is what neither author could write: how the confirm
rule of version 7 meets an approval by the network (LIFE-118, LIFE-119, STANDIN-058 to STANDIN-062), and which run parameters
version 7 takes (LIFE-040).

Model(R=7, ...) or Model(PRIOR_R=5, PRIOR_TAG=1, CHANGE_EPOCH=9, R=6, RUN_TAG=2, ...); push(record); load(table, epoch)."""
import os
import sys
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', d) for d in ('approval-parts', 'year-change', 'stand-in')]
import change_a
import parts_a
from change_a import *  # noqa: F401,F403  the builders: requests with an answer time, the advice
from parts_a import AFTER_END, BACK, FINAL, NO_APPROVAL, PART, REVERSE, REVERSED, SECOND_FINAL, TAKEN  # noqa: F401
from standin_a import ADVISED, RECORDED, STANDIN_APPROVED


class Model(parts_a.Model, change_a.Model):
    """The order of the bases is the order in which a record or a rule is offered to the versions: 7, the changed year, 6, 5, 4."""
    def __init__(self, R=7, PRIOR_R=None, RUN_TAG=1, **kw):
        if R != 7:
            change_a.Model.__init__(self, PRIOR_R=PRIOR_R, R=R, RUN_TAG=RUN_TAG, **kw)
            return
        if PRIOR_R is not None:
            raise Refused('no change to version 7 is defined')
        change_a.Model(R=6, RUN_TAG=RUN_TAG, **kw)          # LIFE-040: every other parameter is in the range of version 6
        super().__init__(R=7, RUN_TAG=RUN_TAG, **kw)

    def confirm(self, s, led, now):
        """An approval by the network is confirmed when both bits stand. Until then the rules after this one find it PENDING: a part
        is posted to it and ends it, and a reversal waits, because the release rule asks for an OPEN one."""
        if s.state != PENDING or s.response != STANDIN_APPROVED:
            return super().confirm(s, led, now)
        if s.legs & RECORDED and s.legs & ADVISED:
            s.state, s.hold, s.settled_s = OPEN, s.request_amount, now
            led.confirmed_holds += s.request_amount
