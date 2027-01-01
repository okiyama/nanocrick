"""Both joined models, table for table, on the two kinds of streams."""
import sys, collections
import back, back2
from back import *
import joined_b as jb
def check(recs, par):
    a, b = ja.Model(**par), jb.Model(**par)
    for x in recs:
        a.push(x); b.push(x)
        if x[22] == 0xFC and bytes(a.t) != bytes(b.t):
            odd = [h for h in range(0, len(a.t), 64) if a.t[h:h + 64] != b.t[h:h + 64]]
            return 'differ', (int.from_bytes(x[8:16], 'little') // DAY_NS - 21183, [(a.kind(h // 64), [(f, getattr(ja.Slot(a.t, h // 64, a.kind(h // 64)), f), getattr(ja.Slot(b.t, h // 64, a.kind(h // 64)), f)) for f in ja.F[a.kind(h // 64)] if getattr(ja.Slot(a.t, h // 64, a.kind(h // 64)), f) != getattr(ja.Slot(b.t, h // 64, a.kind(h // 64)), f)][:5]) for h in odd][:4])
    return 'same' + ' disputed and back' * (a.disputed(0) and any(y.state == RETURNED for _, y in a.places(0))), None
c, bad = collections.Counter(), []
for s in range(int(sys.argv[1]), int(sys.argv[2])):
    for kind in (0, 1):
        if kind: par, recs = back2.ns['drawn'](s, 15)
        else:
            par, rows, _, g = back.drawn(s, int(sys.argv[3])); recs = [x for _, x in back.events(rows, g)]
        try: k, x = check(recs, par)
        except Exception as e:
            import traceback; k, x = type(e).__name__ + str(e)[:80], traceback.extract_tb(e.__traceback__)[-1].lineno
        c[kind, k] += 1
        if x: bad.append((kind, s, x))
print(dict(c)); print(*bad[:5], sep='\n')
