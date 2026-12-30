"""The invariants of rules version 7 as predicates over a table of model A at a barrier: V1 to V30 and VL1 to VL5, five of them
in the form of version 7, and VP1 to VP8.

V1 to V7, V10, V12 to V17, V19 to V26 and V28 to V30 are judged by the code of version 5 (../mid-year-rule/limit_invariants.py),
which is shown a table in which each approval looks as version 4 could have left it; what that hides is judged here on the table
itself. VP8 is computed from the records alone, a third way to say the intake of parts and reversals."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_invariants as limit
from parts_a import CLEARED, DECLINED, EXPIRED, OPEN, PENDING, REVERSED, u

MAX = 99_999_999
ENDED = CLEARED, EXPIRED, REVERSED
LATER = {PENDING: (PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED), OPEN: (OPEN, CLEARED, EXPIRED, REVERSED)}
GONE = 'INV-008', 'INV-009', 'INV-010', 'INV-016', 'INV-018', 'LIFE-007', 'LIFE-008', 'LIFE-027', 'LIFE-028', 'LIFE-030', 'LIFE-031', 'LIFE-032', 'LIFE-033', 'WIRE-110', 'WIRE-023'


class History(limit.History):
    def __init__(self, m):
        super().__init__(m)
        self.parts, self.back = {}, {}

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and did in ('applied', 'ignored'):
            app, cat = u(r, 16, 4), u(r, 20, 2)
            if cat == 4:
                self.parts.setdefault(app, []).append((r[80], u(r, 24, 8), r[81], self.m.sec(u(r, 8, 8))))
            elif cat == 8:
                self.back.setdefault(app, []).append(u(r, 24, 8))

    def approval(self, app):
        """parts, clearing_amount, clearing_s, final part, second final part, reversed_amount"""
        first = {}
        for k, x, more, s in self.parts.get(app, []):
            first.setdefault(k, (x, more, s))
        finals = sum(not more for _, more, _ in first.values())
        return (sum(1 << k for k in first), sum(x for x, _, _ in first.values()), [0, *(s for *_, s in first.values())][-1],
                finals > 0, finals > 1, max(self.back.get(app, [0])))


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 7:
        return limit.check(m, [e[0] for e in earlier], history)
    slots = {h: s for h, s in ((h, m.slot(h)) for h in range(m.P0, m.slot_count))}
    keep = {h: bytes(s.b) for h, s in slots.items()}
    for s in slots.values():
        s.b[24:32] = bytes(8)
    bad = [v for v in limit.check(m, [e[0] for e in earlier], history) if v.split()[0] not in GONE or v.endswith('statement')]
    for h, s in slots.items():
        s.b[:] = keep[h]
    for a in range(m.A):
        led = m.ledger(a)
        if not -65_535 * MAX <= led.posted_balance <= 32 * m.N * MAX + m.C * 65_535 or not 0 <= led.confirmed_holds <= m.N * MAX:
            bad.append('range %d' % a)
    for h, q in slots.items():
        def need(ok, name):
            if not ok:
                bad.append('%s %d state %d' % (name, h, q.state))
        stands, flagged, c = max(0, q.request_amount - q.reversed_amount), q.flags, bin(q.parts).count('1')
        need(q.state <= REVERSED, 'state')
        need(flagged < 8, 'flags')
        need(not q.legs & 0b11000100, 'legs')
        need((q.hold != 0) == (q.state == OPEN) and (q.state != OPEN or q.legs & 1 and q.response == 1 and not flagged
             and q.hold + q.posted <= q.request_amount), 'V8')
        need(q.posted <= q.clearing_amount and (q.state != CLEARED or q.posted) and (q.state != PENDING or not q.posted), 'V9')
        need(q.state != DECLINED or q.legs & 1 and q.response > 1 and (q.posted != 0) == bool(flagged & 1), 'V10')
        need(not flagged & 2 or q.state in ENDED and q.response == 1 and not flagged & 1 and q.posted > stands, 'V11')
        need(not flagged & 4 or q.state in ENDED and q.posted, 'V27')
        need(q.state != EXPIRED or q.legs & 1 and q.response == 1 and not flagged & 1, 'V28')
        need(c <= q.clearing_amount <= c * MAX and bool(q.legs & 2) == (c > 0) and (not q.legs & 8 or q.legs & 2)
             and (not q.legs & 16 or q.legs & 8 and c >= 2) and bool(q.legs & 32) == (q.reversed_amount != 0), 'VP1')
        need(q.state != REVERSED or q.legs & 1 and q.response == 1 and q.reversed_amount >= q.request_amount
             and flagged == (6 if q.posted else 0), 'VP2')
        need(q.state != CLEARED or flagged & 1 or q.legs & 8 or q.posted >= stands, 'VP3')
        if m.clean:
            need((q.posted != 0) == bool(q.legs & 2) and not (q.state == PENDING and q.legs & 1 and q.response), 'V16')
            need(q.state != OPEN or not q.legs & 8 and q.hold == q.request_amount - q.reversed_amount - q.posted, 'VP4')
            need(q.posted == q.clearing_amount, 'VP5')
            need(q.state not in ENDED or flagged & 1 or q.posted <= stands or flagged & 2, 'VP6')
        for _, old in earlier:
            state, settled, *rest = old[h]
            need(q.state in LATER.get(state, (state,)), 'V18')
            need(not (state == OPEN and q.state == EXPIRED) or q.settled_s - settled >= m.HOLD * 86_400, 'V29')
            need(not (state == OPEN and q.state == OPEN) or q.settled_s == settled, 'V30')
            legs, parts, flags, claimed, back, posted = rest
            need(not (legs & ~q.legs or parts & ~q.parts or flags & ~flagged) and q.clearing_amount >= claimed
                 and q.reversed_amount >= back and q.posted >= posted and (q.clearing_amount == claimed or q.parts != parts), 'VP7')
        if history:
            need((q.parts, q.clearing_amount, q.clearing_s, bool(q.legs & 8), bool(q.legs & 16), q.reversed_amount)
                 == history.approval(h), 'VP8')
    return bad


def snap(m):
    return limit.snap(m), {h: (q.state, q.settled_s, q.legs, q.parts, q.flags, q.clearing_amount, q.reversed_amount, q.posted)
                           for h, q in ((h, m.slot(h)) for h in range(m.P0, m.slot_count))}
