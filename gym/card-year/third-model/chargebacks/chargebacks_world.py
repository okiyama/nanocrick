"""The world generator of world-design.md at rules version 23 (its section 18) in Python, with model A in place of the oracle, to
choose and check the values of the named set `chargebacks` before any code is written.

    python3 -B chargebacks_world.py          version 23 without grounds and orders beside version 11 (the set `disputes`); the chargebacks
                                             floor of `chargebacks`; that its stream is well formed (CHARGEBACK-089, -090)
    python3 -B chargebacks_world.py attacks  the mutation kinds 83 to 94 on it

It writes ingress bytes only, no manifest. What versions 1 to 11 bring is taken from ../disputes/disputes_world.py, in which some
purchases are claimed outside their approval, claims leave out what has come back already, and orders and answers are records of
their own."""
import collections
import hashlib
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'disputes'))
import disputes_world as dw
import chargebacks_a as ca
from chargebacks_a import u
from disputes_world import D, DAY, put

CHARGEBACKS = dict(ground=4, tip=1, charge=800, answer=400, partly=250)
OWN = dict(SEND_DAYS=60, ANSWER_DAYS=30, TIP_PERCENT=30)
quiet = {**dw.disputed, **CHARGEBACKS, **OWN, 'R': 23, 'H': 48, 'ground': 0, 'tip': 0, 'charge': 0}
contested = {**dw.disputed, **CHARGEBACKS, **OWN, 'R': 23, 'D': 60, 'H': 64, 'claimed': 100,
             'limit_bands': ((1, 150_000, 400_000),), 'ground': 150, 'tip': 40, 'answer': 500, 'partly': 300}


