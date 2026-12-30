"""The world generator of world-design.md at rules version 6 in Python, with model A in place of the oracle, to choose and check
the values of the named set `standin` before any code is written.

    python3 standin_world.py            the stream of `limits` is still that of version 5; the stand-in floor of `standin` (section
                                        2.8), the manifest lines of version 6 (6.1), property W21 (7) and the mutation kinds 54 to
                                        64 on it (8.3)

It writes ingress bytes and the version 6 lines of a manifest.  The generator is that of ../mid-year-rule/limit_world.py with
answer times, silences and advices; `limits` at version 5 is made with both and has to give equal bytes."""
import collections
import hashlib
import heapq
import os
import sys
from standin_a import *  # noqa: F401,F403
import limit_world as old
from limit_world import DAY, Draw, attempts, day, dom

STANDIN = dict(timer=2_000, max_amount=20_000, day_sum=50_000, day_count=5, usual=1_000, slow_permille=10, slow=10_000,
               outage_permille=100, outage_s=14_400, advice_s=3_600)
LINES = dict(standin_timer_ms='timer', standin_max_amount='max_amount', standin_day_sum='day_sum', standin_day_count='day_count',
             answer_usual_max_ms='usual', answer_slow_permille='slow_permille', answer_slow_max_ms='slow',
             outage_permille='outage_permille', outage_max_s='outage_s', advice_delay_max_s='advice_s')
standin = {**old.limits, **STANDIN, **dict(
    R=6, accounts=16, start=day('2028-01-01'), end=day('2028-03-15'), P=43_200, N=256, limit_bands=((1, 100_000, 300_000),), cycle_day=(5, 8),
    classes=((1, 700), (1, 1_500)), I=4,
    burst=30, burst_size=(2, 8), uncleared=150, limit_permille=500, limit_range=(12, 40), limit_first=14, limit_spread=28,
    outage_permille=400, outage_s=86_400, slow_permille=30, max_amount=15_000, day_count=2, day_sum=20_000, advice_s=259_200)}


def parameters(p):
    par = dict(A=p['accounts'], START_DAY=p['start'], DAYS=p['end'] + 1 - p['start'], N=p['N'], I=p['I'], R=p['R'], RUN_TAG=1,
               LATE_FEE_FIRST=p.get('first', 3000), LATE_FEE_REPEAT=p.get('repeat', 4100), HOLD_DAYS=p.get('hold', 7))
    if p['R'] >= 6:
        par.update(STANDIN_TIMER_MS=p['timer'], STANDIN_MAX_AMOUNT=p['max_amount'], STANDIN_DAY_SUM=p['day_sum'], STANDIN_DAY_COUNT=p['day_count'])
    return par


