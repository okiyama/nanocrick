"""The world generator of world-design.md at rules version 14 (its section 22) in Python, with model A in place of the oracle, to
choose and check the values of the named set `credits` before any code is written.

    python3 credit_world.py          version 14 without requests and duplicates beside version 9 (the set `refunds`); the credit
                                     floor of `credits`; the properties W27 to W34 on its stream; the invariants at every barrier
    python3 credit_world.py attacks  the mutation kinds 136 to 148 on it with 12 accounts, then with 2 and the invariants
    python3 credit_world.py try name=value ...  the floor with other values

What versions 1 to 9 bring is the text of ../refunds/refunds_world.py with requests, duplicates and take-backs put in."""
import collections
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
import refunds_world as nine
import credit_a
import credit_check as check
from credit_a import PAYOUT_REQUEST, TAKE_BACK, seal, u

DAY = 86_400_000


def fourteen():
    """The text of version 9's generator, with its places for refunds, statements and records changed."""
    kept = []
    nine.compile = lambda src, *a: kept.append(src) or compile('', *a)
    try:
        nine.seven()
    except AttributeError:                                  # the empty module has no model to set
        pass
    finally:
        del nine.compile
    src = kept[0]
    for old, new, n in (
            ("F=p['F'])", "F=p['F'], PAYOUT_DAYS=p['payout_days'], PAYOUT_CYCLES=p['payout_cycles'])", 2),
            ("                heapq.heappush(heap, (q, 8, a, app, y, named, tuple(kw.values())))\n",
             "                heapq.heappush(heap, (q, 8, a, app, y, named, tuple(kw.values()), 0, k, j, i))\n", 1),
            ("        for q, y, named in (refunds(p, a, k, j, sum(y for _, y in cleared), max(cleared)[0], D) if cleared else ()):\n",
             "        for i, (q, y, named) in enumerate(refunds(p, a, k, j, sum(y for _, y in cleared), max(cleared)[0], D) if cleared else ()):\n", 1),
            ("            _, _, a, app, y, named, (issuer, mer, code) = e\n", "            _, _, a, app, y, named, (issuer, mer, code), again, k, j, i = e\n", 1),
            ("            count['refunds'] += 1\n", "            count['refunds'] += 1\n            twice(e, m.Q0 + a * m.F + back[a] - 1)\n"
             "        elif rank == 9:\n            push(PAYOUT_REQUEST(m.Y0 + e[2] * m.Y, 1 + e[2], t * 10**6, seq=number()))\n            count['requests for a payout'] += 1\n"
             "        elif rank == 10:\n            push(TAKE_BACK(e[3], 1 + e[2], e[4], t * 10**6, 2, seq=number()))\n            count['take-backs'] += 1\n", 1),
            ("        b, mi, due, (how, stop) = st.new_balance", "        ask(a, closing, st.new_balance)\n        b, mi, due, (how, stop) = st.new_balance", 1),
            ("    def bill(a, closing):\n", """    def twice(e, slot):
        t, _, a, _, y, _, _, again, k, j, i = e
        r = D(s, 18, a, k, j, i)
        hit = r.chance(p['refund_duplicate'])
        if again:                                           # the copy: is it taken back?
            if r.chance(p['refund_take_back']):
                night = (t // DAY + 1) * DAY
                q = night + r.below(DAY) if r.chance(500) else t + r.below(night - t)
                if q < end:
                    heapq.heappush(heap, (q, 10, a, slot, y))
                else:
                    count['take-backs beyond the range'] += 1
        elif hit:
            count['duplicates'] += 1
            heapq.heappush(heap, e[:7] + (1, k, j, i))

    def ask(a, closing, balance):
        r = D(s, 17, a, closing)
        if balance < 0 and r.chance(p['payout_request']):
            q = (closing + 1 + r.below(p['payout_request_days'])) * DAY + r.below(DAY)
            if q < end:
                heapq.heappush(heap, (q, 9, a))
            else:
                count['requests beyond the range'] += 1

    def bill(a, closing):
""", 1)):
        assert src.count(old) == n, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('world14')
    mod.__file__ = os.path.join(HERE, '..', 'approval-parts', 'parts_world.py')
    exec(compile(src, 'world14', 'exec'), mod.__dict__)
    mod.Model, mod.REFUND, mod.refunds = credit_a.Model, credit_a.REFUND, nine.refunds
    mod.PAYOUT_REQUEST, mod.TAKE_BACK = PAYOUT_REQUEST, TAKE_BACK
    return mod


