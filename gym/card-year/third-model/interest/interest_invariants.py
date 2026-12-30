"""The invariants of rules version 8 as predicates over a table of model A at a barrier: V1 to V30, VL1 to VL5 and VP1 to VP8,
some of them in the form of version 8, and VI1 to VI6.

Version 7's code (../approval-parts/parts_invariants.py) judges a table from which the interest is taken out: every balance less
the interest charged up to it, bit 0 of `flags` alone, zeros in the bytes that version 8 claims. What that hides is judged here
on the table itself. VI5 is a third way to say interest: no running sum, no mark read from LEDGER, but every part, payment, fee
and charge of the ingress with the days on which it was owed."""
import os
import sys
from fractions import Fraction
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_invariants as parts
from interest_a import DAY_NS, interest, minimum8, u

GONE = 'INV-030', 'WIRE-023'                                # V19 and the bound of the posted balance have a form of their own


class History(parts.History):
    """What the ingress says, with the settlement step that took each thing in."""
    def __init__(self, m):
        super().__init__(m)
        self.steps, self.opened, self.owed, self.paid = [], {}, {}, {}
        self.offered, self.seen, self.waiting = {}, {}, []

    def feed(self, r, did):
        super().feed(r, did)
        m = self.m
        if did == 'tick':
            S, p = u(r, 8, 8), self.steps[-1][1] if self.steps else m.START_NS
            self.steps.append((p, S))
            for kind, a, x in self.waiting:
                if kind == 'open':
                    self.opened[a] = p // DAY_NS            # the first day this step closes, if it closes one
                elif kind == 'part':
                    self.owed.setdefault(a, []).append((len(self.steps) - 1, (S - 1) // DAY_NS, x))
                else:
                    self.paid.setdefault(a, []).append((len(self.steps) - 1, p // DAY_NS, x))
            self.waiting = []
        elif r[22] == 1 and did.startswith(('applied', 'ignored', 'code', 'unlogged')):
            cat, x = u(r, 20, 2), u(r, 24, 8)
            if cat == 1 and u(r, 16, 4) - 1 not in self.seen:
                self.seen[u(r, 16, 4) - 1] = 1
                self.waiting.append(('open', u(r, 16, 4) - 1, 0))
            elif cat == 4 and (u(r, 16, 4), r[80]) not in self.seen:
                self.seen[u(r, 16, 4), r[80]] = 1
                self.waiting.append(('part', (u(r, 16, 4) - m.P0) // m.N, x))
            elif cat == 5:
                a, n = u(r, 64, 4) - 1, u(r, 68, 2)
                had = self.offered.setdefault(a, set())
                if n not in had and n >= max(had, default=-1) - 5:
                    self.waiting.append(('pay', a, x))
                had.add(n)

    def sums(self, a, charged):
        """[interest_sum of each cut statement], and of LEDGER, item by item; `charged` gives the interest of a statement."""
        m, k = self.m, min(self.m.ledger(a).cycles_closed, self.m.C)
        st = [m.statement(a, c) for c in range(k)]
        end = self.steps[-1][1] // DAY_NS - 1 if self.steps else m.START_DAY - 1
        open_from = self.opened.get(a, 10**9)
        owed, paid = self.owed.get(a, []), self.paid.get(a, [])
        fees = [(st[c - 1].due_day, st[c].late_fee) for c in range(1, k)]
        if k:
            fees.append((st[-1].due_day, m.ledger(a).cycle_late_fee))
        costs = [(t.closing_day, charged(c)) for c, t in enumerate(st)]

        def balance(d):                                     # what the account owes on day d
            return max(0, sum(x for _, q, x in owed if q <= d) - sum(x for _, q, x in paid if q <= d)
                       + sum(f for q, f in fees if q < d) + sum(i for q, i in costs if q < d))
        out, last_failed = [], False
        for c in range(k + 1):
            last = st[c].closing_day if c < k else end
            z = st[c - 1] if c else None
            days = range(max(open_from, z.closing_day + 1 if z else m.START_DAY), last + 1)
            cut = next((i for i, (p, S) in enumerate(self.steps) if p // DAY_NS <= z.closing_day < S // DAY_NS), None) if z else -1

            def new(d):                                     # the purchases of steps after the one that cut z
                return sum(x for i, q, x in owed if i > cut and q <= d)
            unpaid = z.new_balance - sum(x for i, q, x in paid if i > cut and q <= z.due_day) if z else 0
            failed = bool(z) and z.due_day <= last and unpaid > 0
            if last_failed:
                total = sum(balance(d) for d in days)
            elif failed:
                total = (z.due_day + 1 - z.cut_day) * unpaid + sum(new(d) if d <= z.due_day else balance(d) for d in days)
            else:
                total = 0 if c < k else sum(new(d) for d in days)
            out.append(total)
            last_failed = failed
        return out


def without_interest(m):
    """Takes the interest out of the table; gives back what puts it in again."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        s, led, so_far = m.auth(a), m.ledger(a), 0
        rate, s.rate = s.rate, 0
        for c in range(min(led.cycles_closed, m.C)):
            t = m.statement(a, c)
            t.previous_balance -= so_far
            so_far += interest(t.interest_sum, rate)
            t.new_balance -= so_far
            t.interest_sum = 0
            t.flags &= ~2
        s.open_to_buy += so_far
        led.posted_balance -= so_far
        led.interest_sum = led.grace = 0
    return keep


def put_back(m, keep):
    for h, s in m.slots.items():
        s.b[:] = keep.get(h, bytes(64))


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 8:
        return parts.check(m, [e[0] for e in earlier], history)
    for a in range(m.A):                                    # the slots that the masked table may touch exist before it is made
        for c in range(m.C):
            m.statement(a, c)
    keep = without_interest(m)
    bad = [v for v in parts.check(m, [e[0] for e in earlier], history) if v.split()[0] not in GONE]
    put_back(m, keep)
    days = m.START_DAY + m.slot(0).days_closed

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))
    for a in range(m.A):
        s, led = m.auth(a), m.ledger(a)
        k = min(led.cycles_closed, m.C)
        st = [m.statement(a, c) for c in range(k)]
        i = [interest(t.interest_sum, s.rate) for t in st]
        need(-65_535 * 99_999_999 <= led.posted_balance < 2**58 and led.interest_sum < 2**63, 'WIRE-023', a)
        need(led.interest_sum >= 0, 'VI1', a)
        need(led.grace < 4 and (k or not led.grace) and (not k or (led.grace & 1) == st[-1].flags >> 1), 'VI2', a)
        need(not led.past_due or led.grace & 2, 'VI3', a)
        need(s.rate <= 10_000 and (s.status or not s.rate), 'VI4', a)
        if k:
            z = st[-1]
            over, less = z.due_day < days, led.cycle_payments < z.new_balance
            need(not led.grace & 2 or over and z.new_balance > 0, 'VI2', a)
            need(led.grace & 2 or not (over and less), 'VI2', a)
            if m.slot(0).last_settle_ns == (z.due_day + 1) * DAY_NS:
                need(bool(led.grace & 2) == less, 'VI2', a)
        for c, t in enumerate(st):
            free = not t.flags & 2 and not (c and st[c - 1].flags & 2)
            need(t.interest_sum >= 0 and not (free and t.interest_sum), 'VI1', (a, c))
            need(t.flags < 4 and (c or not t.flags & 2), 'VI2', (a, c))
            need(not t.flags & 1 or t.flags & 2, 'VI3', (a, c))
            need(t.minimum_due == minimum8(t.new_balance, t.late_fee, i[c]), 'INV-030', (a, c))
            if c:
                z = st[c - 1]
                over = z.due_day < t.closing_day
                need(not t.flags & 2 or over and z.new_balance > 0, 'VI2', (a, c))
                need(t.flags & 2 or not (over and t.payments < z.new_balance), 'VI2', (a, c))
        if history and history.steps:
            want = history.sums(a, lambda c: Fraction(st[c].interest_sum * s.rate, 3_650_000).__floor__())
            need(led.interest_sum == want[-1], 'VI5', a)
            for c, t in enumerate(st):
                need(t.interest_sum == want[c], 'VI5', (a, c))
        for _, old in earlier:
            closed, grace = old[a]
            need(closed != led.cycles_closed or not grace & 2 or led.grace & 2, 'VI6', a)
    return bad


def snap(m):
    if m.R < 8:
        return parts.snap(m), None
    for a in range(m.A):
        for c in range(m.C):
            m.statement(a, c)
    marks = [(m.ledger(a).cycles_closed, m.ledger(a).grace) for a in range(m.A)]
    keep = without_interest(m)
    got = parts.snap(m)
    put_back(m, keep)
    return got, marks
