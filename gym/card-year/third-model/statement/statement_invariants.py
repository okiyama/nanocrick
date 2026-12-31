"""The invariants of the complete statement as predicates over a table of model A at a barrier: those of version 8, some of them
in the form of this version, and VM1 to VM11.

Version 8's code (../interest/interest_invariants.py) judges a table into which everything that was given back is put back; what
that hides, and what this version changes, is judged here on the table itself. A test that was made is judged exactly as long as
no correction was applied after it; a later one has changed what the table says of it. The judgement from the table is model A's
`judge`. What it says is counted again from the ingress, payment by payment and day by day, in `recount`: that is VI5 and VM7."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_invariants as before
from statement_a import CORRECTION, DAY_NS, FELL, MAX, R_STATEMENT, WAIVED, WAIVER, interest, minimum8, notices, u

GONE = 'INV-030', 'INV-031', 'INV-036', 'INV-037', 'VI2', 'VI3', 'VI5', 'VI6'     # judged here in the form of this version


class History(before.History):
    """The ingress of version 8 and the records of kind 22, with the step that took each one in."""
    def __init__(self, m):
        super().__init__(m)
        self.asks, self.idle = {}, False

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and did in ('applied', 'ignored') and u(r, 20, 2) == 22:
            a, j = divmod(u(r, 16, 4) - self.m.Q0, self.m.C)
            self.asks.setdefault((a, j, r[68]), (len(self.steps), u(r, 24, 8), u(r, 72, 4), u(r, 76, 4)))    # taken by the step with this index

    def sums(self, a, charged):
        if self.m.R < R_STATEMENT:
            return super().sums(a, charged)
        return [0] * (self.m.C + 1)                         # not asked: `recount` stands in its place

    def cut(self, z):
        return next((i for i, (p, S) in enumerate(self.steps) if p // DAY_NS <= z.closing_day < S // DAY_NS), None) if z else -1

    def counted(self, a, z):
        """The payments that the due test of statement z found."""
        return sum(x for i, q, x in self.paid.get(a, []) if i > self.cut(z) and q <= z.due_day)

    def recount(self, a, got):
        """[(sum of the cycle after each cut statement by the right book, whether it has to be met to the cent)], day by day."""
        m, k = self.m, min(self.m.ledger(a).cycles_closed, self.m.C)
        st, pg = [m.statement(a, c) for c in range(k)], [m.page(a, c) for c in range(k)]
        end, owed = self.steps[-1][1] // DAY_NS - 1, self.owed.get(a, [])
        paid, exact = [(q, x) for _, q, x in self.paid.get(a, [])], True
        for g in pg:
            if g.corrected_day:                             # the payment leaves the day on which it entered
                x = g.asked % WAIVED
                exact &= any(q == g.entered_day and y == x for q, y in paid)
                paid += [(g.entered_day, -x), (g.right_day, x)]

        def balance(d, fees, billed, back=0):
            return sum(x for _, q, x in owed if q <= d) - sum(x for q, x in paid if q <= d) - back \
                + sum(f for f, z, g in zip(fees, st, pg) if z.due_day < d and not 0 < g.waived_day <= d) + sum(i for i, z in zip(billed, st) if z.closing_day < d)
        out = []
        for c in range(1, k + 1):
            z, last = st[c - 1], st[c].closing_day if c < k else end
            days, cut = range(z.closing_day + 1, last + 1), self.cut(z)
            right = {d: balance(d, got.kept, got.interest) for d in days}
            exact &= min(right.values(), default=0) >= 0
            new = lambda d: sum(x for i, q, x in owed if i > cut and q <= d)
            late = sum(new(d) if d <= z.due_day else max(0, right[d]) for d in days)
            if c > 1 and got.lost[c - 2]:
                total = sum(max(0, x) for x in right.values())
            elif got.lost[c - 1]:
                unpaid = got.balance[c - 1] - sum(x for q, x in paid if z.closing_day < q <= z.due_day)
                total = late + (z.due_day + 1 - z.cut_day) * unpaid
            else:
                total = 0 if c < k else sum(new(d) for d in days)
            out.append((total, late, exact))
        return out

    def places(self, a):
        """What the records say of each place: (asked, its two days, the day of the waiver, of the correction)."""
        m, n = self.m, self.m.ledger(a).cycles_closed
        st, today = [m.statement(a, c) for c in range(n)], self.steps[-1][1] // DAY_NS if self.steps else 0
        out = []

        def comes(step, day):                               # the day from which what `step` takes in and what `day` allows counts
            if step >= len(self.steps) or day > today:
                return 0
            i = next(i for i, (p, S) in enumerate(self.steps) if i >= step and S // DAY_NS >= day)
            return max(day, self.steps[i][0] // DAY_NS if i == step else 0)
        for j in range(m.C):
            w, c = self.asks.get((a, j, WAIVER)), self.asks.get((a, j, CORRECTION))
            fee = (st[j + 1].late_fee if j + 1 < n else m.ledger(a).cycle_late_fee) if j < n else 0
            out.append(((w is not None) * WAIVED + (c[1] if c else 0), *(c[2:] if c else (0, 0)), comes(w[0], st[j].due_day + 1) if w and fee else 0,
                        comes(c[0], max(st[j].due_day + 1, c[3])) if c and j < n else 0))
        return out


def given(g, by):
    return g.waived * (0 < g.waived_day <= by) + (g.fees_back + g.interest_back) * (0 < g.corrected_day <= by)


def put_back(m):
    """Puts everything that was given back into the balances again; -> what restores the table."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        n, prev = min(m.ledger(a).cycles_closed, m.C), 0
        for c in range(n):
            t = m.statement(a, c)
            back = sum(given(m.page(a, j), t.closing_day) for j in range(n))
            t.new_balance += back
            t.previous_balance += prev
            prev = back
        back = sum(given(m.page(a, j), 2**32) for j in range(n))
        m.ledger(a).posted_balance += back
        m.auth(a).open_to_buy -= back
    m.slot_count, whole = m.Q0, m.slot_count
    return keep, whole


