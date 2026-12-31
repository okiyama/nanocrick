"""The world generator of world-design.md section 28 at rules version 20 in Python, with model A in place of the oracle, to choose
and check the values of the named set `limited` before any code is written.

    python3 entry_world.py           the floor of `limited` (section 28.2), the manifest lines (28.4), the mutation kinds 188 to 193 on
                                     it (28.6), the two older kinds that reach what a well-formed stream does not (28.5), and what stays put when the settings change (28.3)

The generator is that of ../tokens/tokens_world.py, loaded a second time under a name of its own.  Three things are exchanged: the list
of attempts gains those of a thief, the forgery of such an attempt is always a claim, and it carries no number."""
import collections
import hashlib
import importlib.util
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import evidence_a
import entry_a as A
from entry_a import CARD, CLAIMED, MARK, NEVER, PROVEN, cost, number, parts, result, seal, u
spec = importlib.util.spec_from_file_location('world_of_version_20', os.path.join(HERE, '..', 'tokens', 'tokens_world.py'))
tw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tw)
fw, w = tw.fw, tw.fw.w
Draw, DAY = tw.Draw, 86_400_000
THEFT, TRIES = 40, 41                                       # the draw concerns
FIRST_TRY = 1_000                                           # the candidate number of a thief's first attempt, above every other

ENTRY = dict(swiped=50_000, keyed_top=20_000, on_file_top=100_000, online_top=50_000, points=100, stolen=5, stolen_large=300, stolen_max=40, stolen_gap=300, factor=10)
RUN = dict(entry_max_swiped='swiped', entry_max_keyed='keyed_top', entry_max_on_file='on_file_top', entry_max_online='online_top', entry_points='points')
LINES = dict(stolen_permille='stolen', stolen_large_permille='stolen_large', stolen_requests_max='stolen_max', stolen_gap_max_s='stolen_gap', reusable_limit_factor='factor')
limited = {**tw.credentialed, **ENTRY, **dict(R=20, hold=5, swiped=8_000, keyed_top=4_000, on_file_top=7_000, online_top=9_000, points=9, stolen=500, stolen_large=500, factor=1,
                                       uncleared=300, misuse=100, ended=100, use=700)}
plain = dict(attempts=w.attempts, forgery=fw.forgery, parameters=w.parameters, holdings=tw.holdings)


def parameters(p):
    par = plain['parameters']({**p, 'R': min(p['R'], 12)})
    if p['R'] >= 20:
        par.update(R=20, **{k.upper(): p[v] for k, v in RUN.items()})
    return par


def theft(p, a):
    """-> None, or (the millisecond of the first attempt, whether the amounts are large, how many attempts)"""
    r = Draw(p['seed'], THEFT, a)
    hit, at, large, many = r.chance(p['stolen']), r.below((p['end'] + 1 - p['start']) * DAY), r.chance(p['stolen_large']), 1 + r.below(p['stolen_max'])
    return (p['start'] * DAY + at, large, many) if hit else None


