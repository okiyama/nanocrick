"""The invariants of a changed year: those of versions 4, 5 and 6 (../stand-in/standin_invariants.py), each table judged with the
rules of the part that committed it, and the two bounds of a change from 5 to 6 (SWITCH-072, SWITCH-073)."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_invariants as six
from standin_invariants import u  # noqa: F401


class History(six.History):
    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if m.R < 6 and r[22] == 1 and not did.startswith('dead'):   # whether every clearing is in order is asked of both parts
            if len(m.egress) > self.sent:
                self.out.add(u(r, 68, 4))
            if u(r, 20, 2) == 4:
                q = m.slot(u(r, 16, 4))
                self.tidy &= u(r, 16, 4) in self.out and bool(q.legs & 1) and u(r, 24, 8) <= q.request_amount and q.state != 4
        if m.R < 6 or m.epoch == m.E and did == 'checkpoint':   # the first part: the network's books begin after E
            self.sent, self.closed = len(m.egress), m.slot(0).days_closed
        if m.unlevelled() and r[22] == 1 and u(r, 20, 2) == 2 and did == 'ignored' and u(r, 80, 4) > m.TIMER:
            self.loose.add((u(r, 68, 4) - m.P0) // m.N)     # the network may have counted what the account dropped


def snap(m):
    keep = six.view(m)
    got = six.five.snap(m)
    for h, b in keep.items():
        m.slot(h).b[:] = b
    return got, got


def check(m, earlier=(), history=None, regular=False):
    old = m.PRIOR_R and m.second and m.epoch == m.E         # the table at E is one of the first part
    if old:
        m.enter(False)
    bad = six.check(m, earlier, history, regular)
    if old:
        m.enter(True)
    elif m.unlevelled():                                    # SWITCH-072: not yet equal, and never above
        bad = [v for v in bad if v.split()[0] != 'VS1']
        bad += ['VS1 %d' % a for a in range(m.A) if m.auth(a).network_next > m.auth(a).window_next]
    return bad
