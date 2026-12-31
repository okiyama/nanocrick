"""Compares entry_a and entry_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 entry_check.py compare [N [FIRST]]  N streams of entry_streams.py: the addressed slot after every data record, the table
                                 after every control record, egress and dead letters at the end; the invariants of every version
                                 at every CHECKPOINT; on both models a restart at every barrier, each life from the bytes of a
                                 table alone; ENTRY-004 and ENTRY-005 (versions 12 and 20 on one stream); and the same stream
                                 played by version 12, in which every request that got 11 has a wrong issuer instead: it has to
                                 leave the same tables but for that code and the points
python3 entry_check.py misreadings [N [FIRST LAST]]  wrong readings planted in entry_b.py, those from FIRST to before LAST when given: in
                                 how many of N streams each differs, which invariants reject the wrong tables of the first 8, and
                                 which worked examples it breaks; fails when one shows on no stream or breaks no example
python3 entry_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/entry-limits-examples.md
python3 entry_check.py raised    raises every number of the examples' results by one and deletes every row, one at a time
python3 entry_check.py mutants   the rows of the table of mutants (proof-design.md section 30)
python3 entry_check.py planted   images with one field another, and what a checker reports (proof-design.md section 30)
python3 entry_check.py bound     what a claimed number can take between two cycle closes, searched and played
python3 entry_check.py lockout   what a stranger without the key does to the answers of the chip, by requests of one cent, with and without the reach
python3 entry_check.py outages   how often an honest account meets the drop when its requests are lost for some days
python3 entry_check.py orders    every order of the legs of one approval: the amount left under the mark rule and under the one not taken
python3 entry_check.py year      what a merchant who charges everything late can take in a year from a card limited to 100 dollars
python3 entry_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import itertools
import random
import json
import os
import struct
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import tokens_check as twelve                               # the comparison tools of version 12 and of the versions before
import entry_a
import entry_b
import entry_examples as ex
import entry_invariants as inv
import entry_streams as streams
from entry_a import CARD, CLAIMED, DAY_NS, result, u

NAMES = {**twelve.NAMES, **{k: k.lower() for k in ('ENTRY_MAX_SWIPED', 'ENTRY_MAX_KEYED', 'ENTRY_MAX_ON_FILE', 'ENTRY_MAX_ONLINE', 'ENTRY_POINTS')}}
life, five, titled = twelve.life, twelve.five, twelve.ten.titled
table, played, d_ok, lives, state = life.table, five.played, five.d_ok, five.lives, twelve.state
new_a = lambda d, mod=entry_a: mod.Model(**d)
new_b = lambda d, mod=entry_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
OFF = dict(ENTRY_MAX_SWIPED=0, ENTRY_MAX_KEYED=0, ENTRY_MAX_ON_FILE=0, ENTRY_MAX_ONLINE=0, ENTRY_POINTS=0)


def judged(d, recs, onto=None, regular=False, steps=True):
    """Violated lines at every barrier and, with steps, over every record. onto: the table and the egress of this model are judged, with model A's bookkeeping."""
    m, old, bad = new_a(d), [], set()
    h, other = inv.History(m), onto(d) if onto else None
    x = other or m                                          # the model whose bytes are judged
    byte = lambda slot: bytes(x.t[64 * slot:64 * slot + 64]) if other else bytes(m.slot(slot).b)
    for r in recs:
        asked, near = inv.asked(m, r) if m.R == 20 and steps else None, ()
        if asked and 0 <= asked[0] < m.A:
            near = [(asked, 1 + asked[0])]
        elif r[22] == 0xFC and m.R == 20 and steps:
            near = [(None, 1 + a) for a in range(m.A)]
        old_slots = [(who, slot, byte(slot), byte(slot + m.A)[24:26]) for who, slot in near]
        did = m.push(r)
        h.feed(r, did)
        if other:
            other.push(r)
        if not (did.startswith('dead') or did == 'after-end'):
            for who, slot, was, closed in old_slots:
                bad.update(inv.step(m, r, who, was, byte(slot), closed != byte(slot + m.A)[24:26]))
        if r[22] == 0xFF:
            keep, eg = None, m.egress
            if other:
                t, keep = table(other), {k: bytes(s.b) for k, s in m.slots.items()}
                for k in range(m.slot_count):
                    m.slot(k).b[:] = t[64 * k:64 * k + 64]
                m.egress = other.egress
            bad.update(v.split()[0] for v in inv.check(m, old[-3:], h, regular))
            old.append(inv.snap(m, h))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


def older(d):
    return {k: v for k, v in d.items() if not k.startswith('ENTRY')} | {'R': 12}


