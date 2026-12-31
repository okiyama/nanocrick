"""Second look, finding 4: the one case behind WORLD-663.  Which order does it test, and is either wrong order seen on the set `offers`?  floor.py DIR"""
import sys, struct; sys.path.insert(0, sys.argv[1])
import rate_world as w, rate_a as ra, rate_check as rc
from cardrules import RV, Params, Model
from cardrules.records import *
recs, par, _ = w.generate(w.offers); names = Params.__dataclass_fields__; p = Params(**{k: v for k, v in par.items() if k in names})
cases = []
class M(Model):
    order = None
    def _two(m, a, l, o, t, S):
        ds, do = m.fresh; k = -(l.posted_balance - ds - do - o.offer_balance)
        if m.order is None and ds and do and k > 0: cases.append((a, 'running' if o.state == 1 else o.state, 'last two' if t else 'ordinary', 'kind', o.offer_kind, 'credit', k, 'standard', ds, 'offer', do, 'too small' if k < ds + do else 'covers both'))
        Model._two(m, a, l, o, t, S)
def play(cls):
    m = cls(RV, p); at = []
    for r in recs:
        m.apply(r)
        if r[22] == TICK: at.append(bytes(m.table))
    return m, at
mine, at = play(M); print(len(recs), 'records; steps with a credit and new debits of both:'); [print('  ', c) for c in cases]
for name, text in (('rate_a', open(sys.argv[1] + '/rate_a.py').read()),):
    for what, new in (('as it is', None), ('last two cycles: standard debit first', 'max(0, credit - standard)'), ('ordinary: offer debit first', 'credit')):
        old = 'credit if turned else max(0, credit - standard)'; assert text.count(old) == 1
        ns = {'__name__': 'planted', '__file__': sys.argv[1] + '/rate_a.py'}; import types; mod = types.ModuleType('planted'); mod.__file__ = ns['__file__']; sys.modules['planted'] = mod
        exec(compile(text.replace(old, new) if new else text, 'planted', 'exec'), mod.__dict__)
        x = mod.Model(**par); n = first = 0; i = 0
        for r in recs:
            x.push(r)
            if r[22] == TICK:
                if bytes(x.table()) != at[i]: n += 1; first = first or i + 1
                i += 1
        print(name, what, '| tables after a TICK that differ from mine:', n, 'of', i, 'first', first, flush=True)
