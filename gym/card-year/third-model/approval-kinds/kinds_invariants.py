"""The invariants of rules version 13 as predicates over a table of model A at a barrier: V1 to V30, VL1 to VL5 and VP1 to VP8,
eight of them in the form of version 13, and VK1 to VK10.

What version 13 leaves as it was is judged by the code of version 7 (../approval-parts/parts_invariants.py), which is shown a
table in which each approval looks as version 7 could have left it; what that hides is judged here on the table itself. VK9 and
VK10 are computed from the records alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_invariants as seven
from kinds_a import CLEARED, DAY, DECLINED, DAY_NS, EXPIRED, MAX, OPEN, PENDING, REVERSED, SERVED, u

ENDED = CLEARED, EXPIRED, REVERSED, SERVED
LATER = {PENDING: tuple(range(7)), OPEN: (OPEN, *ENDED)}
GONE = 'V8', 'V9', 'V11', 'V18', 'V27', 'V29', 'V30', 'VP2', 'VP3', 'VP6', 'LIFE-029'


class History(seven.History):
    def __init__(self, m):
        super().__init__(m)
        self.records = {}

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and did in ('applied', 'ignored') and u(r, 20, 2) == 3:
            self.records.setdefault(u(r, 16, 4), []).append((r[97], u(r, 98, 2), u(r, 24, 8)))


def purchases(m):
    """Lists of (slot, approval), each a purchase."""
    out = []
    for a in range(m.A):
        root, group = {}, {}
        for n in range(m.N):
            q = m.approval(a, n)
            first = q.first_number - 1 if q.legs & 128 else n
            root[n] = root.get(first, n) if first < n else n
            group.setdefault(root[n], []).append((m.P0 + a * m.N + n, q))
        out += group.values()
    return out


def as_seven(m, look):
    """look() at the table in which each approval is as version 7 could have left it."""
    slots = [m.slot(h) for h in range(m.P0, m.slot_count)]
    keep = [bytes(s.b) for s in slots]
    for s in slots:
        s.legs &= 63
        s.b[44:48] = bytes(4)
        s.flags &= 7
        if s.state == SERVED:
            s.state = CLEARED
    got = look()
    for s, b in zip(slots, keep):
        s.b[:] = b
    return got


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 13:
        return seven.check(m, [e[0] for e in earlier], history)
    bad = [v for v in as_seven(m, lambda: seven.check(m, [e[0] for e in earlier], history)) if v.split()[0] not in GONE]
    slots = {h: m.slot(h) for h in range(m.P0, m.slot_count)}
    p = m.slot(0).last_settle_ns or m.START_NS
    midnight = m.sec(p // DAY_NS * DAY_NS)
    groups = purchases(m)
    of = {h: g for g in groups for h, _ in g}
    for h, q in slots.items():
        def need(ok, name):
            if not ok:
                bad.append('%s %d state %d' % (name, h, q.state))

        def ends(legs, start, day):
            """The second from which a step that closes a day ends the hold."""
            if not legs & 64:
                return start + m.HOLD * DAY
            return min(start + m.ESTIMATE * DAY, ((day or -(-start // DAY)) + m.LIFE) * DAY)
        stands, flagged, n = max(0, q.request_amount - q.reversed_amount), q.flags, (h - m.P0) % m.N
        need(q.state <= SERVED, 'state')
        need(flagged < 16, 'flags')
        need(not q.legs & 4, 'legs')
        need((q.hold != 0) == (q.state == OPEN) and (q.state != OPEN or q.legs & 1 and q.response == 1 and not flagged
             and q.hold + q.posted <= q.request_amount), 'V8')
        need(q.posted <= q.clearing_amount and (q.state != CLEARED or q.posted) and (q.state != PENDING or not q.posted), 'V9')
        need(not flagged & 2 or q.state in ENDED and q.response == 1 and not flagged & 1 and (q.legs & 64 or q.posted > stands), 'V11')
        need(q.state != OPEN or midnight < ends(q.legs, q.settled_s, q.first_day), 'V26')
        need(not flagged & 4 or q.state in ENDED and q.posted, 'V27')
        need(q.state != REVERSED or q.legs & 1 and q.response == 1 and q.posted + q.reversed_amount >= q.request_amount
             and q.reversed_amount and (q.legs & 64 or q.reversed_amount >= q.request_amount)
             and (flagged == 0 if not q.posted else q.legs & 64 or flagged == 6), 'VP2')
        need(q.state != CLEARED or flagged & 1 or q.legs & 8 or q.posted >= stands, 'VP3')
        if m.clean:
            need(q.state not in ENDED or flagged & 3 or q.posted <= (q.request_amount if q.state == EXPIRED and q.legs & 64 else stands), 'VP6')
        need((not q.legs & 128 or q.legs & 65 == 65 and q.first_number) and (not q.legs & 64 or q.legs & 1) and q.first_number <= n, 'VK1')
        need(q.state != SERVED or q.legs & 1 and q.response == 1 and not flagged & 1 and len(of[h]) > 1, 'VK2')
        need(not flagged & 8 or q.state == SERVED and q.legs & 128, 'VK3')
        need(not q.first_day or q.legs & 64 and q.state in (OPEN, *ENDED) and q.first_day <= -(-q.settled_s // DAY)
             and any(k != h and s.state == SERVED and s.legs & 128 for k, s in of[h]), 'VK4')
        need(q.request_amount <= max(0 if q.state in (DECLINED, EXPIRED) and q.legs & 64 else MAX, q.clearing_amount + q.reversed_amount), 'VK5')
        for _, old in earlier:
            state, settled, legs, day, first, flags, served = old[h]
            need(q.state in LATER.get(state, (state,)), 'V18')
            if state == OPEN and q.state == EXPIRED:
                need(q.settled_s >= ends(legs, settled, day or q.first_day), 'V29')
            if state == OPEN and q.state == OPEN:
                now = sum(s.state == SERVED for _, s in of[h])
                need(q.settled_s == settled or q.settled_s > settled and q.legs & 64 and q.first_day and now > served, 'V30')
            need((not day or q.first_day == day) and (not first or q.first_number == first) and not flags & ~flagged and not legs & ~q.legs, 'VK8')
        if history:
            got = history.records.get(h, [])
            marks = {0: 1, 1: 65, 2: 193}[got[0][0]] if got else 0
            named = next((first + 1 for kind, first, _ in got if kind == 2), 0)
            need(q.legs & 129 == marks & 129 and (not marks & 64 or q.legs & 64) and q.first_number == named
                 and (marks & 64 or not q.legs & 64 or q.state in (DECLINED, *ENDED) and len(of[h]) > 1), 'VK9')
    for g in groups:
        def need(ok, name):
            if not ok:
                bad.append('%s purchase %d' % (name, g[0][0]))
        shut = any(q.legs & 8 or q.state == CLEARED and q.flags & 1 for _, q in g)
        live = [q for _, q in g if q.state == OPEN]
        if m.clean:
            need(not shut or not live, 'VK6')
            need(not live or all(q.state in (PENDING, OPEN) or q.clearing_amount + q.reversed_amount <= q.request_amount
                                 for _, q in g), 'VK7')
        if history and all(q.state not in (PENDING, DECLINED, EXPIRED) and not q.flags & 1 for _, q in g):
            need(sum(q.request_amount for _, q in g) == sum(history.records[h][0][2] for h, _ in g), 'VK10')
    return bad


def snap(m):
    slots, served = {}, {}
    for g in purchases(m):
        k = sum(q.state == SERVED for _, q in g)
        for h, q in g:
            slots[h] = q.state, q.settled_s, q.legs, q.first_day, q.first_number, q.flags, k
    return as_seven(m, lambda: seven.snap(m)) if m.R == 13 else seven.snap(m), slots
