"""The world generator of world-design.md in Python, with model A in place of the oracle, to choose and check the values of
the named set `limits` before any code is written.

    python3 limit_world.py            the pinned digests of `fees` and `expiry`, the limit floor of `limits` (section 2.7)
                                      and the mutation kinds 47 to 53 on it (section 8.3)
    python3 limit_world.py change     judge.py over the stream of `limits`, changed at its first and last offered barrier and
                                      at one in July: alone, and beside the stream Z of the worked examples

It writes ingress bytes only, no manifest.  `fees` and `expiry` are made to show that the generator is the one described."""
import datetime
import hashlib
import heapq
import sys
from limit_a import CHECKPOINT, CLEAR, DECIDE, END, LIMIT, NS, OPENACC, PAY, RECORD, TICK, Model, seal, u

M = (1 << 64) - 1
DAY = 86_400_000                                            # virtual time is in milliseconds
E0 = datetime.date(1970, 1, 1)


def once(x):
    x = (x + 0x9E3779B97F4A7C15) & M
    x = ((x ^ x >> 30) * 0xBF58476D1CE4E5B9) & M
    x = ((x ^ x >> 27) * 0x94D049BB133111EB) & M
    return x ^ x >> 31


class Draw:
    def __init__(self, seed, *key):
        k = once(seed)
        for v in key:
            k = once(k ^ v)
        self.s = k

    def next(self):
        r = once(self.s)
        self.s = (self.s + 0x9E3779B97F4A7C15) & M
        return r

    def below(self, n): return self.next() % n
    def chance(self, p): return self.below(1000) < p

    def weighted(self, w):
        x, t = self.below(sum(w)), 0
        for i, v in enumerate(w):
            t += v
            if x < t:
                return i


def day(text): return (datetime.date.fromisoformat(text) - E0).days
def dom(d): return (E0 + datetime.timedelta(days=d)).day


SLICE = dict(
    R=1, seed=0x4341524459454152, accounts=1000, start=day('2028-01-01'), end=day('2028-01-31'), P=3600, N=256, I=4, M=500,
    limit_bands=((40, 50_000, 150_000), (40, 160_000, 800_000), (20, 810_000, 2_500_000)), limit_step=10_000,
    cycle_day=(1, 28), classes=((60, 300), (30, 1_200), (10, 4_000)), Q=24,
    hours=(1, 1, 1, 1, 1, 2, 4, 8, 10, 10, 10, 12, 16, 14, 10, 10, 12, 16, 18, 16, 12, 8, 5, 3),
    burst=5, burst_size=(2, 20), burst_gap=90,
    categories=((5411, 30, 500, 20_000), (5812, 22, 800, 12_000), (5541, 12, 1_500, 9_000), (5999, 12, 500, 25_000),
                (4111, 10, 200, 1_000), (4899, 8, 500, 6_000), (5732, 4, 2_000, 150_000), (4511, 2, 8_000, 120_000)),
    step=900, lag=(55, 30, 10, 3, 2), prompt=20, prompt_max=600)
PAYMENTS = dict(
    payers=(('full', 35), ('minimum', 20), ('part', 15), ('short', 5), ('late', 12), ('stop', 8), ('over', 5)),
    lead=(30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2) + (1,) * 9, late_max=10, stop_max=6, over_max=20_000, split=100, edge=100)
FEES = dict(first=3_000, repeat=4_100)
HOLDS = dict(hold=7, uncleared=10)
LIMITS = dict(limit_permille=500, limit_range=(10, 40), limit_first=14, limit_spread=14)

fees = {**SLICE, **PAYMENTS, **FEES, **dict(
    R=3, accounts=48, start=day('2028-06-01'), end=day('2029-05-31'), P=86_400, N=128, limit_bands=((1, 2_000_000, 4_000_000),),
    classes=((1, 50), (1, 200)), burst=0, stop_max=2, edge=250, first=2_000, repeat=2_900,
    payers=(('full', 4), ('minimum', 4), ('part', 1), ('short', 1), ('late', 1), ('stop', 2), ('over', 1)))}
