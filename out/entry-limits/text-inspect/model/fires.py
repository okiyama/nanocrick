"""fires.py: VE7 to VE9 on wrong programs, over random streams of this directory."""
from random_v20 import *
import cardrules.model as M, inspect
src = inspect.getsource(M)
def wrong(a, b):
    assert src.count(a) >= 1, a; import types; m = types.ModuleType('w'); m.__package__ = 'cardrules'; exec(compile(src.replace(a, b), 'w', 'exec'), m.__dict__); return m.Model
W = {'right': Model, 'reach of 17': wrong('network_next + 16', 'network_next + 17'), 'reach of 15': wrong('network_next + 16', 'network_next + 15')}
class Any(Model):
    def __init__(m, R, p): super().__init__(R, p, ('any number',))
W['any number'] = Any
for k, C in W.items():
    c = collections.Counter(); n = 0
    for s in range(720003, 720003 + 4 * 25, 4):
        p, recs, _ = make(s); m = C(20, p); f = set()
        for r in recs:
            w = before(m, r); was = bytes(m.table); nd = len(m.dead); m.apply(r)
            if len(m.dead) == nd: f |= set(steps(m, r, w, was))
        n += bool(f); c.update(f)
    print(k, 'streams of 25 with a violation', n, dict(c), flush=True)
