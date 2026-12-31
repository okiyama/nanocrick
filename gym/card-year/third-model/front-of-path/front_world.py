"""The world generator of world-design.md section 18 at rules version 10 in Python, with model A in place of the oracle, to choose
and check the values of the named set `presented` before any code is written.

    python3 front_world.py           the floor of `presented` (section 18.2), the manifest lines (18.4), property W28 (18.5), the
                                     mutation kinds 95 to 105 on it (18.6), and what stays put when the settings change (18.3)

Nothing of versions 7 to 9 is in this generator: `presented` has the settings with which nothing of them happens, and its streams are
played on models that stand on version 6.

The generator is that of ../stand-in/standin_world.py, loaded a second time under a name of its own.  Three of its functions are
exchanged: the list of attempts loses those whose online authentication fails, the function that is asked for the answer time also
notes which attempt is being written, and the two builders of an authorization leg add the presentation of that attempt."""
import collections
import hashlib
import importlib.util
import os
import sys
import front_a as A
import front_check as check
import evidence_a
from front_a import CLAIMED, NEVER, PROVEN, REFUSED, Model, natural, result, seal, u
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('world_of_version_10', os.path.join(HERE, '..', 'stand-in', 'standin_world.py'))
w = importlib.util.module_from_spec(spec)
spec.loader.exec_module(w)
Draw, plain_attempts, plain_answer = w.Draw, w.attempts, w.answer
SITE, PRESENTATION, FORGERY = 22, 23, 24                    # the draw concerns

FRONT = dict(online=400, contactless=600, swipe=60, keyed=10, on_file=400, authentication=500, no_result=100, failed=50, forged=5, forged_claim=300)
LINES = dict(online_permille='online', contactless_permille='contactless', swipe_permille='swipe', keyed_permille='keyed',
             on_file_permille='on_file', authentication_permille='authentication', authentication_no_result_permille='no_result',
             authentication_failed_permille='failed', forged_permille='forged', forged_claim_permille='forged_claim')
presented = {**w.standin, **FRONT, **dict(R=10, online=500, contactless=350, swipe=200, keyed=100, on_file=250, authentication=700,
                                          no_result=150, failed=100, forged=150, forged_claim=250)}


def online(p, merchant):
    return Draw(p['seed'], SITE, merchant).chance(p['online'])


def presentation(p, merchant, a, k, j):
    """-> (entry mode, authentication code), or None when the authentication fails and no request is sent."""
    r = Draw(p['seed'], PRESENTATION, a, k, j)
    way, tried, came = r.below(1000), r.chance(p['authentication']), r.below(1000)
    if not online(p, merchant):
        for mode, share in ((A.SWIPE, p['swipe']), (A.KEYED, p['keyed']), (A.CONTACTLESS, p['contactless'])):
            if way < share:
                return mode, 0
            way -= share
        return A.CHIP, 0
    if way < p['on_file']:
        return A.ON_FILE, 0
    if not tried:
        return A.ONLINE, 0
    if came < p['failed']:
        return None
    return A.ONLINE, 1 if came < p['failed'] + p['no_result'] else 2


def forgery(p, a, k, j):
    """-> None for a genuine request, else ('claim',) or (the way it goes wrong, a random number)."""
    r = Draw(p['seed'], FORGERY, a, k, j)
    hit, claim, way, x = r.chance(p['forged']), r.chance(p['forged_claim']), r.below(4), r.next()
    return None if not hit else ('claim', x) if claim else (('changed', 'invented', 'absent', 'contradiction')[way], x)


def merchant_of(p, a, k, j, bm):
    return Draw(p['seed'], 6, a, k, j).below(p['M']) if bm is None else bm


claims = set()                                              # the approval slots of the forged claims of the stream made last


class Taker(Model):
    """The model that the generator asks. The dead letters of refused legs are taken away, so that the generator's own test, that a
    well-formed stream has no dead letter, stays in force for every other one."""
    def push(self, r):
        k, got = len(self.dlq), super().push(r)
        if len(self.dlq) > k and u(r, 20, 2) in (2, 3) and A.formed(r) and result(r) == REFUSED:
            del self.dlq[k:]
        return got