def without_card(recs):
    """The stream without the numbers of class 3."""
    return [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (2, 3, 12) and u(r, 32, 8) // 10**14 % 10 == CARD)]


def limited(r, m):
    """An in-time claimed request: what the limits look at. A route that is wrong does not matter here."""
    return r[22] == 1 and u(r, 20, 2) == 2 and result(r) == CLAIMED and u(r, 80, 4) <= m.TIMER


def same(d, recs, seen):
    """What the text says of versions 12 and 20 on one stream -> the names of what does not hold."""
    within = lambda recs: [r for r, did in ((r, x.push(r)) for x in [new_a(d)] for r in recs) if did != 'dropped']
    bad, plain = [], within(without_card(recs))             # neither has a number out of reach, which version 12 knows nothing of
    if state(played(new_a, older(d), plain)[0]) != state(played(new_a, {**d, **OFF}, plain)[0]):
        bad.append('ENTRY-004')
    m = new_a(d)
    proven = within([r for r in plain if not limited(r, m)])
    if state(played(new_a, older(d), proven)[0]) != state(played(new_a, d, proven)[0]):
        bad.append('ENTRY-005')
    moved, gone = [], set()
    for r in plain:                                         # a request that got 11 leaves what one without a route leaves
        if m.push(r) == 'code 11':
            gone.add(u(r, 68, 4))
            r = streams.twelve.put(r, 78, b'\xff\xff')
        moved.append(r)
    x = played(new_a, older(d), moved)[0]
    for a in range(m.A):
        s = m.auth(a)
        s.entry_points = 0
        s.decision_log = sum((4 if e == 11 else e) << 4 * i for i in range(16) for e in (s.decision_log >> 4 * i & 15,))
        for n in range(m.N):
            q = m.approval(a, n)
            q.response = 4 if q.response == 11 else q.response
    if table(m) != table(x) or b''.join(m.egress) != b''.join(x.egress):
        bad.append('a request refused with 11 leaves something else than one without a route')
    seen['requests refused with 11 played at version 12 without a route'] += len(gone)
    seen['streams equal at versions 12 and 20, limits off'] += 1
    seen['streams equal at versions 12 and 20, nothing claimed in time'] += 1
    seen['records in those'] += len(proven)
    return bad


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.make(seed)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, v) for v in judged(d, recs, regular=streams.regular(seed))]
        seen['records'] += len(recs)
        seen['barriers'] += len(d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        for make in (new_a, new_b):                         # a restart at every barrier
            stops = d_ok(recs)
            if lives(make, d, recs, [(d['R'], e) for e in stops] + [(d['R'], None)]) != lives(make, d, recs, [(d['R'], None)]):
                bad.append((seed, 'restart at every barrier'))
            seen['restarts'] += len(stops)
        if d['R'] == 20:
            bad += [(seed, v) for v in same(d, recs, seen)]
            m = new_a(d)
            for r in recs:
                left, state_ = [m.auth(z).card_left for z in range(m.A)], m.push(r)
                if state_ in ('code 11', 'code 10', 'dropped'):
                    seen[state_] += 1
                if r[22] == 0xFC and state_ == 'tick':
                    for z in range(m.A):
                        v = m.auth(z).card_left
                        seen['steps that give back'] += v > left[z]
                        seen['steps that take more'] += v < left[z]
                        seen['of these below 0'] += v < 0 and v < left[z]
                        seen['of these at the lowest value'] += v == entry_a.LOWEST and v < left[z]
                        seen['steps that end at the highest value'] += v == entry_a.MOST and v > left[z]
        if (seed + 1 - first) % 100 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    print(n, 'streams from seed', first, ';', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items()) if v), sep='\n')
    return not diffs and not bad


