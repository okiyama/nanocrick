#!/usr/bin/env python3
"""The final rule of version 10 under numbers: what a sender without the key learns, and what a damaged genuine leg costs."""
import sys
import plants_v12 as P, stated_v12 as S
from mask_test import *
def world(c, state):
    m = Model(12, p); q = [account_open(p, 0, T, 100000, 15)]
    k = 1 if c == 1 else 4
    if state != 'never issued': q.append(credential(p, 0, c, 1, T, k, 3, 0, 10000 if c == 3 else TOP_))
    if state == 'ended': q.append(credential(p, 0, c, 2, T))
    for r in q: assert m.apply(r) == 'accepted'
    return m
from cardrules.cred import TOP as TOP_
def ask(m, words, c, n=0, x=100):
    o = m.apply(leg(p, auth_decide, 0, n, D, x, words, c)); return 'dead letter' if o == ('dead', 11) else m.auth(0).decision_log >> 4 * n & 15
for c, tries in ((1, ('contactless with a wrong value', 'contactless with the value for the card itself', 'swipe', 'online')), (3, ('online confirmed with a wrong value', 'online', 'typed' if 'typed' in __import__('stated_v12').v10.MODES else 'keyed'))):
    for t in tries:
        print('first token  ' if c == 1 else 'virtual card ', f'{t:48}', {s: ask(world(c, s), t, c) for s in ('never issued', 'good', 'ended')})
m = world(3, 'good'); a = ask(m, 'online confirmed with a wrong value', 3); b = ask(m, 'online confirmed', 3); print('damaged confirmation, then the same request sent again whole:', a, '->', b, 'card_left', m.auth(0).card_left)
text = open(sys.argv[1]).read()
for nme, w, x, y in P.P:
    if nme in ('a refused token is not counted by the limit', 'months only of accounts that are open'):
        print(nme, '->', sorted({str(z[0])[:3] for z in S.judge(text, P.build(w, x, y).Model)[2]}))