def silence(p, issuer, t):
    """The end of the silence that covers the millisecond t, or None. One stretch a day at most, of up to a whole day."""
    ends = []
    for k in (t // DAY - 1, t // DAY):
        r = Draw(p['seed'], 14, issuer, k)
        hit, start, length = r.chance(p['outage_permille']), k * DAY + r.below(DAY), 1000 * (1 + r.below(p['outage_s']))
        if hit and start <= t < start + length:
            ends.append(start + length)
    return max(ends, default=None)


def answer(p, a, t, k, j):
    """-> (answer_ms, the moment from which the issuer can be told)"""
    r = Draw(p['seed'], 15, a, k, j)
    slow = r.chance(p['slow_permille'])
    ms = 1 + r.below(p['slow'] if slow else p['usual'])
    end = silence(p, 1 + a % p['I'], t)
    return (ms, t) if end is None else (NEVER, end)


def generate(p):
    """-> (records, model parameters, counts)"""
    d, s, A, N, v6 = Draw, p['seed'], p['accounts'], p['N'], p['R'] >= 6
    par = parameters(p)
    m = Model(**par)
    C, end = m.C, (p['end'] + 1) * DAY
    cat = [p['categories'][d(s, 4, i).weighted([c[1] for c in p['categories']])] for i in range(p['M'])]

    def sub(i):
        r = d(s, 4, i)
        r.next()
        return r.below(86_400 // p['step']) * p['step'] * 1000
    out, heap, seq, reqs, pays, cycle, payer = [], [], 0, [0] * A, [0] * A, [], []
    n = collections.Counter()

    def push(*recs):
        nonlocal seq
        seq += 1
        for r in recs:
            r = bytearray(r)
            r[0:8] = seq.to_bytes(8, 'little')
            r = seal(r)
            m.push(r)
            out.append(r)
        assert not m.dlq                                    # a well-formed stream has no dead letter

    def later(t, *event):
        if t < end:
            heapq.heappush(heap, (t, *event))
        return t < end
    for a in range(A):
        r = d(s, 1, a)
        _, lo, hi = p['limit_bands'][r.weighted([b[0] for b in p['limit_bands']])]
        lim = lo + p['limit_step'] * r.below((hi - lo) // p['limit_step'] + 1)
        cycle.append(p['cycle_day'][0] + d(s, 2, a).below(p['cycle_day'][1] - p['cycle_day'][0] + 1))
        push(OPENACC(1 + a, lim, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6))
        r = d(s, 10, a)
        payer.append((p['payers'][r.weighted([w for _, w in p['payers']])][0], r.below(p['stop_max'] + 1)))
        mine = attempts(p, a)
        assert len(mine) <= N, 'N'
        for t, _, k, j, bm in mine:
            heapq.heappush(heap, (t, 3, a, k, j, bm))
        r = d(s, 13, a)
        hit, v, dy, ms = (r.chance(p['limit_permille']), r.below(p['limit_range'][1] - p['limit_range'][0] + 1),
                          r.below(p['limit_spread']), r.below(DAY))
        if hit and not later((p['start'] + p['limit_first'] + dy) * DAY + ms, 6, a, p['limit_range'][0] + v, 0, None):
            n['limits_beyond_range'] += 1

    def request(t, a, k, j, bm):
        r = d(s, 6, a, k, j)
        mer = r.below(p['M'])
        mer = mer if bm is None else bm
        code, _, lo, hi = cat[mer]
        x = lo + min(r.below(hi - lo + 1), r.below(hi - lo + 1))
        q = reqs[a]
        reqs[a] += 1
        app, was = m.P0 + a * N + q, len(m.egress)
        kw = dict(issuer=1 + a % p['I'], merchant=mer, mcc=code)
        ms, told = answer(p, a, t, k, j) if v6 else (0, t)
        push(DECIDE(1 + a, app, x, t * 10**6, answer_ms=ms, **kw), RECORD(1 + a, app, x, t * 10**6, answer_ms=ms, **kw))
        n['requests'] += 1
        if len(m.egress) == was:
            return
        n['requests_expected_approved'] += 1
        if v6 and ms > p['timer']:
            if not later(told + 1000 * (1 + d(s, 16, a, k, j).below(p['advice_s'])), 7, app, a, x, (mer, code)):
                n['advices_beyond_range'] += 1
        if d(s, 12, a, k, j).chance(p['uncleared']):
            n['approvals_never_cleared'] += 1
            return
        r = d(s, 8, a, k, j)
        c = (t + 1000 * (1 + r.below(p['prompt_max'])) if r.chance(p['prompt'])
             else t // DAY * DAY + (1 + r.weighted(p['lag'])) * DAY + sub(mer))
        if not later(c, 4, app, a, x, (mer, code)):
            n['clearings_beyond_range'] += 1

    def one(t, rank, *e):
        if rank == 3:
            request(t, *e)
        elif rank in (4, 7):
            app, a, x, (mer, code) = e
            push((CLEAR if rank == 4 else ADVICE)(1 + a, app, x, t * 10**6, issuer=1 + a % p['I'], merchant=mer, mcc=code))
            n['clearings' if rank == 4 else 'advices'] += 1
        elif rank == 5:
            a, _, _, x = e
            push(PAY(1 + a, A, pays[a], x, t * 10**6))
            pays[a] += 1
            n['payments'] += 1
        else:
            push(LIMIT(1 + e[0], e[1], t * 10**6))
            n['limits'] += 1

    def bill(a, closing):                                   # what a cardholder does with a statement: section 4.6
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
            e, nxt = r.below(4), closing + 1
            while dom(nxt) != cycle[a]:
                nxt += 1
            t = ((due + 1) * DAY - 1, (due + 1) * DAY, (nxt + 1) * DAY - 1, (nxt + 1) * DAY)[e]
        else:
            h = r.weighted(p['hours'])
            t = dy * DAY + h * 3_600_000 + r.below(3_600_000)
        for i, v in enumerate([x // 2, x - x // 2] if r.chance(p['split']) and x >= 2 else [x]):
            n['payments_beyond_range'] += not later(t, 5, a, closing, i, v)
    count = seq
    for k, t in enumerate(range(p['start'] * DAY, end + 1, p['P'] * 1000), 1):
        while heap and heap[0][0] < t:
            one(*heapq.heappop(heap))
        tick = TICK(t * 10**6, k)
        m.push(tick)
        out.append(tick)
        if t % DAY == 0:
            cp = CHECKPOINT(1 + t // DAY - p['start'], t * 10**6)
            m.push(cp)
            out.append(cp)
            closed = t // DAY - 1
            for a in range(A):
                if closed >= p['start'] and cycle[a] == dom(closed):
                    bill(a, closed)
    e = bytearray(END())
    e[8:16] = (end * 10**6).to_bytes(8, 'little')
    return out + [seal(e)], par, n


# -- the version 6 lines of a manifest: section 6.1 -----------------------------------------------------------------------
def additions(p, recs, n):
    """The lines that a version 6 manifest adds: [(the line they follow, [lines])]."""
    sixes = sum(r[22] == 1 and r[20] == 7 for r in recs)
    return [('request_limit_spread_days', ['%s = %d' % (k, p[v]) for k, v in LINES.items()]),
            ('records_limit_set', ['records_advice = %d' % sixes]),
            ('limits_beyond_range', ['advices = %d' % n['advices'], 'advices_beyond_range = %d' % n['advices_beyond_range']])]


ACCEPTED = dict(standin_timer_ms=(0, NEVER - 1), standin_max_amount=(0, 99_999_999), standin_day_sum=(0, 99_999_999),
                standin_day_count=(0, 255), answer_usual_max_ms=(1, NEVER - 1), answer_slow_permille=(0, 1000),
                answer_slow_max_ms=(1, NEVER - 1), outage_permille=(0, 1000), outage_max_s=(1, 86_400), advice_delay_max_s=(1, 2_592_000))
COUNTS = 'records_advice', 'advices', 'advices_beyond_range'
FOLLOWS = {'standin_timer_ms': 'request_limit_spread_days', 'records_advice': 'records_limit_set', 'advices': 'limits_beyond_range'}
FOLLOWS.update({b: a for a, b in zip(ACCEPTED, list(ACCEPTED)[1:])}, advices_beyond_range='advices')
OLD = {5: ('request_limit_spread_days', 'records_limit_set', 'limits_beyond_range')}


def read(lines):
    """What the reader says of the version 6 part of a manifest: 'accepted' or the exit code 65.  `lines` is the list of all
    lines from rules_version on; those of the versions before are taken as sound."""
    names, values = zip(*(line.split(' = ') for line in lines))
    if len(set(names)) != len(names):
        return 65
    m, new = dict(zip(names, values)), [*ACCEPTED, *COUNTS]
    if m['rules_version'] != '6':
        return 65 if any(k in m for k in new) else 'accepted'
    for k in new:
        if k not in m or not m[k].isdigit() or m[k] != str(int(m[k])) or names[names.index(k) - 1] != FOLLOWS[k]:
            return 65
        lo, hi = ACCEPTED.get(k, (0, 2**64 - 1))
        if not lo <= int(m[k]) <= hi:
            return 65
    return 'accepted'


# -- property W21: section 7 --------------------------------------------------------------------------------------------
def w21(p, recs):
    """The positions of the records that break W21."""
    late, seen, bad = {}, set(), []
    for i, r in enumerate(recs):
        if r[22] != 1:
            continue
        app = u(r, 68, 4)
        if r[20] == 2 and app not in late:
            late[app] = (u(r, 80, 4) > p['timer'], r[24:32])
        if r[20] == 7:
            if app in seen or app not in late or not late[app][0] or late[app][1] != r[24:32]:
                bad.append(i)
            seen.add(app)
    return bad


# -- property W14 and the payload of a clearing: sections 4.4, 7 and 8.3 --------------------------------------------------
def w14(recs):
    """The positions of the clearings that break W14: amount and payload bytes 0 to 15 are those of the request."""
    asked, seen, bad = {}, set(), []
    for i, r in enumerate(recs):
        if r[22] == 1 and r[20] in (2, 3):
            asked[u(r, 68, 4)] = r
        if r[22] == 1 and r[20] == 4:
            q = asked.get(u(r, 68, 4))
            if q is None or u(q, 8, 8) >= u(r, 8, 8) or q[24:32] != r[24:32] or q[64:80] != r[64:80] or u(r, 68, 4) in seen:
                bad.append(i)
            seen.add(u(r, 68, 4))
    return bad


def clearings(p, recs, par):
    """The payload of a clearing ends with the issuer.  With the whole payload of its request, the answer time included, every
    clearing of a request is a dead letter, and so is the clearing of mutation kind 20.  -> all as it should be"""
    asked = {u(r, 68, 4): r for r in recs if r[22] == 1 and r[20] == 2}
    mine = [r for r in recs if r[22] == 1 and r[20] == 4]
    zero = all(not any(r[80:]) for r in mine)

    def dead(stream):
        m = Model(**par)
        for r in stream:
            m.push(r)
        return [(u(x, 20, 2), u(x, 46, 2)) for x in m.dlq]
    whole = dead(seal(r[:64] + asked[u(r, 68, 4)][64:]) if r[22] == 1 and r[20] == 4 else r for r in recs)
    print('standin: clearings', len(mine), 'zero after the issuer', zero, 'break W14 at', w14(recs),
          'dead letters with the whole payload of the request', len(whole), 'reasons', sorted(set(whole)))
    named, orphans = {u(r, 68, 4) for r in mine}, []
    last = max(i for i, r in enumerate(recs[:-3]) if r[22] == 0xFC)
    targets = [i for i, r in enumerate(recs[:last]) if r[22] == 1 and r[20] == 2 and u(r, 68, 4) not in named]
    for cut in (80, 128):                                   # kind 20 with 16 bytes of the payload and with all of it
        n = 0
        for i in targets[::max(1, len(targets) // 8)]:
            j = next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC)
            r = bytearray(recs[i][:cut] + bytes(128 - cut))
            r[8:16], r[16:20], r[20] = recs[j][8:16], r[68:72], 4
            n += bool(dead([*recs[:j + 1], seal(r), *recs[j + 1:]]))
        orphans.append(n)
    print('standin: kind 20 on', len(targets[::max(1, len(targets) // 8)]), 'of', len(targets), 'requests: dead letters with 16 bytes and with all of the payload', orphans)
    return zero and not w14(recs) and len(whole) == len(mine) and orphans[0] == 0 < orphans[1]


# -- the floor of the set: section 2.8 ------------------------------------------------------------------------------------
def floor(p):
    recs, par, n = generate(p)
    m = Model(**par)
    A, N = p['accounts'], p['N']
    out = {'records': len(recs), **dict(sorted(n.items()))}
    why, sums, seen, found = collections.Counter(), collections.Counter(), collections.Counter(), collections.defaultdict(set)
    asked = {}
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            a, q = divmod(u(r, 68, 4) - m.P0, N)
            s, x = m.auth(a), u(r, 24, 8)
            late = u(r, 80, 4) > p['timer']
            was = s.standin_sum, s.standin_count, s.request_limit, s.cycle_requests, s.open_to_buy - s.holds_window
        got = m.push(r)
        if kind == 2:
            asked[a, q] = got
            seen['late' if late else 'in time'] += 1
            if got == 'code 6':
                found['approved by the network, refused by the issuer had it been asked: the amount exceeds what is left'].update([(a, q)] * (x > was[4]))
                found['a late request counted for a request limit'].update([(a, q)] * (was[3] < was[2] and m.auth(a).cycle_requests == was[3] + 1))
                found['approved by the network at a request limit that is used up'].update([(a, q)] * (was[2] > 0 and was[3] == was[2]))
            if got == 'code 7':
                broken = [k for k, b in (('amount', x > p['max_amount']), ('sum', was[0] + x > p['day_sum']), ('count', was[1] == p['day_count'])) if b]
                why['+'.join(broken)] += 1
            if got == 'code 1' and was[1]:
                found['the issuer answers again on the day of a stand-in approval'].add((a, q))
        if kind == 4:
            q = m.slot(u(r, 16, 4))
            if q.response == 6 and not q.legs & ADVISED:
                found['cleared before the advice'].add(u(r, 16, 4))
        if r[22] == 0xFC:
            for a in range(A):
                if m.auth(a).open_to_buy < 0:
                    found['open-to-buy below 0 after a step'].add((a, u(r, 8, 8)))
        if r[22] == 0xFF:
            for a in range(A):
                assert (m.auth(a).standin_sum, m.auth(a).standin_count) == (0, 0)
                for q in range(N):
                    z = m.approval(a, q)
                    if z.response == 6:
                        found['at a barrier an approval by the network that waits for its advice'].update([(a, q)] * (z.state == 0))
                        found['at a barrier an advised hold'].update([(a, q)] * (z.state == 1))
    out['answers'] = dict(seen)
    out['codes'] = dict(collections.Counter(asked.values()))
    out['why the network declined'] = dict(why)
    end = [m.approval(a, q) for a in range(A) for q in range(N)]
    six = [q for q in end if q.response == 6]
    out['states of approvals by the network'] = dict(sorted(collections.Counter((q.state, q.flags) for q in six).items()))
    out['late fees'] = sum(m.statement(a, c).late_fee > 0 for a in range(A) for c in range(m.C))
    out['accounts with a late fee and an approval by the network that is on a statement'] = sum(
        any(m.statement(a, c).late_fee for c in range(m.C)) and any(m.approval(a, q).response == 6 and m.approval(a, q).posted for q in range(N)) for a in range(A))
    out.update({k: len(v) for k, v in found.items()})
    return out


# -- the mutation kinds 54 to 64: section 8.3 ----------------------------------------------------------------------------
KINDS = {54: 'advice_lost', 55: 'advice_repeated', 56: 'advice_late', 57: 'advice_before_request', 58: 'advice_changed', 59: 'advice_payload_nonzero',
         60: 'advice_bad_timestamp', 61: 'advice_stray', 62: 'answer_legs_differ', 63: 'late_request_answered', 64: 'answered_request_late'}


def mutated(p, recs, k, value=None, pick=0):
    """One mutation on its `pick`-th target -> (records, index of the target, targets there were)."""
    recs = list(recs)
    is_ = lambda r, c: r[22] == 1 and r[20] == c
    decide, clear = {}, {}
    for i, r in enumerate(recs):
        if is_(r, 2): decide[u(r, 68, 4)] = i
        if is_(r, 4): clear[u(r, 68, 4)] = i
    if k <= 61:
        targets = [i for i, r in enumerate(recs) if is_(r, 7) and (k != 56 or clear.get(u(r, 68, 4), -1) > i)
                   and (k != 61 or any(not late(p, recs[q]) and acc(recs[q]) == acc(r) for q in decide.values()))]
    elif k == 62:
        targets = list(decide.values())
    else:
        targets = [i for i in decide.values() if late(p, recs[i]) == (k == 63)]
    if not targets:
        return recs, None, 0
    i = targets[pick % len(targets)]
    r = recs[i]
    tick = lambda i: next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1

    def put(r, off, b):
        x = bytearray(r)
        x[off:off + len(b)] = b
        return seal(x)
    if k == 54: del recs[i]
    if k == 55: recs.insert(tick(i), r)
    if k == 56:
        recs.insert(tick(clear[u(r, 68, 4)]), r)
        del recs[i]
    if k == 57:
        del recs[i]
        recs.insert(decide[u(r, 68, 4)], r)
    if k == 58: recs[i] = put(r, 24, (1 if u(r, 24, 8) != 1 else 2).to_bytes(8, 'little'))
    if k == 59: recs[i] = put(r, 80 + value, b'\1')
    if k == 60: recs[i] = put(r, 8, value.to_bytes(8, 'little'))
    if k == 61:
        to = next(recs[q] for q in decide.values() if not late(p, recs[q]) and acc(recs[q]) == acc(r))
        recs.insert(tick(max(i, decide[u(to, 68, 4)])), put(put(r, 16, to[68:72]), 68, to[68:72]))
    if k == 62: recs[i + 1] = put(recs[i + 1], 80, (0 if u(r, 80, 4) else NEVER).to_bytes(4, 'little'))
    if k in (63, 64):
        ms = (0 if k == 63 else NEVER).to_bytes(4, 'little')
        recs[i + 2:i + 2] = [put(recs[i], 80, ms), put(recs[i + 1], 80, ms)]
    return recs, i, len(targets)


late = lambda p, r: u(r, 80, 4) > p['timer']
acc = lambda r: u(r, 64, 4)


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
    ok = True
    end = (p['end'] + 1) * DAY * 10**6
    for k in KINDS:
        for v in {59: (0, 47), 60: (0, p['start'] * DAY * 10**6 - DAY * 10**6 - 1, end, 2**64 - 1)}.get(k, (None,)):
            same, dead, breaks, total = 0, 0, 0, 0
            for pick in range(8):
                got, i, total = mutated(p, recs, k, v, pick * 7)
                m, t = tables(par, got)
                same += t == t0 and m.egress == m0.egress
                dead += len(m.dlq)
                breaks += bool(w21(p, got))
            print('kind', k, KINDS[k], '' if v is None else v, 'targets', total, 'of 8: as the base', same, 'dead letters', dead, 'break W21', breaks)
    return ok


def main():
    a, b = generate(old.limits)[0], old.generate(old.limits)[0]
    same = [hashlib.sha256(b''.join(x)).hexdigest() for x in (a, b)]
    print('limits at version 5: made as by limit_world.py', same[0] == same[1], same[0])
    recs, par, n = generate(standin)
    for what, v in floor(standin).items():
        print('standin:', what, v)
    print('standin: sha256', hashlib.sha256(b''.join(recs)).hexdigest(), 'breaks W21 at', w21(standin, recs))
    for after, lines in additions(standin, recs, n):
        print('after', after, *lines, sep='\n    ')
    quiet = {**standin, 'outage_permille': 0, 'slow_permille': 0}
    v5 = {**standin, 'R': 5}
    q, v = generate(quiet)[0], generate(v5)[0]
    cut = [seal(r[:80] + bytes(4) + r[84:]) if r[22] == 1 and r[20] in (2, 3) else r for r in q]
    print('no silence and no slow answer: the stream of version 5 but for the answer times', cut == v)
    return clearings(standin, recs, par) and same[0] == same[1] and cut == v and attacks(standin)


if __name__ == '__main__':
    sys.exit(not main())
