"""The world generator of world-design.md for payments completed (its section 23) in Python, with model A in place of the oracle, to
choose and check the values of the named set `returns` before any code is written.

    python3 -B pay_world.py           no payment comes back: every payment of the set `interest` at this version and at version 8;
                                      the floor of `returns`; property W35 on its stream
    python3 -B pay_world.py attacks   the mutation kinds 149 to 158 on it, and the kinds of the versions before that move payments

It writes ingress bytes only, no manifest. What versions 1 to 8 bring is taken from ../approval-parts/parts_world.py and
../interest/interest_world.py; here an opening has a rate, a payment has a place, and a payment can come back and be paid again."""
import collections
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
for _d in ('interest', 'approval-parts'):
    sys.path.insert(0, os.path.join(HERE, '..', _d))
import interest_world as eight
import parts_world
import pay_a as pa
from limit_world import DAY, Draw as D, day
from parts_a import seal, u

AGAIN_MAX = 8
DEFAULTS = dict(back=10, back_days=5, again=500, again_days=3)
quiet = {**eight.bearing, **DEFAULTS, 'R': pa.R_PAYMENTS, 'back': 0}
returns = {**eight.bearing, **DEFAULTS, 'R': pa.R_PAYMENTS, 'back': 400, 'back_days': 62, 'again': 700, 'again_days': 5,
           'limit_bands': ((1, 100_000, 300_000),), 'over_max': 400_000}
EIGHT = {**returns, 'accounts': 8}