# -- the worked examples: entry_examples.py ----------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('entry_a', new_a), ('entry_b', new_b)):
        res = [(s.split('.')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, *err[:8], sep='\n   ')
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def raised():
    n, silent, gone, kept = ex.raised(new_a)
    print(n, 'numbers and words changed;', len(silent), 'not noticed', silent[:10])
    print(gone, 'rows deleted;', len(kept), 'not noticed', kept[:10])
    return not silent and not kept


# -- misreadings: pairs of text and text put in its place, in entry_b.py ---------------------------------------------------
CEIL = '        if 0 < ceiling < x:\n            return True\n'
LOOK = 'ceiling, used, most = getattr(self.p, CEILINGS[mode]),'
OFFS = '        if not most:\n            return False\n'
NUM = '        if n < known or self.price(x) > most - used:\n            return True\n'
PAY = '        self.s(h, USED, 1, used + self.price(x))\n'
ASKED = 'asked = fresh and not late and self.byte >> 5 == 2 and issuer == 1 + a % self.p.issuers and not self.token_out_of_place(h, rec)'
AFTER = 'OVERRULED = (1, 2, 10)'
RESET = '            if self.g(self.ledger(a), 24, 2) != closed[a]:\n'
ELEVEN = '                self.add(h, 16, 8, 11 - code << 4 * place)\n'
MARKED = '        if self.limits and self.cls == 3 and not legs & 1 and not self.g(h, 56, 4):\n'
FIRST = '                    first.append(amount)                    # an approval that was closed before its answer was known\n'
SECOND = '                second.append(use + taken - use_now)\n'
MOVED = '                if self.g(h, 60, 4) & 7:\n'
WRITTEN = '                    self.s(h, LEFT, 4, min(TOP, max(FLOOR, self.g(h, LEFT, 4) + d)))\n'
KNOWN = 'place, known = n - self.g(h, 2, 2), self.g(h, 36, 2)'
LEAP = '        if self.byte >> 5 > 1 and n - known > 15:           # without a proof nobody leaps over a whole window\n            return\n'
DONE = '        super().decide(rec, a, n, x, issuer)\n        if asked'
STOP = '        if self.g(0, 16, 4) == settled:\n            return\n'
W = [
    ('an amount at the ceiling is refused', (CEIL, CEIL.replace('< x', '<= x'))),
    ('a ceiling of 0 lets nothing pass', (CEIL, CEIL.replace('0 < ', ''))),
    ('there is no ceiling', (CEIL, '')),
    ('the ceilings of keyed and on file are exchanged', ("'entry_max_keyed', 'entry_max_on_file'", "'entry_max_on_file', 'entry_max_keyed'")),
    ('a swiped card has no ceiling', (CEIL, CEIL.replace('x:', 'x and mode > 3:'))),
    ('an online purchase has the ceiling although it was confirmed', (ASKED, ASKED.replace('self.byte >> 5 == 2', '(self.byte >> 5 == 2 or self.byte >> 5 == 1 and rec[84] == 6)'))),
    ('a proven request uses points', (ASKED, ASKED.replace('self.byte >> 5 == 2', 'self.byte >> 5 < 3')), (LOOK, 'ceiling, used, most = getattr(self.p, CEILINGS[mode]) if self.byte >> 5 == 2 else 0,')),
    ('a late request uses points', (ASKED, ASKED.replace('not late and ', ''))),
    ('the limits bind the network when the issuer is late', (ASKED, ASKED.replace('not late and ', '')), (AFTER, 'OVERRULED = (1, 2, 6, 7, 10)')),
    ('only an approved request uses points', (PAY, PAY.replace('self.s(', 'self.paid = (')),
     ('                self.add(h, 16, 8, 11 - code << 4 * place)\n', ELEVEN + '        elif asked and self.p.entry_points and len(self.egress) > sent:\n            self.s(*self.paid)\n')),
    ('a request above its ceiling uses points', (CEIL, CEIL.replace('            return', '            if most and n >= known and used + self.price(x) <= most:\n                self.s(h, USED, 1, used + self.price(x))\n            return'))),
    ('a request that does not fit uses the points up', (NUM, NUM.replace('            return', '            self.s(h, USED, 1, most)\n            return'))),
    ('a request with a number that was passed uses points', (NUM, NUM.replace('            return', '            if used + self.price(x) <= most:\n                self.s(h, USED, 1, used + self.price(x))\n            return'))),
    ('the last point cannot be used', (NUM, NUM.replace('> most - used', '>= most - used'))),
    ('a begun 100 dollars counts in full', ('return x // HUNDRED_DOLLARS + 1', 'return (x + HUNDRED_DOLLARS - 1) // HUNDRED_DOLLARS + 1')),
    ('a request costs only its full 100 dollars', ('return x // HUNDRED_DOLLARS + 1', 'return x // HUNDRED_DOLLARS')),
    ('every request costs one point', ('return x // HUNDRED_DOLLARS + 1', 'return 1')),
    ('the cost is kept in one byte', ('return x // HUNDRED_DOLLARS + 1', 'return (x // HUNDRED_DOLLARS + 1) % 256')),
    ('a number that was passed is no reason', (NUM, NUM.replace('n < known or ', ''))),
    ('a number that was passed is refused although points have no limit', (OFFS, '        if not most:\n            return n < known\n')),
    ('0 points means that none may be used', (OFFS, '')),
    ('the points come back at midnight', (RESET, '            if S // DAY_NS > max(self.start_ns, self.was) // DAY_NS:\n'), ('        settled, accounts', '        self.was = self.g(0, 8, 8)\n        settled, accounts')),
    ('the points come back in every settlement step', (RESET, '            if True:\n')),
    ('the points never come back', (RESET, '            if False:\n')),
    ('the points of all accounts come back when one cycle closes', (RESET, '            if any(self.g(self.ledger(b), 24, 2) != closed[b] for b in accounts):\n')),
    ('the entry limits come before the request limit', (AFTER, 'OVERRULED = (1, 2, 5, 10)')),
    ('the entry limits come before the open account', (AFTER, 'OVERRULED = (1, 2, 3, 10)')),
    ('the entry limits come before the number of the virtual card', (AFTER, 'OVERRULED = (1, 2, 9, 10)')),
    ('the entry limits come after the controls of the virtual card', (AFTER, 'OVERRULED = (1, 2)')),
    ('the entry limits come after the credit', (AFTER, 'OVERRULED = (1, 10)')),
    ('a request refused by the entry limits is not counted by the request limit', (DONE, '        count = self.g(h, 40, 6)\n' + DONE), (ELEVEN, ELEVEN + '                self.s(h, 40, 6, count)\n')),
    ('a request beyond the log uses no points', (ASKED, ASKED.replace('fresh and', 'fresh and place < 16 and'))),
    ('a request to an account that is not open uses no points', (ASKED, ASKED + ' and self.g(h, 0, 1)')),
    ('a virtual card that is not good uses no points', (ASKED, ASKED + ' and (self.cls != 3 or self.g(h, 60, 4) >> 3 & 3 == 1)')),
    ('a token that is not good uses points', (ASKED, ASKED.replace(' and not self.token_out_of_place(h, rec)', ''))),
    ('a request without a route uses points', (ASKED, ASKED.replace(' and issuer == 1 + a % self.p.issuers', ''))),
    ('a request refused by the entry limits uses the virtual card', ('                self.t[h * 64 + 56:h * 64 + 64] = card\n', '')),
    ('a request refused by the entry limits holds credit', ('                self.s(h, 28, 4, money)\n', '')),
    ('the mark says that the request carried any number', (MARKED, MARKED.replace('self.cls == 3', 'self.cls'))),
    ('the mark comes from the request and not from the record leg', (MARKED, '        if self.limits and not legs & 1 and h in getattr(self, "seen_3", ()):\n'),
     ('        super().decide(rec, a, n, x, issuer)\n        if asked', '        if fresh and self.cls == 3:\n            self.seen_3 = {*getattr(self, "seen_3", ()), self.approval(a, n)}\n        super().decide(rec, a, n, x, issuer)\n        if asked')),
    ('the mark stands also when a charge was posted first', (MARKED, MARKED.replace(' and not self.g(h, 56, 4)', ''))),
    ('a charge that has only arrived prevents the mark', (MARKED, MARKED.replace('not legs & 1 and not self.g(h, 56, 4)', 'not legs & 3'))),
    ('confirming takes the amount a second time', ('taken = amount if not state and state_now in (1, 2, 4) and not unapproved else 0', 'taken = 0')),
    ('the amount left stops at 0', ('FLOOR, TOP = -(1 << 31),', 'FLOOR, TOP = 0,')),
    ('the amount left wraps at the lowest value', ('FLOOR, TOP = -(1 << 31),', 'FLOOR, TOP = -(1 << 60),')),
    ('the amount left has no upper stop', ('10**8 - 1\n', '10**10\n')),
    ('the amount left is read without a sign', ('signed or off == LEFT and size == 4 and self.limits and 0 < h <= self.p.a', 'signed')),
    ('nothing comes back when the hold ends', (SECOND, SECOND.replace('use_now)', 'use_now if state_now != 4 or use_now else 0)'))),
    ('nothing comes back after a lower charge', (SECOND, '                second.append(min(0, use + taken - use_now) if state_now == 2 else use + taken - use_now)\n')),
    ('a charge above the approval takes nothing more', (SECOND, '                second.append(max(0, use + taken - use_now) if state_now == 2 and not unapproved else use + taken - use_now)\n')),
    ('a charge after the end of the hold takes nothing', (SECOND, '                second.append(use + taken - use_now if state != 4 else 0)\n')),
    ('a charge for a declined request takes nothing', (SECOND, '                second.append(use + taken - use_now if state_now != 3 else 0)\n')),
    ('an approval that finds its charge posted gives nothing back', (FIRST, '                    pass\n')),
    ('an ended card gets nothing back', (MOVED, '                if self.g(h, 60, 4) & 31 in range(8, 16):\n')),
    ('a single-use card is active again when it gets something back', (WRITTEN, WRITTEN + '                    if d > 0 and self.g(h, 60, 4) & 7 in (5, 7):\n                        self.s(h, 60, 4, self.g(h, 60, 4) & ~24 | 8)\n')),
    ('an account without a virtual card is charged as well', (MOVED, '                if True:\n')),
    ('a request without a proof may have any number', (LEAP, '')),
    ('a leap of sixteen numbers and one is within reach', (LEAP, LEAP.replace('> 15', '> 16'))),
    ('a leap of sixteen numbers is out of reach', (LEAP, LEAP.replace('> 15', '> 14'))),
    ('a late request may have any number', (LEAP, LEAP.replace('> 15', '> 15 and not late')), (KNOWN + '\n', KNOWN + '\n        late = int.from_bytes(rec[80:84], "little") > self.p.standin_timer_ms\n')),
    ('a proven request may not have any number', (LEAP, LEAP.replace('self.byte >> 5 > 1 and ', ''))),
    ('the reach is counted from the start of the window', (LEAP, LEAP.replace('n - known', 'place'))),
    ('the reach is bounded only where points are limited', (LEAP, LEAP.replace('> 15:', '> 15 and self.p.entry_points:'))),
    ('a request out of reach is counted by the request limit', (LEAP, LEAP.replace('            return', '            if self.g(h, 40, 2) > self.g(h, 42, 2):\n                self.add(h, 42, 2, 1)\n            return'))),
    ('a request out of reach uses its points', (LEAP, LEAP.replace('            return', '            if self.p.entry_points >= self.g(h, USED, 1) + self.price(x):\n                self.add(h, USED, 1, self.price(x))\n            return'))),
    ('a request with 11 does not raise the number that the network keeps', (ELEVEN, ELEVEN + '                self.s(h, 36, 2, known)\n')),
    ('a later record leg sets the mark', (MARKED, MARKED.replace('and not legs & 1', 'and self.g(h, 1, 1) < 128'))),
    ('the hold and the charge meet the stops one after the other', (SECOND, '                second += [use + taken, -use_now] if state_now == 2 and not unapproved else [use + taken - use_now]\n')),
    ('nothing moves for an approval that the network gave', (SECOND, '                second.append(use + taken - use_now if answer_now != 6 else 0)\n')),
    ('the card gets its amount back at midnight only', ('            for d in first + second:\n', '            self.kept = getattr(self, "kept", {})\n            whole = self.kept.pop(a, []) + first + second\n            if S % DAY_NS:\n                self.kept[a], whole = whole, []\n            for d in whole:\n')),
]


def planted_module(pairs, cache={}):
    key = repr(pairs)
    if key not in cache:
        src = open(entry_b.__file__, encoding='utf-8').read()
        for a, b in pairs:
            assert src.count(a) == 1, (a, src.count(a))
            src = src.replace(a, b)
        mod = type(sys)('planted_entry_b')
        mod.__file__ = entry_b.__file__
        sys.modules['planted_entry_b'] = mod
        exec(compile(src, 'planted_entry_b', 'exec'), mod.__dict__)
        cache[key] = mod
    return cache[key]


STOPS = (OverflowError, struct.error, AssertionError, ValueError, AttributeError, KeyError)
STEPS = {'VE7', 'VE8', 'VE9'}                              # over one record
WHOLE = ('VE2', 'VE3', 'VE4', 'VE5', 'VE7', 'VE8', 'VE9', *twelve.WHOLE)         # need the ingress, or the egress


def wrong(make, d, recs, right):                            # a planted model that stops is a difference too
    try:
        return state(played(make, d, recs)[0]) != right
    except STOPS:
        return True


def misreadings(n, first=0, last=None):
    cases = [streams.make(s) for s in range(n)]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed, silent = 0, []
    for what, *pairs in W[first:last]:
        make = lambda d, mod=planted_module(pairs): new_b(d, mod)
        hit = [(s, c) for s, (c, r) in enumerate(zip(cases, right)) if wrong(make, *c, r)]
        found = collections.Counter()
        for s, c in hit[:8]:
            try:
                found.update(judged(*c, onto=make, regular=streams.regular(s)))
            except STOPS:
                found['stops'] += 1
        shown = [s.split('.')[0] for s in ex.sections() if ex.wrong(s, make)]
        missed += not hit or not shown
        silent += [what] * (not found)
        one = [k for k in found if k not in WHOLE]
        print(f"{'' if hit and shown else 'MISSED '}{len(hit):5} of {n}  {what}  (invariants, first {min(8, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}{'' if one or not found else ' [none from images alone]'}; "
              f"examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W[first:last]) - missed, 'of', len(W[first:last]), 'misreadings shown by a stream and by an example')
    print(len(silent), 'that no invariant shows:', *silent, sep='\n    ')
    return not missed


def mutants():
    """The rows of the table of mutants in proof-design.md: each misreading, an example it breaks, and whether the invariants miss it.
    They miss it when they say nothing about the wrong tables of any example that it breaks, with the ingress at hand and without VE7
    to VE9. The example is the one that the fewest misreadings break, of those in which the invariants speak if there are any, and else
    of those in which VE7 to VE9 speak. Last comes whether these do."""
    secs = {s.split('.')[0]: s for s in ex.sections()}
    makes = [(what, lambda d, mod=planted_module(pairs): new_b(d, mod)) for what, *pairs in W]
    by = {what: [n for n, s in secs.items() if ex.wrong(s, make)] for what, make in makes}
    load = collections.Counter(n for v in by.values() for n in v)

    def speaks(n, make, steps):
        d, recs = ex.stream(secs[n])
        t = u(recs[-1], 8, 8)
        recs = [r for i, r in enumerate(recs) for r in (r, *[entry_a.CHECKPOINT(9_000 + i, u(r, 8, 8))] * (r[22] == 0xFC))] + [entry_a.CHECKPOINT(99_999, t)]
        try:
            got = judged(d, recs, onto=make, steps=steps)
            return bool(got & STEPS if steps else got)
        except STOPS:
            return True
    for what, make in makes:
        plain = sorted((n for n in by[what] if n not in ex.SPECIAL), key=lambda n: (load[n], n))
        told = next((n for n in plain if speaks(n, make, False)), None)
        step = None if told else next((n for n in plain if speaks(n, make, True)), None)
        yield what, told or step or (plain or by[what])[0], bool(plain) and not told, bool(step)


# -- images that a checker of the invariants is given (proof-design.md section 30) ------------------------------------------
PLANTED = [                                                 # (example, (slot, byte, size, planted), what else the checker has, reported)
    ('E03', (1, 39, 1, 11), '', 'VE1'),                     # points above their limit
    ('E01', (1, 56, 4, 500), '', 'VE1'),                    # an amount left without a card
    ('E02', (14, 1, 1, 128), '', 'VE1'),                    # a mark on an approval that has no record leg
    ('E02', (1, 39, 1, 28), 'the ingress', 'VE3'),          # one point too few
    ('E30', (7, 1, 1, 70), 'the ingress', 'VE2'),           # the mark is missing
    ('E24', (7, 1, 1, 198), 'the ingress', 'VE2'),          # a mark although the charge was posted first
    ('E21', (1, 56, 4, 2_001), 'the ingress', 'VE5'),       # a cent too many
    ('E20', (2, 56, 4, 0), 'the ingress', 'VE5'),           # cut off at 0
    ('E25', (8, 49, 1, 11), 'the ingress', 'VE4'),          # code 11 on a late request
]


def planted():
    bad = 0
    for name, (slot, off, size, v), known, want in PLANTED:
        d, recs = ex.stream(ex.named(name))
        recs = recs + [entry_a.CHECKPOINT(77_777, u(recs[-1], 8, 8))]
        m = new_a(d)
        h = inv.History(m)
        for r in recs:
            h.feed(r, m.push(r))
        kw = dict(history=h if known == 'the ingress' else None)
        clean = inv.check(m, (), **kw)
        was = u(m.slot(slot).b, off, size)
        m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little', signed=v < 0)
        got = sorted({x.split()[0] for x in inv.check(m, (), **kw)})
        ok = not clean and was != v and got == ([want] if want else [])
        bad += not ok
        print('' if ok else 'WRONG', name, 'slot', slot, 'byte', off, 'right', hex(was), 'planted', hex(v), 'with', known or 'the table alone', '- reported', got, 'wanted', want, clean)
    return not bad


# -- the two figures ---------------------------------------------------------------------------------------------------------
def most(points, ceilings):
    """The greatest sum of claimed amounts that `points` points pay for, each at most the greatest ceiling: by trying every split."""
    top = max(ceilings)
    best = [0] * (points + 1)
    for p in range(1, points + 1):
        best[p] = max(best[p - c] + min(top, entry_a.POINT * c - 1) for c in range(1, p + 1) if entry_a.POINT * (c - 1) <= top)
    return best[points]


def thief_at_a_close():
    """The last minutes of a cycle and the first of the next: points used up on both sides, and what stand-in lends on both days."""
    m, n = new_a({**ex.BASE, 'N': 400}), 0
    m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS))
    night = m.START_NS + 15 * DAY_NS
    for t in (night - 60 * 10**9, night):
        if t == night:
            m.push(entry_a.TICK(t))
        for x, ms in [(99_999, 0)] * 10 + [(20_000, entry_a.NEVER)] * 2 + [(10_000, entry_a.NEVER)]:
            r = entry_a.DECIDE(1, m.P0 + n, x, t, answer_ms=ms, merchant=77, mcc=5411, issuer=1)
            m.push(entry_a.shown(r, 5, 0, None))
            n += 1
    return sum(u(r, 24, 8) for r in m.egress), len(m.egress)


