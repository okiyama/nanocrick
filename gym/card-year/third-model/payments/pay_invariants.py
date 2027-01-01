"""The invariants of payments completed as predicates over a table of model A at a barrier: those of version 8, some in another
form, and VY1 to VY10 (payments-design.md, section 12).

Version 8's code (../interest/interest_invariants.py) judges a table from which returned payments, the interest that they added
and the held money are taken out. What that hides is judged here on the table itself. The recount is a third way to say the
rule: it knows no running sum, no kept figure and no mark, but every purchase, payment, fee and charge of the ingress with the
days on which it was owed, and leaves out the payments that came back."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_invariants as eight
from interest_a import DAY_NS, interest, minimum8, u
from pay_a import CREDITED, KEPT_DAYS, KEPT_STATEMENTS, MINIMUM_MISSED, NOT_OPEN, R_PAYMENTS, RETURN_DAYS, RETURNED, TOO_LATE

GONE = 'INV-014', 'INV-030', 'INV-031', 'INV-033', 'INV-036', 'INV-037', 'VI1', 'VI2', 'WIRE-023'
MAX = 99_999_999


class History(eight.History):
    """What the ingress says: of each place what was accepted, and the steps that credited it and took it back."""
    def __init__(self, m):
        super().__init__(m)
        self.at, self.refused, self.records = {}, {}, {}

    def feed(self, r, did):
        m = self.m
        cat = u(r, 20, 2) if r[22] == 1 else 0
        if m.R != R_PAYMENTS or cat not in (5, 20):
            super().feed(r, did)
            if did == 'tick' and m.R == R_PAYMENTS:
                self.step()
            return
        if did.startswith('dead') or did == 'after-end':
            return
        a, n, x = u(r, 64, 4) - 1, min(u(r, 68, 2), m.PLACES), u(r, 24, 8)
        got = self.records.setdefault(a, [0, 0, 0, 0])      # payments, their sum, copies, their sum
        said = x, u(r, 8 if cat == 5 else 72, 8)
        y = self.at.setdefault((a, n), dict(pay=None, back=None, refused=0, total=0, unfit=0, credited=None, returned=None, late=False))
        if cat == 5:
            got[0] += 1
            got[1] += x
            if n < m.PLACES and y['pay'] in (None, said):
                if y['pay']:
                    got[2] += 1
                    got[3] += x
                elif y['back'] not in (None, said):
                    y['back'], y['unfit'] = None, y['unfit'] + 1
                y['pay'] = said
            else:
                y['refused'] += 1
                y['total'] += x
        elif n < m.PLACES and y['back'] is None and y['pay'] in (None, said):
            y['back'] = said
        else:
            y['unfit'] += 1

    def step(self):
        i, (p, _) = len(self.steps) - 1, self.steps[-1]
        f = p // DAY_NS
        for y in self.at.values():
            if y['pay'] and not y['credited']:
                y['credited'] = i, f
            if y['credited'] and y['back'] and not y['returned'] and not y['late']:
                if f - y['credited'][1] <= RETURN_DAYS:
                    y['returned'] = i, f
                else:
                    y['late'] = True

    def sums(self, a, charged):                             # VI5 has the form of the recount
        if self.m.R != R_PAYMENTS:
            return super().sums(a, charged)
        m = self.m
        return [m.statement(a, c).interest_sum for c in range(min(m.ledger(a).cycles_closed, m.C))] + [m.ledger(a).interest_sum]

    def recount(self, a, known=None):
        """The account as if the payments returned up to step `known` had never been credited, up to the end of that step.
        Gives for each cycle its sum, its interest and whether its full-balance test failed, and the functions of a day."""
        m = self.m
        known = len(self.steps) - 1 if known is None else known
        st = [m.statement(a, c) for c in range(min(m.ledger(a).cycles_closed, m.C))]
        cuts = [next(i for i, (p, S) in enumerate(self.steps) if p // DAY_NS <= z.closing_day < S // DAY_NS) for z in st]
        k = sum(i <= known for i in cuts)
        end = self.steps[known][1] // DAY_NS - 1
        first, rate = self.opened.get(a, 10**9), m.auth(a).rate
        owed = [(i, q, x) for i, q, x in self.owed.get(a, []) if i <= known]
        paid = [(*y['credited'], y['pay'][0]) for (b, _), y in self.at.items() if b == a and y['credited'] and y['credited'][0] <= known
                and not (y['returned'] and y['returned'][0] <= known)]
        fees = []                                           # (cycle, last day without it, amount)
        for c in range(1, k + 1):
            whole = st[c].late_fee if c < len(st) else m.ledger(a).cycle_late_fee
            back = [(y.returned_day - 1, y.fee_charged) for _, y in m.places(a) if y.state == RETURNED and y.returned_cycle == c and y.fee_charged]
            fees += [(c, *(back[0] if back else (st[c - 1].due_day, whole)))]
        fees = [f for f in fees if f[1] <= end]
        costs = []

        def balance(d):
            return (sum(x for _, q, x in owed if q <= d) - sum(x for _, q, x in paid if q <= d)
                    + sum(x for _, q, x in fees if q < d) + sum(x for q, x in costs if q < d))

        def bought(c, d):
            return sum(x for i, q, x in owed if q <= d and i > (cuts[c - 1] if c else -1) and (c >= k or i <= cuts[c]))
        cycles, before = [], False
        for c in range(k + 1):
            last, z = st[c].closing_day if c < k else end, st[c - 1] if c else None
            days = range(max(first, z.closing_day + 1 if z else m.START_DAY), last + 1)
            short = 0
            if z:
                stood = (sum(x for i, _, x in owed if i <= cuts[c - 1]) - sum(x for i, _, x in paid if i <= cuts[c - 1])
                         + sum(x for b, _, x in fees if b < c) + sum(x for _, x in costs))
                short = stood - sum(x for i, q, x in paid if i > cuts[c - 1] and q <= z.due_day and (c >= k or i <= cuts[c]))
                cycles[-1]['missing'] = short
            failed = bool(z) and z.due_day <= last and short > 0
            if before:
                q = sum(max(0, balance(d)) for d in days)
            elif failed:
                q = short * (z.due_day + 1 - z.cut_day) + sum(max(0, bought(c, d) if d <= z.due_day else balance(d)) for d in days)
            else:
                q = 0 if c < k else sum(bought(c, d) for d in days)
            cycles.append(dict(sum=q, interest=interest(q, rate), began=before, failed=failed))
            if c < k:
                costs.append((last, interest(q, rate)))
            before = failed
        total = (sum(x for _, _, x in owed) - sum(x for _, _, x in paid) + sum(x for _, _, x in fees) + sum(x for _, x in costs))
        return dict(cycles=cycles, total=total, balance=balance, bought=bought, end=end, first=first, cuts=cuts[:k], k=k)


def without_returns(m):
    """Takes returned payments, what they added and held money out of the table."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}, m.slot_count
    now = m.START_DAY + m.slot(0).days_closed
    for a in range(m.A):
        s, led, places = m.auth(a), m.ledger(a), [y for _, y in m.places(a)]
        back = [(y.returned_cycle, y.amount + y.interest_added) for y in places if y.state == RETURNED]
        for c in range(min(led.cycles_closed, m.C)):
            t = m.statement(a, c)
            t.previous_balance -= sum(x for r, x in back if r < c)
            t.new_balance -= sum(x for r, x in back if r <= c)
        led.posted_balance -= sum(x for _, x in back)
        led.returned_interest = 0
        s.open_to_buy += sum(x for _, x in back) + sum(y.held for y in places if y.state == CREDITED and now - y.credited_day <= RETURN_DAYS)
    m.slot_count = m.old
    return keep


