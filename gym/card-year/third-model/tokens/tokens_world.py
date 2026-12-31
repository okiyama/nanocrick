"""The world generator of world-design.md section 20 at rules version 12 in Python, with model A in place of the oracle, to choose
and check the values of the named set `credentialed` before any code is written.

    python3 tokens_world.py          the floor of `credentialed` (section 20.2), the manifest lines (20.4), property W31 (20.5), the
                                     mutation kinds 116 to 124 on it (20.6), and what stays put when the settings change (20.3)

The generator is that of ../front-of-path/front_world.py, loaded a second time under a name of its own.  In place of the model it
is given one that puts the CREDENTIAL records and the numbers into the stream before it plays a record. Nothing of versions 7 to 9 is
in it: `credentialed` has the settings of `presented`, with which nothing of them happens."""
import collections
import hashlib
import importlib.util
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('front-of-path', 'stand-in', 'mid-year-rule', 'approval-life')]
import evidence_a
import tokens_a as A
from tokens_a import CREDENTIAL, MOST, number, parts, result, seal, u
from standin_a import DAY_NS
from model_a import date
spec = importlib.util.spec_from_file_location('world_of_version_12', os.path.join(HERE, '..', 'front-of-path', 'front_world.py'))
fw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fw)
Draw, DAY, plain_answer = fw.Draw, 86_400_000, fw.plain_answer
HOLDS, SHOWS = 28, 29                                       # the draw concerns
SPAN = 300                                                  # limits of a virtual card, in dollars, or in ten dollars

TOKENS = dict(wallet=600, second=400, virtual=200, spread=28, ended=50, use=700, misuse=10)
LINES = dict(wallet_permille='wallet', second_token_permille='second', virtual_card_permille='virtual', credential_spread_days='spread',
             credential_ended_permille='ended', number_use_permille='use', number_misuse_permille='misuse')
credentialed = {**fw.presented, **TOKENS, **dict(R=12, wallet=900, second=900, virtual=900, spread=20, ended=300, use=800, misuse=200, forged=100, on_file=400, M=8)}
OTHER = dict(merchants='M', on_file_permille='on_file')    # what else differs from `presented`, beside forged_permille
COUNTS = 'credentials_issued', 'credentials_ended', 'requests_numbered'


def way(p, a, k, j, mer):
    """The entry mode of an attempt, whoever makes it."""
    fake, net = fw.forgery(p, a, k, j), fw.online(p, mer)
    if fake:
        return {'claim': 6 if net else 3, 'contradiction': 5 if net else 3}.get(fake[0], 6 if net else 1)
    got = fw.presentation(p, mer, a, k, j)
    return got and got[0]


def shop(p, a, modes):
    """The merchant of the account's first attempt with one of these entry modes, or None."""
    for _, _, k, j, bm in fw.plain_attempts(p, a):
        mer = fw.merchant_of(p, a, k, j, bm)
        if way(p, a, k, j, mer) in modes:
            return mer
    return None


def holdings(p):
    """-> {(account, class): (time, kind, last month, merchant, limit, the time of its end or None)}"""
    out, first, last = {}, date(p['start']), date(p['end'])
    months = (last.year - first.year) * 12 + last.month - first.month + 1
    for a in range(p['accounts']):
        for c, share in ((1, 'wallet'), (2, 'second'), (3, 'virtual')):
            r = Draw(p['seed'], HOLDS, a, c)
            hit, at, kind, month, limit, over, gone = (r.chance(p[share]), r.below(p['spread'] * DAY), r.below(4), r.below(months + 1),
                                                       100 * (1 + r.below(SPAN)), r.chance(p['ended']), r.below((p['end'] + 1 - p['start']) * DAY))
            if not hit:
                continue
            kind = 1 if c == 1 else 2 + kind % 2 if c == 2 else 4 + kind
            limit *= 10 if kind in (4, 6) else 1            # a card for more than one purchase
            mer = shop(p, a, (5,) if c == 2 else (4, 5, 6)) if kind in (2, 6, 7) else 0
            if mer is None:                                 # nowhere to use it: the kind without a merchant
                kind, mer = {2: 3, 6: 4, 7: 5}[kind], 0
            t = p['start'] * DAY + at
            if t < (p['end'] + 1) * DAY:
                out[a, c] = t, kind, month, mer, limit if c == 3 else MOST, p['start'] * DAY + gone if over and gone > at else None
    return out


class Refusing(A.Model):
    """The model that a generator of a lower version asks: without the dead letters of legs that are meant to be refused."""
    def push(self, r):
        k, got = len(self.dlq), super().push(r)
        if len(self.dlq) > k and r[22] == 1 and u(r, 20, 2) in (2, 3) and result(r) == A.REFUSED:
            del self.dlq[k:]
        return got


