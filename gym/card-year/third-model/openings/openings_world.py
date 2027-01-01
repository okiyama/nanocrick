"""The world generator of world-design.md at rules version 18 (its section 26) in Python, with model A in place of the oracle, to
choose and check the values of the named set `openings` before any code is written.

    python3 openings_world.py          version 18 with every account open before the range beside version 7 (the set `parts`); what is
                                       kept of the purchases when openings move; the openings floor of `openings`; W18 and W38 on it
    python3 openings_world.py attacks  the mutation kinds 174 to 177 on it
    python3 openings_world.py default  how the default settings spread the openings of the slice's accounts over a year

It writes ingress bytes only, no manifest. What versions 1 to 7 bring is taken from ../approval-parts/parts_world.py."""
import collections
import hashlib
import heapq
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_world as seven
from parts_world import D, DAY, day, messages, put, w
from openings_a import (CHECKPOINT, DAY_NS, DECIDE, END, EXPIRED, LIMIT, OPENACC, PART, PAY, RECORD, REVERSE, TICK, Model, dom, seal, u)

OPENINGS = dict(late=100, opening_edge=100)
parts18 = {**seven.parts, 'R': 18, 'late': 0, 'opening_edge': 0}
openings = {**seven.parts, **OPENINGS, **dict(R=18, accounts=48, late=800, opening_edge=700)}


def opening(p, a, cycle):
    """The time in ms at which account a opens, or None when it opens before the range."""
    r = D(p['seed'], 39, a)
    late, d, ms, edge, e, at = (r.chance(p['late']), p['start'] + r.below(p['end'] + 1 - p['start']), r.below(DAY),
                                r.chance(p['opening_edge']), r.below(6), r.below(3))
    if not late:
        return None
    if edge:
        near = next(x for x in range(d, d + 32) if w.dom(x) == cycle)
        d = min(max((p['start'], p['end'], near, near - 1, near + 1, d)[e], p['start']), p['end'])
        ms = (ms, 0, DAY - 1)[at]
    return d * DAY + ms


