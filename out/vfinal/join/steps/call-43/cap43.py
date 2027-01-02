"""Call 43, the wrong run that no copy of cure43.py names (dense43.py late, seed 4331031): what stays of a refund is at most what the
refund takes off (PAYOUT-143).  python3 cap43.py [SEED ...]
The smallest case, built by hand, with a refund of X cents that is taken back, that stands, and that never comes; a step after each record
and a step a day; and the same on a copy of model A in which what stays has no upper bound (a diagnosis, not a rule)."""
import sys
import rdense
from rdense import *
import rlate
import cured

FREE = cured.make(('return out, max(-r.debit, min(r.refund_amount - r.debit, stays))', 'return out, max(-r.debit, stays)'))


def case(x, back=True, second=True, first=50000, late=True):
    d = 24
    rows = [(9, 'ask', lambda k: k.ask(0, 0, 400000), None), (10, 'part', lambda k: k.clear(0, 0, 200000, 0, 1), None),
            (d + 9, 'claim 0 100000', lambda k: k.claim(0, 0, 0, 100000, 1, 0, 0, 3), None), (d + 11, 'claim 1 100000', lambda k: k.claim(0, 1, 0, 100000, 1, 0, 0, 1), None),
            (d + 15, 'refund 0 %d' % first, lambda k: k.refund(0, 0, 0, first), 0), (2 * d + 1, 'verdict 0 100000', lambda k: k.verdict(0, 0, 100000, 1), None),
            (2 * d + 9, 'refund 1 %d' % x, lambda k: k.refund(0, 1, 0, x), 1), (3 * d + 2, 'last part', lambda k: k.clear(0, 0, 200000, 1, 0), None),
            (3 * d + 3, 'verdict 1 100000', lambda k: k.verdict(0, 1, 100000, 1), None), (3 * d + 9, 'back 1', lambda k: k.take_back(0, 1, x, 2), 1)]
    return [r for r in rows if (back or r[1] != 'back 1') and (second or r[3] != 1) and (late or r[1] != 'last part')]


def show(what, m):
    print('   %-44s owed %7d | disputes (state, disputed, credited, refunded)' % (what, m.ledger(0).posted_balance), [(d.state, d.disputed, d.credited, d.refunded) for d in m.disputes(0)],
          '| refunds (state, amount, debit, stays, posted_then)', [(r.state, r.refund_amount, r.debit, r.stays, r.posted_then) for r in m.refunds(0) if r.state], flush=True)


if __name__ == '__main__':
    for x in (10000, 1):
        for sp in (0, 1):
            print('== a refund of', x, 'between the two verdicts;', 'one step a day' if sp else 'a step after each record')
            for what, rows in (('it is taken back', case(x)), ('it stands', case(x, back=False)), ('it never comes', case(x, second=False)),
                               ('taken back, and no part is posted later', case(x, late=False)), ('never comes, and no part is posted later', case(x, second=False, late=False))):
                a = rdense.run(rows, joined_a.Model, sparse=sp)
                b = rdense.run(rows, joined_b.Model, sparse=sp)
                show(what + (' (A and B differ)' if bytes(a.t) != bytes(b.t) else ''), a)
            show('taken back, what stays without its bound', rdense.run(case(x), FREE, sparse=sp))
    for s in map(int, sys.argv[1:]):
        rows = rlate.late(s)
        keep = joined_a.Model
        q = rdense.judge(rows)
        joined_a.Model = FREE
        f = rdense.judge(rows)
        joined_a.Model = keep
        print('seed', s, 'as the rules are:', q[:2], '| what stays without its bound:', f[:2], flush=True)
