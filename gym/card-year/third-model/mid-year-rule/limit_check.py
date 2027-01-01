"""Compares limit_a and limit_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 limit_check.py compare [N [FIRST]]  N streams: the addressed slot after every data record, the table after every control
                                 record, egress and dead letters at the end; V1 to V30 and VL1 to VL5 at every CHECKPOINT;
                                 LIMIT-002, SWITCH-001 and SWITCH-002 (version 4 and version 5 agree at every early barrier) and
                                 the changed runs of SWITCH-003 to -007, each life from the bytes of a table alone, on both models
python3 limit_check.py misreadings [N]  wrong readings planted in limit_b.py: in how many of N streams each differs, which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks, or named
                                 vectors where it breaks no example; fails when one shows on no stream or breaks neither
python3 limit_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/mid-year-rule-examples.md
python3 limit_check.py raised    raises every number of the examples' results by one, one at a time; each has to be noticed
python3 limit_check.py planted   images with one field another, and the wrong programs that no invariant sees (proof-design.md 9.6)
python3 limit_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import hashlib
import json
import os
import random
import subprocess
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-life'))
import check as life                                        # the comparison tools of version 4
import limit_a
import limit_b
import limit_examples as ex
import limit_invariants as inv
import limit_streams

NAMES = life.NAMES
new_a = lambda d, mod=limit_a: mod.Model(**d)
new_b = lambda d, mod=limit_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table = life.table


def state(m):
    return table(m), b''.join(m.egress), b''.join(m.dlq)


def lives(make, d, recs, plan):
    """Runs the stream in lives. plan: [(version, index of the CHECKPOINT it ends after), ..., (version, None)]. Each life is
    a new model that is given the last table's bytes and epoch; the outputs are kept as files are. Returns the tables at all
    barriers and the outputs."""
    egress, dlq, tables, i, last = [], [], {}, 0, None
    for version, stop in plan:
        m = make({**d, 'R': version})
        if last:
            m.load(*last)
        m.egress, m.dlq = egress, dlq
        while i < len(recs):
            m.push(recs[i])
            i += 1
            if recs[i - 1][22] == 0xFF and i - 1 in d_ok(recs):
                last = table(m), u(recs[i - 1], 0, 8)
                tables[i - 1] = last[0]
                if i - 1 == stop:
                    break
    return tables, table(m), b''.join(egress), b''.join(dlq)


u = limit_a.u
OK = {}


def d_ok(recs):
    """Indices of the CHECKPOINTs that are accepted."""
    if OK.get('of') is not recs:
        got, epoch = [], 0
        for i, r in enumerate(recs):
            if r[22] == 0xFF and u(r, 0, 8) > epoch:
                epoch = u(r, 0, 8)
                got.append(i)
            elif r[22] == 0xFE:
                break
        OK.update(of=recs, got=got)
    return OK['got']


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


def compare(n, first=0):
    diffs, bad, seen = [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = limit_streams.make(seed)
        rng = random.Random(seed)
        a, b = new_a(d), new_b(d)
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((seed, at))
        bad += [(seed, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        for z in range(a.A):
            seen['accounts with a limit'] += a.auth(z).request_limit > 0
            for q in range(a.N):
                seen[f'response {a.approval(z, q).response}'] += a.approval(z, q).response > 0
        if d['R'] < 5:
            continue
        probe, six = new_a(d), len(recs)                    # the first accepted LIMIT_SET
        for i, r in enumerate(recs):
            did = probe.push(r)
            if r[22] == 1 and r[20:22] == b'\6\0' and did in ('applied', 'ignored'):
                six = i
                break
        early = [i for i in d_ok(recs) if i < six]
        late = [i for i in d_ok(recs) if i > six]
        plain = [r for r in recs if r[20:22] != b'\6\0' or r[22] != 1]
        for make in (new_a, new_b):
            whole = lives(make, d, recs, [(5, None)])
            if any(any(t[64 * h + 40:64 * h + 48]) for i in early for t in (whole[0][i],) for h in range(1, a.A + 1)):
                bad.append((seed, 'SWITCH-002'))
            old = lives(make, d, recs, [(4, None)])         # SWITCH-001: the same at every early barrier
            if any(old[0][i] != whole[0][i] for i in early):
                bad.append((seed, 'SWITCH-001'))
            if [state(m) for m in played(make, d, plain)][0] != [state(m) for m in played(make, {**d, 'R': 4}, plain)][0]:
                bad.append((seed, 'LIMIT-002'))
            plans = [[(4, e), (5, None)] for e in (rng.sample(early, 2) if len(early) > 2 else early)]
            if len(early) > 3:                              # back and forth, and a restart in each part
                w = sorted(rng.sample(early, 4))
                plans += [[(4, w[0]), (5, w[1]), (4, w[2]), (5, None)], [(4, w[0]), (4, w[3]), (5, None)]]
            if early and late:
                w = sorted(rng.sample(late, min(3, len(late))))
                plans.append([(4, early[-1])] + [(5, e) for e in w] + [(5, None)])
            for plan in plans:
                seen['changed runs'] += 1
                e = [i for v, i in plan if v == 4][-1]
                at = whole[0][e]
                g = lambda h, o, k: int.from_bytes(at[64 * h + o:64 * h + o + k], 'little')
                seen['changes with a hold open that has expired at the end'] += any(
                    g(h, 48, 1) == 1 and whole[1][64 * h + 48] == 4 for h in range(a.P0, a.slot_count))
                seen['changes inside a window'] += any(g(h, 16, 8) for h in range(1, a.A + 1))
                seen['changes with a payment owed'] += any(g(h, 32, 6) >> 43 for h in range(a.A + 1, 2 * a.A + 1))
                seen['changes with a late fee of the cycle'] += any(g(h, 58, 2) for h in range(a.A + 1, 2 * a.A + 1))
                if lives(make, d, recs, plan) != whole:
                    bad.append((seed, 'SWITCH-003', plan))
            if late:                                        # a change after the limit loses it: seen, not demanded
                seen['changes after the limit'] += 1
                seen['changes after the limit that differ'] += lives(make, d, recs, [(4, late[0]), (5, None)]) != whole
        if (seed + 1 - first) % 250 == 0:
            print(seed + 1 - first, len(diffs), len(bad), flush=True)
    print(n, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def played(make, d, recs):
    m = make(d)
    for r in recs:
        m.push(r)
    return [m]


# -- the worked examples: limit_examples.py -------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('limit_a', new_a), ('limit_b', new_b)):
        res = [(s.split(':')[0], *ex.example(s, make)) for s in ex.sections()] + [('Y3, Y13, Y14', *ex.year(make)), ('sentences', *ex.prose(make))]
        for n, _, err in res:
            if err:
                ok = False
                print(name, n, err[:6])
        print(name, 'examples equal', sum(not e for *_, e in res), 'of', len(res), 'values', sum(c for _, c, _ in res))
    return ok


def raised():
    n, silent = ex.raised(new_a)
    print(n, 'numbers raised by one;', len(silent), 'not noticed', silent[:10])
    return not silent


# -- misreadings ---------------------------------------------------------------------------------------------------
TALLY = "        self.s(h, 40, 6, limit + (count if full else count + 1) * ONE + (n + 1) * HIGH)\n"
TEST = "if self.R >= 5 and self.refused(h, n):"
GIVE = "            if free and issuer == 1 + a % self.p.issuers and self.g(h, 0, 1) == 1:\n"
RESET = "            self.s(h, 40, 6, word - word // ONE % ONE * ONE)\n"
SET = "            if self.g(h, 40, 2) == 0:\n                self.add(h, 40, 6, limit)\n"
BASE_ = "n - self.g(h, 2, 2)"
LEN = "        if self.R >= 5 and len(self.dlq) > k"
W = [  # what is misread, then pairs of text of limit_b.py and text put in its place
    ("a request below window_base is not tested", (TEST, f"if self.R >= 5 and {BASE_} >= 0 and self.refused(h, n):")),
    ("a request beyond the log is not tested", (TEST, f"if self.R >= 5 and {BASE_} < 16 and self.refused(h, n):")),
    ("a request with a taken log entry is not tested", (TEST, f"if self.R >= 5 and not (0 <= {BASE_} < 16 and self.g(h, 16, 8) >> 4 * ({BASE_}) & 15) and self.refused(h, n):")),
    ("a request of an account that is not open is not tested", (TEST, "if self.R >= 5 and self.g(h, 0, 1) and self.refused(h, n):")),
    ("a request with the wrong issuer is not tested", (TEST, "if self.R >= 5 and issuer == 1 + a % self.p.issuers and self.refused(h, n):")),
    ("a request declined for its amount is not counted", (TEST, "if self.R >= 5 and (x <= self.g(h, 8, 8, True) - self.g(h, 28, 4) or n < self.g(h, 44, 2)) and self.refused(h, n):")),
    ("limit_next stays when the limit is used up", (TALLY, "        if not full:\n    " + TALLY)),
    ("limit_next is the number itself", ("(n + 1) * HIGH", "n * HIGH")),
    ("an overtaken request is counted and not refused", ("        if n < seen:\n            return True\n", ""), ("(n + 1) * HIGH", "max(seen, n + 1) * HIGH")),
    ("an overtaken request is within the limit and not counted", ("        if n < seen:\n            return True\n", "        if n < seen:\n            return False\n")),
    ("an overtaken request uses one up", ("        if n < seen:\n            return True\n", "        if n < seen:\n            self.s(h, 42, 2, min(limit, count + 1))\n            return True\n")),
    ("numbers left out are counted", ("count + 1) * ONE", "min(limit, count + n + 1 - seen)) * ONE")),
    ("one request more than the limit is approved", ("        full = count == limit\n", "        full = count > limit\n")),
    ("the close also clears limit_next", (RESET, "            self.s(h, 40, 6, word % ONE)\n")),
    ("the close also clears the limit", (RESET, "            self.s(h, 40, 6, word // HIGH * HIGH)\n")),
    ("the count is never reset", (RESET, "            pass\n")),
    ("the count starts again on the first of the month", ("        if self.R >= 5 and self.g(led, 24, 2) > c:\n", "        if self.R >= 5 and life.dom(d) == 1:\n")),
    ("the count starts again with every settlement step that closes a day", ("        if self.R >= 5 and self.g(led, 24, 2) > c:\n", "        if self.R >= 5:\n")),
    ("the close resets every account", (RESET, "            for h in range(1, self.p.a + 1):\n                self.s(h, 42, 2, 0)\n")),
    ("a later LIMIT_SET replaces the first", (SET, "            self.s(h, 40, 2, limit)\n")),
    ("a LIMIT_SET starts the count again", (SET, SET + "            self.s(h, 42, 2, 0)\n")),
    ("a LIMIT_SET needs an open account", ("            if self.g(h, 40, 2) == 0:\n", "            if self.g(h, 40, 2) == 0 and self.g(h, 0, 1):\n")),
    ("a second LIMIT_SET is dead-lettered", ("            self.dlq.pop()\n            h, limit = struct.unpack_from(\"<I\", rec, 16)[0], struct.unpack_from(\"<q\", rec, 24)[0]\n", "            h, limit = struct.unpack_from(\"<I\", rec, 16)[0], struct.unpack_from(\"<q\", rec, 24)[0]\n            if not self.g(h, 40, 2):\n                self.dlq.pop()\n")),
    ("the limit starts with the requests of the window", (SET, SET + "                self.s(h, 42, 2, min(limit, self.g(h, 4, 2) - self.g(h, 2, 2)))\n")),
    ("the limit starts from window_next", (SET, SET + "                self.s(h, 44, 2, self.g(h, 4, 2))\n")),
    ("code 5 before the route", (GIVE, "            if free:\n")),
    ("code 5 before the open account", (GIVE, "            if free and issuer == 1 + a % self.p.issuers:\n")),
    ("funds before code 5", (GIVE, GIVE[:-2] + " and x <= self.g(h, 8, 8, True) - self.g(h, 28, 4):\n")),
    ("a refused request leaves no log entry", ("                self.add(h, 16, 8, 5 << 4 * i)\n", "")),
    ("a refused request leaves window_next", ("                self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))\n", "")),
    ("a refused request has the code of the funds", ("5 << 4 * i", "2 << 4 * i")),
    ("a limit of 65,536 is accepted", ("0 < limit < 65_536", "0 < limit <= 65_536")),
    ("a limit of 0 is accepted", ("0 < limit < 65_536", "0 <= limit < 65_536")),
    ("the payload of a LIMIT_SET is not read", (" and not any(rec[64:])", "")),
    ("a LIMIT_SET stamped in the day before the range is dead-lettered", ("not self.open_ns <= ts < self.end_ns", "not self.open_ns + DAY_NS <= ts < self.end_ns")),
    ("a LIMIT_SET after END_OF_STREAM counts", (LEN, "        if self.R >= 5 and self.ended and rec[20:22] == b\"\\6\\0\" and self.good(rec) and not self.g(rec[16], 40, 2):\n            self.add(rec[16], 40, 6, int.from_bytes(rec[24:26], \"little\"))\n" + LEN)),
    ("limit_next is kept in 8 bits", ("(n + 1) * HIGH", "(n + 1) % 256 * HIGH")),
    ("kind 6 is known to version 4", ("        if self.R >= 5 and len(self.dlq) > k", "        if self.R >= 4 and len(self.dlq) > k")),
]


def plant(pairs):
    src = open(limit_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted5')
    mod.__file__ = limit_b.__file__
    sys.modules['planted5'] = mod
    exec(compile(src, 'planted5', 'exec'), mod.__dict__)
    return mod


def misreadings(n):
    cases = [limit_streams.make(s) for s in range(n)]
    right = [state(played(new_a, d, recs)[0]) for d, recs in cases]
    missed = 0
    for what, *pairs in W:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit = [c for c, r in zip(cases, right) if state(played(make, *c)[0]) != r]
        found = collections.Counter(v for c in hit[:20] for v in judged(*c, onto=make))
        shown = [s.split(':')[0] for s in ex.sections('K') if ex.example(s, make)[1]]
        shown = shown or ['vector ' + name for name, d, recs in named_streams() if state(played(make, d, recs)[0]) != state(played(new_a, d, recs)[0])]
        missed += not hit or not shown
        print(f"{len(hit):5} of {n}  {what}  (invariants, first {min(20, len(hit))}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {' '.join(shown) or 'none'})", flush=True)
    print(len(W) - missed, 'of', len(W), 'misreadings shown by a stream and by an example or a named vector')
    return not missed


# -- images that a checker of the invariants is given (../../../../docs/intent/gym/card-year/proof/proof-design.md, 9.6) -----
PLANTED = [  # example, version, epoch, epoch of the earlier image, (slot, byte, u16 planted), with the ingress, reported
    ('K2', 5, 13, None, (1, 44, 1), False, 'VL1'),
    ('Y1', 5, 40, None, (1, 42, 3), False, 'VL2'),
    ('Y1', 5, 41, None, (1, 44, 5), False, 'VL3'),
    ('Y1', 5, 41, 40, (1, 42, 1), False, 'VL4'),
    ('Y1', 5, 40, 39, (1, 42, 1), True, 'VL5'),
    ('Y1', 5, 40, 39, (1, 44, 6), False, 'VL2'),
    ('Y1', 5, 40, None, (1, 46, 1), False, 'INV-013'),
    ('Y1', 4, 38, None, (1, 42, 1), False, 'INV-013'),
]
SILENT = {'an overtaken request is within the limit and not counted': 'K8 K31', 'funds before code 5': 'K4',
          'a refused request leaves no log entry': 'K1 K4', 'a refused request has the code of the funds': 'K1 K4',
          'a second LIMIT_SET is dead-lettered': 'K19', 'a limit of 0 is accepted': 'K28'}


def planted():
    bad = 0
    for name, R, epoch, before, (slot, off, v), ingress, want in PLANTED:
        kw, ev = ex.stream(ex.named(name))
        m, h, old = new_a({**kw, 'R': R}), None, []
        h = inv.History(m)
        for r, *_ in ev:
            h.feed(r, m.push(r))
            if m.epoch == before and r[22] == 0xFF:
                old = [inv.snap(m)]
            if m.epoch == epoch and r[22] == 0xFF:
                break
        clean = inv.check(m, old, h)
        was = u(m.slot(slot).b, off, 2)
        m.slot(slot).b[off:off + 2] = v.to_bytes(2, 'little')
        got = sorted({x.split()[0] for x in inv.check(m, old, h if ingress else None)})
        bad += bool(clean) or got != [want]
        print(name, 'epoch', epoch, 'slot', slot, 'byte', off, 'right', was, 'planted', v, 'reported', got, 'wanted', want)
    for what, *pairs in W:
        for name in SILENT.get(what, '').split():
            make = lambda d, mod=plant(pairs): new_b(d, mod)
            kw, ev = ex.stream(ex.named(name))
            recs = [e[0] for e in ev]
            same, found = state(played(make, kw, recs)[0]) == state(played(new_a, kw, recs)[0]), judged(kw, recs, onto=make)
            bad += same or bool(found)
            print(name, what, '- as right' if same else '- another run,', 'invariants', sorted(found) or 'silent')
    d, recs = next((d, r) for name, d, r in named_streams() if name == 'an epoch again')
    for forgets in (False, True):                           # a restart that forgets the last epoch accepts its CHECKPOINT again
        def make(d):
            m = new_a(d)
            load = m.load
            m.load = lambda t, e: load(t, 0 if forgets else e)
            return m
        differs = ex.play(make, d, recs, [(4, 38), (5, None)]) != ex.play(make, d, recs, [(5, None)])
        bad += differs != forgets
        print('an epoch again, changed at 38,', 'the restart forgets the last epoch' if forgets else 'right', '- differs' if differs else '- equal')
    return not bad


# -- vectors -------------------------------------------------------------------------------------------------------
def pack(run, recs, d, name):
    t = run[1]
    cut = lambda b: [life.short(b[i:i + 128]) for i in range(0, len(b), 128)]
    h = lambda b: hashlib.sha256(b).hexdigest()
    return dict(name=name, params=d, records=[life.short(r) for r in recs],
                slots={str(k): life.short(t[64 * k:64 * k + 64]) for k in range(len(t) // 64) if any(t[64 * k:64 * k + 64])},
                egress=cut(run[2]), dead_letters=[[run[3][i + 45], run[3][i + 46] + 256 * run[3][i + 47]] for i in range(0, len(run[3]), 128)],
                table_sha256=h(t), egress_sha256=h(run[2]), dead_letters_sha256=h(run[3]))


def joined(command, folder):
    """The joined models write and check the vectors of a folder whose own models lack what later versions bring."""
    return not subprocess.run([sys.executable, os.path.join(HERE, '..', 'joined', 'joined_vectors.py'), command, folder]).returncode


def named_streams():
    """Two situations that no worked example can state, since `start` or the harness of the examples ends the stream first."""
    d, evs = ex.stream(ex.named('K1'))
    recs = [e[0] for e in evs]
    yield 'a limit after the end', d, recs + [limit_a.LIMIT(1, 9, evs[-1][1] - ex.HOUR), limit_a.LIMIT(2, 9, evs[-1][1] - ex.HOUR)]
    d, evs = ex.stream(ex.named('Y1'))
    recs = [e[0] for e in evs]
    at = 1 + next(i for i, r in enumerate(recs) if r[22] == 0xFF and u(r, 0, 8) == 38)
    yield 'an epoch again', d, recs[:at] + [recs[at - 1], limit_a.CHECKPOINT(20)] + recs[at:]


def pool():
    """The streams of the vectors: worked examples, the two named ones, then seeded ones."""
    for sec in ex.sections('KY'):
        d, evs = ex.stream(sec)
        if sec[0] == 'Y' and sec.split(':')[0] in ('Y1', 'Y5', 'Y9', 'Y12', 'Y16') or sec.split(':')[0] in ('K32', 'K33'):
            yield sec.split(':')[0], d, [e[0] for e in evs]
    yield from named_streams()
    for seed in range(10**6):
        d, recs = limit_streams.make(seed)
        yield f'seed {seed}', d, recs[:250]


def write(n):
    out = []
    for name, d, recs in pool():
        if len(out) == n:
            break
        runs = [ex.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0] == runs[1], name
        v = pack(runs[0], recs, d, name)
        six = next((i for i, r in enumerate(recs) if r[22] == 1 and r[20:22] == b'\6\0'), len(recs))
        early = [u(recs[i], 0, 8) for i in d_ok(recs) if i < six]
        if d['R'] == 5 and early:                           # a barrier at which the version may change, and its table
            v.update(change_at=early[-1], change_table_sha256=hashlib.sha256(runs[0][0][early[-1]]).hexdigest())
        out.append(v)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole records. "
            "change_at: the last epoch before the first record of kind 6; version 4 up to it and version 5 after it give the same state, "
            "and change_table_sha256 is the table there. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records')
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad, seen = [], collections.Counter()
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        plans = [[(d['R'], None)]] + ([[(4, v['change_at']), (5, None)]] if 'change_at' in v else [])
        for plan in plans:
            for make in (new_a, new_b):
                run = ex.play(make, d, recs, plan)
                want = {**v, **pack(run, recs, d, v['name'])}
                if want != v or 'change_at' in v and hashlib.sha256(run[0][v['change_at']]).hexdigest() != v['change_table_sha256']:
                    bad.append((v['name'], plan))
        codes = {int(h, 16) for k, h in ((k, s[98:100]) for k, s in v['slots'].items() if len(s) >= 100 and int(k) >= life.model_a.Model(**{**d, 'R': 4}).P0)}
        seen.update([f"version {d['R']}"] + ['with a change of version'] * ('change_at' in v) + ['with a response 5'] * (5 in codes)
                    + ['with kind 6 and a dead letter'] * any(r[20:23] == b'\6\0\1' for r in recs if v['dead_letters']))
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5], dict(sorted(seen.items())))
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [1000])), 'misreadings': lambda: misreadings(*(arg or [200])), 'examples': examples,
          'raised': raised, 'planted': planted, 'write': lambda: write(*(arg or [124])), 'vectors': vectors}[cmd]()
    sys.exit(not ok)
