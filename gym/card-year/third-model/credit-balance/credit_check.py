"""Compares credit_a and credit_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 credit_check.py compare [N [FIRST]]  N streams of credit_streams.make and N // 4 regular ones: the addressed slot after
                                 every data record, the table after every control record, the outputs at the end; the invariants
                                 at every CHECKPOINT; a restart after every barrier (sampled above 4) from the bytes of the
                                 table; version 9 beside version 14 (PAYOUT-005)
python3 credit_check.py misreadings [N [FIRST STEP]]  wrong readings planted in credit_b.py: in how many of N streams each
                                 shows, which invariants reject the wrong tables of the first 12, and which worked examples it
                                 breaks; fails when one shows on no stream or breaks no example
python3 credit_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/credit-balance-examples.md
python3 credit_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 credit_check.py dropped   leaves out every row of records and every row of results, one at a time; each has to be noticed
python3 credit_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 credit_check.py cash      every way to draw cash of credit-balance-design.md 9 as a stream, with what it costs
python3 credit_check.py payer [N]  a program that sends the money, played against every committed image of N streams with kills;
                                 and four that break its rules
python3 credit_check.py write [N], vectors   writes vectors.json from the examples and N streams; both models against it
"""
import collections
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
import refunds_check as nine                                # the comparison tools of versions 4, 5, 7 and 9
import credit_a
import credit_b
import credit_invariants as inv
import credit_streams
from credit_a import u

five, life, table = nine.five, nine.life, nine.table
NAMES = dict(nine.NAMES, PAYOUT_DAYS='payout_days', PAYOUT_CYCLES='payout_cycles')
new_a = lambda d, mod=credit_a: mod.Model(**d)
new_b = lambda d, mod=credit_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
lives = nine.lives


def judged(d, recs, onto=None, gap=3, limit=10**9):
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
            if len(bad) >= limit:
                break
    return bad


def beside_nine(d, recs):
    """None when the premise of PAYOUT-005 does not hold, else whether the line is met on both models."""
    if d['R'] != 14:
        return None
    m = new_a(d)
    if any(r[22] == 1 and (u(r, 20, 2) in (14, 15) or m.Y0 <= u(r, 16, 4) < m.slot_count) for r in recs):
        return None
    ok = True
    for make in (new_a, new_b):
        old, new = make({**d, 'R': 9}), make(d)
        for i, r in enumerate(recs):
            old.push(r), new.push(r)
            if r[22] == 0xFF or i == len(recs) - 1:
                a, b = table(old), table(new)
                if any(b[len(a):]):                         # an aged payout ends the premise
                    return None
                ok &= (a, old.egress, old.dlq) == (b[:len(a)], new.egress, new.dlq)
    return ok


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *credit_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *credit_streams.regular(seed)


def compare(n=400, first=0):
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
        if name[0] == 'r' and a.dlq:
            bad.append((name, 'a dead letter in a regular stream'))
        ok = beside_nine(d, recs)
        seen['pairs of version 9 and version 14'] += ok is not None
        if ok is False:
            bad.append((name, 'PAYOUT-005'))
        if d['R'] == 14:
            for k in range(a.A):
                for y in range(1, a.Y):
                    q = a.payout(k, y)
                    seen['aged payouts' if y > a.asked else 'asked payouts'] += q.state
                    seen['asked payouts that hold something back'] += q.marks
                    seen['payouts above four bytes'] += q.amount >= 2**32
                seen['requests that ended'] += a.payout(k, 0).ended
                for r in a.refunds(k):
                    seen['refunds taken back'] += r.state == 2
                    seen['slots with a refused take-back'] += r.marks >> 3 & 1
                    seen['take-backs refused after a payout, at least'] += r.marks & 24 == 24
            w = new_a(d)
            for r in recs:
                w.push(r)
                if r[22] == 0xFF:
                    seen['barriers with a request that waits'] += any(w.payout(k, 0).legs for k in range(w.A))
                    seen['barriers with a take-back not judged'] += any(r.legs & 2 and r.state != 2 for k in range(w.A) for r in w.refunds(k))
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in at if len(at) <= 4 else rng.sample(at, 4):
                    seen['restarts'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                if lives(make, d, recs, at) != whole:
                    bad.append((name, 'restart after every barrier'))
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


if __name__ == '__main__':
    import credit_judge as judge
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    sys.exit(not (compare(*arg) if cmd == 'compare' else getattr(judge, cmd)(*arg)))