def put_back(m, keep):
    m.slot_count = keep[1]
    for h, s in m.slots.items():
        s.b[:] = keep[0].get(h, bytes(64))


def check(m, earlier=(), history=None):
    if m.R != R_PAYMENTS:
        return eight.check(m, [e[0] for e in earlier], history)
    for a in range(m.A):
        for c in range(m.C):
            m.statement(a, c)
    keep = without_returns(m)
    bad = [v for v in eight.check(m, [e[0] for e in earlier], history) if v.split()[0] not in GONE]
    put_back(m, keep)
    now = m.START_DAY + m.slot(0).days_closed

    def need(ok, name, *where):
        if not ok:
            bad.append(' '.join(map(str, (name, *where))))
    for h in range(m.Y0, m.H0):                             # VY2, and the bytes that nobody claims
        y = m.slots.get(h)
        if y is None:
            continue
        a, n = divmod(h - m.Y0, m.PLACES + 1)
        b, last, days = y.b, n == m.PLACES, y.returned_day - y.credited_day
        need(not b[1], 'INV-013', h)
        need(y.legs < 4 and y.state <= 2 and y.marks < 4 and not (last and any(b[4:8] + b[12:16] + b[24:] + b[:1])), 'VY2', h)
        need((not y.legs) == (not y.amount) and y.amount <= MAX and y.held <= y.amount, 'VY2', h)
        need(not y.state or y.legs & 1 and y.credited_day <= max(now, m.START_DAY), 'VY2', h)
        need(y.state != RETURNED or y.legs == 3 and 0 <= days <= RETURN_DAYS and y.credited_cycle <= y.returned_cycle and not y.marks & TOO_LATE, 'VY2', h)
        need(y.state or not any(b[32:]), 'VY2', h)
        need(all(not getattr(y, f'sum{j}') or y.state == RETURNED and y.credited_cycle + j < y.returned_cycle for j in range(3)), 'VY2', h)
        need(y.state == RETURNED or not any(b[40:48] + b[54:60]) and not y.marks & MINIMUM_MISSED, 'VY2', h)
        need(not y.marks & TOO_LATE or y.state == CREDITED and y.legs == 3 and now - y.credited_day > RETURN_DAYS, 'VY2', h)
        need(not y.fee_charged or y.marks & MINIMUM_MISSED, 'VY5', h)
        need(y.interest_added >= 0 and (not y.interest_added or y.credited_cycle < y.returned_cycle), 'VY6', h)
        need(bool(y.refused_count) == bool(y.refused_sum) and y.refused_count <= y.refused_sum <= y.refused_count * MAX, 'VY1', h)
        if m.clean:
            need(bool(y.state) == bool(y.legs & 1) and (y.legs != 3 or y.state == RETURNED or y.marks & TOO_LATE), 'VY2', h)
    for a in range(m.A):
        s, led, places = m.auth(a), m.ledger(a), [y for _, y in m.places(a) if y.state]
        v = led.cycles_closed
        st = [m.statement(a, c) for c in range(min(v, m.C))]
        back = [y for y in places if y.state == RETURNED]
        need(-m.PLACES * MAX <= led.posted_balance < 2**58 and 0 <= led.interest_sum < 2**63, 'WIRE-023', a)
        need(led.grace < 4 and (v or not led.grace), 'VI2', a)
        need(led.returned_interest == sum(y.interest_added for y in back if y.returned_cycle == v), 'VY6', a)
        held = sum(y.held for y in places if y.state == CREDITED and now - y.credited_day <= RETURN_DAYS)
        if m.clean:                                         # VY4: what V14 says, with the held money
            need(s.open_to_buy == s.credit_limit - led.posted_balance - led.confirmed_holds - held, 'VY4', a)
        for c in range(len(st) + 1):
            cut = c < len(st)
            t = st[c] if cut else led
            paid = t.payments if cut else t.cycle_payments
            need(paid == sum(y.amount for y in places if y.credited_cycle == c), 'VY3', a, c)
            fee, due = t.late_fee if cut else t.cycle_late_fee, t.flags & 1 if cut else t.past_due
            if cut:
                need(t.flags < 4 and (c or not t.flags & 2), 'VI2', a, c)
                added = sum(y.interest_added for y in back if y.returned_cycle == c)
                need(t.minimum_due == minimum8(t.new_balance, t.late_fee, interest(t.interest_sum, s.rate) + added), 'INV-030', a, c)
            if not c:
                need(not due and not fee, 'VY5', a, c)
                continue
            z = st[c - 1]
            made = z.due_day < (t.closing_day if cut else now)
            own = [y for y in places if y.credited_cycle == c]
            in_time = [y for y in own if y.credited_day <= z.due_day]
            stands = sum(y.amount for y in in_time if y.state == CREDITED or y.returned_cycle > c)
            need(due == (made and stands < z.minimum_due), 'VY5', a, c)
            later = sum(y.amount for y in in_time if y.state == CREDITED or y.returned_cycle > c + 1)
            missed = [y for y in own if y.marks & MINIMUM_MISSED]
            need(len(missed) <= 1 and (made and later < z.minimum_due) == bool(due or missed), 'VY5', a, c)
            fees = [y for y in back if y.returned_cycle == c and y.fee_charged]
            again = m.REPEAT if any(x.late_fee for x in st[max(0, c - 6):c]) else m.FIRST
            for y in fees:
                q = y.credited_cycle
                limit = st[q - 1].minimum_due
                if q < c and st[q].due_day < y.returned_day:
                    limit = min(limit, st[q].minimum_due)
                need(q >= c - 1 and y.fee_charged == min(again, limit) == fee, 'VY5', a, c)
            need(len(fees) <= 1 and (fees or fee == (min(again, z.minimum_due) if due else 0)), 'VY5', a, c)
        if history and history.steps:
            judge_history(m, a, history, need)
        for _, old in earlier:
            for h, x in old.items():
                y = m.slots[h]
                if y.b[:4] + y.b[8:12] + y.b[16:24] != x[:4] + x[8:12] + x[16:24]:
                    need(y.refused_count >= int.from_bytes(x[8:12], 'little') and y.returns_refused >= int.from_bytes(x[2:4], 'little')
                         and (x[0] & ~y.legs) in (0, 2) and (not x[0] & 1 or y.legs & 1), 'VY10', h)
                need(y.state >= x[48] and not x[49] & ~y.marks and (not x[48] or y.b[4:8] + y.b[24:36] + y.b[50:54] == x[4:8] + x[24:36] + x[50:54])
                     and (x[48] < 2 or y.b[32:36] + y.b[40:60] == x[32:36] + x[40:60]), 'VY10', h)
    return sorted(set(bad))


