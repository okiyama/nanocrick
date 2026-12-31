"""Worlds with silent issuers and what the later versions bring, in place of the oracle a joined model: the generator of
../stand-in/standin_world.py, which reads for a clearing what ../approval-parts/parts_world.py says that a merchant sends, for an opening
and a payment what ../interest/interest_world.py says, and for a refund what ../refunds/refunds_world.py says.

python3 joined_world.py [SET]   for each set: the counts, its floor, the joined models beside each other after every record, and the wrong
                                programs of joined_misread.py: each has to be noticed on it
    standin-parts      version 7: `standin` with parts and reversals (world-design.md 15) and four steps a day
    standin-interest   version 8: the same with rates, accounts that lapse, and two months more
    standin-refunds    version 9: the same with refunds

Without parts, reversals, rates and refunds the stream is that of the version 6 generator, byte for byte."""
import collections
import hashlib
import os
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE] + [os.path.join(HERE, '..', d) for d in ('refunds', 'interest', 'approval-parts', 'year-change', 'stand-in', 'mid-year-rule')]
import interest_world
import joined_a
import joined_b
import joined_misread as misread
import parts_world
import refunds_world
import standin_world
from joined_a import u

READ = [
    ("        if not later(c, 4, app, a, x, (mer, code)):\n            n['clearings_beyond_range'] += 1\n",
     "        what, todo = messages(p, a, k, j, x, t, c)\n        n['approvals ' + what] += 1\n"
     "        for q, rank, y, part, more in todo:\n"
     "            if not later(q, 8 if rank == 7 else 4, app, part, a, y, more, (mer, code)):\n"
     "                n[('clearings' if rank == 4 else 'reversals') + '_beyond_range'] += 1\n"
     "        cleared = [(q, y) for q, rank, y, _, _ in todo if rank == 4]\n"
     "        for q, y, named in refunds(p, a, k, j, sum(y for _, y in cleared), max(cleared)[0], d) if cleared and p['R'] >= 9 else ():\n"
     "            n['refunds_beyond_range'] += not later(q, 9, a, app, y, named, (mer, code))\n"),
    ("        elif rank in (4, 7):\n",
     "        elif rank in (4, 8):\n            app, part, a, y, more, (mer, code) = e\n"
     "            kw = dict(issuer=1 + a % p['I'], merchant=mer, mcc=code)\n"
     "            push(PART(1 + a, app, y, t * 10**6, part, more, **kw) if rank == 4 else REVERSE(1 + a, app, y, t * 10**6, **kw))\n"
     "            n['clearings' if rank == 4 else 'reversals'] += 1\n"
     "        elif rank == 9:\n            a, app, y, named, (mer, code) = e\n"
     "            push(REFUND(m.Q0 + a * m.F + back[a], 1 + a, app if named else 0, y, t * 10**6, issuer=1 + a % p['I'], merchant=mer, mcc=code))\n"
     "            back[a] += 1\n            n['refunds'] += 1\n"
     "        elif rank == 7:\n"),
    ("push(OPENACC(1 + a, lim, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6))",
     "push(opened(OPENACC(1 + a, lim, cycle[a], (p['start'] * DAY - p['P'] * 1000) * 10**6), rate(p, a) if p['R'] >= 8 else 0))"),
    ("        if x <= 0:\n", "        if p['R'] >= 8 and how == 'full':\n            x = paid(p, a, closing, b, mi)\n        if x <= 0:\n"),
    ("    n = collections.Counter()\n", "    n, back = collections.Counter(), [0] * A\n"),
    ("    par = parameters(p)\n", "    par = {**parameters(p), **({'F': p['F']} if p['R'] >= 9 else {})}\n")]


def joined():
    text = open(standin_world.__file__, encoding='utf-8').read()
    for old, new in READ:
        assert text.count(old) == 1, (text.count(old), old)
        text = text.replace(old, new)
    mod = type(sys)('standin_world_joined')
    mod.__file__ = standin_world.__file__
    exec(compile(text, mod.__file__, 'exec'), mod.__dict__)
    mod.__dict__.update(Model=type('World', (joined_a.Model,), {'slot': joined_a.Model.at}), PART=parts_world.PART, REVERSE=parts_world.REVERSE, REFUND=refunds_world.REFUND, messages=parts_world.messages,
                        refunds=refunds_world.refunds, rate=interest_world.rate, paid=interest_world.answer,
                        opened=lambda r, v: joined_a.seal(r[:66] + v.to_bytes(2, 'little') + r[68:]))
    return mod


