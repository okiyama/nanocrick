"""The world generator of world-design.md at rules version 13 (its section 21) in Python, with model A in place of the oracle, to
choose and check the values of the named set `stays` before any code is written.

    python3 kinds_world.py          version 13 without estimates beside version 7 (the set `parts`); the stays floor of `stays`;
                                    the properties W19 and W23 to W32 and the absence of flags on its stream
    python3 kinds_world.py attacks [N [KIND ...]]  the mutation kinds 125 to 135, or those named, on N targets of it
    python3 kinds_world.py year     the greatest number of requests of an account in the set `year` with the default settings

It writes ingress bytes only, no manifest. What versions 1 to 7 bring is taken from ../approval-parts/parts_world.py."""
import collections
import hashlib
import heapq
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_world as v7
from parts_world import DAY, D, put, w
import kinds_a as A
from kinds_a import (CHECKPOINT, CLEARED, END, EST, EXPIRED, EXT, LIMIT, OPEN, OPENACC, PART, PAY, REVERSE, SERVED, TICK, Model,
                     leg, seal, u)

MAX = 99_999_999
KINDS = dict(estimate_days=30, life_days=90, estimate=60, stay=45, extend=200, zero=500, lapse=100, less=700)
plain = {**v7.parts, 'R': 13, **KINDS, 'estimate': 0}
stays = {**v7.parts, 'R': 13, **dict(estimate_days=5, life_days=9, estimate=400, stay=16, extend=400, zero=500, lapse=250, less=500)}


