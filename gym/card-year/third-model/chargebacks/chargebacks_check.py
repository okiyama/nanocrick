"""Compares chargebacks_a and chargebacks_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 chargebacks_check.py compare [N [FIRST]]  N streams `make`, N `story`, N `edge`, 2 N `affair`, N // 4 `regular`: the addressed slot after
                                 every data record, the table after every control record, the outputs at the end; the invariants at every
                                 CHECKPOINT; a restart after every barrier, and after 3 of them alone, from the bytes of the table; every
                                 stream without its orders and answers at version 11 beside version 23 (CHARGEBACK-007)
python3 chargebacks_check.py misreadings [N [K M]]  wrong readings planted in chargebacks_b.py (with K and M every M-th from the K-th on):
                                 in how many of the streams each shows, which invariants reject the wrong tables of the first 6, and which
                                 worked examples it breaks; fails when one shows on no stream or breaks no example
python3 chargebacks_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/chargebacks-examples.md
python3 chargebacks_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 chargebacks_check.py planted   wrong values in the table of an example; one invariant has to name them, and no other
python3 chargebacks_check.py write [N], vectors   writes vectors.json from the examples and N streams; both models against it
"""
import collections
import itertools
import json
import os
import random
import re
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import interest_check as eight
import chargebacks_a
import chargebacks_b
import chargebacks_examples as ex
import chargebacks_invariants as inv
import chargebacks_streams as streams
from chargebacks_a import u

life, five, table = eight.life, eight.five, eight.table
NAMES = {**life.NAMES, 'D': 'disputes', 'H': 'chargebacks', 'SEND_DAYS': 'send_days', 'ANSWER_DAYS': 'answer_days', 'TIP_PERCENT': 'tip_percent'}
OWN = 'H', 'SEND_DAYS', 'ANSWER_DAYS', 'TIP_PERCENT'
new_a = lambda d, mod=chargebacks_a: mod.Model(**d)
new_b = lambda d, mod=chargebacks_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
BROKEN = chargebacks_b.Refused, OverflowError, ValueError, IndexError, KeyError, AssertionError, struct.error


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
        yield f'affair {2 * seed}', *streams.affair(2 * seed)
        yield f'mixed {seed}', *streams.make(seed)
        yield f'affair {2 * seed + 1}', *streams.affair(2 * seed + 1)
        yield f'story {seed}', *streams.story(seed)
        yield f'edge {seed}', *streams.edge(seed)
        if seed % 4 == 0:
            yield f'regular {seed}', *streams.regular(seed)


def census(m, seen):
    for a in range(m.A):
        for x in m.exchanges(a):
            seen[f'state {x.state}'] += 1
            seen[f'reason {x.reason}'] += 1
            seen['credits to the cardholder'] += x.credited > 0
            seen['credits with a new part'] += x.new_part > 0
            seen['credits after the test'] += x.marks >> 3 & 1
            seen['late answers'] += x.marks & 1
            seen['answers above the chargeback'] += x.marks >> 1 & 1
            seen['answers for another purchase'] += x.marks >> 2 & 1
            for j in range(3):
                seen[f'left out of a test, place {j}'] += getattr(x, f'left_out_{j}') > 0
        for d in m.disputes(a):
            seen['disputes ended above their verdict'] += d.credited > 0 and d.state != 5 and (d.verdict != 1 or d.credited > d.verdict_amount)
        for n in range(m.N):
            s = m.approval(a, n)
            seen['approvals with an amount not covered'] += s.not_covered > 0
            seen['approvals with a complete final part'] += s.flags >> 6 & 1


def without(m, recs):
    return [r for r in recs if not (r[22] == 1 and (u(r, 20, 2) in (18, 19) or u(r, 16, 4) >= m.X0))]


