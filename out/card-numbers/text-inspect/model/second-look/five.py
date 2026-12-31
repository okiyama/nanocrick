import sys; K = '/tmp/claude-1000/s/932045526554/scratchpad/numbers-inspect.Ldch/t2/gym/card-year/third-model/card-numbers/'; sys.path[:0] = [K]
import numbers_check as c, collections
wide = c.kills.wide(); right = c.outcome(c.new_b, *wide)
for what, *pairs in c.W:
    if any(s in what for s in ('hundreds', 'low 32', 'seven apart', 'more than nine', 'outside the year')):
        mk = lambda d, mod=c.planted_module(pairs): c.new_b(d, mod)
        print(what, '| examples', [s.split('.')[0] for s in c.ex.sections() if c.ex.wrong(s, mk)], '| stream wide', c.outcome(mk, *wide) != right, flush=True)
