"""The invariants of rules version 18 as predicates over a table of model A at a barrier: those of version 7, judged by the code
of version 7 (../approval-parts/parts_invariants.py) on a table without the two days, and VO1 to VO7 on the table itself.

VO5 and VO7 are computed from the records alone: the first accepted ACCOUNT_OPEN and the effective TICKs on both sides of it."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_invariants as parts
from openings_a import DAY_NS, dom, u


class History(parts.History):
    def __init__(self, m):
        super().__init__(m)
        self.stated, self.day, self.last = {}, {}, 0         # by account; the last effective TICK

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and u(r, 20, 2) == 1 and did in ('applied', 'ignored'):
            self.stated.setdefault(u(r, 16, 4) - 1, u(r, 8, 8) // DAY_NS)
        if did == 'tick':
            S = u(r, 8, 8)
            for a, day in self.stated.items():
                if a not in self.day:                       # no later than the window's last day, no earlier than its first
                    end = (S - 1) // DAY_NS
                    self.day[a] = (end if day > end else self.last // DAY_NS if day * DAY_NS < self.last - self.last % DAY_NS else day) - self.m.START_DAY + 2
            self.last = S


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 18:
        return parts.check(m, [e[0] for e in earlier], history)
    led = [m.ledger(a) for a in range(m.A)]
    days = [(m.ledger(a), 30) for a in range(m.A)] + [(m.auth(a), 46) for a in range(m.A)]
    keep = [bytes(s.b[o:o + 2]) for s, o in days]
    for s, o in days:
        s.b[o:o + 2] = bytes(2)
    bad = parts.check(m, [e[0] for e in earlier], history)
    for (s, o), b in zip(days, keep):
        s.b[o:o + 2] = b
    closed = m.slot(0).days_closed
    for a, s in enumerate(led):
        def need(ok, name):
            if not ok:
                bad.append('%s %d' % (name, a))
        v, au = s.opening_day, m.auth(a)
        need(v <= closed + 2 and (au.status == 1 or v == 0), 'VO1')
        first = m.START_DAY + v - 1                         # the day after the opening day
        days = [d for d in range(first, m.START_DAY + closed) if dom(d) == au.cycle_day] if v else []
        need(s.cycles_closed == len(days) and all(m.statement(a, c).closing_day == d for c, d in enumerate(days[:m.C])), 'VO2')
        need(not m.clean or au.status == 0 or v, 'VO3')
        need(1 <= au.stated_day <= m.DAYS + 1 if au.status else au.stated_day == 0, 'VO6')
        for _, (then, old) in earlier:
            need(v == old[a] if old[a] else v == 0 or v >= then, 'VO4')
        if history:
            need(v == history.day.get(a, 0), 'VO5')
            need(au.stated_day == (history.stated[a] - m.START_DAY + 2 if a in history.stated else 0), 'VO7')
    return bad


def snap(m):
    w = m.slot(0)
    return parts.snap(m), (w.days_closed + 2 if w.last_settle_ns else 1, [m.ledger(a).opening_day for a in range(m.A)])
