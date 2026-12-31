#!/usr/bin/env python3
"""Which of my planted rules my invariants see over the example that shows them: the checker runs after every data record of every stream example, not
only at a barrier. The right rules have to stay silent. T19 and T20 are left out: they kill the process, and this wrapper would judge the model that died.  plants_inv.py EXAMPLES [NAME-PART ...]"""
import sys
import plants_v12 as P, stated_v12 as S
from cardrules import Checker, Model
def watch(base, seen):
    class W(base):
        def __init__(self, *a, **k): super().__init__(*a, **k); self.ck_ = Checker()
        def apply(self, r):
            o = super().apply(r)
            if o != 'checkpoint': return o
            seen.update(y[0] for y in self.ck_.check(self)); return o
    return W
def run(text, base):
    seen = set(); orig = S.v6.work
    # one CHECKPOINT more behind the last record of each example
    from cardrules.records import checkpoint
    for ex in S.load(text):
        if ex[0] in ('T19', 'T20'): continue
        name, ti, p, R, ev = ex; box = []
        class K(watch(base, seen)):
            def __init__(self, *a, **k): super().__init__(*a, **k); box.append(self)
        try: S.v6.work(ex, (), K)
        except Exception as e: seen.add('stops ' + type(e).__name__); continue
        for m in box:
            try: seen.update(y[0] for y in m.ck_.check(m))
            except Exception as e: seen.add('check ' + type(e).__name__)
    return seen
text = open(sys.argv[1]).read(); part = sys.argv[2:]
print('the right rules', sorted(run(text, Model)), flush=True)
for name, w, a, b in P.P:
    if part and not any(q in name for q in part): continue
    print(f'{name:58}', ' '.join(sorted(run(text, P.build(w, a, b).Model))) or 'none', flush=True)
