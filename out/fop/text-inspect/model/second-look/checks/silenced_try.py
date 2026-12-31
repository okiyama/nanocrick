"""The author's mended check `silenced` on MY streams, with errors of mine planted in his model A."""
import sys, os, collections, json
D = sys.argv[1]; sys.path[:0] = [D + '/my2', D + '/t2/gym/card-year/third-model/front-of-path']
from multiprocessing import Pool
import random_v10 as R
import front_check as fc, front_a
u = front_a.u
P = lambda p: dict(A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, R=10, RUN_TAG=p.RUN_TAG, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS, STANDIN_TIMER_MS=p.STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT=p.STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM=p.STANDIN_DAY_SUM, STANDIN_DAY_COUNT=p.STANDIN_DAY_COUNT)
def beyond(m, s, a, n, i, x, late, routed, cat, r):
    if cat == 2 and late and routed and i >= 16: m.network_answers(s, n, x)
def behind(m, s, a, n, i, x, late, routed, cat, r):
    if cat == 2 and late and routed and i < 0: m.network_answers(s, n, x)
def window(m, s, a, n, i, x, late, routed, cat, r):
    if cat == 2 and i >= 16: s.window_next = max(s.window_next, n + 1)
def highest(m, s, a, n, i, x, late, routed, cat, r):
    if cat == 2 and late: s.network_next = max(s.network_next, n + 1)
def limit(m, s, a, n, i, x, late, routed, cat, r):
    if cat == 2 and i >= 16: m.limit_test(s, n)
def recleg(m, s, a, n, i, x, late, routed, cat, r):
    q = m.approval(a, n)
    if cat == 3 and q.state == 1: q.legs |= 1; q.mcc ^= 1                    # a refused repeat of a record leg overwrites the category
PL = dict(beyond=beyond, behind=behind, window=window, highest=highest, limit=limit, recleg=recleg)
def make(plant, hits):
    class M(front_a.Model):
        def application(self, r):
            ok = super().application(r)
            if not ok and self.R >= 10 and u(r, 20, 2) in (2, 3) and front_a.formed(r) and front_a.result(r) == 3 and front_a.standin.Model.application(self, r[:84] + bytes(12) + r[96:]):
                a, n = divmod(u(r, 68, 4) - self.P0, self.N); s = self.auth(a); t = self.table()
                PL[plant](self, s, a, n, n - s.window_base, u(r, 24, 8), u(r, 80, 4) > self.TIMER, u(r, 78, 2) == 1 + a % self.I, u(r, 20, 2), r)
                if self.table() != t: hits.append(1)
            return ok
    return lambda d: M(**d)
def one(seed):
    p, recs, _ = R.make(seed); d = P(p); c = collections.Counter(streams=1)
    c['right model reported'] += bool(fc.silenced(d, recs))
    for k in PL:
        h = []; mk = make(k, h); bad = fc.silenced(d, recs, mk)
        c[k + ': moved a byte'] += bool(h); c[k + ': moved a byte and reported'] += bool(h) and bool(bad); c[k + ': reported without a moved byte'] += bool(bad) and not h
    return c
if __name__ == '__main__':
    t = collections.Counter()
    with Pool(2) as pool:
        for c in pool.imap_unordered(one, range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[3]))): t += c
    for k, v in sorted(t.items()): print(v, k)
    for k in PL: print(k, t[k + ': moved a byte'], 'moved,', t[k + ': moved a byte and reported'], 'reported')
