"""The part of refunds_check.py that works on the examples, the misreadings, the planted images and the vectors."""
import collections
import json
import os
import sys
import refunds_a
import refunds_b
import refunds_examples as ex
import refunds_invariants as inv
import refunds_streams
from refunds_a import u
from refunds_check import HERE, five, judged, life, new_a, new_b, table  # noqa: F401

ex.refusals(refunds_b)
name_of = lambda sec: sec.split(':')[0]


def examples():
    ok = True
    for name, make in (('refunds_a', new_a), ('refunds_b', new_b)):
        res = [(name_of(s), *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        total = sum(c for _, c, _ in res)
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', total)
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
            if not ex.example(sec[:i] + str(ex.num(sec[i:j]) + 1) + sec[j:], new_a)[1]:
                silent.append((name_of(sec), sec[max(0, i - 40):j]))
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


def dropped():
    """A row of records that is missing changes a value; a row of results that is missing changes the number of values."""
    n, silent = 0, []
    for sec in ex.sections():
        whole = ex.example(sec, new_a)[0]
        lines = sec.split('\n')
        for k, line in enumerate(lines):
            if not ex.re.match(r'\| \d|After the TICK of|`statement\(', line):
                continue
            n += 1
            try:
                count, err = ex.example('\n'.join(lines[:k] + lines[k + 1:]), new_a)
            except AssertionError:                          # the CHECKPOINT after which the process ends is gone
                continue
            if count == whole and not err:
                silent.append((name_of(sec), line[:60]))
    print(n, 'rows left out;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
NEW = "                new = min(rest, second - now_new)\n"
SECOND = "                second = self.g(app, 32, 4) if self.g(app, 51, 1) == c else 0\n"
FIRST = "                first = all_posted - second - (sum(r[2] for r in same) - now_new)\n"
REST = "                rest = x - max(0, min(x, first))            # what the first pot does not take\n"
MARKS = "                    marks |= 1 if all_posted else 2\n"
OVER = "                if sum(r[2] for r in same) + x > all_posted:\n"
PACK = "            struct.pack_into(\"<BBBBII\", self.t, 64 * h + 48, 1, marks, c, 0, (S - 1) // DAY_NS, new)\n"
LEFT = "        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] == v)\n"
ASK = "        self.s(z, 44, 4, max(0, min(printed, left)))\n"
BAL = "            self.add(led, 0, 8, -x)\n"
CALL = "        if h == self.approval(a, self.p.n - 1):\n            self.credit(a, led, c)\n"
RESET = "        if d and was != c:\n            self.s(h, 32, 4, 0)\n"
KEEP = "        self.s(h, 51, 1, c if d else was)\n"
FREE = "        if self.g(h, 0, 1) == 0:\n"
PUT = "            struct.pack_into(\"<IIIII\", self.t, 64 * h, 1, app, val, (ts - self.open_ns) // NS, merchant)\n"
LATE = "        late = c and self.g(self.stmt(a, c - 1), 32, 4) < self.p.start_day + self.g(0, 20, 4)\n"
GOOD = " and not any(rec[80:])):\n"
FROM, TO = "self.open_ns <= ts", "ts < self.end_ns"
SAME = "                same = [r for r in done if r[1] == app]\n"
SEEN = "            if legs:\n                out.append("
ROWS = "    def rows(self, a):\n"
AFTER = """    def tick(self, S):
        steps = self.g(0, 16, 4)
        super().tick(S)
        for a in range(self.p.a if self.R >= 9 and self.g(0, 16, 4) != steps else 0):
            led = self.ledger(a)
            was = self.g(led, 0, 8, True)
            self.credit(a, led, self.g(led, 24, 2))
            self.add(1 + a, 8, 8, was - self.g(led, 0, 8, True))

"""
W = [  # what is misread, then pairs of text of refunds_b.py and text put in its place
    ("newest first: a refund gives back what the current cycle posted before what earlier ones did", (NEW, "                new = max(0, min(x, second - now_new))\n")),
    ("a refund is no reason to ask for less", (ASK, "")),
    ("every refund counts as old", (NEW, "                new = 0\n")),
    ("what is asked for is bounded by what the account owes", (ASK, "        owed = self.g(self.ledger(a), 0, 8, True) + self.g(self.ledger(a), 48, 8)\n        self.s(z, 44, 4, max(0, min(printed, owed)))\n")),
    ("a refund that names no purchase counts as new", ("            new, marks = 0, 4 if late else 0\n", "            new, marks = 0 if app else x, 4 if late else 0\n")),
    ("a refund counts as a payment", (BAL, BAL + "            self.add(led, 48, 8, x)\n")),
    ("a refund is taken off the purchases of the cycle", (BAL, BAL + "            self.add(led, 16, 8, -x)\n")),
    ("a refund counts as a purchase in the number of them", (BAL, BAL + "            self.add(led, 26, 2, 1)\n")),
    ("the balance does not fall below 0", (BAL, "            self.add(led, 0, 8, -min(x, max(0, self.g(led, 0, 8, True))))\n")),
    ("a refund is cut to what was posted", (BAL, "            self.add(led, 0, 8, -(min(x, self.g(app, 56, 4)) if app else x))\n")),
    ("a refund of a purchase never charged is not credited", (BAL, "            self.add(led, 0, 8, -x if not app or self.g(app, 56, 4) else 0)\n")),
    ("last_cycle_posted goes on adding across a cut", (RESET, "")),
    ("last_cycle_posted holds the last posting alone", (RESET, "        if d:\n            self.s(h, 32, 4, 0)\n")),
    ("last_cycle is the cycle of the first posting", (KEEP, "        self.s(h, 51, 1, c if d and not before else was)\n")),
    ("a closed cycle clears last_cycle", (KEEP, "        self.s(h, 51, 1, c if d else 0)\n")),
    ("two refunds can take the same new part", ("                now_new = sum(r[6] for r in same if r[5] == c)\n", "                now_new = 0\n")),
    ("only the refunds of this cycle count as given back", (FIRST, "                first = all_posted - second - (sum(r[2] for r in same if r[5] == c) - now_new)\n")),
    ("nothing earlier is seen as given back", (FIRST, "                first = all_posted - second\n")),
    ("a refund above its purchase is new in full", (NEW, "                new = rest if second else 0\n")),
    ("the excess of a refund counts for nothing", (LEFT, "        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] == v and not r[4] & 1)\n")),
    ("a refund marked NOT_POSTED counts for nothing", (LEFT, "        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] == v and not r[4] & 2)\n")),
    ("a refund of the last window before the due day comes too late", (LEFT, "        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] == v and self.g(r[0], 52, 4) < d)\n")),
    ("refunds of earlier cycles count again", (LEFT, "        left = self.g(z, 16, 8, True) - sum(r[2] - r[6] for r in self.rows(a) if r[3] and r[5] <= v)\n")),
    ("the late fee is bounded by the printed minimum", ("        super().due_test(a, d)\n        self.s(z, 44, 4, printed)\n", "        asked = self.g(z, 44, 4)\n        if self.g(self.ledger(a), 48, 8) < asked:\n            self.s(z, 44, 4, printed)\n            pay = self.g(self.ledger(a), 48, 8)\n            self.s(self.ledger(a), 48, 8, min(pay, printed - 1))\n            super().due_test(a, d)\n            self.s(self.ledger(a), 48, 8, pay)\n        self.s(z, 44, 4, printed)\n")),
    ("the statement is rewritten with what is asked for", ("        self.s(z, 44, 4, printed)\n", "")),
    ("OVER_REFUNDED looks at one refund alone", (OVER, "                if x > all_posted:\n")),
    ("OVER_REFUNDED at equality", (OVER, OVER.replace("> all_posted", ">= all_posted"))),
    ("a purchase never charged is over-refunded", (MARKS, "                    marks |= 1\n")),
    ("AFTER_TEST from the day of the refund", (PACK, "            marks = marks & 3 | (4 if c and self.g(self.stmt(a, c - 1), 32, 4) < (S - 1) // DAY_NS else 0)\n" + PACK)),
    ("AFTER_TEST only when a minimum was missed", (LATE, LATE.replace("late = c and", "late = c and self.g(led, 56, 1) and"))),
    ("credited_day is the day of the TICK", (PACK, PACK.replace("(S - 1)", "S"))),
    ("credited_day is the day of the refund", (PACK, PACK.replace("(S - 1) // DAY_NS", "self.p.start_day - 1 + self.g(h, 12, 4) // 86_400"))),
    ("a refund is credited before the approvals are settled", (CALL, ""), ("        c, before, was =", "        if h == self.approval(a, 0):\n            self.credit(a, led, self.g(led, 24, 2))\n        c, before, was =")),
    ("the last number is credited first", ("        rows = self.rows(a)\n", "        rows = self.rows(a)[::-1]\n")),
    ("a repeated refund is credited again", (FREE, "        if self.g(h, 0, 1) == 0 or self.g(h, 48, 1):\n"), (PUT, PUT + "            self.s(h, 48, 1, 0)\n")),
    ("a repeated refund adds its amount", (FREE, "        if self.g(h, 0, 1) and not self.g(h, 48, 1):\n            self.add(h, 8, 4, val)\n" + FREE)),
    ("the last record with a number counts while it waits", (FREE, "        if self.g(h, 48, 1) == 0:\n")),
    ("a refund needs an open account", (FREE, "        if self.g(h, 0, 1) == 0 and self.g(1 + a, 0, 1):\n")),
    ("a refund raises the open-to-buy at intake", (PUT, PUT + "            self.add(1 + a, 8, 8, val)\n")),
    ("a refund ends the hold of its purchase", (BAL, BAL + "            if app and self.g(app, 48, 1) == 1:\n                self.add(led, 8, 8, -self.g(app, 52, 4))\n                self.s(app, 52, 4, 0)\n                self.s(app, 48, 1, 5)\n")),
    ("a refund lowers what is posted for its purchase", (PACK, PACK + "            if app:\n                self.s(app, 56, 4, max(0, self.g(app, 56, 4) - x))\n")),
    ("a refund gives a place of the request limit back", (PUT, PUT + "            self.s(1 + a, 42, 2, max(0, self.g(1 + a, 42, 2) - 1))\n")),
    ("a refund must name a purchase", (" or app and app not in range(", " or app not in range(")),
    ("another account's purchase can be named", ("app not in range(self.approval(a, 0), self.approval(a + 1, 0))", "app not in range(self.ap0, self.rf)")),
    ("the zero bytes of the payload are not read", (GOOD, "):\n")),
    ("an unnamed refund also uses up what a purchase has left", (SAME, SAME.replace("== app", "in (0, app)"))),
    ("an unnamed refund uses up the new part of a purchase", ("                now_new = sum(r[6] for r in same if r[5] == c)\n", "                now_new = sum(r[6] or (0 if r[1] else r[2]) for r in done if r[1] in (0, app) and r[5] == c)\n")),
    ("refunds are credited after the closed days of the step", (CALL, ""), (ROWS, AFTER + ROWS)),
    ("the crediting ends at the first number that was not used", (SEEN, "            if not legs:\n                break\n" + SEEN)),
    ("OVER_REFUNDED counts only the refunds of the same cycle", (OVER, "                if sum(r[2] for r in same if r[5] == c) + x > all_posted:\n")),
    ("OVER_REFUNDED is set on the earlier refunds as well", (MARKS, MARKS + "                    for r in same if all_posted else ():\n                        self.s(r[0], 49, 1, self.g(r[0], 49, 1) | 1)\n")),
    ("a refund stamped END_NS is accepted", (TO, "ts <= self.end_ns")),
    ("the time of a refund has no lower bound", (FROM, "0 <= ts"), (PUT, PUT.replace("(ts - self.open_ns) // NS", "(ts - self.open_ns) // NS % 2**32"))),
    ("a refund of the day before the range is not accepted", (FROM, "self.start_ns <= ts")),
    ("secondary_value is not read", (" and not sec", "")),
    ("bit 0 of record_flags is not read", ("rec[44] & 1 and ", "")),
    ("the greatest amount is not accepted", ("val < 10**8", "val < 10**8 - 1")),
    ("the issuer of a refund must be that of the account", (GOOD, " and not any(rec[80:]) and rec[78] + 256 * rec[79] == 1 + (int.from_bytes(rec[64:68], 'little') - 1) % self.p.issuers):\n")),
    ("a refund for an account without places goes to the next one", ("acct != a + 1 or", "acct > a + 1 or")),
]
W[-1] = ("a refund beyond the last place takes one of the next account", ("acct != a + 1 or app and app not in range(self.approval(a, 0), self.approval(a + 1, 0))", "acct > a + 1 or app and app not in range(self.ap0, self.rf)"))


def plant(pairs):
    src = open(refunds_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    src = src.replace("// DAY_NS, new)\n", "// DAY_NS, new % 2**32)\n")     # a wrong program may reach a new part below 0
    mod = type(sys)('planted9')
    mod.__file__ = refunds_b.__file__
    sys.modules['planted9'] = mod
    exec(compile(src, 'planted9', 'exec'), mod.__dict__)
    return mod


def misreadings(n=100, first=0, step=1):
    """first, step: every step-th misreading from the one with number first on, to share the work among processes."""
    cases = [refunds_streams.make(s) for s in range(n)]
    missed, silent, secs = 0, [], ex.sections()
    todo = W[first::step]
    for what, *pairs in todo:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        differ = lambda c: life.differ(new_a(c[0]), make(c[0]), c[1]) is not None
        hit, tried = [c for c in cases if differ(c)], len(cases)
        while not hit and tried < 1_000:                    # a rare one: until the first stream that shows it
            hit, tried = [c for c in [refunds_streams.make(tried)] if differ(c)], tried + 1
        found = collections.Counter(v for c in hit[:20] for v in judged(*c, onto=make))
        shown = [name_of(s) for s in secs if ex.example(s, make)[1]]
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {tried}  {what}  (invariants, first {min(20, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(todo) - missed, 'of', len(todo), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images ------------------------------------------------------------------------------------------------
PLANTED = [                                                # the table of planted images of the proof leaf (proof-design.md 19.5):
    ('RF2', 11, None, False, {(17, 52, 4): 21_194}, 'VR1'),  # example, epoch, earlier epoch, with ingress, {(slot, offset, length): value}
    ('RF2', 11, None, False, {(9, 32, 4): 60_001}, 'VR2'),
    ('RF2', 11, None, False, {(17, 49, 1): 2}, 'VR3'),
    ('RF2', 11, None, False, {(17, 49, 1): 4}, 'VR4'),
    ('RF2', 11, None, False, {(18, 0, 1): 1, (18, 8, 4): 1}, 'VR6'),
    ('RF2', 12, 11, False, {(17, 56, 4): 59_999}, 'VR7'),
    ('RF2', 11, None, True, {(17, 12, 4): 901_201}, 'VR8'),
    ('RF2', 11, None, False, {(17, 20, 1): 1}, 'V13'),
    ('RF2', 11, None, False, {(17, 51, 1): 1}, 'V13'),
    ('RF2', 11, None, False, {(9, 36, 1): 1}, 'V13')]
PASSES = [                                                 # wrong tables that every invariant accepts without an earlier image
    ('RF2', 11, {(17, 56, 4): 0}), ('RF2', 11, {(17, 49, 1): 1}), ('RF2', 11, {(17, 52, 4): 21_192}), ('RF2', 11, {(9, 32, 4): 1})]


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
        assert int.from_bytes(m.slot(slot).b[off:off + size], 'little') != v
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
    return right, sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})


def planted():
    ok = True
    for *row, want in PLANTED:
        right, got = image(*row)
        ok &= not right and got == [want]
        print(*row[:2], row[-1], 'right:', right or 'silent', 'planted:', *got)
    for name, epoch, edits in PASSES:
        got = image(name, epoch, None, True, edits)
        ok &= got == ([], [])
        print(name, epoch, edits, 'passes every invariant:', got == ([], []))
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n=110):
    out = []

    def add(name, d, recs):
        runs = [ex.five.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0] == runs[1], name
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        got = ex.records(sec)
        if got:
            add(name_of(sec), got[0], [e[0] for e in got[1]])
    seed = 0
    while len(out) < n:
        d, recs = refunds_streams.regular(seed) if seed % 10 == 9 else refunds_streams.make(seed)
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