generate = joined().generate
parts = {**standin_world.standin, **parts_world.PARTS, **dict(R=7, P=21_600, part_split=700, open=350, reversal=200)}   # P: with two steps a day row 5 is empty
interest = {**parts, **interest_world.RATES, **dict(R=8, end=interest_world.day('2028-05-15'), N=512, **{k: interest_world.bearing[k] for k in ('rate_bands', 'lapse', 'cent', 'payers')})}
refunds = {**interest, **refunds_world.REFUNDS, **dict(R=9, F=256, refund=500, refund_halves=300, refund_partial=600, refund_unnamed=200, refund_excess=150, refund_days=20)}
SETS = {'standin-parts': parts, 'standin-interest': interest, 'standin-refunds': refunds}
MISSED = 'INTEREST-020', 'REFUND-086', 'REFUND-048'        # the days of a step after missed TICKs, and these worlds miss none; a late fee above a minimum that a refund lowered, and the set has none
WRONG = {'standin-parts': [p for p in misread.A[1:6]]}
WRONG['standin-interest'] = WRONG['standin-parts'] + [p for p in misread.A if p[2].startswith('INTEREST') and p[2] not in MISSED]
WRONG['standin-refunds'] = WRONG['standin-interest'] + [p for p in misread.A if p[2].startswith('REFUND') and p[2] not in MISSED]

FLOOR = {
    'standin-parts': {1: 'advised before its first part, two steps or more post to it, no flag', 2: 'one step takes the advice and the first part, and leaves it open',
                      3: 'a step before the advice finds a partial reversal, and the hold is the rest after it', 4: 'expires with something posted and no flag',
                      5: 'a part posted before the advice on the day of the request, and a later request of that day is refused for the sum or the number',
                      '6a': 'ends with flags 1', '6b': 'ends with flags 5'},
    'standin-interest': {7: 'posted to in a cycle that is charged', 8: 'the same before its advice', 9: 'the same after a partial reversal', 10: 'the same by two steps or more'},
    'standin-refunds': {11: 'refunded, all of it from the running cycle', 12: 'refunded, all of it from older ones', 13: 'refunded, some of each',
                        14: 'refunded in a cycle that is charged', 15: 'refunded after a part that came before its advice', 16: 'refunded after a partial reversal',
                        17: 'refunded with an account past due, before the due test'}}


def lines(name):
    names = list(FLOOR)[:list(SETS).index(name) + 1]
    return {k: v for n in names for k, v in FLOOR[n].items()}


