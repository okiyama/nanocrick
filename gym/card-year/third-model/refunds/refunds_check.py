"""Compares refunds_a and refunds_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 refunds_check.py compare [N [FIRST]]  N streams of refunds_streams.make and N // 4 regular ones: the addressed slot after
                                 every data record, the table after every control record, the outputs at the end; the invariants
                                 at every CHECKPOINT; a restart after every barrier (sampled above 6) from the bytes of the
                                 table; version 7 beside version 9 (REFUND-004, REFUND-005); REFUND-076 and REFUND-077 on the
                                 regular ones; on how many due tests the rule and each rejected one disagree
python3 refunds_check.py misreadings [N [FIRST STEP]]  wrong readings planted in refunds_b.py: in how many of N streams each
                                 shows (or at which stream of the first 1,000 when N show nothing), which
                                 invariants reject the wrong tables of the first 20, and which worked examples it breaks;
                                 fails when one shows on no stream or breaks no example
python3 refunds_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/refunds-examples.md
python3 refunds_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 refunds_check.py dropped   leaves out every row of records and every row of results, one at a time; each has to be noticed
python3 refunds_check.py planted   one wrong value at a time in the table of an example; one invariant has to name it, and no other
python3 refunds_check.py write [N], vectors   writes vectors.json from N streams; both models against it
"""
import collections
import json
import os
import random
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'approval-parts'))
import parts_check as seven                                 # the comparison tools of versions 4, 5 and 7
import refunds_a
import refunds_b
import refunds_invariants as inv
import refunds_streams
from refunds_a import DAY_NS, u

five, life = seven.five, seven.life
NAMES = dict(life.NAMES, F='f')
new_a = lambda d, mod=refunds_a: mod.Model(**d)
new_b = lambda d, mod=refunds_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))
table = five.table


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


def lives(make, d, recs, stops):
    return five.lives(make, d, recs, [(d['R'], i) for i in stops] + [(d['R'], None)])


def like_seven(t, d):
    """The table t of a version 9 run without the two fields of a posting and without its REFUND slots."""
    m, t = new_a(d), bytearray(t)
    for h in range(m.P0, m.Q0):
        t[64 * h + 32:64 * h + 36], t[64 * h + 51] = bytes(4), 0
    return bytes(t[:64 * m.Q0]), any(t[64 * m.Q0:])


def beside_seven(d, recs):
    """'REFUND-004' or 'REFUND-005' when the premise of the line holds, else None; and whether it is met on both models."""
    m = new_a(d)
    if d['R'] != 9 or m.F and any(r[22] == 1 and m.Q0 <= u(r, 16, 4) < m.slot_count for r in recs):
        return None, True
    ok = True
    for make in (new_a, new_b):
        old, new = make({**d, 'R': 7}), make(d)
        for i, r in enumerate(recs):
            old.push(r), new.push(r)
            if r[22] == 0xFF or i == len(recs) - 1:
                t, rest = like_seven(table(new), d)
                ok &= not rest and (table(old), old.egress, old.dlq) == (t, new.egress, new.dlq)
    return ('REFUND-005' if m.F else 'REFUND-004'), ok


class Rivals(refunds_a.Model):
    """Counts the due tests on which a rejected rule would have asked for something that the payments decide differently."""
    seen = None

    def due_test(self, a, d):
        led = self.ledger(a)
        v = led.cycles_closed
        if self.R >= 9 and 1 <= v <= self.C and self.statement(a, v - 1).due_day == d:
            z, paid = self.statement(a, v - 1), led.cycle_payments
            rs = [r for r in self.credited(a) if r.credited_cycle == v]
            every = sum(r.refund_amount for r in rs)
            proved = sum(r.refund_amount - r.new_part for r in rs if r.approval_slot and r.new_part + (r.marks & 2) < r.refund_amount
                         and self.slot(r.approval_slot).posted > 0)
            owed = max(0, led.posted_balance + paid)
            ask = self.required(a, v - 1)
            least = lambda left: min(z.minimum_due, max(0, left))
            rule = {'D1, no refund counts': z.minimum_due, 'D2, every refund counts': least(z.new_balance - every),
                    'D3, what the account owes': least(owed), 'D4, a refund must name an old purchase': least(z.new_balance - proved),
                    'newest first': least(z.new_balance - sum(r.refund_amount - n for r, n in zip(rs, newest_first(self, a, v, rs))))}
            self.seen['due tests'] += 1
            self.seen['due tests after a refund'] += bool(rs)
            self.seen['due tests that fail'] += ask > paid
            assert ask <= owed, (a, d, ask, owed)
            for k, x in rule.items():
                self.seen['due tests on which another rule marks otherwise: ' + k] += (x > paid) != (ask > paid)
                self.seen['due tests on which another rule asks for another amount: ' + k] += x != ask
        super().due_test(a, d)


