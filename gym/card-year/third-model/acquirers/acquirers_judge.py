"""The part of acquirers_check.py that works on the examples, the misreadings, the planted images and the vectors."""
import collections
import json
import os
import sys
import acquirers_a
import acquirers_b
import acquirers_examples as ex
import acquirers_invariants as inv
import acquirers_streams
from acquirers_a import u
from acquirers_check import HERE, five, judged, life, new_a, new_b

ex.refusals(acquirers_b)
name_of = lambda sec: sec.split(':')[0]


def examples():
    ok = True
    for name, make in (('acquirers_a', new_a), ('acquirers_b', new_b)):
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
ASTRAY = "        astray = bank != merchant % self.q + 1\n"
BARE = '        twin[100:102] = b"\\0\\0"\n'
ROUTE = '        if kind == 2 and astray:\n            struct.pack_into("<H", twin, 78, 0)\n'
CLAIM = "        if kind == 4 and astray or self.party <= dom < self.slots:\n            twin[127] = 1\n"
DEAD = "        if len(self.dlq) > dead:                            # what leaves carries the bytes that arrived\n"
FRESH = "        fresh = kind == 11 and self.rf <= dom < self.party and self.g(dom, 0, 1) == 0\n"
MARK = "            self.s(dom, 2, 1, int(astray))\n"
UNNAMED = "                    if not bank:\n"
NAME = "                        bank = self.g(h, 12, 4) % self.q + 1 if self.g(h, 0, 1) & 1 else self.q + 1\n"
PUT = "                        self.s(h, 40, 2, bank)\n"
ISSUER = "                    out[a % n] -= posted\n"
OWED = "                    out[n + bank - 1] += posted\n"
BACK_I = "                    out[a % n] += x\n"
BACK_A = "                    out[n + self.g(h, 16, 4) % self.q] -= x\n"
RETURN = "        return out\n"
IF = "                if posted:\n"
PARTIES = "        n, out = self.p.issuers, [0] * (self.slots - self.party)\n"
NET = "            net = self.g(h, 8, 8) + now - was\n"
POSITION = "            self.add(h, 0, 8, now - was)\n"
OPEN_DAY = "            if self.g(0, 20, 4) == closed:\n                self.s(h, 8, 8, net)\n"
CLOSE = '                struct.pack_into("<qQI", self.t, 64 * h + 8, 0, net % 2**64, S // DAY_NS - 1)\n'
BEFORE = "        old, steps, closed = self.sums(), self.g(0, 16, 4), self.g(0, 20, 4)\n"
SENT = "        dead, sent = len(self.dlq), len(self.egress)\n"
KEEP = SENT + "        if kind == 4 and not astray:\n            self.__dict__.setdefault('came', {})[dom] = bank\n"
CAME = "self.__dict__.get('came', {}).get(h, 0)"
W = [  # what is misread, then pairs of text of acquirers_b.py and text put in its place
    ("the bank of the last charge is owed", (SENT, KEEP), (NAME, f"                        bank = {CAME} or self.q + 1\n")),
    ("without a record of the request, the bank of the charge is owed", (SENT, KEEP), (NAME, NAME.replace("else self.q + 1", f"else {CAME} or self.q + 1"))),
    ("without a record of the request, bank 1 is owed: the merchant is taken for 0", (NAME, "                        bank = self.g(h, 12, 4) % self.q + 1\n")),
    ("an approval of merchant 0 is taken for one without a record", (NAME, NAME.replace("self.g(h, 0, 1) & 1", "self.g(h, 12, 4)"))),
    ("a declined request that is charged is owed to nobody", (NAME, NAME.replace("self.g(h, 0, 1) & 1", "self.g(h, 0, 1) & 1 and self.g(h, 48, 1) != 3"))),
    ("the bank is named anew when the record comes later", (UNNAMED, "                    if not bank or bank == self.q + 1:\n")),
    ("each part is owed to the bank that sent it", (SENT, KEEP), (UNNAMED, f"                    if not bank or {CAME} and bank != {CAME}:\n"), (NAME, f"                        bank = {CAME} or self.q + 1\n")),
    ("the bank is named with the record, before anything is posted", (IF, "                if posted or self.g(h, 0, 1) & 1:\n")),
    ("bank m mod Q, without the 1", (ASTRAY, ASTRAY.replace("% self.q + 1", "% self.q")), (NAME, NAME.replace("% self.q + 1 if", "% self.q or self.q; bank = bank if"))),
    ("a charge from the wrong bank is posted, and the merchant's bank is owed", (CLAIM, "        if self.party <= dom < self.slots:\n            twin[127] = 1\n")),
    ("a charge from bank 0 is an old record and is posted", (CLAIM, CLAIM.replace("astray or", "astray and bank or"))),
    ("a charge from the wrong bank vanishes without a dead letter", (DEAD, "        if len(self.dlq) > dead and kind == 4 and astray:\n            self.dlq.pop()\n" + DEAD.replace("if", "elif", 1))),
    ("a charge from the wrong bank takes the part", (DEAD, "        if kind == 4 and astray and len(self.dlq) > dead and self.ap0 <= dom < self.rf and rec[80] < 32:\n            self.s(dom, 24, 4, self.g(dom, 24, 4) | 1 << rec[80])\n" + DEAD)),
    ("a charge from the wrong bank releases the hold", (DEAD, "        if kind == 4 and astray and len(self.dlq) > dead and self.ap0 <= dom < self.rf and self.g(dom, 48, 1) == 1:\n            self.add(self.ledger((dom - self.ap0) // self.p.n), 8, 8, -self.g(dom, 52, 4))\n            self.s(dom, 52, 4, 0)\n            self.s(dom, 48, 1, 4)\n" + DEAD)),
    ("a charge that names another merchant than the approval is refused", (CLAIM, CLAIM.replace("if kind == 4 and astray", "if kind == 4 and (astray or self.ap0 <= dom < self.rf and self.g(dom, 0, 1) & 1 and self.g(dom, 12, 4) != merchant)"))),
    ("a request through the wrong bank is answered as any other", (ROUTE, "")),
    ("a request through the wrong bank is a dead letter", (CLAIM, CLAIM.replace("kind == 4", "kind in (2, 4)"))),
    ("a request through the wrong bank does not count toward the limit", (ROUTE, ROUTE + "        word = self.g(rec[64], 40, 6) if kind == 2 and astray and rec[64] <= self.p.a else None\n"), (DEAD, "        if word is not None and len(self.dlq) == dead:\n            self.s(rec[64], 40, 6, word)\n" + DEAD)),
    ("a request through the wrong bank leaves its number free", (ROUTE, ROUTE + "        if kind == 2 and astray and 0 < dom <= self.p.a:\n            word = self.g(dom, 16, 8)\n"), (DEAD, "        if kind == 2 and astray and len(self.dlq) == dead:\n            self.s(dom, 16, 8, word)\n" + DEAD)),
    ("an AUTH_RECORD through the wrong bank is a dead letter", (CLAIM, CLAIM.replace("kind == 4", "kind in (3, 4)"))),
    ("a reversal through the wrong bank is a dead letter", (CLAIM, CLAIM.replace("kind == 4", "kind in (4, 8)"))),
    ("a refund from the wrong bank is a dead letter", (CLAIM, CLAIM.replace("kind == 4", "kind in (4, 11)"))),
    ("a refund from the wrong bank is not marked", (MARK, "            pass\n")),
    ("a repeat from the wrong bank sets the mark", (FRESH, FRESH.replace(" and self.g(dom, 0, 1) == 0", "")), (MARK, "            self.s(dom, 2, 1, int(astray) | self.g(dom, 2, 1))\n")),
    ("a repeat from the right bank takes the mark away", (FRESH, FRESH.replace(" and self.g(dom, 0, 1) == 0", "")), (MARK, "            self.s(dom, 2, 1, int(astray) & self.g(dom, 2, 1) if self.g(dom, 48, 1) else int(astray))\n")),
    ("a refund that names another merchant than its purchase is marked", (MARK, "            app = self.g(dom, 4, 4)\n            self.s(dom, 2, 1, int(astray or app and self.g(app, 0, 1) & 1 and self.g(app, 12, 4) != merchant))\n")),
    ("a marked refund is credited and not booked", (BACK_I, "                    x = 0 if self.g(h, 2, 1) else x\n" + BACK_I)),
    ("a refund from the wrong bank is booked to its sender", (SENT, SENT + "        if kind == 11 and dom not in self.__dict__.setdefault('from', {}):\n            self.__dict__['from'][dom] = bank\n"), (BACK_A, "                    b = self.__dict__.get('from', {}).get(h, 0)\n                    out[n + (b - 1 if 1 <= b <= self.q else self.g(h, 16, 4) % self.q)] -= x\n")),
    ("a refund is booked to the bank of its purchase", (BACK_A, "                    app = self.g(h, 4, 4)\n                    out[n + ((self.g(app, 40, 2) if app else 0) or self.g(h, 16, 4) % self.q + 1) - 1] -= x\n")),
    ("a refund moves no position", (BACK_I, ""), (BACK_A, "")),
    ("a refund moves the positions the way a charge does", (BACK_I, BACK_I.replace("+=", "-=")), (BACK_A, BACK_A.replace("-=", "+="))),
    ("a bank gives back no more than it is owed", (RETURN, "        out[n:] = [max(0, x) for x in out[n:]]\n        out[0] -= sum(out)\n" + RETURN)),
    ("the approved amount is owed, not the posted one", (ISSUER, "                    posted = self.g(h, 4, 4) or posted\n" + ISSUER)),
    ("a payment moves the issuer's position", (RETURN, "        for a in range(self.p.a):\n            out[a % n] += self.g(self.ledger(a), 48, 8)\n" + RETURN)),
    ("a late fee moves the issuer's position", (RETURN, "        for a in range(self.p.a):\n            out[a % n] -= self.g(self.ledger(a), 58, 2)\n" + RETURN)),
    ("one issuer owes for all accounts", (ISSUER, ISSUER.replace("a % n", "0")), (BACK_I, BACK_I.replace("a % n", "0"))),
    ("the acquirers stand before the issuers", (RETURN, "        out = out[n:] + out[:n]\n" + RETURN)),
    ("the unassigned bank is the last acquirer", (OWED, "                    out[n + min(bank, self.q) - 1] += posted\n")),
    ("two charges of one step exchange their banks", (PARTIES, PARTIES + "        two = []\n"), (PUT, PUT + "                        two.append(h)\n"), (RETURN, "        if len(two) > 1:\n            p, q = two[0], two[-1]\n            b, c, x, y = self.g(p, 40, 2), self.g(q, 40, 2), self.g(p, 56, 4), self.g(q, 56, 4)\n            self.s(p, 40, 2, c), self.s(q, 40, 2, b)\n            out[n + b - 1] += y - x\n            out[n + c - 1] += x - y\n" + RETURN)),
    ("two charges of one step are booked crosswise under the right names", (PARTIES, PARTIES + "        two = []\n"), (PUT, PUT + "                        two.append(h)\n"), (RETURN, "        if len(two) > 1:\n            p, q = two[0], two[-1]\n            b, c, x, y = self.g(p, 40, 2), self.g(q, 40, 2), self.g(p, 56, 4), self.g(q, 56, 4)\n            out[n + b - 1] += y - x\n            out[n + c - 1] += x - y\n" + RETURN)),
    ("the day closes before the step posts", (CLOSE, '                struct.pack_into("<qQI", self.t, 64 * h + 8, now - was, self.g(h, 8, 8), S // DAY_NS - 1)\n')),
    ("the net of the day is not set back", (CLOSE, CLOSE.replace("8, 0, net", "8, self.g(h, 8, 8, True) + now - was, net"))),
    ("last_net adds up the days", (CLOSE, CLOSE.replace("net % 2**64", "(net + self.g(h, 16, 8)) % 2**64"))),
    ("last_net and last_day are left alone on a day without postings", (CLOSE, "                if net % 2**64:\n    " + CLOSE)),
    ("last_day is the day of the TICK", (CLOSE, CLOSE.replace("DAY_NS - 1", "DAY_NS"))),
    ("last_day is the first of the days that a step closes", (CLOSE, CLOSE.replace("S // DAY_NS - 1", "self.p.start_day + closed"))),
    ("the position starts again each day", (CLOSE, CLOSE + "                self.s(h, 0, 8, 0)\n")),
    ("a refund can be put on a bank's slot", (CLAIM, "        if kind == 4 and astray:\n            twin[127] = 1\n")),
    ("the number of a bank is read as one byte", (ASTRAY, "        astray = (bank ^ merchant % self.q + 1) & 255 != 0\n")),
    ("the bank of an approval is kept in one byte", (PUT, "                        self.s(h, 40, 2, bank & 255)\n")),
    ("the number of a merchant is read as two bytes", (ASTRAY, ASTRAY.replace("merchant", "merchant % 65_536")), (NAME, NAME.replace("self.g(h, 12, 4)", "self.g(h, 12, 2)")), (BACK_A, BACK_A.replace("16, 4", "16, 2"))),
    ("a refund is booked up to what its purchase has posted", (BACK_I, "                    app = self.g(h, 4, 4)\n                    x = min(x, self.g(app, 56, 4)) if app else x\n" + BACK_I)),
    ("a request through the wrong bank is refused only while the account owes nothing", (ROUTE, ROUTE.replace("astray:", "astray and not (0 < dom <= self.p.a and self.g(dom + self.p.a, 0, 8)):"))),
    ("the bytes behind the number are not read", (BARE, '        twin[100:104] = b"\\0\\0\\0\\0"\n')),
]


