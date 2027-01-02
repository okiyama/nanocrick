"""Call 45: copies of the two joined models with a reading of PAY-201 each, a judge, and two draws.
JOINED set (gym/card-year/third-model/joined of a tree).  Nothing here changes a file of the tree: a copy is the model's text with
a few places replaced, compiled in memory.  The places are named by the built text of call 44; on a tree in which a reading is
already built, `built()` says so and the copy of that reading is the model itself.

The readings of the condition of PAY-201 (which claims a return judges again), for model A and, written apart, for model B:
  W    as call 44 built it: opened_on is not before the least credited_day of all payments that have come back
  N    call 43: ... of the payments that this step takes back
  R1   a payment that has come back has credited_day <= opened_on < returned_day          (the candidate of call 44's report)
  R2   ... credited_day <= opened_on <= returned_day
  R3   R1, and a payment that this step takes back counts with opened_on <= returned_day  (a claim that is there already
       when the step takes the payment back was taken before it)
  R4   R3, but of the payments that this step takes back only those that an earlier step had credited (a payment that one
       step credits and takes back never stood)
  X    model A only, and no rule: the copy is told which payments stood when the claim was taken (it notes, when a claim is
       opened, the payments of the account whose state is 1).  It is what a condition would give that knew the order of steps.
Beside them:
  G    B-149: a cycle has another beginning when G(k - 1, k) of the kept book before the step differs from that after it
  F    B-148: where a return forms a cycle anew, purchases(d) of each closed day counts at least 0
"""
import collections
import os
import random
import sys
sys.dont_write_bytecode = True
J = os.environ['JOINED']
sys.path.insert(0, J)
import joined_a
import joined_b
import joined_cases as cases
import joined_payouts as jp
from joined_a import seal
DAY_NS, HOUR = jp.DAY_NS, jp.HOUR

SRC = {n: open(os.path.join(J, 'joined_%s.py' % n)).read() for n in 'ab'}

# ---- model A: the places
A_COND = 'if (other or turned) and since <= r and DISPUTED'
A_PAY = 'for _, y in self.places(a)'
A_READ = {
    'W': A_COND,
    'N': 'if (other or turned) and min(y.credited_day for y in back) <= r and DISPUTED',
    'R1': 'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r < y.returned_day %s) and DISPUTED' % A_PAY,
    'R2': 'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r <= y.returned_day %s) and DISPUTED' % A_PAY,
    'R3': 'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r and (r < y.returned_day or any(y.o == x.o for x in back)) %s) and DISPUTED' % A_PAY,
    'R4': 'if (other or turned) and any(y.state == RETURNED and y.credited_day <= r and (r < y.returned_day or y.o in self.early) %s) and DISPUTED' % A_PAY,
    'X': 'if (other or turned) and any(y.state == RETURNED and y.o in self.stood.get(e.o, ()) %s) and DISPUTED' % A_PAY,
}
A_EARLY = [("        back = self.back(a, led, f)                         # first what was credited before: new money is then weighed against it",
            "        back = self.back(a, led, f)                         # first what was credited before: new money is then weighed against it\n"
            "        self.early = {y.o for _, y in back}")]
A_G = [("        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]",
        "        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]\n"
        "        had_begun = [k > 0 and bool(book.mark(k - 1, k)) for k in range(v + 1)]"),
       ('if (other or turned) and', 'if (bool(began) != had_begun[k] or turned) and')]
A_G44 = [("        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]",
          "        had_failed = [k > 0 and bool(book.mark(k, k)) for k in range(v + 1)]\n        ran = bool(led.grace & 1)"),
         ('if (other or turned) and', 'if (other or turned or k == v and ran != bool(began)) and')]
A_GO = [A_G[0], ('if (other or turned) and', 'if (other or bool(began) != had_begun[k] or turned) and')]
A_F = [("                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)\n"
        "            else:\n"
        "                q = 0 if k < v else sum(on(d, 'purchases') for d in days)\n"
        "            q = max(0, q)",
        "                q += sum(max(0, on(d, 'purchases')) if d <= z.due_day else max(0, on(d, 'balance')) for d in days)\n"
        "            else:\n"
        "                q = 0 if k < v else sum(max(0, on(d, 'purchases')) for d in days)\n"
        "            q = max(0, q)")]

