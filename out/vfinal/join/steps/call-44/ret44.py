"""Call 44: fresh runs for the condition of PAY-201, with draws that return several payments of one account in separate steps.
JOINED set (gym/card-year/third-model/joined of a tree).

python3 ret44.py runs FIRST N [R [FEE]]    each seed: one account, one to three purchases, two to four payments around the due days of
        the first two statements, most of them coming back, each at a day of its own; one to three claims around the payments and the
        returns, most with a verdict; in half of the runs days without a step.  Judged:
          - models A and B as built have equal tables after every TICK;
          - model A against the same records without the payments that came back (PAY-213), sorted as joined_payouts.without sorts;
          - the same with two copies of model A: N, the condition of call 43 (the payments of this step alone), and, where W or N
            is not 'same', O, no condition (the rule before call 43).
        Prints every seed where the three do not all end 'same', with the cents of each against the account without the payments.
python3 ret44.py show SEED [R [FEE]]       the records of a seed, and the three models' ends

W is the built model A: the least credited_day of all payments of the account that have come back by now."""
import collections
import os
import random
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.environ['JOINED'])
import joined_a
import joined_b
import joined_cases as cases
import joined_payouts as jp
from joined_a import seal
DAY_NS, HOUR = jp.DAY_NS, jp.HOUR


def variant(*edits):
    p = os.environ['JOINED'] + '/joined_a.py'
    s = open(p).read()
    for o, n in edits:
        assert s.count(o) == 1, (s.count(o), o)
        s = s.replace(o, n)
    m = type(sys)('variant')
    m.__file__ = p
    exec(compile(s, p, 'exec'), m.__dict__)
    return m.Model


WIDE = 'min(y.credited_day for _, y in self.places(a) if y.state == RETURNED)'
N = variant((WIDE, 'min(y.credited_day for y in back)'))
# two forms of a cure, tried only: a payment that has come back was credited and not yet returned on the day of the claim
R1 = variant((WIDE, '0'), ('if (other or turned) and since <= r and DISPUTED',
                           'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r < y.returned_day for _, y in self.places(a)) and DISPUTED'))
R2 = variant((WIDE, '0'), ('if (other or turned) and since <= r and DISPUTED',
                           'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r <= y.returned_day for _, y in self.places(a)) and DISPUTED'))
O = variant(('if (other or turned) and since <= r and DISPUTED', 'if (other or turned) and DISPUTED'))