def bare(m, t):
    """A table of version 23 without the bytes that a posting writes for it on an approval."""
    t = bytearray(t)
    for h in range(m.P0, m.Q0):
        t[64 * h + 32:64 * h + 40] = bytes(8)
        t[64 * h + 51] = 0
        t[64 * h + 50] &= 191
    return bytes(t)


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
            continue
        bad += [(name, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if d['R'] < 23:
            continue
        census(a, seen)
        if name[0] == 'r':
            bad += [(name, 'dead letters')] * bool(a.dlq) + [(name, 'refused', x.state) for z in range(a.A) for x in a.exchanges(z) if x.state > 4 or x.marks & 7]
        for make in (new_a, new_b):
            whole, at = eight.lives(make, d, recs, []), five.d_ok(recs)
            for i in rng.sample(at, min(len(at), 3)):
                seen['restarts alone'] += 1
                if eight.lives(make, d, recs, [i]) != whole:
                    bad.append((name, 'restart', i))
            seen['restarts in a row'] += len(at)
            if eight.lives(make, d, recs, at) != whole:
                bad.append((name, 'restart after every barrier'))
            old, new, plain = make({**{k: v for k, v in d.items() if k not in OWN}, 'R': 11}), make(d), without(a, recs)
            seen['pairs of version 11 and version 23'] += 1
            for i, r in enumerate(plain):
                old.push(r), new.push(r)
                if r[22] == 0xFF or i == len(plain) - 1:
                    s, t = table(old), bare(a, table(new))
                    if (s, old.egress, old.dlq) != (t[:len(s)], new.egress, new.dlq) or any(t[len(s):]):
                        bad.append((name, 'CHARGEBACK-007', i))
                        break
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- the worked examples: chargebacks_examples.py ------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('chargebacks_a', new_a), ('chargebacks_b', new_b)):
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


# -- misreadings ---------------------------------------------------------------------------------------------------------
LOST = "lost = lambda x: x.amount if x.state == WHOLE else x.back if x.state == PART else 0"
CREDIT = "credit = min(b.gone, b.posted - b.claims) - b.back"
LEAST = "x = max(x, min(c.disputed, b.gone - b.back))"
ROOM = "room = b.posted - b.back - b.claims"
SEND = "if first - cause > self.p.send_days:"
BY = "by=day + self.p.answer_days - self.p.start_day"
QUIET = "if x.state == OPEN and x.by == d - self.p.start_day:"
TIP = "tip = legs % 2 == 0 or posted <= stands or 100 * posted <= (100 + self.p.tip_percent) * stands"
MOST = "return max(0 if tip else posted - stands, self.g(h, 36, 4))"
WITHOUT = "if not (legs & 4 or legs & 1 and self.g(h, 49, 1) == 1):"
ENDED = "ended = state == 4 or state in (2, 5) and (self.start - self.open_ns) // NS >= since + 86_400 * self.p.hold_days"
COVER = "if flags & 64 or ended and self.in_arrears(a) and more > self.g(self.auth(a), 8, 8, True):"
OFF = "off = min(max(claimed, p.open_auth), max(0, old)) + b.back_since(i, x.item) - claimed"
OVER = "self.deal(h, credit=credit, new=credit - min(credit, old), marks=x.marks | 8 * tested)"
OWED = "        self.add(led, 0, 8, -credit)\n"
WAITS = "            if c and c.state == 1 and c.item == x.item:\n                return\n"
BOUND = "bounds = [b.posted - sum(y.amount for y in b.deals)]"
OUT = "bounds += [c.credited - mine, b.back - b.gone - b.open_all]"
CAUSE = "cause = (self.open_ns // NS + self.g(x.item, 60, 4) - 1) // 86_400"
FIRST = "if kind == 18 and x.legs % 2 == 0:\n            self.deal(h, legs=x.legs + 1,"
SECOND = "elif kind == 19 and x.legs < 2:\n            self.deal(h, legs=x.legs + 2,"
LEFT = "off += max(o - later, min(o, self.back_since(i, item)))"
AGAIN_ = " and (c in now or c.closed <= i))"
AUTH = "open_auth=sum(x.amount for x in xs if x.state == OPEN and x.reason == 2)"
CAME = "if x.item in done or not (came or x.state == OPEN and x.reason == 2):"

BACK = "given = [k for k, e in self.cases(a).items() if self.R >= 23 and e.verdict == 3 and e.state in (2, 3)]"
SUM = "            more += self.g(h, 32, 4)\n"

W = [  # what is misread, then pairs of text of chargebacks_b.py and text put in its place
    ("the money comes back from the dispute and from the chargeback", (CREDIT, "credit = min(b.gone, b.posted - b.back)")),
    ("silence pays what an open dispute still holds", (CREDIT, CREDIT.replace(" - b.claims", ""))),
    ("silence is an answer", (LOST, LOST.replace("== WHOLE", "in (WHOLE, SILENCE)"))),
    ("a part taken again is the whole", (LOST, LOST.replace("x.back if x.state == PART", "x.amount if x.state == PART"))),
    ("an answer above the chargeback takes what it says", (LOST, LOST.replace("x.amount if x.state == WHOLE", "x.back if x.state == WHOLE"))),
    ("the cardholder is credited when the order goes out", ("            if x.state == OPEN:\n", "            if x.state == OPEN and x.reason == 2:\n                self.add(self.ledger(a), 0, 8, -x.amount)\n            if x.state == OPEN:\n")),
    ("a denied claim leaves the issuer with the money", (LEAST, "x = x")),
    ("a denied claim credits the whole claim once anything was given up", (LEAST, "x = c.disputed if b.gone > b.back else x")),
    ("what silence credited can be claimed again", (ROOM, "room = b.posted - b.back + sum(x.credit for x in b.deals) - b.claims")),
    ("an open chargeback bars a claim", (ROOM, ROOM + " - b.open_all")),
    ("a claim beside an open chargeback is cut to what is in no exchange", (ROOM, ROOM + "\n        room -= b.open_all if b.open_all < room else 0")),
    ("a chargeback for a dispute needs the last day before the one allowed", (SEND, SEND.replace("> self", ">= self"))),
    ("a day more to charge back", (SEND, SEND.replace("days:", "days + 1:"))),
    ("the days to charge back run from the claim", ("cause = self.p.start_day + c.day", "cause = self.p.start_day + c.opened")),
    ("the days to charge back run from the second of the step", (CAUSE, CAUSE.replace(" - 1)", ")"))),
    ("an order is as late as the last day of its step", ("state=self.verdict_on_order(a, x, c, first)", "state=self.verdict_on_order(a, x, c, day)")),
    ("a day less to answer", (QUIET, QUIET.replace("== d", "== d + 1"))),
    ("a day more to answer", (QUIET, QUIET.replace("== d", "== d - 1"))),
    ("the days to answer run from the first day of the step", (BY, BY.replace("day +", "first +", 1))),
    ("the days to answer run from the time on the order", (BY, "by=(self.open_ns // NS + x.sent_s) // 86_400 + self.p.answer_days - self.p.start_day - 1")),
    ("silence ends on the last day of its step", ("self.over(a, h, SILENCE, d, d)", "self.over(a, h, SILENCE, self.hi, d)")),
    ("a tip of exactly the percentage is too much", (TIP, TIP.replace("100 * posted <=", "100 * posted <"))),
    ("only what lies above the tip can be contested", (MOST, MOST.replace("posted - stands", "posted - (100 + self.p.tip_percent) * stands // 100"))),
    ("a reversal does not lower what was approved", ("stands = max(asked - back, 0)", "stands = asked")),
    ("the mark for want of approval decides", (WITHOUT, "if self.g(h, 50, 1) & 1:")),
    ("a reported stand-in approval does not count", (WITHOUT, WITHOUT.replace("legs & 4 or ", ""))),
    ("a stand-in approval without its record is for nothing", (TIP, TIP.replace("legs % 2 == 0 or ", ""))),
    ("every late claim can be contested", (COVER, "if flags & 64 or ended:")),
    ("a late claim that does not fit can be contested", (COVER, COVER.replace("self.in_arrears(a) and ", ""))),
    ("a late claim to an account past due can be contested", (COVER, "if flags & 64 or ended and self.in_arrears(a):")),
    ("a late claim has to leave a cent free", (COVER, COVER.replace("more >", "more >="))),
    ("good standing is the ledger's mark", (COVER, COVER.replace("self.in_arrears(a)", "self.g(led, 56, 1)"))),
    ("an ended approval is late at once", (ENDED, "ended = state in (2, 4, 5)")),
    ("only an expired approval can be late", (ENDED, "ended = state == 4")),
    ("the term has to be over by a second", (ENDED, ENDED.replace(">= since", "> since"))),
    ("a part after the final one is no ground", (COVER, COVER.replace("flags & 64 or ", ""))),
    ("every part posted after the final one is a ground", ("if self.g(h, 0, 1) & 8 and parts == 2**parts.bit_length() - 1:", "if self.g(h, 0, 1) & 8:")),
    ("the final part itself is a ground", ("state, flags, posted, since, cycle = (", "flags = 0\n        state, _, posted, since, cycle = ("), ("        if flags & 64 or", "        flags = 64 * (self.g(h, 0, 1) >> 3 & 1)\n        if flags & 64 or")),
    ("an order does not wait for its dispute", (WAITS, "")),
    ("an order whose dispute lapsed is judged by the next step", ("            if x.state == NONE and x.legs & 1:\n", "            if False:\n")),
    ("an order for a dispute may ask for more than it credited", (OUT, OUT.replace("c.credited - mine, ", ""))),
    ("money that the issuer holds can be charged back again", (OUT, OUT.replace(", b.back - b.gone - b.open_all", ""))),
    ("what was taken again can be charged back again", (BOUND, "bounds = [b.posted - sum(y.amount for y in b.deals if y.state != WHOLE)]"),
     ("mine = sum(y.amount for y in b.deals if (y.reason, y.case) == (x.reason, x.case))", "mine = sum(y.amount for y in b.deals if (y.reason, y.case) == (x.reason, x.case) and y.state != WHOLE)")),
    ("each ground has the whole purchase", (BOUND, "bounds = [b.posted]")),
    ("an order that is too large is cut to what is left", ("return MUCH if x.amount > min(bounds) else OPEN", "return OPEN if min(bounds) > 0 else MUCH")),
    ("a refused order uses up its amount", ("if 0 < x.state < NO_RIGHT and x.item == item]", "if 0 < x.state and x.item == item]")),
    ("a second order replaces the first", (FIRST, "if kind == 18 and not x.state:\n            self.deal(h, legs=x.legs | 1,")),
    ("a second answer replaces the first", (SECOND, "elif kind == 19:\n            self.deal(h, legs=x.legs | 2,")),
    ("an answer before its order is dropped", (SECOND, SECOND.replace("x.legs < 2", "x.legs == 1"))),
    ("an answer for another purchase counts", ("            if x.other != x.item:\n", "            if False:\n")),
    ("an answer after the last day still takes the money", ("            elif x.state == SILENCE:\n", "            elif False:\n")),
    ("the contested amount is asked for on the due day", (OFF, "off = b.back_since(i, x.item)")),
    ("all that is contested is left out, on the statement or not", (OFF, OFF.replace("min(max(claimed, p.open_auth), max(0, old))", "max(claimed, p.open_auth)"))),
    ("contested and disputed money is withheld twice", (OFF, OFF.replace("max(claimed, p.open_auth)", "claimed + p.open_auth"))),
    ("a chargeback for a dispute is withheld as well", (AUTH, AUTH.replace(" and x.reason == 2", "")), (CAME, CAME.replace(" and x.reason == 2", ""))),
    ("a later dispute credit comes off beside what was left out", (LEFT, "off += o")),
    ("what a claim made after the due day took is not added again", (AGAIN_, ")")),
    ("a credit after the due day counts for it", (OVER, OVER.replace(" | 8 * tested", ""))),
    ("the credit in silence is a payment", (OWED, OWED + "        self.add(led, 48, 8, credit)\n")),
    ("all of the credit is old", (OVER, OVER.replace("credit - min(credit, old)", "0"))),
    ("the newest part comes back first", (OVER, OVER.replace("credit - min(credit, old)", "min(credit, max(0, b.fresh - b.back_new))"))),
    ("a contested amount bears no interest", ("- self.off_sum(a, q)[not charged]\n", "- self.off_sum(a, q)[not charged] - charged * sum(y.amount for y in self.deals(a).values() if y.state == OPEN and y.reason == 2)\n")),
    ("an order for want of approval may name a dispute", ("rec[76] == 2 and case == 0 or", "rec[76] == 2 or")),
    ("a place beyond the last of the account is the next account's", ("account != a + 1 or ", "")),
    ("50 days to answer are not allowed", ("p.answer_days <= 50", "p.answer_days < 50")),
    ("a withdrawn claim that credited a part bars the same claim", (BACK, "given = []")),
    ("what a withdrawn claim did not credit goes on being set aside", ("given_back = lambda c: c.verdict == 3 and c.state == 3", "given_back = lambda c: False")),
    ("good standing on the due day is that of the ledger", ("32, 4) >= self.lo:", "32, 4) > self.lo:")),
    ("only the last posting of a cycle is kept", (SUM, "            pass\n")),
    ("an answer at the end of the range is taken", ("< self.end_ns:", "<= self.end_ns:")),
]


def plant(pairs):
    src = open(chargebacks_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted23')
    mod.__file__ = chargebacks_b.__file__
    sys.modules['planted23'] = mod
    kept = chargebacks_b.eleven.Kept                        # a planted module puts its own kept book in the place of model B's
    chargebacks_b.eleven.Kept = chargebacks_b.Kept.__mro__[1]    # and stands on version 11's
    exec(compile(src, 'planted23', 'exec'), mod.__dict__)
    mod.own, chargebacks_b.eleven.Kept = mod.Kept, kept
    return mod


def planted_card(mod):
    """The planted model; its book is in place while it takes a record, and model B's at every other time."""
    def make(d):
        card, base = new_b(d, mod), chargebacks_b.eleven
        inner = card.push

        def push(r):
            kept, base.Kept = base.Kept, mod.own
            try:
                return inner(r)
            finally:
                base.Kept = kept
        card.push = push
        return card
    return make


def shows(make, d, recs):
    try:
        return life.differ(new_a(d), make(d), recs) is not None
    except BROKEN:
        return True


def misreadings(n, part=0, of=1):
    missed, silent = 0, []
    cases = [c[1:] for c in pool(n) if c[1]['R'] == 23]
    same = planted_card(plant([]))                          # the harness itself: a plant that changes nothing shows nowhere
    assert not any(shows(same, *c) for c in cases) and not any(ex.example(s, same)[1] for s in ex.sections())
    for what, *pairs in W[part::of]:
        make = planted_card(plant(pairs))
        hit = [c for c in cases if shows(make, *c)]
        tried = len(cases)
        if not hit:                                         # a rare one: further streams, up to the first that shows it
            for _, d, recs in itertools.islice(pool(12 * n, n), None):
                tried += 1
                if d['R'] == 23 and shows(make, d, recs):
                    hit.append((d, recs))
                    break
        found = collections.Counter()
        for c in sorted(hit, key=lambda c: len(c[1]))[:6]:
            try:
                found.update(judged(*c, onto=make))
            except BROKEN:
                found['no table'] += 1
        ex.RUNS.clear()
        shown = []
        for s in ex.sections():
            try:
                bad = ex.example(s, make)[1]
            except BROKEN:
                bad = True
            if bad:
                shown.append(s.split(':')[0])
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {tried}  {what}  (invariants, first {min(6, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print('nothing changed: shown nowhere;', len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images: the table of proof-design.md section 20.4 ---------------------------------------------------------------
X, L, S0, P0, U = 'x0', 'l0', 's0', 'p0', 'a0'              # chargeback 0, LEDGER, S0, purchase 0 and AUTH of account 0
PLANTED = [                                                 # example, barrier, earlier barrier, with its ingress, edits, what is named
    ('RB1', '5 Feb', None, False, {(X, 'state'): 9}, 'VB1'),
    ('RB6', '5 Feb', None, False, {(X, 'marks'): 16}, 'VB1'),
    ('RB1', '6 Jan', None, False, {(X, 'answer_by'): 3}, 'VB2'),
    ('RB1', '5 Feb', None, False, {(X, 'ended_day'): 33}, 'VB2'),
    ('RB1', '6 Jan', None, False, {(X, 'answer_by'): 35}, 'VB2'),
    ('RB1', '7 Jan', None, True, {(X, 'answer_by'): 35}, 'VB7'),
    ('RB1', '7 Jan', None, False, {(X, 'answer_by'): 35}, None),
    ('RB1', '6 Jan', None, False, {(X, 'amount'): 60_001}, 'VB3'),
    ('RB4', '5 Feb', None, False, {(X, 'credited'): 59_999, (L, 'posted_balance'): 1, (U, 'open_to_buy'): 99_999_998}, 'VB4'),
    ('RB4', '5 Feb', None, False, {(L, 'posted_balance'): 1, (U, 'open_to_buy'): 99_999_998}, 'INV-002 INV-004'),
    ('RB4', '25 Jan', None, False, {(X, 'left_out_0'): 0, (X, 'left_of_0'): 0}, 'INV-031 VI2'),
    ('RB4', '25 Jan', None, False, {(X, 'left_out_0'): 59_999}, 'INV-031 VI2'),
    ('RB4', '20 Jan', None, False, {(X, 'left_out_0'): 60_000, (X, 'left_of_0'): 1}, 'VB5'),
    ('RB4', '2 Jan', None, False, {(P0, 'not_covered'): 60_001}, 'VB6'),
    ('RB4', '6 Jan', None, True, {(X, 'sent_s'): 1}, 'VB7'),
    ('RB4', '6 Jan', None, False, {(X, 'sent_s'): 1}, None),
    ('RB1', '6 Feb', '5 Feb', False, {(X, 'sent_s'): 1}, 'VB8'),
    ('RB1', '6 Feb', None, False, {(X, 'sent_s'): 1}, None),
    ('RB1', '6 Jan', None, False, {(X, 'state'): 0, (X, 'answer_by'): 0}, 'VB9'),
    ('RB4', '6 Jan', '5 Jan', False, {(X, 'state'): 5, (X, 'answer_by'): 0}, 'VB10'),
    ('RB60', '5 Jan', '4 Jan', False, {(P0, 'not_covered'): 60_000}, 'VB11'),
    ('RB4', '25 Jan', '24 Jan', False, {(X, 'left_out_0'): 59_999}, 'INV-031 VB12 VI2'),
    ('RB59', '13 Jan', '12 Jan', False, {(X, 'new_part'): 30_000}, 'VB13'),
    ('RB62', '4 Jan', '3 Jan', False, {('d0', 'state'): 11, ('d0', 'disputed'): 0, ('d0', 'opened_on'): 0, ('d0', 'resolve_on'): 0, ('d0', 'marks'): 0}, 'VB14'),
    ('RB62', '4 Jan', '3 Jan', False, {('d0', 'disputed'): 19_999}, 'VB15'),
    ('RB38', '11 Feb', None, False, {('d0', 'credited'): 0, ('d0', 'state'): 4, (L, 'posted_balance'): 60_000, (U, 'open_to_buy'): 99_939_999}, 'DV1 VB4'),
]


def planted():
    ok = True
    for name, day, before, ingress, edits, want in PLANTED:
        d, recs, _ = ex.records(ex.named(name[2:]))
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
        was = {}
        for (slot, f), v in edits.items():
            z = dict(x=m.exchanges(0), d=m.disputes(0), l=[m.ledger(0)], a=[m.auth(0)], s=[m.statement(0, 0)], p=[m.approval(0, 0)])[slot[0]][0]
            was[slot, f] = getattr(z, f)
            setattr(z, f, v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        good = not right and got == (want or '').split() and all(was[k] != v for k, v in edits.items())
        ok &= good
        print('' if good else 'WRONG', name, day, {f'{a}.{b}': (was[a, b], v) for (a, b), v in edits.items()}, 'with' if ingress else 'without',
              'ingress; right:', right or 'silent', 'planted:', *(got or ['silent']))
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out, seen = [], collections.Counter()

    def add(name, d, recs, lives=None):
        runs = [ex.play(make, d, recs, lives or [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0][1:] == runs[1][1:], name
        m = new_a(d)
        m.load(runs[0][1], 0)
        if d['R'] >= 23:
            census(m, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        if '| Time | Record |' in sec:
            d, recs, lives = ex.records(sec)
            if all(isinstance(r, bytes) for r in recs):     # a reported stand-in approval has no record yet
                add(sec.split(':')[0], d, recs, lives)
    found = []
    for name, d, recs in pool(4 * n):                       # the short streams that reach the most, a third of each kind of stream
        if d['R'] < 23 or len(recs) > 700:
            continue
        m, c = new_a(d), collections.Counter()
        for r in recs:
            m.push(r)
        census(m, c)
        found.append((-len([k for k in c if c[k]]), len(found), name, d, recs))
    found.sort(key=lambda r: r[:2])
    taken = collections.Counter()
    for _, _, name, d, recs in found:
        kind = name.split()[0]
        if taken[kind] < (n + 2) // 3:
            taken[kind] += 1
            add(name, d, recs)
    about = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The state is the '
             'one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. Synthetic data.')
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(about) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors', dict(taken), *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            if {**v, **five.pack(ex.play(make, d, recs, [(d['R'], None)]), recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [100])), 'examples': examples, 'raised': raised,
          'misreadings': lambda: misreadings(*(arg or [12])), 'planted': planted, 'write': lambda: write(*(arg or [40])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