def taken(amounts):
    """What claimed requests on file of these amounts bring on one morning."""
    m = new_a({**ex.BASE, 'N': 400})
    m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS))
    for n, x in enumerate(amounts):
        if n and n % 16 == 0:
            m.push(entry_a.TICK(m.START_NS + n // 16 * 3_600 * 10**9))
        r = entry_a.DECIDE(1, m.P0 + n, x, m.START_NS + n // 16 * 3_600 * 10**9, merchant=77, mcc=5411, issuer=1)
        m.push(entry_a.shown(r, 5, 0, None))
    return sum(u(r, 24, 8) for r in m.egress)


# -- the lock-out ------------------------------------------------------------------------------------------------------------
def silence(numbers, own, n=256, hourly=None, reach=entry_a.WINDOW, hours=(0, 1, 720), mode=5):
    """A stranger sends requests of one cent with these numbers in the first hour, and `hourly` one more in each hour; the cardholder
    has the chip and a number in a file, and goes on from his own number -> [(chip answered, file: its code or None)] by hour."""
    was, entry_a.WINDOW = entry_a.WINDOW, reach
    try:
        m = new_a({**ex.BASE, 'N': n, 'DAYS': 60})
        m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS))

        def ask(k, t, x, mode, value=None):
            if k >= m.N:
                return None
            did = m.push(entry_a.shown(entry_a.DECIDE(1, m.P0 + k, x, t, merchant=77, mcc=5411, issuer=1), mode, 0, value))
            return int(did[5:]) if did.startswith('code') else None
        t, out = m.START_NS, []
        for k in numbers:
            ask(k, t, 1, mode, 'good' if mode == 1 else None)
        for h in range(max(hours) + 1):
            if hourly and h:
                ask(m.auth(0).network_next + hourly - 1, t, 1, 5)
            if h in hours:
                out.append((ask(own, t + 1, 5_000, 1, 'good') is not None, ask(own + 1, t + 2, 5_000, 5)))
                own += 2
            t += 3_600 * 10**9
            m.push(entry_a.TICK(t))
        return out
    finally:
        entry_a.WINDOW = was


def chips(attack, x=1, hours=128):
    """The cardholder makes one chip purchase an hour with numbers of his own, 0, 1, 2 and so on. A stranger sends requests on file with
    the numbers attack(model, hour) at the start of an hour -> whether the chip is answered in hour 1, how often it is not in the
    hours after that, and whether it is in the last of them."""
    m, out = new_a({**ex.BASE, 'N': 2_048, 'DAYS': 60}), []
    m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS))
    for h in range(hours):
        t = m.START_NS + h * 3_600 * 10**9
        for k in attack(m, h):
            m.push(entry_a.shown(entry_a.DECIDE(1, m.P0 + k, x, t, merchant=77, mcc=5411, issuer=1), 5, 0, None))
        did = m.push(entry_a.shown(entry_a.DECIDE(1, m.P0 + h, 5_000, t + 1, merchant=77, mcc=5411, issuer=1), 1, 0, 'good'))
        out.append(did.startswith('code'))
        m.push(entry_a.TICK(t + 3_600 * 10**9))
    return out[1], out[2:].count(False), out[-1]


