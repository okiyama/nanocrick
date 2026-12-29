#!/usr/bin/env python3
"""The table of unnoticed expiries of proof-design 8 (PROOF-1233): planted at the barriers named, no invariant may speak at any barrier,
every named slot differs, and the "Right" values are the model's.   unnoticed_v4.py [docs]"""
import copy, sys
import stated_v4 as s
from cardrules import *
from cardrules.records import DAY_NS
D = sys.argv[1] if len(sys.argv) > 1 else '/home/julian/Projects/nanocrick-v4-text/docs/intent/gym/card-year'
H = 3600 * 10 ** 9; jan = lambda d, h=0: (21184 + d - 1) * DAY_NS + h * H
def images(name):
    out = []; body = {n: b for n, _, b in s.sections(D)}[name]
    class Keep(Checker):
        def check(c, m): out.append(copy.deepcopy(m)); return super().check(m)
    s.Checker = Keep; _, bad, viol = s.run_example(name, body); s.Checker = Checker; assert not bad and not viol; return out
def plant(name, first, last, right, new, move=0):
    """right, new: {slot: {field: value}}"""
    im = images(name); ck = Checker(); viol = set(); n = 0; ok = True; differ = set()
    for m in im:
        t = m.world.last_settle_ns
        if first <= t <= last:
            n += 1; old = bytes(m.table)
            for i, f in right.items(): ok &= all(getattr(m.slot(i), k) == v for k, v in f.items())
            for i, f in new.items():
                for k, v in f.items(): setattr(m.slot(i), k, v)
            if move: m.slot(3).confirmed_holds += move; m.slot(1).open_to_buy -= move
            differ = {i for i in range(len(old) // 64) if old[i * 64:i * 64 + 64] != bytes(m.table[i * 64:i * 64 + 64])}
        viol |= {x[0] for x in ck.check(m)}
    print(f'{name:4} barriers planted {n:2}, right values {"as stated" if ok else "DIFFER"}, invariants {sorted(viol) or "silent"}, slots that differ {sorted(differ)}')
E_ = jan(32)
if __name__ == '__main__':
    exp = dict(state=4, hold=0, settled_s=820800); op = lambda h: dict(state=1, hold=h, settled_s=208800); noon = jan(9, 12)
    plant('L1', jan(9), E_, {7: dict(settled_s=777600)}, {7: dict(settled_s=727200)})
    plant('L4', jan(9), E_, {7: dict(state=2, flags=0)}, {7: dict(state=4, flags=4)})
    plant('L31', noon, noon, {7: exp, 8: exp}, {7: op(30000), 8: op(10000)}, 40000)
    plant('L31', noon, noon, {8: exp}, {8: op(10000)}, 10000)
    plant('L10', jan(11), E_, {7: dict(settled_s=882000)}, {7: dict(settled_s=864000)})
    plant('L5', jan(10), E_, {7: dict(settled_s=781200)}, {7: dict(settled_s=777600)})
    plant('L7', jan(10), E_, {7: dict(flags=6)}, {7: dict(flags=4)})
    plant('L5', jan(10), jan(10), {3: dict(cycle_purchase_count=1)}, {3: dict(cycle_purchase_count=0)})
