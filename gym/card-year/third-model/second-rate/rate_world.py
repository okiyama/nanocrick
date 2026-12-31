"""The world generator of world-design.md with a second rate (its section 24) in Python, with model A in place of the oracle, to
choose and check the values of the named set `offers` before any code is written.

    python3 -B rate_world.py          the set `interest` at this version without offers beside version 8; the offer floor of
                                      `offers`; property W36 on its stream
    python3 -B rate_world.py w36      the offers of `offers` that break W36, and those that break W11
    python3 -B rate_world.py attacks  the mutation kinds 159 to 163 on it

It writes ingress bytes only, no manifest. What versions 1 to 8 bring is taken from ../approval-parts/parts_world.py and
../interest/interest_world.py, in which three places are changed: an account can get an offer, what it pays can follow the offer,
and the model has slots for it."""
import collections
import hashlib
import os
import sys
import rate_a as ra
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_world as iw
from interest_world import D, day, parts_world, put, rate
from rate_a import DAY_NS, OFFER, RV, later, u
from rate_streams import Shared

OFFERS = dict(OFFERS=1, offer=250, deferred=333, zero=500, rate_max=1_000, offer_spread=60, windows=(1, 3), further=(6, 8),
              least=((1, 1), (1, 10_000)), offer_payers=(('own', 4), ('free', 2), ('free_cent', 1), ('clear', 2), ('clear_cent', 1)))
plain = {**iw.bearing, **OFFERS, 'R': RV, 'OFFERS': 0, 'offer': 0}
offers = {**iw.bearing, **OFFERS, **dict(
    R=RV, end=day('2028-10-31'), accounts=32, offer=750, deferred=500, offer_spread=20, windows=(1, 2), further=(6, 7), burst=60,
    least=((1, 1), (4, 4_000)), offer_payers=(('own', 2), ('free', 2), ('free_cent', 1), ('clear', 2), ('clear_cent', 2), ('over', 6)))}


def offer(p, a):
    """The offer of an account -> (day, millisecond, terms), or None."""
    r, top = D(p['seed'], 36, a), rate(p, a)
    hit, kind, zero, v, dy, ms = r.chance(p['offer']), 1 + r.chance(p['deferred']), r.chance(p['zero']), r.next(), r.below(p['offer_spread']), r.below(86_400_000)
    window, further = (lo + r.below(hi - lo + 1) for lo, hi in (p['windows'], p['further']))
    least = p['least'][r.weighted([w for w, _ in p['least']])][1]
    if not hit or top == 0:
        return None
    return dy, ms, least, kind, 0 if kind == 2 or zero else v % min(top, p['rate_max'] + 1), window, further


def paid(p, m, a, own):
    """What an account with a running offer pays for its last statement; `own` is what it would pay without one."""
    r = D(p['seed'], 37, a)
    how = p['offer_payers'][r.weighted([w for _, w in p['offer_payers']])][0]
    o, c = m.offer(a), m.ledger(a).cycles_closed - 1
    if o.state != 1 or how == 'own':
        return own
    st, off = m.statement(a, c), m.offer_statement(a, c).offer_balance
    std, least = max(0, st.new_balance - off), st.minimum_due
    nxt = later(st.closing_day, m.auth(a).cycle_day, 1)
    turned = o.offer_kind == 2 and o.end_day <= later(nxt, m.auth(a).cycle_day, 1)
    if how == 'over':
        return std + off + 30_000
    if how[:4] == 'free':
        x = std + off if turned else std + min(least, off)
        return x - (how == 'free_cent') if std else least
    return max(least, off - (how == 'clear_cent')) if o.end_day == nxt and off else least