# ---- model B: the places (its own words)
B_FIRST = "        paid_first = min(self.g(m, 52, 2) for m in self.paid(a) if self.g(m, 48, 1) == 2)"
B_COND = 'if any(flips[-2:]) and day >= paid_first and e.state in IN_EFFECT'
B_READ = {
    'W': [],
    'N': [(B_COND, 'if any(flips[-2:]) and day >= min(was for *_, was in gone) and e.state in IN_EFFECT')],
    'R1': [(B_COND, 'if any(flips[-2:]) and any(self.g(m, 48, 1) == 2 and self.g(m, 52, 2) <= day < self.g(m, 56, 2) for m in self.paid(a)) and e.state in IN_EFFECT')],
    'R2': [(B_COND, 'if any(flips[-2:]) and any(self.g(m, 48, 1) == 2 and self.g(m, 52, 2) <= day <= self.g(m, 56, 2) for m in self.paid(a)) and e.state in IN_EFFECT')],
    'R3': [(B_COND, 'if any(flips[-2:]) and (any(was <= day for _, _, _, was in gone) or any(self.g(m, 48, 1) == 2 and self.g(m, 52, 2) <= day < self.g(m, 56, 2) for m in self.paid(a))) and e.state in IN_EFFECT')],
    'R4': [(B_COND, 'if any(flips[-2:]) and any(self.g(m, 48, 1) == 2 and self.g(m, 52, 2) <= day and (day < self.g(m, 56, 2) or m in self.early) for m in self.paid(a)) and e.state in IN_EFFECT'),
           ("        gone = self.taken(a, led, v, f)                     # money that came back frees what it had paid before new money is weighed",
            "        gone = self.taken(a, led, v, f)                     # money that came back frees what it had paid before new money is weighed\n"
            "        self.early = {m for m, *_ in gone}")],
}
B_G = [('                if any(flips[-2:]) and', '                if (flips[-1] or c > 0 and bool(old.G[c][c - 1]) != bool(began)) and')]
B_GO = [('                if any(flips[-2:]) and', '                if (any(flips[-2:]) or c > 0 and bool(old.G[c][c - 1]) != bool(began)) and')]
B_F = [('                total += max(0, owed) if began or failed and d > z.due else bought if c == v or failed else 0',
        '                total += max(0, owed) if began or failed and d > z.due else max(0, bought) if c == v or failed else 0')]


def copy(which, edits):
    s = SRC[which]
    for o, n in edits:
        assert s.count(o) == 1, (which, s.count(o), o)
        s = s.replace(o, n)
    m = type(sys)('copy_' + which)
    m.__file__ = os.path.join(J, 'joined_%s.py' % which)
    exec(compile(s, m.__file__, 'exec'), m.__dict__)
    return m.Model


def make_a(reading='W', g='', f=False):
    """A copy of model A: the reading of the condition, g in '', 'G', 'G44', 'GO', f the floor."""
    edits = []
    if g:
        edits += {'G': A_G, 'G44': A_G44, 'GO': A_GO}[g]
    if reading != 'W':                                      # after g, which rewrites the head of the same line
        head = {'': 'if (other or turned) and', 'G': 'if (bool(began) != had_begun[k] or turned) and', 'G44': 'if (other or turned or k == v and ran != bool(began)) and',
                'GO': 'if (other or bool(began) != had_begun[k] or turned) and'}[g]
        old = A_COND.replace('if (other or turned) and', head)
        edits.append((old, A_READ[reading].replace('if (other or turned) and', head)))
    if f:
        edits += A_F
    if reading == 'R4':
        edits += A_EARLY
    M = copy('a', edits) if edits else joined_a.Model
    return watched(M)


def make_b(reading='W', g='', f=False):
    edits = []
    if reading != 'W':
        edits += B_READ[reading]
    if g:
        e = {'G': B_G, 'GO': B_GO}[g]
        edits += e
    if f:
        edits += B_F
    return copy('b', edits) if edits else joined_b.Model


def watched(M):
    """Model A, which notes for each claim it opens the payments that stand then, and whether its step closes a due day behind it."""
    class Watched(M):
        def __init__(self, **kw):
            super().__init__(**kw)
            self.stood, self.judged = {}, collections.Counter()

        def open_dispute(self, a, d):
            super().open_dispute(a, d)
            if d.state == 1:
                self.stood[d.o] = {y.o for _, y in self.places(a) if y.state == 1}
    return Watched


