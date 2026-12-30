"""Compares disputes_a and disputes_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 disputes_check.py compare [N [FIRST]]  N mixed streams, N // 4 regular ones and N stories: the addressed slot after every
                                 data record, the table after every control record, the outputs at the end; the invariants at every
                                 CHECKPOINT; a restart after every barrier, and after 3 of them alone, from the bytes of the table;
                                 of every fifth stream without its claims and verdicts version 8 beside version 11 (DISP-006)
python3 disputes_check.py twins [N [FIRST]]  stories with one dispute, credited in full, beside the same stream without the purchase
                                 at version 8: the account may never owe more, and owes the same in the cases of disputes-design.md 7.4
python3 disputes_check.py misreadings [N [K M]]  wrong readings planted in disputes_b.py (with K and M every M-th from the K-th on): in
                                 how many of N streams each shows, which invariants reject the wrong tables of the first 6, and which
                                 worked examples it breaks; fails when one shows on no stream or breaks no example
python3 disputes_check.py examples  both models against ../../../../docs/intent/gym/card-year/rules/disputes-examples.md
python3 disputes_check.py raised    raises every number in the results of the examples by one, one at a time; each has to be noticed
python3 disputes_check.py planted   wrong values in the table of an example; one invariant has to name them, and no other
python3 disputes_check.py write [N], vectors   writes vectors.json from the examples and N streams; both models against it
"""
import collections
import itertools
import json
import os
import random
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import interest_check as eight
import disputes_a
import disputes_b
import disputes_examples as ex
import disputes_invariants as inv
import disputes_streams as streams
from disputes_a import DAY_NS, u

life, five, table = eight.life, eight.five, eight.table
NAMES = {**life.NAMES, 'D': 'disputes'}
new_a = lambda d, mod=disputes_a: mod.Model(**d)
new_b = lambda d, mod=disputes_b: mod.Card(mod.Params(**{NAMES[k]: v for k, v in d.items()}))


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
        yield f'mixed {seed}', *streams.make(seed)
        yield f'story {seed}', *streams.story(seed)
        if seed % 4 == 0:
            yield f'regular {seed}', *streams.regular(seed)


def census(m, seen):
    for a in range(m.A):
        for d in m.disputes(a):
            seen[f'state {d.state:2}'] += 1
            seen['credits with a fee'] += d.fee_credited > 0
            seen['credits with interest'] += d.interest_credited > 0
            seen['set aside'] += d.marks & 1
            seen['claimed again'] += d.marks >> 2 & 1
            seen['lapsed although a verdict came'] += d.state == 5 and d.verdict > 0
        for c in range(min(m.C, m.ledger(a).cycles_closed)):
            seen['statements'] += 1
            seen['statements with IN_DISPUTE'] += m.statement(a, c).flags >> 2 & 1