def restore(m, was):
    m.slot_count = was[1]
    before.put_back(m, was[0])


def touch(m):
    for h in range(m.slot_count):
        m.slot(h)


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < R_STATEMENT:
        return before.check(m, earlier, history)
    touch(m)
    was = put_back(m)
    bad = [v for v in before.check(m, [e[0] for e in earlier], history) if v.split()[0] not in GONE]
    restore(m, was)
    today = m.START_DAY + m.slot(0).days_closed

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))
    for a in range(m.A):
        led, rate = m.ledger(a), m.auth(a).rate
        n = min(led.cycles_closed, m.C)
        st, pg = [m.statement(a, c) for c in range(n)], [m.page(a, c) for c in range(m.C)]
        now, last = m.judge(a), max((g.corrected_day for g in pg), default=0)    # last: the day of the last correction
        fee, billed = now.fee, [interest(t.interest_sum, rate) for t in st]
        need(sum(g.waived + g.fees_back for g in pg) == sum(f if g.waived_day else f - k for f, k, g in zip(fee, now.kept, pg)), 'VM1', a)
        need(sum(g.interest_back for g in pg) == sum(billed) - sum(now.interest), 'VM2', a)
        for c, g in enumerate(pg):
            at, amount = (a, c), g.asked % WAIVED
            need(bool(amount) == bool(g.right_day) == bool(g.entered_day) and amount <= MAX and g.right_day <= g.entered_day - bool(amount)
                 and (amount or not g.corrected_day) and (g.asked & WAIVED or not g.waived_day)
                 and (g.waived_day or not g.waived) and (g.corrected_day or not g.fees_back and not g.interest_back), 'VM3', at)
            need(c < n or not any(g.b[8:]), 'VM10', at)
            if c >= n:
                continue
            z, due, cut_next = st[c], st[c].due_day, c + 1 < n
            need(not g.waived_day or 0 < fee[c] and g.waived <= fee[c], 'VM5', at)
            need((not g.waived_day or due < g.waived_day <= today) and (not g.corrected_day or max(due + 1, g.entered_day) <= g.corrected_day <= today), 'VM3', at)
            if m.clean and due < today:
                need(not amount or g.corrected_day or g.entered_day > today, 'VM4', at)
                need(not g.asked & WAIVED or g.waived_day or not fee[c], 'VM4', at)
            need((g.months >= FELL) == (fee[c] > 0 and now.kept[c] == 0), 'VM1', at)
            stand = [0 if c and 0 < pg[c - 1].waived_day <= z.closing_day else x[c - 1] if c else 0 for x in (now.kept, fee)]
            low, high = (minimum8(z.new_balance, x, billed[c]) for x in stand)
            need(low <= z.minimum_due <= high and (last > z.closing_day or z.minimum_due == low), 'INV-030', at)
            need((g.months % FELL, g.months_cost, g.payment_36) == notices(z.new_balance, z.minimum_due, rate), 'VM8', at)
            past, charged, lost = (st[c + 1].flags & 1, st[c + 1].late_fee, st[c + 1].flags >> 1) if cut_next else (led.past_due, led.cycle_late_fee, led.grace >> 1)
            if not m.tested(a, c):
                need(not past, 'INV-031', at), need(not charged, 'INV-037', at), need(not lost, 'VI2', at), need(not g.counted, 'VM6', at)
                continue
            need(past or not charged, 'INV-036' if cut_next else 'INV-037', at)
            need(0 <= g.counted <= (st[c + 1].payments if cut_next else led.cycle_payments), 'VM6', at)
            if last <= due:                                 # no correction since the test: what it had to find is what is found now
                need(past == (now.count[c] < now.required[c]), 'INV-031', at)
                amount = m.REPEAT if any(now.kept[max(0, c - 6):c]) else m.FIRST
                need(charged == (min(amount, now.required[c]) if past else 0), 'INV-036' if cut_next else 'INV-037', at)
                late = now.shown[c] < z.new_balance and now.total[c] >= now.balance[c]    # a payment after the due day has met what was asked for less
                need(lost == (now.count[c] < now.balance[c] and not late), 'VI2', at), need(not past or lost or late, 'VI3', at)
            if cut_next:
                need(0 <= g.day_sum <= st[c + 1].interest_sum and (last > st[c + 1].closing_day or g.day_sum == st[c + 1].interest_sum), 'VM11', at)
        need(not (n and st[0].flags) and (n or not led.past_due and not led.grace and not led.cycle_late_fee), 'VI2', a)
        need(led.grace == (2 * now.lost[-1] + (n > 1 and now.lost[-2]) if n else 0), 'VI2', a)
        for c in range(n):                                  # a cycle that kept grace has no sum, the running one that of its purchases
            free, total = not now.lost[c] and not (c and now.lost[c - 1]), pg[c].day_sum if c + 1 < n else led.interest_sum
            need(pg[c].late_sum >= 0 and (not free or total == (0 if c + 1 < n else pg[c].day_sum)), 'VM11', (a, c))
            if now.lost[c] and not (c and now.lost[c - 1]):
                want = pg[c].late_sum + (now.balance[c] - now.count[c]) * (st[c].due_day + 1 - st[c].cut_day)
                need(total <= want and (last or total == want), 'VM11', (a, c))
        if history and history.steps:
            for c, row in enumerate(history.places(a)):
                g = pg[c]
                need((g.asked, g.right_day, g.entered_day, g.waived_day, g.corrected_day) == row, 'VM7', (a, c))
                need(c >= n or g.counted == (history.counted(a, st[c]) if m.tested(a, c) else 0), 'VM7', (a, c))
            for c, (total, late, exact) in enumerate(history.recount(a, now)):
                is_, by = pg[c].day_sum if c + 1 < n else led.interest_sum, pg[c].late_sum
                need((is_, by) == (total, late) if exact or not last else is_ <= total and by <= late, 'VI5', (a, c))
        for _, old in earlier:
            places, closed, closing, grace = old[a]
            for c, g in enumerate(pg):
                o = places[c]
                open_ = o['corrected_day'] > closing        # its cycle still ran: a payment that came since can add to it
                need(not o['asked'] & ~g.asked and (not o['asked'] % WAIVED or all(o[f] == getattr(g, f) for f in ('right_day', 'entered_day'))
                                                    and o['asked'] % WAIVED == g.asked % WAIVED)
                     and (not o['waived_day'] or (o['waived_day'], o['waived']) == (g.waived_day, g.waived))
                     and (not o['corrected_day'] or o['corrected_day'] == g.corrected_day and all(o[f] == getattr(g, f) or open_ and o[f] < getattr(g, f)
                                                                                                 for f in ('fees_back', 'interest_back')))
                     and (c >= closed or o['months'] in (g.months, g.months % FELL) and all(o[f] == getattr(g, f) for f in ('months_cost', 'payment_36')))
                     and (c + 1 >= closed or all(o[f] >= getattr(g, f) for f in ('day_sum', 'late_sum'))), 'VM9', (a, c))
            need(closed != led.cycles_closed or not grace & 2 or led.grace & 2 or last > closing, 'VI6', a)
    return bad


def snap(m):
    if m.R < R_STATEMENT:
        return before.snap(m)
    touch(m)
    pages = []
    for a in range(m.A):
        n = min(m.ledger(a).cycles_closed, m.C)
        pages.append(([{f: getattr(m.page(a, c), f) for f in m.page(a, c).kind} for c in range(m.C)], n, m.statement(a, n - 1).closing_day if n else 0, m.ledger(a).grace))
    was = put_back(m)
    got = before.snap(m)
    restore(m, was)
    return got, pages