def changed():
    src = open(parts_world.__file__, encoding='utf-8').read().split("if __name__ == '__main__':")[0]
    for old, new in (
            ("push(OPENACC(1 + a, limit, cycle[a], ", "push(OPENRATE(1 + a, limit, cycle[a], rate(p, a), "),
            ("        if x <= 0:\n", "        if how == 'full':\n            x = answer(p, a, closing, b, mi)\n        if p['OFFERS']:\n            x = paid(p, m, a, x)\n        if x <= 0:\n"),
            ("HOLD_DAYS=p['hold'])\n    par", "HOLD_DAYS=p['hold'], OFFERS=p['OFFERS'])\n    par"),
            ("HOLD_DAYS=p['hold'])\n    end", "HOLD_DAYS=p['hold'], OFFERS=p['OFFERS'])\n    end"),
            ("    count['busiest account'] = ", "    for a in range(A if p['OFFERS'] else 0):\n        e = offer(p, a)\n        if e and (p['start'] + e[0]) * DAY + e[1] < end:\n"
             "            heap.append(((p['start'] + e[0]) * DAY + e[1], 8, a, e[2:], 0, 0))\n    count['busiest account'] = "),
            ("        elif rank == 5:\n", "        elif rank == 8:\n            r = bytearray(OFFER(1 + e[2], m.O0, *e[3], t * 10**6))\n"
             "            r[0:8] = number().to_bytes(8, 'little')\n            push(seal(r))\n            count['offers'] += 1\n        elif rank == 5:\n")):
        assert src.count(old) == 1, old
        src = src.replace(old, new)
    mod = type(sys)('world_offers')
    mod.__file__ = parts_world.__file__
    mod.__dict__.update(rate=rate, answer=iw.answer, OPENRATE=ra.OPENRATE, OFFER=OFFER, offer=offer, paid=paid)
    src = src.replace("import CHECKPOINT,", "import Model as _unused, CHECKPOINT,")
    exec(compile(src, 'world_offers', 'exec'), mod.__dict__)
    mod.Model = ra.Model
    return mod.generate


generate = changed()


def unfit(p, recs):
    """The offers that break property W36, and those that break W11."""
    opened, had, bad, astray = {}, set(), [], []
    for i, r in enumerate(recs):
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 1:
            opened.setdefault(u(r, 16, 4), u(r, 66, 2))
        if kind == 16:
            a, k, rt = u(r, 64, 4), r[68], u(r, 70, 2)
            slot = 1 + p['accounts'] * (2 + months(p) + p['N']) + a - 1
            fine = (a in opened and a not in had and rt < opened[a] and k in (1, 2) and (k == 1 and rt <= p['rate_max'] or rt == 0)
                    and p['windows'][0] <= r[69] <= p['windows'][1] and p['further'][0] <= r[72] <= p['further'][1]
                    and u(r, 24, 8) in [x for _, x in p['least']])
            had.add(a)
            bad += [] if fine else [i]
            astray += [] if u(r, 16, 4) == slot else [i]
    return bad, astray


def months(p):
    return ra.Model(A=1, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=1, I=1, R=1, RUN_TAG=1).C


