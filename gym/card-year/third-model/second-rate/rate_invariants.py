"""The invariants of the rules version with a second rate as predicates over a table of model A at a barrier: V1 to V30, VL, VP and
VI, some of them in the form of this version, and VA1 to VA7.

Version 7's code (../approval-parts/parts_invariants.py) judges a table from which the interest and the offer are taken out. What
that hides is judged here on the table itself, by statements of what must be true and not by the split of the models. VA5 (and the
part of VA2 that needs it) is a third program: Account keeps a list of debits and puts every payment on them, cent block by cent
block, in the words of 12 CFR 1026.53; it reads the ingress and never the table."""
import collections
import os
import sys
from fractions import Fraction
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_invariants as eight
from rate_a import (DAY_NS, DEFERRED, ENDED, F, IN_OFFER, PROMOTIONAL, RECEIVED, REFUSED_NOT_OPEN, REFUSED_RATE, RUNNING, charges, closing,
                    date, dom, later, minimum8, u)

parts = eight.parts
GONE = 'INV-030', 'WIRE-023'


class Debit:
    def __init__(self, whose, cents, day):
        self.whose, self.left, self.gross, self.day, self.billed = whose, cents, cents, day, False


class Account:
    """One account, from the messages alone."""
    def __init__(self, h, a):
        self.h, self.a, self.items, self.credit = h, a, [], 0
        self.sums, self.marks, self.accrued = {'S': 0, 'O': 0}, {'S': 0, 'O': 0}, 0
        self.bills, self.paid, self.fee, self.late, self.offer, self.bits = [], 0, 0, 0, None, {}
        self.bought, self.met = 0, 0                        # of the offer in this cycle: purchases, and what took them off

    # -- one step
    def step(self, p, S):
        h, a = self.h, self.a
        first, last, w = p // DAY_NS, S // DAY_NS, (S - 1) // DAY_NS
        self.S = S
        opened = h.opening.get(a)                           # (cycle day, rate)
        new = []
        for app, x in h.posted.pop(a, {}).items():
            if app not in self.bits:
                self.bits[app] = self.belongs(app)
            new.append(Debit('O' if self.bits[app] and self.runs() else 'S', x, w))
        turn = self.turn(first)
        for whose in 'OS' if turn else 'SO':
            for i in new:
                if i.whose == whose:
                    x = min(self.credit, i.left)            # a credit is used by the debits as they post
                    self.credit -= x
                    i.left -= x
                    self.met += x * (whose == 'O')
        self.items += new
        self.bought += sum(i.gross for i in new if i.whose == 'O')
        self.pay(h.money.pop(a, 0), turn)
        if self.offer is None and a in h.offers and a not in h.judged:
            h.judged[a] = self.take_in(h.offers[a], opened, w)
        for d in range(first, last):
            if not opened:
                continue
            self.day(d)
            self.due(d)
            if dom(d) == opened[0]:
                self.close(d, last, opened)

    def belongs(self, app):
        if not self.runs():
            return False
        n, asked, claimed = self.offer, self.h.asked.get(app), self.h.claimed[app]
        second, x = asked if asked and app in self.h.approved else claimed
        return n['first'] <= second // 86_400 + self.h.m.START_DAY - 1 <= n['last'] and x >= n['least']

    def runs(self):
        return self.offer is not None and not self.offer['over']

    def take_in(self, terms, opened, w):
        kind, rate, least, window, further = terms
        if not opened:
            return REFUSED_NOT_OPEN
        if not rate < opened[1]:
            return REFUSED_RATE
        ends = [d for d in range(w, w + 31 * (window + further + 2)) if dom(d) == opened[0]]
        self.offer = dict(kind=kind, rate=rate, least=least, first=ends[0] + 1, last=ends[window], end=ends[window + further], over=False)
        return RUNNING

    def turn(self, d):
        """Whether day d lies in the last two cycles of a deferred-interest offer: at most one closing day before the last one."""
        if not self.runs() or self.offer['kind'] != DEFERRED:
            return False
        return sum(dom(k) == dom(self.offer['end']) for k in range(d, self.offer['end'])) <= 1

    def pay(self, x, turn):
        bill = self.bills[-1] if self.bills else None
        least = max(0, bill['minimum'] - self.paid) if bill else 0
        self.paid += x
        by_rate = 'OS' if turn else 'SO'
        # the required minimum: the lower rate first; the excess: the higher first, or the deferred balance; what no bill has: the same
        for rows, limit in ((('O', True), ('S', True)), min(x, least)), (tuple((w, True) for w in by_rate) + tuple((w, False) for w in by_rate), None):
            for whose, billed in rows:
                for i in self.items:
                    if i.whose == whose and i.billed == billed:
                        y = min(i.left, x if limit is None else min(limit, x))
                        i.left -= y
                        x -= y
                        self.met += y * (whose == 'O')
                        if limit is not None:
                            limit -= y
        self.credit += x

    def owed(self, whose, d=None):
        return sum(i.left for i in self.items if i.whose == whose and (d is None or i.day <= d))

    def day(self, d):
        """The balances of day d: what was not posted by then is not owed, and what was paid on it stands against the rest."""
        ahead = {w: sum(i.gross - i.left for i in self.items if i.whose == w and i.day > d) for w in 'SO'}
        S, O = self.owed('S', d) - self.credit - ahead['S'], self.owed('O', d) - ahead['O']
        all_ = max(0, S + O)
        O = min(all_, max(0, O))
        for w, x in ('S', all_ - O), ('O', O):
            fresh = sum(i.gross for i in self.items if i.whose == w and not i.billed and not i.charge and i.day <= d)
            self.sums[w] += x if self.marks[w] else fresh
        self.accrued += O

    def due(self, d):
        if not self.bills or self.bills[-1]['due'] != d:
            return
        z = self.bills[-1]
        for w in 'SO':
            left = sum(i.left for i in self.items if i.whose == w and i.billed)
            if left and not (w == 'O' and (not self.runs() or self.offer['kind'] == DEFERRED)):
                if not self.marks[w] & 1:
                    self.sums[w] += left * (d + 1 - z['cut'])
                self.marks[w] |= 2
        if self.paid < z['minimum']:
            again = any(b['fee'] for b in self.bills[-6:])
            self.late, self.fee = 1, min(self.h.m.REPEAT if again else self.h.m.FIRST, z['minimum'])
            self.charge('S', self.fee, d + 1)

    def charge(self, whose, x, day):
        if x:
            i = Debit(whose, x, day)
            i.charge = True
            y = min(self.credit, x)
            self.credit -= y
            i.left -= y
            self.met += y * (whose == 'O')
            self.items.append(i)

    def close(self, d, cut, opened):
        if len(self.bills) >= self.h.m.C:
            return
        part = lambda q, rate: int(Fraction(q * rate, 3_650_000))
        q = self.sums['S'] if self.marks['S'] else 0
        i = part(q, opened[1])
        self.charge('S', i, d + 1)
        bill = dict(q=q, mark=self.marks['S'] >> 1, there=False)
        if self.runs():
            n = self.offer
            q2 = self.sums['O'] if self.marks['O'] and n['kind'] == PROMOTIONAL else 0
            own = part(q2, n['rate'])
            self.charge('O', own, d + 1)
            i += own
            left, held = self.owed('O'), self.accrued if n['kind'] == DEFERRED else 0
            bill.update(there=d + 1 >= n['first'], bought=self.bought, met=self.met, q2=q2, held=held, mark2=self.marks['O'] >> 1)
            if d == n['end']:
                n['over'] = True
                for k in self.items:
                    k.whose = 'S'
                if left and held:
                    extra = part(held, opened[1])
                    self.charge('S', extra, d + 1)
                    i += extra
        for k in self.items:
            k.billed = True
        b = self.owed('S') + self.owed('O') - self.credit
        e = opened[0] + 23 if opened[0] <= 5 else opened[0] - 5
        bill.update(O=self.owed('O'), new=b, minimum=minimum8(b, self.fee, i), fee=self.fee, cut=cut, due=closing(cut + 21, e))
        self.bills.append(bill)
        self.items = [k for k in self.items if k.left or k.day > d]
        self.paid = self.fee = self.late = self.bought = self.met = 0
        for w in 'SO':
            self.sums[w], self.marks[w] = 0, self.marks[w] >> 1
        if not self.runs():
            self.accrued = self.sums['O'] = self.marks['O'] = 0


Debit.charge = False                                        # a fee or an interest: no purchase of the cycle


class History(eight.History):
    """What the ingress says, and Account for each account, one step behind the records."""
    def __init__(self, m):
        super().__init__(m)
        self.opening, self.offers, self.judged, self.asked, self.approved, self.claimed = {}, {}, {}, {}, set(), {}
        self.posted, self.money, self.part_seen = {}, {}, set()
        self.accounts = [Account(self, a) for a in range(m.A)] if getattr(m, 'OFFERS', 0) else []

    def feed(self, r, did):
        m, kind = self.m, u(r, 20, 2) if r[22] == 1 else 0
        super().feed(r if kind != 16 else b'\0' * 128, did if kind != 16 else 'after-end')
        if not self.accounts:
            return
        if did == 'tick':
            p, S = self.steps[-1]
            for x in self.accounts:
                x.step(p, S)
        elif kind and did.startswith(('applied', 'code')):
            h, x, second = u(r, 16, 4), u(r, 24, 8), m.sec(u(r, 8, 8))
            if kind == 1:
                self.opening[h - 1] = r[64], u(r, 66, 2)
            elif kind == 2 and did == 'code 1':
                self.approved.add(u(r, 68, 4))
            elif kind == 3:
                self.asked[h] = second, x
            elif kind == 4 and (h, r[80]) not in self.part_seen:
                self.part_seen.add((h, r[80]))
                self.claimed[h] = second, self.claimed.get(h, (0, 0))[1] + x
                to = self.posted.setdefault((h - m.P0) // m.N, collections.Counter())
                to[h] += x
            elif kind == 5:
                self.money[h - 1 - m.A] = self.money.get(h - 1 - m.A, 0) + x
            elif kind == 16:
                self.offers[h - m.O0] = r[68], u(r, 70, 2), x, r[69], r[72]


def whole_table(m, on):
    """Hides the offer from the older code, or shows it again: a table that ends before the OFFER slots."""
    m.slot_count = m.O0 if on else m.O0 + m.A * (1 + m.C)


def masked(m):
    """Takes interest and offer out of the table; gives back what puts them in again."""
    for a in range(m.A):
        for c in range(m.C):
            m.statement(a, c)
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    for a in range(m.A):
        s, led, so_far = m.auth(a), m.ledger(a), 0
        costs = [sum(charges(m, a, c)) for c in range(min(led.cycles_closed, m.C))]
        for c, i in enumerate(costs):
            t = m.statement(a, c)
            t.previous_balance -= so_far
            so_far += i
            t.new_balance -= so_far
            t.interest_sum = 0
            t.flags &= ~2
        s.rate = 0
        s.open_to_buy += so_far
        led.posted_balance -= so_far
        led.interest_sum = led.grace = 0
        for n in range(m.N):
            m.approval(a, n).flags &= ~IN_OFFER
    return keep


def put_back(m, keep):
    for h, s in m.slots.items():
        s.b[:] = keep.get(h, bytes(64))


def ordered(q, P, S, O, m, turned):
    """Whether q can be what the offer part has got of the payments P: the conditions (a) and (b) of VA1; P at most S + O."""
    lead = min(P, m, O)                                     # of the minimum, the lower rate first
    other = min(P, m) - lead
    if not (lead <= q <= O and other <= P - q <= S):
        return False
    return P - q == other or q == O if turned else q == lead or P - q == S


def thresholds(S, O, m, turned):
    """The payments from which on the standard part and the offer part of a statement are covered."""
    return 0 if S == 0 else S + O if turned else S + min(m, O), O if O <= m else S + O


def check(m, earlier=(), history=None):
    """Names of violated invariants. earlier: snapshots (snap) of earlier barriers."""
    if not getattr(m, 'OFFERS', 0):
        return eight.check(m, [e for e, _ in earlier], history)
    keep = masked(m)
    whole_table(m, True)
    bad = [v for v in parts.check(m, [e[0] for e, _ in earlier], history) if v.split()[0] not in GONE]
    put_back(m, keep)
    whole_table(m, False)
    unclosed = m.START_DAY + m.slot(0).days_closed

    def need(ok, name, where):
        if not ok:
            bad.append('%s %s' % (name, where))

    def zero(s, *spans):
        return not any(any(s.b[i:j]) for i, j in spans)
    for a in range(m.A):
        s, led, o = m.auth(a), m.ledger(a), m.offer(a)
        k = min(led.cycles_closed, m.C)
        st = [m.statement(a, c) for c in range(k)]
        zs = [m.offer_statement(a, c) for c in range(m.C)]
        cost = [charges(m, a, c) for c in range(k)]
        live, ran = o.state == RUNNING, o.state in (RUNNING, ENDED)
        need(-65_535 * 99_999_999 <= led.posted_balance < 2**58, 'WIRE-023', a)
        need(s.rate <= 10_000 and (s.status or not s.rate), 'VI4', a)
        need(led.interest_sum >= 0, 'VI1', a)
        need(led.grace < 4 and (k or not led.grace) and (not k or (led.grace & 1) == st[-1].flags >> 1 & 1), 'VI2', a)
        for c, t in enumerate(st):
            free = not t.flags & 2 and not (c and st[c - 1].flags & 2)
            need(t.interest_sum >= 0 and not (free and t.interest_sum), 'VI1', (a, c))
            need(t.flags < 4 and (c or not t.flags & 2), 'VI2', (a, c))
            need(t.minimum_due == minimum8(t.new_balance, t.late_fee, sum(cost[c])), 'INV-030', (a, c))
        # VA7: the terms, the state, the days and the zero bytes
        need(zero(o, (18, 24), (32, 40)), 'INV-013', ('offer', a))
        if not o.received:
            need(not any(o.b), 'VA7', a)
        else:
            need(o.received == 1 and (o.offer_kind == PROMOTIONAL and o.rate <= 10_000 or o.offer_kind == DEFERRED and o.rate == 0)
                 and 1 <= o.least_amount <= 99_999_999 and 1 <= o.window_cycles <= 12 and 6 <= o.further_cycles <= 36 and o.state <= 4, 'VA7', a)
            need(ran or zero(o, (11, 64)), 'VA7', a)
            need(o.state != ENDED or zero(o, (11, 12), (18, 64)), 'VA7', a)
            need(not m.clean or o.state != RECEIVED, 'VA7', a)
            need(o.state != REFUSED_RATE or s.status == 1 and o.rate >= s.rate, 'VA7', a)
        if ran:
            need(s.status == 1 and o.rate < s.rate and dom(o.first_day - 1) == s.cycle_day and o.last_day == later(o.first_day - 1, s.cycle_day, o.window_cycles)
                 and o.end_day == later(o.last_day, s.cycle_day, o.further_cycles) and (o.state == ENDED) == (o.end_day < unclosed), 'VA7', a)
            need(o.grace < 4 and o.offer_balance >= 0 and o.offer_purchases >= 0 and o.offer_interest_sum >= 0 and o.accrued_sum >= 0, 'VA7', a)
            need(o.offer_kind == PROMOTIONAL and not o.accrued_sum or o.offer_kind == DEFERRED and not o.offer_interest_sum and not o.grace, 'VA7', a)
        for c, z in enumerate(zs):
            there = c < k and ran and o.first_day <= st[c].closing_day + 1 <= o.end_day + 1
            need(zero(z, (42, 64)), 'INV-013', ('offer statement', a, c))
            need(z.status == there and (there or not any(z.b)), 'VA7', (a, c))
            if there:
                need(z.flags < 2 and min(z.offer_balance, z.offer_purchases, z.offer_paid, z.offer_interest_sum, z.accrued_sum) >= 0, 'VA7', (a, c))
                need(o.offer_kind == PROMOTIONAL and not z.accrued_sum or o.offer_kind == DEFERRED and not z.offer_interest_sum and not z.flags, 'VA7', (a, c))
                free = not z.flags and not (c and zs[c - 1].flags)
                need(not (free and z.offer_interest_sum), 'VA7', (a, c))
        # the cycles: the cut ones, and the running one as if it were cut now
        rows = [(st[c], zs[c], st[c].payments, zs[c].offer_purchases, zs[c].offer_paid, cost[c], st[c].closing_day) for c in range(k)]
        for c in range(k + 1):
            y, before = st[c - 1] if c else None, zs[c - 1] if c else None
            O = before.offer_balance if c else 0
            S = max(0, y.new_balance - O) if c else 0
            least, credit = (y.minimum_due, max(0, -y.new_balance)) if c else (0, 0)
            if c < k:
                t, z, P, bought, met, (i, own, cliff), K = rows[c]
                left = O + bought + own - met
                last = z.status and t.closing_day == o.end_day
                need(left >= 0 and z.offer_balance == (0 if last else left), 'VA3', (a, c))
                standard, over = t.new_balance - left - cliff, y and y.due_day < K
                marks = t.flags & 1, t.flags >> 1 & 1, z.flags & 1
                offer_tested = z.status and o.offer_kind == PROMOTIONAL
                accrued = z.accrued_sum
            else:
                P, bought, met, K = led.cycle_payments, o.offer_purchases, O + o.offer_purchases - o.offer_balance, closing(unclosed, s.cycle_day or 1)
                left, standard = o.offer_balance, led.posted_balance - o.offer_balance
                need(not (O or bought or left) or live, 'VA3', a)
                over, marks = y and y.due_day < unclosed, (led.past_due, led.grace >> 1, o.grace >> 1)
                offer_tested, accrued = live and o.offer_kind == PROMOTIONAL, o.accrued_sum
                need(not live or o.grace & 1 == (before.flags if c else 0), 'VA4', a)
            turned = ran and o.offer_kind == DEFERRED and K <= o.end_day <= later(K, s.cycle_day, 1)
            T = S + O
            where = (a, c)
            if P <= T and not credit:                       # VA1: nothing went beyond the statement
                need(ordered(met, P, S, O, least, turned), 'VA1', where)
            else:
                need(O <= met <= O + P - T + credit, 'VA1', where)
            need(left >= 0 and (standard >= 0 or left == 0), 'VA1', where)
            # VA4: one amount, credited by the due day, gives the past-due mark and both marks of grace
            to_s, to_o = thresholds(S, O, least, turned) if c else (0, 0)
            asked = [(marks[0], least), (marks[1], to_s), (marks[2], to_o if offer_tested else 0)]
            if not over:
                need(not any(marks), 'VA4', where)
            else:
                low = max([x for mark, x in asked if not mark], default=0)
                high = min([x - 1 for mark, x in asked if mark], default=P)
                need(low <= min(high, P), 'VA4', where)
                if c == k and m.slot(0).last_settle_ns == (y.due_day + 1) * DAY_NS:
                    need(all(bool(mark) == (P < x) for mark, x in asked), 'VA4', where)
            # VA6: what accrues never falls
            need(accrued >= (before.accrued_sum if c and live | (c < k and bool(zs[c].status)) else 0), 'VA6', where)
        # VA2 on one table
        ours = [q for q in (m.approval(a, n) for n in range(m.N)) if q.flags & IN_OFFER]
        need(not ours or ran, 'VA2', a)
        for q in ours:
            need(q.posted, 'VA2', a)
            if not q.flags & 1:                             # NO_APPROVAL: the clearing decided, whatever request came later
                need(q.request_amount >= o.least_amount and o.first_day <= m.START_DAY - 1 + q.request_s // 86_400 <= o.last_day, 'VA2', a)
        have, posted = sum(z.offer_purchases for z in zs) + o.offer_purchases, sum(q.posted for q in ours)
        need(have == posted or o.state == ENDED and have < posted, 'VA2', a)
        if history and history.steps:
            x = history.accounts[a]
            for n in range(m.N):
                need(bool(m.approval(a, n).flags & IN_OFFER) == bool(x.bits.get(m.P0 + a * m.N + n)), 'VA2', (a, n))
            need(o.state == (ENDED if x.offer and x.offer['over'] else history.judged.get(a, 0)), 'VA7', a)
            if x.offer:
                need((o.first_day, o.last_day, o.end_day) == tuple(x.offer[f] for f in ('first', 'last', 'end')), 'VA7', a)
            need((led.interest_sum, led.posted_balance - o.offer_balance) == (x.sums['S'], x.owed('S') - x.credit), 'VA5', a)
            got = o.offer_balance, o.offer_purchases, o.offer_interest_sum, o.accrued_sum
            need(got == ((x.owed('O'), x.bought, *((x.sums['O'], 0) if x.offer['kind'] == PROMOTIONAL else (0, x.accrued))) if x.runs() else (0, 0, 0, 0)),
                 'VA5', a)
            need(len(x.bills) == k, 'VA5', a)
            for c, (t, z, bill) in enumerate(zip(st, zs, x.bills)):
                need(t.interest_sum == bill['q'], 'VA5', (a, c))
                if bill['there']:
                    need((z.offer_balance, z.offer_purchases, z.offer_paid, z.offer_interest_sum, z.accrued_sum)
                         == (bill['O'], bill['bought'], bill['met'], bill['q2'], bill['held']), 'VA5', (a, c))
        for _, old in earlier:                              # VI6, and the same for the offer; V18 for the second statement and the bit
            closed, grace, own, state, cut, bits = old[a]
            need(closed != led.cycles_closed or not grace & 2 or led.grace & 2, 'VI6', a)
            need(closed != led.cycles_closed or not own & 2 or o.grace & 2 or not live, 'VI6', a)
            need(state in (RECEIVED, o.state) or state == RUNNING and o.state == ENDED, 'VA7', a)
            need(all(bytes(zs[c].b) == b for c, b in cut.items()), 'INV-018', ('offer statement', a))
            need(all(bool(m.approval(a, n).flags & IN_OFFER) == was for n, was in bits.items()), 'VA2', a)
    return bad


def snap(m):
    if not getattr(m, 'OFFERS', 0):
        return eight.snap(m), None
    marks = []
    for a in range(m.A):
        led, o, zs = m.ledger(a), m.offer(a), [m.offer_statement(a, c) for c in range(m.C)]
        marks.append((led.cycles_closed, led.grace, o.grace, o.state, {c: bytes(z.b) for c, z in enumerate(zs) if z.status},
                      {n: bool(q.flags & IN_OFFER) for n, q in ((n, m.approval(a, n)) for n in range(m.N)) if q.posted}))
    keep = masked(m)
    whole_table(m, True)
    got = parts.snap(m), None
    put_back(m, keep)
    whole_table(m, False)
    return got, marks