def generate(p):
    """-> (records, model parameters, counts)"""
    s, A, N = p['seed'], p['accounts'], p['N']
    par = dict(A=A, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=N, I=p['I'], R=p['R'], RUN_TAG=1,
               LATE_FEE_FIRST=p['first'], LATE_FEE_REPEAT=p['repeat'], HOLD_DAYS=p['hold'])
    m = Model(**par)
    end = (p['end'] + 1) * DAY
    cat = [p['categories'][D(s, 4, i).weighted([c[1] for c in p['categories']])] for i in range(p['M'])]
    out, heap, count, reqs, pays, cycle, payer, opened = [], [], collections.Counter(), [0] * A, [0] * A, [], [], []

    def push(*recs):
        for r in recs:
            m.push(r)
            out.append(r)
        assert not m.dlq                                    # a well-formed stream has no dead letter

    def number():
        count['messages'] += 1
        return count['messages']
    for a in range(A):
        r = D(s, 1, a)
        _, lo, hi = p['limit_bands'][r.weighted([b[0] for b in p['limit_bands']])]
        limit = lo + p['limit_step'] * r.below((hi - lo) // p['limit_step'] + 1)
        cycle.append(p['cycle_day'][0] + D(s, 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        t0 = opening(p, a, cycle[a])
        opened.append(t0)
        if t0 is None:
            push(OPENACC(1 + a, limit, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6, seq=number()))
        else:
            heap.append((t0, 2, a, limit))
        r = D(s, 10, a)
        payer.append((p['payers'][r.weighted([v for _, v in p['payers']])][0], r.below(p['stop_max'] + 1)))
        tries = [(t, 3, a, k, j, bm) for t, _, k, j, bm in w.attempts(p, a)]
        kept = [h for h in tries if h[0] >= (t0 or 0)]
        count['requests before the opening'] += len(tries) - len(kept)
        count['busiest account'] = max(count['busiest account'], len(kept))
        heap += kept
        r = D(s, 13, a)
        hit, v, dy, ms = (r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1),
                          r.below(p['limit_spread']), r.below(DAY))
        t = max((p['start'] + p['limit_first'] + dy) * DAY + ms, t0 or 0)
        count['limits at the opening'] += hit and t == t0
        if hit and t < end:
            heap.append((t, 6, a, p['limit_range'][0] + v, 0, None))
    assert count['busiest account'] <= N
    heapq.heapify(heap)

    def request(t, a, k, j, bm):
        r = D(s, 6, a, k, j)
        mer = r.below(p['M'])
        mer = mer if bm is None else bm
        code, _, lo, hi = cat[mer]
        x = lo + min(r.below(hi - lo + 1), r.below(hi - lo + 1))
        app, was = m.P0 + a * N + reqs[a], len(m.egress)
        reqs[a] += 1
        kw = dict(issuer=1 + a % p['I'], merchant=mer, mcc=code)
        n = number()
        push(DECIDE(1 + a, app, x, t * 10**6, seq=n, **kw), RECORD(1 + a, app, x, t * 10**6, seq=n, **kw))
        count['requests'] += 1
        if len(m.egress) == was:
            return
        count['approved'] += 1
        if D(s, 12, a, k, j).chance(p['uncleared']):
            count['never cleared'] += 1
            return
        r = D(s, 8, a, k, j)
        if r.chance(p['prompt']):
            T = t + 1000 * (1 + r.below(p['prompt_max']))
        else:
            T = t // DAY * DAY + (1 + r.weighted(p['lag'])) * DAY
            r = D(s, 4, mer)
            r.next()
            T += r.below(86_400 // p['step']) * p['step'] * 1000
        what, todo = messages(p, a, k, j, x, t, T)
        count[what] += 1
        for q, rank, y, part, more in todo:
            if q < end:
                heapq.heappush(heap, (q, rank, app, part, a, y, more, tuple(kw.values())))
            else:
                count[('clearings' if rank == 4 else 'reversals') + ' beyond the range'] += 1

    def one(e):
        t, rank = e[:2]
        if rank == 2:
            push(OPENACC(1 + e[2], e[3], cycle[e[2]], t * 10**6, seq=number()))
            count['opened later'] += 1
        elif rank == 3:
            request(t, *e[2:])
        elif rank in (4, 7):
            _, _, app, part, a, y, more, (issuer, mer, code) = e
            kw = dict(seq=number(), issuer=issuer, merchant=mer, mcc=code)
            push(PART(1 + a, app, y, t * 10**6, part, more, **kw) if rank == 4 else REVERSE(1 + a, app, y, t * 10**6, **kw))
            count['clearings' if rank == 4 else 'reversals'] += 1
        elif rank == 5:
            a, x = e[2], e[5]
            r = bytearray(PAY(1 + a, A, pays[a], x, t * 10**6))
            r[0:8] = number().to_bytes(8, 'little')
            pays[a] += 1
            push(seal(r))
            count['payments'] += 1
        else:
            push(LIMIT(1 + e[2], e[3], t * 10**6, seq=number()))
            count['limits'] += 1

    def bill(a, closing):
        led = m.ledger(a)
        st = m.slot(m.S0 + a * m.C + led.cycles_closed - 1)
        assert st.closing_day == closing                    # the calendar and the opening day alone say which statements exist
        b, mi, due, (how, stop) = st.new_balance, st.minimum_due, st.due_day, payer[a]
        if b <= 0 or how == 'stop' and led.cycles_closed > stop:
            return
        r = D(s, 11, a, closing)
        x = {'full': b, 'late': b, 'stop': b, 'minimum': mi, 'short': mi - 1}.get(how)
        x = 1 + r.below(b) if how == 'part' else b + 1 + r.below(p['over_max']) if how == 'over' else x
        if x <= 0:
            return
        x = min(x, 99_999_999)
        dy = due + 1 + r.below(p['late_max']) if how == 'late' else due - r.weighted(p['lead'])
        if r.chance(p['edge']):
            e, nxt = r.below(4), closing + 1
            while w.dom(nxt) != cycle[a]:
                nxt += 1
            t = ((due + 1) * DAY - 1, (due + 1) * DAY, (nxt + 1) * DAY - 1, (nxt + 1) * DAY)[e]
        else:
            t = dy * DAY + r.weighted(p['hours']) * 3_600_000
            t += r.below(3_600_000)
        for i, v in enumerate([x // 2, x - x // 2] if r.chance(p['split']) and x >= 2 else [x]):
            if t < end:
                heapq.heappush(heap, (t, 5, a, closing, i, v))
    for k, t in enumerate(range(p['start'] * DAY, end + 1, p['P'] * 1000), 1):
        while heap and heap[0][0] < t:
            one(heapq.heappop(heap))
        push(TICK(t * 10**6, k))
        if t % DAY == 0:
            push(CHECKPOINT(1 + t // DAY - p['start'], t * 10**6))
            for a in range(A):
                x = t // DAY - 1
                if x >= p['start'] and cycle[a] == w.dom(x) and (opened[a] is None or opened[a] // DAY < x):
                    bill(a, x)
    e = bytearray(END())
    e[8:16] = (end * 10**6).to_bytes(8, 'little')
    push(seal(e))
    return out, par, count


kind = lambda r: u(r, 20, 2) if r[22] == 1 else 0
account = lambda r: u(r, 16, 4) if kind(r) == 1 else 0      # the AUTH slot an opening names


def wrong(recs, p):
    """Violations of W38, and of W18 as version 18 has it."""
    A, bad, seen, ticks, start = p['accounts'], set(), {}, 0, p['start'] * DAY_NS
    order = []
    for r in recs:
        k, t = kind(r), u(r, 8, 8)
        if r[22] == 0xFC:
            ticks += 1
        elif k == 1:
            a = u(r, 16, 4)
            if a in seen:
                bad.add('W38')
            elif not ticks:
                order.append(a)
                if t != start - p['P'] * 10**9 or order != sorted(order):
                    bad.add('W38')
            elif not start <= t < (p['end'] + 1) * DAY_NS:
                bad.add('W38')
            seen.setdefault(a, (t // DAY_NS if ticks else p['start'] - 1, r[64]))
        elif k:
            a = u(r, 16, 4) if k == 6 else u(r, 64, 4)
            if a not in seen or not ticks:
                bad.add('W38')
            if k == 5 and a in seen:
                d, cycle = seen[a]
                first = next(x for x in range(d + 1, d + 33) if dom(x) == cycle)
                if ticks < (first + 1 - p['start']) * 86_400 // p['P'] + 1:
                    bad.add('W18')
    if len(seen) != A:
        bad.add('W38')
    return bad


def played(recs, par):
    m, tables = Model(**par), []
    for r in recs:
        m.push(r)
        if r[22] == 0xFF:
            tables.append(m.table())
    return m, tables


def floor(p):
    recs, par, count = generate(p)
    out, found, m = dict(count, records=len(recs)), collections.Counter(), Model(**par)
    fresh, bought = {}, set()                               # opened in the window that is open; bought in the first cycle
    for r in recs:
        k, late = kind(r), m.slot(0).last_settle_ns > 0
        if k == 1 and late:
            t = u(r, 8, 8)
            fresh[u(r, 16, 4) - 1] = 1
            found['06 in the first millisecond of a day'] += t % DAY_NS == 0
            found['07 in the last millisecond of a day'] += t % DAY_NS == DAY_NS - 10**6
        n = len(m.egress)
        m.push(r)
        if k == 2 and len(m.egress) > n:
            a = u(r, 64, 4) - 1
            found['08 a purchase approved in the window of the opening'] += fresh.pop(a, 0)
            if m.ledger(a).cycles_closed == 0:
                bought.add(a)
        if r[22] == 0xFC:
            fresh.clear()
    for a in range(m.A):
        led, cycle = m.ledger(a), m.auth(a).cycle_day
        if led.opening_day < 2:
            found['00 before the range'] += 1
            continue
        d = m.START_DAY + led.opening_day - 2
        st = [m.statement(a, c) for c in range(led.cycles_closed)]
        found['01 on the first day'] += d == m.START_DAY
        found['02 on the last day'] += d == m.START_DAY + m.DAYS - 1
        found['03 on its cycle day, with a statement'] += dom(d) == cycle and bool(st)
        found['04 the day before its cycle day, with a statement'] += dom(d + 1) == cycle and bool(st)
        found['05 the day after its cycle day, with a statement'] += dom(d - 1) == cycle and bool(st)
        found['09 no statement'] += not st
        found['10 a purchase in the first cycle, on a first statement of a balance above 0'] += a in bought and bool(st) and st[0].new_balance > 0
        found['11 a late fee on the second statement'] += len(st) > 1 and st[1].late_fee > 0
        found['12 a payment'] += bool(st) and any(kind(r) == 5 and u(r, 64, 4) == a + 1 for r in recs)
        found['13 an approval that expired'] += any(m.approval(a, n).state == EXPIRED for n in range(m.N))
        found['14 a request limit'] += m.auth(a).request_limit > 0
    out['W18 and W38'] = wrong(recs, p) or 'hold'
    out['flagged'] = sum(m.approval(a, n).flags != 0 for a in range(m.A) for n in range(m.N))
    return out, found


def mutated(recs, p, no, i):
    """Mutation kind 174 to 177 on the opening at i, with a fixed draw -> records, or None when the record is no target."""
    recs, r = list(recs), recs[i]
    if kind(r) != 1 or not any(q[22] == 0xFC for q in recs[:i]):
        return None
    a, cycle, t = u(r, 16, 4), r[64], u(r, 8, 8)
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    asks = [j for j in range(i, len(recs)) if kind(recs[j]) == 2 and u(recs[j], 64, 4) == a]
    if no == 174:
        recs.insert(after, put(r, (24, 8, u(r, 24, 8) + 1), (64, 1, cycle % 28 + 1)))
        return recs
    if no in (175, 176) and not asks:
        return None
    if no == 175:
        recs.insert(asks[0] + 1, recs.pop(i))
    if no == 176:
        pair = [recs.pop(asks[0]), recs.pop(asks[0])]
        recs[i:i] = pair
    if no == 177:
        first = next(x for x in range(t // DAY_NS + 1, t // DAY_NS + 33) if dom(x) == cycle)
        if first > p['end']:
            return None
        for j in range(i, len(recs)):
            if recs[j][22] == 0xFC and u(recs[j], 8, 8) < (first + 1) * DAY_NS:
                b = bytearray(recs[j])
                b[40] ^= 1
                recs[j] = bytes(b)
    return recs


def attacks(p, tries=12, kinds=range(174, 178)):
    recs, par, _ = generate(p)
    m0, t0 = played(recs, par)
    for no in kinds:
        seen, n = collections.Counter(), 0
        targets = [i for i in range(len(recs)) if mutated(recs, p, no, i)]
        for i in targets[::max(1, len(targets) // tries)][:tries]:
            r, out = recs[i], mutated(recs, p, no, i)
            m, t = played(out, par)
            a = u(r, 16, 4) - 1
            seen['breaks ' + ('+'.join(sorted(wrong(out, p))) or 'neither W18 nor W38')] += 1
            seen['last table as the base'] += t[-1] == t0[-1]
            seen['every table as the base'] += t == t0
            seen['dead letters'] += len(m.dlq)
            seen['one statement less'] += m.ledger(a).cycles_closed == m0.ledger(a).cycles_closed - 1
            seen['opening day and number of statements as the base'] += (m.ledger(a).opening_day, m.ledger(a).cycles_closed) == (m0.ledger(a).opening_day, m0.ledger(a).cycles_closed)
            seen['a later opening day'] += m.ledger(a).opening_day > m0.ledger(a).opening_day
            seen['approvals less'] += len(m.egress) < len(m0.egress)
            n += 1
        print('kind', no, n, 'of', len(targets), 'targets', dict(seen), flush=True)


def default():
    p = {**w.SLICE, **OPENINGS, 'end': day('2028-12-31')}
    days = collections.Counter()
    for a in range(p['accounts']):
        t = opening(p, a, p['cycle_day'][0] + D(p['seed'], 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        days['before the range' if t is None else 'quarter %d' % ((t // DAY - p['start']) * 4 // 366 + 1)] += 1
    print(dict(sorted(days.items())))


if __name__ == '__main__':
    if sys.argv[1:] == ['default']:
        sys.exit(default())
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(openings))
    (a, _, _), (b, _, _) = generate(parts18), seven.generate(seven.parts)
    print('parts at version 18 with every account open before the range as at version 7:', a == b, len(a), 'records')
    out, found = floor(openings)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(openings)[0])).hexdigest())
