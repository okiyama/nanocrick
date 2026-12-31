"""The world generator of world-design.md section 29 at rules version 21 in Python, with model A in place of the oracle, to choose and
check the values of the named set `resolved` before any code is written.

    python3 numbers_world.py         the floor of `resolved` (section 29.2), the manifest lines (29.4), property W40 (29.5), the
                                     mutation kinds 116 to 202 on it (29.6), and what stays put against version 12 (29.3)

The generator is that of ../tokens/tokens_world.py.  Its records are written with drawn numbers and without an account, and a
request that finds no account is left as it is: nobody answers it, and no clearing follows."""
import collections
import functools
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('tokens', 'front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import tokens_world as tw
import numbers_a as A
import evidence_a
from numbers_a import CREDENTIAL, CREDENTIALED, DECIDE, RECORD, asked, make_number, seal, shown, u
fw, Draw, DAY = tw.fw, tw.Draw, tw.DAY
evidence_a.value = functools.lru_cache(100_000)(evidence_a.value)          # every mutated stream asks for the same values again
DIGITS, EARLY = 42, 43                                      # the draw concerns
resolved = {**tw.credentialed, 'R': 21, 'early': 300}
COUNTS = 'requests_unresolved', 'requests_early'             # the first is a line of the manifest


def cls(r):
    return u(r, 32, 8) // 10**14 % 10


class Digits:
    """The number of every account and class: drawn again until it is free."""
    def __init__(self, p):
        self.of, self.again, used, self.I = {}, 0, set(), p['I']
        for a in range(p['accounts']):
            for c in range(4):
                k = 0
                while True:
                    v = make_number(c, 1 + a % p['I'], Draw(p['seed'], DIGITS, a, c, k).below(10**8))
                    if v not in used:
                        break
                    k += 1
                self.again += k
                used.add(v)
                self.of[a, c] = v
        self.used = used


def category(p, merchant):
    """The category that the world gives this merchant (section 4.2)."""
    return p['categories'][Draw(p['seed'], 4, merchant).weighted([c[1] for c in p['categories']])][0]


def generate(p):
    if p['R'] < 21:
        return tw.generate(p)
    count, at, held, of = collections.Counter(dict.fromkeys(tw.COUNTS + COUNTS, 0)), [], tw.holdings(p), Digits(p)
    events = sorted([(t, a, c, 1) for (a, c), (t, *_) in held.items()] + [(h[5], a, c, 2) for (a, c), h in held.items() if h[5] is not None])
    models = []

    def answer(p, a, t, k, j):
        at[:] = a, k, j
        return tw.plain_answer(p, a, t, k, j)

    def which(r):
        """The class of the number that a leg carries, by the draws of version 12."""
        a, k, j = at
        d = Draw(p['seed'], tw.SHOWS, a, k, j)
        use, misuse, w = d.chance(p['use']), d.chance(p['misuse']), d.below(3)
        if misuse:
            return 1 + w
        fits = [c for c in (1, 2, 3) if (a, c) in held and (r[84] in A.FITS[held[a, c][1]] and (held[a, c][1] != 2 or held[a, c][3] == u(r, 72, 4))
                                                            if c < 3 else r[84] in (4, 5, 6))]
        return fits[w % len(fits)] if use and fits else 0

    def carried(r, fake):
        """The leg with its drawn number, and with the value that whoever made it would then have computed."""
        r = r[:32] + of.of[u(r, 64, 4) - 1, which(r)].to_bytes(8, 'little') + r[40:]
        if r[85] & 1 and (not fake or fake[0] == 'changed'):
            like = r[:24] + (u(r, 24, 8) + (1 + fake[1] % 100 if fake else 0)).to_bytes(8, 'little') + r[32:]
            r = r[:88] + evidence_a.value(like) + r[96:]
        return seal(r)

    class Fed(A.Model):
        def __init__(self, **kw):
            super().__init__(**kw)
            self.sent, self.seqs, self.seen = [], 0, None
            models.append(self)

        def put(self, r):
            r = seal(self.seqs.to_bytes(8, 'little') + r[8:])
            self.sent.append(r)
            n = len(self.dlq)
            did = super().push(r)
            if len(self.dlq) > n and u(r, 20, 2) in (2, 3) and u(r, 32, 8) not in self.bound:
                self.dlq.pop()                              # a request that finds no account belongs to a year
                if u(r, 20, 2) == 2:
                    count['requests_unresolved'] += 1
                    fake = u(r, 68, 4) < self.N - 1 and fw.forgery(p, *at)
                    count['forged'] += bool(fake)           # nobody can say whether its value is right
                    count['claimed'] += bool(fake) and fake[0] == 'claim'
            elif len(self.dlq) > n and u(r, 20, 2) in (2, 3) and (fw.forgery(p, *at) or ('claim',))[0] != 'claim':
                self.dlq.pop()                              # so does one that was forged to be refused
            return did

        def push(self, r):
            while events and events[0][0] * 10**6 < u(r, 8, 8):
                t, a, c, what = events.pop(0)
                _, kind, month, mer, limit, _ = held[a, c]
                if what == 1 and Draw(p['seed'], EARLY, a, c).chance(p['early']):
                    self.seqs += 1                          # the number is tried when its issue is still under way
                    count['requests_early'] += 1
                    count['requests_numbered'] += 1
                    app = self.P0 + a * self.N + self.N - 1
                    for leg in DECIDE, RECORD:
                        q = leg(1 + a, app, 100, t * 10**6, issuer=1 + a % p['I'], merchant=mer, mcc=category(p, mer))
                        self.put(asked(shown(seal(q[:32] + of.of[a, c].to_bytes(8, 'little') + q[40:]), 5), self.P0, self.N))
                self.seqs += 1
                v = of.of[a, c]
                self.put(CREDENTIALED(1 + a, v, t * 10**6, kind, month, mer, limit) if what == 1 else CREDENTIALED(1 + a, v, t * 10**6))
                count[tw.COUNTS[what - 1]] += 1
            if r[22] != 1:
                self.sent.append(r)
                return super().push(r)
            if u(r, 0, 8) != self.seen:                     # the next message
                self.seqs, self.seen = self.seqs + 1, u(r, 0, 8)
            kind = u(r, 20, 2)
            if kind == 1:
                r = seal(r[:32] + of.of[u(r, 16, 4) - 1, 0].to_bytes(8, 'little') + r[40:])
            if kind in (2, 3):
                r = carried(r, fw.forgery(p, *at))
                count['requests_numbered'] += kind == 2 and cls(r) > 0
                r = asked(r, self.P0, self.N)
            return self.put(r)
    fw.Model, fw.plain_answer = Fed, answer
    recs, par, n = fw.generate(p)
    n['requests_forged'] -= count.pop('forged', 0)
    n['requests_forged_claimed'] -= count.pop('claimed', 0)
    n['requests'] += count['requests_early']
    n.update(count)
    return models[0].sent + recs[-1:], par, n


def additions(p, n):
    """The lines that a version 21 manifest has beside those of version 12: [(the line they follow, [lines])]."""
    return [('number_misuse_permille', ['early_number_permille = %d' % p['early']]), ('requests_numbered', ['%s = %d' % (k, n[k]) for k in COUNTS[:1]])]


# -- property W40: section 29.5 ---------------------------------------------------------------------------------------------
def w40(p, recs, n):
    bad, places, numbers, legs, lost = set(), {}, {}, {}, 0
    for r in recs:
        if r[22] != 1:
            continue
        kind, v = u(r, 20, 2), u(r, 32, 8)
        if kind in (1, 12):
            a, c = u(r, 16, 4), cls(r)
            if not A.fits(v, (0,) if kind == 1 else (1, 2, 3), 1 + (a - 1) % p['I']):
                bad.add('form')
                continue
            if kind == 1 or r[64] == 1:
                bad.update(['twice'] * ((a, c) in places or v in numbers))
                places.setdefault((a, c), v)
                numbers.setdefault(v, a)
            else:
                bad.update(['end'] * (places.get((a, c)) != v))
        elif kind in (2, 3):
            if u(r, 16, 4) or u(r, 64, 4) or u(r, 68, 4) >= p['N'] or not 9 * 10**15 <= v < 10**16 or not A.fits(v, range(4), v // 10**9 % 10**5):
                bad.add('form')
            if kind == 2:
                legs = {u(r, 0, 8): v}
                lost += v not in numbers
            elif legs.get(u(r, 0, 8)) != v:
                bad.add('legs')
        elif v:
            bad.add('form')
    if lost != n['requests_unresolved']:
        bad.add('number')
    bad.update(['order'] * (not numbered_in_order(p, recs)))
    return sorted(bad)


def early(p, recs, i):
    """Whether the decision leg at i is one that the generator put directly before the issue of its number."""
    q = recs[i + 2] if i + 2 < len(recs) else bytes(128)
    return u(recs[i], 68, 4) == p['N'] - 1 and q[22] == 1 and u(q, 20, 2) == 12 and q[64] == 1 and q[32:40] == recs[i][32:40]


def numbered_in_order(p, recs):
    """W10, as section 29.5 reads it: the request numbers of an account rise from 0 over the requests that find it, and one that is left
    out stands on a request without an account, with a number of the issuer, between the two requests around the gap."""
    m, last, lost = A.Model(**generate(p)[1]), {}, []
    for i, r in enumerate(recs):
        got = m.settles(m.resolve(r)) if r[22] == 1 and u(r, 20, 2) in (1, 12) else None
        if got:
            m.note(*got, i)
        if r[22] != 1 or u(r, 20, 2) != 2:
            continue
        a, n = m.bound.get(u(r, 32, 8)), u(r, 68, 4)
        if a is None:
            lost.append((i, n, u(r, 32, 8) // 10**9 % 10**5))
            continue
        at, was = last.get(a, (-1, -1))
        if n <= was or any(not any(at < j < i and x == g and iss == 1 + (a - 1) % p['I'] for j, x, iss in lost) for g in range(was + 1, n)):
            return False
        last[a] = i, n
    return True


# -- the floor of the set: section 29.2 --------------------------------------------------------------------------------------
def floor(p):
    recs, par, n = generate(p)
    m, found, codes = A.Model(**par), collections.Counter(), collections.Counter()
    made, tried, epoch = {}, {}, 0
    for i, r in enumerate(recs):
        kind, v = (u(r, 20, 2), u(r, 32, 8)) if r[22] == 1 else (0, 0)
        known = v in m.bound
        got = m.push(r)
        if r[22] == 0xFF:
            epoch += 1
        if kind in (1, 12) and v not in made:
            made[v] = epoch
            found['tried before its creation, both behind one commit'] += tried.get(v) == epoch
            found['tried before its creation'] += v in tried
        if kind == 2:
            tried[v] = epoch
            what = 'own number' if cls(r) == 0 else 'virtual card' if cls(r) == 3 else 'token'
            if not known:
                found['finds no account, %s' % what] += 1
                continue
            codes['%s, %s' % (what, got)] += 1
            found['created in the commit interval before or the same'] += epoch - made[v] <= 1
            found['approved, and nothing but the list says whose it is'] += got in ('code 1', 'code 6') and not r[85] & 1
            found['9 because the number has ended'] += got == 'code 9' and A.parts((0, m.auth(m.bound[v] - 1).token_1, m.auth(m.bound[v] - 1).token_2, m.auth(m.bound[v] - 1).card_word)[cls(r)])[1] == 2
    late = [k for k, e in enumerate(sorted(made.values())) if e]
    return {'records': len(recs), **dict(sorted(n.items())), 'dead letters': len(m.dlq), 'barriers': epoch, 'entries': len(m.disk) // 32,
            'entries behind the first commit': len(late), **dict(sorted(codes.items())), **dict(sorted(found.items()))}


# -- the mutation kinds 194 to 202: section 29.6 ------------------------------------------------------------------------------
OLDER = {**tw.KINDS}                                        # 76 to 84, as they are at version 21
KINDS = {194: 'request_number_unknown', 195: 'request_digit_changed', 196: 'request_names_account', 197: 'request_beyond_n', 198: 'request_before_creation',
         199: 'opening_without_number', 200: 'number_given_twice', 201: 'place_given_twice', 202: 'end_of_another_number'}


def other_owner(p, recs, i):
    """The next account of the issuer, the first after the last, whose place of this class nothing before record i has settled."""
    a, c = u(recs[i], 16, 4) - 1, cls(recs[i])
    settled = {u(q, 16, 4) - 1 for q in recs[:i] if q[22] == 1 and u(q, 20, 2) == 12 and cls(q) == c}
    ring = [b for b in range(a % p['I'], p['accounts'], p['I'])]
    at = ring.index(a)
    return next((b for b in ring[at + 1:] + ring[:at] if b not in settled), None)


def targets_of(p, recs, k):
    """The positions of the targets of a kind from 116 to 202."""
    made, asks = set(), []
    for i, r in enumerate(recs):
        if r[22] == 1 and u(r, 20, 2) in (1, 12):
            made.add(u(r, 32, 8))
        if r[22] == 1 and u(r, 20, 2) == 2 and u(r, 32, 8) in made:
            asks.append(i)
    of_kind = lambda *ks: [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) in ks and (u(r, 20, 2) == 1 or r[64] == 1)]
    ends = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 12 and r[64] == 2]
    first = {}
    for i in asks:
        first.setdefault(u(recs[i], 32, 8), i)
    issues = [i for i in of_kind(12)]
    numbered = [i for i in asks if cls(recs[i])]
    found = {**dict.fromkeys(range(76, 81), numbered), **dict.fromkeys(range(81, 85), issues), 85: asks, 86: asks, 87: asks, 88: asks, 89: sorted(first.values()), 90: of_kind(1), 91: issues, 92: issues, 93: ends}[k]
    return [i for i in found if other_owner(p, recs, i) is not None] if k == 200 else found


def mutated(p, recs, k, pick=0, v84=2):
    """One mutation on its `pick`-th target -> (records, targets there were, the target); v84 is the value that kind 124 draws."""
    recs, of = list(recs), Digits(p)
    targets = targets_of(p, recs, k)
    if not targets:
        return recs, 0, None
    i = targets[pick % len(targets)]
    r = recs[i]
    v = u(r, 32, 8)
    free = next(w for w in (make_number(cls(r), v // 10**9 % 10**5, (v // 10 + j) % 10**8) for j in range(1, 10**6)) if w not in of.used)
    put = lambda q, off, b: seal(q[:off] + b + q[off + len(b):])
    num = lambda q, w: put(q, 32, w.to_bytes(8, 'little'))
    acc, c = next(key for key, w in of.of.items() if w == v)

    def other(q, w):
        """The leg with that number, and with a right value when it had one: made for its account, whoever has the number."""
        app = 1 + p['accounts'] * 2 + p['accounts'] * m0.C + acc * p['N'] + u(q, 68, 4)
        inside = lambda x: x[:64] + (1 + acc).to_bytes(4, 'little') + app.to_bytes(4, 'little') + x[72:]
        right = q[85] & 1 and q[88:96] == evidence_a.value(inside(q))
        q = num(q, w)
        return put(q, 88, evidence_a.value(inside(q))) if right else q
    if 76 <= k <= 80:
        m0 = A.Model(**fw.w.parameters(p))
        assert m0.P0 == 1 + p['accounts'] * 2 + p['accounts'] * m0.C
    if k == 116: recs[i:i + 2] = [other(q, v - v % 10 + (v + 1) % 10) for q in recs[i:i + 2]]
    if k == 117: recs[i:i + 2] = [other(q, of.of[acc, 0]) for q in recs[i:i + 2]]
    if k == 118: recs[i:i + 2] = [other(q, 0) for q in recs[i:i + 2]]
    if k == 119: recs[i:i + 2] = [num(q, of.of[acc, 1 + c % 3]) for q in recs[i:i + 2]]
    if k == 120: recs[i + 1] = other(recs[i + 1], 0)
    if k == 121: del recs[i]
    if k == 122: recs.insert(i, r)
    if k == 123: recs.insert(i, CREDENTIALED(1 + acc, v, u(r, 8, 8), seq=u(r, 0, 8)))
    if k == 124:
        recs[i] = put(r, *((64, b'\0'), (64, b'\3'), (65, b'\0'), (66, b'\x80'), (67, b'\1'), (71, b'\1'), (72, b'\1'), (16, (1 + (acc + 1) % p['accounts']).to_bytes(4, 'little')))[v84])
    if k == 194: recs[i:i + 2] = [num(q, free) for q in recs[i:i + 2]]
    if k == 195: recs[i:i + 2] = [num(q, v - v % 10 + (v + 1) % 10) for q in recs[i:i + 2]]
    if k == 196:
        a = next(A.u(q, 16, 4) for q in recs if q[22] == 1 and u(q, 20, 2) in (1, 12) and u(q, 32, 8) == v)
        recs[i:i + 2] = [seal(q[:16] + (a if q[20] == 2 else 0).to_bytes(4, 'little') + q[20:64] + a.to_bytes(4, 'little') + q[68:]) for q in recs[i:i + 2]]
    if k == 197: recs[i:i + 2] = [put(q, 68, p['N'].to_bytes(4, 'little')) for q in recs[i:i + 2]]
    if k == 198:
        where = next(j for j, q in enumerate(recs) if q[22] == 1 and u(q, 20, 2) in (1, 12) and u(q, 32, 8) == v)
        pair = [put(q, 8, recs[where][8:16]) for q in recs[i:i + 2]]
        del recs[i:i + 2]
        recs[where:where] = pair
    if k == 199: recs[i] = num(r, 0)
    if k == 200:                                             # the next account of the issuer has it first
        recs.insert(i, put(r, 16, (1 + other_owner(p, recs, i)).to_bytes(4, 'little')))
    if k == 201: recs.insert(i + 1, num(r, free))
    if k == 202: recs[i] = num(r, free)
    return recs, len(targets), i


def tables(par, recs):
    m, out = A.Model(**par), []
    for r in recs:
        m.push(r)
        if r[22] == 0xFF:
            out.append(m.table())
    return m, out


def attacks(p, kinds=()):
    recs, par, n = generate(p)
    m0, t0 = tables(par, recs)
    ok = True
    for k in kinds or [*OLDER, *KINDS]:
        same = files = 0
        breaks, dead, tries = collections.Counter(), collections.Counter(), 12
        for pick in range(tries):
            new, total, _ = mutated(p, recs, k, pick * 7)
            m, t = tables(par, new)
            same += t == t0
            files += [e[:13] for e in zip(*[iter(m.disk)] * 32)] == [e[:13] for e in zip(*[iter(m0.disk)] * 32)]
            dead[len(m.dlq) - len(m0.dlq)] += 1
            breaks.update(w40(p, new, n) or ['nothing'])
        ok &= total > 0 and (k < 194 or not breaks['nothing'] and (same == files == tries if k > 200 else same < tries))
        print('kind', k, {**OLDER, **KINDS}[k], 'targets', total, 'of', tries, '- tables as the base', same, '- the same numbers in the file', files, '- more dead letters', dict(dead), '- breaks W40', dict(breaks))
    return ok


def older(p):
    """The stream of version 12 where a refused leg is a dead letter."""
    class Taker(A.Closed):
        def push(self, r):
            n, did = len(self.dlq), super().push(r)
            if len(self.dlq) > n and u(r, 20, 2) in (2, 3) and A.result(r) == A.REFUSED:
                self.dlq.pop()
            return did
    keep, A.tokens.Model = A.tokens.Model, Taker
    try:
        return tw.generate(p)[0]
    finally:
        A.tokens.Model = keep


def main():
    p = resolved
    recs, par, n = generate(p)
    for what, v in floor(p).items():
        print('resolved:', what, v)
    print('resolved: sha256', hashlib.sha256(b''.join(recs)).hexdigest(), 'breaks W40:', w40(p, recs, n), '- numbers drawn again', Digits(p).again)
    for after, lines in additions(p, n):
        print('after', after, *lines, sep='\n    ')
    twelve = older({**p, 'R': 12})
    order = [u(r, 0, 8) for r in recs if r[22] == 1]
    m, refused = A.Model(**par), 0
    for r in recs:
        q = m.resolve(r)
        refused += r[22] == 1 and u(r, 20, 2) == 2 and u(q, 16, 4) > 0 and A.result(q) == A.REFUSED
        m.push(r)
    print('refused requests that find their account', refused, 'forged and not only claimed', n['requests_forged'] - n['requests_forged_claimed'])
    print('message numbers without a gap', sorted(set(order)) == list(range(1, max(order) + 1)))
    # what stays put: with every number issued before it is used, the stream is version 12's with other numbers
    q = {**p, 'early': 0, 'use': 0, 'misuse': 0}
    one, two = generate(q)[0], older({**q, 'R': 12})
    bare = lambda r: r[:16] + r[20:32] + r[45:64] + (r[72:88] if u(r, 20, 2) in (2, 3) else r[64:])
    print('without use of numbers: the records of version 12 but for numbers and accounts', len(one) == len(two) and all(bare(a) == bare(b) for a, b in zip(one, two)))
    return not w40(p, recs, n) and attacks(p)


if __name__ == '__main__':
    sys.exit(not main())