def outage(hours=96, proven=61, accounts=400, reach=entry_a.WINDOW):
    """2,048 requests a year at random times on each account, so many in a hundred of them proven, and all of one stretch of hours lost
    -> (accounts with a purchase dropped as out of reach, purchases dropped, accounts that get no answer in the last tenth of the year)."""
    met = drops = dead = 0
    for k in range(accounts):
        g, high, here, late = random.Random(56 * 10**9 + k), 0, 0, 0
        times, start = sorted(g.random() * 366 * 24 for _ in range(2_048)), g.random() * 300 * 24
        for n, t in enumerate(times):
            if start <= t < start + hours:
                continue
            if g.randrange(100) >= proven and n >= high + reach:
                here += 1
                continue
            high, late = max(high, n + 1), late + (n >= 1_844)
        met, drops, dead = met + (here > 0), drops + here, dead + (not late)
    return met, drops, dead


def outages():
    rows = [(h, p, outage(h, p)) for h, p in ((24, 61), (48, 61), (96, 61), (96, 10), (96, 0))]
    for h, p, got in rows:
        print('an outage of %d hours, %d in 100 proven, 400 accounts: %d meet the drop, %d purchases dropped, %d dead' % (h, p, *got))
    print('days in which 16 requests fall, at 2,048 a year:', round(16 * 366 / 2_048, 1))
    return rows


