"""VF1 to VF4 and the invariants of version 6 at version 10, as predicates over a table of model A at a barrier.

The invariants of version 6 judge a view of the table in which byte 1 of every approval is 0. What the view hides is VF1 and VF3.
VF2 to VF4 are computed from the records alone: a leg that is refused is none of the accepted ones."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_invariants as six
from front_a import evidence_a, u

# mode, online authentication, result: what byte 1 can hold
DEFINED = {m | o << 3 | r << 5 for m in range(1, 7) for o in range(3) for r in (1, 2)
           if r == 1 and (m < 3 and o == 0 or m == 6 and o == 2) or r == 2 and (2 < m < 6 and o == 0 or m == 6 and o < 2)}


class History(six.History):
    """`first`: by approval, byte 1 as the first accepted AUTH_RECORD gives it; `asked_for`: by account, the request numbers of its
    accepted AUTH_DECIDE records."""
    def __init__(self, m):
        super().__init__(m)
        self.first, self.asked_for = {}, {}

    def byte(self, r):
        given, online, mode = r[85] & 1, r[85] >> 1, r[84]
        fits = {1: not online and given, 2: not online and given, 6: given == (online == 2)}.get(mode, not online and not given)
        right = not given or r[88:96] == evidence_a.value(r)
        return mode | online << 3 | (3 if not (fits and right) else 1 if given else 2) << 5

    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if m.R < 10 or did == 'after-end' or did.startswith('dead') or r[22] != 1 or u(r, 20, 2) not in (2, 3):
            return
        a, n = divmod(u(r, 68, 4) - m.P0, m.N)
        if u(r, 20, 2) == 3:
            self.first.setdefault((a, n), self.byte(r))
        else:
            self.asked_for.setdefault(a, set()).add(n)


def view(m):
    keep = {}
    for h in range(m.P0, m.slot_count):
        if m.slot(h).b[1]:
            keep[h] = bytes(m.slot(h).b)
            m.slot(h).b[1] = 0
    return keep


def back(m, keep):
    for h, b in keep.items():
        m.slot(h).b[:] = b


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines."""
    if m.R < 10:
        return six.check(m, [e[0] for e in earlier], history, regular)
    bad = []

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    for a in range(m.A):
        s, log = m.auth(a), m.auth(a).decision_log
        code = {s.window_base + i: log >> 4 * i & 15 for i in range(16)}
        asked = history.asked_for.get(a, set()) if history else ()
        for n in range(m.N):
            q, at = m.approval(a, n), (a, n)
            need(q.presentation in DEFINED if q.legs & 1 else not q.presentation, 'VF1', at)
            if history:
                need(n in asked or (q.response or code.get(n, 0)) in (0, 15), 'VF2', at)
                need(q.presentation == history.first.get(at, 0), 'VF3', at)
        if history:
            need(max(s.window_next, s.network_next, s.limit_next) <= max(asked, default=-1) + 1, 'VF4', a)
    keep = view(m)
    bad += six.check(m, [e[1] for e in earlier], history, regular)
    back(m, keep)
    return bad


def snap(m):
    if m.R < 10:
        return six.snap(m), None
    keep = view(m)
    got = six.snap(m)
    back(m, keep)
    return None, got
