#!/usr/bin/env python3
"""gaps.py AUTHORDIR: four short streams for the errors of plants_v20.py that no example and none of the author's first 60 streams shows.
Each is played by this model, by the author's two and by the planted one; the amount left of the card is printed."""
import sys
from figures import *
AUTHOR = sys.argv[1]; sys.argv = ['x', AUTHOR, 'models']
import plants_v20 as pl
c = pl.c
p = P(31, 1); T0 = p.START_DAY * DAY_NS
D = dict(A=1, START_DAY=21184, DAYS=31, N=400, I=1, R=20, RUN_TAG=1, HOLD_DAYS=1)
def play(rs, what):
    m = Model(20, p); [m.apply(r) for r in rs]
    out = {'this model': m.auth(0).card_left}
    for k, mk in (('author A', c.new_a), ('author B', c.new_b)):
        x = mk(D); [x.push(r) for r in rs]; out[k] = int.from_bytes(c.table(x)[64 + 56:64 + 60], 'little', signed=True)
    pairs = next(w[1:] for w in pl.MODELS if w[0] == what); x = pl.variant(pairs).Model(**D); [x.push(r) for r in rs]
    out['planted'] = int.from_bytes(c.table(x)[64 + 56:64 + 60], 'little', signed=True); out['next number'] = m.auth(0).network_next
    print(what, out)
start = lambda lim: [account_open(p, 0, T0 - 3 * H, 99_999_999, 15), r12.credential(p, 0, 3, 1, T0 - 2 * H, 4, 0, 0, lim), tick(T0)]
L = lambda f, n, x, h, cl=3, **k: v12.leg(p, f, 0, n, T0 + h * H + 10 ** 9 * (1 + n), x, 'online confirmed', cl, **k)
# a record leg without the number, then a second one with it, then the end of the hold
play(start(10000) + [L(auth_decide, 0, 5000, 0, 0), L(auth_record, 0, 5000, 0, 0), L(auth_record, 0, 5000, 0, 3), tick(T0 + H), clearing(p, 0, 0, T0 + H + 5, 4000, merchant=77, mcc=5411), tick(T0 + 2 * H)], 'a repeated record leg sets the mark')
# at the highest value: a hold is given back and more is charged in one step
M = 99_999_999
play(start(M) + [L(auth_decide, 0, 1, 0), L(auth_record, 0, 5000, 0), tick(T0 + H), L(auth_decide, 1, 100, 1), clearing(p, 0, 0, T0 + H + 5, 9000, merchant=77, mcc=5411), tick(T0 + 2 * H)], 'hold and posting are held at the stops apart')
# a late decision without the number, a record leg with it
play(start(10000) + [L(auth_decide, 0, 5000, 0, 0, ans=9999), L(auth_record, 0, 5000, 0, 3, ans=9999), advice(p, 0, 0, T0 + 5, 5000, merchant=77, mcc=5411) if 'advice' in globals() else tick(T0 + 1), tick(T0 + H), clearing(p, 0, 0, T0 + H + 5, 4000, merchant=77, mcc=5411), tick(T0 + 2 * H)], 'nothing moves for an approval that the network gave')
