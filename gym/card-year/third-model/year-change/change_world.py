"""The generator of a changed year (world-design.md section 4.10) in Python: the generators of versions 5 and 6 (../mid-year-rule/
limit_world.py, ../stand-in/standin_world.py) with a model that knows of the change, to choose and check the epochs of the fixtures,
and the writer of manifests (sections 6.1 and 6.4).

    python3 change_world.py            the writer gives the manifest of `limits` that the program of version 5 writes; for the fixtures
                                       `changed-limits`, `changed-standin` and `changed-noon`: the first part is the stream of the old
                                       version byte for byte, the floor of proof-design.md section 3 at the epoch, and the manifests

generate(p, E) makes the second stream: every draw is the one of a stream without a change, and a request before E has the answer
time 0.  The first stream is that of the same parameters at the version before."""
import collections
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', d) for d in ('stand-in', 'mid-year-rule')]
import change_a as A
import limit_world as five
import standin_world as six
from change_a import CHECKPOINT, NEVER, u
from change_dirs import root
from limit_world import DAY

PRIOR_TAG, TAG = 1, 2


def settings(p, E):
    return {**six.parameters(p), 'PRIOR_R': p['R'] - 1, 'PRIOR_TAG': PRIOR_TAG, 'CHANGE_EPOCH': E, 'RUN_TAG': TAG}


def generate(p, E, noon=False):
    """The stream of p in a year that changes at E.  E counts the midnights, or with noon the TICKs."""
    at = (p['start'] + E - 1) * DAY if not noon else p['start'] * DAY + (E - 1) * p['P'] * 1000
    if p['R'] == 5 and p['limit_first'] * DAY + p['start'] * DAY < at:
        raise A.Refused('request_limit_first_day')
    year = settings(p, E if not noon else 10**9)
    made = []

    def model(**kw):                                        # generate() asks for one model; its CHECKPOINTs are the midnights
        made.append(Year(at, **{**year, **kw, 'RUN_TAG': TAG}))
        return made[-1]
    keep = six.Model, six.answer
    six.Model = model
    six.answer = lambda p, a, t, k, j: keep[1](p, a, t, k, j) if t >= at else (0, t)
    try:
        recs, _, n = six.generate(p)
    finally:
        six.Model, six.answer = keep
    return recs, settings(p, E), n


class Year(A.Model):
    """Turns at an instant: the CHECKPOINT of the changed year stands directly after the TICK of it."""
    def __init__(self, at, **kw):
        super().__init__(**kw)
        self.at = at

    def push(self, rec):
        did = super().push(rec)
        if not self.second and rec[22] == 0xFC and u(rec, 8, 8) == self.at * 10**6:
            self.enter(True)
        return did


def noon(recs):
    """standin-noon: a CHECKPOINT after each TICK, numbered anew."""
    out, k = [], 0
    for r in recs:
        if r[22] == 0xFF:
            continue
        out.append(r)
        if r[22] == 0xFC:
            k += 1
            out.append(CHECKPOINT(k, u(r, 8, 8)))
    return out


def cut(recs, E):
    return next(i for i, r in enumerate(recs) if r[22] == 0xFF and u(r, 0, 8) == E)


