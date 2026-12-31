"""The invariants of rules version 19 as predicates over a table of model A at a barrier: those of version 9 on the table without
the banks, and VQ1 to VQ9.

The code of version 9 (../refunds/refunds_invariants.py) is shown a table without PARTY slots, without the number on an approval
and without the mark on a refund. What that hides is judged here on the table itself. VQ8 and VQ9 are computed
from the records."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_invariants as nine
from acquirers_a import AT, DAY_NS, u

NO_APPROVAL = 1


class History(nine.History):
    """Besides version 9's: of each approval, in which effective window its AUTH_RECORD and its first part came, and whether its first
    AUTH_DECIDE had a route; the first refund's mark."""

    def __init__(self, m):
        super().__init__(m)
        self.window, self.record, self.part, self.mark, self.merchant, self.route = 0, {}, {}, {}, {}, {}

    def feed(self, r, did):
        super().feed(r, did)
        if did == 'tick':
            self.window += 1
        if self.m.R < 19 or r[22] != 1 or did.startswith(('dead', 'after')):
            return
        kind, h = u(r, 20, 2), u(r, 16, 4)
        if kind == 2:
            right = u(r, 78, 2) == 1 + (h - 1) % self.m.I and u(r, AT, 2) == self.m.bank_of(u(r, 72, 4))
            self.route.setdefault(u(r, 68, 4), right)
        elif kind == 3 and h not in self.record:
            self.record[h], self.merchant[h] = self.window, u(r, 72, 4)
        elif kind == 4:
            self.part.setdefault(h, self.window)
        elif kind == 11:
            self.mark.setdefault(h, int(u(r, AT, 2) != self.m.bank_of(u(r, 72, 4))))

    def bank(self, h):
        """The bank that the first posting of approval h names, 0 before it."""
        at = self.part.get(h)
        if at is None or at == self.window:                 # nothing claimed, or no step since
            return 0
        return self.m.bank_of(self.merchant[h]) if self.record.get(h, self.window) <= at else self.m.Q + 1


def bare(m):
    """Takes the banks out of model A's table; returns what brings them back."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    count, m.slot_count, R, m.R = m.slot_count, m.Y0, m.R, 9
    for h in range(m.P0, m.Q0):
        if h in m.slots:
            m.slots[h].acquirer = 0
    for h in range(m.Q0, m.Y0):
        if h in m.slots:
            m.slots[h].wrong_bank *= not m.slots[h].legs      # of a slot that is not received every byte is judged there

    def back():
        m.slot_count, m.R = count, R
        for h, s in m.slots.items():
            s.b[:] = keep.get(h, bytes(64))
    return back


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 19:
        return nine.check(m, [e[0] for e in earlier], history)
    back = bare(m)
    bad = nine.check(m, [e[0] for e in earlier], history)
    back()

    def need(ok, name, at=''):
        if not ok:
            bad.append('%s %s' % (name, at))
    closed = m.slot(0).days_closed
    owed, claims = [0] * (m.Q + 2), [0] * (m.I + 1)
    for a in range(m.A):
        i, auth = 1 + a % m.I, m.slot(1 + a)
        first = m.P0 + a * m.N
        approved = {first + auth.window_base + e for e in range(16) if auth.decision_log >> 4 * e & 15 == 1}
        approved |= {first + n for n in range(m.N) if m.slot(first + n).response == 1}
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            bank = q.acquirer
            need((bank != 0) == (q.posted != 0) and bank <= m.Q + 1, 'VQ1', h)
            if 1 <= bank <= m.Q:
                need(q.legs & 1 and bank == m.bank_of(q.merchant), 'VQ2', h)
            if bank == m.Q + 1:
                need(q.flags & NO_APPROVAL, 'VQ2', h)
            if bank <= m.Q + 1:
                owed[bank] += q.posted
            claims[i] -= q.posted
            for old in earlier:
                need(old[1][h] in (0, bank), 'VQ7', h)
            if history:
                need(bank == history.bank(h), 'VQ8', h)
                need(h not in approved or history.route.get(h), 'VQ9', h)
        for k in range(m.F):
            r, h = m.refund(a, k), m.Q0 + a * m.F + k
            need(r.wrong_bank <= 1, 'V13', h)
            if r.state == 1:
                owed[m.bank_of(r.merchant)] -= r.refund_amount
                claims[i] += r.refund_amount
            for old in earlier:
                need(not old[1][h][0] or old[1][h][1] == r.wrong_bank, 'VQ7', h)
            if history:
                need(r.wrong_bank == history.mark.get(h, 0), 'VQ8', h)
    ps = m.parties()
    for q in range(1, m.Q + 2):
        need(m.acquirer(q).position == owed[q], 'VQ3', 'acquirer %d' % q)
    for i in range(1, m.I + 1):
        need(m.issuer(i).position == claims[i], 'VQ4', 'issuer %d' % i)
    for f in 'position', 'day_net', 'last_net':
        need(sum(getattr(p, f) for p in ps) == 0, 'VQ5', f)
    for k, p in enumerate(ps):
        h = m.Y0 + k
        need(not any(p.b[28:]), 'V13', h)
        need(p.last_day == (m.START_DAY + closed - 1 if closed else 0) and (closed or not p.last_net), 'VQ6', h)
        need(closed or p.day_net == p.position, 'VQ6', h)
        need(closed != 1 or p.position == p.last_net + p.day_net, 'VQ6', h)
        need(not closed or m.slot(0).last_settle_ns % (86_400 * 10**9) or not p.day_net, 'VQ6', h)
        for old in earlier:
            days, (pos, net, last) = closed - old[2], old[1][h]
            if days == 0:
                need(p.position - pos == p.day_net - net and p.last_net == last, 'VQ7', h)
            elif days == 1:
                need(p.position - pos == p.last_net - net + p.day_net, 'VQ7', h)
    return bad


def snap(m):
    if m.R < 19:
        return nine.snap(m), {}, 0
    back = bare(m)
    first = nine.snap(m)
    back()
    own = {h: m.slot(h).acquirer for h in range(m.P0, m.Q0)}
    own.update({h: (m.slot(h).legs, m.slot(h).wrong_bank) for h in range(m.Q0, m.Y0)})
    own.update({h: (m.slot(h).position, m.slot(h).day_net, m.slot(h).last_net) for h in range(m.Y0, m.slot_count)})
    return first, own, m.slot(0).days_closed
