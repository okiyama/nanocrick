"""The invariants of rules version 11 as predicates over a table of model A at a barrier: those of version 8, some of them in a
form of version 11, and DV1 to DV11.

Version 8's code (../interest/interest_invariants.py) judges a table to whose balances the credits are added again, without bit 2
of `flags`. Of an account with an opened dispute it is not asked for what a dispute changes: the minimum, the marks, the late fees
and the sums. These are judged here. The sums are counted from the ingress as in version 8, with what was set aside left out."""
import os
import re
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_invariants as eight
from disputes_a import (CLAIM, CREDITED, CREDITED_PART, DAY_NS, DENIED, IN_DISPUTE, LAPSED, NOT_CREDITED, NO_CLAIM, NO_GRACE, OPENED,
                        PAST_DUE, SET_ASIDE, VERDICT, WITHDRAWN, Book, Model, error_place, interest, minimum8, takes_over, u)

OWN = 'INV-030', 'INV-031', 'INV-036', 'INV-037', 'VI2', 'VI3', 'VI5', 'VI6'
FACTS = 'reason', 'part', 'approval_slot', 'claim_amount', 'claim_s', 'posted_on', 'shown_on'
RESULT = 'marks', 'disputed', 'turn', 'beside', 'state', 'closed_cycle', 'credited_on', 'opened_on', 'resolve_on', 'fee_credited', 'credited', 'interest_credited'