def generate(p):
    claims.clear()
    if p['R'] < 10:
        w.attempts, w.answer, w.DECIDE, w.RECORD, w.Model = plain_attempts, plain_answer, A.DECIDE, A.RECORD, Model
        return w.generate(p)
    count, at = collections.Counter(), []

    def attempts(p, a):
        out = []
        for e in plain_attempts(p, a):
            _, _, k, j, bm = e
            if forgery(p, a, k, j) is None and presentation(p, merchant_of(p, a, k, j, bm), a, k, j) is None:
                count['authentications_failed'] += 1
            else:
                out.append(e)
        return out

    def answer(p, a, t, k, j):
        at[:] = a, k, j
        return plain_answer(p, a, t, k, j)

    def dressed(rec, mode, auth, value=None):
        r = bytearray(rec)
        r[84], r[85] = mode, auth << 1 | (natural(mode, auth) if value is None else bool(value))
        if r[85] & 1:
            r[88:96] = value or evidence_a.value(bytes(r))
        return seal(r)

    def leg(build):
        def make(acc, app, x, t, **kw):
            a, k, j = at
            rec = build(acc, app, x, t, **kw)
            fake, net = forgery(p, a, k, j), online(p, kw['merchant'])
            if build is A.DECIDE and fake:
                count['requests_forged'] += 1
                count['requests_forged_claimed'] += fake[0] == 'claim'
                claims.update([app] * (fake[0] == 'claim'))
            if not fake:
                return dressed(rec, *presentation(p, kw['merchant'], a, k, j))
            way, r = fake
            mode, auth = (A.ONLINE, 2) if net else (A.CHIP, 0)
            if way == 'claim':
                return dressed(rec, A.ONLINE if net else A.SWIPE, 0)
            if way == 'absent':
                return seal(rec[:84] + bytes([mode, auth << 1]) + rec[86:])
            if way == 'contradiction':
                return dressed(rec, A.ON_FILE if net else A.SWIPE, 0, r.to_bytes(8, 'little'))
            good = bytearray(rec)
            good[84], good[85] = mode, auth << 1 | 1
            if way == 'changed':                            # a genuine request with another amount, whose value was kept
                good[24:32] = (x + 1 + r % 100).to_bytes(8, 'little')
                return dressed(rec, mode, auth, evidence_a.value(bytes(good)))
            value = r.to_bytes(8, 'little')
            if value == evidence_a.value(bytes(good)):      # once in 2^64 requests
                value = ((r + 1) % 2**64).to_bytes(8, 'little')
            return dressed(rec, mode, auth, value)
        return make
    w.attempts, w.answer, w.DECIDE, w.RECORD, w.Model = attempts, answer, leg(A.DECIDE), leg(A.RECORD), Taker
    recs, par, n = w.generate(p)
    n.update({**dict.fromkeys(COUNTS, 0), **count})
    return recs, par, n


# -- the version 10 lines of a manifest: section 18.4 -----------------------------------------------------------------------
COUNTS = 'authentications_failed', 'requests_forged', 'requests_forged_claimed'
AFTER = 'refund_days_max', 'refunds_beyond_range'           # the last setting and the last count of version 9


def additions(p, n):
    """The lines that a version 10 manifest has beside those of version 9: [(the line they follow, [lines])]."""
    return [(AFTER[0], ['%s = %d' % (k, p[v]) for k, v in LINES.items()]),
            (AFTER[1], ['%s = %d' % (k, n[k]) for k in COUNTS])]


FOLLOWS = dict(zip([*LINES, *COUNTS], [AFTER[0], *LINES, AFTER[1], *COUNTS[:2]]))
FOLLOWS['authentications_failed'] = AFTER[1]


