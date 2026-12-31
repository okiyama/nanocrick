"""The world generator of world-design.md at rules version 9 (its section 17) in Python, with model A in place of the oracle, to
choose and check the values of the named set `refunds` before any code is written.

    python3 refunds_world.py          version 9 without refunds beside version 7 (the set `parts`); the refund floor of `refunds`;
                                      the properties W26 and W27 on its stream; the invariants at every barrier
    python3 refunds_world.py attacks  the mutation kinds 84 to 94 on it
    python3 refunds_world.py places   the default of `refunds_per_account` for `slice` and `year`, and the greatest number of
                                      refunds that the pre-pass counts there

What versions 1 to 7 bring is the text of ../approval-parts/parts_world.py with the refunds put in at three places."""
import collections
import hashlib
import os
import sys
import refunds_a
import refunds_check as check
import refunds_invariants as inv
from refunds_a import AFTER_TEST, NOT_POSTED, OVER_REFUNDED, REFUND, seal, u

DAY, MAX = 86_400_000, 99_999_999
SHIPPING = 2_000                                            # cents: the most a refund lies above its purchase


def refund_times(p, r, T, halves):
    """The milliseconds at which the refunds of a purchase come, whose last clearing stands at T."""
    return sorted(T + p['P'] * 1000 + r.below(p['refund_days'] * DAY) for _ in range(1 + halves))