def floor(recs, par):
    """What the changed year has at and after E, by the oracle's part of model A."""
    m, seen, ids = A.Model(**par), collections.Counter(), collections.defaultdict(set)
    at, first = cut(recs, par['CHANGE_EPOCH']), None
    end = A.Model(**par)
    for r in recs:
        end.push(r)
    g = {}
    for i, r in enumerate(recs):
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            a = (u(r, 68, 4) - m.P0) // m.N
            s = m.auth(a)
            was = s.standin_count, s.cycle_requests, m.ledger(a).cycles_closed
        got = m.push(r)
        if i == at:
            assert not m.dlq and all(m.auth(a).window_base == m.auth(a).window_next for a in range(m.A)) and not any(
                m.auth(a).network_next for a in range(m.A)), 'E is a closed barrier of the first part'
            assert u(r, 8, 8) == m.slot(0).last_settle_ns
            for a in range(m.A):
                s, led = m.auth(a), m.ledger(a)
                g[a] = dict(limit=s.request_limit, used=s.cycle_requests, next=s.window_next, cycle=led.cycles_closed)
                ids['accounts with a request before E'].update([a] * (s.window_next > 0))
                ids['a request limit half used at E'].update([a] * (0 < s.cycle_requests < s.request_limit))
                ids['a late fee of the running cycle at E'].update([a] * (led.cycle_late_fee > 0 and end.ledger(a).cycles_closed > led.cycles_closed))
                ids['a late fee on an earlier statement at E and a later one'].update([a] * (
                    any(m.statement(a, c).late_fee for c in range(led.cycles_closed))
                    and any(end.statement(a, c).late_fee for c in range(led.cycles_closed, m.C))))
                ids['no request after E'].update([a] * (0 < s.window_next == end.auth(a).window_next))
                for n in range(m.N):
                    q, z = m.approval(a, n), end.approval(a, n)
                    if q.state == 1:
                        ids['a hold open at E that is cleared later'].update([(a, n)] * (z.state == 2))
                        ids['a hold open at E that expires later'].update([(a, n)] * (z.state == 4))
        if kind == 2 and i > at:
            n = u(r, 68, 4)
            late = m.R >= 6 and u(r, 80, 4) > m.TIMER
            seen['requests after E'] += 1
            seen['late requests after E'] += late
            ids['approved by the network'].update([n] * (got == 'code 6'))
            ids['declined by the network'].update([n] * (got == 'code 7'))
            ids['refused at a limit that was half used at E, in the same cycle'].update(
                [n] * (got == 'code 5' and 0 < g[a]['used'] < g[a]['limit'] and was[2] == g[a]['cycle']))
            ids['refused at a request limit'].update([n] * (got == 'code 5'))
            if first is None:
                ids['late requests before the first TICK'].update([n] * late)
        if i > at and first is None and r[22] == 0xFC:
            first = i
    seen['records of the first part'] = at + 1
    seen['records'] = len(recs)
    seen['late requests after E'] += 0
    seen['dead letters'] = len(m.dlq)
    return {**seen, **{k: len(v) for k, v in ids.items()}}


def depends(recs, par):
    """Barriers after E with a counter above 0, and those at which a later answer hangs on the counters before the next one."""
    m, above, hangs = A.Model(**par), [], []
    stops = [i for i, r in enumerate(recs) if r[22] == 0xFF]
    for i, r in enumerate(recs):
        m.push(r)
        if r[22] == 0xFF and u(r, 0, 8) > par['CHANGE_EPOCH'] and any(m.auth(a).standin_count for a in range(m.A)):
            above.append(u(r, 0, 8))
            stop = next((s for s in stops if s > i), i)
            x, y = (A.Model(**par).load(m.table(), u(r, 0, 8)) for _ in range(2))
            for a in range(m.A):
                y.auth(a).standin_count = y.auth(a).standin_sum = 0
            if [x.push(q) for q in recs[i + 1:stop]] != [y.push(q) for q in recs[i + 1:stop]]:
                hangs.append(u(r, 0, 8))
    return above, hangs


FIXTURES = {                                                # name: (parameters, E, the noon stream too)
    'changed-limits': (five.limits, 197, False),
    'changed-standin': (six.standin, 29, False),
    'changed-noon': (six.standin, 62, True)}


def first_stream(p):
    """The stream of the version before, `--rules-version` one lower: (records, run parameters, counts)."""
    return six.generate({**p, 'R': p['R'] - 1, 'limit_permille': p['limit_permille'] * (p['R'] > 5)})    # version 4 has no limit to draw


