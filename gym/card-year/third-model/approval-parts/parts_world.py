"""The world generator of world-design.md at rules version 7 (its section 15) in Python, with model A in place of the oracle, to
choose and check the values of the named set `parts` before any code is written.

    python3 parts_world.py          version 7 without parts and reversals beside version 5 (the set `limits`); the parts floor of
                                    `parts`; the properties W21 and W22 and the absence of flags on its stream
    python3 parts_world.py attacks  the mutation kinds 54 to 68 on it
    python3 parts_world.py year     the greatest number of requests of an account in the set `year`

It writes ingress bytes only, no manifest. What versions 1 to 5 bring is taken from ../mid-year-rule/limit_world.py."""
import collections
import hashlib
import heapq
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_world as w
from limit_world import DAY, Draw as D, day
from parts_a import CHECKPOINT, CLEARED, DECIDE, END, EXPIRED, LIMIT, OPEN, OPENACC, PART, PAY, RECORD, REVERSE, REVERSED, TICK, Model, seal, u

PARTS = dict(split=100, parts_max=4, open=200, reversal=20)
SPLIT_FROM = 33                                             # cents: every part and the rest get one at least
limits7 = {**w.limits, 'R': 7, 'split': 0, 'reversal': 0, 'parts_max': 4, 'open': 0}
parts = {**w.expiry, **w.LIMITS, **PARTS, **dict(
    R=7, uncleared=100, limit_permille=500, limit_range=(20, 50), split=400, parts_max=6, open=250, reversal=150)}
year = {**w.SLICE, **w.PAYMENTS, **dict(R=2, end=day('2028-12-31'), N=2048, classes=((60, 300), (30, 900), (10, 2_000)))}


def messages(p, a, k, j, x, t0, T):
    """What the merchant of an approved purchase of x cents sends -> (what, [(time, rank, amount, part, more)]), the last at T."""
    r = D(p['seed'], 15, a, k, j)
    if r.chance(p['reversal']):
        if r.below(2) == 0 or x == 1:
            return 'reversed', [(T, 7, x, 0, 0)]
        back = 1 + r.below(x - 1)
        return 'reversed', [(t0 + r.below(T - t0), 7, back, 0, 0), (T, 4, x - back, 0, 0)]
    r = D(p['seed'], 14, a, k, j)
    if not r.chance(p['split']) or x < SPLIT_FROM:
        return 'whole', [(T, 4, x, 0, 0)]
    n, left_open, way = 2 + r.below(p['parts_max'] - 1), r.chance(p['open']), r.below(3)
    way = 3 if left_open else way                           # 0 all of it, 1 a final part for less, 2 a reversal of the rest, 3 open
    shares, left = [], x
    for i in range(1, n + (way > 0)):
        y = 1 + r.below(left - (n + (way > 0) - i))
        shares.append(y)
        left -= y
    if way == 0:
        shares.append(left)
    times = sorted(t0 + 1 + r.below(T - t0) for _ in range(n - (way != 2))) + [T] * (way != 2)
    out = [(t, 4, y, i, int(i < n - 1 or way > 1)) for i, (t, y) in enumerate(zip(times, shares))]
    return 'split', out + [(T, 7, x - sum(shares), 0, 0)] * (way == 2)