def floor(p):
    recs, par, count = generate(p)
    out, found, m = dict(count, records=len(recs), **{'W36 and W11': unfit(p, recs)}), collections.Counter(), ra.Model(**par)
    posted = collections.Counter()
    for r in recs:
        with Shared() as met:
            m.push(r)
        found['15 a credit too small for new debits of both balances in one step'] += sum(met)
        if r[22] == 0xFC:
            d = u(r, 8, 8) // DAY_NS - 1
            for a in range(m.A):
                o = m.offer(a)
                for n in range(m.auth(a).window_next if o.state == 1 else 0):
                    q = m.approval(a, n)
                    if q.posted != posted[a, n]:
                        found['9 posted to the offer after its window'] += bool(q.flags & 16) and d > o.last_day
                        found['10 a purchase in the window below the least amount'] += posted[a, n] == 0 and not q.flags & 16 and q.request_amount < o.least_amount \
                            and o.first_day <= m.START_DAY - 1 + q.request_s // 86_400 <= o.last_day
                        posted[a, n] = q.posted
    for a in range(m.A):
        o = m.offer(a)
        found['offers deferred' if o.offer_kind == 2 else 'offers promotional' if o.offer_kind else 'without an offer'] += 1
        found['14 a promotional rate of 0'] += o.offer_kind == 1 and o.rate == 0
        found['11 a purchase of the offer reversed in part'] += sum(q.flags & 16 > 0 and 0 < q.reversed_amount < q.request_amount for q in (m.approval(a, n) for n in range(m.N)))
        for c in range(m.ledger(a).cycles_closed):
            t, z = m.statement(a, c), m.offer_statement(a, c)
            if not z.status or not c:
                continue
            y, x = m.statement(a, c - 1), m.offer_statement(a, c - 1)
            S, O, own = max(0, y.new_balance - x.offer_balance), x.offer_balance, ra.charges(m, a, c)
            turned = o.offer_kind == 2 and o.end_day <= later(t.closing_day, m.auth(a).cycle_day, 1)
            ended, left = t.closing_day == o.end_day, O + z.offer_purchases + own[1] - z.offer_paid
            both = S > 0 and O > 0
            found['1 more than the minimum paid on two balances'] += both and y.minimum_due < t.payments < S + O and not turned
            found['2 the same in the last two cycles'] += both and y.minimum_due < t.payments < S + O and turned
            free = (S + O if turned else S + min(y.minimum_due, O))
            found['3 the standard part free, the offer open'] += both and not turned and not t.flags & 2 and t.payments < S + O
            found['4 one cent less'] += both and bool(t.flags & 2) and t.payments == free - 1
            found['5 interest at a promotional rate'] += own[1] > 0
            found['6 a deferred offer ended with nothing left'] += ended and o.offer_kind == 2 and left == 0 and o.received and z.accrued_sum > 0
            found['7 a deferred offer ended with one cent left'] += ended and o.offer_kind == 2 and left == 1 and own[2] > 0
            found['8 a late fee on two balances'] += both and t.late_fee > 0
            found['12 a promotional offer ended with something left'] += ended and o.offer_kind == 1 and left > 0
            found['13 accrued interest decides a minimum'] += own[2] > 0 and 2_500 < t.minimum_due < t.new_balance
            found['statements with an offer'] += 1
    return out, found


def attacks(p):
    """The kinds 159 to 163 of world-design.md section 24.5, each eight times, over a stream of eight accounts."""
    p = dict(p, accounts=8)
    recs, par, _ = generate(p)

    def played(recs):
        m, t = ra.Model(**par), []
        for r in recs:
            m.push(r)
            t += [m.table()] if r[22] == 0xFF else []
        return m, t
    m0, t0 = played(recs)
    at = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 16]
    at = (at * 8)[:8]
    BAD = (68, 1, 0), (68, 1, 3), (69, 1, 0), (69, 1, 13), (72, 1, 5), (72, 1, 37), (70, 2, 10_001), (24, 8, 0)
    for kind, edit in ((159, 'offer_out_of_range'), (160, 'offer_byte_nonzero'), (161, 'offer_repeated_other_terms'), (162, 'offer_rate_not_lower'), (163, 'offer_misaddressed')):
        seen = collections.Counter()
        for k, i in enumerate(at):
            r, a = recs[i], u(recs[i], 64, 4) - 1
            after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
            new = put(r, *{159: [BAD[k]], 160: [(73 + 7 * k, 1, 1)], 161: [(68, 1, 3 - r[68]), (70, 2, 0), (72, 1, 6 + (r[72] == 6))],
                           162: [(68, 1, 1), (70, 2, rate(p, a))], 163: [(16, 4, m0.O0 + (a + 1) % m0.A if k % 2 else m0.O0 + m0.A + k)]}[kind])
            m, t = played(recs[:i] + [new] + recs[i + 1:] if kind != 161 else recs[:after] + [new] + recs[after:])
            seen['targets'] += 1
            seen['every table as the base'] += t == t0
            seen['offers dead-lettered'] += any(u(d, 20, 2) == 16 for d in m.dlq)
            seen[f'state {m.offer(a).state}'] += 1
            w36, w11 = unfit(p, recs[:i] + [new] if kind != 161 else recs[:after] + [new])
            seen['W36 broken'] += bool(w36)
            seen['W11 broken'] += bool(w11)
        print('kind', kind, edit, dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(offers))
    if sys.argv[1:] == ['w36']:
        recs = generate(offers)[0]
        sys.exit(print(unfit(offers, recs), sum(r[22] == 1 and u(r, 20, 2) == 16 for r in recs), 'offers'))
    a, b = generate(plain)[0], iw.generate(iw.bearing)[0]
    print('interest at this version without offers as at version 8:', a == b, len(a), 'records')
    out, found = floor(offers)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(offers)[0])).hexdigest())
