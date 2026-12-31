"""The plants of model A that neither the examples nor twelve streams noticed: each over many streams of mine, record by record and page by page."""
import sys, types; sys.dont_write_bytecode = True
import plants as P
ST = '/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/author/statement'; N = int(sys.argv[1]); sys.argv = ['x']; sys.path.insert(0, ST)
import statement_check as c; from gen import make
names = ('a waiver on the due day', 'the bound looks one place', 'the estimate stops', 'a credit of the closing day stands', 'an open approval', 'a credit on the closing day is not', 'credits come before', 'counted is cut')
src = open(ST + '/statement_a.py').read(); S = [(s, *make(s)) for s in range(1000, 1000 + N)]
right = {s: c.trace(c.new_b(d), r) for s, d, r in S}
print('model A as it is differs from model B on', sum(c.trace(c.new_a(d), r) != right[s] for s, d, r in S), 'of', N, flush=True)
for what, a, b in P.A:
    if not what.startswith(names): continue
    m = types.ModuleType('planted'); m.__file__ = ST + '/statement_a.py'; exec(compile(src.replace(a, b, 1), 'planted', 'exec'), m.__dict__); hit = []
    for s, d, r in S:
        try: x = c.trace(c.new_a(d, m), r) != right[s]
        except Exception as e: x = True
        if x: hit.append(s)
    print(what, '| shows on', len(hit), 'of', N, hit[:8], flush=True)
