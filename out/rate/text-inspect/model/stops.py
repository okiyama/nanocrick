"""Second look: at which single stop is the misreading 'the offer's grace (or the accrued sum) is kept beside the table' seen?  stops.py DIR"""
import sys, struct; sys.path.insert(0, sys.argv[1])
import rate_check as rc, rate_examples as ex
W = {w[0]: w[1:] for w in rc.W}
for what in ("the offer's grace is kept beside the table", 'the accrued sum is kept beside the table'):
    mod = rc.plant(W[what]); mk = lambda d: rc.new_b(d, mod)
    for name in ('27', '2', '8', '28'):
        d, recs, _ = ex.records(ex.named(name)); at = rc.five.d_ok(recs); right = rc.lives(rc.new_b, d, recs, [])
        seen = [k + 1 for k, i in enumerate(at) if rc.lives(mk, d, recs, [i]) != rc.lives(rc.new_b, d, recs, [i])]
        run = {'27': (20, 57), '28': (15, 20)}.get(name)
        both = rc.lives(mk, d, recs, [at[k - 1] for k in run]) != rc.lives(rc.new_b, d, recs, [at[k - 1] for k in run]) if run else None
        print(what, '| T' + name, '| seen when stopped once at epoch', seen, '| at both stops of its line Run', run, both, '| never stopped', rc.lives(mk, d, recs, []) != right)
