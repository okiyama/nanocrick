"""The sum after the due day kept beside the table: which stated value changes, at the example's own stops and with the process ended at every barrier."""
import sys; sys.argv = ['x', '0']; sys.dont_write_bytecode = True
from silent import *
for w in ('late sum beside', 'sums beside'):
    for every in (False, True):
        out = {}
        for n, b in ex:
            v22b.MUT.clear(); v22b.MUT.add(w); r = [x[1:] for x in T.check(n, b, every=every)[1] if n != 'J47' or x[1] != (2, 'counts as')]; v22b.MUT.clear()
            if r: out[n] = r[:2]
        print(w, 'every barrier' if every else 'own stops', {k: v for k, v in list(out.items())[:8]}, len(out))