def plan(p, a, k, j, t, T):
    """The extending requests that the merchant of an estimate of time t with its claim at T sends -> ([(time, in time)], claim)"""
    r, E, L = D(p['seed'], 31, a, k, j), p['estimate_days'], p['life_days']
    ends = lambda x: (x // DAY + 1 + E) * DAY
    life, now, out = (t // DAY + 1 + L) * DAY, t, []
    if r.chance(p['extend']):                               # an extension that the merchant does not need yet
        top = min(T, ends(t), life - DAY)
        v = r.next()
        if top - t > 2:
            now = t + 1 + v % (top - t - 1)
            out.append((now, True))
    while T >= min(ends(now), life):
        over = min(ends(now), life)
        late = r.chance(p['lapse']) or over == life
        v = r.next()
        if late:                                            # the hold ends first; the merchant asks anew when it has noticed
            now = over + v % min(2 * DAY, T - over + 1)
            life = (now // DAY + 1 + L) * DAY
        else:
            low = max(now + 1, over - 2 * DAY)
            now = low + v % (over - 1 - low)
        out.append((now, not late))
        T = max(T, now + p['P'] * 1000 if late else now + 1)
    return out, T


def is_estimate(p, a, k, j):
    """-> the days until the claim, or None for a final request"""
    r = D(p['seed'], 30, a, k, j)
    return 1 + r.below(p['stay']) if r.chance(p['estimate']) else None


def generate(p, make=Model):
    """-> (records, model parameters, counts)"""
    s, n_acc, N = p['seed'], p['accounts'], p['N']
    par = dict(A=n_acc, START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=N, I=p['I'], R=p['R'], RUN_TAG=1,
               LATE_FEE_FIRST=p['first'], LATE_FEE_REPEAT=p['repeat'], HOLD_DAYS=p['hold'], ESTIMATE_DAYS=p['estimate_days'],
               ESTIMATE_LIFE_DAYS=p['life_days'])
    m, end = make(**par), (p['end'] + 1) * DAY
    cat = [p['categories'][D(s, 4, i).weighted([c[1] for c in p['categories']])] for i in range(p['M'])]
    out, heap, count, reqs, pays, cycle, payer = [], [], collections.Counter(), [0] * n_acc, [0] * n_acc, [], []

    def push(*recs):
        for r in recs:
            m.push(r)
            out.append(r)
        assert not m.dlq                                    # a well-formed stream has no dead letter

    def number():
        count['messages'] += 1
        return count['messages']

    def submitted(t, a, k, j, mer, days=None):
        """The submission time of a request at t; days: of an estimate, until its claim."""
        if days is None:
            r = D(s, 8, a, k, j)
            if r.chance(p['prompt']):
                return t + 1000 * (1 + r.below(p['prompt_max']))
            days = 1 + r.weighted(p['lag'])
        r = D(s, 4, mer)
        r.next()
        return (t // DAY + days) * DAY + r.below(86_400 // p['step']) * p['step'] * 1000

    def merchant(a, k, j, bm):
        r = D(s, 6, a, k, j)
        mer = r.below(p['M'])
        return r, mer if bm is None else bm
    most = 0
    for a in range(n_acc):
        r = D(s, 1, a)
        _, lo, hi = p['limit_bands'][r.weighted([b[0] for b in p['limit_bands']])]
        limit = lo + p['limit_step'] * r.below((hi - lo) // p['limit_step'] + 1)
        cycle.append(p['cycle_day'][0] + D(s, 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        push(OPENACC(1 + a, limit, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6, seq=number()))
        r = D(s, 10, a)
        payer.append((p['payers'][r.weighted([v for _, v in p['payers']])][0], r.below(p['stop_max'] + 1)))
        requests = 0
        for t, _, k, j, bm in w.attempts(p, a):
            days = is_estimate(p, a, k, j)
            heap.append((t, 3, a, k, j, 0, bm, days))
            requests += 1
            if days is not None and not D(s, 12, a, k, j).chance(p['uncleared']):
                asks, _ = plan(p, a, k, j, t, submitted(t, a, k, j, merchant(a, k, j, bm)[1], days))
                requests += sum(e < end for e, _ in asks)
        most = max(most, requests)
        r = D(s, 13, a)
        hit, v, dy, ms = (r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1),
                          r.below(p['limit_spread']), r.below(DAY))
        t = (p['start'] + p['limit_first'] + dy) * DAY + ms
        if hit and t < end:
            heap.append((t, 6, a, p['limit_range'][0] + v, 0, 0, None, None))
    count['most requests of an account'] = most
    assert most <= N, most
    heapq.heapify(heap)

    def ask(t, a, x, kw, days=None, first=None):
        """Both legs of a request -> (its approval, whether the model approves it)"""
        app, was = m.P0 + a * N + reqs[a], len(m.egress)
        reqs[a] += 1
        n, build = number(), leg if days is None else EST
        push(*((EXT(c, 1 + a, app, x, t * 10**6, first, seq=n, **kw) if first is not None else
                build(c, 1 + a, app, x, t * 10**6, seq=n, **kw)) for c in (2, 3)))
        count['requests'] += 1
        count['approved'] += len(m.egress) > was
        return app, len(m.egress) > was

    def later(e):
        if e[0] < end:
            heapq.heappush(heap, e)
        else:
            count[{3: 'extensions', 4: 'clearings', 7: 'reversals'}[e[1]] + ' beyond the range'] += 1

    def request(t, a, k, j, bm, days):
        r, mer = merchant(a, k, j, bm)
        code, _, lo, hi = cat[mer]
        x = lo + min(r.below(hi - lo + 1), r.below(hi - lo + 1))
        kw = dict(issuer=1 + a % p['I'], merchant=mer, mcc=code)
        app, fine = ask(t, a, x, kw, days)
        if not fine:
            return
        count['estimates'] += days is not None
        if D(s, 12, a, k, j).chance(p['uncleared']):
            count['never cleared'] += 1
            return
        T = submitted(t, a, k, j, mer, days)
        if days is None:
            what, todo = v7.messages(p, a, k, j, x, t, T)
            count[what] += 1
            for q, rank, y, part, more in todo:
                later((q, rank, app, part, a, y, more, kw))
            return
        asks, T = plan(p, a, k, j, t, T)
        r, c = D(s, 31, a, k, j, 1), D(s, 32, a, k, j)
        stay = dict(app=app, a=a, x=x, total=x, kw=kw, taken=0, c=c, r=r, dead=False, name=(k, j), back=c.chance(p['reversal']))
        cut, v, y = c.chance(p['part_split']), c.next(), c.next()
        top = min([T, (t // DAY + 1 + p['estimate_days']) * DAY, (t // DAY + 1 + p['life_days']) * DAY] + [e for e, _ in asks[:1]])
        if cut and not stay['back'] and x > 1 and top - t > 1:
            q, stay['taken'] = t + 1 + v % (top - t - 1), 1 + y % (x - 1)
            later((q, 4, app, 0, a, stay['taken'], 1, kw))
            count['estimates claimed in two parts'] += 1
        for i, (e, soon) in enumerate(asks, 1):
            later((e, 3, a, k, j, i, soon, stay))
        later((T, 7 if stay['back'] else 4, app, 1, a, 0, 0, stay))

    def extend(t, soon, stay):
        """An extending request; a merchant that is refused sends its claim at once, or, when nothing is held any more, none."""
        if stay['dead']:
            return
        r = stay['r']
        y = 0 if r.chance(p['zero']) else 1 + r.below(stay['x'])
        y = y if stay['total'] + y <= MAX else 0
        _, fine = ask(t, stay['a'], y if soon else stay['total'] + y, stay['kw'], 0, (stay['app'] - m.P0) % N)
        count['extensions'] += 1
        if fine:
            stay['total'] += y
            return
        stay['dead'] = True
        count['extensions refused in time' if soon else 'extensions refused after the end'] += 1
        if soon:
            later((t + 1, 7 if stay['back'] else 4, stay['app'], 1, stay['a'], 0, 0, {**stay, 'dead': False}))

    def one(e):
        t, rank = e[:2]
        if rank == 3:
            _, _, a, k, j, i, x, more = e
            extend(t, x, more) if i else request(t, a, k, j, x, more)
        elif rank in (4, 7):
            _, _, app, part, a, y, more, kw = e
            if 'total' in kw:                               # the last message of an estimate
                stay = kw
                if stay['dead']:
                    return
                left, kw = stay['total'] - stay['taken'], stay['kw']
                part = int(stay['taken'] > 0)
                y = left if rank == 7 or not stay['c'].chance(p['less']) else 1 + stay['c'].below(left)
            kw = dict(kw, seq=number())
            push(PART(1 + a, app, y, t * 10**6, part, more, **kw) if rank == 4 else REVERSE(1 + a, app, y, t * 10**6, **kw))
            count['clearings' if rank == 4 else 'reversals'] += 1
        elif rank == 5:
            a, x = e[2], e[5]
            r = bytearray(PAY(1 + a, n_acc, pays[a], x, t * 10**6))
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
        x = min(x, MAX)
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
            for a in range(n_acc):
                if t // DAY - 1 >= p['start'] and cycle[a] == w.dom(t // DAY - 1):
                    bill(a, t // DAY - 1)
    e = bytearray(END())
    e[8:16] = (end * 10**6).to_bytes(8, 'little')
    push(seal(e))
    return out, par, count


def wrong(recs, par):
    """Violations of W19 and W23 to W32 as (position, property), and the approvals with a flag. The stream alone is read."""
    m, day_ns = Model(**par), DAY * 10**6
    P = u(next(r for r in recs if r[22] == 0xFC and u(r, 0, 8) == 2), 8, 8) - m.START_NS
    window = lambda t: (t // P + 1) * P                     # the boundary that ends the window of a time
    up = lambda t: -(-t // day_ns) * day_ns
    asked, bad, tick = {}, [], 0
    for i, r in enumerate(recs):
        m.push(r)
        if r[22] == 0xFC:
            tick = u(r, 8, 8)
        cat, h, x, t = u(r, 20, 2) if r[22] == 1 else 0, u(r, 68, 4), u(r, 24, 8), u(r, 8, 8)
        n = (h - m.P0) % m.N
        if cat == 3:
            kind, s = r[97], window(t)
            if kind < 2:
                q = asked[h] = dict(kind=kind, t=t, first=t, who=r[64:68] + r[72:80], sum=x, parts=[], back=0, shut=False)
                q['life'] = up(s) + par['ESTIMATE_LIFE_DAYS'] * day_ns if kind else 2**63
                q['end'] = min(q['life'], up(s + par['ESTIMATE_DAYS' if kind else 'HOLD_DAYS'] * day_ns))
            else:
                q = asked.get(h - n + u(r, 98, 2))
                if q is None or q['kind'] != 1 or q['who'] != r[64:68] + r[72:80] or q['first'] >= t:
                    bad.append((i, 'W32'))
                    continue
                q['sum'], q['t'] = q['sum'] + x, t
                if tick >= q['end']:                        # the hold is over: this one begins another
                    q['life'] = up(s) + par['ESTIMATE_LIFE_DAYS'] * day_ns
                q['end'] = min(q['life'], up(s + par['ESTIMATE_DAYS'] * day_ns))
        elif cat in (4, 8):
            q, name = asked.get(h), 'W23' if cat == 4 else 'W24'
            if q is None or q['who'] != r[64:68] + r[72:80]:
                bad.append((i, name))
                continue
            if tick >= q['end']:
                bad.append((i, 'W19'))
            left = q['sum'] - sum(q['parts'])
            if cat == 4:
                if t <= q['t'] or r[80] != len(q['parts']) or q['shut'] or not 1 <= x <= left - q['back']:
                    bad.append((i, name))
                q['parts'].append(x)
                q['shut'] |= r[81] == 0
            else:
                if not q['back'] < x <= left:
                    bad.append((i, name))
                q['back'] = max(q['back'], x)
    return bad, sum(m.approval(a, n).flags != 0 for a in range(m.A) for n in range(m.N))


def floor(p):
    recs, par, count = generate(p)
    out, found = dict(count, records=len(recs)), collections.Counter()
    m, day_s = Model(**par), 86_400
    was, asked = {}, {}
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        h = u(r, 68, 4)
        if kind == 3:
            asked[h] = r[97], u(r, 24, 8)
        if kind in (4, 8) and m.slot(h).state == EXPIRED:
            found['8 all taken back under a number that has ended'] += kind == 8
        m.push(r)
        if r[22] != 0xFC:
            continue
        now = m.sec(u(r, 8, 8))
        look = {h: (q.state, q.request_amount, q.settled_s, q.first_day, q.posted) for h in asked for q in [m.slot(h)]}
        for h, (st, x, since, day, po) in look.items():
            st0, x0, since0, day0, po0 = was.get(h, (0, 0, 0, 0, 0))
            q = m.slot(h)
            if st0 == OPEN and st == OPEN and since > since0:
                found['1 joined in the step that would have ended the hold'] += now >= since0 + m.ESTIMATE * day_s and now % day_s == 0
                found['2 renewed by 0'] += x == x0
                found['3 raised'] += x > x0
                found['7 an extension that stood by itself is extended'] += q.legs >> 7
            if st0 == OPEN and st == EXPIRED and q.legs & 64:
                born = day0 or -(-since0 // day_s)
                found['4 ended by the longest life'] += now >= (born + m.LIFE) * day_s and now < since0 + m.ESTIMATE * day_s
            if st == EXPIRED and po > po0 and x > x0 and not q.flags:
                found['5 claimed under the ended number, taken from the new hold'] += 1
            if q.legs & 128 and st0 == 0 and st == OPEN and x < asked[h][1]:
                found['6 the full amount less what was claimed'] += 1
        was = look
    for h, (kind, x) in asked.items():
        q = m.slot(h)
        found['9 claimed above the first amount, no flag'] += kind == 1 and q.posted > x and not q.flags
        found['10 an extension refused for its amount'] += kind == 2 and q.response == 2
        found['11 an extension refused by the request limit'] += kind == 2 and q.response == 5
    out['wrong, flagged'] = wrong(recs, par)
    return out, found


def mutated(recs, par, kind, i):
    """Mutation kind 125 to 135 on the message whose first leg is at i, with a fixed draw -> records, or None when it is no target."""
    recs, r, N, P0 = list(recs), recs[i], par['N'], Model(**par).P0
    cat, h, mark = u(r, 20, 2), u(r, 68, 4), r[97]
    if cat != (4 if kind == 134 else 2):
        return None
    n = (h - P0) % N
    boundary = lambda j: next(j for j in range(j, len(recs)) if recs[j][22] == 0xFC) + 1
    legs = lambda *e: [put(q, *e) for q in recs[i:i + 2]]
    asks = [j for j in range(len(recs)) if recs[j][22] == 1 and u(recs[j], 20, 2) == 2 and
            (u(recs[j], 68, 4) - P0) // N == (h - P0) // N]
    names = lambda j: recs[j][97] == 2 and u(recs[j], 98, 2) == n
    if kind in (125, 126, 127, 128, 129, 135) and mark != 2:
        return None
    if kind == 125:
        j = boundary(i)
        recs[j:j] = recs[i:i + 2]
    if kind == 126:                                          # to directly after the TICK that ends the hold, when it is in time
        first, day = h - n + u(r, 98, 2), 86_400_000_000_000
        ts = [u(recs[j], 8, 8) for j in asks if j < i and (u(recs[j], 68, 4) == first or recs[j][97] == 2 and u(recs[j], 98, 2) == u(r, 98, 2))]
        begun = u(recs[next(j for j in range(asks[0], len(recs)) if recs[j][22] == 0xFC and u(recs[j], 8, 8) > ts[-1])], 8, 8)
        over = -(-(begun + par['ESTIMATE_DAYS'] * day) // day) * day
        j = next((j for j in range(i, len(recs)) if recs[j][22] == 0xFC and u(recs[j], 8, 8) >= over), None)
        if j is None or u(r, 8, 8) >= over or recs[j + 2][22] == 0xFE:
            return None
        two = recs[i:i + 2]
        recs[j + 1:j + 1] = two
        del recs[i:i + 2]
    if kind == 127:
        two = recs[i:i + 2]
        del recs[i:i + 2]
        j = next(j for j in asks if u(recs[j], 68, 4) == h - n + u(r, 98, 2))
        recs[j:j] = two
    if kind == 128:
        recs[i:i + 2] = legs((98, 2, n))
    if kind == 129:                                          # an earlier request of another merchant that extends nothing
        j = next((j for j in reversed(asks) if j < i and recs[j][97] < 2 and u(recs[j], 72, 4) != u(r, 72, 4)), None)
        if j is None:
            return None
        recs[i:i + 2] = legs((98, 2, (u(recs[j], 68, 4) - P0) % N))
    if kind == 130:
        recs[i] = put(r, (97, 1, 3))
    if kind == 131:
        if mark != 1 or not any(names(j) for j in asks):
            return None
        recs[i:i + 2] = legs((97, 1, 0))
    if kind == 132:
        if mark == 2 or n == 0:
            return None
        recs[i:i + 2] = legs((98, 2, n))
    if kind == 133:
        if mark == 2:
            return None
        recs[i:i + 2] = legs((24, 8, 0))
    if kind == 134:
        j = next((j for j in reversed(asks) if j < i and names(j)), None)
        if j is None:
            return None
        recs[i] = put(r, (68, 4, u(recs[j], 68, 4)), (16, 4, u(recs[j], 68, 4)))
    if kind == 135:
        j = boundary(i)
        recs[j:j] = [recs[i + 1]]
        del recs[i + 1]
    return recs


def attacks(p, tries=12, kinds=range(125, 136)):
    """Each mutation on the stream of the target's account alone: accounts share no slot and no rule."""
    whole, par, _ = generate(p)
    streams, bases = {}, {}

    def played(recs):
        m, t = Model(**par), []
        for r in recs:
            m.push(r)
            t += [m.table()] if r[22] == 0xFF else []
        return m, t

    def of(a):
        if a not in streams:
            streams[a] = [r for r in whole if r[22] != 1 or u(r, 16 if u(r, 20, 2) in (1, 6) else 64, 4) == a]
        return streams[a]
    m0 = Model(**par)
    N, P0 = par['N'], m0.P0
    look = lambda m, h: 'state {0.state} flags {0.flags} legs {0.legs}'.format(m.slot(h))
    for kind in kinds:
        seen, n = collections.Counter(), 0
        for r in whole[400:]:
            if r[22] != 1 or u(r, 20, 2) != (4 if kind == 134 else 2):
                continue
            a = u(r, 64, 4)
            recs = of(a)
            i = recs.index(r)
            out = mutated(recs, par, kind, i)
            if out is None:
                continue
            if a not in bases:
                bases[a] = played(recs)
            (m0, t0), (m, t) = bases[a], played(out)
            h, bad = u(r, 68, 4), wrong(out, par)[0]
            first = h - (h - P0) % N + u(r, 98, 2) if r[97] == 2 else h
            seen['breaks ' + '+'.join(sorted({v for _, v in bad})) if bad else 'W19 and W23 to W32 hold'] += 1
            seen['every table as the base'] += t == t0
            seen[f'dead letters {len(m.dlq)}'] += 1
            seen['approvals with a flag'] += sum(m.approval(a, k).flags != 0 for a in range(m.A) for k in range(m.N))
            seen[f'its number: {look(m0, h)} -> {look(m, h)}'] += 1
            seen[f'the first one: {look(m0, first)} -> {look(m, first)}'] += first != h
            n += 1
            if n == tries:
                break
        print('kind', kind, n, 'targets', {k: v for k, v in seen.items() if v}, flush=True)


if __name__ == '__main__':
    if sys.argv[1:2] == ['attacks']:
        n, *kinds = [int(x) for x in sys.argv[2:]] or [12]
        sys.exit(attacks(stays, n, kinds or range(125, 136)))
    if sys.argv[1:] == ['year']:
        p, most = {**v7.year, **KINDS, 'uncleared': 10}, 0
        end = (p['end'] + 1) * DAY
        for a in range(p['accounts']):
            n = 0
            for t, _, k, j, bm in w.attempts(p, a):
                days, n = is_estimate(p, a, k, j), n + 1
                if days is not None and not D(p['seed'], 12, a, k, j).chance(p['uncleared']):
                    n += sum(e < end for e, _ in plan(p, a, k, j, t, (t // DAY + days) * DAY + DAY - 1)[0])
            most = max(most, n)
        print('year: most requests of an account, each claim at the end of its day', most)
        sys.exit()
    a, b = generate(plain)[0], v7.generate(v7.parts)[0]
    print('parts at version 13 without estimates as at version 7:', a == b, len(a), 'records')
    out, found = floor(stays)
    print(*(f'{k}: {v}' for k, v in out.items()), *(f'floor {k}: {v}' for k, v in sorted(found.items())), sep='\n')
    print('sha256', hashlib.sha256(b''.join(generate(stays)[0])).hexdigest())
