"""Model A of rules version 10: version 6's model A (../stand-in/standin_a.py) and the presentation of a card, written from
front-of-path-specs.md alone, line by line: the form of a leg, its result, then the decision with one test more.

Model(R=10, ...).push(record); load(table, epoch) goes on from a table alone, as a resumed run does. The versions 7 to 9 are not
in this tree and are refused."""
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
DECLINED_PRESENTATION = 8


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
            mode, evidence, counter, value = r[84], r[85], r[86:88], r[88:96]
            if not 1 <= mode <= 6 or evidence > 5 or any(counter) or any(value) and not evidence & 1:
                return False
            r = r[:84] + bytes(12) + r[96:]
        return super().application(r)

    def auth_decide(self, r):
        if self.R < 10:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s, refused = u(r, 24, 8), self.auth(a), result(r) == REFUSED
        within = self.limit_test(s, n)                      # LIMIT-020: a refused presentation is a request too
        i = n - s.window_base
        if i < 0 or i <= 15 and s.decision_log >> 4 * i & 15:
            return 'ignored'
        routed, late = u(r, 78, 2) == 1 + a % self.I, u(r, 80, 4) > self.TIMER
        if not routed:
            code = 4
        elif late and refused:                              # the network refuses it before it looks at a number or a limit
            code = DECLINED_PRESENTATION
        elif late:
            code = self.network_answers(s, n, x)
        elif s.status == 0:
            code = 3
        elif refused:
            code = DECLINED_PRESENTATION
        elif not within:
            code = 5
        elif x > s.open_to_buy - s.holds_window:
            code = 2
        else:
            code = 1
        s.network_next = max(s.network_next, n + 1)
        s.window_next = max(s.window_next, n + 1)
        if i >= 16:
            return 'unlogged'
        s.decision_log |= code << 4 * i
        if code == 1:
            s.holds_window += x
        if code in (1, STANDIN_APPROVED):
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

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
