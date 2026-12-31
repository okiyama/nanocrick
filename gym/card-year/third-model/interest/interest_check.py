"""Compares interest_a and interest_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 interest_check.py compare [N [FIRST]]  N mixed and N // 4 regular streams: the addressed slot after every data record, the
                                 table after every control record, the outputs at the end and the statements as text; the
                                 invariants at every CHECKPOINT; a restart after every barrier, and after 6 of them alone, from
                                 the bytes of the table; version 7 beside version 8 where every rate is 0 (INTEREST-003)
python3 interest_check.py misreadings [N [K M]]  wrong readings planted in interest_b.py (with K and M every M-th from the K-th on): in how
                                 many of N streams each shows, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 interest_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/interest-examples.md
python3 interest_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 interest_check.py planted   wrong values in the table of an example; one invariant has to name them, and no other
python3 interest_check.py conditions  leaves out one condition of the invariants at a time: a row of `planted` has to notice it
python3 interest_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import itertools
import json
import os
import random
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import interest_a
import interest_b
import interest_examples as ex
import interest_invariants as inv
import interest_streams
from interest_a import seal, u
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_check as five                                  # the comparison tools of versions 4 and 5

life = five.life
new_a = lambda d, mod=interest_a: mod.Model(**d)
new_b = lambda d, mod=interest_b: mod.Card(mod.Params(**{life.NAMES[k]: v for k, v in d.items()}))
table = five.table


def judged(d, recs, onto=None):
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
                t, keep = table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
                    m.slot(k).b[:] = t[64 * k:64 * k + 64]
                m.egress = other.egress
            bad.update(v.split()[0] for v in inv.check(m, old[-3:], h))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *interest_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *interest_streams.regular(seed)


def texts(a, b):
    """The statements of both models as text."""
    return [[interest_a.shown(a, z, c) for c in range(min(a.C, a.ledger(z).cycles_closed))] for z in range(a.A)], [b.texts(z) for z in range(a.A)]


def differs(a, b, recs):
    at = life.differ(a, b, recs)
    if at is None and a.R >= 8:
        x, y = texts(a, b)
        return None if x == y else 'text'
    return at


def lives(make, d, recs, stops):
    """The run in lives that end after the CHECKPOINTs at the indices `stops`, each from the bytes of the last table."""
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def without_rates(recs):
    out = []
    for r in recs:
        if r[22] == 1 and u(r, 20, 2) == 1 and u(r, 66, 2) <= 10_000 and any(r[66:68]):
            r = bytearray(r)
            r[66:68] = b'\0\0'
            r = seal(r)
        out.append(r)
    return out


def like_seven(t, g):
    """The table t of a version 8 run without the bytes that version 8 claims."""
    t = bytearray(t)
    for a in range(g.A):
        h = 1 + g.A + a
        t[64 * h + 40:64 * h + 48], t[64 * h + 57] = bytes(8), 0
        for c in range(g.C):
            h = g.S0 + a * g.C + c
            t[64 * h + 56:64 * h + 64] = bytes(8)
            t[64 * h + 41] &= ~2
    return bytes(t)


def census(m, seen):
    """What happened to the grace of an account, from its statements."""
    for a in range(m.A):
        st = [m.statement(a, c) for c in range(min(m.C, m.ledger(a).cycles_closed))]
        lost = [t.flags >> 1 for t in st]
        rate = m.auth(a).rate
        seen['statements'] += len(st)
        for c, t in enumerate(st):
            seen['statements with interest'] += interest_a.interest(t.interest_sum, rate) > 0
            seen['statements on which grace is lost'] += lost[c] and not (c and lost[c - 1])
            seen['statements that regain grace'] += bool(c) and lost[c - 1] and not lost[c]
            seen['free after a regained one'] += c > 1 and lost[c - 2] and not lost[c - 1] and not lost[c]
            seen['statements whose interest decides the minimum'] += t.minimum_due > 2_500 and interest_a.interest(t.interest_sum, rate) > 0 and t.minimum_due < t.new_balance
            seen['late fees above the minimum without interest'] += bool(c) and t.late_fee > interest_a.minimum8(st[c - 1].new_balance, st[c - 1].late_fee, 0) > 0
            seen['statements cut in the year after their closing day'] += interest_a.date(t.closing_day).year < interest_a.date(t.cut_day).year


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
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] == 8:
            census(a, seen)
            if name[0] == 'r':                              # a regular stream leaves no dead letter and no flag on an approval
                bad += [(name, 'dead letters')] * bool(a.dlq) + [(name, 'flags', h) for h in range(a.P0, a.slot_count) if a.slot(h).flags]
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in rng.sample(at, min(len(at), 6)):
                    seen['restarts alone'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                seen['restarts in a row'] += len(at)
                if lives(make, d, recs, at) != whole:
                    bad.append((name, 'restart after every barrier'))
            if total % 5 == 0:
                seen['pairs of version 7 and version 8'] += 1
                plain = without_rates(recs)
                for make in (new_a, new_b):
                    old, new = make({**d, 'R': 7}), make(d)
                    for i, r in enumerate(plain):
                        old.push(r), new.push(r)
                        if r[22] == 0xFF or i == len(plain) - 1:
                            if (table(old), old.egress, old.dlq) != (like_seven(table(new), a), new.egress, new.dlq):
                                bad.append((name, 'INTEREST-003', i))
                                break
        if total % 100 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- the worked examples: interest_examples.py ------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('interest_a', new_a), ('interest_b', new_b)):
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
OWED = "        owed = self.g(led, 0, 8, True) if self.g(led, 57, 1) else self.g(led, 16, 8, True)\n"
DAYS = "        before, after = max(0, owed - self.fresh.get(led, 0)), max(0, owed)\n"
ENDS = "        ends_here = self.S == (d + 1) * DAY_NS\n"
FRESH = "        self.fresh[led] = self.fresh.get(led, 0) + d\n"
BACK = "                self.add(led, 40, 8, unpaid * (d + 1 - self.g(z, 28, 4)))\n"
EVEN = "            if marks % 2 == 0:\n"
FAIL = "        if unpaid > 0:\n"
MARK = "            self.s(led, 57, 1, marks | 2)\n"
RUN = "        self.run_to(a, d)\n        super().due_test(a, d)\n"
CHARGED = "        q = self.g(led, 40, 8, True) * (marks > 0)\n"
DIVIDE = "        i = years * rate + rest * rate // YEAR\n"
COSTS = "        self.add(led, 0, 8, i)\n"
LEAST = "max(least, i + self.g(z, 42, 2) + b // 100)"
NEXT = "        self.s(led, 57, 1, marks // 2)\n"
DROP = "        self.s(led, 40, 8, 0)\n"
FLAG = "        self.add(z, 41, 1, marks // 2 * 2)\n"
RATE = "        elif not was:\n            self.s(h, 6, 2, rate)\n"
END = "            for a in range(self.p.a):\n                self.run_to(a, S // DAY_NS - 1)\n"
OPEN = "        if n < 1 or not self.g(self.auth(a), 0, 1):\n"
METHOD = "\n    def run_to(self, a, d):\n"


def method(body):
    """A method of version 7's model put over by a planted one."""
    return METHOD, '\n' + body + METHOD