def newest_first(m, a, c, rs):
    out, used = [], collections.Counter()
    for r in rs:                                            # ascending numbers; the order of the steps is not looked at
        q = m.slot(r.approval_slot) if r.approval_slot else None
        room = q.last_cycle_posted if q and q.last_cycle == c else 0
        n = max(0, min(r.refund_amount, room - used[r.approval_slot])) if not r.marks & 2 else 0
        used[r.approval_slot] += n
        out.append(n)
    return out


def pool(n, first=0):
    for seed in range(first, first + n):
        yield f'mixed {seed}', *refunds_streams.make(seed)
    for seed in range(first, first + n // 4):
        yield f'regular {seed}', *refunds_streams.regular(seed)


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in pool(n, first):
        total += 1
        rng = random.Random(name)
        a, b = Rivals(**d), new_b(d)
        a.seen = seen
        at = life.differ(a, b, recs)
        if at is not None:
            diffs.append((name, at))
        bad += [(name, v) for v in judged(d, recs)]
        seen['records'] += len(recs)
        seen['barriers'] += len(five.d_ok(recs))
        seen[f"streams at R {d['R']}"] += 1
        for x in range(d['A'] * d['N'] if d['R'] == 9 else 0):
            left = a.left_after_refunds(x // a.N, a.P0 + x)
            seen['purchases with something left after refunds'] += left > 0
            seen['purchases with nothing left after refunds'] += left == 0 < a.slot(a.P0 + x).posted
            if left != b.left_after_refunds(x // a.N, a.P0 + x):
                bad.append((name, 'REFUND-083', x))
        for k in range(a.Q0, a.slot_count):
            r = a.slot(k)
            seen['refunds credited'] += r.state
            seen[f'refunds with marks {r.marks}'] += r.state
            seen['refunds with a new and an old part'] += 0 < r.new_part < r.refund_amount
            seen['refunds received and never credited'] += r.legs > r.state
            if name[0] == 'r' and (r.marks & 3 or r.state and not in_its_cycle(a, k, r)):
                bad.append((name, 'REFUND-076 or -077', k))
        line, ok = beside_seven(d, recs)
        seen[f'pairs of version 7 and version 9, {line}'] += line is not None
        if not ok:
            bad.append((name, line))
        if d['R'] == 9:
            waiting = new_a(d)
            for r in recs:
                waiting.push(r)
                if r[22] == 0xFF:
                    seen['barriers with a refund that waits'] += any(
                        waiting.slot(k).legs > waiting.slot(k).state for k in range(waiting.Q0, waiting.slot_count))
            for make in (new_a, new_b):
                whole, at = lives(make, d, recs, []), five.d_ok(recs)
                for i in at if len(at) <= 6 else rng.sample(at, 6):
                    seen['restarts'] += 1
                    if lives(make, d, recs, [i]) != whole:
                        bad.append((name, 'restart', i))
                if lives(make, d, recs, at) != whole:       # a restart after every barrier
                    bad.append((name, 'restart after every barrier'))
        if total % 250 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


def in_its_cycle(m, k, r):
    a, c = (k - m.Q0) // m.F, r.credited_cycle
    return (c == 0 or r.credited_day > m.statement(a, c - 1).closing_day) and (
        c >= m.ledger(a).cycles_closed or r.credited_day <= m.statement(a, c).closing_day)


if __name__ == '__main__':
    import refunds_judge as judge
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    sys.exit(not (compare(*(arg or [400])) if cmd == 'compare' else getattr(judge, cmd)(*arg)))
