import sys; sys.dont_write_bytecode = True
from exact_rule import *
for s in map(int, sys.argv[1:]):
    p, w1, w0, wrongs = twin(s); cc = w1.ledger(0).cycles_closed; J, K = w1.judge(0), w0.judge(0)
    print('seed', s, 'rate', w1.auth(0).rate, 'gap', w1.ledger(0).posted_balance - w0.ledger(0).posted_balance)
    for (a, j), (x, t, e) in sorted(w1.x.items()):
        print('  S%d amount %d due %d counted-from %d entered %d next closing %d' % (j, x, w1.statement(0, j).due_day, t, e, w1.statement(0, j + 1).closing_day if j + 1 < cc else 0), '-> AFTER THE NEXT CUT' if j + 1 < cc and e > w1.statement(0, j + 1).closing_day else '', 'corrected', w1.page(0, j).corrected_day, 'fees_back', w1.page(0, j).fees_back)
    for c in range(cc):
        f = [(n, getattr(w1.statement(0, c), n), getattr(w0.statement(0, c), n)) for n in ('new_balance', 'payments', 'late_fee', 'interest_sum', 'minimum_due')]; print('   S%d close %d' % (c, w1.statement(0, c).closing_day), [x for x in f if x[1] != x[2]], 'judged', J[c][1:] if J[c][1:] != K[c][1:] else '=', K[c][1:] if J[c][1:] != K[c][1:] else '', 'waived', w1.page(0, c).waived, w0.page(0, c).waived)
