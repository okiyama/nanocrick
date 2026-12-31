"""The world generator of world-design.md at the version of statement-design.md (its section 17) in Python, with model A in place of
the oracle, to choose and check the values of the named set `statement` before any code is written.

    python3 -B statement_world.py          without waivers and held-up payments the records of version 8 (the set `interest`); the
                                           floor of `statement`; property W24 on its stream
    python3 -B statement_world.py attacks [kind ...]  the mutation kinds 73 to 85 on it, or those named

It writes ingress bytes only, no manifest. What versions 1 to 8 bring is taken from ../approval-parts/parts_world.py and
../interest/interest_world.py; the places that change are listed in `EDITS`."""
import collections
import copy
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', 'interest'), os.path.join(HERE, '..', 'approval-parts')]
import interest_world as iw
import parts_world
import statement_a as sa
from limit_world import DAY, Draw as D, day, dom
from statement_a import CORRECTION, MAX, R_STATEMENT, WAIVER, seal, u

SHARES = dict(waive=200, held_up=10, aware=500, aware_cent=100)
statement = {**iw.bearing, **SHARES, 'R': R_STATEMENT, 'waive': 500, 'held_up': 500, 'aware': 500, 'aware_cent': 450}


def after(d, cycle_day):
    """The next closing day after d."""
    d += 1
    while dom(d) != cycle_day:
        d += 1
    return d


def due_of(closing, cycle_day):
    """rules-design.md section 6.4: the first day with this day of the month that lies at least 21 days after the cut."""
    e, d = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5, closing + 22
    while dom(d) != e:
        d += 1
    return d


class Office:
    """What the issuer and a cardholder who knows of a mistake add to the payment (t, x) for the statement cut on `closing`."""

    def __init__(self, p, m, cycle):
        self.p, self.m, self.cycle, self.late, self.waiver, self.count = p, m, cycle, {}, {}, collections.Counter()

    def payment(self, a, closing, st, how, x, t):
        """-> (time, amount) of the payment, and what goes into the heap: (time, account, statement, reason)"""
        p, s, due, j, todo = self.p, self.p['seed'], st.due_day, self.m.ledger(a).cycles_closed - 1, []
        nxt = after(closing, self.cycle[a])
        end = (p['end'] + 1) * DAY
        # the correction of the statement before is sent now that this one is cut
        if (a, j - 1) in self.late:
            x0, right, came = self.late[a, j - 1]
            r = D(s, 21, a, closing)
            v, k, ms = r.below(10), r.below(20), r.below(DAY)
            q = (due - k if v < 6 else due + 1 + k % (nxt - due) if v < 9 else due_of(nxt, self.cycle[a]) + 1 + k % 5) * DAY + ms
            todo.append((q if came <= p['end'] else end, a, j - 1, CORRECTION))
        # the payer who knows
        waived = self.waiver.get((a, j - 1), 0) // DAY
        if ((a, j - 1) in self.late or closing < waived <= due and st.late_fee) and x and how in ('full', 'minimum'):
            v = D(s, 22, a, closing).below(1000)
            if v < p['aware'] + p['aware_cent']:
                b, least = self.right(a, j, closing, self.late.get((a, j - 1)), waived)
                x = max(0, (b if x == st.new_balance else least) - (v >= p['aware']))
                self.count['payments of one who knows'] += 1
                if waived:                                  # not before the waiver
                    t = max(t, self.waiver[a, j - 1])
        # held up on the way
        r = D(s, 19, a, closing)
        hit, k = r.below(1000) < p['held_up'], r.below(3)
        if hit and x >= st.minimum_due > 0 and t < (due + 1) * DAY:
            right, t = t // DAY, (due + (1, 2, 9)[k]) * DAY + t % DAY
            self.late[a, j] = x, right, t // DAY
            self.count['payments held up'] += 1
        # a waiver, looked at when its time comes
        r = D(s, 20, a, closing)
        hit, k, ms = r.below(1000) < p['waive'], r.below(23), r.below(DAY)
        if hit and (a, j) not in self.late:
            q = (due + 4 + k) * DAY + ms
            self.waiver[a, j] = q
            todo.append((q, a, j, WAIVER))
        return t, x, [e for e in todo if e[0] < end or self.count.update(['credits beyond the range'])]

    def right(self, a, j, closing, moved, waived):
        """Balance and minimum that statement j should have asked for by its due day, if the correction or the waiver for the one
        before were applied now. Asked of the model, on a copy of the place."""
        m, g = self.m, self.m.page(a, j - 1)
        keep = bytes(g.b)
        if moved:
            old = m.judge(a)
            g.asked, g.right_day, g.entered_day = g.asked + moved[0], *moved[1:]
            got = m.judge(a, (j - 1,), old, closing + 1)
        else:
            g.waived_day = waived
            got = m.judge(a)
        g.b[:] = keep
        return max(0, got.balance[j]), got.required[j]

    def credit(self, t, a, j, why):
        """The record, or None when there is no fee to waive."""
        m, n, led = self.m, self.m.ledger(a).cycles_closed, self.m.ledger(a)
        if why == WAIVER:
            if not (m.judge(a).kept[j] and (m.statement(a, j + 1).late_fee if j + 1 < n else led.cycle_late_fee)):
                return None
            self.count['waivers'] += 1
            return sa.CREDIT(m, 1 + a, j, WAIVER, 0, t * 10**6)
        self.count['corrections'] += 1
        x, right, came = self.late[a, j]
        return sa.CREDIT(m, 1 + a, j, CORRECTION, x, t * 10**6, (right, came))


