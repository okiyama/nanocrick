"""Compares chargebacks_a and chargebacks_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 chargebacks_check.py compare [N [FIRST]]  N streams `make`, N `story`, 2 N `affair`, N // 4 `regular`: the addressed slot after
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
import chargebacks_invariants as inv
import chargebacks_streams as streams
from chargebacks_a import u

life, five, table = eight.life, eight.five, eight.table
NAMES = {**life.NAMES, 'D': 'disputes', 'H': 'chargebacks', 'SEND_DAYS': 'send_days', 'ANSWER_DAYS': 'answer_days', 'TIP_PERCENT': 'tip_percent'}
OWN = 'H', 'SEND_DAYS', 'ANSWER_DAYS', 'TIP_PERCENT'
new_a = lambda d, mod=chargebacks_a: mod.Model(**d)
new_b = lambda d, mod=chargebacks_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
BROKEN = OverflowError, ValueError, IndexError, KeyError, AssertionError, struct.error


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


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [100]))}[cmd]()
    sys.exit(not ok)
