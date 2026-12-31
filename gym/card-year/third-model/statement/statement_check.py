"""Compares statement_a and statement_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 statement_check.py compare [N [FIRST]]  N mixed and N // 4 regular streams: the addressed slot after every data record,
                                 the table after every control record, the outputs, the figures of every page; the invariants at
                                 every CHECKPOINT; a restart after every barrier and after 3 of them alone; and the same stream
                                 without its records of kind 22 at version 8 beside this version (PAGE-003)
python3 statement_check.py world [N [FIRST]]   N accounts, each with one or two payments that enter late and are corrected, beside the
                                 same account whose payments were in time: both end alike to the cent, and where they do not, for
                                 one of the three reasons that statement-design.md names, the first owes less
python3 statement_check.py misreadings [N [K M]]  wrong readings planted in statement_b.py (with K and M every M-th from the K-th
                                 on): in how many of N mixed and N // 4 regular streams each shows, counted up to five, which
                                 invariants reject the wrong tables, which worked examples it breaks; fails when one shows on no
                                 stream or breaks no example
python3 statement_check.py examples, raised   both models against statement-examples.md; every number in it raised by one
python3 statement_check.py planted   wrong values in the table of an example, and the invariant that has to name each
python3 statement_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import statement_a
import statement_b
import statement_examples as ex
import statement_invariants as inv
import statement_streams
from statement_a import DAY_NS, NS, R_STATEMENT, WAIVED, u
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_check as five                                  # the comparison tools of versions 4 and 5

life, table = five.life, five.table
NAMES = {**life.NAMES, 'LATE_FEE_FIRST_MAX': 'late_fee_first_max', 'LATE_FEE_REPEAT_MAX': 'late_fee_repeat_max'}
new_a = lambda d, mod=statement_a: mod.Model(**d)
new_b = lambda d, mod=statement_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


def judged(d, recs, onto=None, enough=None):
    """Violated lines at every barrier. onto: the table of this model is judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    for r in recs:
        h.feed(r, m.push(r))
        if other:
            other.push(r)
        if r[22] == 0xFF:
            keep, eg = None, m.egress
            if other:
                t = table(other)
                if t == table(m):
                    old.append(inv.snap(m))
                    continue
                keep = {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
                    m.slot(k).b[:] = t[64 * k:64 * k + 64]
                m.egress = other.egress
            bad.update(v.split()[0] for v in inv.check(m, old[-2:], h))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
                if enough and len(bad) >= enough:
                    break
    return bad


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *statement_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *statement_streams.regular(seed)
    for seed in range(first, first + n // 8):
        yield f'edge {seed}', *statement_streams.edge(seed)


def starts(k):
    """Settings of the late fees and their ceilings, near each other: a run begins or not."""
    rng = random.Random(f'start {k}')
    for _ in range(4):
        most = [rng.choice((0, 3_000, 4_100, 65_535, 65_536)) for _ in range(2)]
        fees = [max(0, min(65_535, x + rng.choice((-1, 0, 0, 1)))) for x in most]
        yield {**ex.BASE, 'LATE_FEE_FIRST': fees[0], 'LATE_FEE_REPEAT': fees[1], 'LATE_FEE_FIRST_MAX': most[0], 'LATE_FEE_REPEAT_MAX': most[1]}


def begins(make, d):
    try:
        return bool(make(d))
    except Exception as e:
        if type(e).__name__ != 'Refused':
            raise
        return False


def pages(m, a):
    if m.R < R_STATEMENT:
        return None
    return m.pages_of(a) if hasattr(m, 'pages_of') else [statement_a.figures(m, a, c) for c in range(m.ledger(a).cycles_closed)]


def differs(a, b, recs):
    at = life.differ(a, b, recs)
    return at if at is not None or all(pages(a, z) == pages(b, z) for z in range(a.A)) else 'page'


def lives(make, d, recs, stops):
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def census(m, seen):
    for a in range(m.A):
        n, got = m.ledger(a).cycles_closed, m.judge(a)
        seen['statements'] += n
        for c in range(m.C):
            g = m.page(a, c)
            if c < n:
                seen['notice ' + ex.WORDS[statement_a.notice_of(g)]] += 1
                own, z = got.fee[c], m.statement(a, c)
                seen['late fees'] += own > 0
                seen['corrections that take a later fee with them'] += g.fees_back > own
                seen['fees that hold in part after a correction'] += 0 < got.kept[c] < own
                seen['tests asked for less than was printed'] += m.tested(a, c) and got.required[c] < z.minimum_due
                seen['payments equal to the reduced requirement'] += m.tested(a, c) and got.count[c] == got.required[c] < z.minimum_due
                seen['statements met by a payment after the due day'] += got.met[c] and got.count[c] < got.required[c]
                seen['of them to the cent'] += got.met[c] and got.count[c] < got.required[c] == got.total[c]
                seen['a cent short of it'] += not got.met[c] and got.total[c] == got.required[c] - 1 and got.least[c] < z.minimum_due
                lost = m.statement(a, c + 1).flags >> 1 if c + 1 < n else got.lost[c]
                seen['cut cycles whose grace came back'] += lost and not got.lost[c]
                seen['cycles that stay charged, with a smaller sum'] += c + 1 < n and got.lost[c] and g.day_sum < m.statement(a, c + 1).interest_sum
                seen['payments moved over a cut'] += g.corrected_day > 0 and c + 1 < n and g.entered_day > m.statement(a, c + 1).closing_day
            seen['waivers applied'] += g.waived_day > 0
            seen['waivers of 0'] += g.waived_day > 0 and not g.waived
            seen['corrections applied'] += g.corrected_day > 0
            seen['corrections with interest'] += g.interest_back > 0
            seen['both on one statement'] += g.waived_day > 0 and g.corrected_day > 0
            seen['records that still wait at the end'] += bool(g.asked >= WAIVED and not g.waived_day) + bool(g.asked % WAIVED and not g.corrected_day)


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = new_a(d), new_b(d)
        at = differs(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        for s in starts(name):
            seen['starts refused' if not begins(new_a, s) else 'starts taken'] += 1
            if begins(new_a, s) != begins(new_b, s):
                diffs.append((name, s))
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] == R_STATEMENT:
            census(a, seen)
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in rng.sample(at, min(len(at), 3)):
                    seen['restarts alone'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                seen['restarts in a row'] += len(at)
                if lives(make, d, recs, at) != whole:
                    bad.append((name, 'restart after every barrier'))
            plain, size = [r for r in recs if r[20:22] != b'\x16\0'], 64 * a.Q0
            old = {k: v for k, v in d.items() if not k.endswith('_MAX')}
            for make in (new_a, new_b):
                x, y = make({**old, 'R': 8}), make(d)
                for i, r in enumerate(plain):
                    x.push(r), y.push(r)
                    if r[22] == 0xFF or i == len(plain) - 1:
                        t = table(y)
                        if (table(x), x.egress) != (t[:size], y.egress) or [r[:46] for r in x.dlq] != [r[:46] for r in y.dlq]:
                            bad.append((name, 'PAGE-003', i))
                            break
                seen['pairs of version 8 and this version'] += 1
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- the same account without the mistake ------------------------------------------------------------------------------
def worlds(seed):
    """(the account with late payments, all corrected; the same with the payments in time), whether one was in credit on some day,
    whether the range ended before a correction, the mistakes. What is paid is decided in the world with the mistakes."""
    rng = random.Random(41 * 10**9 + seed)
    days, day, base = rng.choice((130, 190, 280)), rng.choice((1, 5, 14, 28)), rng.choice((60_000, 400_000, 2_000_000))
    rate = 0 if seed % 4 == 0 else rng.choice((999, 2_400, 2_400, 10_000))
    par, first = dict(A=1, START_DAY=21_184, DAYS=days, N=8, I=1), 21_184
    buys = sorted((first + (rng.randrange(20) if n == 0 else rng.randrange(days)), rng.randrange(base // 9, base)) for n in range(8))
    late = {c: (rng.choice((1, 2, 3, 4, 9, 16)), rng.randrange(0, 70)) for c in rng.sample(range(0, 4), rng.choice((1, 1, 2)))}
    habit, tilt, early = [rng.random() for _ in range(12)], [rng.choice((0, 0, 0, -1, 1)) for _ in range(12)], [rng.choice((0, 2, 2, 11)) for _ in range(12)]
    after = {c: rng.choice((1, 5, 9)) for c in range(12) if rng.random() < .3}    # a little more comes after the due day
    waive = {c: rng.choice((1, 20, 40)) for c in range(12) if rng.random() < .12}
    ticks = [d for d in range(first, first + days + 1) if d in (first, first + days) or seed % 3 or rng.random() > .1]
    in_book = lambda d: max(q for q in ticks if q <= d)     # the day from which a payment of day d counts
    noon, paid, out, below, short = 12 * 3_600 * NS, {}, [], False, False
    for mistake in (True, False):
        m = new_a(par)
        m.push(statement_a.OPENRATE(1, 99_999_999, day, rate, m.START_NS - NS))
        plan, asks, num, seen = [], [], 0, 0
        for d in range(first, first + days + 1):
            if d in ticks:
                m.push(statement_a.TICK(d * DAY_NS))
            below |= m.ledger(0).posted_balance < 0
            if d == first + days:
                break
            t = d * DAY_NS
            for n, (q, x) in enumerate(buys):
                if q == d:
                    h = m.P0 + n
                    for r in statement_a.DECIDE(1, h, x, t, issuer=1), statement_a.RECORD(1, h, x, t, issuer=1), statement_a.PART(1, h, x, t):
                        m.push(r)
            n = m.ledger(0).cycles_closed
            if n > seen:
                seen, c, z = n, n - 1, m.statement(0, n - 1)
                if mistake:
                    got = m.judge(0)
                    x = max(0, (got.required[c] if habit[c] < .5 else z.new_balance if habit[c] < .8 else z.minimum_due // 2) + tilt[c])
                    paid[c] = max(x, got.required[c]) if c in late else x
                q = z.due_day - early[c]
                if paid.get(c, 0) > 0:
                    e = z.due_day + late[c][0] if c in late and mistake else q
                    plan.append((e, paid[c]))
                    if c in late and mistake:
                        asks.append((e + 1 + late[c][1], c, paid[c], (in_book(q), in_book(e))))
                    if c in after and mistake:
                        paid[c, 1] = rng.randrange(1, 2 + paid[c] // 2)
                    if c in after:
                        plan.append((z.due_day + after[c], paid[c, 1]))
                if c in waive:
                    asks.append((z.due_day + waive[c], c, 0, (0, 0)))
            for q, x in [p for p in plan if p[0] == d]:
                plan.remove((q, x))
                m.push(statement_a.PAY(1, 1, num, x, t + noon))
                num += 1
            for q in [p for p in asks if p[0] == d]:
                asks.remove(q)
                m.push(statement_a.CREDIT(m, 1, q[1], 2 if q[2] else 1, q[2], t + noon, q[3]))
        out.append(m)
        short |= any(q[2] for q in asks) or any(q[0] < first + days for q in plan) or mistake and any(q[1] in late.values() for q in plan)
        out.append(plan)
    short |= len(out[1]) != len(out[3])
    return (out[0], out[2]), below, short, late


def world(n, first=0):
    seen, bad = collections.Counter(), []
    for seed in range(first, first + n):
        (m, right), below, short, late = worlds(seed)
        if short:
            seen['left out: the range ends before the correction'] += 1
            continue
        got, want, x = m.judge(0), right.judge(0), m.ledger(0).posted_balance - right.ledger(0).posted_balance
        n_ = len(got.kept)
        late = [c for c in late if c < n_ and m.page(0, c).corrected_day]
        kinder = any(got.count[c] < got.required[c] and got.met[c] or got.count[c] < got.balance[c] and want.lost[c] and not got.lost[c] for c in range(n_))
        kind = 'in credit on some day' if below else 'compared to the cent' if (got.kept, got.lost) == (want.kept, want.lost) else \
            'a payment after a due day met what a statement should have asked for' if kinder else 'the late payment helped to pass the next test'
        none_more = all(k <= w for k, w in zip(got.kept, want.kept)) and all(k <= w for k, w in zip(got.lost, want.lost))
        seen['accounts'] += 1
        seen['with missing TICKs'] += seed % 3 == 0
        seen['payments that entered after the next cut'] += sum(c + 1 < n_ and m.page(0, c).entered_day > m.statement(0, c + 1).closing_day for c in late)
        seen['corrections'] += len(late)
        seen['corrections with interest'] += sum(m.page(0, c).interest_back > 0 for c in late)
        seen['later fees taken along'] += sum(m.page(0, c).fees_back > got.fee[c] for c in late)
        seen[kind] += 1
        seen[kind + ': equal'] += x == 0
        seen[kind + ': cardholder owes less, at most'] = max(seen[kind + ': cardholder owes less, at most'], -x)
        led, other = m.ledger(0), right.ledger(0)
        since = max([m.page(0, c).corrected_day for c in late], default=0)
        alike = x == 0 and got.kept == want.kept and got.interest == want.interest and (led.interest_sum, led.grace) == (other.interest_sum, other.grace) \
            and all(getattr(m.statement(0, c), f) == getattr(right.statement(0, c), f) for c in range(n_) if m.statement(0, c).closing_day >= since for f in ('new_balance', 'interest_sum', 'minimum_due'))
        if x > 0 or not below and not none_more or kind == 'compared to the cent' and not alike:
            bad.append((seed, kind, x, late, got.kept, want.kept, got.interest, want.interest))
    print(*(f'{k}: {v}' for k, v in seen.items()), sep='\n')
    print(len(bad), 'accounts end otherwise than the rule says')
    print(*bad[:5], sep='\n')
    return not bad


# -- the worked examples: statement_examples.py ---------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('statement_a', new_a), ('statement_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
COUNTS = "                missed = early < least and not (least0 < self.g(z[k], 44, 4) and both >= least)\n"
AGAIN = "                again = [f for f in told.holds[-6:] if f]\n"
HOLD = "                hold = min(fee, least, self.p.late_fee_repeat if again else self.p.late_fee_first) if missed else 0\n"
MARK = "                mark = mark and early < b and not (b0 < self.g(z[k], 16, 8, True) and both >= b)\n"
STAYS = "                missed = missed and not self.g(q[k], 14, 2) >> 15\n                hold *= missed\n"
STAND = "                stand = [f * (gone[k] > by) for k, f in enumerate(told.holds)]\n"
ASKS = "                to.append((b, min(MAX, b, max(2_500, b // 100 + (stand[-1] if stand else 0) + i)) if b > 0 else 0))\n"
BINS = "                    paid[c][not c or day > due[c - 1]] += y\n"
FEEDAYS = "                    for d in range(due[k] + 1, min(gone[k], today)):\n"
LATE = "                    late = late_sum - sum(less[d] for d in range(due[k] + 1, stop))\n"
WHOLE = "                        total -= sum(less[d] for d in range(closing[k] + 1, stop))\n"
LOST = "                        total = min(total, late + (b - early) * (due[k] + 1 - self.g(z[k], 28, 4)))\n"
FREE = "                        total = 0 if c < n else day_sum\n"
READY = "               and max(self.g(z[j], 32, 4) + 1, self.g(q[j], 6, 2)) <= today]\n"
NEWS = "        new = [j for j in range(n) if self.g(q[j], 0, 4) % (1 << 31) and not self.g(q[j], 12, 2)\n"
AGAIN_NOW = "        if new or here and was:\n"
BACK = "            self.add(led, 0, 8, -total)\n"
RUNNING = "            self.s(led, 40, 8, told.sums[-1])\n"
GRACE = "            self.s(led, 57, 1, 2 * told.marks[-1] + (n > 1 and told.marks[-2]))\n"
STORED = "                    self.s(q[j], 32, 8, told.sums[j])\n"
STORED_LATE = "                self.s(q[j], 40, 8, told.late[j])\n"
WAIVE = "            if self.g(q[j], 0, 4) >> 31 and charged and self.g(q[j], 10, 2) == 0:\n                x = self.story(a).holds[j]\n"
GONE = "                self.add(led, 0, 8, -x)\n"
WAIVES = "        for j in range(n):\n            charged = "
FEES = "            self.s(self.stmt(a, c), 42, 2, told.holds[c - 1])\n"
BALANCE = "        self.s(z, 16, 8, told.asked[-1][0])\n"
MINIMUM = "        self.s(z, 44, 4, told.asked[-1][1])\n"
COUNTED = "        self.s(led, 48, 8, told.early[-1])\n"
TEST = "        super().due_test(a, d)\n        self.s(led, 48, 8, paid)\n"
CLOSE = "                self.s(z, 44, 4, max(0, min(b, MAX, max(2_500, b // 100 + fee + i))))\n"
AFTER = "        self.settle_credits(a, d + 1)\n"
FIRST = "        if d == self.first:\n            self.settle_credits(a, d)\n"
INSIDE = "                self.add(self.auth(a), 8, 8, self.settle_credits(a, self.first))"
OWED = "        self.run_to(a, today - 1)\n"
SHOWN = "    shown = k >= 42 and pay >= least\n"
LOAD = "\n    # -- the figures of the pages\n"
DATE = "(self.g(h, 8, 4) + self.open_ns // NS) // 86_400)"
FEE_NOW = "(self.g(z[k + 1], 42, 2) if k + 1 < n else self.g(led, 58, 2))"


def beside(at, size):
    """The program keeps bytes of the places beside the table: after a start they are 0."""
    return LOAD, "\n    def load(self, table, epoch):\n        super().load(table, epoch)\n        for h in range(self.pages, self.slots):\n            self.s(h, %d, %d, 0)\n        return self\n" % (at, size) + LOAD


W = [  # what is misread, then pairs of text of statement_b.py and text put in its place
    # the record
    ("a waiver may name an amount", ("            return x == right == came == 0\n", "            return right == came == 0\n")),
    ("a waiver may name days", ("            return x == right == came == 0\n", "            return x == 0\n")),
    ("a third reason is taken", ("        return why == 2 and 0 < x", "        return why in (2, 3) and 0 < x")),
    ("a correction without an amount is taken", ("why == 2 and 0 < x <= MAX", "why == 2 and 0 <= x <= MAX")),
    ("the two days may be the same", ("<= right < came <=", "<= right <= came <=")),
    ("the second day may lie behind the range", (" <= self.p.start_day + self.p.days - 1\n", "\n")),
    ("the first day may lie before the range", ("self.p.start_day <= right < came", "0 < right < came")),
    ("the account in the record is not compared with the place", ("        if acc not in range(1, self.p.a + 1) or h not in range(self.page(acc - 1, 0), self.page(acc, 0)):\n", "        if h not in range(self.page(0, 0), self.slots):\n")),
    ("the rest of the payload is not checked", (" or any(rec[80:])", "")),
    ("a second correction puts its amount and days in the place", ("            elif had % (1 << 31) == 0:\n                self.s(h, 0, 4, had + struct", "            else:\n                self.s(h, 0, 4, (had >> 31 << 31) + struct")),
    # which late fees hold
    ("a correction gives back the named fee only", (HOLD, HOLD.rstrip("\n") + "\n                hold = hold if self.g(q[k], 12, 2) or k in new else fee\n")),
    ("the corrected statement counts as met whatever the amount", (COUNTS, COUNTS + "                missed = missed and not (self.g(q[k], 12, 2) or k in new)\n")),
    ("the statement whose payment was late is not judged again", ("                missed = early < least and not (least0 < self.g(z[k], 44, 4) and both >= least)\n",
     "                missed = early < least and not (least0 < self.g(z[k], 44, 4) and both >= least) or fee > 0 and bool(self.g(q[k], 12, 2) or k in new)\n")),
    ("a later fee is judged by the printed minimum", (COUNTS, "                missed = early < self.g(z[k], 44, 4)\n")),
    ("a repeat stays one after its cause is gone", (AGAIN, "                again = [c for c in range(max(1, k - 5), k + 1) if self.g(z[c], 42, 2)]\n")),
    ("a waived fee does not make the next one a repeat", (AGAIN, "                again = [f for y, f in enumerate(told.holds) if f and y >= k - 6 and gone[y] == 10**9]\n"), (FEES, "            self.s(self.stmt(a, c), 42, 2, told.holds[c - 1] * (not self.g(self.page(a, c - 1), 10, 2)))\n")),
    ("a corrected fee makes the next one a repeat", (AGAIN, "                again = [f for y, f in enumerate(told.holds) if y >= k - 6 and (f or self.g(q[y], 12, 2) and self.g(z[y + 1], 42, 2))]\n"), (FEES, "            self.s(self.stmt(a, c), 42, 2, told.holds[c - 1] or (self.g(self.stmt(a, c), 42, 2) if self.g(self.page(a, c - 1), 12, 2) else 0))\n")),
    ("the repeat amount looks at seven statements", (AGAIN, AGAIN.replace('-6', '-7'))),
    ("the fee that holds is not cut to what is required", (HOLD, HOLD.replace("least, ", ""))),
    ("interest given back stays in the required minimum", (ASKS, ASKS.replace(" + i))", " + self.g(z[c], 56, 8, True) * rate // YEAR))"))),
    ("a fee given back stays in the required minimum", (ASKS, ASKS.replace("(stand[-1] if stand else 0)", "self.g(z[c], 42, 2)"))),
    ("what is given back stays in the balance", (ASKS, "                b = self.g(z[c], 16, 8, True)\n" + ASKS)),
    ("a waiver lowers what an earlier test required", (STAND, STAND.replace("gone[k] > by", "gone[k] == 10**9"))),
    ("a waived fee is still asked for", (STAND, "                stand = list(told.holds)\n")),
    ("a waiver on the due day comes too late for its test", (STAND, STAND.replace("gone[k] > by", "gone[k] >= by"))),
    ("the due test asks for the printed minimum", (MINIMUM, "")),
    ("the late fee is capped by the printed minimum", (TEST, "        super().due_test(a, d)\n        if self.g(led, 56, 1):\n            more = min(int.from_bytes(keep[z][44:48], 'little'), self.p.late_fee_repeat if any(told.holds[-7:-1]) else self.p.late_fee_first) - self.g(led, 58, 2)\n            self.add(led, 58, 2, more)\n            self.add(led, 0, 8, more)\n        self.s(led, 48, 8, paid)\n")),
    ("the live repeat looks at the fees as charged", (FEES, "            pass\n")),
    ("a fee that has gone back holds again", (STAYS, "")),
    # which payments count
    ("a payment after the due day never counts", (COUNTS, "                missed = early < least\n")),
    ("a payment after the due day counts for the corrected statement itself", (COUNTS, COUNTS.replace("least0 < self.g(z[k], 44, 4)", "(least0 < self.g(z[k], 44, 4) or self.g(q[k], 12, 2) or k in new)"))),
    ("a payment after the due day counts although no less is asked for", (COUNTS, COUNTS.replace("least0 < self.g(z[k], 44, 4)", "b0 < self.g(z[k], 16, 8, True)"))),
    ("a payment that comes after the correction changes nothing", (AGAIN_NOW, "        if new:\n")),
    ("a moved payment counts for both statements", (BINS, "                    paid[c][not c or day > due[c - 1]] += y * (y > 0 or c == 0 or day > due[c - 1])\n                    owed_too = owed_too + y * (y < 0 < c and day <= due[c - 1]) if day == came else 0\n                    twice[c] = twice.get(c, 0) + y * (y < 0 < c and day <= due[c - 1])\n"),
     ("        less = collections.Counter()                        # by day: what was told too much\n", "        less, twice = collections.Counter(), {}\n"), ("            owed += self.g(z[c], 8, 8, True) - sum(paid[c]) + i\n", "            owed += self.g(z[c], 8, 8, True) - sum(paid[c]) - twice.get(c, 0) + i\n")),
    ("the live test counts a payment that was moved away", (COUNTED, "")),
    ("the moved payment stays in the balance of the statement between", ("            owed += self.g(z[c], 8, 8, True) - sum(paid[c]) + i\n", "            owed += self.g(z[c], 8, 8, True) - self.g(z[c], 48, 8, True) + i\n")),
    # grace and the sums
    ("grace needs the printed balance", (BALANCE, "")),
    ("a correction does not give grace back", (MARK, "")),
    ("a payment after the due day gives no grace back", (MARK, "                mark = mark and early < b\n")),
    ("the running cycle keeps its marks", (GRACE, "")),
    ("the running cycle keeps its sum", (RUNNING, "")),
    ("a cycle that is free again keeps the days after the due day", (FREE, "                        total = 0 if c < n else late\n")),
    ("a cycle that is charged from its due day on keeps the whole sum", (LOST, "                        total -= sum(less[d] for d in range(closing[k] + 1, stop))\n")),
    ("the unpaid rest counts from the closing day", (LOST, LOST.replace("self.g(z[k], 28, 4)", "closing[k]"))),
    ("the payment is taken out of one day too many", ("less.update(dict.fromkeys(range(right, came), x))", "less.update(dict.fromkeys(range(right, came + 1), x))")),
    ("the first day of the payment stays charged", ("less.update(dict.fromkeys(range(right, came), x))", "less.update(dict.fromkeys(range(right + 1, came), x))")),
    ("the interest on a wrong fee stays", (FEEDAYS, "                    for d in range(0):\n")),
    ("a waived fee is taken out of the days after the waiver as well", (FEEDAYS, "                    for d in range(due[k] + 1, today):\n")),
    ("interest on wrong interest stays", ("                for d in range(closing[c] + 1, today):\n", "                for d in range(0):\n")),
    ("the sums are not brought up to date by a correction", (STORED, "                    pass\n")),
    ("the sum after the due day is not brought up to date", (STORED_LATE, "")),
    ("the sum of a cut cycle is taken as it was billed", ("                total = day_sum if c < n else", "                total = self.g(z[c], 56, 8, True) if c < n else")),
    ("interest is not given back", ("            cost = min(sum(was.charges)", "            cost = 0 * min(sum(was.charges)")),
    # when a record is applied
    ("a correction waits for a fee", (NEWS, NEWS.rstrip("\n") + " and " + FEE_NOW.replace("k", "j") + "\n")),
    ("a correction does not wait for the due day", (READY, "               and self.g(q[j], 6, 2) <= today]\n")),
    ("a correction does not wait for its second day", (READY, "               and self.g(z[j], 32, 4) < today]\n")),
    ("a waiver without a fee is used up", (WAIVE, WAIVE.replace(">> 31 and charged and", ">> 31 and"))),
    ("a waiver gives back the fee as it was charged", (WAIVE, WAIVE.replace("self.story(a).holds[j]", "charged"))),
    ("a correction after a waiver is not taken", (NEWS, NEWS.replace("not self.g(q[j], 12, 2)", "not self.g(q[j], 12, 2) and not self.g(q[j], 10, 2)"))),
    ("the waiver goes before the correction", (OWED, OWED + "        for j in range(n):\n            charged = self.g(z[j + 1], 42, 2) if j + 1 < n else self.g(led, 58, 2)\n            if self.g(q[j], 0, 4) >> 31 and charged and self.g(q[j], 10, 2) == 0:\n                x = self.story(a).holds[j]\n                self.s(q[j], 8, 2, x)\n                self.s(q[j], 10, 2, today)\n                self.add(led, 0, 8, -x)\n                early_ = x\n                self.add(self.auth(a), 8, 8, x)\n")),
    ("the credit stands in the place of the last statement", ("q[new[0] if new else here[0]]", "q[new[-1] if new else here[-1]]")),
    ("what is given back counts from the next day", (OWED, "        self.run_to(a, today)\n")),
    ("a credit is a payment", (BACK, BACK + "            self.add(led, 48, 8, total)\n"), (GONE, GONE + "                self.add(led, 48, 8, x)\n")),
    ("a credit is a purchase taken back", (BACK, BACK + "            self.add(led, 16, 8, -total)\n"), (GONE, GONE + "                self.add(led, 16, 8, -x)\n")),
    ("the open-to-buy waits for the next closed day", (INSIDE, "                self.settle_credits(a, self.first)")),
    ("a waiting record is applied at the next TICK", (AFTER, "")),
    ("a record of the window is applied after its closed days", (FIRST, "")),
    ("the cut statement loses its fee", (GONE, GONE + "                if j + 1 < n:\n                    self.add(self.stmt(a, j + 1), 42, 2, -x)\n")),
    ("a correction takes the mark from the ledger", (BACK, BACK + "            self.s(led, 56, 1, 0)\n")),
    ("a fee given back stays in the next printed minimum", (CLOSE, "")),
    ("the printed minimum loses every credit of its cycle", (CLOSE, "                begin = self.g(self.stmt(a, c - 1), 24, 4)\n                fee = self.g(z, 42, 2) - sum(self.g(self.page(a, j), f, n) for j in range(c) for f, n, day in ((8, 2, 10), (16, 4, 12)) if begin < self.g(self.page(a, j), day, 2))\n" + CLOSE)),
    # what is kept beside the table
    ("the records are kept beside the table", beside(0, 8)),
    ("what counted at a test is kept beside the table", beside(24, 8)),
    ("the sums are kept beside the table", beside(32, 8)),
    ("the sum after the due day is kept beside the table", beside(40, 8)),
    # the notices and the page
    ("the 1% is taken before the interest is added", ("        pay = max(2_500, i + s // 100)\n", "        pay = max(2_500, i + (s - i) // 100)\n")),
    ("half a cent of a month's interest is dropped", ("(2 * rest >= YEARLY)", "(2 * rest > YEARLY)")),
    ("a month's interest is truncated", ("    return whole + (2 * rest >= YEARLY)\n", "    return whole\n")),
    ("the first payment is the printed minimum", ("        pay = max(2_500, i + s // 100)\n", "        pay = max(2_500, i + s // 100) if paid else least\n")),
    ("the last payment is a full one", ("    return k, sum(paid), pay * shown\n", "    return k, sum(paid[:-1]) + max(2_500, paid[-1]), pay * shown\n")),
    ("the 36 months are left out from 36 months down", (SHOWN, SHOWN.replace("k >= 42", "k > 36"))),
    ("the 36 months are shown when their payment is below the minimum", (SHOWN, "    shown = k >= 42\n")),
    ("a 36-month payment equal to the minimum is left out", (SHOWN, SHOWN.replace("pay >= least", "pay > least"))),
    ("the 36-month payment is one that nearly repays", ("    while reach(pay) < b:\n", "    while reach(pay) < b - 36:\n")),
    ("a minimum below the interest is estimated all the same", ("            return 0, 0, in_36(b, rate)\n", "            pass\n")),
    ("the estimate stops at 600 months", ("    while s > 0 and k <= 1_200:\n", "    while s > 0 and k <= 600:\n"), ("    if k > 1_200:\n", "    if k > 600:\n")),
    ("a balance that the minimum pays is estimated", ("    if b <= 0 or least == b:\n", "    if b <= 0:\n")),
    ("a time in years is rounded down", ("    years = months // 12 + (months % 12 >= 6)\n", "    years = months // 12\n")),
    ("a time is printed in years from 12 months on", ("if months < 24 else", "if months < 12 else")),
    ("a saving below 0 is shown", ("(cost - min(36 * pay, cost))", "(cost - 36 * pay)")),
    ("a purchase has the day on which it was posted", (DATE, "(second - 1) // 86_400)")),
    ("a credit stands on the page by the cut day", ("sorted(x for x in given if begin < x[0] <= closing)", "sorted(x for x in given if cut <= x[0] < at)")),
    ("a credit of a closing day stands on two pages", ("sorted(x for x in given if begin < x[0] <= closing)", "sorted(x for x in given if begin <= x[0] <= closing)")),
    ("an open approval is listed as a purchase", ("if self.g(h, 56, 4) and self.g(h, 48, 1) != 1 and cut", "if self.g(h, 48, 1) and cut")),
    ("a statement counts as missed when it was marked", ("                        tested and missed[c]))\n", "                        bool(self.g(self.stmt(a, c + 1), 41, 1) & 1 if c + 1 < n else self.g(self.ledger(a), 56, 1))))\n")),
    ("a corrected statement never counts as missed", ("                        tested and missed[c]))\n", "                        tested and missed[c] and not self.g(q, 12, 2)))\n")),
    # the ceilings
    ("a fee equal to its ceiling is refused", ("p.late_fee_first <= p.late_fee_first_max <=", "p.late_fee_first < p.late_fee_first_max <=")),
    ("a fee above its ceiling starts", ("p.late_fee_repeat <= p.late_fee_repeat_max <= 65_535", "p.late_fee_repeat_max <= 65_535")),
]


def plant(pairs):
    src = open(statement_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted22')
    mod.__file__ = statement_b.__file__
    sys.modules['planted22'] = mod
    exec(compile(src, 'planted22', 'exec'), mod.__dict__)
    return mod


def trace(m, recs):
    """What the model says after every record, as hashes; the pages at the end."""
    out, count = [], len(table(m)) // 64
    for r in recs:
        m.push(r)
        h = u(r, 16, 4)
        out.append(hash(life.slot(m, h) if r[22] == 1 and h < count else table(m) if r[22] != 1 else b''))
    return out, hash(b''.join(m.egress)), hash(b''.join(m.dlq)), [pages(m, a) for a in range(m.A if hasattr(m, 'A') else m.p.a)]


def misreadings(n, part=0, of=1, only=None):
    cases = [c[1:] for c in pool(n)]
    right = [trace(new_a(d), recs) for d, recs in cases]
    whole = {}
    missed, silent = 0, []
    chosen = [w for w in W if w[0] in only] if only else W[part::of]
    for what, *pairs in chosen:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = []
        for k, (d, recs) in enumerate(cases):
            try:
                other = trace(make(d), recs) != right[k]
            except (ValueError, OverflowError, statement_b.Refused, mod.Refused):
                other = True
            if not other and 'beside the table' in what and d['R'] == R_STATEMENT:    # shows only after a restart
                at = five.d_ok(recs)
                if k not in whole:
                    whole[k] = lives(new_b, d, recs, at)
                other = lives(make, d, recs, at) != whole[k]
            other = other or any(begins(make, s) != begins(new_b, s) for s in starts(k))
            if other:
                hit.append((d, recs))
                if len(hit) == 5:
                    break
        found = collections.Counter()
        for c in hit[:20]:
            try:
                got = judged(*c, onto=make, enough=2)
            except (ValueError, OverflowError, mod.Refused):
                got = {'no table'}
            found.update(got)
            if len(found) > 1:
                break
        ex.RUNS.clear()
        shown = []
        for s in ex.sections():
            try:
                told = ex.example(s, make)[1]
            except mod.Refused:
                told = True
            if told:
                shown.append(s.split(':')[0])
        for e in shown if not found else ():                # silent on the streams: is it on every example too?
            line = re.search(r'^Run: (.*)$', next(s for s in ex.sections() if s.startswith(e + ':')), re.M)
            if line and not found:
                d, recs, _ = ex.records(line[1])
                try:
                    found.update(judged(d, recs, onto=make, enough=2))
                except mod.Refused:
                    pass
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):3} of the first {k + 1:3}  {what}  (invariants: {', '.join(sorted(found)) or 'silent'}; "
              f"examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print(len(chosen) - missed, 'of', len(chosen), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                 # example, barrier, earlier barrier, with ingress, (slot, field): value,
    # violated line; None: none, and with the ingress VM7 or VI5
    ('J12', '27 Mar', None, False, {('P', 1, 'fees_back'): 7_099, ('L', 'posted_balance'): 392_011, ('A', 'open_to_buy'): 99_607_988}, 'VM1'),
    ('J12', '27 Mar', None, False, {('P', 1, 'fees_back'): 3_000, ('L', 'posted_balance'): 396_110, ('A', 'open_to_buy'): 99_603_889}, 'VM1'),
    ('J72', '29 Apr', None, False, {('P', 3, 'months'): 144}, 'VM1'),
    ('J12', '27 Mar', None, False, {('L', 'posted_balance'): 392_011}, 'INV-002'),
    ('J4', '6 Apr', None, False, {('P', 1, 'interest_back'): 3_237, ('L', 'posted_balance'): -4_943, ('A', 'open_to_buy'): 100_004_942}, 'VM2'),
    ('J1', '6 Mar', None, False, {('P', 1, 'interest_back'): 2_441, ('L', 'posted_balance'): 50_001, ('A', 'open_to_buy'): 99_949_998}, 'VM2'),
    ('J1', '6 Mar', None, False, {('P', 1, 'asked'): 0}, 'VM3'),
    ('J1', '6 Mar', None, False, {('P', 1, 'corrected_day'): 21_237}, 'VM3'),
    ('J1', '6 Mar', None, False, {('P', 1, 'right_day'): 21_237}, None),
    ('J1', '6 Mar', None, True, {('P', 1, 'right_day'): 21_237}, 'VM7'),
    ('J1', '6 Mar', None, False, {('L', 'grace'): 2}, 'VI2'),
    ('J1', '5 Mar', None, False, {('P', 1, 'asked'): 1 << 31}, 'VM4'),
    ('J28', '27 Feb', None, False, {('P', 1, 'waived_day'): 21_239}, 'VM5'),
    ('J12', '2 Apr', None, False, {('S', 3, 'minimum_due'): 8_020}, 'INV-030'),
    ('J12', '25 Mar', None, False, {('P', 2, 'counted'): 3_989}, None),
    ('J12', '25 Mar', None, True, {('P', 2, 'counted'): 3_989}, 'VM7'),
    ('J12', '25 Mar', None, False, {('P', 2, 'counted'): 3_991}, 'VM6'),
    ('J1', '25 Mar', None, False, {('L', 'past_due'): 1}, 'INV-031'),
    ('J17', '2 May', None, False, {('P', 3, 'months'): 100}, 'VM8'),
    ('J17', '2 May', None, False, {('P', 3, 'payment_36'): 0}, 'VM8'),
    ('J12', '28 Mar', '27 Mar', False, {('P', 1, 'corrected_day'): 21_270}, 'VM9'),
    ('J12', '28 Mar', None, False, {('P', 1, 'corrected_day'): 21_270}, None),
    ('J12', '27 Mar', None, False, {('P', 3, 'counted'): 1}, 'VM10'),
    ('J1', '27 Feb', None, False, {('P', 1, 'late_sum'): 1_152_501}, 'VM11'),
    ('J8', '28 Feb', None, False, {('L', 'interest_sum'): 1_150_001}, 'VM11'),
    ('J57', '6 Apr', None, False, {('P', 1, 'day_sum'): 2_609_999}, None),
    ('J57', '6 Apr', None, True, {('P', 1, 'day_sum'): 2_609_999}, 'VI5'),
    ('J57', '7 Apr', '6 Apr', False, {('P', 1, 'day_sum'): 2_610_001}, 'VM9'),
    ('J41', '25 Mar', None, False, {('L', 'grace'): 3}, 'VI2')]


def planted():
    ok = True
    for name, day, before, ingress, edits, want in PLANTED:
        sec = next(s for s in ex.sections() if s.startswith(name + ':'))
        d, recs, _ = ex.records(re.search(r'^Run: (.*)$', sec, re.M)[1])
        m, old = new_a(d), []
        h = inv.History(m)
        at, early = (ex.when(x + ' 00:00', d) if x else None for x in (day, before))
        for r in recs:
            h.feed(r, m.push(r))
            if r[22] == 0xFF and u(r, 8, 8) == early:
                old = [inv.snap(m)]
            if r[22] == 0xFF and u(r, 8, 8) == at:
                break
        right = inv.check(m, old, h)
        for (kind, *where), v in edits.items():
            slot = {'L': m.ledger(0), 'A': m.auth(0)}.get(kind) or (m.page if kind == 'P' else m.statement)(0, where[0])
            setattr(slot, where[-1], v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        ok &= not right and (want in got if want else not got)
        print(name, day, {' '.join(map(str, k)): v for k, v in edits.items()}, 'with' if ingress else 'without', 'ingress; right:', right or 'silent', 'planted:', *(got or ['silent']))
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out, seen = [], collections.Counter()

    def add(name, d, recs):
        runs = [ex.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0][1:] == runs[1][1:], name
        m = new_a(d)
        m.load(runs[0][1], 0)
        if d['R'] == R_STATEMENT:
            census(m, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        line = re.search(r'^Run: (.*)$', sec, re.M)
        if line and int(sec[1:].split(':')[0]) in (1, 3, 5, 8, 9, 12, 13, 17, 19, 21, 23, 25, 29, 31, 33, 35, 36, 38, 39, 40, 41, 42, 46, 47, 48, 51, 57, 66, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78):
            d, recs, _ = ex.records(line[1])
            add(sec.split(':')[0], d, recs)
    rows = []
    for name, d, recs in pool(4 * n):
        if len(recs) <= 420:
            m, c = new_a(d), collections.Counter()
            for r in recs:
                m.push(r)
            if d['R'] == R_STATEMENT:
                census(m, c)
            rows.append((-sum(min(1, c[k]) for k in ('corrections that take a later fee with them', 'fees that hold in part after a correction', 'both on one statement',
                                                    'statements met by a payment after the due day', 'cycles that stay charged, with a smaller sum',
                                                    'payments moved over a cut', 'payments equal to the reduced requirement')), len(rows), name, d, recs))
    rows.sort(key=lambda r: r[:2])
    for _, _, name, d, recs in rows[:n - len(out)]:
        add(name, d, recs)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records;', os.path.getsize(os.path.join(HERE, 'vectors.json')), 'bytes', dict(seen))
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            run = ex.play(make, d, recs, [(d['R'], None)])
            if {**v, **five.pack(run, recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [200])), 'world': lambda: world(*(arg or [300])), 'misreadings': lambda: misreadings(*(arg or [80])),
          'examples': examples, 'raised': raised, 'planted': planted, 'write': lambda: write(*(arg or [60])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