def generate(p):
    """-> (records, model parameters, counts)"""
    s, A, N = p['seed'], p['accounts'], p['N']
    m = Model(A=A, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=N, I=p['I'], R=p['R'], RUN_TAG=1,
              LATE_FEE_FIRST=p['first'], LATE_FEE_REPEAT=p['repeat'], HOLD_DAYS=p['hold'])
    par = dict(A=A, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=N, I=p['I'], R=p['R'], RUN_TAG=1,
               LATE_FEE_FIRST=p['first'], LATE_FEE_REPEAT=p['repeat'], HOLD_DAYS=p['hold'])
    end = (p['end'] + 1) * DAY
    cat = [p['categories'][D(s, 4, i).weighted([c[1] for c in p['categories']])] for i in range(p['M'])]
    out, heap, count, reqs, pays, cycle, payer = [], [], collections.Counter(), [0] * A, [0] * A, [], []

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
        push(OPENACC(1 + a, limit, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6, seq=number()))
        r = D(s, 10, a)
        payer.append((p['payers'][r.weighted([v for _, v in p['payers']])][0], r.below(p['stop_max'] + 1)))
        heap += [(t, 3, a, k, j, bm) for t, _, k, j, bm in w.attempts(p, a)]
        r = D(s, 13, a)
        hit, v, dy, ms = (r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1),
                          r.below(p['limit_spread']), r.below(DAY))
        t = (p['start'] + p['limit_first'] + dy) * DAY + ms
        if hit and t < end:
            heap.append((t, 6, a, p['limit_range'][0] + v, 0, None))
    count['busiest account'] = max(sum(h[1] == 3 and h[2] == a for h in heap) for a in range(A))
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
        if rank == 3:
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
        for i, v in enumerate([x // 2, x - x // 2] if r.chance(p['split_pay']) and x >= 2 else [x]):
            if t < end:
                heapq.heappush(heap, (t, 5, a, closing, i, v))
    for k, t in enumerate(range(p['start'] * DAY, end + 1, p['P'] * 1000), 1):
        while heap and heap[0][0] < t:
            one(heapq.heappop(heap))
        push(TICK(t * 10**6, k))
        if t % DAY == 0:
            push(CHECKPOINT(1 + t // DAY - p['start'], t * 10**6))
            for a in range(A):
                if t // DAY - 1 >= p['start'] and cycle[a] == w.dom(t // DAY - 1):
                    bill(a, t // DAY - 1)
    e = bytearray(END())
    e[8:16] = (end * 10**6).to_bytes(8, 'little')
    push(seal(e))
    return out, par, count


def wrong(recs, par):
    """Violations of W21 and W22, and the approvals with a flag."""
    asked, taken, back, closed, bad, m = {}, {}, {}, set(), [], Model(**par)
    for i, r in enumerate(recs):
        m.push(r)
        cat, h, x = u(r, 20, 2) if r[22] == 1 else 0, u(r, 68, 4), u(r, 24, 8)
        if cat == 3:
            asked[h] = x, u(r, 8, 8), r[64:80]
        elif cat in (4, 8):
            x0, t0, who = asked.get(h, (0, 0, b''))
            left = x0 - sum(taken.get(h, []))
            if who != r[64:80]:
                bad.append((i, 'payload'))
            if cat == 4:
                if u(r, 8, 8) <= t0 or r[80] != len(taken.get(h, [])) or h in closed or not 1 <= x <= left - back.get(h, 0):
                    bad.append((i, 'W21'))
                taken.setdefault(h, []).append(x)
                closed |= {h} if r[81] == 0 else set()
            else:
                if not back.get(h, 0) < x <= left:
                    bad.append((i, 'W22'))
                back[h] = x
    return bad, sum(m.approval(a, n).flags != 0 for a in range(m.A) for n in range(m.N))


def floor(p):
    recs, par, count = generate(p)
    out, found = dict(count, records=len(recs)), collections.Counter()
    m, bare = Model(**par), Model(**par)
    was, cycle_of, step_of, waiting = {}, collections.defaultdict(list), collections.defaultdict(list), collections.Counter()
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        h = u(r, 68, 4)
        if kind == 2:
            n = len(m.egress), len(bare.egress)
        if kind in (3, 4, 8):
            waiting[h, kind] += 1
        if r[22] == 0xFC:
            before = [m.ledger(a).cycles_closed for a in range(m.A)]
        m.push(r)
        if kind != 8:
            bare.push(r)
        if kind == 2 and len(m.egress) > n[0] and len(bare.egress) == n[1]:
            found['8 approved, declined without the reversals'] += bare.slot(h).response == 2 or \
                (bare.auth(u(r, 64, 4) - 1).decision_log >> 4 * ((h - m.P0) % m.N - bare.auth(u(r, 64, 4) - 1).window_base) & 15) == 2
        if r[22] == 0xFC:
            for h in {h for h, _ in waiting} | {h for h, q in was.items() if q[0] == OPEN}:
                q, (st, po) = m.slot(h), was.get(h, (0, 0))
                a = (h - m.P0) // m.N
                if q.posted > po:
                    cycle_of[h].append(before[a])
                    found['4 two parts or more posted by one step'] += waiting[h, 4] > 1
                    found['2 expired in the step that posted a part'] += q.state == EXPIRED and st in (0, OPEN)
                    found['9 confirmed in the step that posted a part, and left open'] += st == 0 and q.state == OPEN
                was[h] = q.state, q.posted
            waiting.clear()
    for h, cs in cycle_of.items():
        q, a = m.slot(h), (h - m.P0) // m.N
        two = {c for c in cs if c < m.ledger(a).cycles_closed}
        found['1 parts on two statements'] += len(two) > 1
        found['10 one of them with a late fee'] += len(two) > 1 and any(m.statement(a, c).late_fee for c in two)
    for a in range(m.A):
        for n in range(m.N):
            q = m.approval(a, n)
            found['3 expired with something posted'] += q.state == EXPIRED and q.posted > 0
            found['5 cleared after a partial reversal, final'] += q.state == CLEARED and q.reversed_amount > 0 and q.legs & 8 > 0
            found['6 reversed'] += q.state == REVERSED
            found['7 rest reversed after two parts or more'] += q.state == CLEARED and not q.legs & 8 and q.parts & 2 > 0
            found['11 a final part for less than the rest'] += q.legs & 8 > 0 and q.posted + q.reversed_amount < q.request_amount
            found['12 numbers of parts of one approval: 6'] += q.parts == 63
    out['wrong, flagged'] = wrong(recs, par)
    return out, found


def put(r, *edits):
    r = bytearray(r)
    for off, n, v in edits:
        r[off:off + n] = v.to_bytes(n, 'little', signed=v < 0)
    return seal(r)


def mutated(recs, par, kind, i):
    """Mutation kind 54 to 68 on the record at i, with a fixed draw -> records, or None when the record is no target."""
    recs, r, h = list(recs), recs[i], u(recs[i], 68, 4)
    cat, x, part, m = u(r, 20, 2), u(r, 24, 8), r[80], Model(**par)
    if cat != (4 if kind < 61 else 8):
        return None
    tick = lambda t: next((j for j in range(len(recs)) if recs[j][22] == 0xFC and u(recs[j], 8, 8) >= t), None)
    after = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1
    ask = next(j for j, q in enumerate(recs) if q[22] == 1 and q[20] == 2 and u(q, 68, 4) == h)
    x0 = u(recs[ask], 24, 8)
    if kind == 54: recs.insert(after, r)
    if kind == 55: recs.insert(after, put(r, (24, 8, x + 1), (81, 1, 1 - r[81])))
    if kind in (56, 57):
        if r[81] or part == 31:
            return None
        recs.insert(after if kind == 56 else i + 1, put(r, (80, 1, part + 1)))
    if kind == 58:
        j = next((j for j in range(i + 1, len(recs)) if recs[j][22] == 1 and recs[j][20] == 4 and u(recs[j], 68, 4) == h), None)
        if j is None:
            return None
        recs[i], recs[j] = recs[j], recs[i]
    if kind == 59: recs[i] = put(r, (80, 1, 32))
    if kind == 60: recs[i] = put(r, (81, 1, 2))
    if kind == 61: recs.insert(after, r)
    if kind == 62: recs.insert(after, put(r, (24, 8, x - 1)))
    if kind == 63: recs[i] = put(r, (24, 8, x0 + 1))
    if kind == 64: recs[i] = put(r, (24, 8, -1))
    if kind == 65: recs.insert(ask, recs.pop(i))
    if kind == 66:
        begun = next(j for j in range(ask, len(recs)) if recs[j][22] == 0xFC)
        day_ns = DAY * 10**6
        t = -(-(u(recs[begun], 8, 8) + par['HOLD_DAYS'] * day_ns) // day_ns) * day_ns
        j = tick(t)
        if t >= m.END_NS or j is None:
            return None
        recs.insert(j, recs.pop(i))
    if kind == 67: recs[i] = put(r, (80 + 47, 1, 1))
    if kind == 68: recs[i] = put(r, (8, 8, 0))
    return recs


def attacks(p, tries=12):
    recs, par, _ = generate(p)

    def played(recs):
        m, t = Model(**par), []
        for r in recs:
            m.push(r)
            t += [m.table()] if r[22] == 0xFF else []
        return m, t
    m0, t0 = played(recs)
    for kind in range(54, 69):
        seen, n = collections.Counter(), 0
        for i in range(400, len(recs), 7):
            out = mutated(recs, par, kind, i) if recs[i][22] == 1 else None
            if out is None:
                continue
            m, t = played(out)
            q, was, bad = m.slot(u(recs[i], 68, 4)), m0.slot(u(recs[i], 68, 4)), wrong(out, par)[0]
            seen['breaks ' + '+'.join(sorted({v for _, v in bad})) if bad else 'W21 and W22 hold'] += 1
            seen['every table as the base'] += t == t0
            seen['dead letters'] += len(m.dlq)
            seen[f'state {was.state} flags {was.flags} -> state {q.state} flags {q.flags}'] += 1
            seen['bit 4 of legs'] += q.legs >> 4 & 1
            n += 1
            if n == tries:
                break
        print('kind', kind, n, 'targets', dict(seen), flush=True)


if __name__ == '__main__':
    for q in (parts, limits7):                              # the two settings called `split` in one namespace
        q['split_pay'] = w.PAYMENTS['split'] if 'split_pay' not in q else q['split_pay']
    if sys.argv[1:] == ['year']:
        print('year: busiest account', max(len(w.attempts(year, a)) for a in range(year['accounts'])))
        sys.exit()
    if sys.argv[1:] == ['attacks']:
        sys.exit(attacks(parts))
    a, b = generate(limits7)[0], w.generate(w.limits)[0]
    print('limits at version 7 without parts and reversals as at version 5:', a == b, len(a), 'records')
    out, found = floor(parts)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(parts)[0])).hexdigest())
