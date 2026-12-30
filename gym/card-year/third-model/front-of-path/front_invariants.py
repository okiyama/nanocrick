"""VF1 to VF4 and the invariants of version 6 at version 10, as predicates over a table of model A at a barrier.

The invariants of version 6 judge a view of the table without presentations: a request refused for its presentation shows as one
that was not routed (4), which version 6 asks nothing further about, and byte 1 of every approval is 0. What the view hides is
judged here. VF3 and VF4 are computed from the records alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_invariants as six
from front_a import evidence_a, u

# mode, online authentication, result: what byte 1 can hold
DEFINED = {m | o << 3 | r << 5 for m in range(1, 7) for o in range(3) for r in (1, 2, 3)
           if r == 3 or r == 1 and (m < 3 and o == 0 or m == 6 and o == 2) or r == 2 and (2 < m < 6 and o == 0 or m == 6 and o < 2)}


class History(six.History):
    """`first`: by approval, byte 1 as the first AUTH_RECORD gives it; `decided`: by approval, (code, late, routed, byte)."""
    def __init__(self, m):
        super().__init__(m)
        self.first, self.decided = {}, {}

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
        at = divmod(u(r, 68, 4) - m.P0, m.N)
        if u(r, 20, 2) == 3:
            self.first.setdefault(at, self.byte(r))
        elif did.startswith('code'):
            self.decided[at] = int(did.split()[1]), u(r, 80, 4) > m.TIMER, u(r, 78, 2) == 1 + at[0] % m.I, self.byte(r)


def view(m):
    keep = {}

    def change(h, off, b):
        keep.setdefault(h, bytes(m.slot(h).b))
        m.slot(h).b[off:off + len(b)] = b
    for a in range(m.A):
        log = m.auth(a).decision_log
        change(1 + a, 16, sum((4 if e == 8 else e) << 4 * i for i in range(16) for e in (log >> 4 * i & 15,)).to_bytes(8, 'little'))
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            if q.presentation:
                change(h, 1, b'\0')
            if q.response == 8:
                change(h, 49, b'\4')
    return keep


def back(m, keep):
    for h, b in keep.items():
        m.slot(h).b[:] = b


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines. regular: the stream is well formed, so VF2 is judged too."""
    if m.R < 10:
        return six.check(m, [e[0] for e in earlier], history, regular)
    bad = []

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    for a in range(m.A):
        s, log = m.auth(a), m.auth(a).decision_log
        code = {s.window_base + i: log >> 4 * i & 15 for i in range(16)}
        for n in range(m.N):
            q, at = m.approval(a, n), (a, n)
            need(q.presentation in DEFINED if q.legs & 1 else not q.presentation, 'VF1', at)
            c = q.response or code.get(n, 0)
            if regular and q.legs & 1:
                need(c in (0, 3, 4, 8, 15) if q.presentation >> 5 == 3 else c != 8, 'VF2', at)
            if history:
                need(q.presentation == history.first.get(at, 0), 'VF3', at)
                if at in history.decided:
                    said, late, routed, byte = history.decided[at]
                    need((c == 8) == (byte >> 5 == 3 and routed and (late or c != 3)), 'VF4', at)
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
