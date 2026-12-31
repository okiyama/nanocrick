"""Compares acquirers_a and acquirers_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 acquirers_check.py compare [N [FIRST]]  N streams of acquirers_streams.make and N // 4 regular ones: the addressed slot
                                 after every data record, the table after every control record, the outputs at the end; the
                                 invariants at every CHECKPOINT; a restart after every barrier (sampled above 6) from the bytes
                                 of the table; ACQUIRER-053 on the regular ones
python3 acquirers_check.py beside [N [FIRST]]  N streams in which every record comes through its merchant's own bank, hostile and
                                 regular in turn: version 19 beside version 9 on the same stream without the banks (ACQUIRER-006)
python3 acquirers_check.py misreadings [N [FIRST STEP]]  wrong readings planted in acquirers_b.py: in how many of N streams each
                                 shows (or at which stream of the first 1,000 when N show nothing), which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 acquirers_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/acquirers-examples.md
python3 acquirers_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 acquirers_check.py dropped   leaves out every row of records and every row of results, one at a time; each has to be noticed
python3 acquirers_check.py planted   a wrong value, or a few that fit each other, in the table of an example: the invariants that the proof
                                 leaf names have to report it, and no other
python3 acquirers_check.py clauses   takes one clause at a time out of the checker of VQ1 to VQ9 and V13; the planted images have to show it
python3 acquirers_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
import refunds_check as nine                                # the comparison tools of versions 4, 5, 7 and 9
import acquirers_a
import acquirers_b
import acquirers_invariants as inv
import acquirers_streams
from acquirers_a import AT, crc, seal, u

five, life, table, lives = nine.five, nine.life, nine.table, nine.lives
NAMES = dict(nine.NAMES, Q='q')
new_a = lambda d, mod=acquirers_a: mod.Model(**d)
new_b = lambda d, mod=acquirers_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


def judged(d, recs, onto=None, gap=3):
    """Violated invariants at every barrier. onto: the table of this model is judged, with model A's bookkeeping."""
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
            bad.update(v.split()[0] for v in inv.check(m, old[-gap:], h))
            old.append(inv.snap(m))
            if keep is not None:
                m.egress = eg
                for k, s in m.slots.items():
                    s.b[:] = keep.get(k, bytes(64))
    return bad


def unsent(r):
    """The record without its bank's number, where it has one."""
    if r[22] in (1, 2) and u(r, 20, 2) in acquirers_streams.KINDS and r[44] & 1 and u(r, 40, 4) == crc(r):
        r = bytearray(r)
        r[AT:AT + 2] = bytes(2)
        return seal(r)
    return r


def beside_nine(d, recs):
    """ACQUIRER-006 on both models at every barrier and at the end."""
    m, ok = new_a(d), True
    for make in (new_a, new_b):
        old, new = make({**d, 'R': 9}), make(d)
        for i, r in enumerate(recs):
            old.push(unsent(r)), new.push(r)
            if r[22] == 0xFF or i == len(recs) - 1:
                t = bytearray(table(new)[:64 * m.Y0])
                for h in range(m.P0, m.Q0):
                    t[64 * h + 40:64 * h + 42] = bytes(2)
                ok &= bytes(t) == table(old) and [unsent(e) for e in new.egress] == old.egress and len(new.dlq) == len(old.dlq)
                ok &= all(x[45:48] == y[45:48] for x, y in zip(new.dlq, old.dlq))
    return ok


def beside(n=200, first=0):
    bad, seen = [], collections.Counter()
    for k in range(first, first + n):
        name, (d, recs) = (f'mixed {10 * k + 1}', acquirers_streams.make(10 * k + 1)) if k % 2 else (f'regular {k}', acquirers_streams.regular(k))
        m = new_a(d)
        recs = [r for r in recs if r[22] != 1 or not m.Y0 <= u(r, 16, 4)]
        if not beside_nine(d, recs):
            bad.append(name)
        for r in recs:
            m.push(r)
        seen['streams'] += 1
        seen['records'] += len(recs)
        seen['approvals posted'] += sum(m.slot(h).posted > 0 for h in range(m.P0, m.Q0))
        seen['refunds credited'] += sum(m.slot(h).state for h in range(m.Q0, m.Y0))
        seen['streams with a position other than 0'] += any(p.position for p in m.parties())
    print(dict(seen), len(bad), 'differ', bad[:5])
    return not bad


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *acquirers_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *acquirers_streams.regular(seed)


def tell(m, recs, seen):
    """What the streams reach."""
    for r in recs:
        did, kind = m.push(r), u(r, 20, 2)
        if m.R < 19 or r[22] != 1:
            continue
        if kind in acquirers_streams.KINDS and not did.startswith('dead') or kind == 4 and did == 'dead 11':
            astray = u(r, AT, 2) != m.bank_of(u(r, 72, 4))
            seen[f'records of kind {kind} from the wrong bank'] += astray
            if kind == 4 and not astray and did == 'applied':
                s = m.slot(u(r, 16, 4))
                seen['charges that name another merchant'] += bool(s.legs & 1) and s.merchant != u(r, 72, 4)
    if m.R >= 19:
        seen['approvals owed to the unassigned bank'] += sum(m.slot(h).acquirer == m.Q + 1 for h in range(m.P0, m.Q0))
        seen['of these with a record that came later'] += sum(m.slot(h).acquirer == m.Q + 1 and m.slot(h).legs & 1 for h in range(m.P0, m.Q0))
        seen['approvals posted'] += sum(m.slot(h).posted > 0 for h in range(m.P0, m.Q0))
        seen['refunds marked wrong_bank'] += sum(m.slot(h).wrong_bank for h in range(m.Q0, m.Y0))
        seen['acquirers below 0 at the end'] += sum(m.acquirer(q).position < 0 for q in range(1, m.Q + 1))


def compare(n=400, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng, m = random.Random(name), new_a(d)
        at = life.differ(new_a(d), new_b(d), recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        tell(m, recs, seen)
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        if name[0] == 'r' and (m.acquirer(m.Q + 1).position or any(m.slot(h).wrong_bank for h in range(m.Q0, m.Y0))):
            bad.append((name, 'ACQUIRER-053'))
        if d['R'] == 19:
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in at if len(at) <= 6 else rng.sample(at, 6):
                    seen['restarts'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                if lives(make, d, recs, at) != whole:       # a restart after every barrier
                    bad.append((name, 'restart after every barrier'))
        if total % 100 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


if __name__ == '__main__':
    import acquirers_judge as judge
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    sys.exit(not ({'compare': compare, 'beside': beside}[cmd](*arg) if cmd in ('compare', 'beside') else getattr(judge, cmd)(*arg)))