def generate(p):
    if p['R'] < 12:
        fw.Model, fw.Taker, fw.plain_answer = Refusing, Refusing, plain_answer
        return fw.generate(p)
    count, at, held = collections.Counter(dict.fromkeys(COUNTS, 0)), [], holdings(p)
    events = sorted([(t, a, c, 1) for (a, c), (t, *_) in held.items()] + [(h[5], a, c, 2) for (a, c), h in held.items() if h[5] is not None])
    models = []

    def answer(p, a, t, k, j):
        at[:] = a, k, j
        return plain_answer(p, a, t, k, j)

    def shown(r):
        """The class of the number that a leg carries."""
        a, k, j = at
        d = Draw(p['seed'], SHOWS, a, k, j)
        use, misuse, which = d.chance(p['use']), d.chance(p['misuse']), d.below(3)
        if misuse:
            return 1 + which
        fits = [c for c in (1, 2, 3) if (a, c) in held and (r[84] in A.FITS[held[a, c][1]] and (held[a, c][1] != 2 or held[a, c][3] == u(r, 72, 4))
                                                            if c < 3 else r[84] in (4, 5, 6))]
        return fits[which % len(fits)] if use and fits else 0

    class Fed(A.Model):
        def __init__(self, **kw):
            super().__init__(**kw)
            self.sent, self.seqs, self.seen = [], 0, None
            models.append(self)

        def put(self, r):
            r = seal(self.seqs.to_bytes(8, 'little') + r[8:])
            self.sent.append(r)
            k, got = len(self.dlq), super().push(r)
            if len(self.dlq) > k and u(r, 20, 2) in (2, 3) and result(r) == A.REFUSED:
                del self.dlq[k:]                            # it is meant to be refused; the generator stops at every other dead letter
            return got

        def push(self, r):
            while events and events[0][0] * 10**6 < u(r, 8, 8):
                t, a, c, what = events.pop(0)
                self.seqs += 1
                _, kind, month, mer, limit, _ = held[a, c]
                self.put(CREDENTIAL(1 + a, c, t * 10**6, kind, month, mer, limit, I=p['I']) if what == 1 else CREDENTIAL(1 + a, c, t * 10**6, I=p['I']))
                count[COUNTS[what - 1]] += 1
            if r[22] != 1:
                self.sent.append(r)
                return super().push(r)
            if u(r, 0, 8) != self.seen:                     # the next message
                self.seqs, self.seen = self.seqs + 1, u(r, 0, 8)
            kind = u(r, 20, 2)
            c = shown(r) if kind in (2, 3) else 0
            if c:
                count['requests_numbered'] += kind == 2
                r = numbered(p, r, c, fw.forgery(p, *at))
            return self.put(r)
    fw.Model = fw.Taker = Fed                               # Taker: the name under which later trees ask it
    fw.plain_answer = answer
    recs, par, n = fw.generate(p)
    out = models[0].sent
    n.update(count)
    return out + recs[-1:], par, n


def numbered(p, r, c, fake=None):
    """The leg with that number, and with the value that whoever made it would then have computed."""
    r = r[:32] + number(u(r, 64, 4) - 1, c, p['I']).to_bytes(8, 'little') + r[40:]
    if r[85] & 1 and (not fake or fake[0] == 'changed'):
        like = r[:24] + (u(r, 24, 8) + (1 + fake[1] % 100 if fake else 0)).to_bytes(8, 'little') + r[32:]
        r = r[:88] + evidence_a.value(like) + r[96:]
    return seal(r)


# -- the version 12 lines of a manifest: section 20.4 -----------------------------------------------------------------------
def additions(p, n):
    """The lines that a version 12 manifest has beside those of version 10: [(the line they follow, [lines])]."""
    return [('forged_claim_permille', ['%s = %d' % (k, p[v]) for k, v in LINES.items()]),
            ('records_refund', ['records_credential = %d' % (n['credentials_issued'] + n['credentials_ended'])]),
            ('requests_forged_claimed', ['%s = %d' % (k, n[k]) for k in COUNTS])]


# -- property W31: section 20.5 ---------------------------------------------------------------------------------------------
def w31(p, recs, n):
    bad, issued, ended, shown, legs = set(), set(), set(), 0, {}
    for r in recs:
        if r[22] != 1:
            continue
        kind, v = u(r, 20, 2), u(r, 32, 8)
        if kind == 12:
            a, c = u(r, 16, 4) - 1, v // 10**14 % 10
            if not A.Model(**fw.w.parameters({**p, 'R': 12})).credential_ok(r):
                bad.add('form')
            elif r[64] == 1:
                bad.update(['issue'] * ((a, c) in issued or (a, c) in ended))
                issued.add((a, c))
            else:
                bad.update(['end'] * ((a, c) in ended or (a, c) not in issued))
                ended.add((a, c))
        elif kind in (2, 3):
            if v and v not in [number(u(r, 64, 4) - 1, c, p['I']) for c in (1, 2, 3)]:
                bad.add('form')
            if kind == 2:
                legs[u(r, 68, 4)] = v
                shown += v > 0
            elif legs.get(u(r, 68, 4)) != v:
                bad.add('legs')
        elif v:
            bad.add('form')
    if (len(issued), len(ended), shown) != tuple(n[k] for k in COUNTS):
        bad.add('number')
    return sorted(bad)


