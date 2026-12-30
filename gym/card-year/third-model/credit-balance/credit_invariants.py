"""The invariants of rules version 14 as predicates over a table of model A at a barrier: those of version 9 in the form that
credit-balance-specs.md gives them, and VC1 to VC12.

The code of version 7 (../approval-parts/parts_invariants.py) judges a table from which refunds, take-backs and payouts are taken
out. What that hides is judged here on the table itself. VC11 is computed from the records and the TICKs alone."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'refunds'))
import refunds_invariants as nine
from credit_a import DAY_NS, u

parts, MAX = nine.parts, 99_999_999


class History(nine.History):
    """Beside what version 9 keeps: the request place of every account and the take-backs of every refund, from the stream."""
    def __init__(self, m):
        super().__init__(m)
        self.place, self.taken = {}, {}

    def feed(self, r, did):
        super().feed(r, did)
        m, cat = self.m, u(r, 20, 2)
        if m.R < 14:
            return
        if r[22] == 1 and did in ('applied', 'ignored') and cat == 14:
            q = self.place.setdefault(u(r, 16, 4), [0, 0, 0, 0, 0])
            if not q[0]:
                q[:4] = 1, m.sec(u(r, 8, 8)), 0, 0
        elif r[22] == 1 and did == 'applied' and cat == 15:
            self.taken.setdefault(u(r, 16, 4), []).append((r[68], m.sec(u(r, 8, 8)), u(r, 24, 8)))
        elif r[22] == 0xFC and did == 'tick':
            S = u(r, 8, 8)
            for q in self.place.values():                   # legs, request_s, state, received_day, ended
                if q[0] and not q[2]:
                    q[2:4] = 1, (S - 1) // DAY_NS
                if q[0] and S // DAY_NS > max(q[3] + m.WAIT, m.START_DAY):
                    q[:] = 0, 0, 0, 0, q[4] + 1


def refunds(m, a):
    return [m.refund(a, k) for k in range(m.F)]


def payouts(m, a):
    return [q for q in (m.payout(a, y) for y in range(1, m.Y)) if q.state]


def tested(m, a, c, rs):
    """The amount that the due test of statement c asked for: a refund that was taken back counts like any other."""
    z = m.statement(a, c)
    old = sum(r.refund_amount - r.new_part for r in rs if r.state and r.credited_cycle == c + 1 and not r.marks & 4)
    return min(z.minimum_due, max(0, z.new_balance - old))


def hidden(m):
    """Takes refunds, take-backs and payouts out of model A's table; returns what brings them back."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        rs, led = [r for r in refunds(m, a) if r.state], m.ledger(a)
        last = min(led.cycles_closed, m.C)
        net = [0] * 256                                     # what each cycle took off the balance by these three
        for r in rs:
            net[r.credited_cycle] += r.refund_amount
            if r.state == 2:
                net[r.taken_back_cycle] -= r.refund_amount
        for q in payouts(m, a):
            net[q.cycle] -= q.amount
        asks, gone = [tested(m, a, c, rs) for c in range(last)], 0
        for c in range(last):
            z = m.statement(a, c)
            z.previous_balance += gone
            gone += net[c]
            z.new_balance += gone
            z.minimum_due = asks[c]
        led.posted_balance += sum(net)
        m.auth(a).open_to_buy -= sum(net)
    for h in range(m.P0, m.Q0):
        q = m.slot(h)
        q.last_cycle_posted = q.last_cycle = 0

    def back():
        for h, s in m.slots.items():
            s.b[:] = keep.get(h, bytes(64))
    return back


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 14:
        return nine.check(m, [e[0] for e in earlier], history)
    bad, count, w = [], m.slot_count, m.slot(0)
    closed, minimum = m.START_DAY + w.days_closed, parts.limit.life.minimum_due
    for a in range(m.A):                                    # V19 speaks of the printed minimum
        for c in range(min(m.ledger(a).cycles_closed, m.C)):
            z = m.statement(a, c)
            if z.minimum_due != minimum(z.new_balance, z.late_fee):
                bad.append('INV-030 %d %d' % (a, c))
    back = hidden(m)
    m.slot_count = m.Q0
    olds = [e[0][0] for e in earlier]
    for v in parts.check(m, [], history) + [v for v in (parts.check(m, olds, None) if olds else [])
                                            if v.split()[0] in ('VP7', 'V18', 'V29', 'V30', 'VL4', 'INV-034')]:
        name = v.split()[0]
        if name not in ('INV-030', 'range') and not v.endswith('statement'):    # those are judged above and below
            bad.append(' '.join([nine.RENAMED.get(name, name), *v.split()[1:]]))
    m.slot_count = count
    back()
    for a in range(m.A):
        led, rs, paid = m.ledger(a), refunds(m, a), payouts(m, a)
        v, limit, today = led.cycles_closed, m.auth(a).credit_limit, (w.last_settle_ns - 1) // DAY_NS

        def need(ok, name, at=''):
            if not ok:
                bad.append('%s %d %s' % (name, a, at))
        need(-(65_535 + m.F) * MAX <= led.posted_balance <= 32 * m.N * MAX + m.C * 65_535, 'range')
        for k, r in enumerate(rs):
            b, s = bytes(r.b), r.state
            need(not any(b[2:4]) and not any(b[28:48]), 'V13', k)
            need(b[0] <= 3 and s <= 2 and r.marks < 32 and r.marks & 3 != 3, 'VR1', k)
            if not b[0] & 1:
                need(not any(b[4:20]) and not s and not r.marks & ~8 and not any(b[50:]), 'VR1', k)
            else:
                need(1 <= r.refund_amount <= MAX and (r.approval_slot == 0 or r.approval_slot in range(m.P0 + a * m.N, m.P0 + (a + 1) * m.N))
                     and (s or not r.marks & ~8 and not any(b[50:])) and r.new_part <= r.refund_amount and r.credited_cycle <= v
                     and (not s or m.START_DAY - 1 <= r.credited_day <= today), 'VR1', k)
            tb = bool(r.take_back_amount)
            need(not (b[0] & 2 or r.marks & 8) or tb, 'VC7', k)
            need(r.take_back_amount <= MAX and (tb or not r.reason and not r.take_back_s), 'VC7', k)
            need(not tb or b[0] & 2 or r.marks & 8, 'VC7', k)
            if s == 2:
                need(b[0] == 3 and 1 <= r.reason <= 3 and r.take_back_amount == r.refund_amount and not r.marks & 16
                     and 0 <= r.taken_back_day - r.credited_day <= 1 and r.taken_back_day <= today
                     and r.credited_cycle <= r.taken_back_cycle <= min(v, r.credited_cycle + 1), 'VC7', k)
            else:
                need(not r.taken_back_day and not r.taken_back_cycle, 'VC7', k)
            if s:
                need(r.approval_slot or not r.marks & 3, 'VR4', k)
                c = r.credited_cycle
                need(not r.marks & 4 or 1 <= c <= m.C and r.credited_day > m.statement(a, c - 1).due_day, 'VR4', k)
                need(r.approval_slot and not r.marks & 2 or not r.new_part, 'VR3', k)
            if s == 1:
                need(not r.marks & 16 or paid, 'VC8', k)
                need(r.marks & 16 or all(q.day < r.credited_day for q in paid), 'VC8', k)
            need(not m.clean or bool(s) == b[0] & 1, 'VR6', k)
            need(not m.clean or not b[0] & 2 or s == 2, 'VC4', k)
            for old in earlier:
                b0 = old[1][m.Q0 + a * m.F + k]
                need(not b0[0] & 1 or b0[4:20] == b[4:20] and b[0] & 1, 'VR7', k)
                need(not b0[48] or s >= b0[48] and b0[50] == b[50] and b0[52:60] == b[52:60] and b0[49] & 7 == b[49] & 7
                     and not b0[49] & ~b[49], 'VR7', k)
                need(b0[48] != 2 or b0 == b, 'VC10', k)
            if history:
                first = history.first.get(m.Q0 + a * m.F + k, bytes(20))
                need(b[0] & 1 == first[0] and b[4:20] == first[4:20], 'VR8', k)
                need((not tb and not history.taken.get(m.Q0 + a * m.F + k)) or
                     (r.reason, r.take_back_s, r.take_back_amount) == history.taken.get(m.Q0 + a * m.F + k, [0])[-1], 'VC11', k)
        got = dict.fromkeys(range(v + 1), 0)
        for n in range(m.N):
            q, h = m.approval(a, n), m.P0 + a * m.N + n
            got[q.last_cycle] = got.get(q.last_cycle, 0) + q.last_cycle_posted
            need(q.last_cycle <= v and q.last_cycle_posted <= q.posted and bool(q.last_cycle_posted) == bool(q.posted), 'VR2', h)
            named = [r for r in rs if r.state == 1 and r.approval_slot == h]
            for c in {r.credited_cycle for r in named if r.credited_cycle >= q.last_cycle}:
                need(sum(r.new_part for r in named if r.credited_cycle == c) <= (q.last_cycle_posted if c == q.last_cycle else 0), 'VR3', h)
            need(sum(r.new_part for r in named) <= q.posted, 'VR3', h)
            if not q.posted:
                need(all(r.marks & 2 for r in rs if r.state and r.approval_slot == h), 'VR4', h)
            if sum(r.refund_amount for r in named) > q.posted:
                need(any(r.marks & 3 for r in named), 'VR4', h)
            for old in earlier:
                need(old[2][h] <= q.last_cycle, 'VR7', h)
        for old in earlier:
            need(all(old[3].get((a, c), bytes(m.statement(a, c).b)) == bytes(m.statement(a, c).b) for c in range(m.C)), 'V18')
        need(got[v] == led.cycle_purchases and all(got[c] <= m.statement(a, c).purchases for c in range(min(v, m.C))), 'VR2')
        if 1 <= v <= m.C and led.cycle_late_fee and w.last_settle_ns == (m.statement(a, v - 1).due_day + 1) * DAY_NS:
            need(led.posted_balance > led.cycle_late_fee, 'VR5')

        # payouts
        for y in range(m.Y):
            q = m.payout(a, y)
            b = bytes(q.b)
            if y == 0:
                need(b[0] <= 1 and b[48] <= b[0] and (b[0] or not any(b[4:8])) and (m.START_DAY - 1 <= q.received_day <= today if b[48]
                     else not any(b[52:56])) and not any(b[1:4]) and not any(b[8:48]) and not any(b[49:52]) and not any(b[60:]), 'VC1', y)
                need(not b[48] or max(q.received_day + m.WAIT, m.START_DAY) >= closed, 'VC4', y)
                need(not m.clean or b[0] == b[48], 'VC4', y)
            else:
                aged, i = y > m.asked, y - 1 if y <= m.asked else y - 1 - m.asked
                need(not any(b) or b[48] == 1 and b[49] <= (0 if aged else 1) and 1 <= q.amount <= (65_535 + m.F) * MAX
                     and q.cycle <= v and m.START_DAY <= q.day < closed and not any(b[:48]) and not b[51], 'VC1', y)
                if b[48] == 1:
                    c = q.cycle
                    need((c // m.K if aged else (q.day - m.START_DAY) // (m.WAIT + 1)) == i, 'VC2', y)
                    need((c == 0 or c > m.C or q.day > m.statement(a, c - 1).closing_day) and (c >= min(v, m.C) or q.day <= m.statement(a, c).closing_day), 'VC2', y)
                    before = m.payout(a, y - 1)
                    if i and before.state == 1:
                        need(c - before.cycle >= m.K if aged else q.day - before.day > m.WAIT, 'VC2', y)
                    if aged:
                        need(m.K - 1 <= c < v and q.day == m.statement(a, c).closing_day and m.statement(a, c).new_balance == 0
                             and all(m.statement(a, j).new_balance < 0 for j in range(c - m.K + 1, c)), 'VC3', y)
                    elif q.day == closed - 1 and w.last_settle_ns == closed * DAY_NS:     # only a cycle close came after it
                        need(led.posted_balance == min(0, limit - led.confirmed_holds) and q.marks == (led.posted_balance < 0), 'VC5', y)
            for old in earlier:
                b0 = old[4][m.Y0 + a * m.Y + y]
                need(u(b0, 56, 4) <= q.ended if y == 0 else not b0[48] or b0 == b, 'VC10', y)
            if history and y == 0:
                need([q.legs, q.request_s, q.state, q.received_day, q.ended]
                     == history.place.get(m.Y0 + a * m.Y, [0] * 5), 'VC11', y)
        if m.K and m.K <= v <= m.C and m.statement(a, v - 1).closing_day == closed - 1 and w.last_settle_ns == closed * DAY_NS and m.auth(a).status:
            need(any(m.statement(a, j).new_balance >= 0 for j in range(v - m.K, v)) or led.confirmed_holds > limit, 'VC6')
        if not w.recon_breaks:
            loose = sum(q.posted for q in (m.approval(a, n) for n in range(m.N)) if q.flags)
            fees = led.cycle_late_fee + sum(m.statement(a, c).late_fee for c in range(min(v, m.C)))
            need(led.posted_balance + led.confirmed_holds - limit <= loose + fees, 'VC9')
        need(sum(q.amount for q in paid) <= led_in(m, a, rs), 'VC12')
    return bad


def led_in(m, a, rs):
    """All that ever came in for the account: its payments and the refunds that were not taken back."""
    led = m.ledger(a)
    return (led.cycle_payments + sum(m.statement(a, c).payments for c in range(min(led.cycles_closed, m.C)))
            + sum(r.refund_amount for r in rs if r.state == 1))


def snap(m):
    if m.R < 14:
        return nine.snap(m), {}, {}, {}, {}
    back = hidden(m)
    count, m.slot_count = m.slot_count, m.Q0
    first = parts.snap(m)
    m.slot_count = count
    back()
    return (first,), {h: bytes(m.slot(h).b) for h in range(m.Q0, m.Y0)}, {h: m.slot(h).last_cycle for h in range(m.P0, m.Q0)}, {
        (a, c): bytes(m.statement(a, c).b) for a in range(m.A) for c in range(m.C) if m.statement(a, c).status}, {
        h: bytes(m.slot(h).b) for h in range(m.Y0, m.slot_count)}