class ByDayFloor(jp.ByDay):
    """jp.ByDay with PAY-219 by its words: each closed day at least 0, purchases(d) as well."""
    def by_the_days(self, a, summed):
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        days = [(q, getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k)) for q in range(self.first_day(a), summed + 1) for s, k in [self.figure(a, q)]]
        if not any(credited <= v <= returned and self.first - 1 <= day for credited, returned, day in self.span):
            return
        z, began = self.statement(a, v - 1), led.grace & 1
        total = sum(max(0, owed) if began or led.grace and q > z.due_day else max(0, bought) for q, owed, bought in days if owed != joined_a.SHUT)
        if led.grace and not began:
            unpaid = max(0, self.known(a, v - 1, 'missing'))
            total += unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, v - 1, z.due_day, unpaid)
        self.changed += led.interest_sum != max(0, total)
        led.interest_sum = max(0, total)


look = lambda m: (m.ledger(0).posted_balance, m.ledger(0).interest_sum, m.ledger(0).grace)
is_tick = lambda x: x[22] == 0xFC
day_of = lambda x: int.from_bytes(x[8:16], 'little') // DAY_NS


def without(par, recs, gone, floor, span):
    """The same records without the payments `gone` (slot numbers): the built model A, and the account that PAY-219 compares with."""
    b, c = joined_a.Model(**par), (ByDayFloor if floor else jp.ByDay)(**par)
    c.span, lb, lc = span, [], []
    for x in recs:
        if x[22] == 1 and x[20] in (5, 20) and int.from_bytes(x[16:20], 'little') in gone:
            continue
        b.push(x)
        c.push(x)
        if is_tick(x):
            lb.append(look(b))
            lc.append(look(c))
    return b, c, lb, lc


def judge(par, recs, make, floor=False, cache=None):
    """One run of one copy of model A against the same records without the payments that came back (PAY-213).
    -> dict: kind, cents (more at the end than without), a (the model), marks, gone, first (the first step that differs, as a day of the run).
    cache: a dict for the runs without the payments, which are the same for every copy."""
    a, then, late = make(**par), [], set()
    for x in recs:
        old = {d.o for d in a.disputes(0) if d.state}
        a.push(x)
        if is_tick(x):
            then.append(look(a))
            late |= {d.o for d in a.disputes(0) if d.state and d.o not in old
                     and any(a.first <= a.statement(0, k).due_day < a.START_DAY + d.opened_on for k in range(a.ledger(0).cycles_closed))}
    gone = {h: y for h, y in ((a.M0 + k, y) for k, y in a.places(0)) if y.state == 2}
    span = [(y.credited_cycle, y.returned_cycle, y.returned_day) for y in gone.values()]
    key = (floor, tuple(sorted(gone)), tuple(span))
    if cache is None or key not in cache:
        got = without(par, recs, set(gone), floor, span)
        if cache is not None:
            cache[key] = got
    else:
        got = cache[key]
    b, c, lb, lc = got
    later, same, days, first = max((y.returned_day for y in gone.values()), default=0), True, True, None
    ticks = [x for x in recs if is_tick(x)]
    for i, x in enumerate(ticks):
        past = day_of(x) > later
        days &= not past or lc[i] == then[i]
        if past and lb[i] != then[i] and first is None:
            first = day_of(x) - par['START_DAY'] + 1
        same &= not past or lb[i] == then[i]
    slots = lambda m: ([(q.state, q.credited_day, q.taken_back_day, q.stays) for q in m.refunds(0)], [(d.state, d.disputed, d.closed_cycle) for d in m.disputes(0)])
    cycle = lambda day: sum(a.statement(0, k).closing_day < a.START_DAY + day for k in range(a.ledger(0).cycles_closed))
    after = lambda d: any(f.credited and f.credited_on >= d.opened_on and f.closed_cycle == cycle(d.opened_on) for f in a.disputes(0) if f.o != d.o)
    fees = lambda m: [m.book(0).fee(q) for q in range(m.ledger(0).cycles_closed)]
    fee = par['LATE_FEE_FIRST']
    pairs = [(d, e) for d, e in zip(a.disputes(0), b.disputes(0)) if d.state]
    marks = [(d.marks & 1, e.marks & 1) for d, e in pairs]
    again = any(y.marks & joined_a.FEE_AGAIN for y in gone.values())
    kind = ('nothing came back' if not gone else 'dead letter' if a.dlq else 'another answer' if slots(a) != slots(b)
            else 'other late fees' if fee and (fees(a) != fees(b) or any(y.fee_charged and not y.marks & joined_a.FEE_AGAIN for y in gone.values()))
            else 'same' if same else 'by the days (PAY-219)' if c.changed and days
            else 'another day (PB19, PB20)' if any(d.marks != e.marks and (d.o in late or after(d)) for d, e in pairs) else 'wrong')
    return dict(kind=kind, cents=a.ledger(0).posted_balance - b.ledger(0).posted_balance, a=a, marks=marks, gone=len(gone),
                days=len({y.returned_day for y in gone.values()}), first=first, again=again,
                late=[d.o in late for d, _ in pairs], after=[after(d) for d, _ in pairs])


