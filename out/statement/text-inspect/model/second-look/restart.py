"""My streams with the process ended at every barrier: only the bytes of the table go on. Also: does any part of what goes back ever fall below 0?"""
import sys; sys.dont_write_bytecode = True
from collections import Counter
import gen
from cardrules import Model, Params, resume
c = Counter()
for s in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[1])):
    d, recs = gen.make(s); p = Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS'], 65535, 65535); a = Model(22, p); b = Model(22, p); neg = 0
    for r in recs:
        x, y = a.apply(r), b.apply(r); assert x == y or 'dead' in (x[0], y[0])
        if x == 'checkpoint': c['barriers'] += 1; c['differ'] += a.table != b.table; neg = neg or getattr(b, 'negative', 0); b = resume(b)
    c['streams'] += 1; c['last table differs'] += a.table != b.table; c['a part rose'] += bool(getattr(a, 'negative', 0))
print(dict(c))
