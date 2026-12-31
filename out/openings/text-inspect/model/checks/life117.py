"""What in the examples rests on LIFE-117: my model without it (settled_s kept at 0), and with a term that never starts."""
import sys; sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0] + '/model'); import stated_v18 as s, cardrules.model as M
orig = M.Model._settle7
def kept(m, l, q, S, closes):
    c = q.state == 0; old = q.settled_s; orig0(m, l, q, S, closes, True)
src = __import__('inspect').getsource(orig); import textwrap
def variant(a, b): ns = dict(M.__dict__); assert src.count(a) == 1; exec(textwrap.dedent(src.replace(a, b)), ns); return ns['_settle7']
V = {'as LIFE-117 says': orig, 'settled_s left as it was': variant("            q.settled_s = now\n            if q.response == 1", "            if q.response == 1"), 'a confirmed hold never ends': variant('if closes and q.state == 1 and', 'if False and')}
ex = s.examples(open(sys.argv[1]).read())
for n, f in V.items():
    M.Model._settle7 = f; bad = {}
    for name, t, body in ex:
        if name == 'X1': continue
        try: b = s.work(name, body)[1]
        except Exception as e: b = [repr(e)]
        if b: bad[name] = b
    print(n, '| examples that then differ:', {k: [x[1:] for x in v][:4] for k, v in bad.items()})