def without(recs, also=lambda r: False):
    return [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (9, 10) or also(r))]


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
        if d['R'] < 11:
            continue
        census(a, seen)
        if name[0] == 'r':                                  # a regular stream leaves no dead letter, no refusal and no second record
            bad += [(name, 'dead letters')] * bool(a.dlq) + [(name, 'refused', e.state) for z in range(a.A) for e in a.disputes(z) if e.state > 6 or e.legs > 3]
        for make in (new_a, new_b):
            whole, at = eight.lives(make, d, recs, []), five.d_ok(recs)
            for i in rng.sample(at, min(len(at), 3)):
                seen['restarts alone'] += 1
                if eight.lives(make, d, recs, [i]) != whole:
                    bad.append((name, 'restart', i))
            seen['restarts in a row'] += len(at)
            if eight.lives(make, d, recs, at) != whole:
                bad.append((name, 'restart after every barrier'))
        if total % 5 == 0:
            seen['pairs of version 8 and version 11'] += 1
            plain = without(recs, lambda r: r[22] == 1 and u(r, 16, 4) >= a.Q0)
            for make in (new_a, new_b):
                old, new = make({k: v for k, v in {**d, 'R': 8}.items() if k != 'D'}), make(d)
                for i, r in enumerate(plain):
                    old.push(r), new.push(r)
                    if r[22] == 0xFF or i == len(plain) - 1:
                        s, t = table(old), table(new)
                        if (s, old.egress, old.dlq) != (t[:len(s)], new.egress, new.dlq) or any(t[len(s):]):
                            bad.append((name, 'DISP-006', i))
                            break
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- twins ------------------------------------------------------------------------------------------------------------
def twins(n, first=0):
    """A credit in full against the stream in which the purchase never was."""
    seen, behind, apart, reasons = collections.Counter(), [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.story(seed)
        g = new_a(d)
        for r in recs:
            g.push(r)
        picks = []
        for r in recs:
            if r[22] == 1 and u(r, 20, 2) == 9 and r[72] != 4 and g.slot(u(r, 16, 4)).state in (2, 5):
                part = next(q for q in recs if q[22] == 1 and u(q, 20, 2) == 4 and u(q, 16, 4) == u(r, 68, 4) and q[80] == r[73])
                if u(part, 24, 8) == u(r, 24, 8):
                    picks.append((u(r, 16, 4), part))
        for h, part in picks[:3]:
            a, b = new_a(d), new_a({k: v for k, v in {**d, 'R': 8}.items() if k != 'D'})
            z, why, paid = (h - a.Q0) // a.D, set(), (0, 0)
            for r in recs:
                if not (r[22] == 1 and u(r, 20, 2) in (9, 10) and u(r, 16, 4) != h):
                    a.push(r)
                if r is not part and not (r[22] == 1 and u(r, 20, 2) in (9, 10)):
                    b.push(r)
                if r[22] == 0xFC:
                    e, la, lb = a.slot(h), a.ledger(z), b.ledger(z)
                    now, v = (la.cycles_closed, la.cycle_payments), la.cycles_closed
                    if v and now != paid and now[1] and (u(r, 8, 8) - 1) // DAY_NS > a.statement(z, v - 1).due_day:
                        why.add('a payment after the due day')
                    if lb.posted_balance < 0:
                        why.add('a day in credit without the purchase')
                    paid = now
                    if e.state in (2, 5):
                        break
                    if e.state > 5 or e.state in (3, 4):
                        e = None
                        break
            if e is None or e.state not in (2, 5):
                continue
            book, v = disputes_a.Book(a, z), la.cycles_closed
            if any(book.mark(j - 1, j) and not book.mark(j - 1, v) for j in range(1, v + 1)):
                why.add('a cycle that began charged and need not have')
            if any(book.AF(i, j, i) < book.K(j, i) for i in range(v) if book.counts(i) for j in range(i)) or any(
                    book.AJ(i, j, i) < book.J(j, i) for i in range(v) if book.counts(i) for j in range(i + 1)):
                why.add('a fee or interest withheld while the claim was open')
            if any(book.fee(i) < min(book.amount(i, v), book.cap(i, v)) and book.paid(i) < book.Q(i, v) for i in range(v)):
                why.add('a fee that would have been higher')
            less = lb.posted_balance - la.posted_balance
            free_a, free_b = la.interest_sum * (la.grace > 0), lb.interest_sum * (lb.grace > 0)
            kind = 'charged' if e.fee_credited or e.interest_credited else 'nothing charged'
            if less < 0 or less == 0 and free_a > free_b:
                behind.append((seed, h, less, free_a, free_b))
            seen[kind, 'the same' if less == 0 and free_a == free_b else 'owes less' if less > 0 else 'smaller sum'] += 1
            if less:
                apart.append(less)
                reasons[' and '.join(sorted(why)) or 'NONE OF THE CASES'] += 1
                most = sum(b.statement(z, c).late_fee + disputes_a.interest(b.statement(z, c).interest_sum, b.auth(z).rate) for c in range(v)) + lb.cycle_late_fee
                if not why or less > most:
                    behind.append((seed, h, less, 'unexplained', most))
    print(sum(seen.values()), 'disputes credited in full;', len(behind), 'owe more than without the purchase, or less without a reason', behind[:5])
    print(*(f'{k[0]}, {k[1]}: {v}' for k, v in sorted(seen.items())), sep='\n')
    print('owed less by, largest first', sorted(apart)[::-1][:12], 'where there was', dict(reasons))
    return not behind


# -- the worked examples: disputes_examples.py ---------------------------------------------------------------------------
def examples():
    ok = True
    for name, make in (('disputes_a', new_a), ('disputes_b', new_b)):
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


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [100])), 'twins': lambda: twins(*(arg or [300])), 'examples': examples, 'raised': raised,
          'misreadings': lambda: misreadings(*(arg or [40])), 'planted': lambda: planted(), 'write': lambda: write(*(arg or [40])),
          'vectors': lambda: vectors()}[cmd]()
    sys.exit(not ok)
