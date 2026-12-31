import sys; sys.dont_write_bytecode = True
import functools
from stated_v22 import *; from cardrules.inv22 import *
for name, _, body in examples(open(FILE).read()):
    if not re.search(r'^Run: ', body, re.M): continue
    p, ev, _ = build(re.search(r'^Run: (.*)$', body, re.M)[1]); 
    for R in (22, 8):
        m = Model(R, p); J = Journal(); ck = Checker22(); bad = set()
        for t, k, _, r in ev:
            o = m.apply(r); J.note(r, o, m)
            if o == 'checkpoint': n = locals().get('n', 0) + 1; bad |= ck.check(m, J if n % 4 == 0 or t == ev[-1][0] else None)
        if bad: print(name, R, sorted(bad, key=str)[:6])
print('done')
