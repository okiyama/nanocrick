"""Compares statement_a and statement_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 statement_check.py compare [N [FIRST]]  N mixed and N // 4 regular streams: the addressed slot after every data record,
                                 the table after every control record, the outputs, the figures of every page; the invariants at
                                 every CHECKPOINT; a restart after every barrier and after 3 of them alone; and the same stream
                                 without its records of kind 22 at version 8 beside this version (PAGE-003)
python3 statement_check.py world [N]   N accounts at rate 0, each with one or two payments that enter late and are corrected, beside
                                 the same account whose payments were in time: both end alike to the cent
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
from statement_a import DAY_NS, NS, R_STATEMENT, u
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
                seen['notice ' + ex.WORDS[g.notice]] += 1
                own = got.fee[c + 1]
                seen['late fees'] += own > 0
                seen['corrections that take a later fee with them'] += g.fees_back > own
                seen['fees that hold in part after a correction'] += 0 < got.kept[c + 1] < own
                z = m.statement(a, c)
                seen['tests asked for less than was printed'] += m.tested(a, c) and m.judge(a, z.due_day).required[c] < z.minimum_due
                seen['payments equal to the reduced requirement'] += m.tested(a, c) and g.counted == m.judge(a, z.due_day).required[c] < z.minimum_due
            seen['waivers applied'] += g.waived_day > 0
            seen['waivers of 0'] += g.waived_day > 0 and not g.waived
            seen['corrections applied'] += g.corrected_day > 0
            seen['corrections with interest'] += g.interest_back > 0
            seen['interest cut by the bound'] += 0 < g.interest_day and g.interest_back < g.interest_asked
            seen['both on one statement'] += g.waived_day > 0 and g.corrected_day > 0
            seen['records that still wait at the end'] += bool(g.asked & 1 and not g.waived_day) + bool(g.asked & 2 and not g.corrected_day)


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
def worlds(seed, rate):
    """(account with late payments, all corrected; the same with the payments in time; interest wrongly billed was named)."""
    rng = random.Random(41 * 10**9 + seed)
    days, day, base = rng.choice((130, 190, 280)), rng.choice((1, 5, 14, 28)), rng.choice((60_000, 400_000, 2_000_000))
    par = dict(A=1, START_DAY=21_184, DAYS=days, N=8, I=1)
    buys = sorted((par['START_DAY'] + (rng.randrange(20) if n == 0 else rng.randrange(days)), rng.randrange(base // 9, base)) for n in range(8))
    late = {c: (rng.randrange(1, 5), rng.randrange(0, 70)) for c in rng.sample(range(1, 4), rng.choice((1, 1, 2)))}
    habit, tilt = [rng.random() for _ in range(12)], [rng.choice((0, 0, 0, -1, 1)) for _ in range(12)]
    paid, out, waiting = {}, [], []
    for mistake in (True, False):
        m, noon = new_a(par), 12 * 3_600 * NS
        other = out[0] if out else None
        m.push(statement_a.OPENRATE(1, 99_999_999, day, rate, m.START_NS - NS))
        plan, asks, num = [], [], 0
        for d in range(par['START_DAY'], par['START_DAY'] + days):
            t = d * DAY_NS
            m.push(statement_a.TICK(t))
            for n, (q, x) in enumerate(buys):
                if q == d:
                    h = m.P0 + n
                    for r in statement_a.DECIDE(1, h, x, t, issuer=1), statement_a.RECORD(1, h, x, t, issuer=1), statement_a.PART(1, h, x, t):
                        m.push(r)
            n = m.ledger(0).cycles_closed
            if n and m.statement(0, n - 1).due_day - 2 == d:
                z, c = m.statement(0, n - 1), n - 1
                if mistake:                                 # what is paid is decided in the world with the mistake
                    got = m.judge(0)
                    x = max(0, (got.required[c] if habit[c] < .6 else z.new_balance if habit[c] < .8 else z.minimum_due // 2) + tilt[c])
                    paid[c] = max(x, got.required[c]) if c in late else x
                if paid[c] > 0:
                    lag = late[c][0] if c in late and mistake else 0
                    plan.append((z.due_day + lag, paid[c]))
                if c in late and mistake:
                    asks.append((z.due_day + late[c][0] + late[c][1], c))
            for q, x in [p for p in plan if p[0] == d]:
                plan.remove((q, x))
                m.push(statement_a.PAY(1, 1, num, x, t + noon))
                num += 1
            for q, c in [p for p in asks if p[0] == d]:
                asks.remove((q, c))
                m.push(statement_a.CREDIT(m, 1, c, 2, 0, t + noon))
        m.push(statement_a.TICK((par['START_DAY'] + days) * DAY_NS))
        out.append(m)
        waiting += asks                                     # corrections that the range ends before
    return out, waiting, late


def world(n):
    seen, bad = collections.Counter(), []
    for seed in range(n):
        (m, right), waiting, late = worlds(seed, 0)
        if waiting or any(c + 1 < m.ledger(0).cycles_closed and m.statement(0, c).due_day + late[c][0] > m.statement(0, c + 1).closing_day for c in late):
            seen['left out: the range ends before the correction, or the payment came after the cut'] += 1
            continue
        got, want = m.judge(0), right.judge(0)
        seen['accounts'] += 1
        seen['fees charged in the wrong'] += sum(f > k for f, k in zip(got.fee, got.kept))
        seen['later fees taken along'] += sum(m.page(0, c).fees_back > got.fee[c + 1] for c in late if c < m.ledger(0).cycles_closed)
        if m.ledger(0).posted_balance != right.ledger(0).posted_balance or got.kept != want.fee:
            bad.append((seed, m.ledger(0).posted_balance, right.ledger(0).posted_balance, got.kept, want.fee))
    print(*(f'{k}: {v}' for k, v in seen.items()), sep='\n')
    print(len(bad), 'accounts end otherwise than without the mistake', bad[:5])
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
LEAST = "            least = min(MAX, b, max(2_500, (b // 100 if b > 0 else 0) + (stand[-1] if stand else 0) + i - gone)) if b > 0 else 0\n"
STAND = "            stand = [f if not 0 < self.g(self.page(a, k - 1), 16, 4) <= due else 0 for k, f in enumerate(holds) if k]\n"
AGAIN = "            again = [f for f in holds[-6:] if f]\n"
HOLD = "            hold = min(charged, least, self.p.late_fee_repeat if again else self.p.late_fee_first)\n"
HOLDS = "            holds.append(0 if self.g(q, 20, 4) or self.g(q, 32, 8, True) >= least else hold)\n"
WISH = "                    self.s(q, 8, 4, wish - self.story(a, (j, wish))[3])\n"
CUT = "                if wish and j + 1 < n and self.g(q, 24, 4) == 0:\n"
WAIT = "            if self.g(z, 32, 4) >= today:\n                continue\n"
BACK = "                    self.add(led, 0, 8, -above)\n"
WAIVE = "            if asked & 1 and charged and self.g(q, 16, 4) == 0:\n                x = self.story(a)[2][j + 1]\n"
GONE = "                self.add(led, 0, 8, -x)\n"
FEES = "            self.s(self.stmt(a, c), 42, 2, holds[c])\n"
WHOLE = "        self.s(z, 16, 8, balances[-1])\n"
MINIMUM = "        self.s(z, 44, 4, minimums[-1])\n"
COUNT = "        self.s(self.page(a, n - 1), 32, 8, self.g(led, 48, 8, True))\n"
TEST = "        super().due_test(a, d)\n        for h, b in keep.items():\n"
CLOSE = "                self.s(z, 44, 4, max(0, min(b, MAX, max(2_500, b // 100 + fee + i))))\n"
AFTER = "        self.settle_credits(a, d + 1)\n"
FIRST = "        if d == self.first:\n            self.settle_credits(a, d)\n"
INSIDE = "                self.add(self.auth(a), 8, 8, self.settle_credits(a, self.first))"
OWED = "        self.run_to(a, today - 1)\n"
SHOWN = "    shown = k >= 42 and pay >= least\n"
LOAD = "\n    # -- the figures of the pages\n"
ORDER = "        for j in range(n):\n            q, z = self.page(a, j), self.stmt(a, j)\n            asked, wish"

W = [  # what is misread, then pairs of text of statement_b.py and text put in its place
    ("a waiver may name interest", ("why == 1 and x == 0", "why == 1")),
    ("a third reason is taken", ("why == 1 and x == 0 or why == 2", "why == 1 and x == 0 or why in (2, 3)")),
    ("an amount of 0 is refused", ("why == 1 and x == 0 or why == 2 and 0 <= x", "why == 1 and x == 0 or why == 2 and 0 < x")),
    ("the account in the record is not compared with the place", ("        if acc not in range(1, self.p.a + 1) or h not in range(self.page(acc - 1, 0), self.page(acc, 0)):\n", "        if h not in range(self.page(0, 0), self.slots):\n")),
    ("the rest of the payload is not checked", (" or any(rec[69:])", "")),
    ("a second correction puts its interest in the place", ("            if had & why == 0:\n                self.s(h, 0, 1, had + why)\n", "            if had & why == 0 or why == 2:\n                self.s(h, 0, 1, had | why)\n")),
    ("a correction gives back the named fee only", (BACK, "                    own = (self.g(self.stmt(a, j + 1), 42, 2) if j + 1 < n else self.g(led, 58, 2)) * (self.g(q, 20, 4) == today)\n                    more = above - own - (self.g(q, 8, 4) if self.g(q, 24, 4) == today else 0)\n                    more = max(0, more)\n                    above -= more\n                    self.add(q, 12, 4, -more)\n" + BACK)),
    ("a later fee is judged by the printed minimum", (LEAST, "            least = self.g(z, 44, 4)\n")),
    ("a repeat stays one after its cause is gone", (AGAIN, "            again = [k for k in range(max(0, c - 5), c + 1) if self.g(self.stmt(a, k), 42, 2)]\n")),
    ("a waived fee does not make the next one a repeat", (AGAIN, "            again = [f for k, f in enumerate(holds) if f and k > c - 6 and not self.g(self.page(a, k - 1), 16, 4)]\n"), (FEES, "            self.s(self.stmt(a, c), 42, 2, holds[c] * (not c or not self.g(self.page(a, c - 1), 16, 4)))\n")),
    ("a corrected fee makes the next one a repeat", (AGAIN, "            again = [f for k, f in enumerate(holds) if k > c - 6 and (f or k and self.g(self.stmt(a, k), 42, 2) and self.g(self.page(a, k - 1), 20, 4))]\n"), (FEES, "            self.s(self.stmt(a, c), 42, 2, holds[c] or (self.g(self.stmt(a, c), 42, 2) if c and self.g(self.page(a, c - 1), 20, 4) else 0))\n")),
    ("the repeat amount looks at seven statements", (AGAIN, AGAIN.replace('-6', '-7'))),
    ("the fee that holds is not cut to what is required", (HOLD, HOLD.replace("least, ", ""))),
    ("a correction can charge more", (HOLD, HOLD.replace("charged, ", "").replace("hold = ", "hold = (charged > 0) * "), ), (HOLDS, HOLDS.replace("else hold", "else hold + (self.g(q, 0, 1) == 0 and charged and hold < charged and least > charged)"))),
    ("interest given back stays in the required minimum", (LEAST, LEAST.replace("i - gone", "i"))),
    ("a fee given back stays in the required minimum", (LEAST, LEAST.replace("(stand[-1] if stand else 0)", "self.g(z, 42, 2)"))),
    ("what is given back stays in the balance", (LEAST, "            b = self.g(z, 16, 8, True)\n" + LEAST)),
    ("a waiver lowers what an earlier test required", (STAND, STAND.replace(" <= due", ""))),
    ("a waived fee is still asked for", (STAND, "            stand = holds[1:]\n")),
    ("the due test asks for the printed minimum", (MINIMUM, "")),
    ("the late fee is capped by the printed minimum", (TEST, "        super().due_test(a, d)\n        if self.g(led, 56, 1):\n            more = min(int.from_bytes(keep[z][44:48], 'little'), self.p.late_fee_repeat if any(holds[-6:]) else self.p.late_fee_first) - self.g(led, 58, 2)\n            self.add(led, 58, 2, more)\n            self.add(led, 0, 8, more)\n        for h, b in keep.items():\n")),
    ("grace needs the printed balance", (WHOLE, "")),
    ("the live repeat looks at the fees as charged", (FEES, "            pass\n")),
    ("the payments of the whole cycle count at the test", ("            kind, months, cost, pay = estimate(", "            if c:\n                self.s(self.page(a, c - 1), 32, 8, self.g(z, 48, 8, True))\n            kind, months, cost, pay = estimate(")),
    ("the bound is taken for each place alone", (WISH, "                    rate = self.g(self.auth(a), 6, 2)\n                    self.s(q, 8, 4, min(wish, sum(self.g(self.stmt(a, c), 56, 8) * rate // YEAR for c in range(j + 1, n))))\n")),
    ("the bound subtracts all that was given back", (WISH, "                    rate = self.g(self.auth(a), 6, 2)\n                    had = sum(self.g(self.page(a, c), 8, 4) for c in range(n))\n                    self.s(q, 8, 4, max(0, min(wish, sum(self.g(self.stmt(a, c), 56, 8) * rate // YEAR for c in range(j + 1, n)) - had)))\n")),
    ("interest is given back without a bound", (WISH, "                    self.s(q, 8, 4, wish)\n")),
    ("more than the bound gives back nothing", (WISH, "                    self.s(q, 8, 4, wish * (not self.story(a, (j, wish))[3]))\n")),
    ("interest is decided before its statement is cut", (CUT, CUT.replace("j + 1 < n and ", ""))),
    ("interest is asked for again at every cut", (CUT, CUT.replace("self.g(q, 24, 4) == 0", "self.g(q, 8, 4) < wish"),), (WISH, "                    self.s(q, 8, 4, self.g(q, 8, 4) + wish - self.g(q, 8, 4) - self.story(a, (j, wish - self.g(q, 8, 4)))[3])\n")),
    ("a correction waits for a fee", ("            if asked & 2:\n", "            if asked & 2 and (self.g(self.stmt(a, j + 1), 42, 2) if j + 1 < n else self.g(led, 58, 2)):\n")),
    ("a correction does not wait for the due day", (WAIT, "            if self.g(z, 32, 4) >= today and not asked & 2:\n                continue\n")),
    ("a waiver without a fee is used up", (WAIVE, WAIVE.replace("asked & 1 and charged and", "asked & 1 and"))),
    ("a waiver gives back the fee as it was charged", (WAIVE, WAIVE.replace("self.story(a)[2][j + 1]", "charged"))),
    ("a correction after a waiver is not taken", ("            if asked & 2:\n", "            if asked & 2 and (self.g(q, 20, 4) or not self.g(q, 16, 4)):\n")),
    ("the waiver goes before the correction", ("            if asked & 2:\n", "            if asked & 1 and not self.g(q, 16, 4) and (j + 1 < n and self.g(self.stmt(a, j + 1), 42, 2) or j + 1 == n and self.g(led, 58, 2)):\n                x = self.story(a)[2][j + 1]\n                self.s(q, 2, 2, x)\n                self.s(q, 16, 4, today)\n                self.add(led, 0, 8, -x)\n                total += x\n            if asked & 2:\n")),
    ("the places are gone through from the last to the first", (ORDER, ORDER.replace("range(n)", "reversed(range(n))"))),
    ("what is given back counts from the next day", (OWED, "        self.run_to(a, today)\n")),
    ("a credit is a payment", (BACK, BACK + "                    self.add(led, 48, 8, above)\n"), (GONE, GONE + "                self.add(led, 48, 8, x)\n")),
    ("a credit is a purchase taken back", (BACK, BACK + "                    self.add(led, 16, 8, -above)\n"), (GONE, GONE + "                self.add(led, 16, 8, -x)\n")),
    ("the open-to-buy waits for the next closed day", (INSIDE, "                self.settle_credits(a, self.first)")),
    ("a waiting record is applied at the next TICK", (AFTER, "")),
    ("a record of the window is applied after its closed days", (FIRST, "")),
    ("the cut statement loses its fee", (GONE, GONE + "                if j + 1 < n:\n                    self.add(self.stmt(a, j + 1), 42, 2, -x)\n")),
    ("a correction takes the mark from the ledger", (BACK, BACK + "                    self.s(led, 56, 1, 0)\n")),
    ("a correction gives grace back", (BACK, BACK + "                    self.s(led, 57, 1, 0)\n")),
    ("a fee given back stays in the next printed minimum", (CLOSE, "")),
    ("the printed minimum loses every credit of its cycle", (CLOSE, "                begin = self.g(self.stmt(a, c - 1), 24, 4)\n                fee = self.g(z, 42, 2) - sum(self.g(self.page(a, j), f, n) for j in range(c) for f, n, day in ((2, 2, 16), (12, 4, 20)) if begin < self.g(self.page(a, j), day, 4))\n" + CLOSE)),
    ("the records are kept beside the table", (LOAD, "\n    def load(self, table, epoch):\n        super().load(table, epoch)\n        for h in range(self.pages, self.slots):\n            self.s(h, 0, 1, 0)\n        return self\n" + LOAD)),
    ("what counted at a test is kept beside the table", (LOAD, "\n    def load(self, table, epoch):\n        super().load(table, epoch)\n        for h in range(self.pages, self.slots):\n            self.s(h, 32, 8, 0)\n        return self\n" + LOAD)),
    ("the 1% is taken before the interest is added", ("        pay = max(2_500, i + s // 100)\n", "        pay = max(2_500, i + (s - i) // 100)\n")),
    ("half a cent of a month's interest is dropped", ("(2 * rest >= YEARLY)", "(2 * rest > YEARLY)")),
    ("a month's interest is truncated", ("    return whole + (2 * rest >= YEARLY)\n", "    return whole\n")),
    ("the first payment is the printed minimum", ("        pay = max(2_500, i + s // 100)\n", "        pay = max(2_500, i + s // 100) if paid else least\n")),
    ("the last payment is a full one", ("    return 1 if shown else 2, k, sum(paid), pay * shown\n", "    return 1 if shown else 2, k, sum(paid[:-1]) + max(2_500, paid[-1]), pay * shown\n")),
    ("the 36 months are left out from 36 months down", (SHOWN, SHOWN.replace("k >= 42", "k > 36"))),
    ("the 36 months are shown when their payment is below the minimum", (SHOWN, "    shown = k >= 42\n")),
    ("a 36-month payment equal to the minimum is left out", (SHOWN, SHOWN.replace("pay >= least", "pay > least"))),
    ("the 36-month payment is one that nearly repays", ("    while reach(pay) < b:\n", "    while reach(pay) < b - 36:\n")),
    ("a minimum below the interest is estimated all the same", ("            return 3, 0, 0, in_36(b, rate)\n", "            pass\n")),
    ("the estimate stops at 600 months", ("    while s > 0 and k <= 1_200:\n", "    while s > 0 and k <= 600:\n"), ("    if k > 1_200:\n", "    if k > 600:\n")),
    ("a balance that the minimum pays is estimated", ("    if b <= 0 or least == b:\n", "    if b <= 0:\n")),
    ("a time in years is rounded down", ("    years = months // 12 + (months % 12 >= 6)\n", "    years = months // 12\n")),
    ("a time is printed in years from 12 months on", ("if months < 24 else", "if months < 12 else")),
    ("a saving below 0 is shown", ("(self.g(q, 40, 8) - min(36 * self.g(q, 48, 8), self.g(q, 40, 8)))", "(self.g(q, 40, 8) - 36 * self.g(q, 48, 8))")),
    ("a credit stands on the page by the cut day", ("sorted(x for x in given if begin < x[0] <= closing)", "sorted(x for x in given if cut <= x[0] < at)")),
    ("a corrected statement counts as missed", ("                        tested and not self.g(q, 20, 4) and ", "                        tested and ")),
    ("a statement counts as missed when it was marked", ("tested and not self.g(q, 20, 4) and self.g(q, 32, 8, True) < minimums[c]", "bool(self.g(self.stmt(a, c + 1), 41, 1) & 1 if c + 1 < n else self.g(self.ledger(a), 56, 1))")),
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


def misreadings(n, part=0, of=1):
    cases = [c[1:] for c in pool(n)]
    right = [trace(new_a(d), recs) for d, recs in cases]
    whole = {}
    missed, silent = 0, []
    for what, *pairs in W[part::of]:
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
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):3} of the first {k + 1:3}  {what}  (invariants: {', '.join(sorted(found)) or 'silent'}; "
              f"examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                 # example, barrier, earlier barrier, with ingress, (slot, field): value,
    ('J12', '27 Mar', None, False, {('P', 1, 'fees_back'): 7_099, ('L', 'posted_balance'): 392_011, ('A', 'open_to_buy'): 99_607_988}, 'VM1'),
    ('J12', '27 Mar', None, False, {('P', 1, 'fees_back'): 3_000, ('L', 'posted_balance'): 396_110, ('A', 'open_to_buy'): 99_603_889}, 'VM1'),
    ('J12', '27 Mar', None, False, {('L', 'posted_balance'): 392_011}, 'INV-002'),
    ('J4', '6 Apr', None, False, {('P', 1, 'interest_back'): 3_237, ('P', 1, 'interest_asked'): 3_237, ('L', 'posted_balance'): -4_943, ('A', 'open_to_buy'): 100_004_942}, 'VM2'),
    ('J1', '6 Mar', None, False, {('P', 1, 'interest_back'): 2_441, ('L', 'posted_balance'): 50_001, ('A', 'open_to_buy'): 99_949_998}, None),
    ('J1', '6 Mar', None, True, {('P', 1, 'interest_back'): 2_441, ('L', 'posted_balance'): 50_001, ('A', 'open_to_buy'): 99_949_998}, 'VM7'),
    ('J1', '6 Mar', None, False, {('P', 1, 'asked'): 0, ('P', 1, 'interest_asked'): 0}, 'VM3'),
    ('J1', '6 Mar', None, False, {('P', 1, 'corrected_day'): 21_237}, 'VM3'),
    ('J1', '5 Mar', None, False, {('P', 1, 'asked'): 2}, 'VM4'),
    ('J28', '27 Feb', None, False, {('P', 1, 'waived_day'): 21_239}, 'VM5'),
    ('J12', '2 Apr', None, False, {('S', 3, 'minimum_due'): 8_020}, 'INV-030'),
    ('J12', '25 Mar', None, False, {('P', 2, 'counted'): 3_989}, 'VM7+'),
    ('J12', '25 Mar', None, False, {('P', 2, 'counted'): 3_991}, 'VM6'),
    ('J1', '25 Mar', None, False, {('L', 'past_due'): 1}, 'INV-031'),
    ('J17', '2 May', None, False, {('P', 3, 'months'): 100}, 'VM8'),
    ('J17', '2 May', None, False, {('P', 3, 'notice'): 2}, 'VM8'),
    ('J12', '28 Mar', '27 Mar', False, {('P', 1, 'corrected_day'): 21_270}, 'VM9'),
    ('J12', '28 Mar', None, False, {('P', 1, 'corrected_day'): 21_270}, None),
    ('J12', '27 Mar', None, False, {('P', 3, 'counted'): 1}, 'VM10'),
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
        quiet = want == 'VM7+'                              # one cent less at a missed test: the table is right in itself
        ok &= not right and (not got and 'VM7' in {v.split()[0] for v in inv.check(m, old, h)} if quiet else (want in got) if want else not got)
        print(name, day, {' '.join(map(str, k)): v for k, v in edits.items()}, 'with' if ingress else 'without', 'ingress; right:', right or 'silent', 'planted:',
              *(got or ['silent']), '(VM7 with the ingress)' if quiet else '')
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
        if line and int(sec[1:].split(':')[0]) in (1, 5, 8, 12, 13, 17, 19, 20, 21, 25, 29, 31, 33, 35, 36, 38, 39, 40, 41, 42, 46, 47, 48, 51):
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
            rows.append((-sum(min(1, c[k]) for k in ('corrections that take a later fee with them', 'fees that hold in part after a correction', 'interest cut by the bound',
                                                    'both on one statement', 'payments equal to the reduced requirement')), len(rows), name, d, recs))
    rows.sort(key=lambda r: r[:2])
    for _, _, name, d, recs in rows[:n - len(out)]:
        add(name, d, recs)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. R 22 is R_STATEMENT. Synthetic data.")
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