# -- the mark, over every order of one approval's legs ---------------------------------------------------------------------------
class Arrived(entry_a.Model):
    """The rule of the table in section 15 of the design that was not taken: a charge that has arrived prevents the mark."""
    def auth_record(self, r):
        q = self.slot(u(r, 16, 4))
        legs = q.legs
        did = super().auth_record(r)
        if did == 'applied' and legs & 2:
            q.presentation &= ~entry_a.MARK
        return did


def orders():
    """One approval of 80 dollars on a card of 100: decision and record leg in its window, the next or after the hold, and up to two
    charges of 40, 80 or 95 -> how the amount left compares with what was used, under the rule and under `Arrived`."""
    H, slots, n = 3_600 * 10**9, (0, 1, 9), collections.Counter()

    def off(ev, make):
        m = make(**{**ex.BASE, 'HOLD_DAYS': 1, 'ENTRY_POINTS': 0, 'ENTRY_MAX_ON_FILE': 0})
        t0 = m.START_NS
        for r in (entry_a.OPENACC(1, 99_999_999, 15, t0 - 2 * H), entry_a.CREDENTIAL(1, CARD, t0 - H, 4, 3, 0, 10_000), entry_a.TICK(t0)):
            m.push(r)
        for h in range(144):
            t = t0 + h * H + 60 * 10**9
            for w, k, x in ev:
                if {0: 0, 1: 1, 9: 60}[w] == h:
                    r = {'D': entry_a.DECIDE, 'R': entry_a.RECORD, 'C': entry_a.CLEAR}[k](1, m.P0, 100 * x, t, issuer=1, **({} if k == 'C' else dict(merchant=77, mcc=5411)))
                    m.push(r if k == 'C' else entry_a.shown(entry_a.carrying(r, CARD), 5, 0, None))
            if h in (0, 1, 23, 47, 60, 71, 95, 143):
                m.push(entry_a.TICK(t0 + (h + 1) * H))
        q = m.approval(0, 0)
        return m.auth(0).card_left - (10_000 - q.hold - q.posted)
    charges = [()] + [((t, x),) for t in slots for x in (40, 80, 95)] + [((t, x), (t2, x2)) for t in slots for x in (40, 95) for t2 in slots if t2 >= t for x2 in (40, 95)]
    for d, r in itertools.product(slots, repeat=2):
        for cs in charges:
            for ev in sorted(set(itertools.permutations([(d, 'D', 80), (r, 'R', 80)] + [(t, 'C', x) for t, x in cs]))):
                if any(a[0] > b[0] for a, b in zip(ev, ev[1:])):
                    continue
                now, before = off(ev, entry_a.Model), off(ev, Arrived)
                for name, v in (('chosen', now), ('arrived', before)):
                    n[name, 'exact' if not v else 'too much' if v > 0 else 'too little'] += 1
                n['orders'] += 1
                n['nearer' if abs(now) < abs(before) else 'farther' if abs(now) > abs(before) else 'equal'] += 1
    return n


