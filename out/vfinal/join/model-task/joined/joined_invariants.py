"""V1 to V30, VL1 to VL5, VS1 to VS6 and VP1 to VP8 as predicates over a table of joined model A at a barrier.

Below version 7 this is the checker of a changed year (../year-change/change_invariants.py). At version 7 that checker judges
everything whose form does not change, on a table without bytes 24 to 31 of the APPROVAL slots. The lines on one approval are judged
here, in the words of approval-parts-specs.md and stand-in-specs.md, where an approval by the network can have a hold, be over-cleared,
expired or reversed once it is advised."""
import os
import sys
sys.path[:0] = [os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', d) for d in ('approval-parts', 'year-change', 'stand-in')]
import change_invariants as year
import parts_invariants as parts
from joined_a import AFTER_END, CLEARED, DECLINED, EXPIRED, NO_APPROVAL, OPEN, OVER_CLEARED, PENDING, REVERSED, u

MAX = 99_999_999
ENDED = CLEARED, EXPIRED, REVERSED
RECORDED, TAKEN, ADVISED, FINAL, SECOND_FINAL, BACK = 1, 2, 4, 8, 16, 32
HERE_INSTEAD = {*parts.GONE, 'V8', 'V10', 'V11', 'V16', 'V29', 'STANDIN-085'}    # what the checkers of versions 4 to 6 say of an approval


class History(year.History, parts.History):
    """What the ingress says of limits, of the network's answers and of parts and reversals, and which approvals have every part in
    the place that LIFE-112 asks for."""
    def __init__(self, m):
        super().__init__(m)
        self.astray = set()

    def feed(self, r, did):
        super().feed(r, did)
        if self.m.R >= 7 and r[22] == 1 and u(r, 20, 2) == 4 and did in ('applied', 'ignored'):
            h = u(r, 16, 4)
            q = self.m.slot(h)
            if h not in self.out or not q.legs & RECORDED or q.state in ENDED and not q.flags & NO_APPROVAL:
                self.astray.add(h)


def check(m, earlier=(), history=None, regular=False):
    """Names of violated lines. earlier: snapshots (snap) of earlier barriers. regular: the stream is well formed (VS4, VS5)."""
    if m.R < 7:
        return year.check(m, [e[0] for e in earlier], history, regular)
    slots = {h: m.slot(h) for h in range(m.P0, m.slot_count)}
    keep = {h: bytes(s.b[24:32]) for h, s in slots.items()}
    for s in slots.values():
        s.b[24:32] = bytes(8)
    bad = [v for v in year.check(m, [e[0] for e in earlier], history, regular)
           if v.split()[0] not in HERE_INSTEAD or v.endswith('statement')]
    for h, s in slots.items():
        s.b[24:32] = keep[h]
    for a in range(m.A):                                    # LIFE-059
        led = m.ledger(a)
        if not -65_535 * MAX <= led.posted_balance <= 32 * m.N * MAX + m.C * 65_535 or not 0 <= led.confirmed_holds <= m.N * MAX:
            bad.append('range %d' % a)
    for h, q in slots.items():
        def need(ok, name):
            if not ok:
                bad.append('%s %d state %d response %d' % (name, h, q.state, q.response))
        f, legs, c = q.flags, q.legs, bin(q.parts).count('1')
        stands = max(0, q.request_amount - q.reversed_amount)
        known = q.response == 1 or q.response == 6 and legs & ADVISED != 0       # the issuer approved it, or was told of it
        given = legs & RECORDED != 0 and known
        need(q.state <= REVERSED, 'LIFE-057')
        need(f < 8, 'LIFE-008')
        need(legs < 64, 'LIFE-056')
        need((q.hold != 0) == (q.state == OPEN) and (q.state != OPEN or given and not f and q.hold + q.posted <= q.request_amount), 'V8')
        need(q.posted <= q.clearing_amount and (q.state != CLEARED or q.posted) and (q.state != PENDING or not q.posted), 'V9')
        need(q.state != DECLINED or legs & RECORDED and q.response not in (0, 1, 6) and (q.posted != 0) == bool(f & NO_APPROVAL), 'V10')
        need(not f & OVER_CLEARED or q.state in ENDED and given and not f & NO_APPROVAL and q.posted > stands, 'V11')
        need(not f & AFTER_END or q.state in ENDED and q.posted, 'V27')
        need(q.state != EXPIRED or given and not q.hold and not f & NO_APPROVAL, 'V28')
        need(c <= q.clearing_amount <= c * MAX and bool(legs & TAKEN) == (c > 0) and (not legs & FINAL or legs & TAKEN)
             and (not legs & SECOND_FINAL or legs & FINAL and c >= 2) and bool(legs & BACK) == (q.reversed_amount != 0), 'VP1')
        need(q.state != REVERSED or given and q.reversed_amount >= q.request_amount and f == (AFTER_END | OVER_CLEARED if q.posted else 0), 'VP2')
        need(q.state != CLEARED or f & NO_APPROVAL or legs & FINAL or q.posted >= stands, 'VP3')
        if m.clean:
            waits = q.response == 6 and not legs & ADVISED
            need((q.posted != 0) == bool(legs & TAKEN) and not (q.state == PENDING and legs & RECORDED and q.response and not waits), 'V16')
            need(q.state != OPEN or not legs & FINAL and q.hold == q.request_amount - q.reversed_amount - q.posted, 'VP4')
            need(q.posted == q.clearing_amount, 'VP5')
            need(q.state not in ENDED or f & NO_APPROVAL or q.posted <= stands or f & OVER_CLEARED, 'VP6')
        for _, old in earlier:
            state, settled, *rest = old[h]
            need(q.state in parts.LATER.get(state, (state,)), 'V18')
            need(not (state == OPEN and q.state == EXPIRED) or q.settled_s - settled >= m.HOLD * 86_400, 'V29')
            need(not (state == OPEN and q.state == OPEN) or q.settled_s == settled, 'V30')
            was, had, flags, claimed, back, posted = rest
            need(not (was & ~legs or had & ~q.parts or flags & ~f) and q.clearing_amount >= claimed
                 and q.reversed_amount >= back and q.posted >= posted and (q.clearing_amount == claimed or q.parts != had), 'VP7')
        if history:
            need((q.parts, q.clearing_amount, q.clearing_s, bool(legs & FINAL), bool(legs & SECOND_FINAL), q.reversed_amount)
                 == history.approval(h), 'VP8')
            if h not in history.astray and q.clearing_amount + q.reversed_amount <= q.request_amount:
                need(f == 0 or q.response == 6 and f in (1, 5), 'LIFE-112')
    return bad


def snap(m):
    return year.snap(m), parts.snap(m)[1]
