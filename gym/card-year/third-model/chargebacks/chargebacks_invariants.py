"""The invariants of rules version 23 as predicates over a table of model A at a barrier: those of version 11, some of them in a
form of version 23, and VB1 to VB15.

Version 11's code (../disputes/disputes_invariants.py) judges a table to whose balances the credits of exchanges are added again,
without the bytes this version writes on an approval, and with this version's kept book. An account with an exchange is judged as
one with a dispute, for the older forms of the due test do not know what was left out."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'disputes'))
import disputes_invariants as eleven
from chargebacks_a import (F, AFTER_TEST, AGAIN, ANSWERED, ANSWERED_PART, ANSWER_ABOVE, ANSWER_ELSEWHERE, ANSWER_LATE, Book, DAY_NS, FINAL, FINAL_COMPLETE,
                           FOR_APPROVAL, FOR_DISPUTE, LAPSED, NOT_CREDITED, NOTHING, NOT_OPEN, NO_RIGHT, NO_SUCH_POSTING, OPENED, OPEN_EXCHANGE, Purchase, REPLIED, REVERSED, SENT,
                           SET_ASIDE, SILENT, TAKEN_UP, TOO_MUCH, UPHELD, WITHDRAWN, error_place, u, withdrawn)

ORDERED = 'reason', 'approval_slot', 'dispute_slot', 'amount', 'sent_s'
REPLY_FIELDS = 'answer_amount', 'answer_approval_slot', 'answer_s'
applied = lambda x: OPEN_EXCHANGE <= x.state <= ANSWERED_PART
notes = lambda x: [(getattr(x, 'left_of_%d' % j), getattr(x, 'left_out_%d' % j)) for j in range(3)]


class Credit:
    """What an exchange gave, in the shape in which version 11's count reads a credit."""
    marks, shown_on, reason, state, verdict, fee_credited, interest_credited = 0, 10**6, NOT_CREDITED, 2, 0, 0, 0

    def __init__(self, x):
        self.credited, self.closed_cycle = x.credited, x.ended_cycle


class History(eleven.History):
    """What the ingress says, with the step that takes in each order and each answer."""
    def __init__(self, m):
        super().__init__(m)
        self.orders, self.replies = {}, {}                  # slot: (fields of the first record, number of its step)

    def feed(self, r, did):
        super().feed(r, did)
        if r[22] != 1 or did not in ('applied', 'ignored') or u(r, 20, 2) not in (18, 19):
            return
        h, n, s = u(r, 16, 4), len(self.steps), self.m.sec(u(r, 8, 8))
        if u(r, 20, 2) == 18:
            self.orders.setdefault(h, ((r[76], u(r, 68, 4), u(r, 72, 4), u(r, 24, 8), s), n))
        else:
            self.replies.setdefault(h, ((u(r, 24, 8), u(r, 68, 4), s), n))

    def aside(self, a, d, step, c, own, table):             # a withdrawn claim is set aside to its end, whatever it credited
        back = [(e, e.state) for e in table if withdrawn(e)] if self.m.R >= 23 else []
        for e, _ in back:
            e.state = WITHDRAWN
        try:
            return super().aside(a, d, step, c, own, table)
        finally:
            for e, state in back:
                e.state = state

    def sums_with(self, a, ds):
        xs = [x for x in self.m.exchanges(a) if x.credited] if self.m.R >= 23 else []
        return super().sums_with(a, list(ds) + [Credit(x) for x in xs])


class Some(list):
    def __bool__(self): return True