def irregular(g, ground, way, x, t, T, hold):
    """What the merchant of an approved purchase of x cents sends outside its approval -> (what, [(time, rank, amount, part, more)])."""
    if not ground:
        return 'with a tip', [(T, 4, x + x * (1 + g.below(30)) // 100, 0, 0)]
    if way == 0 or x == 1:
        return 'above the approval', [(T, 4, x + (x * (31 + g.below(30)) + 99) // 100, 0, 0)]
    if way == 1:
        return 'after the term', [(t + (hold + 2 + g.below(10)) * DAY, 4, x, 0, 0)]
    y = 1 + g.below(x - 1)
    return 'after the final part', [(T, 4, y, 0, 0), (T + (1 + g.below(5)) * DAY, 4, x - y, 1, 0)]


def room(m, a, app, reason, dispute=0):
    """The largest order that is applied now."""
    p = ca.Purchase(m, a, app)
    left = p.s.posted - sum(y.amount for y in p.xs)
    if reason == ca.FOR_DISPUTE:
        c = m.slot(dispute).credited - sum(y.amount for y in p.xs if y.reason == reason and y.dispute_slot == dispute)
        return min(left, c, p.standing - p.held)
    return min(left, m.contestable(p.s) - sum(y.amount for y in p.xs if y.reason == reason))


def desk(m, p, s, t, end, heap, push, seen):
    """After a step: new causes get an order, new exchanges an answer, or neither."""
    for a in range(m.A):
        for k, d in enumerate(m.disputes(a)):
            h = m.Q0 + a * m.D + k
            if d.credited and d.reason != ca.NOT_CREDITED and ('d', h) not in seen:
                seen.add(('d', h))
                r = D(s, 23, a, 1, k)
                if r.chance(p['charge']):
                    push(heap, (t + r.below(71) * DAY + r.below(DAY), 10, a, 1, d.approval_slot, h))
        for n in range(m.N):
            h = m.P0 + a * m.N + n
            if h in m.slots and m.slots[h].posted and (h, m.slots[h].posted) not in seen and m.contestable(m.slots[h]):
                seen.add((h, m.slots[h].posted))
                r = D(s, 23, a, 2, n, m.slots[h].parts.bit_count())
                if r.chance(p['charge']):
                    push(heap, (t + r.below(71) * DAY + r.below(DAY), 10, a, 2, h, 0))
        for k in range(m.H):
            h = m.X0 + a * m.H + k
            x = m.slots.get(h)
            if x is None or x.state != ca.OPEN_EXCHANGE or ('x', h) in seen:
                continue
            seen.add(('x', h))
            r = D(s, 24, a, k)
            if not r.chance(p['answer']):
                continue
            part, days, edge = r.chance(p['partly']) and x.amount > 1, r.below(36), r.chance(p['edge'])
            last = (m.START_DAY + x.answer_by + 1) * DAY
            push(heap, (last - r.below(2) if edge else t + days * DAY + r.below(DAY), 11, a, h, x.approval_slot, 1 + r.below(x.amount - 1) if part else x.amount))


def changed():
    kept = []
    dw.compile = lambda src, *rest: kept.append(src) or compile(src, *rest)    # the text of the generator of version 11
    dw.changed()
    del dw.compile
    src = kept[0]
    for old, new in (
            ("from disputes_a import Model as Eleven\n", "from chargebacks_a import Model as Eleven\n"),
            ("    asked = [0] * A\n", "    asked, sent, seen = [0] * A, [0] * A, set()\n"),
            ("m = Eleven(D=p['D'], ", "m = Eleven(D=p['D'], **own(p), "),
            ("    par = dict(D=p['D'], ", "    par = dict(D=p['D'], **own(p), "),
            ("        if len(m.egress) == was:\n            return\n",
             "        g = D(s, 22, a, k, j)\n        ground, way = g.chance(p['ground']), g.below(3)\n"
             "        if len(m.egress) == was:\n            T = t + (1 + g.below(5)) * DAY\n            if ground and T < end:\n"
             "                count['claimed after a decline'] += 1\n"
             "                heapq.heappush(heap, (T, 4, app, 0, a, x, 0, tuple(kw.values())))\n            return\n"),
            ("        what, todo = messages(p, a, k, j, x, t, T)\n",
             "        what, todo = messages(p, a, k, j, x, t, T)\n        if ground or g.chance(p['tip']):\n"
             "            what, todo = irregular(g, ground, way, x, t, T, p['hold'])\n"),
            ("            k = asked[a]\n", "            if why != 4 and left(m, a, app) < x:\n                count['claims with too little left'] += 1\n                return\n"
             "            k = asked[a]\n"),
            ("        elif rank == 9:\n",
             "        elif rank == 10:\n            _, _, a, why, app, dis = e\n            if waits(m, a, app):\n"
             "                heapq.heappush(heap, (t + DAY, *e[1:]))\n                return\n            x = min(room(m, a, app, why, dis), 99_999_999)\n"
             "            if x < 1:\n                return\n            assert sent[a] < p['H'], 'chargebacks_per_account'\n"
             "            push(ORDER(1 + a, m.X0 + a * m.H + sent[a], app, x, t * 10**6, why, dis, seq=number()))\n            sent[a] += 1\n            count['orders'] += 1\n"
             "        elif rank == 11:\n            _, _, a, h, app, x = e\n            push(REPLY(1 + a, h, app, x, t * 10**6, seq=number()))\n"
             "            count['answers'] += 1\n        elif rank == 9:\n"),
            ("        push(TICK(t * 10**6, k))\n",
             "        push(TICK(t * 10**6, k))\n        desk(m, p, s, t, end, heap, lambda q, e: e[0] < end and heapq.heappush(q, e), seen)\n")):
        assert src.count(old) == 1, (src.count(old), old)
        src = src.replace(old, new)
    mod = type(sys)('world23')
    mod.__file__ = dw.parts_world.__file__
    mod.__dict__.update(rate=dw.iw.rate, answer=dw.iw.answer, OPENRATE=ca.OPENRATE, CLAIMED=ca.CLAIMED, FOUND=ca.FOUND, da=ca, open_amounts=dw.open_amounts,
                        ORDER=ca.ORDER, REPLY=ca.REPLY, irregular=irregular, room=room, desk=desk, left=left, waits=waits,
                        own=lambda p: {k: p[k] for k in ('H', *OWN)})
    exec(compile(src, 'world23', 'exec'), mod.__dict__)
    return mod.generate


def left(m, a, app):
    p = ca.Purchase(m, a, app)
    return p.left - p.in_dispute


def waits(m, a, app):
    return any(x.legs & 1 and not x.state and x.approval_slot == app for x in m.exchanges(a))


generate = changed()


def held(recs, par):
    """What a well-formed stream may not have of this version: W3, W4, W26, W27; and the model after the last record."""
    m, bad, orders, replies = ca.Model(**par), [], set(), set()
    for i, r in enumerate(recs):
        kind, h = u(r, 20, 2) if r[22] == 1 else 0, u(r, 16, 4)
        ready = None
        if kind == 18 and h not in orders and m.X0 <= h < m.slot_count and m.P0 <= u(r, 68, 4) < m.Q0:
            dis = u(r, 72, 4)
            ready = room(m, u(r, 64, 4) - 1, u(r, 68, 4), r[76], dis) >= u(r, 24, 8) if r[76] == 2 or m.Q0 <= dis < m.X0 else False
            ready = ready and not any(x.legs & 1 and not x.state and x.approval_slot == u(r, 68, 4) for x in m.exchanges(u(r, 64, 4) - 1))
        if kind == 19 and m.X0 <= h < m.slot_count:
            x = m.slot(h)
            ready = ca.OPEN_EXCHANGE <= x.state <= ca.SILENT and x.approval_slot == u(r, 68, 4) and u(r, 24, 8) <= x.amount
        dead = len(m.dlq)
        m.push(r)
        if kind not in (18, 19):
            continue
        if len(m.dlq) > dead:
            bad.append((i, 'W3'))
            continue                                        # it takes no place
        if h in (orders if kind == 18 else replies):
            bad.append((i, 'W4'))
        elif not ready:
            bad.append((i, 'W26' if kind == 18 else 'W27'))
        (orders if kind == 18 else replies).add(h)
    return bad, m


def floor(p):
    recs, par, count = generate(p)
    bad, m = held(recs, par)
    f = collections.Counter()
    out = dict(count, records=len(recs), broken=bad[:5], most=max(len(m.exchanges(a)) for a in range(m.A)), dead=len(m.dlq))
    for a in range(m.A):
        by = collections.Counter(x.approval_slot for x in m.exchanges(a))
        for d in m.disputes(a):
            f['14 disputes refused'] += d.state > 6
            f['13 a dispute credited above its verdict'] += d.credited > 0 and d.state != 5 and (d.verdict != 1 or d.credited > d.verdict_amount)
        for x in m.exchanges(a):
            f[f'1 state {x.state}'] += 1
            f[f'2 reason {x.reason}'] += 1
            f['3 credited to the cardholder'] += x.credited > 0
            f['4 a new part'] += x.new_part > 0
            f['5 a credit after the test'] += x.marks >> 3 & 1
            f['6 an answer after the last day'] += x.marks & 1
            f['7 an answer on the last day'] += x.state in (3, 4) and x.ended_day == x.answer_by
            f['8 left out of one test'] += x.left_out_0 > 0
            f['9 left out of two tests'] += x.left_out_1 > 0
            f['10 beside a dispute of the purchase, for want of approval'] += x.reason == 2 and any(d.approval_slot == x.approval_slot and 0 < d.state < 7 for d in m.disputes(a))
            f['11 two exchanges of a purchase'] += by[x.approval_slot] > 1
        for n in range(m.N):
            s = m.approval(a, n)
            what = s.response != 1 and 'declined' or s.flags & 64 and s.not_covered and 'not covered' or s.posted > m.stands(s) and 'above' or None
            if s.posted and what:
                f['12 posted, ' + what] += 1
            f['12 late and not honoured'] += s.not_covered > 0 and s.parts == 1
            f['12 late and honoured'] += s.posted > 0 and s.flags & 4 and not s.not_covered
    return out, f


def mutated(recs, par, kind, i):
    """Mutation kind 83 to 94 on the record at i -> records, or None when the record is no target."""
    recs, r, m = list(recs), recs[i], ca.Model(**par)
    cat = u(r, 20, 2)
    if cat != (19 if kind >= 89 else 18):
        return None
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    if kind == 83: recs.insert(after, r)
    if kind == 84: recs.insert(after, put(r, (24, 8, u(r, 24, 8) % 99_999_999 + 1)))
    if kind == 85: recs[i] = put(r, (16, 4, m.slot_count if u(r, 64, 4) == m.A else u(r, 16, 4) + m.H))
    if kind == 86: recs[i] = put(r, (76, 1, 3))
    if kind == 87: recs[i] = put(r, (24, 8, u(r, 24, 8) % 99_999_999 + 1))
    if kind == 88: recs[i] = put(r, (68, 4, m.P0 + (u(r, 64, 4) - 1) * m.N + (u(r, 68, 4) - m.P0 + 1) % m.N))
    if kind == 89: recs.insert(after, put(r, (24, 8, u(r, 24, 8) % 99_999_999 + 1)))
    if kind == 90: recs[i] = put(r, (68, 4, m.P0 + (u(r, 64, 4) - 1) * m.N + (u(r, 68, 4) - m.P0 + 1) % m.N))
    if kind == 91:
        j = next(j for j in range(len(recs)) if recs[j][22] == 1 and u(recs[j], 20, 2) == 18 and u(recs[j], 16, 4) == u(r, 16, 4))
        recs.insert(j, recs.pop(i))
    if kind == 92: del recs[i]
    if kind == 93: recs[i] = put(r, (24, 8, 99_999_999))
    if kind == 94: recs[i] = put(r, (24, 8, 1))
    return recs


def attacks(p, tries=4, kinds=range(83, 95)):
    recs, par, _ = generate(p)
    _, m0 = held(recs, par)
    t0 = m0.table()
    for kind in kinds:
        seen, n = collections.Counter(), 0
        for i in range(len(recs)):
            out = mutated(recs, par, kind, i) if recs[i][22] == 1 and n < tries else None
            if out is None:
                continue
            n += 1
            bad, m = held(out, par)
            seen['breaks ' + '+'.join(sorted({v for _, v in bad})) if bad else 'holds'] += 1
            seen['last table as the base'] += m.table() == t0
            seen['dead letters'] += len(m.dlq)
            x0, x = m0.slot(u(recs[i], 16, 4)), m.slot(u(recs[i], 16, 4))
            seen[f'state {x0.state} -> {x.state}, marks {x.marks}'] += 1
        print('kind', kind, n, 'targets', dict(seen), flush=True)


if __name__ == '__main__':
    if sys.argv[1:2] == ['attacks']:                        # attacks [TRIES [KIND ...]]
        arg = [int(x) for x in sys.argv[2:]]
        sys.exit(attacks(contested, *arg[:1], *([arg[1:]] if arg[1:] else [])))
    a, b = generate(quiet)[0], dw.generate(dw.disputed)[0]
    print('disputes at version 23 without grounds and orders as at version 11:', a == b, len(a), 'records', flush=True)
    out, found = floor(contested)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items(), key=lambda e: (int(e[0].split()[0]), e[0]))), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(contested)[0])).hexdigest())
