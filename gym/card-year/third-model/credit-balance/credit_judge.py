"""The part of credit_check.py that works on the examples, the misreadings, the planted images, the cash and the vectors."""
import collections
import json
import os
import random
import re
import credit_a as A
import credit_b
import credit_examples as ex
import credit_invariants as inv
import credit_streams
from credit_a import DAY_NS, u
from credit_check import HERE, five, judged, life, lives, new_a, new_b, table

name_of = lambda sec: sec.split(':')[0]


def examples():
    ok = True
    for name, make in (('credit_a', new_a), ('credit_b', new_b)):
        res = [(name_of(s), *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:6])
        total = sum(c for _, c, _ in res)
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', total, flush=True)
        ok &= total == ex.VALUES
    for sec in ex.sections():
        got = ex.records(sec)
        if got:
            bad = judged(got[0], [e[0] for e in got[1]])
            if bad:
                ok = False
                print(name_of(sec), 'violates', bad)
    return ok


def raised():
    n, silent = 0, []
    for sec in ex.sections():
        for i, j in ex.results(sec):
            n += 1
            if not ex.example(sec[:i] + str(ex.num(sec[i:j]) + 1).replace('-', '−') + sec[j:], new_a)[1]:
                silent.append((name_of(sec), sec[max(0, i - 40):j]))
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


REPEATS = 'CB30', 'CB34', 'CB42', 'CB54'                  # examples of a record that comes while another waits, or again


