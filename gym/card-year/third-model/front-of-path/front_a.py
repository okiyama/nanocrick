"""Model A of rules version 10: version 6's model A (../stand-in/standin_a.py) and the presentation of a card, written from
front-of-path-specs.md alone, line by line: the form of a leg, its result, and one byte more of an approval. A leg that is
refused is a dead letter, so the decision is that of version 6.

Model(R=10, ...).push(record); load(table, epoch) goes on from a table alone, as a resumed run does. Nothing of versions 7 to 9 is in
these models, no part, reversal, rate or refund, and they refuse the three as run parameters."""
import os
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in')]
import evidence_a
import standin_a as standin
from standin_a import *  # noqa: F401,F403  the builders and constants of the versions before
from standin_a import u

F['APPROVAL'].update(presentation=(1, 1, 0))
CHIP, CONTACTLESS, SWIPE, KEYED, ON_FILE, ONLINE = range(1, 7)
NOT_TRIED, NO_RESULT, SUCCEEDED = range(3)                  # the online authentication
PROVEN, CLAIMED, REFUSED = 1, 2, 3


def formed(rec):
    """Whether the presentation of an authorization leg says something that can be judged."""
    mode, evidence, counter, value = rec[84], rec[85], rec[86:88], rec[88:96]
    return 1 <= mode <= 6 and evidence <= 5 and not any(counter) and (evidence & 1 == 1 or not any(value)) and not any(rec[96:128])


def result(rec):
    """What card.edge says of a well-formed leg."""
    mode, present, online = rec[84], rec[85] & 1, rec[85] >> 1
    if mode in (CHIP, CONTACTLESS):
        if online != NOT_TRIED:
            return REFUSED
    elif mode == ONLINE:
        if online != SUCCEEDED:
            return REFUSED if present else CLAIMED
    else:
        return REFUSED if present or online != NOT_TRIED else CLAIMED
    return PROVEN if present and rec[88:96] == evidence_a.value(rec) else REFUSED


class Model(standin.Model):
    def __init__(self, R=10, **kw):
        if R not in (1, 2, 3, 4, 5, 6, 10):
            raise Refused('R')
        super().__init__(R=min(R, 6), **kw)
        self.R = R

    def application(self, r):
        if self.R >= 10 and u(r, 20, 2) in (2, 3):
            if not formed(r) or result(r) == REFUSED:
                return False
            r = r[:84] + bytes(12) + r[96:]
        return super().application(r)

    def auth_record(self, r):
        did = super().auth_record(r)
        if self.R >= 10 and did == 'applied':
            self.slot(u(r, 16, 4)).presentation = r[84] | r[85] >> 1 << 3 | result(r) << 5
        return did


def shown(rec, mode=CHIP, online=NOT_TRIED, value='good'):
    """A leg with a presentation. value: 'good', None (absent), or eight bytes to put there."""
    r = bytearray(rec)
    r[84], r[85] = mode, online << 1 | (value is not None)
    r[88:96] = evidence_a.value(bytes(r)) if value == 'good' else value or bytes(8)
    return seal(r)


def natural(mode, online=NOT_TRIED):
    """True where an honest request carries a value."""
    return mode in (CHIP, CONTACTLESS) or mode == ONLINE and online == SUCCEEDED