def lockout():
    walk = lambda n: range(15, n, 16)
    rows = [('one request with the last number, no bound', silence([255], 0, reach=10**9), [(True, 11), (False, None), (False, None)]),
            ('one request with the last number', silence([255], 0), [(True, 1)] * 3),
            ('one for every sixteen numbers', silence(walk(256), 0), [(True, 11), (False, None), (False, None)]),
            ('one an hour, sixteen ahead', silence([15], 0, 65_535, 16), [(True, 11), (False, None), (False, None)]),
            ('one, sixteen ahead, once: the cardholder at his 17th', silence([15], 16, hours=(1,)), [(True, 1)]),
            ('sixteen in an hour, the next numbers, and the cardholder after them', silence(range(16), 16), [(False, None), (True, 1), (True, 1)]),
            ('a hundred, the next numbers, and the cardholder after them', silence(range(100), 100), [(False, None), (True, 11), (True, 1)]),
            ('sixteen, the cardholder with his own numbers', chips(lambda m, h: range(1, 17) if h == 1 else ()), (False, 15, True)),
            ('a hundred, the cardholder with his own numbers', chips(lambda m, h: range(1, 101) if h == 1 else ()), (False, 99, True)),
            ('one, sixteen ahead, once, the cardholder with his own numbers', chips(lambda m, h: (16,) if h == 1 else ()), (True, 15, True)),
            ('one for each sixteen purchases, as long as they go on', chips(lambda m, h: (h + 15,) if h % 16 == 1 else ()), (True, 119, False)),
            ('blind: 15, 31, 47 and so on, above the ceiling', chips(lambda m, h: range(15, m.N, 16) if h == 1 else (), x=100_001), (True, 126, False)),
            ('one with the last number, by who holds the key', silence([255], 0, mode=1), [(True, 11), (False, None), (False, None)])]
    for what, got, want in rows:
        print('' if got == want else 'WRONG', what, got)
    print('requests that end an account of 256 and of 2,048 numbers:', len(walk(256)), len(walk(2_048)))
    return all(got == want for _, got, want in rows) and (len(walk(256)), len(walk(2_048))) == (16, 128)


def billed():
    """Sixteen approvals of one cent on a card of 100 dollars, each charged 100 dollars, at versions 12 and 20 -> what is left."""
    out = []
    for r_, make in ((12, older), (20, dict)):
        m = new_a(make({**ex.BASE, 'R': r_}))
        t = m.START_NS
        m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS))
        m.push(entry_a.CREDENTIAL(1, CARD, m.OPEN_NS, 4, 3, 0, 10_000))
        for n in range(16):
            for f in (entry_a.DECIDE, entry_a.RECORD):
                m.push(entry_a.shown(entry_a.carrying(f(1, m.P0 + n, 1, t, merchant=77, mcc=5411, issuer=1), CARD), 5, 0, None))
            m.push(entry_a.CLEAR(1, m.P0 + n, 10_000, t, issuer=1))
        m.push(entry_a.TICK(t + 3_600 * 10**9))
        out.append((m.ledger(0).posted_balance, m.auth(0).card_left))
    return out