def dropped():
    """A row of records that is missing changes a value; a row of results that is missing changes the number of values."""
    n, silent, idle = 0, [], []
    for sec in ex.sections():
        if not ex.records(sec):
            continue
        whole = ex.example(sec, new_a)[0]
        lines = sec.split('\n')
        for k, line in enumerate(lines):
            if not re.match(r'\| (\d|end of the run)', line):
                continue
            n += 1
            count, err = ex.example('\n'.join(lines[:k] + lines[k + 1:]), new_a)
            if count == whole and not err:
                silent.append((name_of(sec), line[:60]))
            elif re.match(r'\| \d+ \w+ \d\d:\d\d \| [`p]', line) and not err:
                (idle if name_of(sec) in REPEATS else silent).append((name_of(sec), 'changes no value:', line[:70]))
    print(n, 'rows left out;', len(silent), 'not noticed;', len(idle), 'repeats that change nothing, as their examples say')
    if len(idle) != 5:
        silent.append(idle)
    print(*silent, sep='\n')
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
TODAY = "            self.s(q, 52, 4, today)\n"
TOP = "min(0, self.g(self.auth(a), 24, 4) - self.g(led, 8, 8))"
DUE = "d - self.g(q, 52, 4) >= self.p.payout_days"
RUN = "            if run + 1 >= k:\n                self.lift(a, d, self.first_aged + c // k, True)\n"
AGED = RUN + "        super().cycle_close(a, d, cut)\n"
SET = "        self.s(led, 0, 8, top)\n"
FINE = "x == whole and self.g(h, 1, 1) in (1, 2, 3) and today - self.g(h, 52, 4) < 2"
FLOOR = " and floor <= self.g(self.auth(a), 24, 4)"
TAKE = "                    self.add(led, 0, 8, x)\n"
STATE = "                    self.s(h, 48, 1, 2)\n"
NO = "                    self.s(h, 49, 1, self.g(h, 49, 1) | 8)\n                    self.s(h, 0, 1, self.g(h, 0, 1) - 2)\n"
SINCE = "            if self.g(r, 48, 1) == 1:\n                self.s(r, 49, 1, self.g(r, 49, 1) | 16)\n"
LIFT = "self.lift(a, d, 1 + (d - self.p.start_day) // (self.p.payout_days + 1), False)"
END = "            self.t[64 * q:64 * q + 64] = bytes(56) + struct.pack(\"<I\", ended + 1) + bytes(4)\n"
TEST = "        super().due_test(a, d)\n        if self.R < 14:\n"
SAME = "self.g(o, 48, 1) == 1 and self.g(o, 4, 4) == app"
STAMP = "self.p.start_day - 1 + self.g(%s, %d, 4) // 86_400"
LOAD = "    def place(self, a, i):\n"
AGAIN = """    def load(self, t, epoch):
        super().load(t, epoch)
        for a in range(self.p.a if self.R >= 14 else 0):
            %s

"""
W = [  # what is misread, then pairs of text of credit_b.py and text put in its place
    ("the day received is that of the stamp", (TODAY, "            self.s(q, 52, 4, " + STAMP % ('q', 4) + ")\n")),
    ("the pay day is one day too early", (DUE, "d - self.g(q, 52, 4) >= self.p.payout_days - 1")),
    ("the pay day is one day too late", (DUE, "d - self.g(q, 52, 4) > self.p.payout_days")),
    ("a request is paid on its pay day alone, never on a later one", (DUE, "d - self.g(q, 52, 4) == self.p.payout_days")),
    ("the amount is the credit of the day of the request", (TODAY, TODAY + "            self.memo = {**getattr(self, 'memo', {}), a: -self.g(led, 0, 8, True)}\n"), ("top = self.g(led, 0, 8, True), " + TOP, "top = self.g(led, 0, 8, True), " + TOP + "\n        if not whole:\n            top = min(top, b + max(0, self.memo.get(a, 0)))")),
    ("open purchases keep nothing back", (TOP, "0")),
    ("every open purchase keeps its amount back", (TOP, "min(0, -self.g(led, 8, 8))")),
    ("a request is paid in full or not at all", (LIFT, LIFT.replace("False", "True"))),
    ("a payout below 100 cents is not made", ("        if top <= b or", "        if top - b < 100 or")),
    ("a request waits until there is something to pay", (DUE, DUE + " and self.g(self.ledger(a), 0, 8, True) < 0")),
    ("an account that is not open is paid", ("            if self.g(self.auth(a), 0, 1) and not self.lift", "            if not self.lift")),
    ("another request starts the waiting again", ("                if self.g(h, 0, 1) == 0:\n                    self.s(h, 0, 8, 1 + (when << 32))\n", "                self.s(h, 0, 8, 1 + (when << 32))\n                self.s(h, 48, 1, 0)\n")),
    ("only a request that was paid is counted", ("            ended = self.g(q, 56, 4)\n", "            ended = self.g(q, 56, 4) - (not self.g(self.place(a, 1 + (d - self.p.start_day) // (self.p.payout_days + 1)), 48, 1))\n"), ("struct.pack(\"<I\", ended + 1)", "struct.pack(\"<I\", max(0, ended + 1))")),
    ("HELD_BACK stands on every payout with an open purchase", ("(1 if top < 0 else 0)", "(1 if self.g(led, 8, 8) else 0)")),
    ("payouts take the next free place", ("            return True\n        h = self.place(a, place)\n", "            return True\n        h = next(self.place(a, i) for i in range(1 if not whole else self.first_aged, self.y) if not self.g(self.place(a, i), 48, 1))\n")),
    ("an aged payout after one statement less", ("if run + 1 >= k:", "if run + 2 >= k:")),
    ("an aged payout after one statement more", ("if run + 1 >= k:", "if run >= k:")),
    ("a statement of exactly 0 counts as one in credit", ("(self.stmt(a, c - 1 - run), 16, 8, True) < 0", "(self.stmt(a, c - 1 - run), 16, 8, True) <= 0")),
    ("an aged payout pays a part", ("c // k, True)", "c // k, False)")),
    ("an aged payout is made after the statement is written", (AGED, "            aged = run + 1 >= k\n        super().cycle_close(a, d, cut)\n        if k and c < self.C and self.g(self.ledger(a), 24, 2) > c and aged:\n            self.lift(a, d, self.first_aged + c // k, True)\n")),
    ("nothing is paid without a request", ("if run + 1 >= k:", "if False:")),
    ("a payout is taken off the payments", (SET, SET + "        self.add(led, 48, 8, b - top)\n")),
    ("a payout counts as a purchase", (SET, SET + "        self.add(led, 16, 8, top - b)\n")),
    ("the amount of a payout is cut to four bytes", ("self.s(h, 56, 8, top - b)", "self.s(h, 56, 4, (top - b) % 2**32)")),
    ("a take-back is accepted on the second day after the credit", (FINE, FINE.replace("< 2", "< 3"))),
    ("a take-back is accepted on the day of the credit alone", (FINE, FINE.replace("< 2", "< 1"))),
    ("the day of a take-back is that of its stamp", (FINE, FINE.replace("today", "(" + STAMP % ('h', 20) + ")"))),
    ("a take-back may name another amount", (FINE, FINE.replace("x == whole and ", ""))),
    ("the reason of a take-back is not looked at", (FINE, FINE.replace("self.g(h, 1, 1) in (1, 2, 3) and ", ""))),
    ("a take-back waits for its refund", ("            if self.g(h, 0, 1) & 2 and self.g(h, 48, 1) != 2:\n", "            if self.g(h, 0, 1) & 2 and self.g(h, 48, 1) == 1:\n")),
    ("a take-back is accepted after a payout", ("                        and self.g(h, 49, 1) < 16", "                        and True")),
    ("a payout marks only refunds of its own day and before", (SINCE, SINCE.replace("== 1:", "== 1 and self.g(r, 52, 4) <= d:"))),
    ("a payout does not mark a refund whose take-back was refused before", (SINCE, SINCE.replace("== 1:", "== 1 and not self.g(r, 49, 1) & 8:"))),
    ("a take-back may leave the account over its limit", (FLOOR, "")),
    ("a take-back does not look at open purchases", (" - window + self.g(led, 8, 8) + x", " - window + x")),
    ("a take-back may not end on the limit exactly", (FLOOR, FLOOR.replace("<=", "<"))),
    ("a take-back counts as a purchase", (TAKE, TAKE + "                    self.add(led, 16, 8, x)\n")),
    ("a take-back is taken off the payments", (TAKE, TAKE + "                    self.add(led, 48, 8, -min(x, self.g(led, 48, 8)))\n")),
    ("a refund that was taken back asks for nothing less in the due test", (TEST, "        gone = [h for h in range(self.rf + a * self.f, self.rf + (a + 1) * self.f) if self.R >= 14 and self.g(h, 48, 1) == 2]\n        cycles = [self.g(h, 50, 1) for h in gone]\n        for h in gone:\n            self.s(h, 50, 1, 255)\n        super().due_test(a, d)\n        for h, c in zip(gone, cycles):\n            self.s(h, 50, 1, c)\n        if self.R < 14:\n")),
    ("a refund that was taken back still uses up its purchase", (SAME, SAME.replace("== 1 and", ">= 1 and", 1))),
    ("a refusal is final", (NO, NO.split('\n')[0] + "\n")),
    ("a refusal leaves no mark", (NO, NO.split('\n')[1] + "\n")),
    ("a take-back that waits is replaced by the next one", ("            if legs < 2:\n", "            if legs < 2 or self.g(h, 48, 1) != 2:\n                legs &= 1\n")),
    ("an accepted take-back is applied again when it comes again", ("            if legs < 2:\n", "            if legs < 2 or self.g(h, 48, 1) == 2:\n                legs &= 1\n                self.s(h, 48, 1, min(1, self.g(h, 48, 1)))\n")),
    ("a refund that was taken back frees its number", (STATE, STATE + "                    self.t[64 * h:64 * h + 64] = bytes(64)\n                    continue\n")),
    ("a take-back is judged before the refund of its window is credited", ("        for h in mine:\n            if self.g(h, 0, 1) & 1 and not self.g(h, 48, 1):\n                self.credit_one(h, led, c, today, late, mine)\n", "        fresh = [h for h in mine if self.g(h, 0, 1) & 1 and not self.g(h, 48, 1)]\n"), ("    def credit_one(", "        for h in fresh:\n            self.credit_one(h, led, c, today, late, mine)\n\n    def credit_one(")),
    ("a restart forgets a waiting request", (LOAD, AGAIN % "self.s(self.place(a, 0), 0, 8, 0) or self.s(self.place(a, 0), 48, 8, 0)" + LOAD)),
    ("a restart forgets that a refund was paid out", (LOAD, AGAIN % "[self.s(h, 49, 1, self.g(h, 49, 1) & 15) for h in range(self.rf + a * self.f, self.rf + (a + 1) * self.f)]" + LOAD)),
]