expiry = {**SLICE, **PAYMENTS, **FEES, **HOLDS, **dict(
    R=4, accounts=24, end=day('2028-03-10'), P=14_400, limit_bands=((1, 50_000, 150_000),), cycle_day=(5, 8),
    classes=((1, 1_200), (1, 2_000)), lag=(40, 30, 30), stop_max=2, hold=3, uncleared=200,
    payers=(('full', 2), ('minimum', 1), ('short', 1), ('late', 1), ('stop', 1)))}
limits = {**SLICE, **PAYMENTS, **FEES, **HOLDS, **LIMITS, **dict(
    R=5, accounts=24, end=day('2028-12-31'), P=86_400, N=256, limit_bands=((1, 300_000, 900_000),),
    classes=((1, 200), (1, 600)), burst=5, burst_size=(2, 8), uncleared=50, stop_max=4, edge=250,
    payers=(('full', 4), ('minimum', 3), ('part', 1), ('short', 1), ('late', 2), ('stop', 1)),
    limit_permille=700, limit_range=(4, 12), limit_first=213, limit_spread=28)}


def attempts(p, a):
    d, s, out = Draw, p['seed'], []
    rate = p['classes'][d(s, 3, a).weighted([w for w, _ in p['classes']])][1]
    stop = (p['end'] + 1) * DAY
    for k in range(p['start'], p['end'] + 1):
        for j in range(p['Q']):
            r = d(s, 5, a, k, j)
            if r.below(1000 * p['Q']) < rate:
                h = r.weighted(p['hours'])
                t = k * DAY + h * 3_600_000 + r.below(3_600_000)
                out.append((t, a, k, j, None))
        b = d(s, 7, a, k)
        if b.chance(p['burst']):
            n = p['burst_size'][0] + b.below(p['burst_size'][1] - p['burst_size'][0] + 1)
            h = b.weighted(p['hours'])
            t = k * DAY + h * 3_600_000 + b.below(3_600_000)
            m = b.below(p['M'])
            for q in range(n):
                if q:
                    t += 1000 * (1 + b.below(p['burst_gap']))
                out.append((t, a, k, p['Q'] + q, m))
    return [x for x in out if x[0] < stop]


