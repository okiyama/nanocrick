"""Compares parts_a and parts_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 parts_check.py compare [N [FIRST]]  N mixed, N // 4 regular and N // 10 edges streams: the addressed slot after every data record, the
                                 table after every control record, the outputs at the end; the invariants at every CHECKPOINT;
                                 a restart after every barrier (sampled above 12), from the bytes of the table alone; version 5
                                 beside version 7 on the plain streams (LIFE-039); no flag where LIFE-112 allows none, and so on
                                 none of the regular ones
python3 parts_check.py misreadings [N]  wrong readings planted in parts_b.py: in how many of N streams each shows, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 parts_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/approval-parts-examples.md, but for
                                 the examples that need stand-in, which it names; these models have none (parts_a.py)
python3 parts_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 parts_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 parts_check.py write [N], vectors   writes vectors.json from the examples and streams up to N, and N // 16 edges streams; both models against it
"""
import collections
import hashlib
import json
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'mid-year-rule'))
import limit_check as five                                  # the comparison tools of versions 4 and 5
import parts_a
import parts_b
import parts_examples as ex
import parts_invariants as inv
import parts_streams
from parts_a import u

life = five.life
new_a = lambda d, mod=parts_a: mod.Model(**d)
new_b = lambda d, mod=parts_b: mod.Card(mod.Params(**{life.NAMES[k]: v for k, v in d.items()}))
table = five.table
ex.refusals(parts_b)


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


def premise(d, recs):
    """LIFE-039: version 7 accepts no REVERSAL and no CLEARING with a byte 80 or 81 other than 0."""
    m = new_a(d)
    return not any(m.push(r) in ('applied', 'ignored') and r[22] == 1 and (u(r, 20, 2) == 8 or u(r, 20, 2) == 4 and any(r[80:82])) for r in recs)


def in_time(d, recs):
    """The approvals with a part for which the premise of LIFE-112 holds, from the records and the state before each of them."""
    m, taken, late, back, yes, asked = new_a(d), {}, set(), {}, set(), {}
    for r in recs:
        h, cat = u(r, 16, 4), u(r, 20, 2)
        if cat == 4 and m.P0 <= h < m.slot_count:
            before = m.slot(h).state
        n = len(m.egress)
        did = m.push(r)
        if len(m.egress) > n:                               # an approved request
            yes.add(u(r, 68, 4))
        if r[22] != 1 or did not in ('applied', 'ignored'):
            continue
        if cat == 3:
            asked.setdefault(h, u(r, 24, 8))
        elif cat == 8:
            back[h] = max(back.get(h, 0), u(r, 24, 8))
        elif cat == 4:
            taken.setdefault(h, {}).setdefault(r[80], u(r, 24, 8))
            if h not in yes or h not in asked or before in (2, 4, 5):
                late.add(h)
    return {h for h, t in taken.items() if h not in late and sum(t.values()) + back.get(h, 0) <= asked[h]}