EDITS = (
    ("push(OPENACC(1 + a, limit, cycle[a], ", "push(OPENRATE(1 + a, limit, cycle[a], rate(p, a), "),
    ("        if x <= 0:\n            return\n        x = min(x, 99_999_999)\n", "        if how == 'full':\n            x = answer(p, a, closing, b, mi)\n        x = min(max(x, 0), 99_999_999)\n"),
    ("        for i, v in enumerate([x // 2, x - x // 2] if r.chance(p['split'])", "        two = r.chance(p['split'])\n        t, x, credits = office.payment(a, closing, st, how, x, t)\n"
     "        for c in credits:\n            heapq.heappush(heap, (c[0], 9, *c[1:]))\n        for i, v in enumerate([] if x == 0 else [x // 2, x - x // 2] if two"),
    ("    def bill(a, closing):\n", "    office = Office(p, m, cycle)\n\n    def bill(a, closing):\n"),
    ("        if b <= 0 or how == 'stop' and led.cycles_closed > stop:\n            return\n", "        if b <= 0:\n            return\n        gone = how == 'stop' and led.cycles_closed > stop\n"),
    ("        x = min(max(x, 0), 99_999_999)\n", "        x = 0 if gone else min(max(x, 0), 99_999_999)\n"),
    ("        elif rank == 5:\n", "        elif rank == 9:\n            r = office.credit(t, *e[2:])\n            if r:\n                r = bytearray(r)\n                r[0:8] = number().to_bytes(8, 'little')\n"
     "                push(seal(r))\n        elif rank == 5:\n"),
    ("    return out, par, count\n", "    count.update(office.count)\n    return out, par, count\n"))


def changed():
    src = open(parts_world.__file__, encoding='utf-8').read().split("if __name__ == '__main__':")[0]
    for old, new in EDITS:
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    mod = type(sys)('world22')
    mod.__file__ = parts_world.__file__
    mod.__dict__.update(rate=iw.rate, answer=iw.answer, Office=Office)
    exec(compile(src, 'world22', 'exec'), mod.__dict__)
    mod.__dict__.update(OPENRATE=sa.OPENRATE, Model=sa.Model)
    return mod.generate


generate = changed()


def is_credit(r): return r[22] == 1 and u(r, 20, 2) == 22


def days_of(p, m, h, cycle_day):
    """Closing day and due day of the statement of a place."""
    d = p['start'] - 1
    for _ in range((h - m.Q0) % m.C + 1):
        d = after(d, cycle_day)
    return d, due_of(d, cycle_day)


def cycles(recs):
    return {u(r, 16, 4) - 1: r[64] for r in recs if r[22] == 1 and u(r, 20, 2) == 1}


