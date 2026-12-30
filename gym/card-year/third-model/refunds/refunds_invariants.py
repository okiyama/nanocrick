"""The invariants of rules version 9 as predicates over a table of model A at a barrier: those of version 7 in the form that
refunds-specs.md gives them, and VR1 to VR8.

The code of version 7 (../approval-parts/parts_invariants.py) judges a table in which the refunds are hidden: balances are what
they would be without them, and a statement's minimum is the amount that its due test asked for. What that hides is judged here
on the table itself. VR8 is computed from the records alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_invariants as parts
from refunds_a import DAY_NS, u

RENAMED = {'INV-002': 'V2', 'INV-003': 'V3', 'INV-004': 'V4', 'INV-013': 'V13', 'INV-031': 'V20', 'INV-036': 'V24', 'INV-037': 'V25'}


class History(parts.History):
    def __init__(self, m):
        super().__init__(m)
        self.first = {}

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and did in ('applied', 'ignored') and u(r, 20, 2) == 11:
            self.first.setdefault(u(r, 16, 4), (1).to_bytes(4, 'little') + r[68:72] + r[24:28]
                                  + self.m.sec(u(r, 8, 8)).to_bytes(4, 'little') + r[72:76])


def refunds(m, a):
    return [m.refund(a, k) for k in range(m.F)]


def tested(m, a, c, rs):
    """The amount that the due test of statement c asked for."""
    z = m.statement(a, c)
    old = sum(r.refund_amount - r.new_part for r in rs if r.state == 1 and r.credited_cycle == c + 1 and not r.marks & 4)
    return min(z.minimum_due, max(0, z.new_balance - old))


def hidden(m):
    """Takes the refunds out of model A's table; returns what brings them back."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        rs, led = [r for r in refunds(m, a) if r.state == 1], m.ledger(a)
        gone, last = 0, min(led.cycles_closed, m.C)
        asks = [tested(m, a, c, rs) for c in range(last)]
        for c in range(last):
            z = m.statement(a, c)
            z.previous_balance += gone
            gone += sum(r.refund_amount for r in rs if r.credited_cycle == c)
            z.new_balance += gone
        led.posted_balance += gone + sum(r.refund_amount for r in rs if r.credited_cycle >= last)
        m.auth(a).open_to_buy -= sum(r.refund_amount for r in rs)
        for c, x in enumerate(asks):
            m.statement(a, c).minimum_due = x
    for h in range(m.P0, m.Q0):
        q = m.slot(h)
        q.last_cycle_posted = q.last_cycle = 0

    def back():
        for h, s in m.slots.items():
            s.b[:] = keep.get(h, bytes(64))
    return back


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 9:
        return parts.check(m, [e[0] for e in earlier], history)
    bad, count = [], m.slot_count
    minimum = parts.limit.life.minimum_due
    for a in range(m.A):                                    # V19 speaks of the printed minimum
        for c in range(min(m.ledger(a).cycles_closed, m.C)):
            z = m.statement(a, c)
            if z.minimum_due != minimum(z.new_balance, z.late_fee):
                bad.append('INV-030 %d %d' % (a, c))
    back = hidden(m)
    m.slot_count = m.Q0
    olds = [e[0] for e in earlier]
    for v in parts.check(m, [], history) + [v for v in (parts.check(m, olds, None) if olds else [])
                                            if v.split()[0] in ('VP7', 'V18', 'V29', 'V30', 'VL4', 'INV-034')]:
        name = v.split()[0]
        if name in ('INV-030', 'range') or v.endswith('statement'):    # judged above and below
            continue
        bad.append(' '.join([RENAMED.get(name, name), *v.split()[1:]]))
    m.slot_count = count
    back()
    w = m.slot(0)
    closed = m.START_DAY + w.days_closed
    for a in range(m.A):
        led, rs = m.ledger(a), refunds(m, a)
        v = led.cycles_closed

        def need(ok, name, at=''):
            if not ok:
                bad.append('%s %d %s' % (name, a, at))
        need(-(65_535 + m.F) * 99_999_999 <= led.posted_balance <= 32 * m.N * 99_999_999 + m.C * 65_535, 'range')
        for k, r in enumerate(rs):
            b, s = bytes(r.b), r.state
            need(not any(b[1:4]) and not any(b[20:48]) and not b[51] and not any(b[60:]), 'V13', k)
            need(not any(b) if not r.legs & 1 else b[0] == 1 and 1 <= r.refund_amount <= 99_999_999
                 and (r.approval_slot == 0 or r.approval_slot in range(m.P0 + a * m.N, m.P0 + (a + 1) * m.N)) and s <= 1
                 and (s or not any(b[49:60])) and r.marks < 8 and r.marks & 3 != 3 and r.new_part <= r.refund_amount
                 and r.credited_cycle <= v and (not s or m.START_DAY - 1 <= r.credited_day <= (w.last_settle_ns - 1) // DAY_NS), 'VR1', k)
            if s:
                need(r.approval_slot or not r.marks & 3, 'VR4', k)
                c = r.credited_cycle
                need(not r.marks & 4 or 1 <= c <= m.C and r.credited_day > m.statement(a, c - 1).due_day, 'VR4', k)
                need(r.approval_slot and not r.marks & 2 or not r.new_part, 'VR3', k)
            need(not m.clean or s == r.legs, 'VR6', k)
            for old in earlier:
                b0 = old[1][m.Q0 + a * m.F + k]
                need(not b0[0] or b0[:20] == b[:20] and (not b0[48] or b0 == b), 'VR7', k)
            if history:
                need(b[:20] == history.first.get(m.Q0 + a * m.F + k, bytes(20)), 'VR8', k)
        got = dict.fromkeys(range(v + 1), 0)
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            got[q.last_cycle] = got.get(q.last_cycle, 0) + q.last_cycle_posted
            need(q.last_cycle <= v and q.last_cycle_posted <= q.posted and bool(q.last_cycle_posted) == bool(q.posted), 'VR2', h)
            named = [r for r in rs if r.state == 1 and r.approval_slot == h]
            for c in {r.credited_cycle for r in named if r.credited_cycle >= q.last_cycle}:
                need(sum(r.new_part for r in named if r.credited_cycle == c) <= (q.last_cycle_posted if c == q.last_cycle else 0), 'VR3', h)
            need(sum(r.new_part for r in named) <= q.posted, 'VR3', h)
            if named and not q.posted:
                need(all(r.marks & 2 for r in named), 'VR4', h)
            if sum(r.refund_amount for r in named) > q.posted:
                need(any(r.marks & 3 for r in named), 'VR4', h)
            for old in earlier:
                need(old[2][h] <= q.last_cycle, 'VR7', h)
        for old in earlier:
            need(all(old[3].get((a, c), bytes(m.statement(a, c).b)) == bytes(m.statement(a, c).b) for c in range(m.C)), 'V18')
        need(got[v] == led.cycle_purchases and all(got[c] <= m.statement(a, c).purchases for c in range(min(v, m.C))), 'VR2')
        if 1 <= v <= m.C and led.cycle_late_fee and w.last_settle_ns == (m.statement(a, v - 1).due_day + 1) * DAY_NS:
            need(led.posted_balance > led.cycle_late_fee, 'VR5')
    return bad


def snap(m):
    back = hidden(m) if m.R >= 9 else None
    count, m.slot_count = m.slot_count, m.Q0
    first = parts.snap(m)
    m.slot_count = count
    if back:
        back()
    return first, {h: bytes(m.slot(h).b) for h in range(m.Q0, m.slot_count)}, {h: m.slot(h).last_cycle for h in range(m.P0, m.Q0)}, {
        (a, c): bytes(m.statement(a, c).b) for a in range(m.A) for c in range(m.C) if m.statement(a, c).status}