# -- manifests: sections 6.1, 6.2 and 6.4 ------------------------------------------------------------------------------------
sha = lambda b: hashlib.sha256(b).hexdigest()
rows = lambda t: ','.join(':'.join(map(str, r)) if isinstance(r, tuple) else str(r) for r in t)
date = lambda d: (five.E0 + five.datetime.timedelta(days=d)).isoformat()
DATA = {1: 'account_open', 2: 'auth_decide', 3: 'auth_record', 4: 'clearing', 5: 'payment', 6: 'limit_set', 7: 'advice'}
BLOCK = ('predecessor_rules_version', 'predecessor_identity', 'change_epoch', 'change_records', 'change_sha256', 'change_state_root',
         'change_egress_records', 'change_egress_sha256', 'change_dlq_records', 'change_dlq_sha256')


def fields(p):
    """The parameter lines, in order."""
    R, two = p['R'], lambda name, k: [(name + '_min', p[k][0]), (name + '_max', p[k][1])]
    out = [('seed', '%016x' % p['seed']), ('accounts', p['accounts']), ('start_date', date(p['start'])), ('end_date', date(p['end'])),
           ('settlement_period_s', p['P']), ('approvals_per_account', p['N']), ('issuers', p['I']), ('merchants', p['M']),
           ('limit_bands', rows(p['limit_bands'])), ('limit_step', p['limit_step']), *two('cycle_day', 'cycle_day'),
           ('activity_classes', rows(p['classes'])), ('candidates_per_day', p['Q']), ('hour_weights', rows(p['hours'])),
           ('burst_permille', p['burst']), *two('burst_size', 'burst_size'), ('burst_gap_max_s', p['burst_gap']),
           ('categories', rows(p['categories'])), ('submission_step_s', p['step']), ('clearing_lag_weights', rows(p['lag'])),
           ('prompt_permille', p['prompt']), ('prompt_max_s', p['prompt_max']),
           ('payer_classes', rows(p['payers'])), ('payment_lead_weights', rows(p['lead'])), ('payment_late_max_days', p['late_max']),
           ('payment_stop_max', p['stop_max']), ('payment_over_max', p['over_max']), ('payment_split_permille', p['split']),
           ('payment_edge_permille', p['edge']), ('late_fee_first', p['first']), ('late_fee_repeat', p['repeat']),
           ('hold_days', p['hold']), ('uncleared_permille', p['uncleared'])]
    if R >= 5:
        out += [('request_limit_permille', p['limit_permille']), *two('request_limit', 'limit_range'),
                ('request_limit_first_day', p['limit_first']), ('request_limit_spread_days', p['limit_spread'])]
    return out + [(k, p[v]) for k, v in six.LINES.items() if R >= 6]


def manifest(p, recs, n, derived=(), block=()):
    """The text of a manifest of version 4, 5 or 6, ordinary or, with a block, a successor manifest."""
    R, m, data = p['R'], A.Model(**six.parameters(p)), b''.join(recs)
    kinds = collections.Counter(DATA[u(r, 20, 2)] if r[22] == 1 else {0xFC: 'tick', 0xFF: 'checkpoint', 0xFE: 'end_of_stream'}[r[22]] for r in recs)
    named = [*list(DATA.values())[:R + 1 if R > 4 else 5], 'tick', 'checkpoint', 'end_of_stream', 'other']
    lines = [('format', 2 if block else 1), ('kind', 'edited' if derived else 'well-formed'), ('generator_version', 1), ('rules_version', R), *fields(p),
             ('statements_per_account', m.C), ('slot_count', m.slot_count), ('records_total', len(recs)), *(('records_' + k, kinds[k]) for k in named),
             ('requests', n['requests']), ('requests_expected_approved', n['requests_expected_approved']),
             ('requests_expected_declined', n['requests'] - n['requests_expected_approved'])]
    lines += [(k, n[k]) for k in ('clearings', 'clearings_beyond_range', 'payments', 'payments_beyond_range', 'approvals_never_cleared')]
    lines += [('limits_beyond_range', n['limits_beyond_range'])] * (R >= 5) + [(k, n[k]) for k in ('advices', 'advices_beyond_range') if R >= 6]
    lines += [('ingress_bytes', len(data)), ('ingress_sha256', sha(data)), *derived, *block]
    text = ''.join('%s = %s\n' % l for l in lines)
    return text + 'identity = %s\n' % sha(text.encode())