def read(lines):
    """What the reader says of the version 10 part of a manifest: 'accepted' or the exit code 65."""
    names, values = zip(*(line.split(' = ') for line in lines))
    if len(set(names)) != len(names):
        return 65
    m = dict(zip(names, values))
    if m['rules_version'] != '10':
        return 65 if any(k in m for k in FOLLOWS) else 'accepted'
    for k in FOLLOWS:
        if k not in m or not m[k].isdigit() or m[k] != str(int(m[k])) or names[names.index(k) - 1] != FOLLOWS[k]:
            return 65
        if int(m[k]) > (1000 if k in LINES else 2**64 - 1):
            return 65
    g = {k: int(v) for k, v in m.items()}
    if (g['swipe_permille'] + g['keyed_permille'] + g['contactless_permille'] > 1000
            or g['authentication_no_result_permille'] + g['authentication_failed_permille'] > 1000 or g['requests_forged_claimed'] > g['requests_forged']):
        return 65
    return 'accepted'


# -- property W28: section 18.5 ---------------------------------------------------------------------------------------------
def formed(r):
    return 1 <= r[84] <= 6 and r[85] <= 5 and (r[85] & 1 or not any(r[88:96]))


def w28(p, recs, n):
    """What breaks W28: an entry mode, evidence or value that is malformed, a number of refused requests that is not the
    manifest's, a clearing, a reversal or an advice for a refused request.  'W3' stands for a byte that has to be zero, which W3 judges."""
    bad, refused = set(), set()
    for r in recs:
        if r[22] != 1 or u(r, 20, 2) not in (2, 3, 4, 7, 8):
            continue
        if u(r, 20, 2) in (2, 3):
            if not formed(r):
                bad.add('form')
            elif any(r[86:88]) or any(r[96:]):
                bad.add('W3')
            elif u(r, 20, 2) == 2 and result(r) == REFUSED:
                refused.add(u(r, 68, 4))
        elif u(r, 68, 4) in refused:
            bad.add('cleared')
    if len(refused) != n['requests_forged'] - n['requests_forged_claimed']:
        bad.add('number')
    return sorted(bad)


# -- the floor of the set: section 18.2 --------------------------------------------------------------------------------------
def floor(p):
    """What the oracle shows for the set. `other` plays the same stream and answers and counts every request, whatever it proves."""
    recs, par, n = generate(p)
    m, other = Model(**par), check.new_b(par, check.planted_module(check.NO_CHECK))
    old = check.new_b(par, check.planted_module(check.ANSWERED))
    out, found = {'records': len(recs), **dict(sorted(n.items()))}, collections.Counter()
    seen = {name: collections.Counter() for name in ('modes', 'authentications', 'results', 'codes', 'approved, by mode and authentication')}
    N, refused, since = p['N'], collections.Counter(), collections.Counter()   # refused: in all, and since the account's last cycle close
    closed = [0] * m.A
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            a = (u(r, 68, 4) - m.P0) // N
            s, x, late, res = m.auth(a), u(r, 24, 8), u(r, 80, 4) > p['timer'], result(r)
            left, was, used = s.open_to_buy - s.holds_window, (s.standin_sum, s.standin_count), s.cycle_requests
            free = s.request_limit == 0 or used < s.request_limit
        k, j = len(old.egress), len(other.egress)
        got = m.push(r)
        old.push(r)
        other.push(r)
        if kind != 2:
            for a in range(m.A) if r[22] == 0xFC else ():
                if m.ledger(a).cycles_closed != closed[a]:
                    closed[a], since[a] = m.ledger(a).cycles_closed, 0
            continue
        seen['modes'][r[84]] += 1
        seen['authentications'][r[85] >> 1] += 1
        seen['results'][res] += 1
        seen['codes'][got] += 1
        limits = x <= p['max_amount'] and was[0] + x <= p['day_sum'] and was[1] < p['day_count']
        when = 'late' if late else 'in time'
        if got == 'dead 11':
            refused[a] += 1
            since[a] += 1
            found['refused late, and above a limit of the network'] += late and not limits
            found['refused in time, at a request limit that is used up'] += not late and not free
            found['refused in time, and the credit was there'] += not late and x <= left and free
            found['refused late, and within the limits of the network'] += late and limits
            found['refused, and approved by an oracle without the check, ' + when] += len(other.egress) > j
        found['approved in time, and not if the refused since the cycle close counted'] += got == 'code 1' and s.request_limit > 0 and used + since[a] >= s.request_limit
        if got in ('code 1', 'code 6'):
            seen['approved, by mode and authentication'][r[84], r[85] >> 1] += 1
            found['approved and claimed, ' + when] += res == CLAIMED
            found['approved and proven, ' + when] += res == PROVEN
            found['approved, claimed and forged, ' + when] += u(r, 68, 4) in claims
            found['approved, and not if refused requests were answered and counted, ' + when] += len(old.egress) == k
    end = [m.approval(a, q) for a in range(m.A) for q in range(N)]
    out['dead letters'] = len(m.dlq)
    out.update({k: dict(sorted(v.items())) for k, v in seen.items()})
    out['states of approvals by result'] = dict(sorted(collections.Counter((q.presentation >> 5, q.state) for q in end if q.legs & 1).items()))
    out['a late fee on an account with a refused request'] = sum(any(m.statement(a, c).late_fee for c in range(m.C)) and refused[a] > 0 for a in range(m.A))
    out.update(sorted(found.items()))
    return out