def refunds(p, a, k, j, y, T, D):
    """What comes back of a purchase of which y cents are cleared, the last at T -> [(time, amount, named)]."""
    r = D(p['seed'], 21, a, k, j)
    if not r.chance(p['refund']):
        return []
    halves, partial, unnamed, excess = (r.chance(p[k]) for k in ('refund_halves', 'refund_partial', 'refund_unnamed', 'refund_excess'))
    x = 1 + r.below(y - 1) if partial and y > 1 else y + 1 + r.below(SHIPPING) if excess and not partial and y <= MAX - SHIPPING else y
    halves = halves and x > 1
    return [(t, v, not unnamed) for t, v in zip(refund_times(p, r, T, halves), (x // 2, x - x // 2) if halves else (x,))]


def most(p, attempts, D):
    """The pre-pass: for the account with most of them, the refunds there would be if every attempt were approved."""
    n = [0] * p['accounts']
    for a in range(p['accounts']):
        for _, _, k, j, _ in attempts(p, a):
            r = D(p['seed'], 21, a, k, j)
            n[a] += (1 + r.chance(p['refund_halves'])) if r.chance(p['refund']) else 0
    return max(n)


def seven():
    src = open(os.path.join(check.HERE, '..', 'approval-parts', 'parts_world.py'), encoding='utf-8').read()
    for old, new, n in (
            ("HOLD_DAYS=p['hold'])", "HOLD_DAYS=p['hold'], F=p['F'])", 2),
            ("        what, todo = messages(p, a, k, j, x, t, T)\n", "        what, todo = messages(p, a, k, j, x, t, T)\n"
             "        cleared = [(q, y) for q, rank, y, _, _ in todo if rank == 4]\n"
             "        for q, y, named in (refunds(p, a, k, j, sum(y for _, y in cleared), max(cleared)[0], D) if cleared else ()):\n"
             "            count['refunds beyond the range'] += q >= end\n"
             "            if q < end:\n"
             "                heapq.heappush(heap, (q, 8, a, app, y, named, tuple(kw.values())))\n", 1),
            ("        elif rank == 5:\n", "        elif rank == 8:\n            _, _, a, app, y, named, (issuer, mer, code) = e\n"
             "            push(REFUND(m.Q0 + a * m.F + back[a], 1 + a, app if named else 0, y, t * 10**6, merchant=mer, mcc=code, issuer=issuer, seq=number()))\n"
             "            back[a] += 1\n            count['refunds'] += 1\n        elif rank == 5:\n", 1),
            ("    heapq.heapify(heap)\n", "    heapq.heapify(heap)\n    back = [0] * A\n", 1),
            ("    return out, par, count\n", "    count['refunds of one account, at most'] = max(back)\n    return out, par, count\n", 1)):
        assert src.count(old) == n, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('world9')
    mod.__file__ = os.path.join(check.HERE, '..', 'approval-parts', 'parts_world.py')
    exec(compile(src.replace("\nif __name__ == '__main__':", "\nif False:"), 'world9', 'exec'), mod.__dict__)
    mod.Model, mod.REFUND, mod.refunds = refunds_a.Model, REFUND, refunds
    return mod


world7 = seven()
D, attempts = world7.D, world7.w.attempts
REFUNDS = dict(refund=30, refund_halves=100, refund_partial=300, refund_unnamed=100, refund_excess=20, refund_days=30)
NONE = dict(REFUNDS, refund=0)
refund_set = {**world7.parts, **dict(R=9, F=128, accounts=48, end=world7.parts['start'] + 99, classes=((1, 200), (1, 400)), part_split=600,
                                     refund=850, refund_halves=300, refund_partial=600, refund_unnamed=200, refund_excess=150,
                                     refund_days=20)}


def places(p):
    """The default of refunds_per_account: twice the expected number for the busiest class, and 16 more."""
    days = p['end'] + 1 - p['start']
    lo, hi = p['burst_size']
    rate = 2 * max(r for _, r in p['classes']) + p['burst'] * (lo + hi)   # attempts per 1,000 days, doubled for whole numbers
    per = p['refund'] * (1_000 + p['refund_halves'])
    top = days * rate * per
    return 2 * -(-top // (2_000 * 1_000 * 1_000)) + 16


def generate(p):
    n = most(p, attempts, D)
    assert n <= p['F'], ('refunds_per_account', n)
    return world7.generate(p)


def wrong(recs, par):
    """Violations of W26 and W27; merchant, mcc and issuer are not compared."""
    m, taken, posted, cleared, bad, held = refunds_a.Model(**par), collections.Counter(), collections.Counter(), collections.Counter(), [], []
    for i, r in enumerate(recs):
        cat, h = u(r, 20, 2) if r[22] == 1 else 0, u(r, 16, 4)
        if cat == 4:
            held.append((h, u(r, 24, 8)))
        if r[22] == 0xFC:
            for h, x in held:
                posted[h] += x
            held = []
        if cat == 11:
            a, k = divmod(h - m.Q0, m.F)
            if not (0 <= a < m.A and k == taken[a]) or u(r, 64, 4) != 1 + a:
                bad.append((i, 'W26'))
            taken[a] += 1
            q = u(r, 68, 4)
            cleared[q] += u(r, 24, 8)
            if q and ((q - m.P0) // m.N != a or not posted[q] or cleared[q] > posted[q] + SHIPPING):
                bad.append((i, 'W27'))
    return bad


class Floor(check.Rivals):
    def __init__(self, **kw):
        super().__init__(**kw)
        self.seen = collections.Counter()

    def due_test(self, a, d):
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        due = 1 <= v <= self.C and self.statement(a, v - 1).due_day == d
        ask = self.required(a, v - 1) if due else 0
        super().due_test(a, d)
        if due and led.past_due and ask < self.statement(a, v - 1).minimum_due:
            self.seen['a late fee for less than the printed minimum'] += 1


def floor(p):
    recs, par, count = generate(p)
    m, waiting, cycles = Floor(**par), 0, collections.defaultdict(set)
    for r in recs:
        if r[22] == 0xFC:
            was = {h: s.posted for h, s in m.slots.items() if m.kind(h) == 'APPROVAL'}
            c = [m.ledger(a).cycles_closed for a in range(m.A)]
        m.push(r)
        if r[22] == 0xFC:
            for h, s in m.slots.items():
                if m.kind(h) == 'APPROVAL' and s.posted > was.get(h, 0):
                    cycles[h].add(c[(h - m.P0) // m.N])
        waiting += r[22] == 0xFF and any(s.legs > s.state for h, s in m.slots.items() if h >= m.Q0)
    f = m.seen
    f['barriers with a refund that waits'] = waiting
    for a in range(m.A):
        rs, by = m.credited(a), collections.Counter()
        for c in range(m.C + 1):
            now = [r for r in rs if r.credited_cycle == c]
            f['a new part that newest first makes higher'] += sum(n > r.new_part for r, n in zip(now, check.newest_first(m, a, c, now)))
        for r in rs:
            by[r.approval_slot] += 1
            new, old = r.new_part, r.refund_amount - r.new_part
            named = r.approval_slot > 0
            f['named, all old'] += named and new == 0
            f['named, all new'] += named and old == 0
            f['new and old in one refund'] += new > 0 and old > 0
            f['of a purchase posted in two cycles or more'] += named and len(cycles[r.approval_slot]) > 1
            f['unnamed'] += not named
            f['OVER_REFUNDED'] += bool(r.marks & OVER_REFUNDED)
            f['NOT_POSTED'] += bool(r.marks & NOT_POSTED)
            f['AFTER_TEST'] += bool(r.marks & AFTER_TEST)
            f['on no statement'] += r.credited_cycle >= m.ledger(a).cycles_closed
        f['purchases refunded twice'] += sum(n > 1 for h, n in by.items() if h)
        f['statements in credit'] += sum(m.statement(a, c).new_balance < 0 for c in range(m.ledger(a).cycles_closed))
    return dict(count, records=len(recs)), f, wrong(recs, par), (recs, par)


def put(r, *edits):
    r = bytearray(r)
    for off, n, v in edits:
        r[off:off + n] = v.to_bytes(n, 'little', signed=v < 0)
    return seal(r)


def mutated(recs, par, kind, i):
    """Mutation kind 84 to 94 on the refund at i, with a fixed draw -> records, or None when the record is no target."""
    m = refunds_a.Model(**par)
    recs, r = list(recs), recs[i]
    h, x, q = u(r, 16, 4), u(r, 24, 8), u(r, 68, 4)
    a, k = divmod(h - m.Q0, m.F)
    is_ = lambda s, c: s[22] == 1 and s[20] == c
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    mine = sum(is_(s, 11) and u(s, 64, 4) == 1 + a for s in recs)
    if kind == 84: recs.insert(after, r)
    if kind == 85: recs.insert(after, put(r, (24, 8, x + 1)))
    if kind == 86:
        if mine >= m.F:
            return None
        recs.insert(after, put(r, (16, 4, m.Q0 + a * m.F + mine)))
    if kind == 87:
        if not q or m.F and sum(u(s, 24, 8) for s in recs if is_(s, 4) and u(s, 16, 4) == q) > MAX - SHIPPING - 100:
            return None
        recs[i] = put(r, (24, 8, sum(u(s, 24, 8) for s in recs if is_(s, 4) and u(s, 16, 4) == q) + SHIPPING + 1))
    if kind == 88: recs[i] = put(r, (24, 8, 0))
    if kind == 89:
        if not q:
            return None
        recs.insert(next(j for j, s in enumerate(recs) if is_(s, 2) and u(s, 68, 4) == q), recs.pop(i))
    if kind == 90:
        if not q:
            return None
        recs[i] = put(r, (68, 4, m.P0 + (q - m.P0 + m.N) % (m.A * m.N)))
    if kind == 91: recs[i] = put(r, (16, 4, m.Q0 + (a + 1) * m.F))
    if kind == 92: recs[i] = put(r, (80 + 47, 1, 1))
    if kind == 93: recs[i] = put(r, (8, 8, 0))
    if kind == 94:
        j = next((j for j in range(i, len(recs) - 1) if recs[j][22] == 0xFC and recs[j + 1][22] == 0xFF), None)
        if j is None or j + 3 >= len(recs):
            return None
        recs.insert(j, recs.pop(i))
    return recs


def attacks(p, tries=3):
    recs, par, _ = generate(p)

    def played(recs):
        m, waits = refunds_a.Model(**par), 0
        for r in recs:
            m.push(r)
            waits += r[22] == 0xFF and any(s.legs > s.state for h, s in m.slots.items() if h >= m.Q0)
        return m, waits
    m0, _ = played(recs)
    for kind in range(84, 136):
        seen, n = collections.Counter(), 0
        for i in [i for i, r in enumerate(recs) if r[22] == 1 and r[20] == 11][3::7]:
            out = mutated(recs, par, kind, i)
            if out is None:
                continue
            m, waits = played(out)
            a = u(recs[i], 64, 4) - 1
            old, new = ([s.b for h, s in sorted(x.slots.items()) if h] for x in (m0, m))
            bad = {v for _, v in wrong(out, par)}
            seen['breaks ' + ' '.join(sorted(bad)) if bad else 'W26 and W27 hold'] += 1
            seen['slots as the base'] += old == new
            seen['dead letters'] += len(m.dlq)
            seen['barriers with a refund that waits'] += waits
            seen['more NOT_POSTED'] += sum(bool(r.marks & 2) for r in m.credited(a)) - sum(bool(r.marks & 2) for r in m0.credited(a))
            seen['more OVER_REFUNDED'] += sum(r.marks & 1 for r in m.credited(a)) - sum(r.marks & 1 for r in m0.credited(a))
            seen['balance of the account lower'] += m.ledger(a).posted_balance < m0.ledger(a).posted_balance
            n += 1
            if n == tries:
                break
        print('kind', kind, n, 'targets', dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(refund_set))
    if sys.argv[1:] == ['places']:
        for name, p in ('slice', {**world7.w.SLICE, **REFUNDS}), ('year', {**world7.year, **REFUNDS}):
            print(name, 'default', places(p), 'counted by the pre-pass', most(p, attempts, D))
        sys.exit()
    if sys.argv[1:2] == ['try']:                            # python3 refunds_world.py try refund=500 seed=1 ...
        for k, v in {**{}, **dict(x.split('=') for x in sys.argv[2:])}.items():
            refund_set[k] = eval(v)
        count, found, bad, _ = floor(refund_set)
        sys.exit(print(sys.argv[2:], dict(count), *(f'{k}: {v}' for k, v in sorted(found.items())), bad[:5], sep='\n'))
    p7 = world7.parts
    a, b = generate({**p7, **NONE, 'R': 9, 'F': 0})[0], generate({**p7, **NONE, 'F': 0})[0]
    print('parts at version 9 without refunds as at version 7:', a == b, len(a), 'records',
          hashlib.sha256(b''.join(a)).hexdigest())
    count, found, bad, (recs, par) = floor(refund_set)
    print(*(f'{k}: {v}' for k, v in count.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('W26 or W27 broken:', bad[:5], ' the pre-pass counts', most(refund_set, attempts, D), 'default of places', places(refund_set))
    print('sha256', hashlib.sha256(b''.join(recs)).hexdigest())
    print('invariants violated:', check.judged(par, recs) or 'none', ' models differ at', check.life.differ(check.new_a(par), check.new_b(par), recs))
