"""Compares kinds_a and kinds_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 kinds_check.py compare [N [FIRST]]  N mixed streams and N // 4 each of the kinds regular, greatest and ending: the addressed slot after every data record, the
                                 table after every control record, the outputs at the end; the invariants at every CHECKPOINT;
                                 a restart after every barrier (sampled above 2), from the bytes of the table alone; version 7
                                 beside version 13 on the streams without a mark; no flag but UNMATCHED on the regular ones
python3 kinds_check.py misreadings [N [PART OF]]  wrong readings planted in kinds_b.py: in how many of N streams each shows, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example. PART OF: every OF-th reading from PART on
python3 kinds_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/approval-kinds-examples.md
python3 kinds_check.py raised [PART OF]  raises every number in the results of the examples by one, one at a time
python3 kinds_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 kinds_check.py seven     the worked examples of version 7 with every request marked as an estimate
python3 kinds_check.py due [N]   which rule would change an approval once more after a step; fails for another one than Join and
                                 Convert, and when a stream "ending" leaves nothing for Convert
python3 kinds_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_check as seven                                 # the comparison tools of versions 4, 5 and 7
import kinds_a
import kinds_b
import kinds_examples as ex
import kinds_invariants as inv
import kinds_streams
from kinds_a import u
from struct import error as struct_error

life, five, table, lives = seven.life, seven.five, seven.table, seven.lives
life.NAMES.update(ESTIMATE_DAYS='estimate_days', ESTIMATE_LIFE_DAYS='estimate_life_days')
new_a = lambda d, mod=kinds_a: mod.Model(**d)
new_b = lambda d, mod=kinds_b: mod.Card(mod.Params(**{life.NAMES[k]: v for k, v in d.items()}))
ex.REFUSED.append(kinds_b.Refused)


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
        yield f'mixed {seed}', *kinds_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *kinds_streams.regular(seed)
    for seed in range(first, first + n // 4):
        yield f'greatest {seed}', *kinds_streams.greatest(seed)
    for seed in range(first, first + n // 4):
        yield f'ending {seed}', *kinds_streams.ending(seed)


def due_again(m, a):
    """After a step: the first of the seven rules that would change an approval of the account once more, by name; None without one."""
    keep = {h: bytes(s.b) for h, s in m.slots.items()}
    look, (now, _) = lambda: {h: bytes(m.slots[h].b) for h in keep}, m.step
    groups, led, given = list(m.purchases(a).values()), m.ledger(a), set()

    def convert_only(old, new):
        return all(old[h] == new[h] or old[h][48] not in (0, 1) and old[h][0] ^ new[h][0] == 64 for h in keep)

    def post():
        for g in groups:
            for s in g:
                m.post_one(s, led, now, any(q.state == 1 for q in g))

    def release():
        for g in groups:
            for s in g:
                m.release_one(s, led, now, any(q.legs & 8 or q.state == 2 and q.flags & 1 for q in g), False)
    found = None
    for name, rule in (('Confirm', lambda: [m.confirm(s, led, now) for g in groups for s in g]),
                       ('Join', lambda: [m.join(g, led, now, False, set(), set()) for g in groups]), ('Post', post),
                       ('Settle', lambda: [m.settle_numbers(g, set(), set(), given) for g in groups]), ('Release', release)):
        rule()
        new = look()
        if new != keep:
            found = 'Convert' if name == 'Join' and convert_only(keep, new) else name
            break
    for h in list(m.slots):
        if h in keep:
            m.slots[h].b[:] = keep[h]
        else:
            del m.slots[h]
    return found


def due(n, first=0):
    """ENGINE-SETTLE-194: only Join and Convert can be left due by a right step."""
    seen, streams = collections.Counter(), collections.defaultdict(set)
    cases = [(s.split(':')[0], ex.records(s)) for s in ex.sections()]
    cases = [(k, c[0], [e[0] for e in c[1]]) for k, c in cases if c and c[0]['R'] == 13 and len(c[2]) == 1]
    for name, d, recs in [*cases, *pool(n, first)]:
        if d['R'] < 13:
            continue
        m = new_a(d)
        for r in recs:
            before = m.slot(0).last_settle_ns
            m.push(r)
            if m.slot(0).last_settle_ns != before:          # an effective TICK
                for a in range(m.A):
                    rule = due_again(m, a)
                    seen['steps of an account'] += 1
                    if rule:
                        seen[rule] += 1
                        streams[rule].add(name)
    print(dict(seen), *(f'{k}: {len(v)} streams, first {" ".join(sorted(v)[:4])}' for k, v in streams.items()), sep='\n')
    endings = sum(x.startswith('ending') for x in streams['Convert'])
    print('Convert left due in', endings, 'of', n // 4, 'streams "ending", and in the example W36:', 'W36' in streams['Convert'])
    return set(streams) <= {'Join', 'Convert'} and endings == n // 4 and 'W36' in streams['Convert']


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
        if d['R'] < 13:
            continue
        for g in inv.purchases(a):
            for h, q in g:
                seen[f'approvals ending in state {q.state}, flags {q.flags}'] += 1
            if len(g) > 1:
                seen['purchases of two requests or more'] += 1
                seen['purchases with a longest life reached'] += any(q.first_day and q.state == 4 and -(-q.settled_s // 86_400) >= q.first_day + a.LIFE for _, q in g)
                seen['purchases claimed under two numbers'] += sum(q.posted > 0 for _, q in g) > 1
                seen['purchases with a claim covered by another number'] += any(q.state == 4 and q.posted and not q.flags for _, q in g)
        if name[0] == 'r':
            bad += [(name, 'flags', h) for h in range(a.P0, a.slot_count) if a.slot(h).flags & 7]
        for make in (new_a, new_b):
            whole, at = lives(make, d, recs, []), five.d_ok(recs)
            for i in at if len(at) <= 2 else rng.sample(at, 2):
                seen['restarts'] += 1
                if lives(make, d, recs, [i]) != whole:
                    bad.append((name, 'restart', i))
            if lives(make, d, recs, at) != whole:
                bad.append((name, 'restart after every barrier'))
        if name.startswith('mixed') and name.endswith('1'):
            seen['pairs of version 7 and version 13'] += 1
            assert not any(any(r[97:100]) for r in recs if r[22] == 1 and u(r, 20, 2) in (2, 3))
            for make in (new_a, new_b):
                old, new = make({**d, 'R': 7}), make(d)
                for i, r in enumerate(recs):
                    old.push(r), new.push(r)
                    if r[22] == 0xFF or i == len(recs) - 1:
                        if (table(old), old.egress, old.dlq) != (table(new), new.egress, new.dlq):
                            bad.append((name, 'version 7'))
        if total % 100 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def examples():
    ok = True
    for name, make in (('kinds_a', new_a), ('kinds_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def share(items, part):
    """All of the items, or every OF-th from PART on."""
    return items[part[0]::part[1]] if len(part) == 2 else items


def raised(*part):
    n, silent = ex.raised(new_a, part)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
ABLE = "able = [q for q in g if q.state == OPEN and q.asked and not (closes and now >= self.ends(q)[1])]"
TERM = "return (q.since + self.p.estimate_days * DAY, last) if q.legs & 64 else (q.since + self.p.hold_days * DAY,) * 2"
MOVED = "b.asked, q.asked, q.state, q.since = b.asked + q.asked, 0, SERVED, now"
SINCE = "                        b.since = max(b.since, q.since)\n"
SHUT = "shut = any(q.legs & 8 or q.state == CLEARED and q.flags & 1 for q in g)"
BEYOND = "beyond = lambda q: 0 if void(q) else max(0, q.claimed + q.back - q.asked)"
ROWS = "for m, o, x in list(overlaps([(q, beyond(q)) for q in g], [(q, spare(q)) for q in g if q.state == OPEN])):"
FULL = "if full and expired_before and not some_open_before:"
CUT = "            cut = min(spare(q), done)\n"
ENDS = "            if now >= min(self.ends(q)):\n"
ASKED = "                if q.legs & 64 or len(left) > 1:\n                    q.legs |= 64\n                    q.asked = q.claimed + q.back\n"
FIRST = "        if stand and f.legs & 65 == 1 and f.state not in (PENDING, OPEN):\n"
LIVE = "q.flags |= 1 if q.state in (PENDING, DECLINED) else 0 if live else 4"
MARK = "            if q.state == SERVED and q.legs & 128 and q.new and not q.joined:\n"
OVER = "q.posted > max(0, q.asked - q.back)"
LATE = " \\\n                    and (q.now or q.state != EXPIRED or not q.legs & 64):"
TWIN = "if what < 2 and first == 0 or what == 2 and first < own:"
NIL = "        if 0 <= i < 16 and log != before and log >> 4 * i & 15 == 2:    # 0 asks for no credit\n"
FITS = "b.asked + q.asked <= TOP:"
DONE = "                    if spare(q) and not q.legs & 8 or not q.posted and q.lost:\n"
W = [  # what is misread, then pairs of text of kinds_b.py and text put in its place
    ("an estimate has the short term", (TERM, TERM.replace("self.p.estimate_days", "self.p.hold_days"))),
    ("a final request has the long term", (TERM, TERM.replace("(q.since + self.p.hold_days * DAY,)", "(q.since + self.p.estimate_days * DAY,)"))),
    ("the mark is read from the AUTH_DECIDE leg and the record's is ignored", ("            self.bits(h, (0, 64, 192)[what])\n", "            self.bits(h, self.__dict__.setdefault('said', {}).get(h, 0))\n"), ("        h, i = self.auth(a), n", "        h, i = self.auth(a), n"), ("        self.mark = what, first + 1", "        if kind == 2:\n            self.__dict__.setdefault('said', {}).setdefault(int.from_bytes(rec[68:72], 'little'), (0, 64, 192, 0)[min(what, 3)])\n        self.mark = what, first + 1")),
    ("a second record marks the slot", ("        if not full:\n", "        if True:\n")),
    ("a second record's number replaces the first", ("if link and self.g(h, 44, 2) == 0:", "if link:")),
    ("the number is stored without the plus one", ("self.mark = what, first + 1 if what == 2 else 0,", "self.mark = what, max(1, first) if what == 2 else 0,")),
    ("a request that names itself is accepted", (TWIN, TWIN.replace("first < own", "first <= own")), ("top[n] = top[q.link - 1] if q.legs & 128 else n", "top[n] = top.get(q.link - 1, n) if q.legs & 128 else n")),
    ("a kind above 2 is a final request", (TWIN, TWIN.replace("what < 2", "what != 2")), ("(0, 64, 192)[what])\n", "(0, 64, 192, 0)[min(what, 3)])\n")),
    ("an estimate may name a first approval", (TWIN, TWIN.replace("what < 2 and first == 0", "what == 0 and first == 0 or what == 1"))),
    ("an estimate may have the amount 0", ("if what == 2 and rec[24:32] == bytes(8):", "if what >= 1 and rec[24:32] == bytes(8):")),
    ("an extension for 0 is tested against the credit", (NIL, NIL.replace("== 2:", "== 9:"))),
    ("an extension for 0 passes the request limit too", (NIL, NIL.replace("== 2:", "in (2, 5):")), ("log ^ 3 << 4 * i", "log ^ (log >> 4 * i & 15 ^ 1) << 4 * i")),
    ("an extension does not count against the request limit", ("        self.mark = what, first + 1", "        self.free = what == 2\n        self.mark = what, first + 1"), ("    def record(self", "    def refused(self, h, n):\n        return False if self.R >= 13 and self.free else super().refused(h, n)\n\n    def record(self")),
    ("an extension joins but does not renew the term", (SINCE, "")),
    ("an extension that adds an amount renews nothing", (SINCE, "                        b.since = max(b.since, q.since) if q.asked == 0 else b.since\n")),
    ("an extension for 0 renews nothing", (SINCE, "                        b.since = max(b.since, q.since) if q.asked else b.since\n")),
    ("an extension renews a final request", (SINCE, SINCE + "                    b.since = max(b.since, q.since)\n")),
    ("a final request is not raised", ("if q is not b and q.state == OPEN and q.legs & 128 and", "if q is not b and q.state == OPEN and q.legs & 128 and b.legs & 64 and")),
    ("the added amount is held on both slots", (MOVED, "b.asked, q.state, q.since = b.asked + q.asked, SERVED if not q.asked else OPEN, now")),
    ("an extension joins only its first approval", (ABLE, ABLE + "\n        able = able if able and able[0] is g[0] else []")),
    ("an extension joins the approval it names, not that of the purchase", ("top[n] = top[q.link - 1] if q.legs & 128 else n", "top[n] = q.link - 1 if q.legs & 128 else n")),
    ("an extension joins an approval that ends in this step", (ABLE, "able = [q for q in g if q.state == OPEN and q.asked]")),
    ("an extension in the last window of the term finds it over", (ABLE, ABLE.replace("self.ends(q)[1]", "min(self.ends(q)) and not q.new"))),
    ("an extension that has waited does not join its first approval", ("if q is not b and q.state == OPEN and", "if q is not b and q.new and q.state == OPEN and")),
    ("the amounts together may pass the greatest one", (FITS, FITS.replace("TOP", "2**32"))),
    ("the greatest amount itself does not fit", (FITS, FITS.replace("<=", "<"))),
    ("no longest life", ("        last = self.born(q) + self.p.estimate_life_days * DAY\n", "        last = 2**40\n")),
    ("the longest life counts from the last extension", ("                        b.day0 = self.born(b) // DAY\n", "                        b.day0 = self.born(q) // DAY\n")),
    ("the longest life counts from the second of the confirmation", ("return q.day0 * DAY or (q.since + DAY - 1) // DAY * DAY", "return (q.day0 or (q.since + DAY - 1) // DAY) * DAY + DAY")),
    ("the longest life holds only for an extended estimate", ("        last = self.born(q) + self.p.estimate_life_days * DAY\n", "        last = self.born(q) + self.p.estimate_life_days * DAY if q.day0 else 2**40\n")),
    ("an extension that stands holds nothing", ("stand = [q for q in g if q.state == OPEN and q.legs & 128]", "stand = [q for q in g if q.state == OPEN and q.legs & 128]\n        for q in stand if g[0].state != PENDING else ():\n            if q.new:\n                q.asked, q.state, q.since = 0, SERVED, now\n        stand = [q for q in stand if q.state == OPEN]")),
    ("the numbers of a purchase know nothing of each other", (ROWS, "for m, o, x in ():"), (SHUT, "shut = False")),
    ("a claim takes nothing from another number until the final part", (ROWS, "for m, o, x in list(overlaps([(q, beyond(q)) for q in g], [(q, spare(q)) for q in g if q.state == OPEN])) if any(q.legs & 8 for q in g) else ():")),
    ("a reversal takes nothing from another number", (BEYOND, BEYOND.replace("q.claimed + q.back - q.asked)", "min(q.claimed, q.claimed + q.back - q.asked))"))),
    ("the moved amount stays on the other number", ("m.asked, o.asked, o.lost = m.asked + x, o.asked - x, o.lost + x", "m.asked, o.lost = m.asked + x, o.lost + x")),
    ("the moved amount is not kept, so the next step takes it again", ("m.asked, o.asked, o.lost = m.asked + x, o.asked - x, o.lost + x", "o.asked, o.lost = o.asked - x, o.lost + x")),
    ("a final part ends only the hold of its own number", (SHUT, "shut = any(q.state == CLEARED and q.flags & 1 for q in g)")),
    ("a claim without a record leaves the purchase open", (SHUT, "shut = any(q.legs & 8 for q in g)")),
    ("the full amount comes on top of what is posted", (FULL, "if False:")),
    ("what was reversed before the full amount takes it away again", ("used.get(m.n, 0) + m.back, beyond(m))", "used.get(m.n, 0), beyond(m))")),
    ("a reversal after the end puts a claim made in time over", (LATE, ":")),
    ("every extension that stands is for the full amount", (FULL, "if full and not some_open_before:")),
    ("an ended estimate stands at what was asked", (ASKED, "")),
    ("an ended estimate stands at 0, also when parts were claimed in time", (ASKED, ASKED.replace("q.claimed + q.back", "0"))),
    ("a declined estimate stands at what was asked", ("                if q.state == DECLINED and q.legs & 64:\n                    q.asked = 0\n", "")),
    ("an approval that ends in the step of its extension is never converted", (FIRST, FIRST.replace("if stand and", "if any(q.new for q in stand) and"))),
    ("an ended final request never counts as an estimate", (FIRST, FIRST.replace("if stand and", "if False and"))),
    ("a claim under an ended number is late although another is open", (LIVE, LIVE.replace("0 if live else 4", "4"))),
    ("a claim after the end is never late", (LIVE, LIVE.replace("0 if live else 4", "0"))),
    ("a claim that another number covers is over", (OVER, OVER.replace("q.back)", "q.back - q.got)")), ("m.asked, o.asked, o.lost = m.asked + x, o.asked - x, o.lost + x", "m.asked, o.asked, o.lost, m.got = m.asked + x, o.asked - x, o.lost + x, m.got + x")),
    ("an extension that found nothing carries no mark", (MARK, MARK.replace("q.new and", "False and"))),
    ("every extension for 0 is UNMATCHED", (MARK, "            if q.state == SERVED and q.legs & 128 and q.new and (not q.joined or self.g(q.h, 4, 4) == 0):\n")),
    ("an extension for 0 of a final request counts as joined", ("q.joined = q.asked > 0 or b.legs & 64 > 0", "q.joined = True")),
    ("an approval used up under another number is REVERSED", (DONE, "                    if spare(q) and not q.legs & 8:\n")),
    ("an approval closed by another number is CLEARED or REVERSED", (DONE, "                    if False:\n")),
    ("a hold lowered by another number renews its term", ("                q.hold = 0 if shut or q.legs & 8 else spare(q)\n", "                q.hold = 0 if shut or q.legs & 8 else spare(q)\n                q.since = now if q.lost else q.since\n")),
    ("the step posts before it joins", (ABLE, ABLE + "\n        if any(m.legs & 8 for m in g):\n            able = []")),
]


BROKEN = KeyError, IndexError, OverflowError, AttributeError, AssertionError, struct_error      # a wrong program may crash


def plant(pairs):
    src = open(kinds_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted13')
    mod.__file__ = kinds_b.__file__
    sys.modules['planted13'] = mod
    exec(compile(src, 'planted13', 'exec'), mod.__dict__)
    return mod


def shows(c, make):
    try:
        return life.differ(new_a(c[0]), make(c[0]), c[1]) is not None
    except BROKEN:
        return True


def breaks(sec, make):
    try:
        return bool(ex.example(sec, make)[1])
    except BROKEN:
        return True


def misreadings(n=60, *part):
    cases = [c[1:] for c in pool(n)]
    missed, silent, tried = [], [], share(W, part)
    for what, *pairs in tried:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = [c for c in cases if shows(c, make)]
        found = collections.Counter()
        for c in hit[:12]:
            try:
                found.update(judged(*c, onto=make))
            except BROKEN:
                found['crash'] += 1
        shown = [s.split(':')[0] for s in ex.sections() if breaks(s, make)]
        if not hit or not shown:
            missed.append(what)
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {len(cases)}  {what}  (invariants, first {min(12, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(tried) - len(missed), 'of', len(tried), 'misreadings shown by a stream and by an example;', 'missed:', missed)
    print(len(silent), 'pass every invariant:', *silent, sep='\n')
    return not missed


# -- version 7's examples with estimates ----------------------------------------------------------------------------
def as_estimates():
    """[(example, slot, (state, flags, posted, end of the hold) as final, the same as an estimate, free credit on 9 Jan 12:00 of both)]
    for every worked example of version 7 with a run at R = 7, and the ways in which each pair differs."""
    out = []
    for sec in seven.ex.alone():                          # the others have a network in them, which these models lack
        got = seven.ex.records(sec)
        if not got or got[0]['R'] != 7:
            continue
        d, evs, _ = got
        runs = []
        for mark in (0, 1):
            m, end = new_a({**d, 'R': 13}), {}
            free = None
            for r, *_ in evs:
                if r[22] == 1 and u(r, 20, 2) in (2, 3) and mark:
                    r = kinds_a.seal(r[:97] + b'\1' + r[98:])
                before = {h: m.slot(h).state for h in range(m.P0, m.P0 + m.N)}
                m.push(r)
                if r[22] == 0xFC:
                    now = m.sec(u(r, 8, 8))
                    for h, was in before.items():
                        if was == 1 and m.slot(h).state != 1:
                            end[h] = now
                    if now == 9 * 86_400 + 43_200:
                        free = m.auth(0).open_to_buy
            runs.append(({h: (m.slot(h).state, m.slot(h).flags, m.slot(h).posted, end.get(h)) for h in range(m.P0, m.P0 + m.N)}, free, m.ledger(0).posted_balance))
        for h in runs[0][0]:
            if runs[0][0][h] != (0, 0, 0, None):
                out.append((sec.split(':')[0], h, runs[0][0][h], runs[1][0][h], runs[0][1], runs[1][1], runs[0][2], runs[1][2]))
    return out


def version_seven():
    rows = as_estimates()
    names = list(dict.fromkeys(r[0] for r in rows))
    changed = [r for r in rows if r[2] != r[3]]
    for r in changed:
        print(*r)
    print(len(names), 'examples;', 'an estimate ends otherwise in', *dict.fromkeys(r[0] for r in changed))
    print('posted cents differ in', [r[0] for r in rows if r[2][2] != r[3][2] or r[6] != r[7]])
    return True


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                # the table of planted images of the proof leaf (proof-design.md 23.4):
    ('X3', 9, None, False, {(9, 50, 1): 2}, 'V11'),       # example, epoch, earlier epoch, with ingress, (slot, offset, length): value
    ('E1', 21, None, False, {(9, 40, 1): 1}, 'INV-013'),
    ('E12', 10, 9, False, {(9, 48, 1): 6}, 'V18'),
    ('D1', 31, None, False, {(11, 60, 4): 86_400}, 'V26'),
    ('N5', 93, None, False, {(13, 50, 1): 4}, 'V27'),
    ('D1', 32, 31, False, {(11, 60, 4): 2_678_400}, 'V29'),
    ('D1', 6, 5, False, {(11, 60, 4): 122_401}, 'V30'),
    ('R1', 11, None, False, {(9, 28, 4): 39_999}, 'VP2'),
    ('W26', 24, None, False, {(10, 50, 1): 0}, 'VP6'),
    ('E1', 21, None, False, {(10, 0, 1): 129}, 'VK1'),
    ('X3', 9, None, False, {(9, 48, 1): 6}, 'VK2'),
    ('E11', 9, None, False, {(9, 50, 1): 8}, 'VK3'),
    ('D1', 6, None, False, {(11, 46, 2): 2}, 'VK4'),
    ('X3', 9, None, False, {(9, 4, 4): 100_000_000}, 'VK5'),
    ('W3', 36, None, False, {(9, 0, 1): 75}, 'VK6'),
    ('R2', 25, None, False, {(10, 4, 4): 9_999}, 'VK7'),
    ('E1', 22, 21, False, {(9, 46, 2): 1}, 'VK8'),
    ('E1', 3, None, True, {(9, 0, 1): 1}, 'VK9'),
    ('E1', 21, None, True, {(10, 4, 4): 1}, 'VK10')]


def upto(name, epoch):
    """The section of an example, its model and history after the CHECKPOINT of an epoch."""
    sec = next(s for s in ex.sections() if s.split(':')[0] == name)
    d = ex.records(sec)[0]
    midnight = (d['START_DAY'] + epoch - 1) * kinds_a.DAY_NS     # further than the last table of the example, if need be
    evs = ex.stream(re.search(r'^Run: .*?(?=^\| After the TICK)', sec, re.M | re.S).group(0), midnight)[1]
    m, n = new_a(d), 0
    h = inv.History(m)
    for r, *_ in evs:
        h.feed(r, m.push(r))
        n += r[22] == 0xFF
        if n == epoch:
            return m, h
    raise AssertionError((name, epoch, n))


def planted():
    ok = True
    for name, epoch, before, ingress, edits, want in PLANTED:
        m, h = upto(name, epoch)
        old = [inv.snap(upto(name, before)[0])] if before else []
        right = inv.check(m, old, h)
        was = {k: int.from_bytes(m.slot(k[0]).b[k[1]:k[1] + k[2]], 'little') for k in edits}
        for (slot, off, size), v in edits.items():
            m.slot(slot).b[off:off + size] = v.to_bytes(size, 'little')
        got = [v.split()[0] for v in inv.check(m, old, h if ingress else None)]
        fine = not right and got == [want] and was != edits
        ok &= fine
        print('ok ' if fine else 'BAD', name, 'epoch', epoch, 'was', was, 'planted', edits, 'right:', right or 'silent', 'planted:', *got)
    print(len(PLANTED), 'planted images;', 'each named by its invariant alone' if ok else 'NOT all right')
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out = []

    def add(name, d, recs, runs=None):
        runs = runs or [(d['R'], None)]
        got = [ex.five.play(make, d, recs, runs) for make in (new_a, new_b)]
        assert got[0] == got[1], name
        out.append(dict(five.pack(got[0], recs, d, name), **({'lives': runs} if len(runs) > 1 else {})))
    for sec in ex.sections():
        got = ex.records(sec)
        if got:
            add(sec.split(':')[0], got[0], [e[0] for e in got[1]], got[2])
    seed = 0
    while len(out) < n:
        d, recs = kinds_streams.regular(seed) if seed % 10 == 9 else kinds_streams.make(seed)
        add(f"{'regular' if seed % 10 == 9 else 'mixed'} {seed}", d, recs[:300])
        seed += 1
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. lives: [rules version, barriers it commits] of a run that changes its version. Synthetic data.")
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
            run = ex.five.play(make, d, recs, [tuple(x) for x in v.get('lives', [(d['R'], None)])])
            if json.loads(json.dumps({**v, **five.pack(run, recs, d, v['name'])})) != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'due': lambda: due(*(arg or [40])), 'examples': examples, 'seven': version_seven, 'raised': lambda: raised(*arg),
          'misreadings': lambda: misreadings(*(arg or [60])), 'planted': planted, 'write': lambda: write(*(arg or [160])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