D, attempts = nine.D, nine.attempts
world14 = fourteen()
CREDIT = dict(payout_days=5, payout_cycles=6, payout_request=200, payout_request_days=10, refund_duplicate=5, refund_take_back=800)
NONE = dict(CREDIT, payout_request=0, refund_duplicate=0, payout_cycles=0)
credit_set = {**nine.refund_set, **CREDIT, **dict(
    seed=2, R=14, F=192, end=nine.refund_set['start'] + 160, payers=(('full', 5), ('minimum', 1), ('short', 1), ('late', 1), ('stop', 1)),
    payout_cycles=2, payout_request=1_000, payout_request_days=28, refund_duplicate=300)}


def most(p):
    """The pre-pass: for the account with most of them, the refunds and their duplicates if every attempt were approved."""
    n = [0] * p['accounts']
    for a in range(p['accounts']):
        for _, _, k, j, _ in attempts(p, a):
            r = D(p['seed'], 21, a, k, j)
            for i in range((1 + r.chance(p['refund_halves'])) if r.chance(p['refund']) else 0):
                n[a] += 1 + D(p['seed'], 34, a, k, j, i).chance(p['refund_duplicate'])
    return max(n)


def generate(p):
    assert most(p) <= p['F'], ('refunds_per_account', most(p))
    return world14.generate(p)


def wrong(recs, par):
    """Violations of W27 in the form of version 14, W33 and W34."""
    m, bad, first, opened, backs = credit_a.Model(**par), [], {}, set(), set()
    kept = []
    day = {}
    for i, r in enumerate(recs):
        cat, h = u(r, 20, 2) if r[22] == 1 else 0, u(r, 16, 4)
        if cat == 1:
            opened.add(h)
        if cat == 11:
            key = r[64:128], u(r, 24, 8), u(r, 8, 8)
            day[h] = u(r, 24, 8), i, u(r, 8, 8) // (DAY * 10**6), key in first
            if key in first:                                # a copy: the same amount, payload and time
                continue
            first[key] = h
        kept.append(r)
        if cat == 14 and (u(r, 24, 8) != 1 or u(r, 64, 4) not in opened or h != m.Y0 + (u(r, 64, 4) - 1) * m.Y):
            bad.append((i, 'W33'))
        if cat == 15:
            x, j, d, _ = day.get(h, (0, 0, 0, 0))
            if x != u(r, 24, 8) or h in backs or not 1 <= r[68] <= 3 or not 0 <= u(r, 8, 8) // (DAY * 10**6) - d <= 1:
                bad.append((i, 'W34'))
            backs.add(h)
    nine_par = {k: v for k, v in par.items() if k not in ('PAYOUT_DAYS', 'PAYOUT_CYCLES')}
    bad += [e for e in nine.wrong([r for r in kept if not (r[22] == 1 and u(r, 20, 2) in (14, 15))], {**nine_par, 'R': 9}) if e[1] == 'W27']
    return bad


