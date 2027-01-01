"""Payouts and take-backs beside interest, disputes and estimates, and from version 15 on payments that come back:
seeded runs on both joined models.  A run has either disputes or payments that come back: what both at once do is open (payments-design.md section 19).

python3 joined_payouts.py [N [FIRST [R]]]   N runs: equal tables after every record, a run that is stopped and goes on from its table,
                                            and the invariants of credit-balance-design.md section 10 with the kept book of disputes"""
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


def drawn(seed, R=14):
    """(parameters, records in stream order)"""
    r = random.Random(seed)
    par = dict(R=R, A=1, START_DAY=21_184, DAYS=r.choice((70, 100, 130)), N=8, I=4, F=8, D=8, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100,
               PAYOUT_DAYS=r.choice((0, 2, 5, 6)), PAYOUT_CYCLES=r.choice((0, 2, 2, 3)))
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows = cases.Records(par), []
    g = k.g
    returns = R >= 15 and seed % 2                          # payments that come back, in runs without a dispute
    cycle_day, limit = r.choice((1, 1, 15)), r.choice((100_000, 300_000, 99_999_999))
    shown = lambda d: sum(1 for c in range(g.C) if joined_a.date(g.START_DAY + d - 1).toordinal() > joined_a.date(closes(c)).toordinal())

    def closes(c):
        first = joined_a.date(g.START_DAY)
        month = first.month - 1 + c
        return (first.replace(year=first.year + month // 12, month=month % 12 + 1, day=cycle_day) - joined_a.date(0)).days
    add = lambda d, x, h=None: rows.append((g.START_NS + (d - 1) * DAY_NS + (r.choice((2, 11, 11, 12, 23)) if h is None else h) * HOUR + HOUR // 2 + len(rows), x))
    add(0, k.open(0, limit, cycle_day, r.choice((0, 2_400, 3_650, 9_999))), 20)
    n, refunds, claims = 0, 0, 7 * returns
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
    rows = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:])) for t, x in rows if g.OPEN_NS <= t < g.END_NS]
    hours, t = [], g.START_NS
    sparse = r.random() < .5                                # a stream with long steps
    while t <= g.END_NS:
        if t % DAY_NS == 0 and (not sparse or r.random() < .7) or t % DAY_NS == 12 * HOUR and r.random() < .3 or t == g.END_NS:
            hours.append((t, tick(t)))
        t += 12 * HOUR
    return par, [x for _, x in sorted(rows + hours, key=lambda e: e[0])]


def off(q): return q.refund_amount - q.debit


def broken(m, day_ends):
    """What does not hold of a table of model A."""
    out, a, g = [], 0, m
    led, s, v, k = m.ledger(a), m.auth(a), m.ledger(a).cycles_closed, m.PAYOUT_CYCLES
    backs, ds = [q for q in m.refunds(a) if q.state], m.disputes(a)
    paid = [m.payout(a, y) for y in range(1, m.Y)]
    paid = [q for q in paid if q.state]
    gone = [y for _, y in m.places(a) if y.state == 2]
    i = lambda c: m.statement(a, c).interest_sum * s.rate // 3_650_000
    x = lambda c: (sum(off(q) for q in backs if q.credited_cycle == c) - sum(off(q) for q in backs if q.state == 2 and q.taken_back_cycle == c)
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
    for y in range(1, m.Y):
        q = m.payout(a, y)
        if not q.state:
            continue
        if y <= m.asked:
            if day_ends == q.day:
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
    came = sum(m.statement(a, c).payments for c in range(min(v, m.C))) + led.cycle_payments + sum(off(q) for q in backs if q.state == 1) \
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
        seen['taken back with a debit'] += q.state == 2 and q.debit > 0
        seen['refused'] += q.marks >> 3 & 1
    for _, y in a.places(0):
        seen['came back'] += y.state == 2
        seen['came back after a payout'] += y.state == 2 and any(a.payout(0, z).state and y.credited_day <= a.payout(0, z).day < y.returned_day for z in range(1, a.Y))
        seen['came back beside a refund in force'] += y.state == 2 and any(q.state == 1 and off(q) and q.credited_day <= y.returned_day for q in a.refunds(0))
        seen['came back with interest'] += y.interest_added > 0
        seen['came back with a fee'] += y.fee_charged > 0
        seen['too late'] += y.marks & 1
    for y in range(1, a.Y):
        q = a.payout(0, y)
        seen['aged' if y > a.asked else 'asked'] += q.state
        seen['held back'] += q.marks
    seen['payouts on a dispute credit'] += any(d.credited for d in a.disputes(0)) and any(a.payout(0, y).state for y in range(1, a.Y))
    return None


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
    sys.exit(not runs(*map(int, a)))