class History(eight.History):
    """What the ingress says, with the step that takes in each claim and each verdict."""
    def __init__(self, m):
        super().__init__(m)
        self.claims, self.found = {}, {}                    # slot: (records in order, number of the step after the first)
        self.posts = {}                                     # (approval, part): (amount, posting day, number of its step)

    def feed(self, r, did):
        new = [x for x in self.waiting if x[0] == 'part']
        super().feed(r, did)
        if r[22] != 1 or did not in ('applied', 'ignored'):
            return
        kind, h, n = u(r, 20, 2), u(r, 16, 4), len(self.steps)
        if kind == 9:
            self.claims.setdefault(h, ([], n))[0].append((r[72], r[73], u(r, 68, 4), u(r, 24, 8), self.m.sec(u(r, 8, 8)), u(r, 76, 4) - self.m.START_DAY, r[74]))
        elif kind == 10:
            self.found.setdefault(h, ([], n))[0].append((r[72], u(r, 24, 8), self.m.sec(u(r, 8, 8))))
        elif kind == 4 and len([x for x in self.waiting if x[0] == 'part']) > len(new):
            self.posts[h, r[80]] = u(r, 24, 8), n

    def aside(self, a, d, step, c, own, table):
        """What is set aside of account a on day d of cycle c, closed by the step with that number; own: purchases of the cycle alone."""
        m = self.m

        def is_aside(e):
            if not e.marks & SET_ASIDE or m.START_DAY + e.opened_on > d:
                return False
            if e.state == WITHDRAWN:
                return d < m.START_DAY + e.credited_on
            return (e.state == OPENED or c <= e.closed_cycle or e.closed_cycle >= min(m.C, m.ledger(a).cycles_closed)
                    or d <= m.statement(a, e.closed_cycle).due_day)
        kinds = {}
        for e in table:
            if not own or e.shown_on == c and e.reason != NOT_CREDITED:
                kinds.setdefault(error_place(e), []).append(e)
        out = 0
        for some in kinds.values():                         # the most that stood at one time, less what was credited before this cycle
            idle, won = [e for e in some if is_aside(e)], [e for e in some if e.credited and e.closed_cycle < c]
            most = 0
            for e in idle + won:
                stands = [f for f in idle + won if f.turn <= e.turn]
                stands = {id(f): f for f in stands}.values()
                most = max(most, sum(f.credited if takes_over(e, f) or not any(f is g for g in idle) else f.disputed for f in stands))
            out += most - sum(e.credited for e in won)
        return out

    def sums_with(self, a, ds):
        """As version 8's sums, for an account with disputes: [(sum, exact)] of each cut statement and of the running cycle. In a cycle
        in which a dispute was credited the count takes no credit off, and is a bound."""
        m, led = self.m, self.m.ledger(a)
        k = min(led.cycles_closed, m.C)
        st, rate = [m.statement(a, c) for c in range(k)], m.auth(a).rate
        end = self.steps[-1][1] // DAY_NS - 1 if self.steps else m.START_DAY - 1
        owed, paid, open_from = self.owed.get(a, []), self.paid.get(a, []), self.opened.get(a, 10**9)
        fees = [(st[c - 1].due_day, st[c].late_fee) for c in range(1, k)] + ([(st[-1].due_day, led.cycle_late_fee)] if k else [])
        costs = [(t.closing_day, interest(t.interest_sum, rate)) for t in st]
        gone = [(e.closed_cycle, e.credited + e.fee_credited + e.interest_credited) for e in ds if e.credited]
        closes = {}                                         # day: the number of the step that closes it
        for i, (p, S) in enumerate(self.steps):
            for d in range(p // DAY_NS, S // DAY_NS):
                closes[d] = i

        def balance(d, c):
            return (sum(x for _, q, x in owed if q <= d) - sum(x for _, q, x in paid if q <= d) + sum(f for q, f in fees if q < d)
                    + sum(i for q, i in costs if q < d) - sum(x for q, x in gone if q < c))
        out = []
        for c in range(k + 1):
            z = st[c - 1] if c else None
            last = st[c].closing_day if c < k else end
            days = range(max(open_from, z.closing_day + 1 if z else m.START_DAY), last + 1)
            cut = closes.get(z.closing_day, -1) if z else -1
            first = bool(c > 1 and st[c - 1].flags & NO_GRACE)
            failed = bool((st[c].flags if c < k else led.grace) & 2)
            exact = not any(q == c for q, _ in gone)
            new = lambda d: sum(x for i, q, x in owed if i > cut and q <= d)
            free = sum(max(0, new(d) - self.aside(a, d, closes[d], c, True, ds)) for d in days)
            full = lambda some: sum(max(0, balance(d, c) - self.aside(a, d, closes[d], c, False, ds)) for d in some)
            if first:
                total = full(days)
            elif failed:
                due = z.due_day
                old = [e for e in ds if e.shown_on < c or e.reason == NOT_CREDITED]
                unpaid = z.new_balance - sum(x for i, q, x in paid if i > cut and q <= due) - self.aside(a, due, closes[due], c, False, old)
                total = (max(0, unpaid) * (due + 1 - z.cut_day) + sum(max(0, new(d) - self.aside(a, d, closes[d], c, True, ds)) for d in days if d <= due)
                         + full(d for d in days if d > due))
            else:
                total = free if c == k else 0
            if not exact:                                   # the cycle may have begun or gone on charged before the credit
                total = max(total, free, full(days), full(days) + max(0, z.new_balance) * 31 if z else 0)
            out.append((total, exact))
        return out


def of(v):
    n = re.search(r'\d+', v.split(' ', 1)[1]) if ' ' in v else None
    return int(n[0]) if n else None


def opened(m, a):
    return [d for d in m.disputes(a) if OPENED <= d.state <= WITHDRAWN]


def without_credits(m):
    """Adds the credits to the balances again and takes bit 2 of `flags` away; gives back what restores the table."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        led, ds, before = m.ledger(a), [d for d in m.disputes(a) if d.credited], 0
        off = lambda c: sum(d.credited + d.fee_credited + d.interest_credited for d in ds if d.closed_cycle <= c)
        for c in range(min(led.cycles_closed, m.C)):
            t = m.statement(a, c)
            t.previous_balance += before
            before = off(c)
            t.new_balance += before
            t.flags &= ~IN_DISPUTE
        led.posted_balance += off(m.C + 1)
        m.auth(a).open_to_buy -= off(m.C + 1)
    return keep


def old_code(m, call):
    """Version 8's code on the table without credits, with the slots that it knows."""
    for a in range(m.A):
        for c in range(m.C):
            m.statement(a, c)
    keep, top = without_credits(m), m.slot_count
    m.slot_count = m.Q0
    out = call()
    m.slot_count = top
    eight.put_back(m, keep)
    return out


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if m.R < 11:
        return eight.check(m, [e[0] for e in earlier], history)
    where = {id(m.slot(h)): h for h in range(m.Q0, m.slot_count)}
    if history:
        history.where = where
    with_one = {a for a in range(m.A) if opened(m, a)}
    # the minimum contains the kept fee: version 8's code sees the balance with the credits, so V19 is judged here for every account
    bad = [v for v in old_code(m, lambda: eight.check(m, [e[0] for e in earlier], history)) if not (v.split()[0] in OWN and of(v) in with_one)]
    w, days = m.slot(0), m.slot(0).days_closed

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))
    for a in range(m.A):
        led, everything, ds = m.ledger(a), m.disputes(a), opened(m, a)
        v = led.cycles_closed
        k = min(v, m.C)
        st, rate = [m.statement(a, c) for c in range(k)], m.auth(a).rate
        cut = lambda c: st[c].cut_day - m.START_DAY if c < k else 10**6
        for d in everything:
            at, s = where[id(d)], d.state
            # DV1: one slot by itself
            need(not any(d.b[36:40]) and d.legs < 16 and d.legs & 5 != 4 and d.legs & 10 != 8 and d.marks < 2 and s <= 11, 'DV1', at)
            need(bool(d.legs & CLAIM) == (d.claim_amount > 0) and bool(d.legs & VERDICT) == (d.verdict_amount > 0)
                 and bool(d.legs & VERDICT) == (d.verdict in (1, 2, 3)), 'DV1', at)
            need(d.legs & CLAIM or not s and not any(getattr(d, f) for f in FACTS), 'DV1', at)
            if not OPENED <= s <= WITHDRAWN:
                need(not any(getattr(d, f) for f in RESULT if f != 'state'), 'DV1', at)
                continue
            need(m.auth(a).status == 1 and 0 < d.disputed <= d.claim_amount and d.credited <= d.disputed and d.fee_credited >= 0
                 and d.interest_credited >= 0, 'DV1', at)
            need(s in {0: (1, 5), 1: (1, 2, 3, 5), 2: (1, 4, 5), 3: (1, 5, 6)}[d.verdict], 'DV1', at)
            need({CREDITED: d.credited == d.disputed, LAPSED: d.credited == d.disputed, CREDITED_PART: 0 < d.credited < d.disputed}.get(s, not d.credited), 'DV1', at)
            need(s not in (CREDITED, CREDITED_PART) or d.credited <= d.verdict_amount, 'DV1', at)
            need(d.credited or not (d.fee_credited or d.interest_credited or d.credited_on and s != WITHDRAWN), 'DV1', at)
            need(s != OPENED or not d.closed_cycle, 'DV1', at)
            # DV2: the days
            last = (w.last_settle_ns - 1) // DAY_NS - m.START_DAY
            need(d.posted_on <= last and d.opened_on <= last and d.resolve_on == Model.resolve_by(m.START_DAY + d.opened_on, m.auth(a).cycle_day) - m.START_DAY, 'DV2', at)
            need(d.shown_on <= v and (not d.shown_on or d.posted_on >= cut(d.shown_on - 1)) and d.posted_on <= cut(d.shown_on), 'DV2', at)
            need(d.reason == 1 or d.opened_on <= cut(d.shown_on) + 60, 'DV2', at)
            need(s != OPENED or d.resolve_on >= days, 'DV2', at)
            need(s != LAPSED or d.credited_on == d.resolve_on < days, 'DV2', at)
            if s != OPENED:
                c, day = d.closed_cycle, d.credited_on
                need(s != WITHDRAWN or day <= min(last, d.resolve_on), 'DV2', at)
                need(c <= v and (not d.credited and s != WITHDRAWN or (not c or day > st[c - 1].closing_day - m.START_DAY) and day <= cut(c)), 'DV2', at)
        # DV3: no more in dispute than was posted, and no error claimed twice
        by, keys = {}, []
        for d in ds:
            if d.reason != NOT_CREDITED:
                by[d.approval_slot] = by.get(d.approval_slot, 0) + (d.disputed if d.state == OPENED else d.credited)
            if d.state != WITHDRAWN:
                keys.append((d.reason, d.approval_slot, d.part) + ((d.posted_on, d.claim_amount) if d.reason == NOT_CREDITED else ()))
        need(all(x <= m.slot(h).posted for h, x in by.items()), 'DV3', a)
        need(all(d.reason == NOT_CREDITED or m.slot(d.approval_slot).parts >> d.part & 1 for d in ds), 'DV3', a)
        need(len(keys) == len(set(keys)), 'DV3', a)
        for place in {error_place(d) for d in ds}:          # the turns are 1, 2, 3, and one opened beside another has another reason
            mine = {d.turn: d for d in ds if error_place(d) == place}
            need(sorted(d.turn for d in ds if error_place(d) == place) == list(range(1, len(mine) + 1)), 'DV3', a)
            need(all(not d.beside or 0 < d.beside < n and mine[d.beside].reason != d.reason for n, d in mine.items() if len(mine) == max(mine)), 'DV3', a)
        book = Book(m, a)
        # DV4, DV5: the credits of every cycle against the kept book
        for t in range(k + 1):
            given = [d for d in ds if d.credited and d.closed_cycle <= t]
            need(sum(d.fee_credited for d in given) == sum(book.fee(i) - book.K(i, t) for i in range(t)), 'DV4', a)
            need(sum(d.interest_credited for d in given) == sum(book.J(i, i) - book.J(i, t) for i in range(t)), 'DV5', a)
        # DV6: IN_DISPUTE
        for c, t in enumerate(st):
            still = [d for d in ds if d.state == OPENED or d.closed_cycle > c]
            sure, may = any(d.opened_on < cut(c) for d in still), any(d.opened_on <= cut(c) for d in still)
            need(sure <= bool(t.flags & IN_DISPUTE) <= may, 'DV6', (a, c))
        # forms of version 11 of V19, V20, V24, V25, VI2, VI3
        if a in with_one:
            for c, t in enumerate(st):
                need(t.minimum_due == minimum8(t.new_balance, book.K(c - 1, c) if c else 0, interest(t.interest_sum, rate)), 'INV-030', (a, c))
            for c in range(1, k + 1):
                z = st[c - 1]
                if c < k:
                    past, lost, fee, paid, now, limit = st[c].flags & PAST_DUE, st[c].flags & NO_GRACE, st[c].late_fee, st[c].payments, 0, st[c].closing_day
                else:
                    past, lost, fee, paid, limit = led.past_due, led.grace & 2, led.cycle_late_fee, led.cycle_payments, m.START_DAY + days
                credit = [d for d in ds if d.credited and d.closed_cycle == c]
                over = z.due_day < limit
                need(past < 2 and (not past or over and z.minimum_due > 0), 'INV-031', (a, c))
                need(past or not over or paid >= book.Q(c - 1, c), 'INV-031', (a, c))
                need(not lost or over and z.new_balance > 0, 'VI2', (a, c))
                need(lost or not over or paid >= book.B(c - 1, c), 'VI2', (a, c))
                need(not past or lost or credit, 'VI3', (a, c))
                name = 'INV-036' if c < k else 'INV-037'
                most = max(m.FIRST, m.REPEAT)
                need(fee == (min(book.cap(c - 1, c), book.amount(c - 1, c)) if past else 0) if not credit
                     else fee <= min(z.minimum_due, most) and (past or not fee), name, (a, c))
                if c == k and w.last_settle_ns == (z.due_day + 1) * DAY_NS and not any(m.START_DAY + d.credited_on == z.due_day and d.state == LAPSED for d in credit):
                    need(bool(past) == (paid < book.Q(c - 1, c)), 'INV-031', a)
                    need(bool(lost) == (paid < book.B(c - 1, c)), 'VI2', a)
            need(led.grace < 4 and (k or not led.grace), 'VI2', a)
            need(all(t.flags < 8 for t in st) and not (st and st[0].flags & 3), 'VI2', a)
            need(led.grace == (book.mark(k - 1, k) if k > 1 else 0) | 2 * book.mark(k, k), 'VI2', a)
            if history and history.steps:                   # VI5
                for c, (want, exact) in enumerate(history.sums_with(a, ds)):
                    got = st[c].interest_sum if c < k else led.interest_sum
                    need(got == want if exact else got <= want, 'VI5', (a, c))
        # DV7: the slots against the records
        if history:
            for i in range(m.D):
                d = m.slot(m.Q0 + a * m.D + i)
                said, found = history.claims.get(where[id(d)], ([], 0))[0], history.found.get(where[id(d)], ([], 0))[0]
                same = lambda r: r[:4] + r[5:]
                legs = bool(said) | bool(found) << 1 | any(same(r) != same(said[0]) for r in said) << 2 | any(r[:2] != found[0][:2] for r in found) << 3
                need(d.legs == legs and (not said or tuple(getattr(d, f) for f in FACTS) == said[0])
                     and (not found or (d.verdict, d.verdict_amount, d.verdict_s) == found[0]), 'DV7', where[id(d)])
                if OPENED <= d.state <= WITHDRAWN:          # the days, from the steps that took the records in
                    def day_of(second, step):
                        p, S = history.steps[step]
                        return max(p // DAY_NS, min((S - 1) // DAY_NS, m.START_DAY - 1 + second // 86_400)) - m.START_DAY
                    first = history.claims[where[id(d)]][1]
                    need(d.opened_on == day_of(d.claim_s, first), 'DV7', where[id(d)])
                    if d.state in (OPENED, LAPSED):         # no verdict was there in time
                        late = not found or max(first, history.found[where[id(d)]][1]) >= len(history.steps)
                        if not late:
                            at = max(first, history.found[where[id(d)]][1])
                            p, S = history.steps[at]
                            late = d.state == LAPSED and (day_of(d.verdict_s, at) > d.resolve_on or d.resolve_on < p // DAY_NS - m.START_DAY)
                        need(late, 'DV7', where[id(d)])
                    else:
                        at = max(first, history.found[where[id(d)]][1])
                        need(at < len(history.steps) and day_of(d.verdict_s, at) <= d.resolve_on, 'DV7', where[id(d)])
                        need(d.state != WITHDRAWN or d.credited_on == day_of(d.verdict_s, at), 'DV7', where[id(d)])
                        need(not d.credited or d.credited_on == (history.steps[at][1] - 1) // DAY_NS - m.START_DAY, 'DV7', where[id(d)])
        # DV8: against earlier barriers
        for _, _, old in earlier:
            closed, was, grace, past = old[a]
            for i, b in was.items():
                d = m.slot(i)
                now = bytes(d.b)
                need(now[1:2] + now[3:16] + now[24:27] == b[1:2] + b[3:16] + b[24:27] or not b[0] & CLAIM, 'DV8', i)
                need(not b[0] & ~now[0] and (now[2:3] + now[16:24] == b[2:3] + b[16:24] or not b[0] & VERDICT), 'DV8', i)
                if b[48] > OPENED:
                    need(now[27:36] + now[48:56] + now[60:] == b[27:36] + b[48:56] + b[60:], 'DV8', i)
                    rose = (int.from_bytes(now[56:60], 'little'), int.from_bytes(now[40:48], 'little')) != (int.from_bytes(b[56:60], 'little'), int.from_bytes(b[40:48], 'little'))
                    need(not rose or b[49] >= closed and now[56:60][::-1] >= b[56:60][::-1] and now[40:48][::-1] >= b[40:48][::-1], 'DV8', i)
                elif b[48] == OPENED:
                    need(1 <= d.state <= 6 and now[27:36] + now[52:56] == b[27:36] + b[52:56], 'DV8', i)
            if a in with_one:
                need(closed != v or not grace & 2 or led.grace & 2 or any(d.credited and d.closed_cycle == v for d in ds), 'VI6', a)
        # DV10, DV11: against the barrier one effective TICK before
        for _, then, old in earlier:
            if history and len(history.steps) > 1 and history.steps[-1][0] == then < w.last_settle_ns:
                closed, was, grace, _ = old[a]
                for i, b in was.items():
                    d = m.slot(i)
                    if d.state and not b[48] and d.legs & CLAIM:
                        want = finding(history, a, i, was, closed)
                        need(want == (OPENED if OPENED <= d.state <= WITHDRAWN else d.state), 'DV11', i)
                        same = [(m.slot(j).turn, x[48]) for j, x in was.items() if j != i and (x[48] or j < i) and OPENED <= m.slot(j).state <= WITHDRAWN
                                and error_place(m.slot(j)) == error_place(d)]
                        need(d.state > WITHDRAWN or (d.turn, d.beside) == (len(same) + 1, sum(n for n, state in same if state <= OPENED)), 'DV11', i)
                        need(d.state > WITHDRAWN or bool(d.marks & SET_ASIDE) == (grace == 0)
                             or any(int.from_bytes(x[60:], 'little') and x[49] == closed for x in was.values()), 'DV10', i)
        # DV9: clean barriers
        if m.clean:
            need(not any(d.legs & CLAIM and d.state == NO_CLAIM or d.state == OPENED and d.legs & VERDICT for d in everything), 'DV9', a)
    return bad


def finding(history, a, h, was, v):
    """The state in which the step leaves the claim in slot h when no verdict or last day follows: from the claim, the statements, the
    approval, and the disputes as they were at the barrier before the step (`was`) or taken in by it at a lower place. An account can be
    opened and a part arrive behind the TICK and before the CHECKPOINT, so what was there is read from the records before the TICK."""
    m = history.m
    d, (p, S) = m.slot(h), history.steps[-1]
    last = (S - 1) // DAY_NS - m.START_DAY
    received = max(p // DAY_NS - m.START_DAY, min(last, d.claim_s // 86_400 - 1))
    met = []                                                # (dispute, its state and credit when this claim is looked at)
    for i, b in was.items():
        e = m.slot(i)
        if i != h and OPENED <= e.state <= WITHDRAWN and (b[48] or i < h):
            met.append((e, b[48] or OPENED, int.from_bytes(b[60:], 'little')))
    if a not in history.opened:
        return 7
    if d.shown_on > v or d.posted_on > last:
        return 8
    if d.shown_on and d.posted_on < m.statement(a, d.shown_on - 1).cut_day - m.START_DAY:
        return 8
    if d.shown_on < v and d.posted_on > m.statement(a, d.shown_on).cut_day - m.START_DAY:
        return 8
    if d.reason != NOT_CREDITED and history.posts.get((d.approval_slot, d.part), (0, len(history.steps)))[1] == len(history.steps):
        return 8
    if any(state != WITHDRAWN and e.reason == d.reason and error_place(e) == error_place(d) for e, state, _ in met):
        return 9
    if d.reason != 1 and d.shown_on < v and m.START_DAY + received - m.statement(a, d.shown_on).cut_day > 60:
        return 10
    if d.reason != NOT_CREDITED:
        gone = sum(e.disputed if state == OPENED else x for e, state, x in met if e.reason != NOT_CREDITED and e.approval_slot == d.approval_slot)
        if m.slot(d.approval_slot).posted <= gone:
            return 11
    return OPENED


def snap(m):
    if m.R < 11:
        return eight.snap(m), None, None
    return old_code(m, lambda: eight.snap(m)), m.slot(0).last_settle_ns, [
        (m.ledger(a).cycles_closed, {m.Q0 + a * m.D + k: bytes(m.dispute(a, k).b) for k in range(m.D)}, m.ledger(a).grace, m.ledger(a).past_due) for a in range(m.A)]
