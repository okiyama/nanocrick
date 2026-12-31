"""The two cheap checks of mutants.py on the examples J33 and J21, with the misreading that each is about."""
import sys; sys.argv = ['x', '0', '0']; sys.dont_write_bytecode = True
import io, contextlib
with contextlib.redirect_stdout(io.StringIO()): from mutants import *
from stated_v22 import examples, build as run_of, FILE
import re
ex = {n: b for n, _, b in examples(open(FILE).read())}
for what, pairs in M[:3]:
    cls = build(pairs)
    for n in ('J21', 'J33', 'J31', 'J36'):
        p, ev, st = run_of(re.search(r'^Run: .*$', ex[n], re.M)[0]); m = cls(22, p); c1 = c2 = 0
        for t, k, _, r in ev:
            m.apply(r)
            if k == 1: c1 += bool(cheap(m)); c2 += bool(order(m))
        print(what, n, '| waived beside an earlier correction', c1, '| replay', c2)