def equal(par, recs, ma, mb):
    """Whether a copy of A and a copy of B have equal tables after every TICK."""
    a, b = ma(**par), mb(**par)
    for x in recs:
        a.push(x)
        b.push(x)
        if is_tick(x) and bytes(a.t) != bytes(b.t):
            return False
    return bytes(a.t) == bytes(b.t) and a.dlq == b.dlq


def tables(par, recs, make):
    """The table after every TICK, and the model."""
    m, out = make(**par), []
    for x in recs:
        m.push(x)
        if is_tick(x):
            out.append(bytes(m.t))
    return out, m


def truth(m):
    """Of the model's disputes: (for how many a payment that has come back stood when the claim was taken, for how many R1, R2 and R3 say
    so at the end of the run by the days, for how many each of them differs from the first)."""
    gone = [y for _, y in m.places(0) if y.state == 2]
    out = collections.Counter()
    for d in m.disputes(0):
        if not 1 <= d.state <= 6 or d.o not in m.stood:
            continue
        r = m.START_DAY + d.opened_on
        t = any(y.o in m.stood[d.o] for y in gone)
        r1 = any(y.credited_day <= r < y.returned_day for y in gone)
        r2 = any(y.credited_day <= r <= y.returned_day for y in gone)
        w = bool(gone) and min(y.credited_day for y in gone) <= r
        out['claims'] += 1
        out['stood'] += t
        out['R1 says another'] += r1 != t
        out['R2 says another'] += r2 != t
        out['W says another'] += w != t
    return out


# ---- the draw of call 44 (ret44.draw), unchanged but for its name, so that seeds of call 44 give the records they gave there
def draw(seed, R=15, fee=0):
    r = random.Random(seed)
    par = dict(R=R, A=1, START_DAY=21_184, DAYS=100, N=4, I=4, F=2, D=4, LATE_FEE_FIRST=fee, LATE_FEE_REPEAT=fee, PAYOUT_DAYS=0, PAYOUT_CYCLES=0)
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows, told = cases.Records(par), [], []
    g = k.g
    cycle_day = r.choice((1, 1, 1, 15))
    due = [24, 55] if cycle_day == 1 else [38, 69]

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