def figures():
    H = 3_600 * 10**9
    d = {**ex.BASE, 'N': 400}
    ceilings = (50_000, 20_000, 100_000, 50_000)
    got = most(100, ceilings)

    def thief(d, days, late=False):
        """Ten of 99,999 on file at once, as often as the limits allow; with `late` also what the network lends each day."""
        m = new_a(d)
        t = m.OPEN_NS + H
        m.push(entry_a.OPENACC(1, 99_999_999, 15, t))
        n = 0

        def ask(x, t, ms=0):
            nonlocal n
            r = entry_a.shown(entry_a.DECIDE(1, m.P0 + n, x, t, answer_ms=ms, merchant=77, mcc=5411, issuer=1), 5, 0, None)
            n += 1
            return m.push(r)
        for day in days:
            t = m.START_NS + day * DAY_NS
            if t < m.END_NS:
                m.push(entry_a.TICK(t)) if t > m.START_NS else None
                for _ in range(11):
                    ask(99_999, t + H)
                if late:
                    for x in (20_000, 20_000, 10_000, 1):
                        ask(x, t + H, entry_a.NEVER)
        return sum(u(r, 24, 8) for r in m.egress)
    one = thief(d, [0])
    close = thief(d, [14, 15])
    month = thief({**d, 'DAYS': 91, 'N': 600}, range(15, 46), late=True)   # 16 January to 15 February, one cycle
    return got, one, close, month


def bound():
    got, one, close, month = figures()
    both = thief_at_a_close()
    print('a silent issuer around a close:', both[0], 'in', both[1], 'approvals')
    print('by trying every split:', got, '; ten of 99,999 played:', one, '; the last hour of a cycle and the first of the next:', close)
    print('with stand-in on each of the 31 days of the longest cycle:', month, '= points', got, '+ stand-in', month - got)
    return got == one == 999_990 and close == 2 * got and month == got + 31 * 50_000 and both == (close + 2 * 50_000, 26)


def year():
    """Approve 10,000 on a card limited to 10,000, let the hold end, ask again; charge everything at the end."""
    H = 3_600 * 10**9
    out = []
    for hold, step in ((7, 1), (7, 24), (30, 1), (1, 1)):
        d = {**ex.BASE, 'DAYS': 366, 'N': 400, 'HOLD_DAYS': hold}
        m = new_a(d)
        m.push(entry_a.OPENACC(1, 99_999_999, 15, m.OPEN_NS + H))
        m.push(entry_a.CREDENTIAL(1, CARD, m.OPEN_NS + H, 4, 127, 0, 10_000))
        n = 0
        for k in range(366 * 24 // step):                  # the step at END_NS comes after the charges
            t = m.START_NS + k * step * H
            if m.auth(0).card_left >= 10_000 and t < m.END_NS:
                leg = [entry_a.shown(entry_a.carrying(f(1, m.P0 + n, 10_000, max(t - 1, m.OPEN_NS), merchant=77, mcc=5411, issuer=1), CARD), 5, 0, None) for f in (entry_a.DECIDE, entry_a.RECORD)]
                assert m.push(leg[0]) == 'code 1'
                m.push(leg[1])
                n += 1
            m.push(entry_a.TICK(t)) if t >= m.START_NS else None
        for i in range(n):
            m.push(entry_a.CLEAR(1, m.P0 + i, 10_000, m.END_NS - 1, issuer=1))
        led = m.ledger(0)
        assert m.push(entry_a.TICK(m.END_NS)) == 'tick'
        print('hold', hold, 'days, a step every', step, 'hours:', n, 'approvals,', led.posted_balance, 'charged, left', m.auth(0).card_left)
        out.append((n, led.posted_balance))
    print('sixteen approvals of one cent, each charged 100 dollars, in an hour: charged and left at 12 and at 20:', *billed())
    return out


# -- vectors -------------------------------------------------------------------------------------------------------------
def pool():
    """The streams of the vectors: every played example, then seeded ones."""
    for sec in ex.sections():
        if sec.split('.')[0] not in ex.SPECIAL:
            yield sec.split('.')[0], *ex.stream(sec)
    for seed in range(10**6):
        d, recs = streams.make(seed)
        if d['R'] == 20:
            yield f'seed {seed}', d, recs[:250]


def every(d):
    """All run parameters of a stream, those that it leaves to the models too."""
    p = entry_b.Params(**{NAMES[k]: v for k, v in d.items()})
    return {k: getattr(p, v) for k, v in NAMES.items()}


def packed(name, d, recs, make):
    d = every(d)
    return five.pack((None, *state(played(make, d, recs)[0])), recs, d, name)


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        got = [packed(name, d, recs, make) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(got[0])
    head = ('Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The '
            'state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. '
            'Made before the versions were joined, by models that have nothing of versions 7 to 9 and 17. The tables, egress '
            'records and dead letters are not true of a program that holds every version up to 20, and no test takes them as '
            'expected values before the file is made again with a model of all of them. Synthetic data.')
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    whole = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))
    bad = []
    for v in whole['vectors']:
        recs = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']]
        bad += [v['name'] for make in (new_a, new_b) if packed(v['name'], v['params'], recs, make) != v]
    print(len(whole['vectors']), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted, 'bound': bound, 'year': year, 'lockout': lockout, 'outages': outages, 'orders': lambda: print(*sorted(orders().items(), key=str), sep='\n') or True,
          'mutants': lambda: [print('| %s | %s |' % (titled(w), n + '. The invariant checker misses it' * m)) for w, n, m, _ in mutants()] and True,
          'write': lambda: write(*(arg or [100])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