def floor(p, made):
    """-> {situation of FLOOR: the approvals by the network}, {flags at the end: approvals by the network}"""
    recs, par, _ = made
    m, day = joined_a.Model(**par), 86_400 * 10**9
    found, asked, was, steps, early, advised = collections.defaultdict(set), {}, {}, collections.Counter(), collections.defaultdict(set), {}
    charged, credited = collections.Counter(), set()
    for r in recs:
        named = m.resolve(r) if m.R >= 21 else r
        kind, h, t, sent = u(r, 20, 2) if r[22] == 1 else 0, u(named, 68, 4), u(r, 8, 8), len(m.egress)
        if kind == 2:
            au = m.auth((h - m.P0) // m.N)
            total, count = au.standin_sum, au.byte38 & 31 if m.R >= 17 else au.byte38
        if r[22] == 0xFC:
            grace = [(m.ledger(a).grace, m.ledger(a).cycles_closed) for a in range(m.A)]
        m.push(r)
        if kind == 2 and u(r, 80, 4) > m.STANDIN_TIMER_MS:
            a, x = (h - m.P0) // m.N, u(r, 24, 8)
            if len(m.egress) > sent:
                asked[h] = t // day
            elif x <= m.STANDIN_MAX_AMOUNT and (total + x > m.STANDIN_DAY_SUM or count == m.STANDIN_DAY_COUNT):
                found[5] |= early[a, t // day]
        if r[22] != 0xFC:
            continue
        for h, d in asked.items():
            q, (state, legs, posted) = m.at(h), was.get(h, (0, 0, 0))
            a = (h - m.P0) // m.N
            if q.posted > posted:
                steps[h] += 1
                if not posted:
                    advised[h] = legs & 4
                    if q.legs & 4 and not legs & 4 and q.state == 1:
                        found[2].add(h)
                if not q.legs & 4 and t // day == d:        # the step at midnight ends the day
                    early[a, d].add(h)
                if m.R >= 8 and grace[a][0] & 1:
                    charged[h] += 1
                    found[7].add(h)
                    found[8] |= {h} if not q.legs & 4 else set()
                    found[9] |= {h} if q.reversed_amount else set()
                    found[10] |= {h} if charged[h] > 1 else set()
            if q.state == 1 and state == 0 and legs & 32 and not legs & 4 and q.hold == q.request_amount - q.reversed_amount < q.request_amount:
                found[3].add(h)
            was[h] = q.state, q.legs, q.posted
        for a in range(m.A if m.R >= 9 else 0):
            for k, f in enumerate(m.refunds(a)):
                if f.state and (a, k) not in credited:
                    credited.add((a, k))
                    h = f.approval_slot
                    if h in asked:
                        q, new = m.at(h), f.new_part
                        found[11 if new == f.refund_amount else 13 if new else 12].add(h)
                        found[14] |= {h} if grace[a][0] & 1 else set()
                        found[15] |= {h} if q.flags & 1 else set()
                        found[16] |= {h} if q.reversed_amount else set()
                        c = m.ledger(a).cycles_closed
                        found[17] |= {h} if c and m.statement(a, c - 1).due_day > f.credited_day and m.statement(a, c - 1).new_balance > 0 else set()
    flags = collections.Counter(m.at(h).flags for h in asked)
    for h in asked:
        q = m.at(h)
        found[1] |= {h} if advised.get(h) and steps[h] > 1 and not q.flags else set()
        found[4] |= {h} if q.state == 4 and q.posted and not q.flags else set()
        found['6a'] |= {h} if q.flags == 1 else set()
        found['6b'] |= {h} if q.flags == 5 else set()
    return found, dict(sorted(flags.items()))


def marks(make, par, recs):
    m, out = make(par), []
    for r in recs:
        m.push(r)
        out.append(misread.mark(m))
    assert not m.dlq
    return out


def main(only=None):
    none = {**standin_world.standin, **parts_world.PARTS, 'R': 7, 'part_split': 0, 'reversal': 0}
    good = generate(none)[0] == standin_world.generate(standin_world.standin)[0]
    print('without parts and reversals the stream of `standin`:', good)
    for name in [only] if only else SETS:
        made = generate(SETS[name])
        recs, par, n = made
        found, flags = floor(SETS[name], made)
        print('\n%s: %d records, sha256 %s' % (name, len(recs), hashlib.sha256(b''.join(recs)).hexdigest()))
        print('  ' + ', '.join('%s %d' % (k.replace('_', ' '), v) for k, v in sorted(n.items())))
        for k, text in lines(name).items():
            print('  floor %s, %s: %d' % (k, text, len(found[k])))
            good &= len(found[k]) > 0
        print('  approvals by the network by flags at the end:', flags)
        base = marks(lambda p: joined_a.Model(**p), par, recs)
        same = base == marks(lambda p: joined_b.Model(**p), par, recs)
        print('  A and B the same after every record:', same)
        good &= same
        for wrong, _, line, *edits in WRONG[name]:
            got = marks(misread.planted('A', edits), par, recs)
            at = next((i for i, (x, y) in enumerate(zip(base, got)) if x != y), None)
            print('  %s (%s): %s' % (wrong, line, 'nothing' if at is None else 'record %d' % at), flush=True)
            good &= at is not None
    return good


if __name__ == '__main__':
    sys.exit(not main(*sys.argv[1:]))