# ---- a second draw, of this call: everything near one due day, several steps a day, so that a claim, a credit and a return fall on one day
def tight(seed, R=15, fee=0):
    """One account, cycle day 1.  Two or three purchases on statement 0 and in cycle 1; two to four payments from four days before
    the first due day (24 January) to six after it, most of them coming back zero to four days later; one to three claims in the same
    days, most with a verdict within three days; steps at 00:00 of most days and at 06:00, 12:00 and 18:00 of many, and with one chance
    in three no step from the due day's noon to the noon after it (a late step)."""
    r = random.Random(seed)
    par = dict(R=R, A=1, START_DAY=21_184, DAYS=100, N=4, I=4, F=2, D=4, LATE_FEE_FIRST=fee, LATE_FEE_REPEAT=fee, PAYOUT_DAYS=0, PAYOUT_CYCLES=0)
    if R >= 20:
        par.update(cases.ENTRY_OFF)
    k, rows, told = cases.Records(par), [], []
    g = k.g

    def add(d, x, h, what):
        rows.append((g.START_NS + (d - 1) * DAY_NS + h * HOUR + HOUR // 2 + len(rows), x))
        told.append((d, h, what))
    add(0, k.open(0, 9_000_000, 1, r.choice((3_650, 3_650, 2_400, 9_999))), 20, 'opened, cycle day 1')
    bought = []
    for n in range(r.randint(2, 3)):
        x, d = r.choice((10, 20, 30, 30, 60)) * 1_000, 1 if n == 0 else r.choice((1, 3, 10, 14))
        for q in k.ask(0, n, x):
            add(d, q, 9, 'request %d of %d' % (n, x))
        add(d, k.clear(0, n, x), 9, 'purchase %d of %d' % (n, x))
        bought.append((n, d, x))
    hours = (1, 4, 7, 10, 13, 16, 19, 22)
    claims = 0
    for n, d, x in bought:
        for _ in range(r.choice((0, 1, 1, 2))):
            if claims < 4:
                q, y = r.randint(20, 30), r.choice((x, x, x // 2))
                add(q, k.claim(0, claims, n, y, d, 0 if d <= 1 else 1), r.choice(hours), 'claim %d of %d on purchase %d' % (claims, y, n))
                if r.random() < .8:
                    w, which = r.choice((y, y // 2, y // 2)), r.choice((1, 1, 1, 1, 2, 3))
                    add(q + r.randint(0, 3), k.verdict(0, claims, w, which), r.choice(hours), 'verdict %d: %d, kind %d' % (claims, w, which))
                claims += 1
    owed = sum(x for _, d, x in bought if d <= 1)
    for p in range(r.randint(2, 4)):
        d = r.randint(20, 30)
        x = r.choice((owed, owed, owed // 2, owed // 2, 15_000, 10_000, 5_000, 2 * owed))
        add(d, k.pay(0, p, x), r.choice(hours), 'payment %d of %d' % (p, x))
        if r.random() < .85:
            paid = rows[-1][0]
            add(d + r.choice((0, 0, 0, 1, 1, 2, 3, 4)), None, r.choice(hours), 'payment %d comes back' % p)
            rows[-1] = rows[-1][0], k.bounce(0, p, x, paid)
    rows = [(t, seal(x[:8] + t.to_bytes(8, 'little') + x[16:]), w) for (t, x), w in zip(rows, told) if g.OPEN_NS <= t < g.END_NS]
    gap = r.random() < 1 / 3
    t, steps = g.START_NS, []
    while t <= g.END_NS:
        d, h = (t - g.START_NS) // DAY_NS + 1, t % DAY_NS // HOUR
        quiet = gap and (d == 24 and h > 12 or d == 25 and h < 12)
        if not quiet and (h == 0 and r.random() < .9 or h and 19 <= d <= 35 and r.random() < .4 or t == g.END_NS):
            steps.append((t, jp.tick(t), None))
        t += 6 * HOUR
    both = sorted(rows + steps, key=lambda e: e[0])
    return par, [x for _, x, _ in both], [(t, w, x) for t, x, w in both]


DRAWS = {'ret': draw, 'tight': tight}


def tell(par, told):
    for t, w, _ in told:
        if w:
            print('  day %3d %02d:30  %s' % ((t - par['START_DAY'] * DAY_NS) // DAY_NS + 1, t % DAY_NS // HOUR, w[2]))
    steps = sorted({(t - par['START_DAY'] * DAY_NS) // (DAY_NS // 4) for t, w, _ in told if not w})
    print('  steps (day.quarter) other than 00:00:', ' '.join('%d.%d' % (s // 4 + 1, s % 4) for s in steps if s % 4))
    print('  days that begin without a step:', [d + 1 for d in range(par['DAYS']) if d * 4 not in steps])


def small(par, told, keep):
    """Records taken out one at a time as long as keep(records) holds."""
    cur = list(told)
    again = True
    while again:
        again = False
        for i in range(len(cur)):
            if cur[i][1] and 'opened' not in cur[i][1][2]:
                less = cur[:i] + cur[i + 1:]
                try:
                    if keep([x for _, _, x in less]):
                        cur, again = less, True
                        break
                except Exception:
                    pass
    return cur