# -- the floor of the set: section 20.2 --------------------------------------------------------------------------------------
def floor(p):
    recs, par, n = generate(p)
    m = A.Model(**par)
    out, found, codes = {'records': len(recs), **dict(sorted(n.items()))}, collections.Counter(), collections.Counter()
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            a, c = (u(r, 68, 4) - m.P0) // m.N, m.cls(r)
            s, x, late = m.auth(a), u(r, 24, 8), u(r, 80, 4) > p['timer']
            left, was, used = s.open_to_buy - s.holds_window, (s.standin_sum, s.standin_count), s.cycle_requests
            free = s.request_limit == 0 or used < s.request_limit
            what, state, month, lock = parts((0, s.token_1, s.token_2, s.card_word)[c])
            rest = s.card_left
            fits = c and state == 1 and (r[84] in A.FITS[what] if c < 3 else r[84] > 3)
            limits = x <= p['max_amount'] and was[0] + x <= p['day_sum'] and was[1] < p['day_count']
        elif r[22] == 0xFC:
            before = [[parts(getattr(m.auth(a), w)) for w in ('token_1', 'token_2', 'card_word')] for a in range(m.A)]
        got = m.push(r)
        if r[22] == 0xFC:
            for a in range(m.A):
                for i, w in enumerate(('token_1', 'token_2', 'card_word')):
                    found['ended by a step, %s' % ('virtual card' if i == 2 else 'token')] += before[a][i][1] == 1 and parts(getattr(m.auth(a), w))[1] == 2
        if kind != 2 or not c:
            continue
        name = 'virtual card' if c == 3 else 'token'
        codes['%s, %s, %s' % (name, 'late' if late else 'in time', got)] += 1
        if got in ('code 1', 'code 6'):
            found['approved with kind %d' % what] += 1
            if c == 3 and what in (5, 7):
                found['a single use that ended its number'] += parts(m.auth(a).card_word)[1] == 2
        if got == 'code 9':
            why = ('never issued' if state == 0 else 'ended' if state == 2 else 'another entry mode' if r[84] not in (A.FITS[what] if c < 3 else (4, 5, 6)) else 'another merchant')
            found['9, %s, %s' % (name, why)] += 1
            found['9 in time, and the credit was there'] += not late and x <= left and free
            found['9 late, and within the limits of the network'] += late and limits
        if got == 'code 10':
            far, much = what in (6, 7) and lock != u(r, 72, 4), x > rest
            found['10, %s' % ('merchant and amount' if far and much else 'merchant' if far else 'amount')] += 1
            found['10, and the credit was there'] += x <= left
        if got == 'code 7' and c == 3 and late:
            found['7 for a virtual card, within the limits of the network'] += limits
            found['7 for a virtual card that is good and has the money'] += bool(fits and x <= rest)
        if got == 'code 2' and c == 3:
            found['declined for credit, and the card keeps its money'] += m.auth(a).card_left == rest
        if got.startswith('dead'):
            found['a dead letter with a number that is good, ' + ('late' if late else 'in time')] += bool(fits)
    out.update(sorted(codes.items()))
    out.update(sorted(found.items()))
    spent = [m.approval(a, q) for a in range(m.A) for q in range(m.N)]
    by = {u(r, 68, 4): r for r in m.egress if m.cls(r) == 3}
    ends = collections.Counter()
    for app, r in by.items():
        q = m.slot(app)
        ends['cleared' if q.state == 2 else 'expired' if q.state == 4 else 'other'] += 1
    out['approvals by a virtual card, by their end'] = dict(ends)
    return out


# -- the mutation kinds 116 to 124: section 20.6 ------------------------------------------------------------------------------
KINDS = {116: 'number_digit_changed', 117: 'number_of_the_card', 118: 'number_left_out', 119: 'number_exchanged', 120: 'number_legs_differ',
         121: 'credential_left_out', 122: 'credential_repeated', 123: 'credential_ended_first', 124: 'credential_malformed'}
OFFERS = {124: 8}