def plant(pairs):
    src = open(acquirers_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted19')
    mod.__file__ = acquirers_b.__file__
    sys.modules['planted19'] = mod
    exec(compile(src, 'planted19', 'exec'), mod.__dict__)
    return mod


def misreadings(n=60, first=0, step=1):
    """first, step: every step-th misreading from the one with number first on, to share the work among processes."""
    cases = [acquirers_streams.make(s) for s in range(n)]
    missed, silent, secs = 0, [], ex.sections()
    todo = W[first::step]
    for what, *pairs in todo:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        differ = lambda c: life.differ(new_a(c[0]), make(c[0]), c[1]) is not None
        hit, tried = [c for c in cases if differ(c)], len(cases)
        while not hit and tried < 1_000:                    # a rare one: until the first stream that shows it
            hit, tried = [c for c in [acquirers_streams.make(tried)] if differ(c)], tried + 1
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
# the table of planted images of the proof leaf: example, epoch, earlier epoch, with ingress, {(slot, offset, length): value}
def both(slots, values, fields=((0, 8), (16, 8))):
    """Of each slot one value, in every field: (offset, length)."""
    return {(h, o, n): x % 2**(8 * n) for h, x in zip(slots, values) for o, n in fields}


DAY, LAST = ((8, 8),), ((16, 8),)
PLANTED = [
    ('RQ3', 3, None, False, {(9, 40, 2): 3}, 'VQ1'),
    ('RQ1', 2, None, False, {(9, 40, 2): 0}, 'VQ1 VQ3'),
    ('RQ1', 2, None, False, {(9, 40, 2): 5}, 'VQ1 VQ3'),
    ('RQ2', 2, None, False, {(9, 40, 2): 2, (11, 40, 2): 3}, 'VQ2'),
    ('RQ42', 2, None, False, {(11, 40, 2): 1, **both((29, 729), (2_000, 0))}, 'VQ2'),
    ('RQ1', 2, None, False, {(9, 40, 2): 4, **both((31, 32), (0, 10_000))}, 'VQ2'),
    ('RQ2', 2, None, False, both((29, 30), (4_000, 17_000)), 'VQ3'),
    ('RQ20', 6, None, False, both((29, 30), (-5_000, 0)), 'VQ3'),
    ('RQ13', 3, None, False, {(32, 0, 8): 10_001}, 'VQ3 VQ5'),
    ('RQ2', 2, None, False, both((25, 26), (-4_000, -27_000)), 'VQ4'),
    ('RQ20', 6, None, False, both((25, 26), (0, 5_000)), 'VQ4'),
    ('RQ16', 11, None, False, both((31,), (1,), DAY), 'VQ5'),
    ('RQ1', 3, None, False, both((31,), (1,), LAST), 'VQ5'),
    ('RQ1', 2, None, False, {(31, 24, 4): 21_185}, 'VQ6'),
    ('RQ28', 2, None, False, {(31, 24, 4): 21_183}, 'VQ6'),
    ('RQ28', 2, None, False, both((25, 31), (-1, 1), LAST), 'VQ6'),
    ('RQ28', 2, None, False, both((25, 31), (0, 0), DAY), 'VQ6'),
    ('RQ1', 2, None, False, both((25, 31), (0, 0), LAST), 'VQ6'),
    ('RQ1', 2, None, False, {**both((25, 31), (0, 0), LAST), **both((25, 31), (-10_000, 10_000), DAY)}, 'VQ6'),
    ('RQ13', 3, 2, False, {(9, 40, 2): 3, **both((31,), (10_000,)), (32, 0, 8): 0, **both((32,), (-6_000,), LAST)}, 'VQ7'),
    ('RQ16', 12, 11, False, {(17, 2, 1): 0}, 'VQ7'),
    ('RQ16', 11, 10, False, both((25, 31), (-1, 1), DAY), 'VQ7'),
    ('RQ16', 11, 10, False, both((25, 31), (-1, 1), LAST), 'VQ7'),
    ('RQ16', 12, 11, False, both((25, 31), (0, 0), LAST), 'VQ7'),
    ('RQ16', 11, None, True, {(17, 2, 1): 0}, 'VQ8'),
    ('RQ17', 11, None, True, {(17, 2, 1): 1}, 'VQ8'),
    ('RQ13', 2, None, True, {(9, 40, 2): 3, **both((31, 32), (6_000, 0))}, 'VQ8'),
    ('RQ1', 2, None, False, {(9, 42, 1): 1}, 'V13'),
    ('RQ1', 2, None, False, {(31, 28, 1): 1}, 'V13'),
    ('RQ1', 2, None, False, {(31, 63, 1): 1}, 'V13'),
    ('RQ16', 11, None, False, {(17, 2, 1): 3}, 'V13'),
    ('RQ16', 11, None, False, {(17, 1, 1): 1}, 'V13'),
    ('RQ16', 11, None, False, {(17, 3, 1): 1}, 'V13'),
    ('RQ1', 2, None, False, {(17, 2, 1): 1}, 'V13 VR1')]
PASSES = [                                                 # wrong tables that every invariant accepts without the records
    ('RQ16', 11, {(17, 2, 1): 0}), ('RQ18', 6, {(25, 16, 8): 0, (31, 16, 8): 0})]
ASKED = [                                                  # right images of RQ28 at epoch 2, judged with a request changed in the ingress
    (9, 'acquirer', 3, 1), (10, 'acquirer', 3, 1), (10, 'issuer', 1, 2)]
PLACE = {'issuer': 78, 'acquirer': 100}


def image(name, epoch, before, ingress, edits, asked=None, mod=inv):
    """The names of the invariants that the example's table at the epoch violates -> (as it is, with the edits).

    asked: (approval slot, field, right, value) of the AUTH_DECIDE that the ingress shows changed."""
    d, evs, _ = ex.records(next(s for s in ex.sections() if name_of(s) == name))
    m, old, n = new_a(d), [], 0
    h, other = mod.History(m), mod.History(m)
    for r, *_ in evs:
        did, told = m.push(r), bytes(r)
        if asked and r[22] == 1 and u(r, 20, 2) == 2 and u(r, 68, 4) == asked[0]:
            assert u(r, PLACE[asked[1]], 2) == asked[2]
            told = bytearray(r)
            told[PLACE[asked[1]]:PLACE[asked[1]] + 2] = asked[3].to_bytes(2, 'little')
            told = acquirers_a.seal(told)
        h.feed(r, did), other.feed(told, did)
        n += r[22] == 0xFF
        if r[22] == 0xFF and n == before:
            old = [mod.snap(m)]
        if n == epoch:
            break
    assert n == epoch
    right = mod.check(m, old, h)
    for (slot, off, size), v in edits.items():
        assert int.from_bytes(m.slot(slot).b[off:off + size], 'little') != v, (name, slot, off)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
    return right, ' '.join(sorted({v.split()[0] for v in mod.check(m, old, other if ingress else None)}))


def planted(mod=inv, out=print):
    ok = True
    for *row, want in PLANTED:
        right, got = image(*row, mod=mod)
        ok &= not right and got == want
        out(*row[:2], row[-1], 'right:', right or 'silent', 'planted:', got, '' if got == want else 'NOT AS EXPECTED')
    for asked in ASKED:
        right, got = image('RQ28', 2, None, True, {}, asked, mod)
        ok &= not right and got == 'VQ9'
        out('RQ28 2, request', *asked, 'right:', right or 'silent', 'planted:', got)
    for name, epoch, edits in PASSES:
        got = image(name, epoch, None, False, edits, mod=mod)
        ok &= got == ([], '')
        out(name, epoch, edits, 'passes every invariant:', got == ([], ''), got)
    return ok


C = [  # one clause of acquirers_invariants.py taken out at a time: text of it and what is put in its place
    ("(bank != 0) == (q.posted != 0) and ", ""), ("(bank != 0) == (q.posted != 0)", "(bank == 0 or q.posted != 0)"), ("(bank != 0) == (q.posted != 0)", "(bank != 0 or q.posted == 0)"),
    (" and bank <= m.Q + 1, 'VQ1'", ", 'VQ1'"), ("q.legs & 1 and bank == m.bank_of", "bank == m.bank_of"), ("q.legs & 1 and bank == m.bank_of(q.merchant)", "q.legs & 1"),
    ("need(q.flags & NO_APPROVAL, 'VQ2', h)", "pass"), ("range(1, m.Q + 2)", "range(1, m.Q + 1)"), ("owed[m.bank_of(r.merchant)] -= r.refund_amount", "pass"),
    ("claims[i] += r.refund_amount", "pass"), ("claims[i] -= q.posted", "pass"), ("position == owed[q], 'VQ3'", "position is not None, 'VQ3'"), ("position == claims[i], 'VQ4'", "position is not None, 'VQ4'"),
    ("'position', 'day_net', 'last_net':", "'day_net', 'last_net':"), ("'position', 'day_net', 'last_net':", "'position', 'last_net':"), ("'position', 'day_net', 'last_net':", "'position', 'day_net':"),
    ("closed - 1 if closed else 0)", "closed - 1 if closed else p.last_day)"), ("(m.START_DAY + closed - 1 if closed else 0)", "(p.last_day if closed else 0)"), (" and (closed or not p.last_net)", ""),
    ("need(closed or p.day_net == p.position, 'VQ6', h)", "pass"), ("need(closed != 1 or p.position == p.last_net + p.day_net, 'VQ6', h)", "pass"),
    ("need(not closed or m.slot(0).last_settle_ns % (86_400 * 10**9) or not p.day_net, 'VQ6', h)", "pass"),
    ("need(old[1][h] in (0, bank), 'VQ7', h)", "pass"), ("need(not old[1][h][0] or old[1][h][1] == r.wrong_bank, 'VQ7', h)", "pass"), ("p.position - pos == p.day_net - net and ", ""),
    (" and p.last_net == last, 'VQ7'", ", 'VQ7'"), ("need(p.position - pos == p.last_net - net + p.day_net, 'VQ7', h)", "pass"), ("need(bank == history.bank(h), 'VQ8', h)", "pass"),
    ("need(r.wrong_bank == history.mark.get(h, 0), 'VQ8', h)", "pass"), ("r.wrong_bank == history.mark", "r.wrong_bank >= history.mark"), ("r.wrong_bank == history.mark", "r.wrong_bank <= history.mark"),
    ("need(h not in approved or history.route.get(h), 'VQ9', h)", "pass"), ("right = u(r, 78, 2) == 1 + (h - 1) % self.m.I and ", "right = "),
    (" and u(r, AT, 2) == self.m.bank_of(u(r, 72, 4))\n            self.route", "\n            self.route"), ("auth.decision_log >> 4 * e & 15 == 1", "False"), ("if m.slot(first + n).response == 1", "if False"),
    ("need(r.wrong_bank <= 1, 'V13', h)", "pass"), ("need(not any(p.b[28:]), 'V13', h)", "pass"), ("any(p.b[28:])", "any(p.b[29:])"), ("any(p.b[28:])", "any(p.b[28:63])"), ("wrong_bank *= not m.slots[h].legs", "wrong_bank = 0")]


def clauses():
    """Every clause of the new invariants is tested by an image: taken out of the checker, it changes what is reported."""
    src, silent = open(inv.__file__, encoding='utf-8').read(), []
    for old, put in C:
        assert src.count(old) == 1, (old, src.count(old))
        mod = type(sys)('clause')
        mod.__file__ = inv.__file__
        exec(compile(src.replace(old, put), 'clause', 'exec'), mod.__dict__)
        if planted(mod, lambda *_: None):
            silent.append((old, put))
    print(len(C), 'clauses taken out;', len(silent), 'not noticed', *silent, sep='\n  ')
    return not silent


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n=100):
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
        regular = seed % 10 == 9
        add(f"{'regular' if regular else 'mixed'} {seed}", *(acquirers_streams.regular if regular else acquirers_streams.make)(seed))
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