def wrong(p, recs, par):
    """Positions of the fee credits that violate W24."""
    m, bad, seen, now, cycle, paid = sa.Model(**par), [], set(), 0, cycles(recs), collections.Counter()
    for r in recs:                                          # by account and by the day of the book
        now = u(r, 8, 8) // 10**6 // DAY if r[22] == 0xFC else now or p['start']
        if r[22] == 1 and u(r, 20, 2) == 5:
            paid[u(r, 64, 4), now] += u(r, 24, 8)
    now = 0
    for i, r in enumerate(recs):
        if r[22] == 0xFC:
            now = u(r, 8, 8) // 10**6 // DAY
        if not is_credit(r):
            continue
        h, why = u(r, 16, 4), r[68]
        x, right, came = u(r, 24, 8), u(r, 72, 4), u(r, 76, 4)
        ok = why in (1, 2) and (h, why) not in seen and ((0 < x <= paid[1 + (h - m.Q0) // m.C, came] and p['start'] <= right < came) if why == CORRECTION else x == right == came == 0)
        ok = ok and now > days_of(p, m, h, cycle[(h - m.Q0) // m.C])[1]
        seen.add((h, why))
        if not ok:
            bad.append(i)
    return bad


def floor(p):
    recs, par, count = generate(p)
    found, m = collections.Counter(), sa.Model(**par)
    for r in recs:
        m.push(r)
    new = day('2029-01-01')
    for a in range(m.A):
        n, got, led = m.ledger(a).cycles_closed, m.judge(a), m.ledger(a)
        q = [m.page(a, j) for j in range(n)]
        z = [m.statement(a, j) for j in range(n)]
        fee = got.fee
        found['12 credits in two calendar years'] += any(0 < d < new for x in q for d in (x.waived_day, x.corrected_day)) and any(
            d >= new for x in q for d in (x.waived_day, x.corrected_day))
        for j in range(n):
            tested, right = got.count[j], got.required[j]
            found[f'16 notice {sa.notice_of(q[j])}'] += 1
            if q[j].waived_day:
                cut = z[j + 1].closing_day if j + 1 < n else 1 << 30
                found['1 a waiver before the next cut' if q[j].waived_day <= cut else '2 a waiver after the next cut'] += 1
            if q[j].corrected_day:
                found['3 a correction after which a later fee is 0'] += any(fee[k] and not got.kept[k] and not q[k].corrected_day for k in range(j + 1, n))
                found['4 a correction after which a smaller later fee holds'] += any(0 < got.kept[k] < fee[k] for k in range(j + 1, n))
                found['(a repeat fee is a first one)'] += any(fee[k] == 4_100 and got.kept[k] == 3_000 for k in range(j + 1, n))
                found['5 a correction after two later due days'] += j + 2 < n and z[j + 2].due_day < q[j].corrected_day
                found['8 interest given back'] += q[j].interest_back > 0
                k = j + 1
                found['13 a payment that entered after the next cut'] += k < n and q[j].entered_day > z[k].closing_day
                found['14 a cycle that stays charged, with a smaller sum'] += k < n and got.lost[j] and q[j].day_sum < z[k].interest_sum
                if k < n and z[k].due_day < q[j].corrected_day and got.count[k] == got.balance[k] < z[k].new_balance:
                    found['10 the right balance paid before the correction, and grace lost'] += 1
                if k + 1 < n and z[k].due_day >= q[j].corrected_day and got.count[k] == got.balance[k] < z[k].new_balance and not z[k + 1].flags & 2:
                    found['9 grace kept by the right balance'] += 1
            if j + 1 < n and right < z[j].minimum_due:
                found['6 the required amount met to the cent'] += tested == right
                found['7 one cent below the required amount'] += tested == right - 1 and fee[j] > 0
            found['15 met by a payment after the due day'] += got.met[j] and got.count[j] < right <= got.total[j]
            six = range(max(0, j - 6), j)
            if fee[j] == 4_100 and any(q[k].waived_day for k in six) and not any(got.kept[k] and not q[k].waived_day for k in six):
                found['11 a repeat because of a waived fee'] += 1
    return dict(count, records=len(recs), W24=len(wrong(p, recs, par))), found


KINDS = ('credit_repeated', 'correction_repeated_other_amount', 'waiver_to_correction', 'correction_to_waiver', 'credit_before_its_fee', 'credit_for_last_statement',
         'credit_wrong_account', 'credit_reason_unknown', 'correction_out_of_range', 'waiver_with_amount', 'credit_byte_nonzero', 'credit_bad_timestamp',
         'correction_amount_too_high')


def mutated(p, recs, par, kind, i, n_):
    m, r, out, put = sa.Model(**par), recs[i], list(recs), parts_world.put
    tick = next(k for k in range(i, len(recs)) if recs[k][22] == 0xFC)
    why, x, h = r[68], u(r, 24, 8), u(r, 16, 4)
    if kind in (74, 76, 81, 85) and why != CORRECTION or kind in (75, 82) and why != WAIVER:
        return None
    a = (h - m.Q0) // m.C
    n = 0
    d = after(p['start'] - 1, cycles(recs)[a])
    while d <= p['end']:
        n, last, d = n + 1, d, after(d, cycles(recs)[a])
    if kind == 78 and u(r, 8, 8) // 10**6 >= last * DAY:
        return None
    if kind == 73: out.insert(tick + 1, r)
    if kind == 74: out.insert(tick + 1, put(r, (24, 8, x % MAX + 1)))
    if kind == 75: out[i] = put(r, (68, 1, CORRECTION))
    if kind == 76: out[i] = put(r, (68, 1, WAIVER), (24, 8, 0), (72, 8, 0))
    if kind == 77: out.insert(next(k for k in range(len(recs)) if recs[k][22] == 0xFF) + 1, out.pop(i))
    if kind == 78: out[i] = put(r, (16, 4, m.Q0 + a * m.C + m.C - 1))
    if kind == 79: out[i] = put(r, (64, 4, 1 + u(r, 64, 4) % m.A))
    if kind == 80: out[i] = put(r, (68, 1, (0, 3, 255)[i % 3]))
    if kind == 81: out[i] = put(r, ((24, 8, 0), (24, 8, -1), (24, 8, MAX + 1), (24, 8, -2**63), (72, 4, u(r, 76, 4)), (76, 4, p['end'] + 1))[n_ % 6])
    if kind == 82: out[i] = put(r, (24, 8, 1))
    if kind == 83: out[i] = put(r, ((69, 80, 127)[i % 3], 1, 1))
    if kind == 84: out[i] = put(r, (8, 8, (0, m.OPEN_NS - 1, m.END_NS, 2**64 - 1)[i % 4]))
    if kind == 85: out[i] = put(r, (24, 8, MAX))
    return out


def twin(m):
    """A copy of a model that goes on by itself."""
    n = copy.copy(m)
    n.slots, n.egress, n.dlq, n.payments = {}, list(m.egress), list(m.dlq), {k: dict(v) for k, v in m.payments.items()}
    for h, s in m.slots.items():
        n.slot(h).b[:] = s.b
    return n


def attacks(p, kinds):
    """Each kind on four of its targets, spread over the year; kind 81 on six, one for each value it offers."""
    recs, par, _ = generate(p)
    owed = lambda m: sum(m.ledger(a).posted_balance for a in range(m.A))

    def played(m, recs, first, keep=None):
        t = []
        for i, r in enumerate(recs[first:], first):
            if r[22] == 0xFF and keep is not None and len(t) % 30 == 0:
                keep.append((i, len(t), twin(m)))  # a run that is alike up to here goes on from here
            m.push(r)
            t += [m.table()] if r[22] == 0xFF else []
        return m, t
    keep = []
    m0, t0 = played(sa.Model(**par), recs, 0, keep)
    at = [i for i, r in enumerate(recs) if is_credit(r)]
    for kind in kinds:
        seen, most = collections.Counter(), 6 if kind == 81 else 4
        fit = [i for i in at if mutated(p, recs, par, kind, i, 0) is not None]
        for n_, i in enumerate(fit[len(fit) // most // 2::max(1, len(fit) // most)][:most]):
            out = mutated(p, recs, par, kind, i, n_)
            same = next(k for k, (x, y) in enumerate(zip(recs, out)) if x != y)
            first, done, m = max((k for k in keep if k[0] <= same), key=lambda k: k[0], default=(0, 0, sa.Model(**par)))
            m, t = played(twin(m), out, first)
            seen['targets'] += 1
            seen['every table as the base'] += t == t0[done:]
            seen['last table as the base'] += t[-1] == t0[-1]
            seen['dead letters'] += len(m.dlq) - len(m0.dlq)
            seen['more owed at the end than in the base'] += owed(m) > owed(m0)
            seen['less owed'] += owed(m) < owed(m0)
            seen['W24 broken'] += bool(wrong(p, out, par))
        print('kind', kind, KINDS[kind - 73], dict(seen), flush=True)

if __name__ == '__main__':
    if sys.argv[1:2] == ['attacks']:
        sys.exit(attacks(statement, [int(k) for k in sys.argv[2:]] or range(73, 73 + len(KINDS))))
    a, b = generate({**iw.bearing, **SHARES, 'R': R_STATEMENT, 'waive': 0, 'held_up': 0})[0], iw.generate(iw.bearing)[0]
    print('interest at this version without waivers and held-up payments as at version 8:', a == b, len(a), 'records')
    out, found = floor(statement)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(statement)[0])).hexdigest())