def plant(pairs):
    src = open(credit_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(ex)('planted14')
    mod.__file__ = credit_b.__file__
    exec(compile(src, 'planted14', 'exec'), mod.__dict__)
    return mod


def misreadings(n=60, first=0, step=1):
    """first, step: every step-th misreading from the one with number first on, to share the work among processes."""
    cases = [c for c in (credit_streams.make(s) for s in range(n)) if c[0]['R'] == 14]
    missed, silent, secs = 0, [], [s for s in ex.sections() if not s.startswith(('CX4', 'CB68'))]
    todo = W[first::step]
    for what, *pairs in todo:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)

        def differ(c):
            if 'restart' not in what:
                return life.differ(new_a(c[0]), make(c[0]), c[1]) is not None
            return lives(make, *c, five.d_ok(c[1])) != lives(new_a, *c, [])
        hit = [c for c in cases if differ(c)]
        found = collections.Counter(v for c in hit[:12] for v in judged(*c, onto=make)) if 'restart' not in what else {'a restart alone': 1}
        shown = []
        for s in secs:                                      # the first three are enough
            if len(shown) < 3 and ex.example(s, make)[1]:
                shown.append(name_of(s))
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):4} of {len(cases)}  {what}  (invariants, first {min(12, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(todo) - missed, 'of', len(todo), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images ------------------------------------------------------------------------------------------------
PLANTED = [  # example, epoch, earlier epoch, with ingress, {(slot, offset, length): value}, the one invariant
    ('CB1', 9, None, False, {(27, 48, 1): 2}, 'VC1'),
    ('CB1', 9, None, False, {(27, 8, 1): 1}, 'VC1'),
    ('CB1', 9, None, False, {(27, 52, 4): 21_189}, 'VC2'),
    ('CB58', 65, None, False, {(52, 56, 8): 9_999, (7, 16, 8): 2**64 - 1, (3, 0, 8): 2**64 - 1, (1, 8, 8): 100_001}, 'VC3'),
    ('CB1', 6, None, False, {(25, 52, 4): 21_183}, 'VC4'),
    ('CB10', 9, None, False, {(27, 49, 1): 0}, 'VC5'),
    ('CB62', 62, None, False, {(1, 24, 8): 100_001, (1, 8, 8): 10_000}, 'VC6'),
    ('CB18', 12, None, False, {(18, 60, 4): 21_195}, 'VC7'),
    ('CB18', 12, None, False, {(18, 1, 1): 4}, 'VC7'),
    ('CB22', 9, None, False, {(17, 49, 1): 0}, 'VC8'),
    ('CB10', 20, None, False, {(1, 24, 8): 99_999, (1, 8, 8): 2**64 - 1}, 'VC9'),
    ('CB1', 12, 9, False, {(25, 56, 4): 0}, 'VC10'),
    ('CB1', 6, None, True, {(25, 4, 4): 303_601}, 'VC11'),
    ('CB20', 13, None, True, {(17, 1, 1): 3}, 'VC11'),
    ('CB18', 12, None, True, {(18, 20, 4): 987_601}, 'VC11'),
    ('CB1', 12, None, False, {(27, 56, 8): 10_001, (3, 0, 8): 1, (1, 8, 8): 99_999}, 'VC12'),
    ('CB1', 9, None, False, {(17, 32, 1): 1}, 'V13'),
    ('CB1', 9, None, False, {(17, 2, 1): 1}, 'V13')]


def image(name, epoch, before, ingress, edits):
    """The names of the invariants that the example's table at the epoch violates -> (as it is, with the edits)."""
    d, evs, _ = ex.records(next(s for s in ex.sections() if name_of(s) == name))
    m, old, n = new_a(d), [], 0
    h = inv.History(m)
    for r, *_ in evs:
        h.feed(r, m.push(r))
        n += r[22] == 0xFF
        if r[22] == 0xFF and n == before:
            old = [inv.snap(m)]
        if n == epoch:
            break
    right = inv.check(m, old, h)
    for (slot, off, size), v in edits.items():
        assert int.from_bytes(m.slot(slot).b[off:off + size], 'little') != v, (name, slot, off)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
    return right, sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})


def planted():
    ok = True
    for *row, want in PLANTED:
        right, got = image(*row)
        ok &= not right and (got == [want] if want else len(got) > 0)
        print(*row[:2], row[-1], 'right:', right or 'silent', 'planted:', *got)
    return ok


# -- ways to draw cash ----------------------------------------------------------------------------------------------
K = 5_000_000
PAYS, ASKS, REF, BACK = f'`PAYMENT`: number 0, {K:,}', '`PAYOUT_REQUEST`: slot 25', f'`REFUND`: slot 17, {K:,} for no purchase', f'`REFUND_TAKE_BACK`: slot 17, {K:,}, reason 2'
BUYS, CLEARS = f'`AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, {K:,}', f'`CLEARING`, `part` 0, `more` 0: slot 9, {K:,}'
UNDO = f'`REVERSAL`: slot 9, {K:,}'
LONG = ', `DAYS = 121`, `PAYOUT_CYCLES = 2`'
of = lambda cell, **slots: re.sub(r'slot (\d+)', lambda m: 'slot ' + str(slots.get('s' + m[1], m[1])), cell)
L121 = dict(s9=13, s17=21, s25=29)                         # the slots where DAYS is 121
FULL = lambda cell, k: of(cell, s9=9 + k).replace(f'{K:,}', f'{K + 100_000:,}')   # on approval k, the credit and the limit
EACH = [(f'3 Jan {11 + 2 * k + i}:20', FULL(cell, k)) for k in range(4) for i, cell in enumerate((BUYS, UNDO))]
ALL = [(f'10 Jan {10 + k}:20', FULL(CLEARS, k)) for k in range(4)]
CASH = [  # number in the design, what is tried, additions to the line Run, records, (paid out, owed at the end without the late fees of February)
    (1, 'refund, payout, take-back', '', [('3 Jan 12:20', ASKS), ('8 Jan 10:20', REF), ('9 Jan 10:20', BACK)], (K, 0)),
    (2, 'the same with a restart between', '. The process ends after the CHECKPOINT of 9 Jan 00:00', [('3 Jan 12:20', ASKS), ('8 Jan 10:20', REF), ('9 Jan 10:20', BACK)], (K, 0)),
    (3, 'the take-back first, in the step that pays', '', [('3 Jan 12:20', ASKS), ('8 Jan 10:20', REF), ('8 Jan 23:20', BACK)], (0, 0)),
    (4, 'a step that credits after the day it pays for', '. No TICK after 5 Jan 23:00 and before 8 Jan 12:00', [('1 Jan 10:20', ASKS), ('8 Jan 10:20', REF), ('9 Jan 10:20', BACK)], (K, 0)),
    (5, 'refund, purchases approved on it, take-back', '', [('3 Jan 10:20', REF), ('3 Jan 12:20', BUYS), ('4 Jan 10:20', BACK), ('5 Jan 10:20', CLEARS)], (0, 0)),
    (6, 'refund, purchases charged on it, take-back', '', [('3 Jan 10:20', REF), ('3 Jan 12:20', BUYS), ('3 Jan 14:20', CLEARS), ('4 Jan 10:20', BACK)], (0, 0)),
    (7, 'payment, request, purchases before the pay day', '', [('3 Jan 10:20', PAYS), ('3 Jan 12:20', ASKS), ('5 Jan 10:20', BUYS), ('10 Jan 10:20', CLEARS)], (100_000, 100_000)),
    (8, 'the same against a payout nobody asked for', LONG, [('3 Jan 10:20', PAYS), ('28 Feb 10:20', of(BUYS, **L121)), ('3 Mar 10:20', of(CLEARS, **L121))], (0, 0)),
    (9, 'OPEN: purchases charged after the hold has ended', '', [('1 Jan 10:20', PAYS), ('1 Jan 11:20', BUYS), ('6 Jan 10:20', ASKS), ('15 Jan 10:20', CLEARS)], (K, K)),
    (9, 'OPEN: the same without a payout, the room used twice', '', [('1 Jan 10:20', PAYS), ('1 Jan 11:20', BUYS), ('10 Jan 10:20', of(BUYS, s9=10)), ('15 Jan 10:20', CLEARS), ('15 Jan 10:21', of(CLEARS, s9=10))], (0, K)),
    (10, 'OPEN: hold reversed, refund taken back, then charged', '', [('3 Jan 10:20', REF), ('3 Jan 11:20', BUYS), ('3 Jan 15:20', UNDO), ('4 Jan 10:20', BACK), ('5 Jan 10:20', CLEARS)], (0, K)),
    (10, 'OPEN: hold reversed, payout, then charged', '', [('3 Jan 10:20', PAYS), ('3 Jan 12:20', ASKS), ('4 Jan 11:20', BUYS), ('4 Jan 15:20', UNDO), ('10 Jan 10:20', CLEARS)], (K, K)),
    (10, 'OPEN: four holds reversed, payout, then all charged', '', [('3 Jan 10:20', PAYS), *EACH, ('3 Jan 20:20', ASKS), *ALL], (K, 4 * (K + 100_000))),
    (10, 'OPEN: four holds reversed, take-back, then all charged', '', [('3 Jan 10:20', REF), *EACH, ('4 Jan 10:20', BACK), *ALL], (0, 4 * (K + 100_000))),
    (10, 'OPEN: four holds reversed, neither, then all charged', '', [('3 Jan 10:20', PAYS), *EACH, *ALL], (0, 4 * (K + 100_000) - K)),
    (11, 'OPEN: charged above the approval, no payout, no take-back', '', [('3 Jan 11:20', '`AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 100'), ('4 Jan 10:20', CLEARS)], (0, K)),
    (12, 'two requests', '', [('3 Jan 10:20', PAYS), ('3 Jan 12:20', ASKS), ('3 Jan 13:20', ASKS), ('5 Jan 12:20', ASKS), ('9 Jan 12:20', ASKS)], (K, 0)),
    (13, 'a request and a payout nobody asked for in one step', LONG, [('3 Jan 10:20', PAYS), ('25 Feb 10:20', of(ASKS, **L121))], (K, 0)),
    (19, 'one refund under two numbers', '', [('3 Jan 10:20', REF), ('3 Jan 10:30', of(REF, s17=18)), ('3 Jan 12:20', ASKS), ('9 Jan 10:20', BACK), ('9 Jan 10:20', of(BACK, s17=18))], (2 * K, 0)),
    (19, 'every place full, the largest amount', '', [('7 Jan 10:20', of(REF, s17=17 + k).replace(f'{K:,}', '99,999,999')) for k in range(4)] + [('3 Jan 12:20', ASKS)]
     + [('9 Jan 10:20', of(BACK, s17=17 + k).replace(f'{K:,}', '99,999,999')) for k in range(4)], (4 * 99_999_999, 0)),
    (20, 'an account that is not open', '', [('3 Jan 10:20', '`REFUND`: slot 21, 5,000,000 for no purchase, account 1'), ('3 Jan 12:20', '`PAYOUT_REQUEST`: slot 37, account 1')], (0, -K)),
    (21, 'OPEN, within the limit: the minimum of a month, by a refund of the due day', '', [('1 Jan 09:30', 'purchase: slot 9, 100,000'), ('24 Jan 10:20', '`REFUND`: slot 17, 100,000 for slot 9'), ('25 Jan 10:20', '`REFUND_TAKE_BACK`: slot 17, 100,000, reason 2')], (0, 100_000)),
]


def fees(m, a):
    return m.ledger(a).cycle_late_fee + sum(m.statement(a, c).late_fee for c in range(m.C))


def cash():
    ok = True
    for n, what, run, rows, want in CASH:
        rows = sorted(rows, key=lambda r: ex.when(r[0]))
        sec = f"X{n}: {what}\n\nRun: `R = 14`{run}.\n\n| Record at | Record | Outcome |\n|---|---|---|\n" + ''.join(f'| {t} | {c} | |\n' for t, c in rows)
        par, evs, plan = ex.records(sec)
        got = set()
        for make in (new_a, new_b):
            m = new_a(par)
            m.load(ex.five.play(make, par, [e[0] for e in evs], plan)[1], 1)
            got.add((sum(q.amount for a in range(m.A) for q in inv.payouts(m, a)), sum(m.ledger(a).posted_balance - fees(m, a) for a in range(m.A))))
        bad = judged(par, [e[0] for e in evs])
        ok &= got == {want} and not bad
        print(f'{n:3} paid out and owed at the end {got}, stated {want}: {what}', bad or '', flush=True)
    m = late()
    print('  9 one account, a year, 45 rounds of 5,100,000 whose holds run out, a payout, and one of 100,000:', m)
    m2 = late(False)
    print('  9 the same without a payout, 46 rounds:', m2)
    ok &= m == m2 == (46 * (K + 100_000) - K)
    over = second_leg()
    print(' 14 the second leg after the payout: owed, recon_breaks', over)
    return ok & (over == (150_000, True))


def late(payout=True):
    """What one account owes when each purchase is approved as soon as the hold before it has run out and all are charged on the last day.
    A hold ends in a step that closes a day, so a round takes HOLD_DAYS + 1 days. The payout is made by the step in which the 45th
    hold ends, so that it loses no round."""
    par = dict(ex.BASE, A=1, N=60, F=1, I=1, DAYS=366, PAYOUT_CYCLES=0)
    m, n, hour = new_a(par), 0, ex.HOUR
    m.push(A.OPENACC(1, 100_000, 1, m.START_NS - hour))
    m.push(A.TICK(m.START_NS))
    m.push(A.PAY(1, 1, 0, K, m.START_NS))
    for i in range(1, 24 * 366 + 1):
        at = m.START_NS + i * hour
        if i > 1 and i < 24 * 365:
            room = m.auth(0).open_to_buy
            if not m.ledger(0).confirmed_holds and room > 0:
                m.push(A.DECIDE(1, m.P0 + n, room, at - hour)), m.push(A.RECORD(1, m.P0 + n, room, at - hour))
                n += 1
        if payout and i == 24 * 354 + 12:
            m.push(A.PAYOUT_REQUEST(m.Y0, 1, at - hour))
        if i == 24 * 365 + 12:
            for k in range(n):
                m.push(A.PART(1, m.P0 + k, m.approval(0, k).request_amount, at - hour))
        m.push(A.TICK(at))
    print('    rounds', n, 'paid out', sum(q.amount for q in inv.payouts(m, 0)))
    return m.ledger(0).posted_balance - fees(m, 0)


def second_leg():
    par = dict(ex.BASE)
    m = new_a(par)
    m.push(A.OPENACC(1, 100_000, 1, m.START_NS - ex.HOUR))
    for i in range(24 * 60 + 1):
        at = m.START_NS + i * ex.HOUR
        m.push(A.TICK(at))
        for when, rec in (('3 Jan 10:00', lambda t: A.PAY(1, 2, 0, 50_000, t)), ('3 Jan 12:00', lambda t: A.PAYOUT_REQUEST(25, 1, t)),
                          ('8 Jan 23:00', lambda t: A.DECIDE(1, 9, 150_000, t)), ('9 Jan 00:00', lambda t: A.RECORD(1, 9, 150_000, t)),
                          ('9 Jan 10:00', lambda t: A.PART(1, 9, 150_000, t))):
            if ex.when(when) == at:
                m.push(rec(at + 1))
    return m.ledger(0).posted_balance - fees(m, 0), m.slot(0).recon_breaks > 0


# -- the payer -----------------------------------------------------------------------------------------------------
class Payer:
    """Sends money for payouts. The flags break one rule each."""
    def __init__(self, live=False, forgets=False, slot_alone=False, by_day=False):
        self.live, self.forgets, self.slot_alone, self.by_day = live, forgets, slot_alone, by_day
        self.sent, self.money, self.clash = {}, 0, 0

    def read(self, m):
        for a in range(m.A if m.R >= 14 else 0):
            for y in range(1, m.Y):
                q = m.payout(a, y)
                if q.state:
                    slot = m.Y0 + a * m.Y + y
                    key = slot if self.slot_alone else (m.slot(0).run_tag, a, q.day) if self.by_day else (m.slot(0).run_tag, slot)
                    if key not in self.sent:
                        self.sent[key], self.money = q.amount, self.money + q.amount
                    elif self.sent[key] != q.amount:
                        self.clash += 1


def payer(n=60):
    """Two runs of each stream under two tags, the first killed at random records and resumed from its last image, in every second
    stream killed for good after a step that paid, with the payer
    looking after every record (live) or at every committed image, and starting again itself after every kill."""
    kinds = {'keeps both rules': {}, 'pays from the live table': dict(live=True), 'forgets when it starts again': dict(forgets=True),
             'knows a payout by its slot alone': dict(slot_alone=True), 'knows a payout by account and day': dict(by_day=True)}
    wrong, runs, paid = collections.Counter(), 0, 0
    for seed in range(n):
        d, recs = credit_streams.make(seed)
        if d['R'] != 14:
            continue
        for name, flags in kinds.items():
            p, owed = Payer(**flags), 0
            for tag in (5, 6):
                par = dict(d, RUN_TAG=tag)
                m, last, i = new_a(par), None, 0
                kills = sorted(random.Random(seed).sample(range(len(recs)), min(4, len(recs)))) if tag == 5 else []
                gone = tag == 5 and seed % 2 == 0           # killed for good in every second stream, right after a step that paid
                if gone:
                    f, had, steps = new_a(par), 0, []
                    for k, r in enumerate(recs):
                        f.push(r)
                        if r[22] == 0xFC and (now := sum(1 for a in range(f.A) for _ in inv.payouts(f, a))) > had:
                            had, steps = now, [*steps, k]
                    if steps:
                        end = random.Random(seed).choice(steps)
                        kills = [k for k in kills if k < end] + [end]
                while i < len(recs):
                    m.push(recs[i])
                    if recs[i][22] == 0xFF:
                        last = table(m), u(recs[i], 0, 8), i
                    if p.live and recs[i][22] == 0xFC or recs[i][22] == 0xFF:
                        p.read(m)
                    if kills and i == kills[0]:
                        kills.pop(0)
                        if p.forgets:
                            p.sent = {}
                        if gone and not kills:
                            break
                        m = new_a(par)
                        i = -1
                        if last:
                            m.load(last[0], last[1])
                            i = last[2]
                    i += 1
                if last:
                    f = new_a(par)
                    f.load(last[0], last[1])
                    owed += sum(q.amount for a in range(f.A) for q in inv.payouts(f, a))
            runs += 1
            paid += p.money if name == 'keeps both rules' else 0
            wrong[name] += p.money != owed or p.clash > 0
    print(runs // len(kinds), 'streams, cents sent by the one that keeps both rules', paid)
    for name in kinds:
        print(f'{wrong[name]:4} streams with another sum than the last images hold: {name}')
    return not wrong['keeps both rules'] and all(wrong[k] for k in list(kinds)[1:4])


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n=110):
    out = []

    def add(name, d, recs):
        runs = [ex.five.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0] == runs[1], name
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        got = ex.records(sec)
        if got and got[0]['DAYS'] < 366:
            add(name_of(sec), got[0], [e[0] for e in got[1]])
    seed = 0
    while len(out) < n:
        d, recs = credit_streams.regular(seed) if seed % 10 == 9 else credit_streams.make(seed)
        add(f"{'regular' if seed % 10 == 9 else 'mixed'} {seed}", d, recs)
        seed += 1
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            run = ex.five.play(make, d, recs, [(d['R'], None)])
            if {**v, **five.pack(run, recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad
