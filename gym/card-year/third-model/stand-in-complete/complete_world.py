"""The world generator at rules version 17 in Python, with model A in place of the oracle, to choose and check the values of the
named set `standin-days` before any code is written.

    python3 complete_world.py           the stream of `standin` is still that of version 6; the floor of `standin-days`, the
                                        manifest lines of version 17, properties W21 and W37, the mutation kinds 164 to 173

The generator is that of ../stand-in/standin_world.py with the changes of EDITS, each put in place of one text there: silences of
up to five days, a late answer that follows its request by its answer time, a report of every late request, and a draw that loses
some of both.  It writes ingress bytes and the version 17 lines of a manifest."""
import collections
import hashlib
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_world as six
from standin_world import DAY, NEVER, Draw, day  # noqa: F401
from complete_a import LATE, V, Model, day_of, seal, u
import complete_a

EDITS = [
    ('from standin_a import *  # noqa: F401,F403\n', 'from complete_a import *  # noqa: F401,F403\n'),
    ('    for k in (t // DAY - 1, t // DAY):\n', '    for k in range(t // DAY - 5, t // DAY + 1):\n'),
    ("STANDIN_DAY_SUM=p['day_sum'], STANDIN_DAY_COUNT=p['day_count'])\n",
     "STANDIN_DAY_SUM=p['day_sum'], STANDIN_DAY_COUNT=p['day_count'])\n    if p['R'] >= 17:\n        par.update({k: p[k] for k in NEW})\n"),
    ("        n['requests'] += 1\n        if len(m.egress) == was:\n",
     "        n['requests'] += 1\n        if p['R'] >= 17 and ms > p['timer']:\n            late_request(t, a, k, j, app, x, mer, code, ms, told)\n        if len(m.egress) == was:\n"),
    ("        if v6 and ms > p['timer']:\n", "        if v6 and p['R'] < 17 and ms > p['timer']:\n"),
    ("    def one(t, rank, *e):\n        if rank == 3:\n            request(t, *e)\n",
     "    def late_request(t, a, k, j, app, x, mer, code, ms, told):\n"
     "        r = d(s, 38, a, k, j)\n"
     "        no_answer, no_report = r.chance(p['answer_lost']), r.chance(p['report_lost'])\n"
     "        if ms != NEVER:\n"
     "            if no_answer:\n"
     "                n['late_answers_lost'] += 1\n"
     "            elif not later(t + ms, 13, app, a, x, (mer, code, ms)):\n"
     "                n['late_answers_beyond_range'] += 1\n"
     "        if not 0 <= (app - m.P0) % p['N'] - m.auth(a).window_base <= 15:\n"
     "            return\n"
     "        if no_report:\n"
     "            n['advices_lost'] += 1\n"
     "        elif not later(told + 1000 * (1 + d(s, 16, a, k, j).below(p['advice_s'])), 7, app, a, x, (mer, code)):\n"
     "            n['advices_beyond_range'] += 1\n\n"
     "    def one(t, rank, *e):\n        if rank == 3:\n            request(t, *e)\n"
     "        elif rank == 13:\n"
     "            app, a, x, (mer, code, ms) = e\n"
     "            push(LATE(1 + a, app, x, t * 10**6, answer_ms=ms, issuer=1 + a % p['I'], merchant=mer, mcc=code))\n"
     "            n['late_answers'] += 1\n"),
]


def module():
    src = open(six.__file__, encoding='utf-8').read()
    for old, new in EDITS:
        assert src.count(old) == 1, (old, src.count(old))
        src = src.replace(old, new)
    mod = type(sys)('world17')
    mod.__file__ = six.__file__
    sys.modules['world17'] = mod
    exec(compile(src, 'world17', 'exec'), mod.__dict__)
    return mod


world = module()
generate = world.generate
SETTINGS = dict(standin_day2_sum='STANDIN_DAY2_SUM', standin_day3_sum='STANDIN_DAY3_SUM', standin_day4_sum='STANDIN_DAY4_SUM',
                standin_day2_count='STANDIN_DAY2_COUNT', standin_day3_count='STANDIN_DAY3_COUNT', standin_day4_count='STANDIN_DAY4_COUNT')
DEFAULTS = {**six.old.limits, **six.STANDIN, **complete_a.NEW, 'R': V, 'answer_lost': 50, 'report_lost': 50}
standin_days = {**six.standin, **complete_a.NEW, **dict(
    R=V, end=day('2028-04-30'), classes=((1, 1_500), (1, 2_500)), N=512, limit_bands=((1, 100_000, 300_000),),
    outage_permille=60, outage_s=432_000, slow_permille=200, slow=20_000, advice_s=43_200, answer_lost=100, report_lost=30,
    max_amount=15_000, day_sum=20_000, STANDIN_DAY2_SUM=30_000, STANDIN_DAY3_SUM=40_000, STANDIN_DAY4_SUM=45_000,
    day_count=2, STANDIN_DAY2_COUNT=4, STANDIN_DAY3_COUNT=5, STANDIN_DAY4_COUNT=6)}


# -- the version 17 lines of a manifest -----------------------------------------------------------------------------------
def additions(p, recs, n):
    late = sum(r[22] == 1 and r[20] == V for r in recs)
    c = collections.Counter(n)
    return [('standin_day_count', ['%s = %d' % (k, p[v]) for k, v in SETTINGS.items()]),
            ('advice_delay_max_s', ['late_answer_lost_permille = %d' % p['answer_lost'], 'advice_lost_permille = %d' % p['report_lost']]),
            ('records_advice', ['records_late_answer = %d' % late]),
            ('advices_beyond_range', ['%s = %d' % (k, c[k]) for k in ('advices_lost', 'late_answers', 'late_answers_beyond_range', 'late_answers_lost')])]


def six_lines(p=None):
    """The lines of a version 6 manifest that the reader below looks at, behind the lines they follow."""
    p = p or {**six.old.limits, **six.STANDIN, 'R': 6}
    return [l for after, lines in six.additions(p, [], collections.Counter()) for l in ['%s = 0' % after] + lines]


def merged(old, own):
    out = []
    after = dict(own)
    for l in old:
        out.append(l)
        out += after.get(l.split()[0], [])
    return out


ACCEPTED = {**dict.fromkeys(list(SETTINGS)[:3], (0, 99_999_999)), **dict.fromkeys(list(SETTINGS)[3:], (0, 31)),
            'late_answer_lost_permille': (0, 1000), 'advice_lost_permille': (0, 1000)}
COUNTS = 'records_late_answer', 'advices_lost', 'late_answers', 'late_answers_beyond_range', 'late_answers_lost'


def read(lines):
    """What the reader says of the lines of versions 6 and 17: 'accepted' or the exit code 65."""
    names, values = zip(*(line.split(' = ') for line in lines))
    m, new = dict(zip(names, values)), [*ACCEPTED, *COUNTS]
    if len(m) != len(names):
        return 65
    if m['rules_version'] != str(V):
        return 65 if any(k in m for k in new) else six.read(lines)
    follows = {}
    for after, own in additions(DEFAULTS, [], {}):
        for k in (l.split()[0] for l in own):
            follows[k], after = after, k
    for k in new:
        if k not in m or not m[k].isdigit() or m[k] != str(int(m[k])) or names[names.index(k) - 1] != follows[k]:
            return 65
        lo, hi = ACCEPTED.get(k, (0, 2**64 - 1))
        if not lo <= int(m[k]) <= hi:
            return 65
    if int(m.get('outage_max_s', 0)) > 432_000 or int(m.get('standin_day_count', 0)) > 31:
        return 65
    for one in (['standin_day_sum', *list(SETTINGS)[:3]], ['standin_day_count', *list(SETTINGS)[3:]]):
        v = [int(m.get(k, -1)) for k in one]
        if v != sorted(v):
            return 65
    old = [('rules_version = 6' if l.startswith('rules_version') else 'outage_max_s = 1' if l.startswith('outage_max_s') and int(l.split()[-1]) else l)
           for l in lines if l.split()[0] not in new]
    return six.read(old)


# -- properties W21 and W37 ---------------------------------------------------------------------------------------------
def w37(p, recs):
    """The positions of the late answers that break W37: each names a late request that stands before it and whose issuer answers
    at all, has its amount and its payload, is stamped with the request's time plus the answer time, and is the only one for it."""
    asked, seen, bad = {}, set(), []
    for i, r in enumerate(recs):
        if r[22] != 1:
            continue
        app = u(r, 68, 4)
        if r[20] == 2:
            asked.setdefault(app, r)
        if r[20] == V:
            q = asked.get(app)
            if (app in seen or q is None or not p['timer'] < u(q, 80, 4) < NEVER or q[24:32] != r[24:32] or q[64:128] != r[64:128]
                    or u(r, 8, 8) != u(q, 8, 8) + u(q, 80, 4) * 10**6):
                bad.append(i)
            seen.add(app)
    return bad


# -- the floor of the set --------------------------------------------------------------------------------------------------
def floor(p, made=None):
    recs, par, n = made or generate(p)
    m, daily = Model(**par), Model(**{**par, 'R': 6})
    A, N = p['accounts'], p['N']
    found, seen = collections.Counter(), collections.Counter()
    today = [[0, 0] for _ in range(A)]                      # what a daily reset would have counted, and a count without a mark
    waiting = {}
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        if kind == 2:
            a, q = divmod(u(r, 68, 4) - m.P0, N)
            s, x = m.auth(a), u(r, 24, 8)
            was = day_of(m.block(s)), s.standin_sum, m.count(s), s.open_to_buy - s.holds_window
        before = m.slot(0).standin_breaks, [m.block(m.auth(a)) for a in range(A)]
        got = m.push(r)
        if kind == 2 and got in ('code 6', 'code 7'):
            d, total, count, left = was
            found[f'{"approved" if got == "code 6" else "refused"} by the network on day {d or 1} of a block'] += 1
            fits = x <= p['max_amount'] and today[a][0] + x <= p['day_sum'] and today[a][1] < p['day_count']
            found['refused by the block, approved by a limit that starts again each day'] += got == 'code 7' and fits
            found['approved by the block, refused by the limits of day 1'] += got == 'code 6' and (total + x > p['day_sum'] or count >= p['day_count'])
            if got == 'code 6':
                today[a] = [today[a][0] + x, today[a][1] + 1]
        if kind == 2 and got == 'code 2':
            held = sum(m.approval(a, s.window_base + i).request_amount for i in range(16) if s.decision_log >> 4 * i & 15 == 12 and s.window_base + i < N)
            found['refused by the issuer only because of a late yes in its window'] += held > 0 and x <= was[3] + held
        if kind == V:
            seen[got] += 1
        if kind == 7:
            q = m.slot(u(r, 16, 4))
            found['report of a refusal'] += q.response == 7
            found['report after the mark'] += bool(q.flags & 32)
        if r[22] == 0xFC:
            if got == 'tick' and u(r, 8, 8) % (DAY * 10**6) == 0:
                today = [[0, 0] for _ in range(A)]
            for a, b in enumerate(before[1]):
                if b and not m.block(m.auth(a)):
                    found['a block ends after day 4' if b == 4 else f'a block ends after an answer in time on day {day_of(b)}'] += 1
            found['breaks'] += m.slot(0).standin_breaks - before[0]
        if r[22] == 0xFF:
            for a in range(A):
                b = m.block(m.auth(a))
                found[f'at a barrier a block on day {day_of(b)}'] += b > 0
    end = [m.approval(a, q) for a in range(A) for q in range(N)]
    states = collections.Counter(f'response {q.response}, state {q.state}, flags {q.flags}' for q in end if q.response in (6, 12))
    return {'records': len(recs), **dict(sorted(n.items())), 'late answers': dict(seen), **dict(sorted(found.items())),
            'at the end': dict(sorted(states.items())), 'blocks open at the end': sum(m.block(m.auth(a)) > 0 for a in range(A))}


# -- the mutation kinds 164 to 173 -------------------------------------------------------------------------------------------
KINDS = {164: 'late_answer_lost', 165: 'late_answer_repeated', 166: 'late_answer_after_step', 167: 'late_answer_before_request', 168: 'late_answer_changed',
         169: 'late_answer_other_issuer', 170: 'late_answer_payload_nonzero', 171: 'late_answer_bad_timestamp', 172: 'late_answer_stray', 173: 'late_answer_invented'}


def mutated(p, recs, k, value=None, pick=0):
    """One mutation on its `pick`-th target -> (records, targets there were)."""
    recs = list(recs)
    is_ = lambda r, c: r[22] == 1 and r[20] == c
    decide = {}
    for i, r in enumerate(recs):
        if is_(r, 2): decide.setdefault(u(r, 68, 4), i)
    ms = lambda i: u(recs[i], 80, 4)
    if k <= 171:
        targets = [i for i, r in enumerate(recs) if is_(r, V)]
    elif k == 172:                                           # a request that its issuer answered in time
        targets = [i for i in decide.values() if ms(i) <= p['timer']]
    else:                                                   # one that its issuer never answers
        targets = [i for i in decide.values() if ms(i) == NEVER]
    if not targets:
        return recs, 0
    i = targets[pick % len(targets)]
    r = recs[i]

    def put(r, off, b):
        x = bytearray(r)
        x[off:off + len(b)] = b
        return seal(x)
    if k == 164: del recs[i]
    if k == 165: recs.insert(i + 1, r)
    if k == 166:
        recs.insert(next(j for j in range(i, len(recs)) if recs[j][22] == 0xFC) + 1, r)
        del recs[i]
    if k == 167:
        del recs[i]
        recs.insert(decide[u(r, 68, 4)], r)
    if k == 168: recs[i] = put(r, 24, (1 if u(r, 24, 8) != 1 else 2).to_bytes(8, 'little'))
    if k == 169: recs[i] = put(r, 78, ((u(r, 78, 2) + 1) % 65_536).to_bytes(2, 'little'))
    if k == 170: recs[i] = put(r, 84 + value, b'\1')
    if k == 171: recs[i] = put(r, 8, value.to_bytes(8, 'little'))
    if k >= 172: recs.insert(i + 2, LATE(u(r, 64, 4), u(r, 68, 4), u(r, 24, 8), u(r, 8, 8) + 1, answer_ms=u(r, 80, 4), issuer=u(r, 78, 2)))
    return recs, len(targets)


def attacks(p, made):
    recs, par, _ = made

    def run(recs):
        m, tables = Model(**par), []
        for r in recs:
            m.push(r)
            if r[22] == 0xFF:
                tables.append(m.table())
        return m, tables
    m0, t0 = run(recs)
    ok, end = True, (p['end'] + 1) * DAY * 10**6
    for k in KINDS:
        for v in {170: (0, 43), 171: (p['start'] * DAY * 10**6 - DAY * 10**6 - 1, end)}.get(k, (None,)):
            same = dead = breaks = 0
            for pick in range(8):
                got, total = mutated(p, recs, k, v, pick * 11)
                m, t = run(got)
                same += t == t0 and m.egress == m0.egress
                dead += len(m.dlq)
                breaks += bool(w37(p, got))
            ok &= total > 0 and dead == 8 * (k in (170, 171))
            ok &= same == 8 if k in (165, 172) else same < 8
            print('kind', k, KINDS[k], '' if v is None else v, 'targets', total, 'of 8: as the base', same, 'dead letters', dead, 'break W37', breaks)
    return ok


FLOOR = {'refused by the block, approved by a limit that starts again each day': 5, 'approved by the block, refused by the limits of day 1': 5,
         'refused by the issuer only because of a late yes in its window': 1, 'report of a refusal': 5, 'report after the mark': 1, 'breaks': 1,
         'a block ends after day 4': 1, **{f'a block ends after an answer in time on day {k}': 1 for k in (1, 2, 3)},
         **{f'at a barrier a block on day {k}': 3 for k in (2, 3, 4)}, **{f'approved by the network on day {k} of a block': 1 for k in (1, 2, 3, 4)}}


def main():
    a, b = world.generate(six.standin)[0], six.generate(six.standin)[0]
    print('standin at version 6: made as by standin_world.py', a == b, hashlib.sha256(b''.join(a)).hexdigest())
    made = generate(standin_days)
    recs, par, n = made
    got = floor(standin_days, made)
    for what, v in got.items():
        print('standin-days:', what, v)
    low = [k for k, v in FLOOR.items() if got.get(k, 0) < v]
    print('standin-days: sha256', hashlib.sha256(b''.join(recs)).hexdigest(), 'breaks W21 at', six.w21(standin_days, recs), 'breaks W37 at', w37(standin_days, recs), 'below the floor', low)
    quiet = {**standin_days, 'answer_lost': 0, 'report_lost': 0, 'advice_s': 1, 'outage_permille': 0, 'end': day('2028-02-29')}
    still = floor({**quiet, 'outage_permille': standin_days['outage_permille']}).get('breaks')
    none = floor(quiet)
    print('no loss and a delay of a second: breaks', still, 'without a silence', none.get('breaks'), 'of blocks', none.get('a block ends after an answer in time on day 1'))
    return a == b and none.get('breaks') == 0 < still and not low and not six.w21(standin_days, recs) and not w37(standin_days, recs) and attacks(standin_days, made)


if __name__ == '__main__':
    sys.exit(not main())
