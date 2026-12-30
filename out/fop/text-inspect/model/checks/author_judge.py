"""The author's judge on MY streams: is it silent on the right model, and does the mended check see the misreading it once missed?"""
import sys, os, collections
D = sys.argv[1]; sys.path[:0] = [D + '/my', D + '/tree/gym/card-year/third-model/front-of-path']
import random_v10 as R
import front_check as fc, front_a
from cardrules.records import *
P = lambda p: dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=10, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
right = front_a.Model.auth_decide
def wrong(self, r):                      # beyond the log a refused late request counts for the network
    a, n = divmod(front_a.u(r, 68, 4) - self.P0, self.N); s = self.auth(a); x = front_a.u(r, 24, 8)
    if front_a.result(r) == 3 and front_a.u(r, 80, 4) > self.TIMER and front_a.u(r, 78, 2) == 1 + a % self.I and n - s.window_base >= 16: self.network_answers(s, n, x)
    return right(self, r)
c = collections.Counter()
for seed in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[3])):
    p, recs, tags = R.make(seed); d = P(p); c['streams'] += 1
    for name, f in (('right', right), ('wrong', wrong)):
        front_a.Model.auth_decide = f
        a = fc.new_a(d)
        for r in recs: a.push(r)
        now = (fc.hidden(fc.table(a), d, a), fc.cut(b''.join(a.egress)))
        if name == 'right': ref = now; e = fc.judged(d, recs); c['violations of the right model'] += bool(e)
        differs = now != ref
        # the check as compare() runs it: the model under test against its own rerouted stream at version 6
        t = fc.misrouted(d, recs); c[f'{name}: misrouted reports'] += t != now; c[f'{name}: differs from the right table'] += differs
        c[f'{name}: differs and misrouted silent'] += differs and t == now
    front_a.Model.auth_decide = right
print(dict(c))