def floor(p):
    recs, par, count = generate(p)
    m, f = credit_a.Model(**par), collections.Counter()
    asked = {}
    for r in recs:
        tick = r[22] == 0xFC
        if tick:
            was = [(m.payout(a, 0).state, m.payout(a, 0).ended, m.payout(a, 0).received_day, m.ledger(a).cycles_closed) for a in range(m.A)]
        m.push(r)
        for a in range(m.A) if tick else ():
            q, b = m.payout(a, 0), m.ledger(a).posted_balance
            if q.state and not was[a][0]:
                asked[a] = max(0, -b), m.ledger(a).cycles_closed
            if q.ended > was[a][1]:
                paid = [y for y in (m.payout(a, i) for i in range(1, 1 + m.asked)) if y.state and y.day == u(r, 8, 8) // (DAY * 10**6) - 1]
                x = paid[0].amount if paid else 0
                f['a request that ends with nothing to pay'] += not x
                f['paid less than the credit of the day of the request'] += 0 < x < asked[a][0]
                f['paid more than the credit of the day of the request'] += x > asked[a][0] > 0
                f['a request that waits across a cut'] += m.ledger(a).cycles_closed > asked[a][1]
        if r[22] == 0xFF:
            f['barriers with a request that waits longer than a day'] += any(
                m.payout(a, 0).state and u(r, 8, 8) // (DAY * 10**6) - m.payout(a, 0).received_day > 2 for a in range(m.A))
    for a in range(m.A):
        for y in range(1, m.Y):
            q = m.payout(a, y)
            f['aged payouts' if y > m.asked else 'asked payouts'] += q.state
            f['HELD_BACK'] += q.marks
        for r in m.refunds(a):
            f['taken back'] += r.state == 2
            f['taken back on the next day'] += r.state == 2 and r.taken_back_day > r.credited_day
            f['taken back on the statement after'] += r.state == 2 and r.taken_back_cycle > r.credited_cycle
            f['refused after a payout'] += r.marks & 24 == 24 and r.state == 1
            f['refused, no payout'] += r.marks & 24 == 8
            f['PAID_SINCE'] += r.marks >> 4
        run = 0
        for c in range(m.ledger(a).cycles_closed):
            run = run + 1 if m.statement(a, c).new_balance < 0 else 0
            f['statements in credit in a row, two or more'] += run >= 2
    return dict(count, records=len(recs)), f, wrong(recs, par), (recs, par)


KINDS = {136: 'payout_request_repeated', 137: 'payout_request_many', 138: 'payout_request_late', 139: 'payout_request_malformed',
         140: 'payout_request_waits_at_barrier', 141: 'take_back_repeated', 142: 'take_back_wrong_amount', 143: 'take_back_late',
         144: 'take_back_before_refund', 145: 'take_back_unknown_reason', 146: 'take_back_after_payout', 147: 'take_back_malformed',
         148: 'take_back_waits_at_barrier'}


def mutated(recs, par, kind, i, v=0):
    """Mutation kind 136 to 148 on the record at i, v in place of a draw -> records, or None when the record is no target."""
    put, recs, r = nine.put, list(recs), recs[i]
    m = credit_a.Model(**par)
    tick = lambda j: next((k for k in range(j, len(recs)) if recs[k][22] == 0xFC), None)
    after = tick(i) + 1
    if u(r, 20, 2) != (14 if kind < 141 else 15):
        return None
    if kind in (136, 141): recs.insert(after, r)
    if kind == 137: recs[after:after] = [r] * 20
    if kind == 138: recs.insert(tick(after) + 1 if tick(after) else after, recs.pop(i))
    if kind == 139: recs[i] = put(r, [(75, 1, 1), (24, 8, 2), (16, 4, u(r, 16, 4) + 1)][v % 3])
    if kind == 142: recs[i] = put(r, (24, 8, u(r, 24, 8) + 1))
    if kind == 143:
        j, left = i, 3                                      # behind the CHECKPOINT at the third midnight from here
        while left:
            j = tick(j + 1)
            if j is None:
                return None
            left -= u(recs[j], 8, 8) % (DAY * 10**6) == 0
        assert recs[j + 1][22] == 0xFF
        recs.insert(j + 2, r)
        recs.pop(i)
    if kind == 144:
        j = next(k for k, s in enumerate(recs) if s[22] == 1 and s[20] == 11 and u(s, 16, 4) == u(r, 16, 4))
        k = max((k for k in range(j) if recs[k][22] == 0xFC), default=None)
        if k is None:
            return None
        recs.insert(k, recs.pop(i))
    if kind == 145: recs[i] = put(r, (68, 1, 4))
    if kind == 146:                                          # taken back on the day after the credit; a request so early that it is paid between
        a, d = u(r, 64, 4) - 1, u(r, 8, 8) // (DAY * 10**6) - 1
        day = next(u(s, 8, 8) for s in recs if s[22] == 1 and s[20] == 11 and u(s, 16, 4) == u(r, 16, 4)) // (DAY * 10**6)
        j = next((k for k, s in enumerate(recs) if s[22] == 0xFF and u(s, 8, 8) == (d - m.WAIT) * DAY * 10**6), None)
        if day != d or j is None:
            return None
        recs.insert(j + 1, PAYOUT_REQUEST(m.Y0 + a * m.Y, 1 + a, (d - m.WAIT) * DAY * 10**6))
    if kind == 147: recs[i] = put(r, [(127, 1, 1), (24, 8, 0), (64, 4, 1 + u(r, 64, 4) % par['A'])][v % 3])
    if kind in (140, 148):
        j = next((j for j in range(i, len(recs) - 1) if recs[j][22] == 0xFC and recs[j + 1][22] == 0xFF), None)
        if j is None or j + 3 >= len(recs):
            return None
        recs.insert(j, recs.pop(i))
    return recs


def attacks(p=credit_set, tries=3, judge=False):
    recs, par, _ = generate(p)

    def played(recs):
        m, waits = credit_a.Model(**par), 0
        for r in recs:
            m.push(r)
            waits += r[22] == 0xFF and any(m.payout(a, 0).legs > m.payout(a, 0).state for a in range(m.A)) + any(
                s.legs & 2 and s.state != 2 for a in range(m.A) for s in m.refunds(a))
        return m, waits
    m0, _ = played(recs)
    for kind, name in KINDS.items():
        seen, n = collections.Counter(), 0
        for i in [i for i, r in enumerate(recs) if r[22] == 1 and r[20] == (14 if kind < 141 else 15)]:
            out = mutated(recs, par, kind, i, n)
            if out is None:
                continue
            m, waits = played(out)
            a = u(recs[i], 64, 4) - 1
            seen['slots as the base'] += all(m.slot(h).b == m0.slot(h).b for h in range(1, m.slot_count))
            seen['dead letters'] += len(m.dlq)
            seen['barriers with something not judged'] += waits
            seen['breaks ' + (' '.join(sorted({v for _, v in wrong(out, par)})) or 'none of W27 to W34')] += 1
            for x, k in ((m, 1), (m0, -1)):
                seen['payouts more'] += k * sum(x.payout(a, y).state for y in range(1, x.Y))
                seen['requests ended more'] += k * x.payout(a, 0).ended
                seen['taken back more'] += k * sum(r.state == 2 for r in x.refunds(a))
                seen['refused more'] += k * sum(r.marks >> 3 & 1 for r in x.refunds(a))
            if judge:
                seen['invariants ' + (' '.join(check.judged(par, out)) or 'all hold')] += 1
            n += 1
            if n == tries:
                break
        print('kind', kind, name, n, 'targets', {k: v for k, v in seen.items() if v}, flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        attacks({**credit_set, 'accounts': 12})
        print('of two accounts, with the invariants at every barrier:')
        sys.exit(attacks({**credit_set, 'accounts': 2}, 1, True))
    if sys.argv[1:2] == ['try']:
        credit_set.update({k: eval(v) for k, v in (x.split('=') for x in sys.argv[2:])})
    else:
        a = generate({**nine.refund_set, **NONE, 'R': 14})[0]
        b = nine.generate(nine.refund_set)[0]
        print('refunds at version 14 without requests and duplicates as at version 9:', a == b, len(a), 'records')
    count, found, bad, (recs, par) = floor(credit_set)
    print(*(f'{k}: {v}' for k, v in count.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('W27 to W34 broken:', bad[:5], ' the pre-pass counts', most(credit_set), ' slots', credit_a.Model(**par).slot_count)
    if sys.argv[1:2] != ['try']:
        print('sha256', hashlib.sha256(b''.join(recs)).hexdigest())
        print('invariants violated:', check.judged(par, recs) or 'none', ' models differ at', check.life.differ(check.new_a(par), check.new_b(par), recs))
