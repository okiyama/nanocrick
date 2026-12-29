#!/usr/bin/env python3
"""Example L31 as INSPECT.md proposes it, right and under the misreadings that no example of the text notices. Also PROOF-1233."""
from cardrules import *
from cardrules.records import *
from planted_v4 import H, T0, L1, check
import copy
def run(mutate=()):
    p = Params(2, 21184, 31, 4, 4, 1, 3000, 4100, 7); m = Model(4, p, mutate); ck = Checker(); bad = set()
    ev = [(T0 - H, 2, account_open(p, 0, T0 - H, 50_000, 28))]; at = T0 + DAY_NS + 9 * H + H // 2
    for n, x in ((0, 30_000), (1, 10_000)): ev += [(at, 2, r(p, 0, n, at, x)) for r in (auth_decide, auth_record)]
    for k in range(31 * 24 + 1):
        t = T0 + k * H
        if T0 + 7 * DAY_NS + 23 * H < t < T0 + 8 * DAY_NS + 12 * H: continue
        ev.append((t, 0, tick(t)))
        if t % DAY_NS == 0 or t == T0 + 8 * DAY_NS + 12 * H: ev.append((t, 1, None))
    ep = 0; out = {}
    for t, w, b in sorted(ev, key=lambda e: e[:2]):
        if b is None: ep += 1; b = checkpoint(t, ep)
        m.apply(b)
        if w == 1: bad |= {x[0] for x in ck.check(m)}
        if w == 1 and t in (T0 + 8 * DAY_NS + 12 * H, T0 + 9 * DAY_NS): out['9 Jan 12:00' if t < T0 + 9 * DAY_NS else '10 Jan 00:00'] = [(q.state, q.hold, q.settled_s) for q in (m.approval(0, 0), m.approval(0, 1))] + [m.ledger(0).confirmed_holds, m.auth(0).open_to_buy]
    return out, sorted(bad)
if __name__ == '__main__':
    for x in ((), ('x-as of the day end',), ('x-one a step',)): print(x or 'right', *run(x))
