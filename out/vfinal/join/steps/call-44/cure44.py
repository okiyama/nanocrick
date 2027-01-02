"""Call 44, the cure of B-138 tried on copies of both models and not built: what stays of a refund that is taken back is bounded by
what the refund cost the disputes (all that the play again of PAYOUT-146 finds missing), not by what the refund takes off.
JOINED set; PYTHONPATH has the folder call-43.
python3 cure44.py case                    the case of CD31 (cap43.case) with 10,000 and with 1 cent, on the copies, A beside B
python3 cure44.py runs DRAW FIRST N [daily]   DRAW dense or late (call 43's draws on one purchase): each seed judged as built and on the
                                          copy of model A (balance against the same records without the refunds taken back), and the
                                          copies of A and B compared
python3 cure44.py rows                    every example of versions-together-examples.md on the copies: which values change"""
import collections
import sys
import rdense
from rdense import *
import rlate
import cured
import cap43

FREE_A = cured.make(('return out, max(-r.debit, min(r.refund_amount - r.debit, stays))', 'return out, max(-r.debit, stays)'))
FREE_B = cured.make(('stays = max(-self.g(z, 28, 4), min(net, kept - mine + self.returned_twice(a, item, z)))',
                     'stays = max(-self.g(z, 28, 4), kept - mine + self.returned_twice(a, item, z))'), which='b')

# the cure that the ruling names: bounded by what the refund cost the disputes (how far it raised their `refunded` above what the play again
# gives them without it), or by what it takes off, whichever is more
COST_A = cured.make(('return out, max(-r.debit, min(r.refund_amount - r.debit, stays))',
                     'return out, max(-r.debit, min(max(r.refund_amount - r.debit, sum(max(0, d.refunded - out[o][0]) for o, d in ds.items())), stays))'))
COST_B = cured.make(('stays = max(-self.g(z, 28, 4), min(net, kept - mine + self.returned_twice(a, item, z)))',
                     'stays = max(-self.g(z, 28, 4), min(max(net, sum(max(0, self.cases(a)[k].refunded - story[k][0]) for k in story)), kept - mine + self.returned_twice(a, item, z)))'), which='b')
if len(sys.argv) > 2 and sys.argv[-1] == 'cost':
    FREE_A, FREE_B = COST_A, COST_B
    sys.argv.pop()


def c1(x=1, back=True, second=True):
    rows = [(9, 'ask', lambda k: k.ask(0, 0, 300000), None), (10, 'part', lambda k: k.clear(0, 0, 200000, 0, 1), None),
            (34, 'claim 0 150000', lambda k: k.claim(0, 0, 0, 150000, 1, 0, 0, 3), None), (35, 'claim 1 50000', lambda k: k.claim(0, 1, 0, 50000, 1, 0, 0, 1), None),
            (58, 'refund 0 100000', lambda k: k.refund(0, 0, 0, 100000), 0), (106, 'refund 1 %d' % x, lambda k: k.refund(0, 1, 0, x), 1),
            (108, 'verdict 0 150000', lambda k: k.verdict(0, 0, 150000, 1), None), (109, 'verdict 1 50000', lambda k: k.verdict(0, 1, 50000, 1), None),
            (129, 'last part', lambda k: k.clear(0, 0, 100000, 1, 0), None), (130, 'back 1', lambda k: k.take_back(0, 1, x, 2), 1)]
    return [r for r in rows if (back or r[1] != 'back 1') and (second or r[3] != 1)]


if sys.argv[1] == 'cost':
    for title, rows, never in (('CD31 (cap43.case)', cap43.case(10000), cap43.case(10000, second=False)), ('CD31 with one cent', cap43.case(1), cap43.case(1, second=False)),
                               ('C1: CD26 with a second refund of one cent', c1(), c1(second=False)), ('CD26 itself (the refund of 200,000)', c1(200000), c1(200000, second=False))):
        print('==', title)
        for name, ma, mb in (('built', joined_a.Model, joined_b.Model), ('FREE ', FREE_A, FREE_B), ('COST ', COST_A, COST_B)):
            a, b = rdense.run(rows, ma), rdense.run(rows, mb)
            cap43.show(name + ' taken back' + (' (A AND B DIFFER)' if bytes(a.t) != bytes(b.t) else ''), a)
        cap43.show('the refund never comes', rdense.run(never, joined_a.Model))
    sys.exit()
if sys.argv[1] == 'case':
    for x in (10000, 1):
        for sp in (0, 1):
            print('== a refund of', x, 'between the two verdicts;', 'one step a day' if sp else 'a step after each record')
            for what, rows in (('it is taken back', cap43.case(x)), ('it stands', cap43.case(x, back=False)), ('it never comes', cap43.case(x, second=False))):
                for name, ma, mb in (('built', joined_a.Model, joined_b.Model), ('cure ', FREE_A, FREE_B)):
                    try:
                        a, b = rdense.run(rows, ma, sparse=sp), rdense.run(rows, mb, sparse=sp)
                        cap43.show(name + ' ' + what + (' (A AND B DIFFER)' if bytes(a.t) != bytes(b.t) else ''), a)
                    except Exception as e:
                        print('   ', name, what, 'STOPS', type(e).__name__, e)
elif sys.argv[1] == 'runs':
    kind, first, n = sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    sp = int('daily' in sys.argv)
    draw = {'dense': rdense.draw, 'late': rlate.late}[kind]
    seen, stops, ab = collections.Counter(), [], []
    keep = joined_a.Model
    for s in range(first, first + n):
        rows = draw(s)
        w0, x0, a0, _ = rdense.judge(rows, sparse=sp)
        try:
            joined_a.Model = FREE_A
            w1, x1, a1, _ = rdense.judge(rows, sparse=sp)
            joined_a.Model = keep
            b1 = rdense.run(rows, FREE_B, sparse=sp)
            if bytes(b1.t) != bytes(a1.t):
                ab.append(s)
        except Exception as e:
            joined_a.Model = keep
            stops.append((s, type(e).__name__, str(e)[:60]))
            seen['the copy stops'] += 1
            continue
        seen['built %s, cure %s' % (w0, w1)] += 1
        if w0 == 'wrong' or w1 == 'wrong' or bytes(a0.t) != bytes(a1.t):
            print('seed %d | built %s %s | cure %s %s | tables %s' % (s, w0, x0, w1, x1, 'differ' if bytes(a0.t) != bytes(a1.t) else 'equal'), flush=True)
    print('cure44 %s %s seeds %d to %d: %d runs' % (kind, 'one step a day' if sp else 'a step after each record', first, first + n - 1, n), dict(sorted(seen.items())),
          '| copies of A and B differ:', ab, '| stops:', stops, flush=True)
else:
    import joined_cases as c
    import joined_rows
    for which, built, free in (('A', joined_a.Model, FREE_A), ('B', joined_b.Model, FREE_B)):
        n = 0
        for name, case in joined_rows.cases().items():
            try:
                got = c.play(lambda p: free(**p), case)
            except Exception as e:
                got = (0, [('STOPS', type(e).__name__, str(e)[:80])])
            if got[1]:
                n += 1
                print('model', which, name, 'changes:', got[1][:4])
        print('model', which, 'copy:', n, 'examples change')