def old_check(m, earlier, history, call):
    """Version 11's code on the table of version 23, with what this version writes on an approval left where it is."""
    was = eleven.Book, eleven.without_credits, eleven.opened

    def without(m):
        put = was[1](m)
        for a in range(m.A):
            led, xs, before = m.ledger(a), [x for x in m.exchanges(a) if x.credited], 0
            for c in range(min(led.cycles_closed, m.C)):
                t = m.statement(a, c)
                t.previous_balance += before
                before = sum(x.credited for x in xs if x.ended_cycle <= c)
                t.new_balance += before
            led.posted_balance += sum(x.credited for x in xs)
            m.auth(a).open_to_buy -= sum(x.credited for x in xs)
        return put

    def opened(m, a):
        ds = was[2](m, a)
        return Some(ds) if any(applied(x) for x in m.exchanges(a)) else ds
    eleven.Book, eleven.without_credits, eleven.opened = Book, without, opened
    top, m.slot_count = m.slot_count, m.X0
    try:
        return call()
    finally:
        eleven.Book, eleven.without_credits, eleven.opened = was
        m.slot_count = top


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 23:
        return eleven.check(m, [e[0] for e in earlier], history)
    w, days = m.slot(0), m.slot(0).days_closed
    bad = []

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))
    raised, both = set(), set()                             # disputes credited above their verdict; accounts where a credit meets a denied claim
    for a in range(m.A):
        led, v = m.ledger(a), m.ledger(a).cycles_closed
        cut = lambda c: m.statement(a, c).cut_day - m.START_DAY if c < min(v, m.C) else 10**6
        by = {}
        for h, x in ((h, m.slots[h]) for h in range(m.X0 + a * m.H, m.X0 + (a + 1) * m.H) if h in m.slots):
            s, note = x.state, notes(x)
            # VB1: one slot by itself
            need(x.legs < 4 and s <= TOO_MUCH and x.marks < 16 and not any(x.b[2:4]) and not x.b[47] and not x.b[51], 'VB1', h)
            need(bool(x.legs & SENT) == (x.amount > 0) == (x.reason in (1, 2)) and (x.legs & SENT or not any(getattr(x, f) for f in ORDERED)), 'VB1', h)
            need(bool(x.legs & REPLIED) == (x.answer_amount > 0) and (x.legs & REPLIED or not any(getattr(x, f) for f in REPLY_FIELDS)), 'VB1', h)
            need(x.legs & SENT or s == NOTHING, 'VB1', h)
            if not applied(x):
                need(not any(x.b[32:48]) and not any(x.b[49:]), 'VB1', h)
                continue
            right = x.legs & REPLIED and x.answer_approval_slot == x.approval_slot
            need(x.answer_by > 0 and 0 < x.amount <= 99_999_999 and x.new_part <= x.credited, 'VB1', h)
            need(s != OPEN_EXCHANGE or not (x.credited or x.ended_cycle or x.ended_day), 'VB1', h)
            need(s not in (ANSWERED, ANSWERED_PART) or right and (s == ANSWERED) == (x.answer_amount >= x.amount), 'VB1', h)
            need(bool(x.marks & ANSWER_ABOVE) == (s == ANSWERED and x.answer_amount > x.amount), 'VB1', h)
            need(not x.marks & ANSWER_LATE or s == SILENT and right, 'VB1', h)
            need(not x.marks & ANSWER_ELSEWHERE or s in (OPEN_EXCHANGE, SILENT) and x.legs & REPLIED and not right, 'VB1', h)
            need(not x.marks & AFTER_TEST or x.credited, 'VB1', h)
            need(all(bool(i) == bool(e) for i, e in note) and [i for i, _ in note if i] == sorted({i for i, _ in note if i})
                 and not any(note[j][0] and not note[j - 1][0] for j in (1, 2)), 'VB1', h)
            # VB2: the days
            sent = x.answer_by - m.ANSWER_DAYS
            last = (w.last_settle_ns - 1) // DAY_NS - m.START_DAY
            need(0 <= sent <= last, 'VB2', h)
            need(s != OPEN_EXCHANGE or x.answer_by >= days, 'VB2', h)
            need(s != SILENT or x.ended_day == x.answer_by < days, 'VB2', h)
            need(s == OPEN_EXCHANGE or sent <= x.ended_day <= last, 'VB2', h)
            c = x.ended_cycle
            need(s == OPEN_EXCHANGE or c <= v and (not c or x.ended_day > m.statement(a, c - 1).closing_day - m.START_DAY) and x.ended_day <= cut(c), 'VB2', h)
            by.setdefault(x.approval_slot, []).append((h, x))
        for p, group in by.items():
            b = Purchase(m, a, p)
            # VB3: no more is taken back than was posted, and for a dispute no more than it credited
            need(sum(x.amount for _, x in group) <= b.s.posted, 'VB3', p)
            for case in {x.dispute_slot for _, x in group if x.reason == FOR_DISPUTE}:
                d = m.slot(case)
                need(d.approval_slot == p and d.credited >= sum(x.amount for _, x in group if x.dispute_slot == case), 'VB3', case)
            # VB4: what came back once; what the merchant's side gave up is credited, or in dispute
            need(b.standing + b.in_dispute <= b.s.posted, 'VB4', p)
            need(b.given_up <= b.standing + b.in_dispute, 'VB4', p)
            need(sum(x.credited for _, x in group) <= b.given_up, 'VB4', p)
            # VB5: what the due tests left out
            for i in {i for _, x in group for i, _ in notes(x) if i}:
                mine = [e for _, x in group for j, e in notes(x) if j == i]
                z = m.statement(a, i - 1)
                need(len(mine) == 1 and mine[0] <= b.s.posted and i <= v and z.due_day < m.START_DAY + days, 'VB5', p)
            if any(x.credited for _, x in group) and any(d.marks & SET_ASIDE and d.credited < d.disputed and d.state != OPENED for d in b.ds):
                both.add(a)
        for h in range(m.Q0 + a * m.D, m.Q0 + (a + 1) * m.D):
            d = m.slots.get(h)
            if d and d.credited and d.state != LAPSED and (d.verdict != UPHELD or d.credited > d.verdict_amount):
                raised.add(h)
                need(d.reason != NOT_CREDITED and d.credited <= d.disputed and Purchase(m, a, d.approval_slot).given_up >= d.credited
                     and (d.state == 2) == (d.credited == d.disputed), 'VB4', h)
        # DV3: no more in dispute than was posted, and no error claimed twice but one that was withdrawn
        ds, sums, keys = [d for d in m.disputes(a) if OPENED <= d.state <= WITHDRAWN], {}, []
        for d in ds:
            if d.reason != NOT_CREDITED:
                sums[d.approval_slot] = sums.get(d.approval_slot, 0) + (d.disputed if d.state == OPENED else d.credited)
            if not withdrawn(d):
                keys.append((d.reason, error_place(d)))
        need(all(x <= m.slot(h).posted for h, x in sums.items()) and len(keys) == len(set(keys))
             and all(d.reason == NOT_CREDITED or m.slot(d.approval_slot).parts >> d.part & 1 for d in ds), 'DV3', a)
        for bit, other in ((AGAIN, TAKEN_UP), (TAKEN_UP, AGAIN)):
            need(all(any(e is not d and e.marks & other and error_place(e) == error_place(d) for e in ds) for d in ds if d.marks & bit), 'DV3', a)
        # VB6: what an approval keeps
        total = 0
        for n in range(m.N):
            s = m.slots.get(m.P0 + a * m.N + n)
            if s is None:
                continue
            whole = bool(s.legs & FINAL and s.parts and s.parts & s.parts + 1 == 0)
            need(s.last_cycle_posted <= s.posted and s.not_covered <= s.posted and s.last_cycle <= v and bool(s.last_cycle_posted) == bool(s.posted), 'VB6', m.P0 + a * m.N + n)
            need(not s.flags & 0b10111000 and not s.b[1], 'V13', m.P0 + a * m.N + n)
            need(s.state != REVERSED or s.legs & 1 and s.response == 1 and s.reversed_amount >= s.request_amount
                 and s.flags & ~FINAL_COMPLETE == (6 if s.posted else 0), 'VP2', m.P0 + a * m.N + n)
            need((not s.flags & FINAL_COMPLETE or s.legs & FINAL and s.parts & 1 and s.posted)
                 and (not m.clean or not whole or s.flags & FINAL_COMPLETE), 'VB6', m.P0 + a * m.N + n)
            total += s.last_cycle_posted if s.last_cycle == v else 0
        need(total == led.cycle_purchases, 'VB6', a)
    for i, x in enumerate(old_check(m, earlier, history, lambda: eleven.check(m, [e[0] for e in earlier], history))):
        name, _, where = x.partition(' ')
        if name == 'DV1' and int(where) in raised or name == 'VI5' and eleven.of(x) in both:
            continue
        if name in ('flags', 'VP2', 'DV3') or name == 'INV-013' and where.count(',') == 2:    # the lines of version 23 on an approval are judged above
            continue
        bad.append(x)
    # VB7: the slots against the records
    if history:
        for h in range(m.X0, m.X0 + m.A * m.H):
            x, said, back = m.slot(h), history.orders.get(h), history.replies.get(h)
            need(x.legs == bool(said) + 2 * bool(back) and (not said or tuple(getattr(x, f) for f in ORDERED) == said[0])
                 and (not back or tuple(getattr(x, f) for f in REPLY_FIELDS) == back[0]), 'VB7', h)
            if said and applied(x) and said[1] < len(history.steps):
                p, S = history.steps[said[1]]
                day = (S - 1) // DAY_NS - m.START_DAY
                if x.reason == FOR_DISPUTE:
                    d = m.slot(x.dispute_slot)
                    lapsed = d.state == LAPSED and d.credited_on >= p // DAY_NS - m.START_DAY
                    day = d.credited_on if lapsed else max(day, d.credited_on)
                need(x.answer_by == day + m.ANSWER_DAYS, 'VB7', h)
                if x.state == SILENT and back and x.answer_approval_slot == x.approval_slot and back[1] < len(history.steps):
                    need(history.steps[back[1]][0] // DAY_NS - m.START_DAY > x.answer_by, 'VB7', h)      # it came behind the last day
                if x.state in (ANSWERED, ANSWERED_PART):
                    need(history.steps[back[1]][0] // DAY_NS - m.START_DAY <= x.answer_by, 'VB7', h)
    for *_, whole in earlier:
        if w.windows_settled == u(whole[0], 16, 4) + 1:
            bad += one_step(m, whole)
    # VB8: against earlier barriers
    for _, slots, kept, _ in earlier:
        for h, b in slots.items():
            now = bytes(m.slot(h).b)
            need(not b[0] & 1 or now[0] & 1 and now[1:16] + now[24:28] == b[1:16] + b[24:28], 'VB8', h)
            need(not b[0] & 2 or now[0] & 2 and now[16:24] + now[28:32] == b[16:24] + b[28:32], 'VB8', h)
            noted = all(now[32 + 4 * j:36 + 4 * j] == b[32 + 4 * j:36 + 4 * j] and now[44 + j] == b[44 + j] for j in range(3) if b[44 + j])
            if b[48] >= NO_RIGHT:
                need(now[32:] == b[32:], 'VB8', h)
            elif b[48] >= SILENT:
                need(noted and now[48:49] + now[50:] == b[48:49] + b[50:] and now[49] & 10 == b[49] & 10 and now[49] & b[49] == b[49], 'VB8', h)
            elif b[48] == OPEN_EXCHANGE:
                need(noted and OPEN_EXCHANGE <= now[48] <= ANSWERED_PART and now[52:54] == b[52:54], 'VB8', h)
        for h, (covered, flag, cycle) in kept.items():
            s = m.slot(h)
            need(s.not_covered >= covered and s.flags & FINAL_COMPLETE >= flag and s.last_cycle >= cycle, 'VB8', h)
    # VB9: clean barriers
    if m.clean:
        for a in range(m.A):
            for x in m.exchanges(a):
                waits = x.legs & SENT and x.state == NOTHING
                d = m.slot(x.dispute_slot) if waits and x.reason == FOR_DISPUTE else None
                need(not waits or d and d.state == OPENED and d.approval_slot == x.approval_slot, 'VB9', a)
                need(not (x.state == OPEN_EXCHANGE and x.legs & REPLIED and x.answer_approval_slot == x.approval_slot), 'VB9', a)
    return bad


def one_step(m, whole):
    """VB10 to VB15: what one step did, worked out again from the tables on both sides of it. whole: the table before, {slot: bytes}."""
    bad = []
    old = lambda h, f: eleven.u(whole.get(h, bytes(64)), *F[m.kind(h)][f][:2])
    signed = lambda h, f: int.from_bytes(whole.get(h, bytes(64))[F[m.kind(h)][f][0]:][:8], 'little', signed=True)
    p, S = old(0, 'last_settle_ns') or m.START_NS, m.slot(0).last_settle_ns
    first, last = p // DAY_NS, (S - 1) // DAY_NS
    closed = range(first, S // DAY_NS)
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        led = 1 + m.A + a
        v, stands = old(led, 'cycles_closed'), m.ledger(a).cycles_closed
        due = old(m.S0 + a * m.C + v - 1, 'due_day') if 0 < v <= m.C else None
        good = not v or not (old(led, 'past_due') if due < first else old(m.S0 + a * m.C + v - 1, 'flags') & 1)
        # VB11: what a posting added to not_covered
        for h in range(m.P0 + a * m.N, m.P0 + (a + 1) * m.N):
            if h not in m.slots:
                continue
            q, more, state = m.slots[h], m.slots[h].posted - old(h, 'posted'), old(h, 'state')
            late = state == 4 or state in (2, 5) and (p - m.OPEN_NS) // 10**9 - old(h, 'settled_s') >= m.HOLD * 86_400
            wrong = late and not good and more > signed(1 + a, 'open_to_buy') or old(h, 'flags') & FINAL_COMPLETE
            if q.not_covered - old(h, 'not_covered') != (more if wrong else 0):
                bad.append('VB11 %d' % h)
        xs = [(m.X0 + a * m.H + k, m.exchange(a, k)) for k in range(m.H) if m.X0 + a * m.H + k in m.slots]
        ended = [(h, x) for h, x in xs if SILENT <= x.state <= ANSWERED_PART and old(h, 'state') <= OPEN_EXCHANGE]
        judged = [(h, x) for h, x in xs if x.state and not old(h, 'state')]
        over = {d.approval_slot for k in range(m.D) for d in [m.dispute(a, k)] if d.state > OPENED and old(m.Q0 + a * m.D + k, 'state') <= OPENED}
        lapsed = {d.approval_slot for d in m.disputes(a) if d.state == LAPSED and m.START_DAY + d.credited_on in closed}
        # VB10: the finding on an order
        for i, (h, x) in enumerate(judged):
            d = m.slot(x.dispute_slot) if x.reason == FOR_DISPUTE else None
            if d and d.state == OPENED and d.approval_slot == x.approval_slot:
                bad.append('VB10 %d' % h)
            if x.approval_slot in lapsed or x.approval_slot in {e.approval_slot for _, e in ended}:
                continue
            later = [(y, y.state) for _, y in judged[i:]]
            for y, _ in later:
                y.state = NOTHING
            want = m.judge(a, x, d, first)
            for y, state in later:
                y.state = state
            if want != x.state:
                bad.append('VB10 %d' % h)
        # VB14, VB15: the finding on a claim, on the table before with the purchases as they are now
        taken = [h for h in range(m.Q0 + a * m.D, m.Q0 + (a + 1) * m.D) if h in m.slots and m.slots[h].state and not old(h, 'state')]
        if taken:
            hers = [h for h in m.slots if h == led or m.S0 + a * m.C <= h < m.S0 + (a + 1) * m.C
                    or m.Q0 + a * m.D <= h < m.Q0 + (a + 1) * m.D or m.X0 + a * m.H <= h < m.X0 + (a + 1) * m.H]
            for h in hers:
                m.slots[h].b[:] = whole.get(h, bytes(64)) if h not in taken else keep[h][:27] + bytes(37)
            m.from_day, m.last_day = first, last
            for h in taken:
                d = m.slots[h]
                m.open(a, d)
                state = eleven.u(keep[h], *F['DISPUTE']['state'][:2])
                since = state == NOT_OPEN and not old(1 + a, 'status') or \
                    state == NO_SUCH_POSTING and d.reason != NOT_CREDITED and not old(d.approval_slot, 'parts') >> d.part & 1
                if since:                                   # the account or the part can have come between the TICK and the barrier
                    continue
                if d.state != (OPENED if state <= WITHDRAWN else state):
                    bad.append('VB14 %d' % h)
                elif d.disputed != eleven.u(keep[h], *F['DISPUTE']['disputed'][:2]):
                    bad.append('VB15 %d' % h)
            for h in hers:
                m.slots[h].b[:] = keep[h]
        # VB12: what the due test of the one closed day left out
        if v and v == stands and len(closed) == 1 and due == first and not lapsed:
            mine = {}
            for _, x in xs:
                for j in range(3):
                    if getattr(x, 'left_of_%d' % j) == v:
                        mine[x.approval_slot] = getattr(x, 'left_out_%d' % j)
                        setattr(x, 'left_of_%d' % j, 0), setattr(x, 'left_out_%d' % j, 0)
            m.leave_out(a, v - 1)
            again = {x.approval_slot: getattr(x, 'left_out_%d' % j) for _, x in xs for j in range(3) if getattr(x, 'left_of_%d' % j) == v}
            for h, x in xs:
                x.b[:] = keep[h]
            if mine != again:
                bad.append('VB12 %d' % a)
        # VB13: the new part of a credit, and whether it came after the test
        for h, x in ended:
            if v != stands or x.approval_slot in over or sum(e.approval_slot == x.approval_slot for _, e in ended) > 1:
                continue
            x.credited = x.new_part = 0
            part = max(0, eleven.u(keep[h], 56, 4) - Purchase(m, a, x.approval_slot).left_old)
            x.b[:] = keep[h]
            tested = bool(x.credited and v and due < (m.START_DAY + x.ended_day if x.state == SILENT else first))
            if x.new_part != part or bool(x.marks & AFTER_TEST) != tested:
                bad.append('VB13 %d' % h)
    return bad


def snap(m):
    if m.R < 23:
        return eleven.snap(m), None, None, None
    return (old_check(m, (), None, lambda: eleven.snap(m)), {h: bytes(m.slots[h].b) for h in range(m.X0, m.slot_count) if h in m.slots},
            {h: (s.not_covered, s.flags & FINAL_COMPLETE, s.last_cycle) for h, s in list(m.slots.items()) if m.P0 <= h < m.Q0},
            {h: bytes(s.b) for h, s in m.slots.items()})
