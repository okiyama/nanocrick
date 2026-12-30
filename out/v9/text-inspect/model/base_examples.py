"""Examples of versions 4, 5 and 7 through the author's version 9 models in place of the older ones."""
import sys; sys.dont_write_bytecode = True
W = sys.argv[1] + '/gym/card-year/third-model/'; sys.path[:0] = [W + 'refunds', W + 'approval-parts', W + 'mid-year-rule', W + 'approval-life']
import refunds_check as rc, parts_check as pc, parts_examples as px, limit_check as lc
for lab, mod, ex in (('7', pc, px), ('5', lc, lc.ex)):
    for nm, make in (('a', rc.new_a), ('b', rc.new_b)):
        res = []
        for s in ex.sections():
            try: res.append((s.split(':')[0], *ex.example(s, make)))
            except Exception as e: res.append((s.split(':')[0], 0, repr(e)[:150]))
        print('version', lab, 'examples, refunds_' + nm, sum(not r[2] for r in res), 'of', len(res), sum(r[1] for r in res), 'values', [(r[0], r[2]) for r in res if r[2]][:3])