W = [  # what is misread, then pairs of text of interest_b.py and text put in its place
    ("a rate above 100% is accepted", ("        if rate <= 10_000:\n", "        if True:\n")),
    ("a rate of 100% is refused", ("        if rate <= 10_000:\n", "        if rate < 10_000:\n")),
    ("byte 65 of an opening is not checked", ("            twin[66:68] = b'\\0\\0'\n", "            twin[65:68] = b'\\0\\0\\0'\n")),
    ("a repeated opening changes the rate", (RATE, "        else:\n            self.s(h, 6, 2, rate)\n")),
    ("purchases are owed on every day their step closes", (FRESH, "")),
    ("purchases are never owed on the last closed day", (ENDS, "        ends_here = False\n")),
    ("purchases are always owed on the last closed day", (ENDS, "        ends_here = d == self.S // DAY_NS - 1\n")),
    ("of a second part the whole posted amount is left out", method(
        "    def settle(self, a, h, now, closes_day):\n        self.had = self.g(h, 56, 4)\n        super().settle(a, h, now, closes_day)\n"), (FRESH, "        self.fresh[led] = self.fresh.get(led, 0) + d + self.had\n")),
    ("only an approval's first posting is left out of the closed days", method(
        "    def settle(self, a, h, now, closes_day):\n        self.had = self.g(h, 56, 4)\n        super().settle(a, h, now, closes_day)\n"), (FRESH, "        self.fresh[led] = self.fresh.get(led, 0) + d * (not self.had)\n")),
    ("a second part is owed from the day of the first", method(
        "    def settle(self, a, h, now, closes_day):\n        self.had = self.g(h, 56, 4), self.g(h, 60, 4)\n        super().settle(a, h, now, closes_day)\n"),
     (FRESH, FRESH + "        if self.had[0]:\n            self.add(led, 40, 8, d * max(0, self.S // DAY_NS - self.p.start_day - self.had[1] // 86_400))\n")),
    ("a part of an expired approval costs nothing", method(
        "    def settle(self, a, h, now, closes_day):\n        self.gone = self.g(h, 48, 1) == 4\n        super().settle(a, h, now, closes_day)\n"),
     (FRESH, FRESH + "        if self.gone:\n            self.idle = {**getattr(self, 'idle', {}), led: getattr(self, 'idle', {}).get(led, 0) + d}\n"), (OWED, OWED + "        owed -= getattr(self, 'idle', {}).get(led, 0)\n")),
    ("a reversal pays back what is posted", method(
        "    def settle(self, a, h, now, closes_day):\n        was = self.g(h, 48, 1)\n        super().settle(a, h, now, closes_day)\n        over = self.g(h, 56, 4) + self.g(h, 28, 4) - self.g(h, 4, 4)\n"
        "        if was == 1 and self.g(h, 48, 1) != 1 and over > 0 and self.g(h, 28, 4):\n            self.add(self.ledger(a), 0, 8, -over)\n")),
    ("a hold bears interest", (OWED, OWED + "        owed += self.g(led, 8, 8, True)\n")),
    ("a day in credit lowers the sum", (DAYS, "        before, after = owed - self.fresh.get(led, 0), owed\n")),
    ("a free cycle adds the whole balance", (OWED, "        owed = self.g(led, 0, 8, True)\n")),
    ("a charged cycle adds its purchases only", (OWED, "        owed = self.g(led, 16, 8, True)\n")),
    ("in a free cycle payments lower the day's purchases", (OWED, OWED.rstrip('\n') + " - self.g(led, 48, 8, True)\n")),
    ("an account that is not open adds its purchases", (OPEN, "        if n < 1:\n")),
    ("the due day is added after its tests", (RUN, "        self.run_to(a, d - 1)\n        super().due_test(a, d)\n")),
    ("a late fee bears interest from the due day", (RUN, "        self.run_to(a, d - 1)\n        super().due_test(a, d)\n        self.run_to(a, d)\n")),
    ("a late fee bears no interest", (OWED, OWED + "        owed -= self.g(led, 58, 2) * (self.g(led, 57, 1) > 0)\n")),
    ("interest that is not paid bears no interest", (OWED, OWED + "        v = self.g(led, 24, 2)\n        if v and self.g(led, 57, 1):\n            z = self.stmt(a, v - 1)\n            owed -= self.g(z, 56, 8, True) * self.g(self.auth(a), 6, 2) // YEAR\n")),
    ("the unpaid part counts from the closing day", (BACK, BACK.replace("d + 1 - self.g(z, 28, 4)", "d + 1 - self.g(z, 24, 4)"))),
    ("the unpaid part counts to the day before the due day", (BACK, BACK.replace("d + 1 -", "d -"))),
    ("the whole statement is charged when a part is unpaid", (BACK, BACK.replace("unpaid *", "self.g(z, 16, 8, True) *"))),
    ("nothing is charged for the days before grace ended", (BACK, "                pass\n")),
    ("the unpaid part is added in a charged cycle too", (EVEN, "            if True:\n")),
    ("a balance paid to the cent loses grace", (FAIL, "        if unpaid >= 0:\n")),
    ("an unpaid late fee does not cost grace", (FAIL, "        if unpaid > self.g(z, 42, 2):\n")),
    ("the minimum in time keeps grace", (FAIL, "        if self.g(z, 44, 4) > self.g(led, 48, 8, True):\n")),
    ("grace lasts to the end of the cycle in which it is lost", (EVEN, "            if False:\n"), (OWED, OWED.replace("if self.g(led, 57, 1) else", "if self.g(led, 57, 1) & 1 else"))),
    ("a payment after the due day gives grace back", method(
        "    def payments(self):\n        for a in range(self.p.a):\n            led = self.ledger(a)\n            v = self.g(led, 24, 2)\n"
        "            if v and self.g(led, 57, 1) & 2 and self.g(led, 48, 8, True) >= self.g(self.stmt(a, v - 1), 16, 8, True):\n"
        "                self.s(led, 57, 1, self.g(led, 57, 1) & 1)\n"), (END, "            self.payments()\n" + END)),
    ("grace comes back with the statement that is paid", (NEXT, "        self.s(led, 57, 1, 0)\n")),
    ("grace never comes back", (NEXT, "        self.s(led, 57, 1, int(marks > 0))\n")),
    ("the interest of a free cycle is charged", (CHARGED, "        q = self.g(led, 40, 8, True)\n")),
    ("the sum of a free cycle is carried on", (DROP, "        self.s(led, 40, 8, 0 if marks else self.g(led, 40, 8, True))\n")),
    ("interest is rounded to the nearest cent", (DIVIDE, "        i = years * rate + (rest * rate + YEAR // 2) // YEAR\n")),
    ("a part of a cent is rounded up", (DIVIDE, "        i = years * rate + -(-rest * rate // YEAR)\n")),
    ("the average is formed first and truncated", (DIVIDE, "        n = d + 1 - max(self.p.start_day, self.g(self.stmt(a, c - 1), 24, 4) + 1 if c else 0)\n        i = q // n * n * rate // YEAR\n")),
    ("the daily rate is truncated first", (DIVIDE, "        i = q * (rate * 10**6 // YEAR) // 10**6\n")),
    ("a leap year has 366 days", (DIVIDE, "        y = datetime.date.fromordinal(d + 719_163).year\n        i = q * rate // (3_660_000 if y % 4 == 0 else YEAR)\n")),
    ("a year has 360 days", (DIVIDE, "        i = q * rate // 3_600_000\n")),
    ("the statement shows the balance before interest", (COSTS, ""), (NEXT, NEXT + "        self.add(led, 0, 8, i)\n")),
    ("interest is a purchase of the cycle", (COSTS, COSTS + "        self.add(led, 16, 8, i)\n")),
    ("the minimum leaves the interest out", (LEAST, "max(least, self.g(z, 42, 2) + b // 100)")),
    ("the interest comes on top of the 2,500", (LEAST, "max(least + i, i + self.g(z, 42, 2) + b // 100)")),
    ("the flag shows how the cycle began", (FLAG, "        self.add(z, 41, 1, marks % 2 * 2)\n")),
    ("the flag shows that interest was charged", (FLAG, "        self.add(z, 41, 1, 2 * (marks > 0))\n")),
    ("a rate of 0 keeps no sum and no mark", (OPEN, "        if n < 1 or not self.g(self.auth(a), 0, 1) or not self.g(self.auth(a), 6, 2):\n"), (FAIL, "        if unpaid > 0 and self.g(self.auth(a), 6, 2):\n")),
    ("the sum is kept beside the table", method(
        "    def load(self, table, epoch):\n        super().load(table, epoch)\n        for a in range(self.p.a):\n            self.s(self.ledger(a), 40, 8, 0)\n        return self\n")),
    ("the marks of grace are kept beside the table", method(
        "    def load(self, table, epoch):\n        super().load(table, epoch)\n        for a in range(self.p.a):\n            self.s(self.ledger(a), 57, 1, 0)\n        return self\n")),
    ("the year to date goes by the cut day", ("datetime.timedelta(self.g(z, o, 4)) for o in (24, 32))", "datetime.timedelta(self.g(z, o, 4)) for o in (28, 32))")),
    ("the year to date is divided once", ("            total += i\n", "            whole = q if total == 0 else whole + q\n            total = whole * rate // YEAR\n")),
    ("the year to date never starts again", ("            if closing.year != year:\n", "            if year is None:\n")),
    ("the date to avoid interest is on every statement", ("                said = 'none' if self.g(z, 41, 1) & 2 else due.isoformat()\n", "                said = due.isoformat()\n")),
    ("a statement at a rate of 0 shows a date", ("            if rate and self.g(z, 16, 8, True) > 0:\n", "            if self.g(z, 16, 8, True) > 0:\n")),
]


