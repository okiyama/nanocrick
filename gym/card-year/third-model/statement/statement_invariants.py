"""The invariants of the complete statement as predicates over a table of model A at a barrier: those of version 8, some of them
in the form of this version, and VM1 to VM10.

Version 8's code (../interest/interest_invariants.py) judges a table into which everything that was given back is put back; what
that hides, and what this version changes, is judged here on the table itself. A test that was made is judged with the credits
that counted on its day (`judge(a, by)`), so the table alone says what each test had to find. VM7 and VI5 are recounted from the
ingress. The judgement itself is model A's: that it is right shows in model B and in the comparison with a world without the
mistake (statement_check.py)."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_invariants as before
from statement_a import CORRECTION, DAY_NS, R_STATEMENT, WAIVER, interest, minimum8, notices, u

GONE = 'INV-030', 'INV-031', 'INV-036', 'INV-037', 'VI2', 'VI5'     # judged here in the form of this version
SETTLED = 'waived', 'interest_back', 'fees_back', 'waived_day', 'corrected_day', 'interest_day'


class History(before.History):
    """The ingress of version 8 and the records of kind 22, with the step that took each one in."""
    def __init__(self, m):
        super().__init__(m)
        self.asks, self.idle = {}, False

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] == 1 and did in ('applied', 'ignored') and u(r, 20, 2) == 22:
            a, j = divmod(u(r, 16, 4) - self.m.Q0, self.m.C)
            self.asks.setdefault((a, j, r[68]), (len(self.steps), u(r, 24, 8)))     # taken by the step with this index

    def sums(self, a, charged):
        if self.m.R < R_STATEMENT:
            return super().sums(a, charged)
        if self.idle:
            return [0] * (self.m.C + 1)
        m, k = self.m, min(self.m.ledger(a).cycles_closed, self.m.C)
        st, pg = [m.statement(a, c) for c in range(k)], [m.page(a, c) for c in range(k)]
        end = self.steps[-1][1] // DAY_NS - 1 if self.steps else m.START_DAY - 1
        owed, paid = self.owed.get(a, []), self.paid.get(a, [])
        fees = [(st[c - 1].due_day, st[c].late_fee) for c in range(1, k)] + ([(st[-1].due_day, m.ledger(a).cycle_late_fee)] if k else [])
        costs = [(t.closing_day, charged(c)) for c, t in enumerate(st)]
        back = [(d, x) for g in pg for d, x in ((g.waived_day, g.waived), (g.corrected_day, g.fees_back), (g.interest_day, g.interest_back)) if d]

        def balance(d):                                     # what the account owes on day d
            return max(0, sum(x for _, q, x in owed if q <= d) - sum(x for _, q, x in paid if q <= d) - sum(x for q, x in back if q <= d)
                       + sum(f for q, f in fees if q < d) + sum(i for q, i in costs if q < d))
        out, last_failed = [], False
        for c in range(k + 1):
            last, z = st[c].closing_day if c < k else end, st[c - 1] if c else None
            days = range(max(self.opened.get(a, 10**9), z.closing_day + 1 if z else m.START_DAY), last + 1)
            cut = self.cut(z)
            new = lambda d: sum(x for i, q, x in owed if i > cut and q <= d)
            unpaid = m.judge(a, z.due_day).balance[c - 1] - self.counted(a, z) if z and z.due_day <= last else 0
            failed = unpaid > 0
            if last_failed:
                total = sum(balance(d) for d in days)
            elif failed:
                total = (z.due_day + 1 - z.cut_day) * unpaid + sum(new(d) if d <= z.due_day else balance(d) for d in days)
            else:
                total = 0 if c < k else sum(new(d) for d in days)
            out.append(total)
            last_failed = failed
        return out

    def cut(self, z):
        return next((i for i, (p, S) in enumerate(self.steps) if p // DAY_NS <= z.closing_day < S // DAY_NS), None) if z else -1

    def counted(self, a, z):
        """The payments that counted at the due test of statement z."""
        return sum(x for i, q, x in self.paid.get(a, []) if i > self.cut(z) and q <= z.due_day)

    def places(self, a):
        """What the records say of each place: (asked, interest asked, day of the waiver, of the correction, of its interest,
        the interest given back)."""
        m, n = self.m, self.m.ledger(a).cycles_closed
        st, today = [m.statement(a, c) for c in range(n)], self.steps[-1][1] // DAY_NS if self.steps else 0
        billed = [interest(t.interest_sum, m.auth(a).rate) for t in st]
        out, turns = [], []

        def comes(step, day):                               # the step that applies what `step` takes in and what `day` allows
            if step >= len(self.steps) or day > today:
                return None
            i = next(i for i, (p, S) in enumerate(self.steps) if i >= step and S // DAY_NS >= day)
            return i, max(day, self.steps[i][0] // DAY_NS if i == step else 0)
        for j in range(m.C):
            w, c = self.asks.get((a, j, WAIVER)), self.asks.get((a, j, CORRECTION))
            row = [(w is not None) * WAIVER + (c is not None) * CORRECTION, c[1] if c else 0, 0, 0, 0, 0]
            out.append(row)
            if j >= n:
                continue
            fee = st[j + 1].late_fee if j + 1 < n else m.ledger(a).cycle_late_fee
            at = comes(w[0], st[j].due_day + 1) if w and fee else None
            row[2] = at[1] if at else 0
            at = comes(c[0], st[j].due_day + 1) if c else None
            row[3] = at[1] if at else 0
            if at and c[1] and j + 1 < n:
                at = comes(c[0], max(st[j].due_day, st[j + 1].closing_day) + 1)
                row[4] = at[1]
                turns.append((*at, j))
        for _, day, j in sorted(turns):                     # as they came: each finds what those before it left
            left = [i if t.closing_day < day else 0 for i, t in zip(billed, st)]
            out[j][5] = min(out[j][1], *(sum(left[k + 1:]) - sum(r[5] for r in out[k:n]) for k in range(j + 1)))
        return out


def given(g, by):
    return g.waived * (0 < g.waived_day <= by) + g.fees_back * (0 < g.corrected_day <= by) + g.interest_back * (0 < g.interest_day <= by)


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
    if history:
        history.idle = True
    bad = [v for v in before.check(m, [e[0] for e in earlier], history) if v.split()[0] not in GONE]
    if history:
        history.idle = False
    restore(m, was)
    today = m.START_DAY + m.slot(0).days_closed

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))
    for a in range(m.A):
        led, rate = m.ledger(a), m.auth(a).rate
        n = min(led.cycles_closed, m.C)
        st, pg = [m.statement(a, c) for c in range(n)], [m.page(a, c) for c in range(m.C)]
        now = m.judge(a)
        fee = now.fee[1:]
        need(sum(g.waived + g.fees_back for g in pg) ==
             sum(f if g.waived_day else f - k for f, k, g in zip(fee, now.kept[1:], pg)), 'VM1', a)
        for k in range(n):
            need(sum(g.interest_back for g in pg[k:]) <= sum(now.interest[k + 1:]), 'VM2', (a, k))
        for c, g in enumerate(pg):
            at = (a, c)
            need(g.asked < 4 and (g.asked & CORRECTION or not g.interest_asked and not g.corrected_day) and (g.asked & WAIVER or not g.waived_day)
                 and (g.waived_day or not g.waived) and (g.corrected_day or not g.fees_back and not g.interest_day)
                 and (g.interest_day or not g.interest_back) and g.interest_back <= g.interest_asked
                 and (g.interest_asked or not g.interest_day), 'VM3', at)
            need(not (g.b[1] or g.b[29] or any(g.b[56:])) and (c < n or not any(g.b[2:4]) and not any(g.b[8:])), 'VM10', at)
            if c >= n:
                continue
            due, cut_next = st[c].due_day, c + 1 < n
            need(not g.waived_day or 0 < g.waived_day and 0 < fee[c] and g.waived <= fee[c], 'VM5', at)
            need((not g.waived_day or due < g.waived_day <= today)
                 and (not g.corrected_day or due < g.corrected_day <= today)
                 and (not g.interest_day or cut_next and max(st[c + 1].closing_day + 1, g.corrected_day) <= g.interest_day <= today), 'VM3', at)
            if m.clean and due < today:
                need(not g.asked & CORRECTION or g.corrected_day and (g.interest_day or not g.interest_asked or not cut_next), 'VM4', at)
                need(not g.asked & WAIVER or g.waived_day or not fee[c], 'VM4', at)
            stands = m.judge(a, st[c].closing_day).kept[c] if c and not 0 < pg[c - 1].waived_day <= st[c].closing_day else 0
            need(st[c].minimum_due == minimum8(st[c].new_balance, stands, now.interest[c]), 'INV-030', at)
            need((g.notice, g.months, g.months_cost, g.payment_36) == notices(st[c].new_balance, st[c].minimum_due, rate), 'VM8', at)
            past, charged, lost = (st[c + 1].flags & 1, st[c + 1].late_fee, st[c + 1].flags >> 1) if cut_next else (led.past_due, led.cycle_late_fee, led.grace >> 1)
            if not m.tested(a, c):
                need(not past, 'INV-031', at), need(not charged, 'INV-037', at), need(not lost, 'VI2', at), need(not g.counted, 'VM6', at)
                continue
            then = m.judge(a, due)
            need(past == (g.counted < then.required[c]), 'INV-031', at)
            amount = m.REPEAT if any(then.kept[max(0, c - 5):c + 1]) else m.FIRST
            need(charged == (min(amount, then.required[c]) if past else 0), 'INV-036' if cut_next else 'INV-037', at)
            need(lost == (g.counted < then.balance[c]), 'VI2', at)
            need(0 <= g.counted <= (st[c + 1].payments if cut_next else led.cycle_payments), 'VM6', at)
        need(not (n and st[0].flags) and (n or not led.past_due and not led.grace and not led.cycle_late_fee), 'VI2', a)
        need(led.grace < 4 and (not n or led.grace & 1 == st[-1].flags >> 1), 'VI2', a)
        if history:
            for c, row in enumerate(history.places(a)):
                g = pg[c]
                need((g.asked, g.interest_asked, g.waived_day, g.corrected_day, g.interest_day, g.interest_back) == tuple(row), 'VM7', (a, c))
                need(c >= n or g.counted == (history.counted(a, st[c]) if m.tested(a, c) else 0), 'VM7', (a, c))
            if history.steps:
                want = history.sums(a, lambda c: now.interest[c])
                need([t.interest_sum for t in st] + [led.interest_sum] == want, 'VI5', a)
        for _, old in earlier:
            for c, g in enumerate(pg):
                o, closed = old[a][0][c], old[a][1]
                need(not o['asked'] & ~g.asked and (not o['asked'] & CORRECTION or o['interest_asked'] == g.interest_asked)
                     and all(not o[d] or o[d] == getattr(g, d) and o[x] == getattr(g, x) for d, x in
                             (('waived_day', 'waived'), ('corrected_day', 'fees_back'), ('interest_day', 'interest_back')))
                     and (c >= closed or all(o[f] == getattr(g, f) for f in ('notice', 'months', 'months_cost', 'payment_36'))), 'VM9', (a, c))
    return bad


def snap(m):
    if m.R < R_STATEMENT:
        return before.snap(m)
    touch(m)
    pages = [([{f: getattr(m.page(a, c), f) for f in m.page(a, c).kind} for c in range(m.C)], m.ledger(a).cycles_closed) for a in range(m.A)]
    was = put_back(m)
    got = before.snap(m)
    restore(m, was)
    return got, pages
