#!/usr/bin/env python3
"""The planted images of proof-design 9.5: each must report exactly the invariant of its row. planted_v4.py"""
import copy
from cardrules import *
from cardrules.records import *
H = 3600 * 10 ** 9; T0 = 21184 * DAY_NS
def images(late):
    """L1 (no clearing) or L5 (cleared 9 January 10:00, after the expiry): the table at 00:00 of every January day."""
    p = Params(2, 21184, 31, 4, 4, 1, 3000, 4100, 7); m = Model(4, p, ()); out = {}
    ev = [(T0 - H, 2, account_open(p, 0, T0 - H, 50_000, 28))]
    ev += [(T0 + 9 * H + H // 2, 2, r(p, 0, 0, T0 + 9 * H + H // 2, 30_000)) for r in (auth_decide, auth_record)]
    if late: ev.append((T0 + 8 * DAY_NS + 10 * H, 2, clearing(p, 0, 0, T0 + 8 * DAY_NS + 10 * H, 30_000)))
    for k in range(0, 31 * 24 + 1):
        t = T0 + k * H; ev.append((t, 0, tick(t)))
        if t % DAY_NS == 0: ev.append((t, 1, None))
    ep = 0
    for t, _, b in sorted(ev, key=lambda e: e[:2]):
        if b is None: ep += 1; b = checkpoint(t, ep)
        assert m.apply(b) not in ('dead', 'invalid')
        if b[22:23] and _ == 1: out[(t - T0) // DAY_NS + 1] = copy.deepcopy(m)
    return out
L1, L5 = images(False), images(True)
def row(im, day, before, want, move=0, **new):
    m = copy.deepcopy(im[day]); q = m.approval(0, 0); assert not any(check(im[day], im.get(before)))
    for k, v in new.items(): setattr(q, k, v)
    l, s = m.ledger(0), m.auth(0); l.confirmed_holds = l.confirmed_holds + move; s.open_to_buy = s.open_to_buy - move
    got = {x for x in check(m, im.get(before)) if x != 'V17'}; return got == {want}, day, new, sorted(got)
def check(m, before):
    c = Checker()
    if before: c.check(before)
    return {x[0] for x in c.check(m)}
if __name__ == '__main__':
    q = L1[9].approval(0, 0); assert (q.state, q.hold, q.settled_s) == (4, 0, 777600); assert L5[10].approval(0, 0).flags == 4
    R = [row(L1, 9, None, 'V26', 30000, state=1, hold=30000, settled_s=122400), row(L5, 10, None, 'V27', flags=0), row(L1, 9, None, 'V27', flags=4),
         row(L1, 9, None, 'V28', response=2), row(L1, 9, None, 'V28', legs=0), row(L5, 10, None, 'V28', flags=5),
         row(L1, 8, 7, 'V29', -30000, state=4, hold=0, settled_s=691200), row(L1, 6, 5, 'V30', settled_s=518400)]
    for r in R: print('ok  ' if r[0] else 'DIFF', *r[1:])
    # PROOF-1233: no violation, and slot 7 differs
    m = copy.deepcopy(L1[9]); q = m.approval(0, 0); q.settled_s = 727200; print('1233, L1:', sorted(check(m, L1[8]) - {'V17'}), q.settled_s != L1[9].approval(0, 0).settled_s)
    p = L1[9].p; ev = [(T0 - H, account_open(p, 0, T0 - H, 50_000, 28)), (T0, tick(T0))] + [(T0 + 9 * H, r(p, 0, 0, T0 + 9 * H, 30_000)) for r in (auth_decide, auth_record)] + [(T0 + k * H, tick(T0 + k * H)) for k in range(10, 192)]
    ev += [(T0 + 191 * H + 1, clearing(p, 0, 0, T0 + 191 * H + 1, 30_000)), (T0 + 192 * H, tick(T0 + 192 * H)), (T0 + 192 * H, checkpoint(T0 + 192 * H, 1))]
    good, m = Model(4, p, ()), Model(4, p, ('x-expire before post',)); [x.apply(b) for _, b in ev for x in (good, m)]
    print('1233, L4:', sorted(check(m, L1[8]) - {'V17'}), 'right', good.approval(0, 0).state, good.approval(0, 0).flags, 'changed', m.approval(0, 0).state, m.approval(0, 0).flags)