def generate(p):
    if p['hold'] < len(p['lag']):                           # as world::generate refuses it
        raise ValueError('hold_days = %d is below the number of clearing_lag_weights, %d' % (p['hold'], len(p['lag'])))
    tries, stolen = set(), p['R'] >= 20

    class Thief(Draw):
        """The draws of a request.  Of a thief's: the least or the greatest amount of the merchant's category, and no number."""
        def __init__(self, seed, *key):
            super().__init__(seed, *key)
            self.end = None
            if stolen and len(key) == 4 and key[3] >= FIRST_TRY:
                if key[0] == 6:
                    self.end, self.calls = theft(p, key[1])[1], 0
                if key[0] == tw.SHOWS:
                    self.end = -1

        def below(self, n):
            v = super().below(n)
            if self.end == -1:
                return n - 1                                # no draw of 1,000 hits: it carries no number
            if self.end is not None:
                self.calls += 1
                if self.calls > 1:
                    return n - 1 if self.end else 0
            return v

    def attempts(p, a):
        out, got = plain['attempts'](p, a), theft(p, a) if stolen else None
        if got:
            t, _, many = got
            for i in range(many):
                r = Draw(p['seed'], TRIES, a, i)
                mer, gap = r.below(p['M']), 1 + r.below(p['stolen_gap'])
                t += 1000 * gap if i else 0
                if t < (p['end'] + 1) * DAY:
                    out.append((t, a, t // DAY, FIRST_TRY + i, mer))
                    tries.add((a, i))
        return out

    def forgery(p, a, k, j):
        return ('claim', 0) if j >= FIRST_TRY else plain['forgery'](p, a, k, j)

    def holdings(p):                                        # the merchant of a number is one of the cardholder's
        fw.plain_attempts = plain['attempts']
        try:
            return {(a, c): (*h[:4], h[4] // 10 * p.get('factor', 10) if c == 3 and h[1] in (4, 6) else h[4], h[5]) for (a, c), h in plain['holdings'](p).items()}
        finally:
            fw.plain_attempts = attempts
    tw.holdings = holdings
    fw.plain_attempts, fw.forgery, w.parameters, w.Draw, tw.Draw, tw.A.Model = attempts, forgery, parameters, Thief, Thief, A.Model
    try:
        recs, par, n = tw.generate(p)
    finally:
        tw.holdings = plain['holdings']
        fw.plain_attempts, fw.forgery, w.parameters, w.Draw, tw.Draw, tw.A.Model = plain['attempts'], plain['forgery'], plain['parameters'], Draw, Draw, twelve_model
    n['requests_stolen'] = len(tries)
    return recs, par, n


twelve_model = tw.A.Model


def additions(p, n):
    """The lines that a version 20 manifest has beside those of version 12: [(the line they follow, [lines])]."""
    return [('standin_day_count', ['%s = %d' % (k, p[v]) for k, v in RUN.items()]),
            ('number_misuse_permille', ['%s = %d' % (k, p[v]) for k, v in LINES.items()]),
            ('requests_numbered', ['requests_stolen = %d' % n['requests_stolen']])]


def thieves(p, recs):
    """The approval slots of the thieves' requests, found by their times and merchants."""
    want = collections.Counter()
    for a in range(p['accounts']):
        got = theft(p, a)
        t = got and got[0]
        for i in range(got[2] if got else 0):
            r = Draw(p['seed'], TRIES, a, i)
            mer, gap = r.below(p['M']), 1 + r.below(p['stolen_gap'])
            t += 1000 * gap if i else 0
            want[a + 1, t, mer] += 1
    return {u(r, 68, 4) for r in recs if r[22] == 1 and u(r, 20, 2) == 2 and result(r) == CLAIMED and want[u(r, 64, 4), u(r, 8, 8) // 10**6, u(r, 72, 4)]}


# -- the floor of the set: section 28.2 --------------------------------------------------------------------------------------
def floor(p):
    recs, par, n = generate(p)
    m = A.Model(**par)
    stolen = thieves(p, recs)
    found, codes, given = collections.Counter(), collections.Counter(), collections.Counter()
    shut, blocked = {}, set()                               # accounts whose points refused a request, with the cycle; those approved again
    under = set()                                           # the approvals by the virtual card
    never = {}                                              # by account, what the card would have left if nothing came back
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 12 and r[64] == 1 and u(r, 32, 8) // 10**14 % 10 == CARD:
            never.setdefault(u(r, 16, 4) - 1, u(r, 24, 8))
        if kind == 2:
            a, q = divmod(u(r, 68, 4) - m.P0, m.N)
            s, x, late, res, c = m.auth(a), u(r, 24, 8), u(r, 80, 4) > p['timer'], result(r), m.cls(r)
            free = s.request_limit == 0 or s.cycle_requests < s.request_limit and q >= s.limit_next
            left, points, nxt, rest, cyc = s.open_to_buy - s.holds_window, s.entry_points, s.network_next, s.card_left, m.ledger(a).cycles_closed
            _, state, _, lock = parts(s.card_word)
            card_ok = c != CARD or x <= rest and (parts(s.card_word)[0] < 6 or lock == u(r, 72, 4))
            top = m.CEILING.get(r[84], 0) if res == CLAIMED else 0
            above, spent, over = bool(top) and x > top, points + cost(x) > m.POINTS, q < nxt
        before = [(m.auth(a).card_left, m.auth(a).entry_points) for a in range(m.A)] if r[22] == 0xFC else ()
        if kind == 3 and m.cls(r) == CARD:
            under.add(u(r, 16, 4))
        marked = [(q, q.state) for q in map(m.slot, sorted(under))] if r[22] == 0xFC else ()
        got = m.push(r)
        for a, (left0, points0) in enumerate(before):
            found['points come back at a close'] += points0 > 0 == m.auth(a).entry_points
            given['a step gives back'] += m.auth(a).card_left > left0
            given['a step takes more'] += m.auth(a).card_left < left0
        for q, state0 in marked:
            given['marked, %d to %d' % (state0, q.state)] += q.state != state0
        if kind != 2:
            continue
        codes[got] += 1
        who = 'a thief' if u(r, 68, 4) in stolen else 'another'
        if got == 'code 11':
            rest_ok = free and left >= x and card_ok
            if above and not spent and not over:
                found['the ceiling alone, mode %d' % r[84]] += rest_ok
            if spent and not above and not over:
                found['the points alone, %s' % who] += rest_ok
                shut.setdefault((a, cyc), q)
        if res == CLAIMED and not late:
            if got in ('code 2', 'code 5', 'code 10', 'code 9') and m.auth(a).entry_points > points:
                found['points used, and then %s' % got] += 1
            if got == 'code 1' and any(b == a and k < cyc for b, k in shut):
                found['approved after the close, on an account whose points had refused one'] += 1
        if got == 'code 1' and res == PROVEN:
            found['proven and approved where the points refused one before, in one cycle'] += (a, cyc) in shut
            found['proven and approved above every ceiling'] += x > max(m.CEILING.values())
        if got == 'code 6' and res == CLAIMED:
            found['the network approves above the ceiling'] += above
            found['the network approves with the points used up'] += spent
        if got == 'code 1' and c == CARD:
            found['approved by a virtual card only because something came back'] += x > never.get(a, 0)
            never[a] = never.get(a, 0) - x
    found['clearings behind the end of their hold'] = len(recs) and sum(1 for i, end, _ in terms(p, recs) if end is not None and i > end)
    found['requests out of reach'] = codes['dropped']
    ends = collections.Counter((q.state, q.flags) for a in range(m.A) for i in range(m.N) for q in (m.approval(a, i),) if q.presentation & MARK)
    return {'records': len(recs), 'ingress sha256': hashlib.sha256(b''.join(recs)).hexdigest(), **dict(sorted(n.items())), 'codes': dict(sorted(codes.items())),
            **dict(sorted(found.items())), **dict(sorted(given.items())), 'marked approvals at the end, state and flags': dict(sorted(ends.items()))}


def terms(p, recs):
    """By clearing: its place, that of the TICK at which its hold ends (W19), and whether that is the last one."""
    ticks, asked = [(i, u(r, 8, 8)) for i, r in enumerate(recs) if r[22] == 0xFC], {}
    for i, r in enumerate(recs):
        if r[22] == 1 and u(r, 20, 2) == 2:
            asked.setdefault(u(r, 68, 4), i)
        if r[22] == 1 and u(r, 20, 2) == 4:
            later = [(z, t) for z, t in ticks if z > asked[u(r, 68, 4)]]
            end = next((z for z, t in later if t % (DAY * 10**6) == 0 and t >= later[0][1] + p['hold'] * DAY * 10**6), None)
            yield i, end, end == ticks[-1][0]


def reach(p, tries=12):
    """What kind 46 and kind 18 bring: a charge after the end of a hold, and a number out of reach. Each target is tried alone."""
    recs, par, _ = generate(p)
    m = A.Model(**par)
    for r in recs:
        m.push(r)
    marked = {m.P0 + a * m.N + n for a in range(m.A) for n in range(m.N) if m.approval(a, n).presentation & MARK}
    late = [(i, end) for i, end, last in terms(p, recs) if end is not None and not last]
    hits = [(i, end) for i, end in late if u(recs[i], 68, 4) in marked]
    lower = []
    for i, end in hits[:tries]:
        x, got = A.Model(**par), 0
        for r in recs[:i] + recs[i + 1:end + 1] + [recs[i]] + recs[end + 1:]:
            was = x.auth(u(recs[i], 64, 4) - 1).card_left if r[22] == 0xFC else 0
            x.push(r)
            got |= r[22] == 0xFC and x.auth(u(recs[i], 64, 4) - 1).card_left < was
        lower.append((bool(x.slot(u(recs[i], 68, 4)).flags & 4), got))
    print('kind 46 clearing_after_expiry: targets', len(late), 'of them marked', len(hits), '; tried', len(lower), '- flag AFTER_END and a step that lowers the amount left', sum(map(all, lower)))
    asks = [r for r in recs if r[22] == 1 and u(r, 20, 2) == 2 and (u(r, 68, 4) - m.P0) % m.N + 31 < m.N]
    print('kind 18 request_number_beyond_log: targets', len(asks), 'of them claimed', sum(result(r) == CLAIMED for r in asks))
    assert hits and all(map(all, lower))
    return len(late), len(hits), len(asks), sum(result(r) == CLAIMED for r in asks)


# -- the mutation kinds 188 to 193: section 28.5 ------------------------------------------------------------------------------
KINDS = {188: 'claimed_at_ceiling', 189: 'claimed_above_ceiling', 190: 'claimed_flood', 191: 'request_numbers_exchanged', 192: 'clearing_below_approval',
         193: 'record_leg_by_virtual_card'}
FLOOD = 16


def put(r, off, b):
    r = bytearray(r)
    r[off:off + len(b)] = b
    if r[85] & 1 and u(bytes(r), 20, 2) in (2, 3):
        r[88:96] = evidence_a.value(bytes(r))
    return seal(bytes(r))


def mutated(p, recs, k, pick=0, v=0):
    """One mutation on its `pick`-th target -> (records, targets there were)."""
    recs, par = list(recs), parameters(p)
    m = A.Model(**par)
    top = {3: p['swiped'], 4: p['keyed_top'], 5: p['on_file_top'], 6: p['online_top']}
    asks = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 2]
    claims = [i for i in asks if result(recs[i]) == CLAIMED and u(recs[i], 80, 4) <= p['timer']]
    clear = {u(r, 68, 4): i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 4}
    after = {}                                              # by request, the account's next one
    last = {}
    for i in asks:
        a = u(recs[i], 64, 4)
        if a in last:
            after[last[a]] = i
        last[a] = i
    targets = {188: [i for i in claims if top[recs[i][84]]], 189: [i for i in claims if 0 < top[recs[i][84]] < 99_999_999],
               190: [i for i in claims if (u(recs[i], 68, 4) - m.P0) % m.N + FLOOD < m.N], 191: [i for i in claims if i in after],
               192: [i for i in clear.values() if u(recs[i], 24, 8) > 1], 193: [i for i in asks if not u(recs[i], 32, 8)]}[k]
    if not targets:
        return recs, 0
    i = targets[pick % len(targets)]
    r = recs[i]
    if k in (188, 189):
        for z in (i, i + 1, clear.get(u(r, 68, 4))):
            if z is not None:
                recs[z] = put(recs[z], 24, (top[r[84]] + k - 188).to_bytes(8, 'little'))
    if k == 190:
        recs[i + 2:i + 2] = [put(put(put(r, 68, (u(r, 68, 4) + 1 + z).to_bytes(4, 'little')), 24, (1).to_bytes(8, 'little')), 32, bytes(8)) for z in range(FLOOD)]
    if k == 191:
        x = after[i]
        one, two = u(r, 68, 4), u(recs[x], 68, 4)
        for z, app in ((i, two), (i + 1, two), (x, one), (x + 1, one)):
            q = recs[z]
            if u(q, 20, 2) == 3:
                q = put(q, 16, app.to_bytes(4, 'little'))
            recs[z] = put(q, 68, app.to_bytes(4, 'little'))
    if k == 192:
        recs[i] = seal(r[:24] + (1 + v % (u(r, 24, 8) - 1)).to_bytes(8, 'little') + r[32:])
    if k == 193:
        recs[i + 1] = put(recs[i + 1], 32, number(u(r, 64, 4) - 1, CARD, p['I']).to_bytes(8, 'little'))
    return recs, len(targets)


def attacks(p, tries=8):
    recs, par, n = generate(p)
    base = tw_tables(par, recs)
    ok = True
    for k, name in KINDS.items():
        same = dead = total = 0
        more = collections.Counter()
        for pick in range(tries):
            new, total = mutated(p, recs, k, pick * 37, pick * 7919)
            m, t, c = tw_tables(par, new)
            same += t == base[1]
            dead += len(m.dlq) - len(base[0].dlq)           # the refused legs of the base are dead letters there too
            more['another number of code 11'] += c['code 11'] != base[2]['code 11']
            more['W31 or W28 broken'] += bool(tw.w31(p, new, n) or fw.w28(p, new, n))
        print('kind', k, name, 'targets', total, 'of', tries, '- tables as the base', same, 'dead letters more', dead, dict(more))
        ok &= total > 0 and same < tries and not dead
    return ok


def tw_tables(par, recs):
    m, out, codes = A.Model(**par), [], collections.Counter()
    for r in recs:
        codes[m.push(r)] += r[22] == 1 and u(r, 20, 2) == 2
        if r[22] == 0xFF:
            out.append(m.table())
    return m, out, codes


def main():
    p = limited
    recs, par, n = generate(p)
    for what, v in floor(p).items():
        print('limited:', what, v)
    print('limited: breaks W31', tw.w31(p, recs, n), 'W28', fw.w28(p, recs, n))
    for after, lines in additions(p, n):
        print('after', after, *lines, sep='\n    ')
    off = dict(swiped=0, keyed_top=0, on_file_top=0, online_top=0, points=0, stolen=0, virtual=0, misuse=0)
    same = generate({**p, **off})[0] == tw.generate({**p, **off, 'R': 12})[0]
    print('no theft, no limit and no virtual card: the stream of version 12', same)
    first = hashlib.sha256(b''.join(tw.generate(tw.credentialed)[0])).hexdigest() == hashlib.sha256(b''.join(generate(tw.credentialed)[0])).hexdigest()
    print('`credentialed` at version 12 as by tokens_world.py', first)
    mine = lambda rs, st: [(u(r, 8, 8), u(r, 64, 4), u(r, 24, 8), u(r, 72, 4), r[84:88], u(r, 80, 4)) for r in rs if r[22] == 1 and u(r, 20, 2) == 2 and u(r, 68, 4) not in st]
    calm = {**p, 'stolen': 0}
    held = mine(recs, thieves(p, recs)) == mine(generate(calm)[0], set())
    print('without the thieves every other request is where it was, with its merchant, amount, entry and answer time', held)
    return same and first and held and reach(p) and attacks(p)


if __name__ == '__main__':
    sys.exit(not main())