def after_payment(p, a, n, t):
    """(time of the return or None, time of the new payment or None) for payment n of account a, stamped t; always all six draws."""
    r = D(p['seed'], 35, a, n)
    back, dy, ms, again, wait, late = (r.chance(p['back']), 1 + r.below(p['back_days']), r.below(DAY),
                                       r.chance(p['again']), 1 + r.below(p['again_days']), r.below(DAY))
    q = (t // DAY + dy) * DAY + ms
    return (q if back else None), ((q // DAY + wait) * DAY + late if back and again else None)


def changed():
    src = open(parts_world.__file__, encoding='utf-8').read().split("if __name__ == '__main__':")[0]
    for old, new in (
            ("push(OPENACC(1 + a, limit, cycle[a], ", "push(OPENRATE(1 + a, limit, cycle[a], rate(p, a), "),
            ("        if x <= 0:\n", "        if how == 'full':\n            x = answer(p, a, closing, b, mi)\n        if x <= 0:\n"),
            ("            r = bytearray(PAY(1 + a, A, pays[a], x, t * 10**6))\n",
             "            r = bytearray(PAYMENT(m, 1 + a, pays[a], x, t * 10**6))\n"
             "            q, again = after_payment(p, a, pays[a], t)\n"
             "            if q is not None and q < end:\n                heapq.heappush(heap, (q, 8, a, pays[a], 0, (x, t)))\n"
             "                if again is not None and extra[a] < AGAIN_MAX:\n                    extra[a] += 1\n"
             "                    if again < end:\n                        heapq.heappush(heap, (again, 5, a, e[3], 2 + extra[a], x))\n"
             "                    else:\n                        count['payments beyond the range'] += 1\n"
             "            elif q is not None:\n                count['returns beyond the range'] += 1\n"),
            ("        else:\n            push(LIMIT(", "        elif rank == 8:\n            _, _, a, n, _, (x, paid) = e\n"
             "            r = bytearray(RETURN(m, 1 + a, n, x, paid * 10**6, t * 10**6))\n            r[0:8] = number().to_bytes(8, 'little')\n"
             "            push(seal(r))\n            count['returns'] += 1\n        else:\n            push(LIMIT("),
            ("    cat = [", "    extra = [0] * A\n    cat = [")):
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    mod = type(sys)('world_returns')
    mod.__file__ = parts_world.__file__
    mod.__dict__.update(rate=eight.rate, answer=eight.answer, OPENRATE=pa.OPENRATE, PAYMENT=pa.PAYMENT, RETURN=pa.RETURN,
                        after_payment=after_payment, AGAIN_MAX=AGAIN_MAX, HereModel=pa.Model)
    exec(compile(src.replace("import limit_world as w\n", "import limit_world as w\nModel = HereModel\n")
                 .replace("    m = Model(A=A, START_DAY=p['start']", "    Model = HereModel\n    m = Model(A=A, START_DAY=p['start']"), 'world_returns', 'exec'), mod.__dict__)
    return mod.generate


generate = changed()


def unpaired(recs, par):
    """Returns that name no earlier payment of their account by number, amount and time, or one that has come back: property W35."""
    paid, gone, bad = {}, set(), []
    for i, r in enumerate(recs):
        k = u(r, 20, 2) if r[22] == 1 else 0
        if k == 5:
            paid.setdefault((u(r, 64, 4), u(r, 68, 2)), (u(r, 24, 8), u(r, 8, 8), u(r, 16, 4)))
        elif k == 20:
            key = u(r, 64, 4), u(r, 68, 2)
            if paid.get(key) != (u(r, 24, 8), u(r, 72, 8), u(r, 16, 4)) or key in gone:
                bad.append(i)
            gone.add(key)
    return bad


def places(m, a):
    return [(n, m.place(a, n)) for n in range(m.PLACES + 1)]


def floor(p):
    recs, par, count = generate(p)
    out, found = dict(count, records=len(recs), W35=len(unpaired(recs, par))), collections.Counter()
    m, again = pa.Model(**par), set()
    came = {}
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 20:
            came[u(r, 64, 4) - 1, u(r, 24, 8)] = 1
        if kind == 5 and (u(r, 64, 4) - 1, u(r, 24, 8)) in came:
            again.add((u(r, 64, 4) - 1, u(r, 68, 2)))
        if kind == 2:
            a = u(r, 64, 4) - 1
            au, led, x = m.auth(a), m.ledger(a), u(r, 24, 8)
            was, room = len(m.egress), au.open_to_buy
            whole = au.credit_limit - led.posted_balance - led.confirmed_holds
            m.push(r)
            found['9 a purchase refused that the held money would have paid'] += len(m.egress) == was and room < whole and room < x <= whole
        else:
            m.push(r)
    for a in range(m.A):
        bills = [m.statement(a, c) for c in range(m.ledger(a).cycles_closed)]
        for n, y in places(m, a):
            out['refused'] = out.get('refused', 0) + y.refused_count + y.returns_refused
            if not y.legs:
                continue
            found['8 a return after the 60th day'] += y.marks & 1
            if y.state != 2:
                continue
            c = y.credited_cycle
            due = bills[c - 1].due_day if c else None
            closes = y.returned_cycle - c
            found['1 back by the due day'] += closes == 0 and due is not None and y.returned_day <= due and y.credited_day <= due
            found['2 back after it, the minimum missed for it'] += bool(y.marks & 2)
            found['3 a late fee through a return'] += y.fee_charged > 0
            found['4 interest added after one close'] += closes == 1 and y.interest_added > 0
            found['5 interest added after two closes'] += closes == 2 and y.interest_added > 0
            found['6 a new payment that comes back too'] += (a, n) in again
            found['7 a payment with held money comes back'] += y.held > 0
            found['10 back in the calendar year after its credit'] += y.credited_day < day('2029-01-01') <= y.returned_day
            found['11 back without cost: no interest, no fee'] += closes >= 1 and y.interest_added == 0 and y.fee_charged == 0
            found['returned'] += 1
    return out, found


def put(r, *edits):
    r = bytearray(r)
    for off, n, v in edits:
        r[off:off + n] = (v % 2**(8 * n)).to_bytes(n, 'little')
    return seal(r)


def attacks(p, only=()):
    """The kinds 149 to 158 of world-design.md section 23.5, and 24 to 34 as they work here, each over four targets, in the set `returns` with eight accounts.
    only: the kinds to run."""
    recs, par, _ = generate(p)
    g = pa.Model(**par)
    place = lambda a, n: g.Y0 + a * (g.PLACES + 1) + min(n, g.PLACES)

    def played(rs):
        m = pa.Model(**par)
        for r in rs:
            m.push(r)
        ps = [y for a in range(m.A) for _, y in places(m, a)]
        return m, sum(y.refused_count for y in ps), sum(y.returns_refused for y in ps), sum(y.state == 2 for y in ps), sum(y.legs == 2 for y in ps)
    m0, *base = played(recs)
    kind = lambda r: u(r, 20, 2) if r[22] == 1 else 0
    backs, pays = [i for i, r in enumerate(recs) if kind(r) == 20], [i for i, r in enumerate(recs) if kind(r) == 5]
    tick_after = lambda i, t=0: next((j for j in range(i + 1, len(recs)) if recs[j][22] == 0xFC and u(recs[j], 8, 8) >= t), None)
    at = {(u(recs[i], 64, 4), u(recs[i], 68, 2)): i for i in pays}

    def edit(k, i):
        r, rest = recs[i], recs[:i] + recs[i + 1:]
        a, n = u(r, 64, 4) - 1, u(r, 68, 2)
        same = lambda *e: recs[:i] + [put(r, *e)] + recs[i + 1:]
        if k == 'return_other_amount':
            return same((24, 8, u(r, 24, 8) + 1))
        if k == 'return_other_time':
            return same((72, 8, u(r, 72, 8) + 1))
        if k == 'return_repeated':
            j = tick_after(i)
            return recs[:j + 1] + [r] + recs[j + 1:]
        if k == 'return_after_60_days':
            j = tick_after(i, (u(r, 72, 8) // (DAY * 10**6) + 62) * DAY * 10**6)
            return recs[:i] + recs[i + 1:j + 1] + [r] + recs[j + 1:] if j else None
        if k == 'return_before_payment':
            j = at[a + 1, n]
            return recs[:j] + [r] + recs[j:i] + recs[i + 1:]
        if k == 'return_of_no_payment':
            return same((68, 2, g.PLACES - 1), (16, 4, place(a, g.PLACES - 1)))
        if k == 'return_misaddressed':
            return same((16, 4, 1 + g.A + a if i % 2 else place((a + 1) % g.A, n)))
        if k == 'return_byte_nonzero':
            v = i % 50
            return same((70 + v if v < 2 else 78 + v, 1, 1))
        if k == 'return_out_of_range':
            return same((24, 8, (0, -1, 100_000_000)[i % 3]))
        if k == 'payment_number_reused':
            return same((68, 2, n - 1), (16, 4, place(a, n - 1))) if n else None
        if k == 'payment_number_unusable':
            return same((68, 2, 65_535), (16, 4, place(a, 65_535)))
        if k == 'payment_number_ahead':
            return same((68, 2, n + 16), (16, 4, place(a, n + 16)))
        if k == 'payment_flood':
            return recs[:i + 1] + [put(r, (24, 8, 99_999_999), (68, 2, n + v), (16, 4, place(a, n + v))) for v in range(1, 44)] + recs[i + 1:]
    for k in ('return_other_amount', 'return_other_time', 'return_repeated', 'return_after_60_days', 'return_before_payment', 'return_of_no_payment',
              'return_misaddressed', 'return_byte_nonzero', 'return_out_of_range', 'payment_number_reused',
              'payment_number_unusable', 'payment_number_ahead', 'payment_flood'):
        if only and k not in only:
            continue
        seen, from_ = collections.Counter(), backs if k.startswith('return') else pays
        for i in from_[len(from_) // 3::max(1, len(from_) // 12)][:4]:
            new = edit(k, i)
            if new is None:
                continue
            m, *now = played(new)
            late = sum(y.marks & 1 for a in range(m.A) for _, y in places(m, a)) - sum(y.marks & 1 for a in range(m0.A) for _, y in places(m0, a))
            seen['targets'] += 1
            seen['every table as at the base'] += m.table() == m0.table()
            seen['dead letters'] += len(m.dlq) - len(m0.dlq)
            for name, x, y in zip(('payments refused', 'returns refused', 'taken back', 'returns that wait'), now, base):
                seen[name] += x - y
            seen['marked too late'] += late
            seen['W35 broken'] += bool(unpaired(new, par))
        print(k, dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:2] == ['attacks']:
        sys.exit(attacks(EIGHT, sys.argv[2:]))
    a, b = generate(quiet)[0], eight.generate(eight.bearing)[0]
    cut = lambda r: bytes(r[:16]) + bytes(r[20:40]) + bytes(r[44:]) if r[22] == 1 and u(r, 20, 2) == 5 else bytes(r)
    print('without returns the records of version 8 but for the slots of the payments:', list(map(cut, a)) == list(map(cut, b)), len(a), 'records')
    out, found = floor(returns)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(returns)[0])).hexdigest())