def tag(text):
    return int.from_bytes(bytes.fromhex(sha(text[:text.rindex('identity')].encode()))[:8], 'little') or 1


def year(p, E, off):
    """Both parts as the program makes them: (first records, second records, first manifest, second manifest, the ten lines, model of the second)."""
    old, _, n0 = first_stream(p)
    new, par, n1 = generate(p, E, off)
    q = {**p, 'R': p['R'] - 1}
    marks = [(), ()]
    if off:
        base = [sha(b''.join(x)) for x in (old, new)]
        old, new = noon(old), noon(new)
        marks = [[('base_ingress_sha256', b), ('base_kind', 'well-formed'), ('edit', 'noon')] for b in base]
    text = manifest(q, old, n0, marks[0])
    k = cut(new, E) + 1
    a = A.Model(**{**six.parameters(q), 'RUN_TAG': tag(text)})
    for r in old[:k]:
        a.push(r)
    eg, dl = b''.join(a.egress), b''.join(a.dlq)
    block = list(zip(BLOCK, (q['R'], text[-65:-1], E, k, sha(b''.join(new[:k])), root(a.table()), len(a.egress), sha(eg), len(a.dlq), sha(dl))))
    return old, new, text, manifest(p, new, n1, marks[1], block), block, par


def show(name, p, E, off):
    old, recs, one, two, block, par = year(p, E, off)
    at = cut(recs, E)
    same = old[:at + 1] == recs[:at + 1] and [u(r, 0, 8) for r in recs if r[22] == 0xFF] == list(range(1, sum(r[22] == 0xFF for r in recs) + 1))
    print('\n' + name, 'E', E, 'the first part byte for byte', same, 'position', at + 1)
    seen = floor(recs, par)
    for k, v in seen.items():
        print('   ', k, v)
    if off:
        above, hangs = depends(recs, par)
        print('    barriers', sum(r[22] == 0xFF for r in recs), 'after E with a counter above 0', len(above), 'on which an answer hangs', hangs)
    for l in block:
        print('    %s = %s' % l)
    for what, x, t in (('first', old, one), ('second', recs, two)):
        print('   ', what, 'ingress_sha256', sha(b''.join(x)), 'records', len(x), 'identity', t[-65:-1], 'lines', t.count('\n'))
    return same


LIMITS = '09e71b758550ade4e348a5b7874e45c25383f33392806e00420f5efea64d1556', '2a22d35db7eeca92510dcdebcac6cf375b29d5ef5411f0475440d21277b0a66b'


def edge(p, E):
    """WORLD-547: a first limit on the first day of the second part, number E - 1, is taken and stands behind E; a day earlier is refused."""
    recs, _, _ = generate({**p, 'limit_first': E - 1}, E)
    at = cut(recs, E)
    where = [i for i, r in enumerate(recs) if r[22] == 1 and u(r, 20, 2) == 6]
    try:
        generate({**p, 'limit_first': E - 2}, E)
        ok = False
    except A.Refused:
        ok = bool(where) and min(where) > at
    print('request_limit_first_day', E - 1, 'and', E - 2, 'at E', E, 'are' if ok else 'ARE NOT', 'accepted and refused; first LIMIT_SET', where and min(where), 'behind', at)
    return ok


def main(names):
    if not names:
        recs, _, n = six.generate(five.limits)
        text = manifest(five.limits, recs, n)
        ok = (sha(b''.join(recs)), text[-65:-1]) == LIMITS          # the values that the tests of the program at version 5 hold
        print('the manifest of `limits`', 'is' if ok else 'IS NOT', 'the one of the program of version 5')
        if not ok:
            print(text)
            return False
        if not edge(*FIXTURES['changed-limits'][:2]):
            return False
    return all([show(k, *v) for k, v in FIXTURES.items() if not names or k in names])


if __name__ == '__main__':
    sys.exit(not main(sys.argv[1:]))