def generate(p):
    """-> (records, model parameters)"""
    d, s, A, N, C = Draw, p['seed'], p['accounts'], p['N'], None
    par = dict(A=A, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=N, I=p['I'], R=p['R'], RUN_TAG=1,
               LATE_FEE_FIRST=p.get('first', 3000), LATE_FEE_REPEAT=p.get('repeat', 4100), HOLD_DAYS=p.get('hold', 7))
    m = Model(**par)
    C, end = m.C, (p['end'] + 1) * DAY
    cat = [p['categories'][d(s, 4, i).weighted([c[1] for c in p['categories']])] for i in range(p['M'])]

    def sub(i):
        r = d(s, 4, i)
        r.next()
        return r.below(86_400 // p['step']) * p['step'] * 1000
    out, heap, seq, reqs, pays = [], [], 0, [0] * A, [0] * A
    cycle, payer = [], []

    def push(*recs):
        for r in recs:
            m.push(r)
            out.append(r)
        assert not m.dlq                                    # a well-formed stream has no dead letter
    for a in range(A):
        r = d(s, 1, a)
        _, lo, hi = p['limit_bands'][r.weighted([b[0] for b in p['limit_bands']])]
        lim = lo + p['limit_step'] * r.below((hi - lo) // p['limit_step'] + 1)
        cycle.append(p['cycle_day'][0] + d(s, 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        seq += 1
        push(OPENACC(1 + a, lim, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6, seq=seq))
        if p['R'] >= 2:
            r = d(s, 10, a)
            payer.append((p['payers'][r.weighted([w for _, w in p['payers']])][0], r.below(p['stop_max'] + 1)))
        for t, _, k, j, bm in attempts(p, a):
            heap.append((t, 3, a, k, j, bm))
        if p['R'] >= 5:
            r = d(s, 13, a)
            hit, v, dy, ms = (r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1),
                              r.below(p['limit_spread']), r.below(DAY))
            t = (p['start'] + p['limit_first'] + dy) * DAY + ms
            if hit and t < end:
                heap.append((t, 6, a, p['limit_range'][0] + v, 0, None))
    assert max(sum(1 for h in heap if h[1] == 3 and h[2] == a) for a in range(A)) <= N, 'N'
    heapq.heapify(heap)
    counts = dict(requests=0, approved=0, clearings=0, payments=0, limits=0)

    def before(t):
        while heap and heap[0][0] < t:
            one(heapq.heappop(heap))

    def one(e):
        nonlocal seq
        t, rank, a = e[0], e[1], e[2]
        if rank == 3:
            _, _, _, k, j, bm = e
            r = d(s, 6, a, k, j)
            mer = r.below(p['M'])
            mer = mer if bm is None else bm
            code, _, lo, hi = cat[mer]
            x = lo + min(r.below(hi - lo + 1), r.below(hi - lo + 1))
            n, seq = reqs[a], seq + 1
            reqs[a] += 1
            app = m.P0 + a * N + n
            kw = dict(seq=seq, issuer=1 + a % p['I'], merchant=mer, mcc=code)
            was = len(m.egress)
            push(DECIDE(1 + a, app, x, t * 10**6, **kw), RECORD(1 + a, app, x, t * 10**6, **kw))
            counts['requests'] += 1
            if len(m.egress) == was:
                return
            counts['approved'] += 1
            if p['R'] >= 4 and d(s, 12, a, k, j).chance(p['uncleared']):
                return
            r = d(s, 8, a, k, j)
            if r.chance(p['prompt']):
                c = t + 1000 * (1 + r.below(p['prompt_max']))
            else:
                c = t // DAY * DAY + (1 + r.weighted(p['lag'])) * DAY + sub(mer)
            if c < end:
                heapq.heappush(heap, (c, 4, app, a, x, (mer, code)))
        elif rank == 4:
            _, _, app, a, x, (mer, code) = e
            seq += 1
            push(CLEAR(1 + a, app, x, t * 10**6, seq=seq, issuer=1 + a % p['I'], merchant=mer, mcc=code))
            counts['clearings'] += 1
        elif rank == 5:
            _, _, a, _, _, x = e
            seq += 1
            r = bytearray(PAY(1 + a, A, pays[a], x, t * 10**6))
            r[0:8] = seq.to_bytes(8, 'little')
            pays[a] += 1
            push(seal(r))
            counts['payments'] += 1
        else:
            seq += 1
            push(LIMIT(1 + a, e[3], t * 10**6, seq=seq))
            counts['limits'] += 1

    def bill(a, closing):
        led = m.ledger(a)
        st = m.slot(m.S0 + a * C + led.cycles_closed - 1)
        b, mi, due, (how, stop) = st.new_balance, st.minimum_due, st.due_day, payer[a]
        if b <= 0 or how == 'stop' and led.cycles_closed > stop:
            return
        r = d(s, 11, a, closing)
        x = {'full': b, 'late': b, 'stop': b, 'minimum': mi, 'short': mi - 1}.get(how)
        if how == 'part': x = 1 + r.below(b)
        if how == 'over': x = b + 1 + r.below(p['over_max'])
        if x <= 0:
            return
        x = min(x, 99_999_999)
        dy = due + 1 + r.below(p['late_max']) if how == 'late' else due - r.weighted(p['lead'])
        if r.chance(p['edge']):
            e = r.below(4)
            nxt = closing + 1
            while dom(nxt) != cycle[a]:
                nxt += 1
            t = ((due + 1) * DAY - 1, (due + 1) * DAY, (nxt + 1) * DAY - 1, (nxt + 1) * DAY)[e]
        else:
            h = r.weighted(p['hours'])
            t = dy * DAY + h * 3_600_000 + r.below(3_600_000)
        parts = [x // 2, x - x // 2] if r.chance(p['split']) and x >= 2 else [x]
        for i, v in enumerate(parts):
            if t < end:
                heapq.heappush(heap, (t, 5, a, closing, i, v))

    k = 0
    for t in range(p['start'] * DAY, end + 1, p['P'] * 1000):
        before(t)
        k += 1
        push(TICK(t * 10**6, k))
        if t % DAY == 0:
            push(CHECKPOINT(1 + t // DAY - p['start'], t * 10**6))
            closed = t // DAY - 1
            if p['R'] >= 2 and closed >= p['start']:
                for a in range(A):
                    if cycle[a] == dom(closed):
                        bill(a, closed)
    e = bytearray(END())
    e[8:16] = (end * 10**6).to_bytes(8, 'little')
    push(seal(e))
    return out, par, counts


def floor(p):
    """-> {situation of section 2.7: how often it is found}, read from the tables of model A at the barriers."""
    recs, par, counts = generate(p)
    A, N, stop = p['accounts'], p['N'], day('2028-08-01') * DAY * 10**6
    m, old = Model(**par), Model(**{**par, 'R': 4})
    july, asked, limit_at, first = {}, [], {}, None
    for i, r in enumerate(recs):
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 6:
            first = i if first is None else first
            a = u(r, 16, 4) - 1
            limit_at[a] = (len(asked), m.ledger(a).cycles_closed)
        if kind == 2:
            a, n = divmod(u(r, 68, 4) - m.P0, N)
            s = m.auth(a)
            was = (s.request_limit, s.cycle_requests, m.ledger(a).cycles_closed)
        got = m.push(r)
        old.push(r)
        if kind == 2:
            asked.append((a, n, *was, got, u(r, 8, 8)))
        if r[22] == 0xFF and july is not None and day('2028-07-01') * DAY * 10**6 <= u(r, 8, 8) < stop:
            opened = [(a, n) for a in range(A) for n in range(N) if m.approval(a, n).state == 1]
            fee = [(a, m.ledger(a).cycles_closed) for a in range(A) if m.ledger(a).past_due and m.ledger(a).cycle_late_fee]
            july[u(r, 0, 8)] = (first is None, opened, fee)
    end = {(a, n): m.approval(a, n).state for a in range(A) for n in range(N)}
    out = {'records': len(recs), **counts, 'busiest account': max(n for _, n, *_ in asked) + 1}
    out['1 July barriers before the first limit'] = sum(b for b, _, _ in july.values())
    out['1 of them with a hold cleared later, one expired later and a late fee'] = sum(
        b and any(end[x] == 2 for x in o) and any(end[x] == 4 for x in o) and any(m.ledger(a).cycles_closed > c for a, c in f)
        for b, o, f in july.values())
    refused = [q for q in asked if q[5] == 'code 5']
    out['refused at the limit'] = len(refused)
    out['2 of them approved by version 4'] = sum(old.approval(q[0], q[1]).response == 1 for q in refused)
    out['3 accounts refused, then approved after a later close'] = len(
        {q[0] for q in refused for z in asked if z[0] == q[0] and z[4] > q[4] and z[5] == 'code 1'})
    last = {(q[0], q[4]) for q in asked if q[2] and q[3] == q[2] - 1 and q[5] == 'code 1'}
    out['4 cycles with the last request within the limit approved and a later one refused'] = len(last & {(q[0], q[4]) for q in refused})
    late = set()
    for a, (at, c) in limit_at.items():
        mine = [(k, q) for k, q in enumerate(asked) if q[0] == a and q[4] == c]
        for j, (k, q) in enumerate(mine):
            if k >= at and q[5] == 'code 1' and any(k0 < at for k0, _ in mine) and j >= q[2]:
                late.add(a)
    out['5 accounts limited in a cycle with requests, approved although all of them exceed the limit'] = len(late)
    per = {}
    for q in asked:
        if q[0] not in limit_at and q[5] == 'code 1':
            per[q[0], q[4]] = per.get((q[0], q[4]), 0) + 1
    out['6 cycles of an account without a limit with more approvals than some limit'] = sum(
        v > min(m.auth(a).request_limit for a in limit_at) for v in per.values())
    aside = set()
    for q in asked:                                         # code 2 while limited: the two refusals side by side
        if q[2] and q[5] == 'code 2':
            aside.add((q[0], q[4]))
    out['7 cycles with a refusal for funds that was counted and one at the limit'] = len(aside & {(q[0], q[4]) for q in refused})
    out['codes'] = {c: sum(q[5] == c for q in asked) for c in sorted({q[5] for q in asked})}
    return out


def mutated(recs, k, value=None):
    """The mutation kinds 47 to 53 of section 8.3, each on the first limit that is a target -> records."""
    recs = list(recs)
    is_ = lambda r, c: r[22] == 1 and r[20] == c
    i = next(i for i, r in enumerate(recs) if is_(r, 6) and any(
        is_(q, 2) and u(q, 64, 4) == u(r, 16, 4) for q in recs[:i]))
    r, acc = recs[i], u(recs[i], 16, 4)
    j = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1

    def put(off, b):
        x = bytearray(r)
        x[off:off + len(b)] = b
        return seal(x)
    if k == 47: recs.insert(j, r)
    if k == 48: recs.insert(j, put(24, (u(r, 24, 8) + 1).to_bytes(8, 'little')))
    if k == 49: recs[i] = put(24, value.to_bytes(8, 'little', signed=True))
    if k == 50: recs[i] = put(8, value.to_bytes(8, 'little'))
    if k == 51: recs[i] = put(64 + value, b'\1')
    if k == 52:
        del recs[i]
        recs.insert(next(o for o, q in enumerate(recs) if is_(q, 1) and u(q, 16, 4) == acc), r)
    if k == 53:
        q = max(q for q in range(i) if is_(recs[q], 2) and u(recs[q], 64, 4) == acc)
        recs[j:j] = recs[q:q + 2]
    return recs, acc


def tables(par, recs):
    m, out = Model(**par), []
    for r in recs:
        m.push(r)
        if r[22] == 0xFF:
            out.append(m.table())
    return m, out


def attacks(p):
    recs, par, _ = generate(p)
    m0, t0 = tables(par, recs)
    end = (p['end'] + 1) * DAY * 10**6
    for k, values in ((47, (None,)), (48, (None,)), (49, (0, -1, 65_536, 2**63 - 1, -2**63)),
                      (50, (0, p['start'] * DAY * 10**6 - 86_400 * NS - 1, end, 2**64 - 1)), (51, (0, 63)), (52, (None,)), (53, (None,))):
        for v in values:
            out, acc = mutated(recs, k, v)
            m, t = tables(par, out)
            print('kind', k, '' if v is None else v, 'tables and egress as the base:', t == t0 and m.egress == m0.egress,
                  'dead letters', len(m.dlq), 'limit of the account', m.slot(acc).request_limit, 'was', m0.slot(acc).request_limit,
                  'first barrier that differs', next((e + 1 for e in range(len(t)) if t[e] != t0[e]), None))


def change(p):
    import judge as J
    recs, par, _ = generate(p)
    pool, table = {}, J.Life.table                          # equal tables are kept once: a year has 367 of 415 KB for each run
    J.Life.table = lambda self: (lambda b: pool.setdefault(hashlib.sha256(b).digest(), b))(table(self))
    f = J.FACTS[J.sha(b''.join(recs))] = J.Facts(par, recs)
    due = lambda t, a: f.at(t, 1 + p['accounts'] + a, 56, 1) and f.at(t, 1 + p['accounts'] + a, 58, 2)
    july = next(e for e in f.in_july(f.offered) if any(due(f.tables[e], a) for a in range(p['accounts'])))
    keep = f.offered[0], july, f.offered[-1]
    year = J.build(kw=par, recs=recs, without=tuple('E%d' % e for e in f.offered if e not in keep))
    ok = True
    for what, sets, want in (('beside Z', [J.build(), year], ('passed', True)), ('alone', [year], ('incomplete', False))):
        r = J.report(sets)
        ok &= (r['result'], r['shown_for_a_year']) == want
        print('limits', what, 'changed at', keep, r['result'], r['lines'], 'shown for a year:', r['shown_for_a_year'])
    return ok


if __name__ == '__main__':
    if sys.argv[1:] == ['change']:
        sys.exit(not change(limits))
    for name, p, pin in (('fees', fees, '0782b09435cc908c9a9f7571a103b73a9d5cfe28f823c048ab1add5edcddc14e'),
                         ('expiry', expiry, 'c7bbd2d91f97245376b2799404496aa1afbaa3d3458c4454ce4ae0d5216c7697')):
        recs, _, c = generate(p)
        h = hashlib.sha256(b''.join(recs)).hexdigest()
        print(name, len(recs), 'records', c, h, 'as pinned' if h == pin else 'NOT as pinned')
    for what, n in floor(limits).items():
        print('limits:', what, n)
    recs, *_ = generate(limits)
    v4, *_ = generate({**limits, 'R': 4})
    first = next(i for i, r in enumerate(recs) if r[22] == 1 and r[20] == 6)
    print('limits: records before the first LIMIT_SET', first, 'as at version 4:', recs[:first] == v4[:first])
    none, *_ = generate({**limits, 'limit_permille': 0})
    print('limits: no account limited, stream as at version 4:', none == v4)
    attacks(limits)
