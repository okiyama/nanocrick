"""Payouts and take-backs beside interest, disputes and estimates, and from version 15 on payments that come back:
seeded runs on both joined models.  From version 15 on one run in four has payments that come back and no dispute, and one in four has both.

python3 joined_payouts.py [N [FIRST [R]]]   N runs: equal tables after every record, a run that is stopped and goes on from its table,
                                            and V2, V3, DV4, DV5, VR1, VC2, VC3, VC5, VC6, VC8, VC9 and VC12 and the PAYMENT sums of VY2,
                                            V3 to VC12 as credit-balance-design.md section 10 states them, with the kept book of model A
python3 joined_payouts.py without [N [FIRST [R [FEE]]]]   N runs with disputes and payments that come back, without payouts: at every TICK after
                                            the last return balance, sum and grace are those of a run of the same records without
                                            those payments (PAY-213), or where the credit of a dispute left days below 0 those of
                                            PAY-219; the second line names these runs.  Counted apart, and not judged, are runs in which
                                            a take-back or a claim has another answer and, with a FEE, those whose late fees differ"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import joined_a
import joined_b
import joined_cases as cases
from joined_a import DAY_NS, seal

HOUR = cases.HOUR


def tick(t): return seal(bytes(8) + t.to_bytes(8, 'little') + bytes(6) + b'\xFC' + bytes(21) + b'\1' + bytes(83))
def checkpoint(e, t): return seal(e.to_bytes(8, 'little') + t.to_bytes(8, 'little') + bytes(6) + b'\xFF' + bytes(21) + b'\1' + bytes(83))


def drawn(seed, R=14, fee=None):
    """(parameters, records in stream order); with a fee: disputes and returns in every run, that late fee and no payout"""
    r = random.Random(seed)
    par = dict(R=R, A=1, START_DAY=21_184, DAYS=r.choice((70, 100, 130)), N=8, I=4, F=8, D=8, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100,
               PAYOUT_DAYS=r.choice((0, 2, 5, 6)), PAYOUT_CYCLES=r.choice((0, 2, 2, 3)))
    if fee is not None:
        par.update(LATE_FEE_FIRST=fee, LATE_FEE_REPEAT=fee, PAYOUT_CYCLES=0)
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows = cases.Records(par), []
    g = k.g
    returns = R >= 15 and seed % 2 or fee is not None       # payments that come back
    cycle_day, limit = r.choice((1, 1, 15)), r.choice((100_000, 300_000, 99_999_999))
    shown = lambda d: sum(1 for c in range(g.C) if joined_a.date(g.START_DAY + d - 1).toordinal() > joined_a.date(closes(c)).toordinal())

    def closes(c):
        first = joined_a.date(g.START_DAY)
        month = first.month - 1 + c
        return (first.replace(year=first.year + month // 12, month=month % 12 + 1, day=cycle_day) - joined_a.date(0)).days
    add = lambda d, x, h=None: rows.append((g.START_NS + (d - 1) * DAY_NS + (r.choice((2, 11, 11, 12, 23)) if h is None else h) * HOUR + HOUR // 2 + len(rows), x))
    add(0, k.open(0, limit, cycle_day, r.choice((0, 2_400, 3_650, 9_999))), 20)
    n, refunds, claims = 0, 0, 7 * (fee is None and returns and seed % 4 == 1)                 # seven: no dispute in this run
    for _ in range(r.randint(1, 4)):
        x, d = r.choice((3, 10, 30, 50, 60)) * 1_000 * r.randint(1, 2), r.choice((1, 1, 5, 20, 28, 32, 40))
        kind = r.choice(('buy', 'buy', 'parts', 'estimate', 'hold'))
        for q in k.ask(0, n, x, mark=(1, 0) if kind == 'estimate' else (0, 0)):
            add(d, q, 11)
        posted = [(d, x, 0)]
        if kind == 'parts':
            posted = [(d, x // 2, 0), (d + r.choice((3, 10, 33)), x - x // 2, 1)]
        elif kind == 'estimate':
            posted = [(d + r.choice((1, 9, 25, 33)), r.choice((x, x // 2)), 0)]
        elif kind == 'hold':
            posted = []
        for i, (day, y, part) in enumerate(posted):
            add(day, k.clear(0, n, y, part, int(len(posted) > i + 1)), 11)
            if kind != 'hold' and r.random() < .5 and claims < 7:
                q = day + r.randint(1, 40)
                add(q, k.claim(0, claims, n, r.choice((y, y, y // 2)), day, shown(day), part))
                if r.random() < .8:
                    add(q + r.randint(0, 40), k.verdict(0, claims, r.choice((y, y // 2)), r.choice((1, 1, 1, 2, 3))))
                claims += 1
        for _ in range(r.choice((0, 1, 1, 2))):
            q, y = d + r.randint(0, 50), r.choice((x, x, x // 2, x // 3))
            add(q, k.refund(0, refunds, n, y))
            if r.random() < .6:
                back = k.rec(15, g.Q0 + refunds, r.choice((y, y, y, y, y + 1)), (1).to_bytes(4, 'little') + bytes((r.choice((1, 2, 3)),)))
                add(q + r.choice((0, 1, 1, 1, 2)), back)
            refunds += 1
        n += 1
    if limit < 10**7 and r.random() < .5:                   # a credit that a hold claims beyond the limit
        d = r.randint(3, 60)
        add(d, k.pay(0, 9, 150_000))
        for q in k.ask(0, n, limit + r.choice((20_000, 100_000)), mark=(r.choice((0, 1)), 0)):
            add(d + 1, q, 11)
        add(d + 1, k.rec(14, g.Y0, 1, (1).to_bytes(4, 'little')))
        if r.random() < .5:
            add(d + r.randint(2, 40), k.clear(0, n, limit))
    for p in range(r.randint(0, 5)):
        d, x = r.randint(2, 95), r.choice((2_500, 10_000, 40_000, 100_000, 150_000))
        add(d, k.pay(0, p, x))
        if returns and r.random() < .7:
            paid = rows[-1][0]
            add(d + r.choice((0, 1, 3, 8, 25, 40, 60, 62)), None)
            rows[-1] = rows[-1][0], k.bounce(0, p, x if r.random() < .95 else x + 1, paid)
    for _ in range(r.randint(0, 6)):
        add(r.randint(1, 95), k.rec(14, g.Y0, 1, (1).to_bytes(4, 'little')))
    rows = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:])) for t, x in rows if g.OPEN_NS <= t < g.END_NS and (fee is None or x[20] != 14)]
    hours, t = [], g.START_NS
    sparse = r.random() < .5                                # a stream with long steps
    while t <= g.END_NS:
        if t % DAY_NS == 0 and (not sparse or r.random() < .7) or t % DAY_NS == 12 * HOUR and r.random() < .3 or t == g.END_NS:
            hours.append((t, tick(t)))
        t += 12 * HOUR
    return par, [x for _, x in sorted(rows + hours, key=lambda e: e[0])]


def off(q): return q.refund_amount - q.debit
def put_on(q): return off(q) - q.stays


def broken(m, day_ends):
    """What does not hold of a table of model A."""
    out, a, g = [], 0, m
    led, s, v, k = m.ledger(a), m.auth(a), m.ledger(a).cycles_closed, m.PAYOUT_CYCLES
    backs, ds = [q for q in m.refunds(a) if q.state], m.disputes(a)
    paid = [m.payout(a, y) for y in range(1, m.Y)]
    paid = [q for q in paid if q.state]
    gone = [y for _, y in m.places(a) if y.state == 2]
    i = lambda c: m.statement(a, c).interest_sum * s.rate // 3_650_000
    x = lambda c: (sum(off(q) for q in backs if q.credited_cycle == c) - sum(put_on(q) for q in backs if q.state == 2 and q.taken_back_cycle == c)
                   - sum(y.amount + y.interest_added for y in gone if y.returned_cycle == c)
                   + sum(d.credited + d.fee_credited + d.interest_credited for d in ds if d.state > 1 and d.closed_cycle == c) - sum(q.amount for q in paid if q.cycle == c))
    prior = 0
    for c in range(min(v, m.C)):
        z = m.statement(a, c)
        if z.new_balance != prior + z.purchases + z.late_fee + i(c) - z.payments - x(c):
            out.append('V3')
        prior = z.new_balance
    if led.posted_balance != prior + led.cycle_purchases + led.cycle_late_fee - led.cycle_payments - (x(v) if v <= m.C else 0):
        out.append('V2')
    book = m.book(a)
    if gone and m.disputed(a):                              # PAY-215, -216
        n, ended = min(v, m.C), [d for d in ds if d.state > 1]
        if sum(d.fee_credited for d in ended) != sum(book.fee(i) - book.K(i, n) for i in range(n)) + sum(y.fee_charged for y in gone if y.marks & joined_a.FEE_AGAIN):
            out.append('DV4')
        if sum(d.interest_credited for d in ended) != sum(i(c) for c in range(n)) + sum(y.interest_added for y in gone) - sum(book.J(i, n) for i in range(n)):
            out.append('DV5')
    for _, y in m.places(a):
        if y.interest_added < 0 or any(getattr(y, 'sum%d' % j) and (y.state != 2 or y.credited_cycle + j >= y.returned_cycle) for j in range(3)):
            out.append('VY2')
    for q in backs:
        if q.stays > off(q) or q.stays and q.state != 2 or q.raised > q.refund_amount:
            out.append('VC7')
    for t in range(min(v, m.C) + 1) if not gone else ():     # DISP-127 and -128 speak of no account with a payment that came back
        for name, field, lost in (('DV4', 'fee_credited', lambda i: book.fee(i) - book.K(i, t)), ('DV5', 'interest_credited', lambda i: book.J(i, i) - book.J(i, t))):
            if sum(getattr(d, field) for d in ds if d.state > 1 and d.closed_cycle <= t) != sum(lost(i) for i in range(min(t, v, m.C))):
                out.append(name)
    for d in ds:
        if d.refunded > d.disputed - d.credited or d.refunded and not any((q.state == 1 or d.state > 1) and q.approval_slot == d.approval_slot for q in backs):
            out.append('VR1')
    for app in {q.approval_slot for q in backs if q.approval_slot}:
        if sum(q.debit for q in backs if q.state == 1 and q.approval_slot == app) > sum(d.credited for d in ds if d.approval_slot == app):
            out.append('VR1')
    last = m.statement(a, v - 1) if 1 <= v <= m.C else None
    unheard = any(m.approval(a, n).response in (6, 12) for n in range(m.N))
    if last and last.closing_day == day_ends and k and v >= k and not unheard:
        if all(m.statement(a, c).new_balance < 0 for c in range(v - k, v)) and s.credit_limit - led.confirmed_holds - m.held(a, day_ends + 1) >= 0:
            out.append('VC6')
    for y in range(1, m.Y):
        q = m.payout(a, y)
        if not q.state:
            continue
        if y <= m.asked:
            if day_ends == q.day and not unheard:
                late = i(v - 1) if last and last.closing_day == q.day else 0
                aged = any(p.day == q.day for p in (m.payout(a, z) for z in range(m.asked + 1, m.Y)) if p.state)
                room = s.credit_limit - led.confirmed_holds - m.held(a, q.day + 1)
                if led.posted_balance != min(0, room) + late or aged or q.marks != (room < 0):
                    out.append('VC5')
            if y != 1 + (q.day - m.START_DAY) // (m.PAYOUT_DAYS + 1):
                out.append('VC2')
        elif m.statement(a, q.cycle).new_balance or any(m.statement(a, c).new_balance >= 0 for c in range(q.cycle - k + 1, q.cycle)):
            out.append('VC3')
    for q in backs:
        since = any(p.day >= q.credited_day for p in paid)
        if q.state == 1 and (since and not q.marks & 16 or q.marks & 16 and not paid) or q.state == 2 and q.marks & 16:
            out.append('VC8')
    free = [m.approval(a, n) for n in range(m.N)]
    if not any(q.response in (6, 12) for q in free) and led.posted_balance + led.confirmed_holds - s.credit_limit > \
            sum(q.posted for q in free if q.flags or q.state == 6) + sum(i(c) + m.statement(a, c).late_fee for c in range(min(v, m.C))) + led.cycle_late_fee \
            + sum(y.amount + y.interest_added for y in gone):
        out.append('VC9')
    came = sum(m.statement(a, c).payments for c in range(min(v, m.C))) + led.cycle_payments + sum(off(q) if q.state == 1 else q.stays for q in backs) \
        + sum(d.credited + d.fee_credited + d.interest_credited for d in ds if d.state > 1)
    if sum(q.amount for q in paid) > came:
        out.append('VC12')
    return out


def one(seed, R, seen, make=(joined_a.Model, joined_b.Model), judge=True):
    """None, or what goes wrong first in the run."""
    par, recs = drawn(seed, R)
    a, b = (m(**par) for m in make)
    stop = random.Random(seed).randrange(len(recs))
    for n, x in enumerate(recs):
        a.push(x)
        b.push(x)
        if x[22] == 0xFC or a.dlq:
            if bytes(a.t) != bytes(b.t) or a.dlq:
                t = int.from_bytes(x[8:16], 'little')
                odd = [h for h in range(0, len(a.t), 64) if a.t[h:h + 64] != b.t[h:h + 64]]
                return seed, 'day %.1f' % ((t - a.START_NS) / DAY_NS), [(a.kind(h // 64), h // 64, [i for i in range(64) if a.t[h + i] != b.t[h + i]]) for h in odd][:4], len(a.dlq)
            t = int.from_bytes(x[8:16], 'little')
            bad = broken(a, t // DAY_NS - 1 if t % DAY_NS == 0 else None) if judge else []
            if bad:
                return seed, 'day %.1f' % ((t - a.START_NS) / DAY_NS), sorted(set(bad))
        if n == stop and R < 21:
            for m in (0, 1):
                fresh = make[m](**par)
                fresh.load(bytes((a, b)[m].t), 1)
                a, b = (fresh, b) if m == 0 else (a, fresh)
    for q in a.refunds(0):
        seen['taken back'] += q.state == 2
        seen['taken back beside a dispute'] += q.state == 2 and any(d.approval_slot == q.approval_slot for d in a.disputes(0))
        seen['something stays'] += q.stays > 0
        seen['taken back with a debit'] += q.state == 2 and q.debit > 0
        seen['refused'] += q.marks >> 3 & 1
    for _, y in a.places(0):
        seen['came back'] += y.state == 2
        seen['came back after a payout'] += y.state == 2 and any(a.payout(0, z).state and y.credited_day <= a.payout(0, z).day < y.returned_day for z in range(1, a.Y))
        seen['came back beside a refund in force'] += y.state == 2 and any(q.state == 1 and off(q) and q.credited_day <= y.returned_day for q in a.refunds(0))
        seen['came back to a disputed account'] += y.state == 2 and a.disputed(0)
        seen['a fee again'] += y.marks >> 2 & 1
        seen['came back with interest'] += y.interest_added > 0
        seen['came back with a fee'] += y.fee_charged > 0
        seen['too late'] += y.marks & 1
    for y in range(1, a.Y):
        q = a.payout(0, y)
        seen['aged' if y > a.asked else 'asked'] += q.state
        seen['held back'] += q.marks
    seen['payouts on a dispute credit'] += any(d.credited for d in a.disputes(0)) and any(a.payout(0, y).state for y in range(1, a.Y))
    return None


class ByDay(joined_a.Model):
    """The account that PAY-219 compares with: where the credit of a dispute leaves a closed day of the running cycle with a balance below 0,
    LEDGER.interest_sum is formed from the closed days, each of them at least 0, and not by DISP-092."""
    changed = 0

    def set_right(self, a, d, before, summed, new=None):
        super().set_right(a, d, before, summed, new)
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        days = [(q, getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k)) for q in range(self.first_day(a), summed + 1) for s, k in [self.figure(a, q)]]
        if not led.grace or not any(joined_a.SHUT < owed < 0 for _, owed, _ in days):
            return
        z, began = self.statement(a, v - 1), led.grace & 1
        total = sum(max(0, owed) if began or q > z.due_day else bought for q, owed, bought in days if owed != joined_a.SHUT)
        if not began:
            unpaid = max(0, self.known(a, v - 1, 'missing'))
            total += unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, v - 1, z.due_day, unpaid)
        self.changed += led.interest_sum != max(0, total)
        led.interest_sum = max(0, total)


def without(n=200, first=0, R=15, fee=0):
    """Runs with disputes and payments that come back against the same records without those payments (PAY-213), on model A. Where a dispute's
    credit left days below 0 the value is that of PAY-219, and the line names the run and what it costs."""
    seen, wrong, by_day = collections.Counter(), [], []
    for seed in range(first, first + n):
        par, recs = drawn(seed, R, fee)
        a, b, c, then = joined_a.Model(**par), joined_a.Model(**par), ByDay(**par), []
        look = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace)
        for x in recs:
            a.push(x)
            then += [look(a)] if x[22] == 0xFC else []
        gone = {h: y for h, y in ((a.M0 + k, y) for k, y in a.places(0)) if y.state == 2}
        later, same, days, i = max((y.returned_day for y in gone.values()), default=0), True, True, 0
        for x in recs:
            if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone:
                continue
            b.push(x)
            c.push(x)
            if x[22] == 0xFC:
                days &= int.from_bytes(x[8:16], 'little') // DAY_NS <= later or look(c) == then[i]
                same &= int.from_bytes(x[8:16], 'little') // DAY_NS <= later or look(b) == then[i]
                i += 1
        slots = lambda m: ([(q.state, q.credited_day, q.taken_back_day, q.stays) for q in m.refunds(0)], [(d.state, d.disputed, d.closed_cycle) for d in m.disputes(0)])
        in_credit = lambda m: any(d.credited for d in m.disputes(0)) and any(joined_a.SHUT < getattr(s, 'balance%d' % k) < 0 for q in range(m.START_DAY, m.first) for s, k in [m.figure(0, q)])
        fees = lambda m: [m.book(0).fee(c) for c in range(m.ledger(0).cycles_closed)]
        kind = ('nothing came back' if not gone else 'another answer to a take-back or a claim' if slots(a) != slots(b)
                else 'other late fees' if fee and (fees(a) != fees(b) or any(y.fee_charged and not y.marks & joined_a.FEE_AGAIN for y in gone.values()))
                else 'same, disputed' if same and a.disputed(0) else 'same' if same else 'by the days (PAY-219)' if in_credit(b) and c.changed and days else 'wrong')
        seen[kind] += 1
        by_day += [(seed, a.ledger(0).posted_balance - b.ledger(0).posted_balance)] if kind.startswith('by the days') else []
        wrong += [seed] * (kind == 'wrong' or len(a.dlq) > 0)
    print('without the payments that came back, version %d, fee %d: %d runs, %d wrong' % (R, fee, n, len(wrong)), *wrong[:9], dict(seen))
    print('by the days (PAY-219): %d of %d runs; (run, cents more at the end):' % (len(by_day), n), *by_day)
    return not wrong


def runs(n=200, first=0, R=14):
    seen, wrong = collections.Counter(), []
    for seed in range(first, first + n):
        got = one(seed, R, seen)
        if got:
            wrong.append(got)
    print('payouts and take-backs at version %d: %d runs, %d wrong' % (R, n, len(wrong)), *wrong[:4], dict(seen))
    return not wrong


if __name__ == '__main__':
    a = sys.argv[1:]
    sys.exit(not (without(*map(int, a[1:])) if a[:1] == ['without'] else runs(*map(int, a))))