def plant(pairs):
    src = open(interest_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted8')
    mod.__file__ = interest_b.__file__
    sys.modules['planted8'] = mod
    exec(compile(src, 'planted8', 'exec'), mod.__dict__)
    return mod


def misreadings(n, part=0, of=1):
    cases = [c[1:] for c in pool(n)]
    missed, silent = 0, []
    for what, *pairs in W[part::of]:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = []
        for d, recs in cases:
            if differs(new_a(d), make(d), recs) is not None:
                hit.append((d, recs))
            elif 'beside the table' in what and d['R'] == 8:    # shows only after a restart
                at = five.d_ok(recs)
                if lives(make, d, recs, at) != lives(new_b, d, recs, at):
                    hit.append((d, recs))
        tried = len(cases)
        if not hit:                                         # a rare one: further streams, up to the first that shows it
            for _, d, recs in itertools.islice(pool(8 * n), n, None):
                tried += 1
                if differs(new_a(d), make(d), recs) is not None:
                    hit.append((d, recs))
                    break
        found = collections.Counter(v for c in hit[:20] for v in judged(*c, onto=make))
        ex.RUNS.clear()
        shown = []
        for s in ex.sections():
            if ex.example(s, make)[1]:
                shown.append(s.split(':')[0])
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {tried}  {what}  (invariants, first {min(20, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                 # the table of planted interest of the proof leaf (proof-design.md 18.4):
    ('E1', '26 Jan', None, True, {(3, 'interest_sum'): 720_001}, 'VI5'),    # example, barrier, earlier barrier, with ingress,
    ('E1', '26 Jan', None, False, {(3, 'interest_sum'): 720_001}, None),    # (slot, field): value, the one line that names it
    ('E48', '2 Feb', None, True, {(6, 'interest_sum'): 926_000, (6, 'new_balance'): 29_926, (3, 'posted_balance'): 29_926,
                                  (1, 'open_to_buy'): 970_074}, 'VI5'),
    ('E48', '2 Feb', None, False, {(6, 'interest_sum'): 926_000, (6, 'new_balance'): 29_926, (3, 'posted_balance'): 29_926,
                                   (1, 'open_to_buy'): 970_074}, None),
    ('E1', '26 Jan', None, False, {(3, 'interest_sum'): -1}, 'VI1'),
    ('E2', '2 Feb', None, False, {(6, 'interest_sum'): 1}, 'VI1'),
    ('E5', '26 Jan', None, False, {(3, 'grace'): 0}, 'VI2'),
    ('E5', '3 Feb', None, False, {(3, 'grace'): 0}, 'VI2'),
    ('E2', '26 Jan', None, False, {(3, 'grace'): 2}, None),                 # a mark too many, once the due step is past
    ('E2', '25 Jan', None, False, {(3, 'grace'): 2}, 'VI2'),
    ('E3', '26 Jan', None, False, {(3, 'grace'): 0}, 'VI3'),
    ('E1', '26 Jan', None, False, {(2, 'rate'): 1}, 'VI4'),
    ('E1', '26 Jan', None, False, {(1, 'rate'): 10_001}, 'VI4'),
    ('E53', '27 Jan', '26 Jan', False, {(3, 'grace'): 0}, 'VI6'),
    ('E53', '27 Jan', None, False, {(3, 'grace'): 0}, None),
    ('E24', '3 Feb', None, False, {(6, 'minimum_due'): 3_783}, 'INV-030'),
    ('E1', '26 Jan', None, False, {(3, 'grace'): 6}, 'VI2'),                # one row for each condition that no row above decides alone
    ('E1', '3 Feb', None, False, {(5, 'flags'): 4}, 'VI2'),
    ('E1', '1 Jan', None, False, {(3, 'grace'): 2}, 'VI2'),
    ('E1', '3 Feb', None, False, {(5, 'flags'): 2}, 'VI2'),
    ('E2', '20 Jan', None, False, {(3, 'grace'): 2}, 'VI2'),
    ('E9', '26 Jan', None, False, {(3, 'grace'): 2}, 'VI2'),
    ('E32', '3 Feb', None, False, {(6, 'flags'): 2, (3, 'grace'): 1}, 'VI2'),
    ('E9', '3 Feb', None, False, {(6, 'flags'): 2, (3, 'grace'): 1}, 'VI2'),
    ('E5', '3 Feb', None, False, {(6, 'flags'): 0, (6, 'interest_sum'): 0, (6, 'new_balance'): 20_000, (3, 'posted_balance'): 20_000,
                                  (3, 'grace'): 0, (1, 'open_to_buy'): 980_000}, 'VI2'),
    ('E2', '3 Feb', None, False, {(6, 'flags'): 1}, 'VI3'),
    ('E48', '2 Feb', None, False, {(6, 'interest_sum'): -1, (6, 'new_balance'): 29_000, (3, 'posted_balance'): 29_000,
                                   (1, 'open_to_buy'): 971_000}, 'VI1')]
CONDITIONS = [                                              # each condition of VI1 to VI6 and V19 in interest_invariants.py, and the text without it
    ("need(led.interest_sum >= 0, 'VI1', a)", ""),
    ("need(led.grace < 4 and", "need("),
    ("and (k or not led.grace) and", "and"),
    ("and (not k or (led.grace & 1) == st[-1].flags >> 1)", ""),
    ("need(not led.past_due or led.grace & 2, 'VI3', a)", ""),
    ("need(s.rate <= 10_000 and (s.status or not s.rate)", "need((s.status or not s.rate)"),
    ("need(s.rate <= 10_000 and (s.status or not s.rate)", "need(s.rate <= 10_000"),
    ("need(not led.grace & 2 or over and z.new_balance > 0", "need(not led.grace & 2 or z.new_balance > 0"),
    ("need(not led.grace & 2 or over and z.new_balance > 0", "need(not led.grace & 2 or over"),
    ("need(led.grace & 2 or not (over and less), 'VI2', a)", ""),
    ("need(bool(led.grace & 2) == less, 'VI2', a)", "pass"),
    ("need(t.interest_sum >= 0 and not (free and t.interest_sum)", "need(not (free and t.interest_sum)"),
    ("need(t.interest_sum >= 0 and not (free and t.interest_sum)", "need(t.interest_sum >= 0"),
    ("need(t.flags < 4 and (c or not t.flags & 2)", "need((c or not t.flags & 2)"),
    ("need(t.flags < 4 and (c or not t.flags & 2)", "need(t.flags < 4"),
    ("need(not t.flags & 1 or t.flags & 2, 'VI3', (a, c))", ""),
    ("need(t.minimum_due == minimum8(t.new_balance, t.late_fee, i[c]), 'INV-030', (a, c))", ""),
    ("need(not t.flags & 2 or over and z.new_balance > 0", "need(not t.flags & 2 or z.new_balance > 0"),
    ("need(not t.flags & 2 or over and z.new_balance > 0", "need(not t.flags & 2 or over"),
    ("need(t.flags & 2 or not (over and t.payments < z.new_balance), 'VI2', (a, c))", ""),
    ("need(led.interest_sum == want[-1], 'VI5', a)", ""),
    ("need(t.interest_sum == want[c], 'VI5', (a, c))", "pass"),
    ("need(closed != led.cycles_closed or not grace & 2 or led.grace & 2, 'VI6', a)", "pass")]


def conditions():
    """Leaves out one condition of the invariants at a time: a row of the table of planted images has to notice each."""
    global inv
    whole, src, missed = inv, open(inv.__file__, encoding='utf-8').read(), []
    for old, put in CONDITIONS:
        assert src.count(old) == 1, old
        inv = type(sys)('weaker')
        inv.__file__ = whole.__file__
        exec(compile(src.replace(old, put), 'weaker', 'exec'), inv.__dict__)
        seen = [f'{row[0]}, {row[1]}' for row, wrong in zip(PLANTED, planted(False)) if wrong]
        missed += [] if seen else [old]
        print(f'{old}  ->  {put or "nothing"}:', '; '.join(seen) or 'NOT NOTICED', flush=True)
    inv = whole
    print(len(CONDITIONS), 'conditions left out one at a time;', len(missed), 'not noticed')
    return not missed


def planted(tell=True):
    out = []
    for name, day, before, ingress, edits, want in PLANTED:
        d, recs, _ = ex.records(re.search(r'^Run: (.*)$', ex.named(name[1:]), re.M)[1])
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
        for (slot, f), v in edits.items():
            setattr(m.slot(slot), f, v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        out.append(bool(right) or got != [want] * bool(want))
        if tell:
            print(name, day, edits, 'with' if ingress else 'without', 'ingress; right:', right or 'silent', 'planted:', *(got or ['silent']))
    return not any(out) if tell else out


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out, seen = [], collections.Counter()

    def add(name, d, recs):
        runs = [ex.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0][1:] == runs[1][1:], name
        m = new_a(d)
        m.load(runs[0][1], 0)
        if d['R'] == 8:
            census(m, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        line = re.search(r'^Run: (.*)$', sec, re.M)
        k = int(sec[1:].split(':')[0])
        if line and k in (1, 3, 10, 22, 24, 25, 28, 37, 38, 50, 55, 56, 57, 58, 62, 64, 67):
            d, recs, _ = ex.records(line[1])
            keep = [i for i, r in enumerate(recs) if r[22] != 0xFC or u(r, 8, 8) % interest_a.DAY_NS == 0]
            add(f'E{k}, TICKs at 00:00 only', d, [recs[i] for i in keep] if k not in (28, 37, 50, 58) else recs)
    rows = []
    for name, d, recs in pool(20 * n):                      # the streams that lose and regain grace often, then the others in turn
        m = new_a(d)
        if len(recs) > 700:
            continue
        for r in recs:
            m.push(r)
        c = collections.Counter()
        if d['R'] == 8:
            census(m, c)
        rows.append((-min(3, c['statements that regain grace']), len(rows), name, d, recs))
    rows.sort(key=lambda r: r[:2])
    for _, _, name, d, recs in rows[:n - len(out)]:
        add(name, d, recs)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data. The models that wrote this have nothing of stand-in: every issuer answers in time, and "
            "AUTH.network_next, which a table of version 8 counts up, stays 0 here, also in table_sha256.")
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
    ok = {'compare': lambda: compare(*(arg or [400])), 'misreadings': lambda: misreadings(*(arg or [120])), 'examples': examples,
          'raised': raised, 'planted': lambda: planted(), 'conditions': conditions, 'write': lambda: write(*(arg or [110])), 'vectors': lambda: vectors()}[cmd]()
    sys.exit(not ok)
