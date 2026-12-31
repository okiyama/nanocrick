"""Compares disputes_a and disputes_b on seeded streams, on the worked examples and on vectors.json. Standard library only.

python3 disputes_check.py compare [N [FIRST]]  N mixed streams, N // 4 regular ones, N stories, N of money claimed again and N // 5 chains of such claims, and
                                 max(1, N // 20) of each way in which claims can meet: the addressed slot after every data record, the table after every control record, the outputs at the end; the invariants at every
                                 CHECKPOINT; a restart after every barrier, and after 3 of them alone, from the bytes of the table;
                                 of every fifth stream without its claims and verdicts version 8 beside version 11 (DISP-007)
python3 disputes_check.py twins [N [FIRST]]  stories with a purchase credited in full, by one dispute or by several on the same money,
                                 beside the same stream without the purchase at version 8: the account may never owe more, and owes less
                                 only with a reason of disputes-design.md 7.4. A purchase credited in part stands beside one of the rest
python3 disputes_check.py idle [N [FIRST]]  a claim that kept nothing out of a balance and ended without a credit, taken out of its
                                 stream: up to the first due day it counts for, every slot but those of disputes is the same, bit IN_DISPUTE aside.
                                 Not where another claim could be about more without it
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
import struct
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
        yield f'again {seed}', *streams.again(seed)
        if seed % 4 == 0:
            yield f'regular {seed}', *streams.regular(seed)


def chains(n, first=0):
    for seed in range(first, first + n):
        yield f'chain {seed}', *streams.again(seed, True)


def overlaps(n, first=0):                                   # n of each kind
    ways = len(streams.KINDS)
    for seed in range(first * ways, (first + n) * ways):
        yield f'overlap {seed}, {streams.KINDS[seed % ways]}', *streams.overlap(seed)


def meetings(m, a, seen):
    """Counts how the disputes about one money met: pairs of them, by their days."""
    due = [m.statement(a, c).due_day - m.START_DAY for c in range(min(m.C, m.ledger(a).cycles_closed))]
    till = lambda d: 10**6 if d.state == 1 else d.credited_on if d.state != 4 else max(d.opened_on, min(d.resolve_on, d.verdict_s // 86_400 - 1))
    of = {}
    for d in m.disputes(a):
        if 1 <= d.state <= 6:
            of.setdefault(disputes_a.error_place(d), []).append(d)
    for ds in of.values():
        for d, e in itertools.combinations(sorted(ds, key=lambda d: d.turn), 2):
            if disputes_a.takes_over(e, d):
                seen['pairs: one after another'] += 1
                continue
            both = e.opened_on, min(till(d), till(e))
            seen['pairs: open at once, ' + ('nested' if till(e) <= till(d) else 'overlapping in part')] += 1
            seen['pairs: both open across a due day'] += any(both[0] <= q < both[1] for q in due)
            seen['pairs: one open across two due days beside the other'] += any(sum(f.opened_on <= q < till(f) for q in due) > 1 for f in (d, e))
            seen['pairs: one lapsed while the other was open'] += any(f.state == 5 and g.opened_on <= till(f) < till(g) for f, g in ((d, e), (e, d)))
            seen['pairs: one withdrawn while the other was open'] += any(f.state == 6 and g.opened_on <= till(f) < till(g) for f, g in ((d, e), (e, d)))
            seen['pairs open at once with a third after both'] += any(disputes_a.takes_over(f, d) and disputes_a.takes_over(f, e) for f in ds)
            seen['pairs open at once after a third'] += any(disputes_a.takes_over(d, f) and disputes_a.takes_over(e, f) for f in ds)


def census(m, seen):
    for a in range(m.A):
        meetings(m, a, seen)
        for d in m.disputes(a):
            seen[f'state {d.state:2}'] += 1
            seen['credits with a fee'] += d.fee_credited > 0
            seen['credits with interest'] += d.interest_credited > 0
            seen['set aside'] += d.marks & 1
            seen['claimed again'] += d.turn > 1
            seen['opened beside another'] += d.beside > 0
            seen['lapsed although a verdict came'] += d.state == 5 and d.verdict > 0
        for c in range(min(m.C, m.ledger(a).cycles_closed)):
            seen['statements'] += 1
            seen['statements with IN_DISPUTE'] += m.statement(a, c).flags >> 2 & 1


def without(recs, also=lambda r: False):
    return [r for r in recs if not (r[22] == 1 and u(r, 20, 2) in (9, 10) or also(r))]


def compare(n, first=0):
    diffs, bad, seen, total = [], [], collections.Counter(), 0
    for name, d, recs in itertools.chain(pool(n, first), chains(n // 5, first), overlaps(max(1, n // 20), first)):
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
        seen['streams: ' + (name.split(', ', 1)[1] if name[0] == 'o' else name.split()[0])] += 1
        if d['R'] < 11:
            continue
        census(a, seen)
        if name[0] == 'r':                                  # a regular stream leaves no dead letter, no refusal and no second record (DISP-111)
            parts = {(u(q, 16, 4), q[80]): q for q in recs if q[22] == 1 and u(q, 20, 2) == 4}
            bad += [(name, 'claims above their part')] * any(above(a.disputes(z), parts) for z in range(a.A))
            bad += [(name, 'dead letters')] * bool(a.dlq) + [
                (name, 'refused', e.state) for z in range(a.A) for e in a.disputes(z) if e.state > 6 or e.legs > 3 or e.disputed != e.claim_amount]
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
                            bad.append((name, 'DISP-007', i))
                            break
        if total % 50 == 0:
            print(total, len(diffs), len(bad), flush=True)
    print(total, 'streams;', len(diffs), 'differences;', len(bad), 'violations')
    print(diffs[:10], bad[:10], *(f'{k}: {v}' for k, v in sorted(seen.items())), sep='\n')
    return not diffs and not bad


# -- twins ------------------------------------------------------------------------------------------------------------
def above(ds, parts):
    """Whether a claim is above the amount of its part, or two that are about it at once are together (DISP-112)."""
    ds = [e for e in ds if 1 <= e.state <= 6 and e.reason != 4]
    size = lambda e: u(parts[e.approval_slot, e.part], 24, 8)
    return any(d.disputed > size(d) for d in ds) or any(
        d.disputed + e.disputed > size(d) for d, e in itertools.combinations(ds, 2) if (d.approval_slot, d.part) == (e.approval_slot, e.part)
        and not disputes_a.takes_over(d, e) and not disputes_a.takes_over(e, d))


def twins(n, first=0):
    """Purchases that were credited, by one dispute or by several, against the stream with only the rest that was not credited, or without
    the purchase. All claims on the same money stay in the stream: what one leaves behind, the next one meets."""
    seen, behind, apart, reasons = collections.Counter(), [], [], collections.Counter()
    for seed in range(first, first + n):
        d, recs = streams.overlap(seed // 2) if seed % 2 else streams.again(seed) if seed % 3 else streams.story(seed)
        g = new_a(d)
        for r in recs:
            g.push(r)
        parts = {(u(q, 16, 4), q[80]): q for q in recs if q[22] == 1 and u(q, 20, 2) == 4}
        groups = {}
        for r in recs:
            if r[22] == 1 and u(r, 20, 2) == 9 and r[72] != 4 and u(r, 16, 4) < g.slot_count and 1 <= g.slot(u(r, 16, 4)).state <= 6:
                groups.setdefault((u(r, 68, 4), r[73]), set()).add(u(r, 16, 4))
        picks = [(hs, parts[key]) for key, hs in groups.items() if 0 < sum(g.slot(h).credited for h in hs) <= u(parts[key], 24, 8)]
        for hs, part in sorted(picks, key=lambda p: -len(p[0]))[:3]:
            a, b = new_a(d), new_a({k: v for k, v in {**d, 'R': 8}.items() if k != 'D'})
            z, why, gone = (min(hs) - a.Q0) // a.D, set(), sum(g.slot(h).credited for h in hs)
            rest = bytearray(part)
            rest[24:32] = (u(part, 24, 8) - gone).to_bytes(8, 'little')
            rest[40:44] = disputes_b.crc_of(bytes(rest)).to_bytes(4, 'little')
            for r in recs:
                if not (r[22] == 1 and u(r, 20, 2) in (9, 10) and u(r, 16, 4) not in hs):
                    a.push(r)
                if r is not part and not (r[22] == 1 and u(r, 20, 2) in (9, 10)):
                    b.push(r)
                elif r is part and u(rest, 24, 8):
                    b.push(bytes(rest))
                if r[22] == 0xFC:
                    es, la, lb = [a.slot(h) for h in hs], a.ledger(z), b.ledger(z)
                    if lb.posted_balance < 0:
                        why.add('a day in credit without the purchase')
                    if sum(e.credited for e in es) == gone:
                        break
            else:
                continue
            book, v = disputes_a.Book(a, z), la.cycles_closed
            for q in (u(q, 8, 8) // DAY_NS for q in recs if q[22] == 1 and u(q, 20, 2) == 5 and u(q, 64, 4) == z + 1 and u(q, 8, 8) < u(r, 8, 8)):
                if any(a.statement(z, i).due_day < q and (i + 1 == v or q <= a.statement(z, i + 1).closing_day) for i in range(v)):
                    why.add('a payment after the due day')
            if any(book.mark(j - 1, j) and not book.mark(j - 1, v) for j in range(1, v + 1)):
                why.add('a cycle that began charged and need not have')
            fee = lambda m, led, i: m.statement(z, i + 1).late_fee if i + 1 < v else led.cycle_late_fee
            lost = lambda m, led, i: m.statement(z, i + 1).flags & 2 if i + 1 < v else led.grace & 2
            if any(book.counts(i) and (fee(a, la, i) < fee(b, lb, i) or not lost(a, la, i) and lost(b, lb, i)) for i in range(v)):
                why.add('a fee or interest withheld while the claim was open')
            if any(book.counts(i) and book.K(i, v) == book.cap(i, v) < fee(b, lb, i) and (any(book.AF(i, j, v) < book.K(j, v) for j in range(i))
                   or any(book.AJ(i, j, v) < book.J(j, v) for j in range(i + 1))) for i in range(v)):
                why.add('a fee or interest withheld while the claim was open')
            if any(not book.counts(i) and fee(a, la, i) < fee(b, lb, i) for i in range(v)):
                why.add('a fee that would have been higher')
            if above(a.disputes(z), parts):
                why.add('claims above the part, or together above it at once')
            if disputes_a.total([e for e in es if e.marks & 1], [e for e in es if e.credited]) > gone:
                why.add('a rest that was set aside and not credited')
            less = lb.posted_balance - la.posted_balance
            free_a, free_b = la.interest_sum * (la.grace > 0), lb.interest_sum * (lb.grace > 0)
            kind = f"{min(3, len(hs))} claims, {'in part' if u(rest, 24, 8) else 'in full'}"
            if d['LATE_FEE_REPEAT'] < d['LATE_FEE_FIRST'] and less < 0:
                kind = 'a repeat fee below the first, owes more'
            elif less < 0 or less == 0 and free_a > free_b:
                behind.append((seed, sorted(hs), less, free_a, free_b))
            seen[kind, 'the same' if less == 0 and free_a == free_b else 'owes less' if less > 0 else 'smaller sum'] += 1
            if less:
                apart.append(less)
                reasons[' and '.join(sorted(why)) or 'NONE OF THE CASES'] += 1
                most = sum(b.statement(z, c).late_fee + disputes_a.interest(b.statement(z, c).interest_sum, b.auth(z).rate) for c in range(v)) + lb.cycle_late_fee
                if less > 0 and (not why or less > most):
                    behind.append((seed, sorted(hs), less, 'unexplained', most))
    print(sum(seen.values()), 'purchases credited;', len(behind), 'owe more than without what was credited, or less without a reason', behind[:5])
    print(*(f'{k[0]}, {k[1]}: {v}' for k, v in sorted(seen.items())), sep='\n')
    print('owed less by, largest first', sorted(apart)[::-1][:12], 'where there was', dict(reasons))
    return not behind


def idle(n, first=0):
    """A claim that kept nothing out of a balance and ended without a credit has done nothing until the first due day it counts for."""
    seen, bad = 0, []
    for seed, make_stream in itertools.product(range(first, first + n), (streams.again, streams.overlap)):
        d, recs = make_stream(seed)
        g = new_a(d)
        for r in recs:
            g.push(r)
        book = disputes_a.Book(g, 0)
        for e in g.disputes(0):
            if e.state not in (4, 6) or e.marks & 1:
                continue
            until = min([book.st[i].due_day for i in range(len(book.st)) if any(e is f for f in book.counts(i))], default=10**9)
            for make in (new_a, new_b):
                a, b, same, room = make(d), make(d), True, True
                for r in recs:
                    if r[22] == 0xFC and u(r, 8, 8) // DAY_NS > until:
                        break
                    a.push(r)
                    if not (r[22] == 1 and u(r, 20, 2) in (9, 10) and u(r, 16, 4) == e.place):
                        b.push(r)
                    if r[22] == 0xFC:
                        ta, tb = (bytearray(table(z)[:64 * g.Q0]) for z in (a, b))
                        for h in range(1 + 2 * g.A, 1 + 2 * g.A + g.A * g.C):
                            ta[64 * h + 41] &= 3            # IN_DISPUTE says that a claim was open at the cut
                            tb[64 * h + 41] &= 3
                        same &= ta == tb
                        # a claim beside it may only be about what it leaves, so without it about more
                        room &= all(table(a)[64 * h + 28:64 * h + 32] == table(b)[64 * h + 28:64 * h + 32] for h in range(g.Q0, g.Q0 + g.D) if h != e.place)
                seen += room
                if room and not same:
                    bad.append((make_stream.__name__, seed, e.place - g.Q0))
    print(seen, 'claims taken out;', len(bad), 'change a slot that is not one of a dispute', bad[:8])
    return not bad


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


# -- misreadings ---------------------------------------------------------------------------------------------------
FEES = "        fees = [p - q for p, q in zip(b0.K[v], b1.K[v])]\n"
COSTS = "        costs = [p - q for p, q in zip(b0.J[v], b1.J[v])]\n"
KEEP = "K.append(0 if not z.fee or need < need0 and z.paid >= need else min(z.fee, cap, self.tariff(i, K)))"
AGAIN = "        if recent and was != self.g(led, 48, 8, True):\n"
NOW = "        now = [c for c in self.cs if c.g <= i + (c.reason == 4) and s0 + c.opened <= z.due and (c.state == 1 or c.closed > i)]\n"
WITHHOLD = "fees.append(0 if touched else min(K[j], self.card.p.late_fee_first) if seen else K[j])"
RETURN = "        return asked - missing, cap - missing, cap, owed\n"
FREE = "    return c.state == 1 or c.closed == v or d <= due_of(c.closed)\n"
DUE_OF = "        due_of = lambda i: self.g(self.stmt(a, i), 32, 4)\n"
GONE = "    if c.state == 6:\n        return d < s0 + c.day\n"
WHOLE = "return dict(state=1, disputed=min(c.claim, money), opened=now - s0, until=min(now + 90, end) - s0, aside=int(self.g(led, 57, 1) == 0))"
IN_TIME = "c.legs & 2 and self.moment(c.found_s) - self.p.start_day <= c.until:"
LATE = "        if c.reason != 1 and c.g < v and now - hi > 60:\n"
KEY = "        key = lambda e: (e.reason, e.item, e.part) + ((e.posted, e.claim) if e.reason == 4 else ())\n"
MONTHS = "months = d0.year * 12 + d0.month - 1 + (d0.day > cd) + 2"
LAPSE = "                self.finish(a, h, 5, c.disputed, d, d)\n"
LAST = "            if c.state == 1 and self.p.start_day + c.until == d:\n"
FOUND = "x = min(c.found, c.disputed) if c.verdict == 1 else 0"
END = "        self.s(led, 40, 8, max(0, total))\n        self.s(led, 57, 1, new[0] + 2 * new[1])\n"
DESK = "        if a in self.todo:\n            self.desk(a)\n        cases, led = self.cases(a), self.ledger(a)\n"
SPARE = "        for h, c in cases.items():\n            if c.state == 1 and self.p.start_day + c.until == d:\n                self.run_to(a, d)\n                self.finish(a, h, 5, c.disputed, d, d)\n"
LEAVES = "        out = lambda mine: reach([c for c in now if mine(c)], [c for c in given if mine(c)])\n"
IDLE = "            return reach([c for c in some if out_of_balance(c, s0, v, due_of, d)], won), sum(c.credited for c in won)\n"
LEFT = "known[sight] = left(now) - left(was)"
OVER = "    return e.along != c.nth\n"
DAYS_OF = "    last = c.until if c.state == 5 else sorted((c.opened, c.found_s // 86_400 - 1, c.until))[1]\n    return c.state != 1 and "
NEXT = "for e in sorted(cs, key=lambda c: c.nth):"
STAYS = "if stays or not over_before(c, e))"
REACH = "        n += max(hi for _, hi, *_ in down) if down else 0\n"
OTHERS = "money = self.remainder(a, c.item) - sum(e.disputed for e in mine if e.item == c.item and e.state == 1)"
PAYBACK = "self.finish(a, h, {1: 2 + (x < c.disputed), 2: 4, 3: 6}[c.verdict], x, self.hi, self.lo - 1)"

W = [  # what is misread, then pairs of text of disputes_b.py and text put in its place
    ("a credit is the amount alone", (FEES, FEES + "        fees = [0 for _ in fees]\n"), (COSTS, COSTS + "        costs = [0 for _ in costs]\n")),
    ("late fees do not come back", (FEES, FEES + "        fees = [0 for _ in fees]\n")),
    ("interest does not come back", (COSTS, COSTS + "        costs = [0 for _ in costs]\n")),
    ("only the fee for the first statement that shows the amount comes back", (FEES, FEES + "        fees = [x * (i == c.g) for i, x in enumerate(fees)]\n")),
    ("a fee comes back in full whatever else was owed", (KEEP, "K.append(0 if z.fee and need < need0 else z.fee)")),
    ("a kept fee is not capped by the smaller minimum", (KEEP, KEEP.replace("min(z.fee, cap, ", "min(z.fee, "))),
    ("a kept fee stays a repeat", (KEEP, KEEP.replace(", self.tariff(i, K)", ""))),
    ("a fee that came back counts as a miss before", ("if any(K[max(0, i - 6):i])", "if any(z.fee for z in self.st[max(0, i - 6):i])")),
    ("a payment after the credit changes nothing", (AGAIN, "        if False:\n")),
    ("the past-due mark goes with the fee", (END, END + "        self.s(led, 56, 1, self.g(led, 56, 1) * (not fees or fees[-1] == 0))\n")),
    ("the minimum asked contains the disputed amount", ("            if paid < need:\n", "            if paid < self.g(self.stmt(a, v - 1), 44, 4):\n")),
    ("withholding costs grace", ("            if paid < asked:\n", "            if paid < b.st[-1].nb:\n")),
    ("an amount counts only while its dispute is open", (NOW, NOW.replace("(c.state == 1 or c.closed > i)", "c.state == 1"))),
    ("a claim after the due day counts for the statement too", (NOW, NOW.replace("s0 + c.opened <= z.due and ", ""))),
    ("the related fee for an earlier statement is still asked for", (WITHHOLD, WITHHOLD.replace("0 if touched else ", ""))),
    ("a later fee is asked for as a repeat", (WITHHOLD, "fees.append(0 if touched else K[j])")),
    ("the interest on what is withheld is still asked for", ("costs.append(self.cents(Q[j] - r) if Q[j] else 0)", "costs.append(J[j])")),
    ("the disputed amount costs interest while it is in dispute", (WHOLE, WHOLE.replace("int(self.g(led, 57, 1) == 0)", "0"))),
    ("every disputed amount is free of interest", (WHOLE, WHOLE.replace("int(self.g(led, 57, 1) == 0)", "1"))),
    ("interest runs from the denial on", (FREE, "    return c.state == 1\n")),
    ("after a denial the amount is free until the next cut", (DUE_OF, DUE_OF.replace("32, 4", "28, 4"))),
    ("a withdrawn claim has the time of a denied one", (GONE, "")),
    ("the unpaid part contains the disputed amount", ("owed - paid - found - self.off_sum(a, d)[2]", "owed - paid - found")),
    ("a verdict has the last day of its window", (IN_TIME, IN_TIME.replace("self.moment(c.found_s)", "self.hi"))),
    ("a verdict has the first day of its window", (IN_TIME, IN_TIME.replace("self.moment(c.found_s)", "self.lo"))),
    ("a notice is received on the last day of its window", ("v, day = self.g(led, 24, 2), s0 + c.posted\n", "v, day, now = self.g(led, 24, 2), s0 + c.posted, self.hi\n")),
    ("59 days", (LATE, LATE.replace("> 60", ">= 60"))),
    ("61 days", (LATE, LATE.replace("> 60", "> 61"))),
    ("the 60 days run from the closing day", (LATE, LATE.replace("now - hi", "now - self.g(self.stmt(a, c.g), 24, 4)"))),
    ("unauthorized use has 60 days as well", (LATE, LATE.replace("c.reason != 1 and ", ""))),
    ("a payment not credited may be claimed at any time", (LATE, LATE.replace("c.reason != 1", "c.reason == 3"))),
    ("two cycles are counted from the cycle of the receipt", (MONTHS, MONTHS.replace("+ 2", "+ 1"))),
    ("the 90 days are no bound", (WHOLE, WHOLE.replace("min(now + 90, end)", "end"))),
    ("90 days are always allowed", (WHOLE, WHOLE.replace("min(now + 90, end)", "now + 90"))),
    ("a dispute lapses a day early", (LAST, LAST.replace("== d", "== d + 1"))),
    ("a dispute lapses on the day after its last", (LAST, LAST.replace("== d", "== d - 1"))),
    ("silence denies", (LAPSE, LAPSE.replace("c.disputed", "0"))),
    ("a finding in part credits the whole", (FOUND, "x = c.disputed if c.verdict == 1 else 0")),
    ("the whole of a finding is credited", (FOUND, "x = c.found if c.verdict == 1 else 0")),
    ("the claimed amount is taken as it is", (WHOLE, WHOLE.replace("min(c.claim, money)", "c.claim"))),
    ("what was credited does not lower what can be disputed", (OTHERS, OTHERS.replace("self.remainder(a, c.item)", "money"))),
    ("what was denied lowers what can be disputed", (OTHERS, "money -= sum(e.disputed for e in mine if e.item == c.item)")),
    ("one dispute for a part, whatever the error", (KEY, "        key = lambda e: (e.item, e.part) + ((e.posted, e.claim) if e.reason == 4 else ())\n")),
    ("one dispute for a purchase and an error", (KEY, KEY.replace("e.item, e.part", "e.item"))),
    ("a withdrawn claim bars the same error", ("if any(key(e) == key(c) and e.state != 6 for e in mine):", "if any(key(e) == key(c) for e in mine):")),
    ("a verdict before its claim is dropped", ("        elif not c.legs & 2:\n", "        elif not c.legs & 1:\n            pass\n        elif not c.legs & 2:\n")),
    ("a second claim replaces the first", ("            if not c.legs & 1:\n", "            if not c.legs & 1 or not c.state:\n")),
    ("the mark of a dispute stays on later statements", ("        if any(k.state == 1 for k in cases):\n", "        if any(k.state in IN_EFFECT for k in cases):\n")),
    ("the printed minimum contains a fee that came back", ("        if back:\n", "        if False:\n")),
    ("a credit is a payment", ("            self.add(led, 0, 8, -x)\n", "            self.add(led, 0, 8, -x)\n            self.add(led, 48, 8, x)\n")),
    ("the running sum keeps the days of the credited amount", (END, END.replace("max(0, total)", "self.g(led, 40, 8, True)"))),
    ("grace comes back with the cycle after the credit", (END, "        self.s(led, 40, 8, max(0, total))\n")),
    ("money that is claimed again is withheld twice", (LEAVES, "        out = lambda mine: sum(c.disputed for c in now if mine(c)) + sum(c.credited for c in given if mine(c) and c not in now)\n")),
    ("money that is claimed again is set aside twice", (IDLE, "            return sum(c.disputed if out_of_balance(c, s0, v, due_of, d) else c.credited for c in some), sum(c.credited for c in won)\n")),
    ("a claimed payment does not count for the statement", (RETURN, "        return asked, cap, cap, owed\n")),
    ("interest on a fee that came back stays", ("(max(0, last - z.due) * fees[j - 1] if j else 0)", "0")),
    ("interest on interest that came back stays", ("n * (sum(costs) + sum(fees[:j - 1] if j else []))", "n * sum(fees[:j - 1] if j else [])")),
    ("a cycle that need not have begun charged stays charged", ("        if was and not first:\n            q -= self.early(i, t)\n", "")),
    ("a purchase credited in its own cycle still costs", ("return every[0] - every[1], new[0], ", "return every[0] - every[1], new[0] - new[1], ")),
    ("the day of a credit is the first day of its window", (PAYBACK, PAYBACK.replace("x, self.hi,", "x, self.lo,"))),
    ("a verdict is looked at after the days of its step", (IN_TIME, IN_TIME.replace("c.legs & 2 and ", "c.legs & 2 and c.until >= self.hi - self.p.start_day and "))),
    ("a claim above the places goes to the last place", ("        if h >= self.all:\n", "        if h >= self.all and h < self.all + 1 and self.p.disputes:\n            h -= 1\n        if h >= self.all:\n")),
    ("money claimed again after the due day comes off the statement twice", (LEAVES, "        out = lambda mine: reach([c for c in now if mine(c)]) + sum(c.credited for c in given if mine(c) and c not in now)\n")),
    ("the days on which money was set aside before are taken off again", ("if idle or there and id(c) in pair[0]]", "if there and id(c) in pair[0]]")),
    ("a day on which part of the money was set aside is left out for all of it", (LEFT, LEFT + " if not any(idle and c not in self.won for c, (_, idle) in zip(self.cs, sight)) else 0")),
    ("every two claims on the same money give way to each other", (OVER, "    return True\n")),
    ("of claims on the same money only the largest counts", (REACH, "        n += max(c.disputed if any(c is w for w in whole) else c.credited for c in cs)\n")),
    ("money that was credited is free for the next claim", (STAYS, "if not over_before(c, e))")),
    ("a claim made on the day on which the one before it ended stands beside that one", (OVER, DAYS_OF + "last < e.opened\n")),
    ("whoever ended by the day of a claim had ended before it", (OVER, DAYS_OF + "last <= e.opened\n")),
    ("claims on the same money are told in the order of their times", (NEXT, NEXT.replace("c.nth", "(c.opened, c.claim_s)")), (OVER, "    return c.nth < e.nth and e.along != c.nth\n")),
    ("a claim was withdrawn on the day that its record names", (GONE, GONE.replace("c.day", "sorted((c.opened, c.found_s // 86_400 - 1, c.until))[1]"))),
    ("a withdrawn claim had set nothing aside", (GONE, "    if c.state == 6:\n        return False\n")),
    ("a payment that was not credited is judged from the statement that shows it", (FEES, FEES + "        fees = [f * (c.reason != 4 or i >= c.g) for i, f in enumerate(fees)]\n")),
    ("a repeat fee looks seven statements back", ("if any(K[max(0, i - 6):i])", "if any(K[max(0, i - 7):i])")),
    ("a repeat fee looks five statements back", ("if any(K[max(0, i - 6):i])", "if any(K[max(0, i - 5):i])")),
    ("the days that come back leave out the unpaid part", ("return z.paid * (z.due - z.cut) + max(0, self.asks[t][j - 1][3]) * (z.cut - z.closing - 1)", "return z.paid * (z.due - z.cut)")),
    ("what a payment brings back goes to the last credited dispute", ("self.correct(a, recent[0], ", "self.correct(a, recent[-1], ")),
    ("a claim on the due day does not count", (NOW, NOW.replace("s0 + c.opened <= z.due", "s0 + c.opened < z.due"))),
    ("the day of the claim still costs interest", ("    if not c.aside or d < s0 + c.opened:\n", "    if not c.aside or d <= s0 + c.opened:\n")),
    ("a purchase posted on the cut day is not on the statement", ("not lo <= day <= min(hi, self.hi)", "not lo <= day <= min(hi - (c.g < v), self.hi)")),
    ("the mark of a dispute is for every one opened in the cycle", ("        if any(k.state == 1 for k in cases):\n", "        if any(k.state == 1 or k.state in IN_EFFECT and self.p.start_day + k.opened > (self.g(self.stmt(a, c - 1), 28, 4) if c else 0) for k in cases):\n")),
]


def plant(pairs):
    src = open(disputes_b.__file__, encoding='utf-8').read()
    for old, put in pairs:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, put)
    mod = type(sys)('planted11')
    mod.__file__ = disputes_b.__file__
    sys.modules['planted11'] = mod
    exec(compile(src, 'planted11', 'exec'), mod.__dict__)
    return mod


def shows(make, d, recs):
    try:
        return life.differ(new_a(d), make(d), recs) is not None
    except (OverflowError, ValueError, IndexError, struct.error):
        return True


def misreadings(n, part=0, of=1):
    missed, silent = 0, []
    kept, more = [], (c[1:] for c in itertools.chain(overlaps(max(1, n // 20)), pool(12 * n), chains(n)) if c[1]['R'] == 11)

    def cases():                                            # the same streams for each misreading, made once
        yield from kept
        for c in more:
            kept.append(c)
            yield c
    for what, *pairs in W[part::of]:
        mod = plant(pairs)
        make = lambda d: new_b(d, mod)
        hit, tried = [], 0
        for c in cases():                                   # up to the sixth that shows it; a rare one gets more streams, up to the first
            if len(hit) == 6 or hit and tried >= 3 * n:
                break
            tried += 1
            if shows(make, *c):
                hit.append(c)
        found = collections.Counter()
        for c in hit:
            try:
                found.update(judged(*c, onto=make))
            except (OverflowError, ValueError, IndexError, KeyError, struct.error):
                found['no table'] += 1
        ex.RUNS.clear()
        shown = []
        for s in ex.sections():
            try:
                bad = ex.example(s, make)[1]
            except (OverflowError, ValueError, IndexError, AssertionError, struct.error):
                bad = True
            if bad:
                shown.append(s.split(':')[0])
        missed += not hit or not shown
        if not found:
            silent.append(what)
        print(f"{len(hit):5} of {tried}  {what}  (invariants, first {len(hit)}: "
              f"{', '.join(f'{k} {v}' for k, v in sorted(found.items())) or 'silent'}; examples: {len(shown)}, {' '.join(shown[:8]) or 'none'})", flush=True)
    print(len(W[part::of]) - missed, 'of', len(W[part::of]), 'misreadings shown by a stream and by an example;', len(silent), 'pass every invariant:')
    print(*silent, sep='\n')
    return not missed


# -- planted images --------------------------------------------------------------------------------------------------
Q, Q1, Q2, L, U, S1 = 'dispute(0, 0)', 'dispute(0, 1)', 'dispute(0, 2)', 'ledger(0)', 'auth(0)', 'statement(0, 1)'
PLANTED = [                                                 # the table of planted images of the proof leaf: example, barrier, earlier barrier,
    ('E1', '29 Jan', None, False, {(Q, 'fee_credited'): 2_499, (L, 'posted_balance'): 1, (U, 'open_to_buy'): 99_999_998}, 'DV4'),    # with ingress,
    ('E21', '11 Feb', None, False, {(Q, 'interest_credited'): 6_199, (L, 'posted_balance'): 10_621, (U, 'open_to_buy'): 99_989_378}, 'DV5'),    # edits, line
    ('E1', '29 Jan', None, False, {(Q, 'state'): 3}, 'DV1'),
    ('E1', '29 Jan', None, False, {(L, 'posted_balance'): 1, (U, 'open_to_buy'): 99_999_998}, 'INV-002 INV-004'),
    ('E15', '11 Feb', None, False, {(Q, 'state'): 2}, 'DV1'),
    ('E15', '12 Jan', None, False, {(Q, 'interest_credited'): 1}, 'DV1'),
    ('E15', '12 Jan', None, False, {(Q, 'resolve_on'): 92}, 'DV2'),
    ('E15', '12 Jan', None, True, {(Q, 'opened_on'): 10}, 'DV7'),
    ('E15', '12 Jan', None, False, {(Q, 'opened_on'): 10}, None),
    ('E15', '12 Jan', None, True, {(Q, 'disputed'): 99_999}, None),
    ('E42', '7 Jan', None, False, {(Q2, 'state'): 1, (Q2, 'disputed'): 60_000, (Q2, 'opened_on'): 5, (Q2, 'resolve_on'): 91, (Q2, 'marks'): 1}, 'DV3'),
    ('E22', '3 Feb', None, False, {(S1, 'flags'): 0}, 'DV6'),
    ('E22', '3 Feb', None, False, {(S1, 'minimum_due'): 2_501}, 'INV-030'),
    ('E22', '3 Feb', None, True, {(Q, 'legs'): 5}, 'DV7'),
    ('E22', '3 Feb', None, False, {(Q, 'legs'): 5}, None),
    ('E15', '12 Feb', '11 Feb', False, {(Q, 'verdict_s'): 1}, 'DV8'),
    ('E15', '12 Feb', None, False, {(Q, 'verdict_s'): 1}, None),
    ('E15', '11 Jan', None, False, {(Q, 'state'): 0, (Q, 'disputed'): 0, (Q, 'opened_on'): 0, (Q, 'resolve_on'): 0, (Q, 'marks'): 0, (Q, 'turn'): 0}, 'DV9'),
    ('E27', '5 Feb', None, True, {(L, 'interest_sum'): 326_219}, 'VI5'),
    ('E27', '5 Feb', None, False, {(L, 'interest_sum'): 326_219}, None),
    ('E21', '11 Feb', None, True, {(L, 'interest_sum'): 0}, None),       # a sum too low in the cycle of a credit
    ('E26', '1 Mar', None, False, {(L, 'grace'): 1}, 'VI2'),            # a mark of grace that did not go with the credit
    ('E1', '27 Jan', '26 Jan', True, {(Q, 'marks'): 1}, 'DV10 VI5'),
    ('E1', '27 Jan', None, False, {(Q, 'marks'): 1}, None),
    ('E34', '4 Mar', '3 Mar', True, {(Q1, 'state'): 9}, 'DV11'),
    ('E34', '4 Mar', '3 Mar', False, {(Q1, 'state'): 9}, None),
    ('E92', '24 Jan', '23 Jan', True, {(Q2, 'beside'): 0}, 'DV11'),     # which one was open is seen at the step alone
    ('E92', '24 Jan', None, False, {(Q2, 'beside'): 0}, None),
    ('E92', '24 Jan', None, False, {(Q2, 'turn'): 2}, 'DV3'),
    ('E94', '4 Feb', None, True, {(Q, 'credited_on'): 32}, 'DV7 VI5'),
    ('E95', '3 Jan 00:02', '2 Jan', True, {(Q, 'state'): 9}, 'DV11'),    # what refused these two claims is gone when the image is made
    ('E96', '3 Jan 00:02', '2 Jan', True, {(Q, 'state'): 7}, 'DV11'),
    ('E97', '3 Jan', '2 Jan', True, {(Q, 'state'): 7, (Q, 'disputed'): 0, (Q, 'opened_on'): 0, (Q, 'resolve_on'): 0, (Q, 'marks'): 0, (Q, 'turn'): 0}, 'DV11 VI5'),     # and what would open this one came in its own step
    ('E97', '3 Jan', '2 Jan', True, {(Q, 'state'): 8, (Q, 'disputed'): 0, (Q, 'opened_on'): 0, (Q, 'resolve_on'): 0, (Q, 'marks'): 0, (Q, 'turn'): 0}, 'DV11 VI5'),
]


def planted():
    ok = True
    for name, day, before, ingress, edits, want in PLANTED:
        d, recs, _ = ex.records(ex.named(name[1:]))
        m, old = new_a(d), []
        h = inv.History(m)
        at, early = (ex.when(x if ':' in x else x + ' 00:00', d) if x else None for x in (day, before))
        for r in recs:
            h.feed(r, m.push(r))
            if r[22] == 0xFF and u(r, 8, 8) == early:
                old = [inv.snap(m)]
            if r[22] == 0xFF and u(r, 8, 8) == at:
                break
        right = inv.check(m, old, h)
        for (slot, f), v in edits.items():
            a, k = map(int, re.findall(r'\d+', slot + ' 0')[:2])
            put = {'d': m.dispute, 's': m.statement}.get(slot[0])
            setattr(put(a, k) if put else m.ledger(a) if slot[0] == 'l' else m.auth(a), f, v)
        got = sorted({v.split()[0] for v in inv.check(m, old, h if ingress else None)})
        good = not right and got == (want or '').split()
        ok &= good
        print('' if good else 'WRONG', name, day, edits, 'with' if ingress else 'without', 'ingress; right:', right or 'silent', 'planted:', *(got or ['silent']))
    return ok


# -- vectors -------------------------------------------------------------------------------------------------------
def write(n):
    out, seen = [], collections.Counter()

    def add(name, d, recs):
        runs = [ex.play(make, d, recs, [(d['R'], None)]) for make in (new_a, new_b)]
        assert runs[0][1:] == runs[1][1:], name
        m = new_a(d)
        m.load(runs[0][1], 0)
        if d['R'] == 11:
            census(m, seen)
        out.append(five.pack(runs[0], recs, d, name))
    for sec in ex.sections():
        if '| Time | Record |' in sec:
            d, recs, _ = ex.records(sec)
            add(sec.split(':')[0], d, recs)
    rows = []
    for name, d, recs in pool(12 * n):                      # the short streams that reach the most, a third of each kind of stream
        if d['R'] < 11 or len(recs) > 700:
            continue
        m, c = new_a(d), collections.Counter()
        for r in recs:
            m.push(r)
        census(m, c)
        rows.append((-len([k for k in c if c[k]]), len(rows), name, d, recs))
    rows.sort(key=lambda r: r[:2])
    for _, _, name, d, recs in rows[:n]:
        add(name, d, recs)
    head = ("Hex, trailing zero bytes left out: a record or egress record has 128 bytes, a slot 64. Slots not named are zero. The "
            "state is the one after the last record. dead_letters: [dlq_op_index, dlq_reason] in order; the hashes are over whole "
            "records. Synthetic data.")
    with open(os.path.join(HERE, 'vectors.json'), 'w', encoding='utf-8') as f:
        f.write('{"about": ' + json.dumps(head) + ',\n"vectors": [\n' + ',\n'.join(json.dumps(v, separators=(',', ':')) for v in out) + '\n]}\n')
    print(len(out), 'vectors,', sum(len(v['records']) for v in out), 'records;', os.path.getsize(os.path.join(HERE, 'vectors.json')), 'bytes', dict(seen))
    return True


def vectors():
    vs = json.load(open(os.path.join(HERE, 'vectors.json'), encoding='utf-8'))['vectors']
    bad = []
    for v in vs:
        recs, d = [bytes.fromhex(h).ljust(128, b'\0') for h in v['records']], v['params']
        for make in (new_a, new_b):
            run = ex.play(make, d, recs, [(d['R'], None)])
            if {**v, **five.pack(run, recs, d, v['name'])} != v:
                bad.append(v['name'])
    print(len(vs), 'vectors;', len(bad), 'differences', bad[:5])
    return not bad


if __name__ == '__main__':
    cmd, arg = (sys.argv[1:2] or ['compare'])[0], [int(x) for x in sys.argv[2:]]
    ok = {'compare': lambda: compare(*(arg or [100])), 'twins': lambda: twins(*(arg or [300])), 'idle': lambda: idle(*(arg or [60])), 'examples': examples, 'raised': raised,
          'misreadings': lambda: misreadings(*(arg or [40])), 'planted': lambda: planted(), 'write': lambda: write(*(arg or [40])),
          'vectors': lambda: vectors()}[cmd]()
    sys.exit(not ok)
