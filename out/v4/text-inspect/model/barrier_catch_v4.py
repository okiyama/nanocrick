#!/usr/bin/env python3
"""Per planted misreading: the examples in which a stated value differs at the barrier proof-design 9.4 gives for it (the first CHECKPOINT after
its TICK, if the right table still holds it there), which is what PROOF-1209 and -1210 ask, and the invariants heard on the examples."""
import re, copy, stated_v4 as s
from multiprocessing import Pool
from cardrules import Checker
from mutants_v4 import D, names
def images(name, body, mu):
    out = []
    class Keep(Checker):
        def check(c, m): out.append((m.world.last_settle_ns, copy.deepcopy(m))); return super().check(m)
    s.Checker = Keep; _, _, v = s.run_example(name, body, mu); s.Checker = Checker
    return out, {x[0] for x in v}
def got(m, slot): q, l, a = m.slot(slot), m.ledger(0), m.auth(0); return [getattr(q, f) for f in s.F[:6]] + [getattr(l, f) for f in s.F[6:10]] + [a.open_to_buy]
def one(n):
    at, viol = [], set()
    for name, _, body in s.sections(D):
        if name == 'X2': continue
        right, _ = images(name, body, ()); wrong, v = images(name, body, (n,)); viol |= v; p = s.params(re.search(r'^Run: (.*)$', body, re.M).group(1))[1]; hit = False
        for t, slot, vals in re.findall(r'^\| (\d+ \w{3}[^|]*?\d\d:\d\d) \| (\d+) \|(.*)\|$', body, re.M):
            t = s.when(t, p); w = [s.num(re.match(r'[−\d,]+', c.strip()).group(0)) for c in vals.split('|')]
            k = next((i for i, (x, _) in enumerate(right) if x >= t), None)
            if k is None: continue
            hit |= any(r == x != g for x, r, g in zip(w, got(right[k][1], int(slot)), got(wrong[k][1], int(slot))))
        if hit: at.append(name)
    return n, at, sorted(viol)
if __name__ == '__main__':
    with Pool(6) as p:
        for n, at, v in p.imap(one, names): print(f'{n:44} {len(at):2} {" ".join(at) if len(at) < 6 else " ".join(at[:5]) + " ..."}   | invariants on the examples: {" ".join(v) or "silent"}')
