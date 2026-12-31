"""Compares openings_a and openings_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 openings_check.py compare [N [FIRST]]  N mixed, N // 4 regular and N // 4 dated streams: the addressed slot after every data record, the
                                 table after every control record, the outputs at the end; the invariants at every CHECKPOINT;
                                 a restart after every barrier (sampled above 12), from the bytes of the table alone; version 7
                                 beside version 18: equal but for the two days where the premise of OPEN-015 holds, and not elsewhere;
                                 the streams counted by what is hard in them
python3 openings_check.py pairs  every opening day of 2028 and the day before it against every cycle day, 10,276 accounts, both
                                 models against a formula: first cycle, first statement, first due day
python3 openings_check.py fault  the records of example F1 under every version
python3 openings_check.py misreadings [N]  wrong readings planted in openings_b.py: in how many of N streams each shows, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 openings_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/account-openings-examples.md
python3 openings_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 openings_check.py price [N [FIRST]]  what the choice of the opening day costs: first statements left out on the streams under
                                 three readings, and the share of openings for which some missing TICKs leave one out
python3 openings_check.py costs [N [FIRST]]  of the first statements that the held day gives and the last day of the window does not:
                                 those for the day of the opening by its place in the stream, and those with $1 or less booked by the closing day
python3 openings_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 openings_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import multiprocessing
import os
import random
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_check as seven                                 # the comparison tools of versions 4, 5 and 7
import openings_a
import openings_b
import openings_examples as ex
import openings_invariants as inv
import openings_streams
from openings_a import DAY_NS, dom, u

life, five = seven.life, seven.five
new_a = lambda d, mod=openings_a: mod.Model(**d)
new_b = lambda d, mod=openings_b: mod.Card(mod.Params(**{life.NAMES[k]: v for k, v in d.items()}))
table, lives = five.table, seven.lives
ex.refusals(openings_b)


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


Found = collections.namedtuple('Found', 'acc begun lo last stated day cycle S')


def findings(d, recs):
    """From the records alone, for each account that a step finds: its number, the first day of the window (that of the last
    effective TICK before, or 0), the first day that the finding step closes, the last day of the window, the day of the
    message, the opening day, the cycle day and the TICK."""
    m, waiting, out, done = new_a(d), {}, [], set()
    for r in recs:
        p = m.slot(0).last_settle_ns
        did = m.push(r)
        if r[22] == 1 and u(r, 20, 2) == 1 and did in ('applied', 'ignored') and u(r, 16, 4) not in done:
            waiting.setdefault(u(r, 16, 4), (u(r, 8, 8) // DAY_NS, r[64]))
        elif did == 'tick':
            S = u(r, 8, 8)
            begun, last = p // DAY_NS, (S - 1) // DAY_NS
            out += [Found(a, begun, (p or m.START_NS) // DAY_NS, last, M, min(last, max(M, begun)), c, S) for a, (M, c) in waiting.items()]
            done |= set(waiting)
            waiting = {}
    return out


def premise(m, found):
    """The condition of OPEN-015, word for word: in the run m, at version 18, no account has a cycle day that is the day of the
    month of a day d which a step of the run closes and for which p / DAY_NS <= d <= START_DAY + opening_day - 2."""
    closed = range(m.START_DAY, m.START_DAY + m.slot(0).days_closed)
    return not any(d in closed and dom(d) == x.cycle for x in found for d in range(x.lo, m.START_DAY + m.ledger(x.acc - 1).opening_day - 1))


def like_seven(t, d):
    """The table t of a version 18 run without `opening_day` and `stated_day`."""
    t, A = bytearray(t), d['A']
    for h in range(1, 1 + A):
        t[64 * h + 46:64 * h + 48] = t[64 * (h + A) + 30:64 * (h + A) + 32] = bytes(2)
    return bytes(t)


def pool(n, first=0, dated=True):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *openings_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *openings_streams.regular(seed)
    for seed in range(first, first + n // 4) if dated else ():
        yield f'dated {seed}', *openings_streams.dated(seed)


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] < 18:
            continue
        found = findings(d, recs)
        for x in found:
            c, D, shut = x.cycle, x.day, range(x.lo, x.S // DAY_NS)
            closes = sum(dom(d) == c for d in shut if d > D)
            seen['accounts found'] += 1
            seen['opening day before the range'] += D < a.START_DAY
            seen['opening day the last day'] += D == a.START_DAY + a.DAYS - 1
            seen['opening day the own cycle day'] += dom(D) == c
            seen['opening day before the cycle day'] += dom(D + 1) == c
            seen['opening day after the cycle day'] += dom(D - 1) == c
            seen['found by a step that closes two days or more'] += len(shut) > 1
            seen['message of a day before the window'] += x.stated < x.begun
            seen['message of a day after the window'] += x.stated > x.last
            seen['message of an earlier day of the window than its last'] += x.begun <= x.stated < x.last
            seen['the finding step closes one cycle'] += closes == 1
            seen['the finding step closes two cycles or more'] += closes > 1
            seen['a statement of version 7 that version 18 does not cut'] += any(dom(d) == c for d in range(x.lo, D + 1))
            seen['first statement with a late fee after it'] += a.C > 1 and a.statement(x.acc - 1, 1).late_fee > 0
        seen['accounts never opened'] += a.A - len(found)
        seen['first statements'] += sum(a.statement(z, 0).status for z in range(a.A))
        for make in (new_a, new_b):
            whole, at = lives(make, d, recs, []), five.d_ok(recs)
            for i in at if len(at) <= 12 else rng.sample(at, 12):
                seen['restarts'] += 1
                if lives(make, d, recs, [i]) != whole:
                    bad.append((name, 'restart', i))
            if lives(make, d, recs, at) != whole:           # a restart after every barrier
                bad.append((name, 'restart after every barrier'))
        within = premise(a, found)
        seen['pairs of version 7 and version 18, premise ' + ('holds' if within else 'fails')] += 1
        seen['premise fails by a day alone that a later step closes'] += not within and not any(dom(d) == x.cycle for x in found for d in range(x.lo, min(x.S // DAY_NS, x.day + 1)))
        seen['premise holds with a cycle day that is an opening day no step closes'] += within and any(dom(x.day) == x.cycle for x in found)
        for make in (new_a, new_b):
            old, new, same = make({**d, 'R': 7}), make(d), True
            for i, r in enumerate(recs):
                old.push(r), new.push(r)
                if r[22] == 0xFF or r[22] == 0xFC or i == len(recs) - 1:
                    same &= (table(old), old.egress, old.dlq) == (like_seven(table(new), d), new.egress, new.dlq)
            if same != within:
                bad.append((name, 'OPEN-015', within))
        if total % 250 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def pairs():
    """Account k opens on day 21,183 + k // 28 and has cycle day 1 + k % 28; one TICK a day; 13 months, so that all have a statement."""
    first, days, A = 21_184, 426, 367 * 28
    d = {**ex.BASE, 'A': A, 'DAYS': days, 'N': 1}
    wrong, lengths, gaps = 0, collections.Counter(), collections.Counter()
    for make, small in ((new_b, False), (new_a, True)):
        for lot in range(1 if not small else 28):           # model A in 28 lots, one for each cycle day
            accounts = [k for k in range(A) if not small or k % 28 == lot]
            m = make({**d, 'A': len(accounts)})
            ends = {}
            for i, k in enumerate(accounts):
                ends.setdefault(first - 1 + k // 28, []).append((i, 1 + k % 28))
            for day in range(first - 1, first + days):
                for i, c in ends.get(day, ()):
                    m.push(openings_a.OPENACC(i + 1, 50_000, c, day * DAY_NS + DAY_NS // 2))
                m.push(openings_a.TICK((day + 1) * DAY_NS))
            t = table(m)
            g = lambda h, o, n: int.from_bytes(t[64 * h + o:64 * h + o + n], 'little')
            C = (len(t) // 64 - 1) // len(accounts) - 3
            for i, k in enumerate(accounts):
                D, c = first - 1 + k // 28, 1 + k % 28
                close = next(x for x in range(D + 1, D + 32) if dom(x) == c)
                due = next(x for x in range(close + 22, close + 60) if dom(x) == (c + 23 if c <= 5 else c - 5))
                z = 1 + 2 * len(accounts) + i * C
                got = g(1 + len(accounts) + i, 30, 2), g(z, 24, 4), g(z, 28, 4), g(z, 32, 4), g(z, 40, 1)
                wrong += got != (D - first + 2, close, close + 1, due, 1)
                if not small:
                    lengths[close - D] += 1
                    gaps[due - close - 1] += 1
    print(A, 'pairs on both models;', wrong, 'wrong; first cycle', min(lengths), 'to', max(lengths), 'days; due', min(gaps), 'to', max(gaps), 'days after the cut')
    print('length: accounts', dict(sorted(lengths.items())))
    print('days from cut to due: accounts', dict(sorted(gaps.items())))
    return not wrong and min(gaps) >= 21


def fault():
    d, evs, _ = ex.records(next(s for s in ex.sections() if s.startswith('F1')))
    ok = True
    for R in (1, 2, 3, 4, 5, 7, 18):
        got = []
        for make in (new_a, new_b):
            m = make({**d, 'R': R})
            for r, *_ in evs:
                m.push(r)
            t = table(m)
            g = lambda h, o, n: int.from_bytes(t[64 * h + o:64 * h + o + n], 'little')
            got.append((g(3, 24, 2), g(5, 24, 4), g(5, 8, 8), g(5, 44, 4), g(6, 42, 2)))
        ok &= got[0] == got[1] and (got[0][1] == 21_193) == (R < 18)
        print('R', R, 'cycles closed %d, first closing day %d, purchases %d, minimum %d, late fee on the second statement %d' % got[0])
    return ok


def examples():
    ok = True
    for name, make in (('openings_a', new_a), ('openings_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return required() and ok


def required():
    """VO5 from the records alone, against the values that examples state for it. The same with the wrong reading of OPEN-020,
    by which an account has 0 also when no TICK stands before the step that finds it: a stated value has to notice that."""
    class Wrong(inv.History):
        def feed(self, r, did):
            new, first = set(self.stated) - set(self.day), not self.last
            super().feed(r, did)
            if did == 'tick' and first:
                self.day.update((a, 0) for a in new)
    n, bad, noticed, rejects = 0, [], [], []
    for s in ex.sections():
        got = ex.records(s)
        if not got or got[0]['R'] < 18 or len(got[2]) > 1:
            continue
        m, name = new_a(got[0]), s.split(':')[0]
        want = [(ex.when(t), int(h) - 1 - m.A, int(v)) for t, v, h in re.findall(f'^At a barrier after the TICK of {ex.AT}, VO5 requires `opening_day` (\\d+) of slot (\\d+)\\.$', s, re.M)]
        right, wrong = inv.History(m), Wrong(m)
        for r, t, what in got[1]:
            did = m.push(r)
            right.feed(r, did)
            wrong.feed(r, did)
            if did == 'checkpoint' and name not in rejects and any('VO5' in v for v in inv.check(m, (), wrong)):
                rejects.append(name)
            for T, a, v in want:
                if did == 'tick' and T == t:
                    n += 1
                    bad += [(name, a, right.day.get(a, 0), v)] if right.day.get(a, 0) != v else []
                    noticed += [name] if wrong.day.get(a, 0) != v else []
    print('VO5 as stated:', n - len(bad), 'of', n, bad, '; the other reading of its last clause fails', noticed, 'and rejects the right tables of', *rejects)
    return n > 0 and not bad and bool(noticed)


def raised():
    n, silent = ex.raised(new_b)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent

# -- misreadings ---------------------------------------------------------------------------------------------------
TICK = "        settled = self.g(0, 16, 4)\n"
GUARD = "if self.R < 18 or self.g(0, 16, 4) == settled:"
FIND = "if self.g(self.auth(a), 0, 1) and not self.g(led, 30, 2):"
SET = "self.s(led, 30, 2, sorted((self.begun, self.g(self.auth(a), 46, 2), last))[1])"
LAST = "last = self.g(0, 20, 4) + (2 if S % DAY_NS else 1)"
BEGUN = "self.begun = self.day(self.g(0, 8, 8))\n"
SAYS = "self.g(self.auth(a), 46, 2)"
MET = "            met = self.g(self.ledger(a), 30, 2)\n"
NEW = "met = max(self.begun, self.g(self.auth(a), 46, 2))"    # in the step that finds the account
SKIP = "if d - self.p.start_day < met - 1:"
OPENED = "if self.R >= 18 and shut and self.g(h, 0, 1):"
WRITE = "self.s(h, 46, 2, self.day(int.from_bytes(rec[8:16], 'little')))"
AGAIN = "if self.R >= 18 and 1 <= h <= self.p.a and rec[22] == 1 and rec[20:22] == b'\\1\\0' and rec[44] & 1 and self.p.start_day - 1 <= int.from_bytes(rec[8:16], 'little') // DAY_NS < self.p.start_day + self.p.days:"
CLOSE = "    def cycle_close(self, a, d, cut):\n"
CUT = "        super().cycle_close(a, d, cut)\n"
HEAD = "        c, D = self.g(self.ledger(a), 24, 2), self.p.start_day + (met if self.R >= 18 else 0) - 2\n"
opening = lambda first, again="super().account_open(h, val, cycle_day)": (CLOSE, (
    "    def account_open(self, h, val, cycle_day):\n        led = h + self.p.a\n        if self.R < 18:\n            return super().account_open(h, val, cycle_day)\n"
    "        if self.g(h, 0, 1):\n            %s\n        else:\n            %s\n\n" % (again, first)) + CLOSE)
OPENS = "super().account_open(h, val, cycle_day)"
SAID = ("self.p, self.R = p, v\n", "self.p, self.R, self.said = p, v, {}\n")
unfound = lambda act: (CLOSE, ("    def decide(self, rec, a, n, x, issuer):\n        h = self.auth(a)\n        left = self.g(h, 8, 8, True)\n"
                                "        if self.R >= 18 and self.g(h, 0, 1) and not self.g(self.ledger(a), 30, 2):\n            %s\n"
                                "        super().decide(rec, a, n, x, issuer)\n        self.s(h, 8, 8, left)\n\n" % act) + CLOSE)
W = [  # what is misread, then pairs of text of openings_b.py and text put in its place
    ("the day is written again by every step", (FIND, "if self.g(self.auth(a), 0, 1):")),
    ("the day of the message is the opening day, wherever the window lies", (SET, f"self.s(led, 30, 2, {SAYS})"), (NEW, f"met = {SAYS}")),
    ("the day in which the window ends is the opening day", (SET, "self.s(led, 30, 2, last)"), (NEW, "return")),
    ("the day in which the window begins is the opening day", (SET, "self.s(led, 30, 2, max(self.begun, 1))"), (NEW, "met = self.begun")),
    ("a day before the window counts", (SET, f"self.s(led, 30, 2, min({SAYS}, last))"), (NEW, f"met = {SAYS}")),
    ("a day after the window counts", (SET, f"self.s(led, 30, 2, max(self.begun, {SAYS}))")),
    ("the step that finds an account closes none of its cycles", (NEW, "return")),
    ("the step that finds an account closes one of its cycles at most", (NEW, NEW + "\n                if self.g(self.ledger(a), 24, 2):\n                    return")),
    ("the step that finds an account closes its cycles from the first day of the window on", (NEW, "met = self.begun")),
    ("a window that begins at 00:00 begins on the day before", (BEGUN, "self.begun = self.day(max(self.g(0, 8, 8) - 1, 0))\n")),
    ("the first window begins on the first day of the range", (BEGUN, "self.begun = self.day(self.g(0, 8, 8) or self.start_ns)\n")),
    ("a close in the step that finds an account leaves its count of requests", (CUT, "        kept, new = self.g(self.auth(a), 42, 2), self.R >= 18 and not self.g(self.ledger(a), 30, 2)\n" + CUT + "        if new:\n            self.s(self.auth(a), 42, 2, kept)\n")),
    ("a cycle can close on the opening day", (SKIP, SKIP.replace("met - 1", "met - 2"))),
    ("a window that ends at 00:00 ends on the new day", (LAST, "last = self.g(0, 20, 4) + 2")),
    ("a repeated opening renews the day of the message", (OPENED, AGAIN)),
    ("the earliest of the repeated openings states the day", (OPENED, AGAIN), (WRITE, "self.s(h, 46, 2, min(self.g(h, 46, 2) or 9_999, self.day(int.from_bytes(rec[8:16], 'little'))))")),
    ("the finding step clears the day of the message", (SET, SET + "\n                self.s(self.auth(a), 46, 2, 0)")),
    ("the finding step writes its day over the day of the message", (SET, SET + "\n                self.s(self.auth(a), 46, 2, self.g(led, 30, 2))")),
    ("a message from before the range states the first day", (WRITE, WRITE[:-1].replace("self.day(", "max(2, self.day(") + "))")),
    ("the day of the message is the day after its timestamp", (WRITE, WRITE[:-1] + " + 1)")),
    ("the day of the message has one byte", (WRITE, WRITE.replace("46, 2", "46, 1"))),
    ("only a step at midnight finds", (FIND, FIND.replace(":", " and S % DAY_NS == 0:"))),
    ("only a step that closes a day finds", (TICK, "        settled, closed = self.g(0, 16, 4), self.g(0, 20, 4)\n"), (GUARD, GUARD[:-1] + " or self.g(0, 20, 4) == closed:")),
    ("the first posting opens the account's days", (FIND, FIND.replace(":", " and self.g(led, 16, 8):"))),
    ("0 means open before the range", (NEW, "met = 0")),
    ("an ignored TICK finds", (GUARD, "if self.R < 18:")),
    ("the field counts from 1 for the first day", (SET, SET[:-1] + " - 1)"), (MET, MET.replace("met = ", "met = 0 < ").replace("0 < self.g(self.ledger(a), 30, 2)", "self.g(self.ledger(a), 30, 2) and self.g(self.ledger(a), 30, 2) + 1"))),
    ("a repeated opening renews the day", opening(OPENS, "self.s(led, 30, 2, 0)")),
    ("a repeated opening moves the cycle day", opening(OPENS, "self.s(h, 1, 1, cycle_day)")),
    ("a repeated opening sets the limit", opening(OPENS, "self.add(h, 8, 8, val - self.g(h, 24, 4)); self.s(h, 24, 4, val)")),
    ("the later of two openings in one window counts", opening(OPENS, "self.g(led, 30, 2) or (self.s(h, 0, 1, 0), self.add(h, 8, 8, -self.g(h, 24, 4)), super().account_open(h, val, cycle_day))")),
    ("an account that is not open is found", (FIND, "if not self.g(led, 30, 2):")),
    ("an account is found by the second step", (FIND, "if self.g(self.auth(a), 0, 1) and not self.g(led, 30, 2) and self.said.setdefault(a, settled) != settled:"), SAID),
    ("the first cycle has seven days or more", (CUT, HEAD + "        if self.R >= 18 and c == 0 and d < D + 7:\n            return\n" + CUT)),
    ("the first cycle closes in the month after the opening", (CUT, HEAD + "        if self.R >= 18 and c == 0 and parts.limit.life.date(d).month == parts.limit.life.date(D).month:\n            return\n" + CUT)),
    ("the first statement asks for no minimum", (CUT, HEAD + CUT + "        if self.R >= 18 and c == 0 and self.g(self.ledger(a), 24, 2) == 1:\n            self.s(self.stmt(a, 0), 44, 4, 0)\n")),
    ("the minimum of a short first cycle is a part of the full one", (CUT, HEAD + CUT + "        if self.R >= 18 and c == 0 and self.g(self.ledger(a), 24, 2) == 1:\n            z = self.stmt(a, 0)\n            self.s(z, 44, 4, self.g(z, 44, 4) * min(30, d - D) // 30)\n")),
    ("no late fee for the first statement", (CLOSE, "    def due_test(self, a, d):\n        if self.R < 18 or self.g(self.ledger(a), 24, 2) != 1:\n            super().due_test(a, d)\n\n" + CLOSE)),
    ("the first due day counts from the opening day", (CUT, HEAD + CUT + "        if self.R >= 18 and c == 0 and self.g(self.ledger(a), 24, 2) == 1:\n            cd, due = self.g(self.auth(a), 1, 1), D + 21\n            while parts.limit.life.dom(due) != (cd + 23 if cd <= 5 else cd - 5):\n                due += 1\n            self.s(self.stmt(a, 0), 32, 4, due)\n")),
    ("the statement's index is the month of the range", (CUT, HEAD + "        if self.R >= 18 and c == 0 and self.g(self.auth(a), 0, 1) and self.g(self.auth(a), 1, 1) == parts.limit.life.dom(d):\n            x, y = parts.limit.life.date(d), parts.limit.life.date(self.p.start_day)\n            self.s(self.ledger(a), 24, 2, 12 * (x.year - y.year) + x.month - y.month)\n" + CUT)),
    ("purchases from before the opening are on no statement", opening(OPENS + "; self.s(led, 16, 8, 0); self.s(led, 26, 2, 0)")),
    ("payments from before the opening are on no statement", opening(OPENS + "; self.s(led, 48, 8, 0)")),
    ("a balance from before the opening is dropped", opening(OPENS + "; self.s(h, 8, 8, val); self.s(led, 0, 8, 0); self.s(led, 16, 8, 0); self.s(led, 26, 2, 0); self.s(led, 48, 8, 0)")),
    ("the opening sets the open-to-buy to the limit", opening(OPENS + "; self.s(h, 8, 8, val)")),
    ("a request declined before the opening is decided again", (CLOSE, "    def decide(self, rec, a, n, x, issuer):\n        h, i = self.auth(a), n - self.g(self.auth(a), 2, 2)\n        if self.R >= 18 and self.g(h, 0, 1) and 0 <= i < 16 and self.g(h, 16, 8) >> 4 * i & 15 == 3:\n            self.add(h, 16, 8, -(3 << 4 * i))\n        super().decide(rec, a, n, x, issuer)\n\n" + CLOSE)),
    ("no purchase before the account is found", (CLOSE, "    def decide(self, rec, a, n, x, issuer):\n        h = self.auth(a)\n        open_ = self.g(h, 0, 1)\n        if self.R >= 18 and not self.g(self.ledger(a), 30, 2):\n            self.s(h, 0, 1, 0)\n        super().decide(rec, a, n, x, issuer)\n        self.s(h, 0, 1, open_)\n\n" + CLOSE)),
    ("a request to the wrong issuer is answered before the account is found", unfound("issuer = 1 + a % self.p.issuers")),
    ("a request before the account is found may pass the limit", unfound("self.s(h, 8, 8, 1 << 40)")),
    ("a request before the account is found is judged by the full limit", unfound("self.s(h, 8, 8, self.g(h, 24, 4))")),
    ("a repeated opening adds its limit until the next step", opening(OPENS, "self.add(h, 8, 8, val)")),
    ("a repeated opening forgets the holds of the window until the next step", opening(OPENS, "self.add(h, 8, 8, self.g(h, 28, 4))")),
    ("a limit from before the opening is lost", opening(OPENS + "; self.s(h, 40, 6, 0)")),
    ("the opening sets the count of requests back", opening(OPENS + "; self.s(h, 42, 2, 0)")),
    ("the finding step sets the count of requests back", (SET, SET + "\n                self.s(self.auth(a), 42, 2, 0)")),
    ("the field has one byte", (SET, SET.replace("30, 2", "30, 1"))),
    ("the field stands at byte 28", (FIND, FIND.replace("30", "28")), (SET, SET.replace("30", "28")), (MET, MET.replace("30", "28"))),
    ("version 7 stores and reads the days", (GUARD, GUARD.replace("18", "7")), ("        if self.R >= 18:\n" + MET, "        if self.R >= 7:\n" + MET), (OPENED, OPENED.replace("18", "7"))),
]


def plant(pairs):
    src = open(openings_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted18')
    mod.__file__ = openings_b.__file__
    sys.modules['planted18'] = mod
    exec(compile(src, 'planted18', 'exec'), mod.__dict__)
    return mod


def misread(k):
    """The misreading W[k]: on how many of CASES it shows, which invariants of the first 20 see it, which examples it breaks."""
    mod = plant(W[k][1:])
    make = lambda d: new_b(d, mod)
    hit = [c for c in CASES if life.differ(new_a(c[0]), make(c[0]), c[1]) is not None]
    return len(hit), collections.Counter(v for c in hit[:20] for v in judged(*c, onto=make)), [s.split(':')[0] for s in ex.sections() if ex.example(s, make)[1]]


CASES = []


def misreadings(n):
    CASES[:] = [c[1:] for c in pool(n)]
    missed, silent = 0, []
    with multiprocessing.Pool(2) as two:
        for (what, *_), (hit, found, shown) in zip(W, two.imap(misread, range(len(W)))):
            missed += not hit or not shown
            if not found:
                silent.append(what)
            print(f"{hit:5} of {len(CASES)}  {what}  (invariants, first {min(20, hit)}: "
                  f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, 'of', len(W), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


def closes_after(d, cycle):
    """The first cycle day after the day d."""
    return next(x for x in range(d + 1, d + 32) if dom(x) == cycle)


def shares(hours):
    """One opening at each minute of 2028, every cycle day, the next `hours` hourly TICKs missing: the share of the pairs in
    which a cycle day lies after the day of the opening and not after the last day of its window."""
    first, n, lost = 21_184, 0, 0
    for minute in range(366 * 1_440):
        S = (minute // 60 + 1 + hours) * 60                 # the first TICK that comes, in minutes of the year
        for d in range(minute // 1_440 + 1, (S - 1) // 1_440 + 1):
            lost += dom(first + d) <= 28
        n += 28
    return lost, n


class Stated(openings_a.Model):
    """Version 18 with the day of the message as the opening day, wherever the window lies."""
    def day_of(self, S, a):
        return self.START_DAY + self.auth(a).stated_day - 2


class Ended(openings_a.Model):
    """Version 18 with the day in which the window of the opening ends as the opening day."""
    def day_of(self, S, a):
        return (S - 1) // DAY_NS


def fees(m, a):
    return sum(m.statement(a, c).late_fee for c in range(m.C)) + m.ledger(a).cycle_late_fee


def price(n, first=0):
    """What the choice of the opening day costs on the streams at version 18, under three readings: the day of the message held
    inside the window of the opening (the text), the day in which the window ends, and the day of the message. A first statement
    is left out when a cycle day lies after the day of the message and not after the opening day of the reading; it is owed when
    the account has more than one dollar, either way, on it. The dated streams, whose messages state other days on purpose, are
    counted by themselves."""
    for what, streams in ('mixed and regular', pool(n, first, dated=False)), ('dated', (x for x in pool(n, first) if x[0].startswith('dated'))):
        seen, latest = collections.Counter(), {}
        for name, d, recs in streams:
            if d['R'] < 18:
                continue
            by_message, by_end, text = Stated(**d), Ended(**d), new_a(d)
            read, ticks, last = {}, set(), 0
            for r in recs:
                shut = 1 <= u(r, 16, 4) <= text.A and not text.auth(u(r, 16, 4) - 1).status
                if [m.push(r) for m in (by_message, by_end, text)][2] == 'tick':
                    last = u(r, 8, 8)
                    ticks.add(last)
                if shut and text.auth(u(r, 16, 4) - 1).status:
                    read[u(r, 16, 4)] = last
            before = openings_streams.undated(int(name.split()[1]))[1] if what == 'dated' else recs
            true = {}                                       # the days of the openings before they were dated anew
            opens = [[r for r in rs if openings_streams.is_open(r)] for rs in (recs, before)]
            for r, q in zip(*opens):
                true.setdefault(u(r, 16, 4), u(q, 8, 8) // DAY_NS)
            for x in findings(d, recs):
                a = x.acc - 1
                assert text.ledger(a).opening_day == x.day - text.START_DAY + 2 and by_end.ledger(a).opening_day == x.last - text.START_DAY + 2
                z = by_message.statement(a, 0)
                held, end, message = (closes_after(day, x.cycle) for day in (x.day, x.last, x.stated))
                assert held <= end
                owed = z.closing_day == message and abs(z.new_balance) > 100
                whole = all(t in ticks for t in range(max(text.START_NS, (read[x.acc] // DAY_NS) * DAY_NS), x.S, DAY_NS) if t > read[x.acc])
                seen['accounts'] += 1
                for reading, first_day in ('held day', held), ('last day', end):
                    late = first_day > message
                    seen[reading + ': first statement left out'] += late
                    seen[reading + ': left out, and owed for a balance'] += late and owed
                    seen[reading + ': left out with no TICK of a midnight missing'] += late and whole
                    seen[reading + ': left out for a message of a day before its window'] += late and x.stated < x.begun
                    if late:
                        latest[reading] = max(latest.get(reading, (0,)), (first_day - x.stated, name, x.acc))
                late = end > message
                seen['last day: left out by the finding step itself'] += late and message < x.S // DAY_NS
                seen['last day: left out and owed, kept by the held day'] += late and owed and held == message
                seen['held day: a statement that the last day does not give'] += held < end
                seen['held day: more late fees than by the last day'] += fees(text, a) > fees(by_end, a)
                seen['held day: fewer late fees than by the last day'] += fees(text, a) < fees(by_end, a)
                right = closes_after(min(x.last, max(true[x.acc], x.begun)), x.cycle)
                seen['held day: a statement that the right date does not give'] += held < right
                seen['held day: a statement left out that the right date gives'] += held > right
                seen['last day: a statement left out that the right date gives'] += end > right
                seen['day of the message: a statement that the right date does not give'] += message < closes_after(true[x.acc], x.cycle)
                seen['day of the message: a statement left out that the right date gives'] += message > closes_after(true[x.acc], x.cycle)
                seen['message of a day after its window'] += x.stated > x.last
                seen['message of a day before its window'] += x.stated < x.begun
                seen['day of the message: first statement later than by the held day'] += message > held
                seen['day of the message: a statement for a day before the window'] += message < x.begun
        print(what, *(f'{v:6} {k}' for k, v in sorted(seen.items())), sep='\n')
        print('latest first closing day of those left out, in days after the day of the message:', latest)
    for hours in (0, 1, 24, 72):
        lost, pairs_ = shares(hours)
        print(f'{hours:3} hourly TICKs missing after the opening, by the last day of the window: {100 * lost / pairs_:.2f} % of the pairs of opening minute and cycle day')
    return True


def costs(n, first=0):
    seen = collections.Counter()
    for name, d, recs in pool(n, first, dated=False):
        if d['R'] < 18:
            continue
        place = dict(openings_streams.PLACES) if name.startswith('mixed') else {}
        added = [(x, closes_after(x.day, x.cycle)) for x in findings(d, recs) if closes_after(x.day, x.cycle) < closes_after(x.last, x.cycle)]
        seen['first statements added'] += len(added)
        for x, day in added:
            if x.acc in place:
                seen['added, of an opening with a known place'] += 1
                seen['added for the day of the opening'] += day == place[x.acc] // DAY_NS
                seen['added for a day before the opening'] += day < place[x.acc] // DAY_NS
        if not added:
            continue
        m, cut, booked, window = new_a(d), {}, collections.defaultdict(list), []
        for r in recs:                                      # what each step books, by account and by the day of the record
            h = u(r, 16, 4)
            app = r[22] == 1 and m.P0 <= h < m.P0 + m.A * m.N
            was = m.slot(h).clearing_amount if app else 0
            did = m.push(r)
            if app and m.slot(h).clearing_amount != was:
                window.append(((h - m.P0) // m.N, u(r, 8, 8) // DAY_NS, m.slot(h).clearing_amount - was))
            elif r[22] == 1 and u(r, 20, 2) == 5 and did == 'applied':
                window.append((h - m.A - 1, u(r, 8, 8) // DAY_NS, -u(r, 24, 8)))
            elif did == 'tick':
                for a, on, x in window:
                    if a not in cut:
                        booked[a].append((on, x))
                window = []
                cut.update((a, 1) for a in range(m.A) if m.ledger(a).cycles_closed)
        for x, day in added:
            z = m.statement(x.acc - 1, 0)
            if z.closing_day != day or abs(z.new_balance) <= 100:
                continue
            all_ = booked[x.acc - 1]
            assert sum(v for _, v in all_) == z.new_balance, (name, x.acc)
            seen['added, with more than $1'] += 1
            seen['added, with more than $1, and $1 or less booked by the closing day'] += abs(sum(v for on, v in all_ if on <= day)) <= 100
    print(*(f'{v:6} {k}' for k, v in sorted(seen.items())), sep='\n')
    return True


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                # the table of planted openings of the proof leaf (proof-design.md 18.4):
    ('C5', 12, None, False, {(3, 30, 2): 14}, 'VO1'),      # example, epoch, earlier epoch, with ingress, (slot, offset, length): value
    ('C5', 12, None, False, {(4, 30, 2): 5}, 'VO1'),
    ('C4', 12, None, False, {(3, 30, 2): 11}, 'VO2'),
    ('C1', 12, None, False, {(3, 30, 2): 0}, 'VO3'),
    ('C5', 13, 12, False, {(3, 30, 2): 11}, 'VO4'),
    ('C5', 13, None, True, {(3, 30, 2): 11}, 'VO5'),
    ('C5', 13, None, False, {(1, 46, 2): 0}, 'VO6'),
    ('C5', 13, None, False, {(2, 46, 2): 5}, 'VO6'),
    ('C5', 13, None, True, {(1, 46, 2): 11}, 'VO7'),
    ('C5', 13, None, False, {(3, 28, 1): 1}, 'INV-013'),
    ('F1', 10, None, False, {(3, 30, 2): 12}, 'INV-013'),
    ('F1', 13, None, False, {(1, 46, 2): 12}, 'INV-013')]


def planted():
    ok = True
    for name, epoch, before, ingress, edits, want in PLANTED:
        d, evs, _ = ex.records(next(s for s in ex.sections() if s.split(':')[0] == name))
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
            m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = [v.split()[0] for v in inv.check(m, old, h if ingress else None)]
        ok &= not right and got == [want]
        print(name, 'epoch', epoch, edits, 'right:', right or 'silent', 'planted:', *got)
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out = []

    def add(name, d, recs):
        runs = [ex.five.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0] == runs[1], name
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        got = ex.records(sec)
        if got and len(got[2]) < 2 and got[0]['DAYS'] < 100:  # a vector is one run without a stop
            add(sec.split(':')[0], got[0], [e[0] for e in got[1]])
    seed = 0
    while len(out) < n:
        name, f = {9: ('regular', openings_streams.regular), 8: ('dated', openings_streams.dated)}.get(seed % 10, ('mixed', openings_streams.make))
        d, recs = f(seed)
        add(f"{name} {seed}", d, recs[:300])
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


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'pairs': pairs, 'fault': fault, 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples, 'costs': lambda: costs(*(arg or [1000])),
          'raised': raised, 'price': lambda: price(*(arg or [1000])), 'planted': planted, 'write': lambda: write(*(arg or [160])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