def judge_history(m, a, h, need):
    got = h.records.get(a, [0, 0, 0, 0])
    first = m.Y0 + a * (m.PLACES + 1)
    slots = {n: m.slots[first + n] for n in range(m.PLACES + 1) if first + n in m.slots}
    # VY1: every accepted payment is in a place, or counted as refused, or the same record again
    held = [y.amount for n, y in slots.items() if y.legs & 1]
    need(got[0] == len(held) + sum(y.refused_count for y in slots.values()) + got[2]
         and got[1] == sum(held) + sum(y.refused_sum for y in slots.values()) + got[3], 'VY1', a)
    for n, y in slots.items():                              # VY8: each place is what its records say
        w = h.at.get((a, n))
        if w is None:
            need(not any(y.b), 'VY8', a, n)
            continue
        said = w['pay'] or w['back'] or (0, 0)
        want = (bool(w['pay']) + 2 * bool(w['back']), *said, w['refused'], w['total'], min(65_535, w['unfit']))
        need((y.legs, y.amount, y.paid_ns, y.refused_count, y.refused_sum, y.returns_refused) == want, 'VY8', a, n)
        need((y.state, y.marks & TOO_LATE) == ((2 if w['returned'] else 1 if w['credited'] else 0), int(w['late'])), 'VY8', a, n)
        need(y.credited_day == (w['credited'] or (0, 0))[1] and y.returned_day == (w['returned'] or (0, 0))[1], 'VY8', a, n)
    now, led = h.recount(a), m.ledger(a)
    v, cycle = led.cycles_closed, now['cycles'][-1]
    for n, y in slots.items():                              # VY8: the cent-days kept of the cycles that had closed when it came back
        for j in range(3):
            c = y.credited_cycle + j
            if y.state == RETURNED and c < y.returned_cycle:
                need(getattr(y, f'sum{j}') == min(now['cycles'][c]['sum'], 2**32 - 1), 'VY8', a, n)
    # VY9: as if the returned payments had never been credited
    need(now['total'] == led.posted_balance and cycle['sum'] == led.interest_sum, 'VY9', a)
    need((cycle['began'], cycle['failed']) == (led.grace & 1, led.grace >> 1), 'VY9', a)
    for c, i in enumerate(now['cuts']):                     # a cut statement: as was known when it was cut
        t, then = m.statement(a, c), h.recount(a, i)
        need((t.interest_sum, bool(t.flags & 2)) == (then['cycles'][c]['sum'], then['cycles'][c]['failed']), 'VI5', a, c)
    judge_shares(m, a, h, now['cuts'], need)
    ends = [m.statement(a, c).closing_day for c in range(v)]
    for d in range(max(m.START_DAY, now['end'] + 1 - KEPT_DAYS), now['end'] + 1):    # VY7: the kept figures
        want = (now['balance'](d), now['bought'](sum(e < d for e in ends), d)) if d >= now['first'] else (NOT_OPEN, 0)
        need((m.balance_on(a, d), m.purchases_on(a, d)) == want, 'VY7', a, d)
    for c in range(max(0, v - KEPT_STATEMENTS), v):
        x = now['cycles'][c]
        need((m.kept(a, c, 'missing'), m.kept(a, c, 'charged'), m.kept(a, c, 'next_charged')) == (x['missing'], x['interest'], x['failed']), 'VY7', a, c)


def judge_shares(m, a, h, cuts, need):
    """VY8: of the payments that one step took back, which has the interest that they added, and which the mark."""
    back = {}
    for (b, n), w in h.at.items():
        if b == a and w['returned']:
            back.setdefault(w['returned'][0], {})[n] = sum(k < w['credited'][0] for k in cuts), w['credited'][1]
    for i, group in back.items():
        v = sum(k < i for k in cuts)                        # the running cycle of the step
        added = sum(y['interest'] - x['interest'] for x, y in zip(*(h.recount(a, k)['cycles'][:v] for k in (i - 1, i)))) if v else 0
        first = min((n for n, (c, _) in group.items() if c < v), default=None)
        for n, (c, day) in group.items():
            y = m.place(a, n)
            need(y.interest_added == (added if n == first else 0), 'VY8', a, n)
            if y.marks & MINIMUM_MISSED:
                due = m.statement(a, c - 1).due_day if c else -1
                need(n == min((k for k, (e, d) in group.items() if e == c and d <= due), default=None), 'VY8', a, n)


def snap(m):
    if m.R != R_PAYMENTS:
        return eight.snap(m), None
    for a in range(m.A):
        for c in range(m.C):
            m.statement(a, c)
    places = {h: bytes(m.slots[h].b) for h in range(m.Y0, m.H0) if h in m.slots}
    marks = [(m.ledger(a).cycles_closed, m.ledger(a).grace) for a in range(m.A)]
    keep = without_returns(m)
    got = eight.snap(m)
    put_back(m, keep)
    return (got[0], marks), places