def lives(make, d, recs, stops):
    """The run in lives that end after the CHECKPOINTs at the indices `stops`, each from the bytes of the last table."""
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def like_five(t, d):
    """The table t of a version 7 run without `parts` and without bit 3 of `legs`."""
    t, m = bytearray(t), new_a(d)
    for h in range(m.P0, m.slot_count):
        t[64 * h] &= ~8
        t[64 * h + 24:64 * h + 28] = bytes(4)
    return bytes(t)


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *parts_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *parts_streams.regular(seed)
    for seed in range(first, first + n // 10):
        yield f'edges {seed}', *parts_streams.edges(seed)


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
        if d['R'] == 7:
            for h in range(a.P0, a.slot_count):
                q = a.slot(h)
                seen[f'approvals ending in state {q.state}, flags {q.flags}'] += 1
                seen['approvals with 2 parts or more'] += bin(q.parts).count('1') > 1
                seen['approvals with a second final part'] += bool(q.legs & 16)
                seen['approvals with a reversal'] += bool(q.legs & 32)
            held = in_time(d, recs)
            seen['approvals LIFE-112 speaks of, on mixed streams'] += len(held) * name.startswith('mixed')
            # flags are never cleared, so the end shows every barrier
            bad += [(name, 'LIFE-112', h) for h in range(a.P0, a.slot_count) if a.slot(h).flags and (h in held or name[0] == 'r')]
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in at if len(at) <= 12 else rng.sample(at, 12):
                    seen['restarts'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                if lives(make, d, recs, at) != whole:       # a restart after every barrier
                    bad.append((name, 'restart after every barrier'))
        if name.startswith('mixed') and name.endswith('1'):
            within = premise(d, recs)
            seen['pairs of version 5 and version 7' + ('' if within else ' outside the premise of LIFE-039')] += 1
            for make in (new_a, new_b) if within else ():
                old, new = make({**d, 'R': 5}), make(d)
                for i, r in enumerate(recs):
                    old.push(r), new.push(r)
                    if r[22] == 0xFF or i == len(recs) - 1:
                        if (table(old), old.egress, old.dlq) != (like_five(table(new), d), new.egress, new.dlq):
                            bad.append((name, 'LIFE-039'))
        if total % 250 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- the worked examples: parts_examples.py -------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('parts_a', new_a), ('parts_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.alone()]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:8])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    print('not played, since they need stand-in:', *(s.split(':')[0] for s in ex.sections() if s not in ex.alone()))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
CLOSE = "elif closes_day and now - since >= self.p.hold_days * 86_400:"
AGAIN = "        if word >> 64 + part & 1:\n            return\n"
MAXI = "            if val > self.g(h, 28, 4):\n                self.s(h, 28, 4, val)\n"
READ = "asked, claimed, back = self.g(h, 4, 4), self.g(h, 16, 4), self.g(h, 28, 4)"
LEFT = "            left = asked - back - claimed\n"
ENDS = "state = CLEARED if claimed else REVERSED"
OVER = "        above = claimed + back > asked and claimed > 0      # more is posted than the approval stands at\n"
AFTER = "            if fresh:\n                flags |= 4\n                since = now\n"
FRESH = "        if fresh:\n            self.post_amount(led, fresh)\n"
OUT = "        self.t[64 * h + 48:64 * h + 64]"
WITHOUT = "                flags |= 1\n                since = now\n"
TWIN = "        if kind == 8:\n            twin[20] = 3\n"
DIFF = "        fresh = claimed - posted\n"
W = [  # what is misread, then pairs of text of parts_b.py and text put in its place
    ("a posted part renews the term", (OUT, "        since = now if was == OPEN and fresh else since\n" + OUT)),
    ("a partial reversal renews the term", (OUT, "        since = now if was == OPEN and state == OPEN and not fresh and left != hold else since\n" + OUT)),
    ("the term runs from the part taken last", (CLOSE, "elif closes_day and now - max(since, self.g(h, 20, 4)) >= self.p.hold_days * 86_400:")),
    ("expiry at a step that closes no day", (CLOSE, CLOSE.replace("closes_day and ", ""))),
    ("the term ends after equality, not at it", (CLOSE, CLOSE.replace(">=", ">"))),
    ("nothing expires once a part is posted", (CLOSE, CLOSE.replace("closes_day", "closes_day and not claimed"))),
    ("nothing expires in version 7", (CLOSE, "elif False:")),
    ("expiry before the posting", ("        if was == OPEN:\n", "        if was == OPEN and closes_day and now - since >= self.p.hold_days * 86_400:\n            was = state = EXPIRED\n            since = now\n        if was == OPEN:\n")),
    ("a repeated part adds its amount", (AGAIN, "")),
    ("a repeat that says final ends the approval", (AGAIN, "        if word >> 64 + part & 1:\n            if not more:\n                self.bits(h, 8)\n            return\n")),
    ("a repeated part is dropped only when its amount is the sum so far", (AGAIN, "        if word >> 64 + part & 1 and val == word % 2**32:\n            return\n")),
    ("a second final part leaves no mark", ("18 if self.g(h, 0, 1) & 8 else 10", "10")),
    ("a part after the final one is not taken", (AGAIN, AGAIN.replace("part & 1:", "part & 1 or self.g(h, 0, 1) & 8:"))),
    ("a part after the end is not posted", (DIFF, "        if was in (CLEARED, EXPIRED, REVERSED):\n            claimed = posted\n" + DIFF)),
    ("reversals add up", (MAXI, "            self.s(h, 28, 4, min(2**32 - 1, val + self.g(h, 28, 4)))\n")),
    ("the last reversal holds, not the greatest", (MAXI, "            self.s(h, 28, 4, val)\n")),
    ("a reversal names what stays approved", (READ, READ + "\n        back = max(0, asked - back) if legs & 32 else 0")),
    ("a reversal is cut to the requested amount", (MAXI, "            val = min(val, self.g(h, 4, 4)) if self.g(h, 0, 1) & 1 else val\n" + MAXI)),
    ("a reversal before its request is lost", (MAXI, "            if not self.g(h, 0, 1) & 1:\n                return\n" + MAXI)),
    ("a reversal pays back what is posted", (FRESH, FRESH + "        if above and was == OPEN and back:\n            self.add(led, 0, 8, -(claimed + back - asked))\n")),
    ("a reversal releases nothing once a part is posted", (READ, READ + "\n        back = 0 if posted else back")),
    ("a final part leaves the rest held", ("if legs & 8 or left <= 0:", "if left <= 0:")),
    ("every part ends the approval", ("if legs & 8 or left <= 0:", "if claimed or left <= 0:")),
    ("an approval used up without a final part stays open", ("if legs & 8 or left <= 0:", "if legs & 8 or left < 0 or left == 0 and not claimed:")),
    ("a part does not lower the hold", ("        self.add(led, 8, 8, left - hold)\n", "        if state == OPEN:\n            left = asked - back\n        self.add(led, 8, 8, left - hold)\n")),
    ("an approval ended by a reversal is REVERSED, whatever is posted", (ENDS, "state = CLEARED if claimed and not legs & 32 else REVERSED")),
    ("nothing left and nothing posted is CLEARED", (ENDS, "state = CLEARED")),
    ("OVER_CLEARED compares with the request", (OVER, "        above = claimed > asked\n")),
    ("OVER_CLEARED only in a step that posts", ("            if above and not flags & 1:\n", "            if fresh and above and not flags & 1:\n")),
    ("OVER_CLEARED also without an approval", ("            if above and not flags & 1:\n", "            if above:\n")),
    ("a part after the final one carries no AFTER_END", (AFTER, "            if fresh:\n                flags |= 4 * (was != CLEARED)\n                since = now\n")),
    ("a part after the end leaves settled_s", (AFTER, "            if fresh:\n                flags |= 4\n")),
    ("a posting to a pending approval leaves settled_s", (WITHOUT, WITHOUT.replace("= now", "= now if was == DECLINED else since"))),
    ("a posting to a declined approval leaves settled_s", (WITHOUT, WITHOUT.replace("= now", "= now if was == PENDING else since"))),
    ("a declined request leaves settled_s", ("DECLINED, now\n", "DECLINED, now if answer == 1 else since\n")),
    ("AFTER_END also on a declined approval", ("                flags |= 1\n", "                flags |= 5 if was == DECLINED and posted else 1\n")),
    ("a second part without an approval carries no AFTER_END", (AFTER, "            if fresh:\n                flags |= 0 if flags & 1 else 4\n                since = now\n")),
    ("each part counts as a purchase", (FRESH, FRESH + "            self.add(led, 26, 2, bin(self.g(h, 24, 4)).count('1') - self.seen.get(h, 0) - 1)\n            self.seen[h] = bin(self.g(h, 24, 4)).count('1')\n"), ("self.held = p, v, None\n", "self.held = p, v, None\n        self.seen = {}\n")),
    ("an approval counts as one purchase, however often it is posted", (FRESH, FRESH + "            self.add(led, 26, 2, -(posted > 0))\n")),
    ("a posting to a declined approval is no purchase", (FRESH, FRESH + "            self.add(led, 26, 2, -(was == DECLINED))\n")),
    ("a statement shows the whole posted amount of an approval", (FRESH, FRESH + "            self.add(led, 16, 8, posted)\n")),
    ("a part before its request waits for it", (DIFF, "        if was == PENDING:\n            claimed = 0\n" + DIFF)),
    ("a part that is not final leaves a pending approval pending", ("state = CLEARED if was == PENDING else DECLINED", "state = CLEARED if was == PENDING and legs & 8 else was")),
    ("part numbers end at 15", ("part < 32 and more < 2", "part < 16 and more < 2")),
    ("part 32 is part 0", ("part < 32 and more < 2", "part <= 32 and more < 2"), ("        part, more, _ = self.held\n", "        part, more, _ = self.held\n        part %= 32\n")),
    ("a more above 1 counts as 1", ("part < 32 and more < 2", "part < 32")),
    ("the timestamp of a reversal is not judged", (TWIN, TWIN + "            twin[8:16] = self.open_ns.to_bytes(8, 'little')\n")),
    ("the last second of the range is accepted on a part", (TWIN, "        if kind == 4 and rec[8:16] == self.end_ns.to_bytes(8, 'little'):\n            twin[8:16] = self.open_ns.to_bytes(8, 'little')\n" + TWIN)),
    ("a part or a reversal stamped before the first day is refused", (TWIN, "        if int.from_bytes(rec[8:16], 'little') < self.start_ns:\n            twin[8:16] = bytes(8)\n" + TWIN)),
    ("version 5 reads the two bytes", ("if self.R < 7 or self.ended", "if self.R < 5 or self.ended")),
    ("a part uses up a place of the request limit", ("        self.bits(h, 2 if more", "        au = 1 + (h - self.ap0) // self.p.n\n        self.s(au, 42, 2, min(self.g(au, 40, 2), self.g(au, 42, 2) + 1))\n        self.bits(h, 2 if more")),
    ("a reversal gives back a place of the request limit", (MAXI, MAXI + "                au = 1 + (h - self.ap0) // self.p.n\n                self.s(au, 42, 2, max(0, self.g(au, 42, 2) - 1))\n")),
    ("a reversal returns the credit at intake", (MAXI, "            if val > self.g(h, 28, 4):\n                if self.g(h, 48, 1) == OPEN:\n                    self.add(1 + (h - self.ap0) // self.p.n, 8, 8, min(val, self.g(h, 52, 4)))\n                self.s(h, 28, 4, val)\n")),
]


def plant(pairs):
    src = open(parts_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted7')
    mod.__file__ = parts_b.__file__
    sys.modules['planted7'] = mod
    exec(compile(src, 'planted7', 'exec'), mod.__dict__)
    return mod


def misreadings(n):
    cases = [c[1:] for c in pool(n)]
    missed, silent = 0, []
    for what, *pairs in W:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = [c for c in cases if life.differ(new_a(c[0]), make(c[0]), c[1]) is not None]
        found = collections.Counter(v for c in hit[:20] for v in judged(*c, onto=make))
        shown = [s.split(':')[0] for s in ex.alone() if ex.example(s, make)[1]]
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {len(cases)}  {what}  (invariants, first {min(20, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, 'of', len(W), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
PLANTED = [                                                # the table of planted parts of the proof leaf (proof-design.md 17.4):
    ('P10', 4, None, False, {(7, 0, 1): 27}, 'VP1'),       # example, epoch, earlier epoch, with ingress, (slot, offset, length): value
    ('B1', 3, None, False, {(7, 28, 4): 29_999}, 'VP2'),
    ('P7', 6, None, False, {(7, 0, 1): 3}, 'VP3'),
    ('P4', 5, None, False, {(7, 52, 4): 17_999}, 'VP4'),
    ('P4', 5, None, False, {(7, 16, 4): 12_001}, 'VP5'),
    ('B7', 6, None, False, {(7, 50, 1): 0}, 'VP6'),
    ('B12', 12, 11, False, {(7, 28, 4): 29_999}, 'VP7'),
    ('B12', 12, None, True, {(7, 28, 4): 29_999}, 'VP8'),
    ('P4', 5, None, False, {(7, 32, 1): 1}, 'INV-013'),
    ('P4', 5, None, False, {(7, 51, 1): 1}, 'INV-013'),
    ('X2', 5, None, False, {(7, 24, 1): 1}, 'INV-013')]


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
            if want == 'VP4':                              # the account's sums follow the planted hold
                m.ledger(0).confirmed_holds -= 1
                m.slot(1).open_to_buy += 1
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
    for sec in ex.alone():
        got = ex.records(sec)
        if got:
            add(sec.split(':')[0], got[0], [e[0] for e in got[1]])
    seed = 0
    while len(out) < n:
        d, recs = parts_streams.regular(seed) if seed % 10 == 9 else parts_streams.make(seed)
        add(f"{'regular' if seed % 10 == 9 else 'mixed'} {seed}", d, recs[:300])
        seed += 1
    for seed in range(n // 16):
        d, recs = parts_streams.edges(seed)
        add(f'edges {seed}', d, recs[:300])
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data. The models that wrote this have nothing of stand-in: every issuer answers in time, and "
            "AUTH.network_next, which a table of version 7 counts up, stays 0 here, also in table_sha256.")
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
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted, 'write': lambda: write(*(arg or [160])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