def mutated(p, recs, k, v=0, pick=0):
    """One mutation on its `pick`-th target -> (records, targets there were)."""
    recs, I = list(recs), p['I']
    asks = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 2 and u(r, 32, 8)]
    issues = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 12 and r[64] == 1]
    targets = issues if k > 120 else asks
    if not targets:
        return recs, 0
    i = targets[pick % len(targets)]
    r = recs[i]

    def other(q, w):
        right = q[85] & 1 and q[88:96] == evidence_a.value(q)
        q = q[:32] + w.to_bytes(8, 'little') + q[40:]
        return seal(q[:88] + evidence_a.value(q) + q[96:] if right else q)
    n, acc = u(r, 32, 8), u(r, 64, 4) - 1
    c = n // 10**14 % 10
    if k == 116: recs[i:i + 2] = [other(q, n - n % 10 + (n + 1) % 10) for q in recs[i:i + 2]]
    if k == 117: recs[i:i + 2] = [other(q, number(acc, 0, I)) for q in recs[i:i + 2]]
    if k == 118: recs[i:i + 2] = [other(q, 0) for q in recs[i:i + 2]]
    if k == 119: recs[i:i + 2] = [seal(q[:32] + number(acc, 1 + c % 3, I).to_bytes(8, 'little') + q[40:]) for q in recs[i:i + 2]]
    if k == 120: recs[i + 1] = other(recs[i + 1], 0)
    if k == 121: del recs[i]
    if k == 122: recs.insert(i, r)
    if k == 123: recs.insert(i, seal(CREDENTIAL(u(r, 16, 4), c, u(r, 8, 8), seq=u(r, 0, 8), I=I)))
    if k == 124:
        off, b = ((64, b'\0'), (64, b'\3'), (65, b'\0'), (66, b'\x80'), (67, b'\1'), (71, b'\1'), (72, b'\1'), (16, (u(r, 16, 4) % p['accounts'] + 1).to_bytes(4, 'little')))[v]
        recs[i] = fw.put(r, off, b)
    return recs, len(targets)


def tables(par, recs):
    m, out, codes = A.Model(**par), [], collections.Counter()
    for r in recs:
        codes[m.push(r)] += r[22] == 1 and u(r, 20, 2) == 2
        if r[22] == 0xFF:
            out.append(m.table())
    return m, out, codes


def attacks(p):
    recs, par, n = generate(p)
    m0, t0, c0 = tables(par, recs)
    ok = {}
    for k in KINDS:
        same = dead = total = due = 0
        breaks, tries = collections.Counter(), OFFERS.get(k, 12)
        for pick in range(tries):
            new, total = mutated(p, recs, k, pick if k in OFFERS else 0, pick * 7)
            m, t, c = tables(par, new)
            same += t == t0
            dead += len(m.dlq) - len(m0.dlq)
            res = result(next(r for r, q in zip(recs, new) if r != q))  # of the base's leg: a refused one is a dead letter there too
            due += 1 if k == 124 else 2 if k in (116, 117) and res != A.REFUSED or k == 119 and res == A.PROVEN else 0
            breaks.update(w31(p, new, n) or ['nothing'])
        ok[k] = same, dead == due, breaks, tries
        print('kind', k, KINDS[k], 'targets', total, 'of', tries, '- tables as the base', same, 'dead letters more', dead, 'of', due, 'breaks W31', dict(breaks))
    return (all(v[1] for v in ok.values()) and ok[120][0] == ok[122][0] == 12
            and all(ok[k][0] < ok[k][3] for k in (116, 117, 118, 119, 121, 123, 124)) and not any(b[2]['nothing'] for k, b in ok.items() if k != 119))


def main():
    p = credentialed
    recs, par, n = generate(p)
    for what, v in floor(p).items():
        print('credentialed:', what, v)
    bad, was = w31(p, recs, n), fw.w28(p, recs, n)
    print('credentialed: sha256', hashlib.sha256(b''.join(recs)).hexdigest(), 'breaks W31:', bad, 'W28:', was)
    for after, lines in additions(p, n):
        print('after', after, *lines, sep='\n    ')
    ten = generate({**p, 'R': 10})[0]
    none = generate({**p, 'wallet': 0, 'second': 0, 'virtual': 0, 'misuse': 0})[0]
    print('no credentials and no misuse: the stream of version 10', none == ten)
    first = fw.presented
    same = hashlib.sha256(b''.join(fw.generate(first)[0])).hexdigest() == hashlib.sha256(b''.join(generate(first)[0])).hexdigest()
    order = [u(r, 0, 8) for r in recs if r[22] == 1]
    print('`presented` at version 10 as by front_world.py', same, '- message numbers without a gap', sorted(set(order)) == list(range(1, max(order) + 1)))
    return not bad and not was and none == ten and same and attacks(p)


if __name__ == '__main__':
    sys.exit(not main())
