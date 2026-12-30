"""VS1 to VS6 and V1 to V30, VL1 to VL5 at version 6, as predicates over a table of model A at a barrier.

The invariants of version 5 judge a view of the table in which stand-in is translated back: an advised approval of the network
is an approval (1), one that waits for its advice has not received its record leg, and the fields and the bit of stand-in are 0.
What the view hides is judged here on the table itself.  VS6 is computed from the records alone: what the network answered since
the last reset is counted again from egress."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_invariants as five
from standin_a import DAY_NS, u


class History(five.History):
    def __init__(self, m):
        super().__init__(m)
        self.given, self.loose, self.sent, self.closed, self.asked = {}, set(), 0, 0, {}
        self.tidy, self.out = True, set()                   # each clearing: after both legs of its emitted request, not too much, in time

    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if m.R < 6 or did == 'after-end' or did.startswith('dead'):
            return
        if r[22] == 1 and u(r, 20, 2) == 2:
            a, n = divmod(u(r, 68, 4) - m.P0, m.N)
            late = u(r, 80, 4) > m.TIMER
            if did.startswith('code'):
                self.asked[a, n] = late
            if late and did == 'unlogged':
                self.loose.add(a)                           # what the network said of it is seen in the counters alone
            if len(m.egress) > self.sent and late:
                self.given.setdefault(a, []).append(u(r, 24, 8))
            if len(m.egress) > self.sent:
                self.out.add(u(r, 68, 4))
        if r[22] == 1 and u(r, 20, 2) == 4:
            q = m.slot(u(r, 16, 4))
            self.tidy &= u(r, 16, 4) in self.out and bool(q.legs & 1) and u(r, 24, 8) <= q.request_amount and q.state != 4
        self.sent = len(m.egress)
        if did == 'tick' and m.slot(0).days_closed != self.closed:
            self.closed, self.given, self.loose = m.slot(0).days_closed, {}, set()


def view(m):
    """Puts the view of version 5 into the table and returns what has to be put back."""
    keep = {}

    def change(h, off, b):
        keep.setdefault(h, bytes(m.slot(h).b))
        m.slot(h).b[off:off + len(b)] = b
    for a in range(m.A):
        s = m.auth(a)
        log = sum((1 if e == 6 else e) << 4 * i for i in range(16) for e in (s.decision_log >> 4 * i & 15,))
        change(1 + a, 16, log.to_bytes(8, 'little'))
        change(1 + a, 32, bytes(7))
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            legs = q.legs
            if q.response == 6:
                if not legs & 4:
                    legs &= ~1 if q.state in (0, 2) else 255
                change(h, 49, b'\1')
            if legs & 4 or legs != q.legs:
                change(h, 0, bytes([legs & ~4]))
    return keep


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines. regular: the stream is well formed, so VS4 and VS5 are judged too, and the flags
    (STANDIN-085) where its clearings are in order as well: History.tidy."""
    if m.R < 6:
        return five.check(m, [e[0] for e in earlier], history)
    bad = []
    w = m.slot(0)

    def need(ok, name, at):
        if not ok:
            bad.append('%s %s' % (name, at))
    for a in range(m.A):
        s = m.auth(a)
        total, count = s.standin_sum, s.standin_count
        need(s.network_next == s.window_next, 'VS1', a)
        need(total <= m.DAY_SUM and count <= m.DAY_COUNT and total <= count * m.MAX and count <= total
             and sum(s.decision_log >> 4 * i & 15 == 6 for i in range(16)) <= count, 'VS2', a)
        need(not s.b[39], 'INV-013', a)
        if m.clean and w.last_settle_ns > m.START_NS and w.last_settle_ns % DAY_NS == 0:
            need(total == count == 0, 'VS3', a)
        if history:
            got = history.given.get(a, [])
            need((total, count) == (sum(got), len(got)) or a in history.loose and total >= sum(got) and count >= len(got), 'VS6', a)
        days = {}
        for n in range(m.N):
            q = m.approval(a, n)
            need(q.legs < 8, 'WIRE-110', (a, n))
            if q.response == 6:
                need(q.state != 1 and q.state != 4 or q.legs & 5 == 5, 'V8' if q.state == 1 else 'V29', (a, n))
                need(q.state != 3, 'V10', (a, n))
                need(not q.flags & 2 or q.legs & 5 == 5, 'V11', (a, n))
                need(q.state or not m.clean or q.legs & 5 != 5, 'V16', (a, n))
                if q.legs & 1:
                    days.setdefault(q.request_s // 86_400, []).append(q.request_amount)
            if regular and history and history.tidy:
                need(not q.flags or q.response == 6 and q.flags == 1, 'STANDIN-085', (a, n))
            if regular and q.response not in (0, 4, 15) and history:
                need((q.response in (6, 7)) == history.asked.get((a, n), False), 'VS5', (a, n))
        if regular:
            need(all(len(x) <= m.DAY_COUNT and sum(x) <= m.DAY_SUM and max(x) <= m.MAX for x in days.values()), 'VS4', a)
    keep = view(m)
    bad += five.check(m, [e[1] for e in earlier], history)
    for h, b in keep.items():
        m.slot(h).b[:] = b
    return bad


def snap(m):
    if m.R < 6:
        return five.snap(m), None
    keep = view(m)
    got = five.snap(m)
    for h, b in keep.items():
        m.slot(h).b[:] = b
    return None, got