# -- the mutation kinds 95 to 105: section 18.6 ------------------------------------------------------------------------------
KINDS = {95: 'evidence_bit_changed', 96: 'evidence_borrowed', 97: 'evidence_removed', 98: 'evidence_stepped_down', 99: 'amount_above_evidence',
         100: 'merchant_beside_evidence', 101: 'category_beside_evidence', 102: 'presentation_contradicts', 103: 'presentation_malformed',
         104: 'presentation_legs_differ', 105: 'refused_request_corrected'}
OFFERS = {95: 64, 102: 25, 103: 9}
PAIRS = [(m, e) for m in range(1, 7) for e in range(6) if (e & 1) != natural(m, e >> 1) or not (e == 0 if m in (3, 4, 5) else e == 1 if m < 3 else e in (0, 2, 5))]
CONTRADICTIONS = [(m, e) for m, e in PAIRS if not (m < 3 and e == 0 or m == 6 and e == 4)]


def put(r, off, b):
    x = bytearray(r)
    x[off:off + len(b)] = b
    return seal(x)


def mutated(p, recs, k, v=0, pick=0):
    """One mutation on its `pick`-th target -> (records, targets there were)."""
    recs = list(recs)
    asks = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 2]
    of = {1: [], 2: [], 3: []}
    for i in asks:
        of[result(recs[i])].append(i)
    before = {}
    for i in of[PROVEN]:
        before.setdefault(u(recs[i], 64, 4), []).append(i)
    earlier = lambda i: [q for q in before.get(u(recs[i], 64, 4), ()) if q < i]
    targets = {96: [i for i in of[PROVEN] if earlier(i)], 99: [i for i in of[PROVEN] if u(recs[i], 24, 8) < 99_999_999], 102: sorted(of[PROVEN] + of[CLAIMED]), 103: asks,
               105: of[REFUSED]}.get(k, of[PROVEN])
    if not targets:
        return recs, 0
    i = targets[pick % len(targets)]
    r = recs[i]
    both = lambda off, b: [put(recs[i], off, b), put(recs[i + 1], off, b)]
    if k == 95: new = both(88 + v // 8, bytes([r[88 + v // 8] ^ 1 << v % 8]))
    if k == 96: new = both(88, recs[earlier(i)[-1]][88:96])
    if k == 97: new = both(85, bytes([r[85] & 6]) + bytes(10))
    if k == 98: new = both(84, bytes([A.ONLINE if r[84] == 6 else A.SWIPE]) + bytes(11))
    if k == 99: new = both(24, (u(r, 24, 8) + 1).to_bytes(8, 'little'))
    if k == 100: new = both(72, ((u(r, 72, 4) + 1) % p['M']).to_bytes(4, 'little'))
    if k == 101: new = both(76, (5411 if u(r, 76, 2) != 5411 else 5812).to_bytes(2, 'little'))
    if k == 102:
        mode, ev = CONTRADICTIONS[v]
        x = put(r, 84, bytes([mode, ev]) + bytes(10))
        new = both(84, x[84:88] + (evidence_a.value(x) if ev & 1 else bytes(8)))
    if k == 103:
        off, b = ((84, 0), (84, 7), (84, 255), (85, 6), (85, 8), (85, 128), (86, 1), (87, 1), (96, 1))[v]
        new = both(off, bytes([b]))
    if k == 104: new = [r, put(recs[i + 1], 88, bytes([r[88] ^ 1]))]
    if k == 105:
        mode, ev = (6, 5) if r[84] >= 5 else (1, 1)
        x = put(r, 84, bytes([mode, ev, 0, 0]) + bytes(8))
        new = recs[i:i + 2] + both(84, x[84:88] + evidence_a.value(x))
    recs[i:i + 2] = new
    return recs, len(targets)


def tables(par, recs):
    m, out = Model(**par), []
    for r in recs:
        m.push(r)
        if r[22] == 0xFF:
            out.append(m.table())
    return m, out


def hide(t, P0):
    b = bytearray(t)
    for i in range(64 * P0 + 1, len(b), 64):
        b[i] = 0
    return bytes(b)


def attacks(p):
    recs, par, n = generate(p)
    m0, t0 = tables(par, recs)
    ok, got = len(CONTRADICTIONS) == 25, {}
    for k in KINDS:
        same = but = 0
        more, breaks = collections.Counter(), collections.Counter()
        for pick in range(OFFERS.get(k, 8)):
            new, total = mutated(p, recs, k, pick if k in OFFERS else 0, pick * 7)
            m, t = tables(par, new)
            same += t == t0
            but += [hide(x, m.P0) for x in t] == [hide(x, m.P0) for x in t0]
            more['dead letters more'] += len(m.dlq) - len(m0.dlq)
            more['streams with an egress of their own'] += [e[:40] for e in m.egress] != [e[:40] for e in m0.egress]
            breaks.update(w28(p, new, n))
        tries = OFFERS.get(k, 8)
        got[k] = same, but, more['dead letters more'], more['streams with an egress of their own'], dict(breaks), tries
        print('kind', k, KINDS[k], 'targets', total, 'of', tries, '- tables as the base', same, 'but for presentation', but, *(f'{a} {b}' for a, b in more.items()), 'breaks W28', dict(breaks))
    refusing = 95, 96, 97, 99, 100, 102
    ok &= all(got[k][2] == 2 * got[k][5] and got[k][4]['number'] == got[k][5] for k in refusing)
    ok &= got[98][:3] == (0, 8, 0) and not got[98][4] and not got[101][2] and got[103][2] == 2 * (9 - got[103][4].get('number', 0)) and got[104][2] == 8 and got[104][3] == 0
    ok &= got[105][2] == 0 and got[105][3] > 0 and got[103][4]['form'] == 6 and got[103][4]['W3'] == 3
    return ok


def main():
    recs, par, n = generate(presented)
    for what, v in floor(presented).items():
        print('presented:', what, v)
    bad = w28(presented, recs, n)
    print('presented: sha256', hashlib.sha256(b''.join(recs)).hexdigest(), 'breaks W28:', bad)
    for after, lines in additions(presented, n):
        print('after', after, *lines, sep='\n    ')
    six = generate({**presented, 'R': 6})[0]
    calm = generate({**presented, 'forged': 0, 'failed': 0})[0]
    bare = [put(r, 84, bytes(12)) if r[22] == 1 and u(r, 20, 2) in (2, 3) else r for r in calm]
    print('nothing forged and no authentication that fails: the stream of version 6 but for the presentations', bare == six)
    first = w.old.limits
    same = hashlib.sha256(b''.join(w.old.generate(first)[0])).hexdigest() == hashlib.sha256(b''.join(generate(first)[0])).hexdigest()
    print('`limits` at version 5 as by limit_world.py', same)
    return not bad and bare == six and same and attacks(presented)


if __name__ == '__main__':
    sys.exit(not main())