def draw(seed, R=15, fee=0):
    r = random.Random(seed)
    par = dict(R=R, A=1, START_DAY=21_184, DAYS=100, N=4, I=4, F=2, D=4, LATE_FEE_FIRST=fee, LATE_FEE_REPEAT=fee, PAYOUT_DAYS=0, PAYOUT_CYCLES=0)
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows, told = cases.Records(par), [], []
    g = k.g
    cycle_day = r.choice((1, 1, 1, 15))
    due = [24, 55] if cycle_day == 1 else [38, 69]          # about the due days of the first two statements, as days of the run

    def closes(c):
        first = joined_a.date(g.START_DAY)
        month = first.month - 1 + c
        return (first.replace(year=first.year + month // 12, month=month % 12 + 1, day=cycle_day) - joined_a.date(0)).days
    shown = lambda d: sum(1 for c in range(g.C) if joined_a.date(g.START_DAY + d - 1).toordinal() > joined_a.date(closes(c)).toordinal())

    def add(d, x, h, what):
        rows.append((g.START_NS + (d - 1) * DAY_NS + h * HOUR + HOUR // 2 + len(rows), x))
        told.append((d, h, what))
    add(0, k.open(0, 9_000_000, cycle_day, r.choice((3_650, 3_650, 2_400, 9_999))), 20, 'opened, cycle day %d' % cycle_day)
    bought, claims = [], 0
    for n in range(r.randint(1, 3)):
        x, d = r.choice((10, 20, 30, 30, 60)) * 1_000, 1 if n == 0 else r.choice((1, 3, 10, 14, 20, 27, 33))
        for q in k.ask(0, n, x):
            add(d, q, 9, 'request %d of %d' % (n, x))
        add(d, k.clear(0, n, x), 9, 'purchase %d of %d' % (n, x))
        bought.append((n, d, x))
    base = r.choice(due[:1] * 3 + due[1:])
    for n, d, x in bought:
        for _ in range(r.choice((0, 1, 1, 1, 2))):
            if claims < 4:
                q, y = max(d + 1, base + r.randint(-6, 12)), r.choice((x, x, x // 2))
                h = r.choice((3, 11, 19))
                add(q, k.claim(0, claims, n, y, d, shown(d)), h, 'claim %d of %d on purchase %d' % (claims, y, n))
                if r.random() < .75:
                    w, which = r.choice((y, y // 2, y // 2)), r.choice((1, 1, 1, 2, 3))
                    add(q + r.randint(0, 9), k.verdict(0, claims, w, which), r.choice((5, 13, 21)), 'verdict %d: %d, kind %d' % (claims, w, which))
                claims += 1
    owed = sum(x for _, d, x in bought if d <= 1) or 30_000
    for p in range(r.randint(2, 4)):
        d = r.choice(due[:1] * 3 + due[1:]) + r.randint(-8, 8)
        x = r.choice((owed, owed, owed // 2, owed // 2, 15_000, 10_000, 5_000, 2_500, 2 * owed))
        h = r.choice((2, 10, 18))
        add(d, k.pay(0, p, x), h, 'payment %d of %d' % (p, x))
        if r.random() < .85:
            paid = rows[-1][0]
            add(d + r.choice((0, 1, 1, 2, 3, 5, 8, 12, 30)), None, r.choice((6, 14, 22)), 'payment %d comes back' % p)
            rows[-1] = rows[-1][0], k.bounce(0, p, x, paid)
    rows = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:]), w) for (t, x), w in zip(rows, told) if g.OPEN_NS <= t < g.END_NS]
    sparse, t, hours = r.random() < .5, g.START_NS, []
    while t <= g.END_NS:
        if t % DAY_NS == 0 and (not sparse or r.random() < .75) or t % DAY_NS == 12 * HOUR and r.random() < .25 or t == g.END_NS:
            hours.append((t, jp.tick(t), None))
        t += 12 * HOUR
    both = sorted(rows + hours, key=lambda e: e[0])
    return par, [x for _, x, _ in both], [(t, w, x) for t, x, w in both]


def tell(par, told):
    for t, w, _ in told:
        if w:
            print('  day %3d %02d:30  %s' % ((t - par['START_DAY'] * DAY_NS) // DAY_NS + 1, t % DAY_NS // HOUR, w[2]))


def small(par, told, make, keep):
    """Records taken out one at a time, and then whole-day steps put in, as long as `keep(judge(...))` holds."""
    cur = list(told)
    again = True
    while again:
        again = False
        for i in range(len(cur)):
            if cur[i][1] and 'opened' not in cur[i][1][2]:
                less = cur[:i] + cur[i + 1:]
                try:
                    if keep(judge(par, [x for _, _, x in less], make)):
                        cur, again = less, True
                        break
                except Exception:
                    pass
    return cur


look = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace)


def judge(par, recs, make):
    """joined_payouts.without for one run and one model A: (kind, cents more at the end than without the payments, the model)"""
    a, b, c, then, late = make(**par), joined_a.Model(**par), jp.ByDay(**par), [], set()
    for x in recs:
        old = {d.o for d in a.disputes(0) if d.state}
        a.push(x)
        if x[22] == 0xFC:
            then.append(look(a))
            late |= {d.o for d in a.disputes(0) if d.state and d.o not in old
                     and any(a.first <= a.statement(0, k).due_day < a.START_DAY + d.opened_on for k in range(a.ledger(0).cycles_closed))}
    gone = {h: y for h, y in ((a.M0 + k, y) for k, y in a.places(0)) if y.state == 2}
    c.span = [(y.credited_cycle, y.returned_cycle, y.returned_day) for y in gone.values()]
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
    cycle = lambda day: sum(a.statement(0, k).closing_day < a.START_DAY + day for k in range(a.ledger(0).cycles_closed))
    after = lambda d: any(f.credited and f.credited_on >= d.opened_on and f.closed_cycle == cycle(d.opened_on) for f in a.disputes(0) if f.o != d.o)
    fees = lambda m: [m.book(0).fee(q) for q in range(m.ledger(0).cycles_closed)]
    fee = par['LATE_FEE_FIRST']
    marks = [(d.marks & 1, e.marks & 1) for d, e in zip(a.disputes(0), b.disputes(0)) if d.state]
    kind = ('nothing came back' if not gone else 'dead letter' if a.dlq else 'another answer' if slots(a) != slots(b)
            else 'other late fees' if fee and (fees(a) != fees(b) or any(y.fee_charged and not y.marks & joined_a.FEE_AGAIN for y in gone.values()))
            else 'same' if same else 'by the days (PAY-219)' if c.changed and days
            else 'another day (PB19, PB20)' if any(d.marks != e.marks and (d.o in late or after(d)) for d, e in zip(a.disputes(0), b.disputes(0))) else 'wrong')
    return kind, a.ledger(0).posted_balance - b.ledger(0).posted_balance, a, marks, len(gone), len({y.returned_day for y in gone.values()})


def equal(par, recs):
    a, b = joined_a.Model(**par), joined_b.Model(**par)
    for x in recs:
        a.push(x)
        b.push(x)
        if x[22] == 0xFC and bytes(a.t) != bytes(b.t):
            return False
    return bytes(a.t) == bytes(b.t) and a.dlq == b.dlq


if __name__ == '__main__':
    R = int(sys.argv[4 if sys.argv[1] == 'runs' else 3]) if len(sys.argv) > (4 if sys.argv[1] == 'runs' else 3) else 15
    fee = int(sys.argv[5 if sys.argv[1] == 'runs' else 4]) if len(sys.argv) > (5 if sys.argv[1] == 'runs' else 4) else 0
    if sys.argv[1] == 'show':
        par, recs, told = draw(int(sys.argv[2]), R, fee)
        tell(par, told)
        steps = [int.from_bytes(x[8:16], 'little') for x in recs if x[22] == 0xFC]
        quiet = [d + 1 for d in range(par['DAYS']) if (par['START_DAY'] + d) * DAY_NS not in steps]
        print('  days that begin without a step:', quiet)
        for name, make in (('W', joined_a.Model), ('N', N), ('O', O), ('R1', R1), ('R2', R2)):
            kind, cents, a, marks, gone, steps_ = judge(par, recs, make)
            print(name, kind, cents, 'marks (with, without):', marks, 'balance', a.ledger(0).posted_balance, 'returned', gone, 'on', steps_, 'days')
        print('A and B equal:', equal(par, recs))
    elif sys.argv[1] == 'small':
        par, recs, told = draw(int(sys.argv[2]), R, fee)
        which = {'W': joined_a.Model, 'N': N, 'O': O}[sys.argv[5] if len(sys.argv) > 5 else 'W']
        first = judge(par, recs, which)
        cur = small(par, told, which, lambda j: j[0] == first[0] and (j[1] != 0 or first[1] == 0) and (j[1] > 0) == (first[1] > 0))
        print('seed', sys.argv[2], 'cut down; whole run:', first[0], first[1])
        tell(par, cur)
        steps = {t for t, w, _ in cur if not w}
        print('  days that begin without a step:', [d + 1 for d in range(par['DAYS']) if (par['START_DAY'] + d) * DAY_NS not in steps])
        for name, make in (('W', joined_a.Model), ('N', N), ('O', O), ('R1', R1), ('R2', R2)):
            kind, cents, a, marks, gone, steps_ = judge(par, [x for _, _, x in cur], make)
            print(' ', name, kind, cents, 'marks (with, without):', marks, 'balance', a.ledger(0).posted_balance, 'returned', gone, 'on', steps_, 'days')
    else:
        first, n = int(sys.argv[2]), int(sys.argv[3])
        seen, ab, several, odd = collections.Counter(), [], 0, []
        for seed in range(first, first + n):
            par, recs, _ = draw(seed, R, fee)
            if not equal(par, recs):
                ab.append(seed)
                print('A AND B DIFFER seed', seed, flush=True)
            w = judge(par, recs, joined_a.Model)
            nn = judge(par, recs, N)
            several += w[5] > 1
            seen['W ' + w[0]] += 1
            seen['N ' + nn[0]] += 1
            if w[0] not in ('same', 'nothing came back') or nn[0] not in ('same', 'nothing came back'):
                o = judge(par, recs, O)
                r1, r2 = judge(par, recs, R1), judge(par, recs, R2)
                seen['R1 ' + r1[0] + ' (where W or N is not same)'] += 1
                seen['R2 ' + r2[0] + ' (where W or N is not same)'] += 1
                seen['O ' + o[0] + ' (where W or N is not same)'] += 1
                odd.append(seed)
                print('seed %d | W %s %d %s | N %s %d %s | O %s %d %s | R1 %s %d | R2 %s %d | returned %d on %d days' % (seed, w[0], w[1], w[3], nn[0], nn[1], nn[3], o[0], o[1], o[3], r1[0], r1[1], r2[0], r2[1], w[4], w[5]), flush=True)
        print('ret44 version %d fee %d seeds %d to %d: %d runs, %d with returns on two days or more | A and B differ: %s | %s' % (
            R, fee, first, first + n - 1, n, several, ab, dict(sorted(seen.items()))), flush=True)
