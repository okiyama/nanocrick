"""My own wrong programs, planted in the author's model B (scratch copy auth2), judged by the author's tools and by mine:
which streams of mine and of the author show them, which invariants (theirs and mine) reject a table, which examples break."""
import sys, os, collections
HERE = os.path.dirname(os.path.abspath(__file__)); O = HERE + '/auth4/gym/card-year/third-model/openings'
sys.path[:0] = [O, HERE + '/model']; sys.dont_write_bytecode = True
import openings_check as oc, openings_examples as ex, openings_streams as ost
import random_v18 as rv
from cardrules import Checker, Model, Params
C = oc.CLOSE
def add(body): return (C, body + '\n' + C)
op = lambda first, again='super().account_open(h, val, cycle_day)': oc.opening(first, again)
G = "        f = self.R >= 18 and not self.g(self.ledger(a), 30, 2)\n"
W = [
 ('issuer is not looked at until the account is found', add("    def decide(self, rec, a, n, x, issuer):\n" + G + "        super().decide(rec, a, n, x, 1 + a % self.p.issuers if f and self.g(self.auth(a), 0, 1) else issuer)\n")),
 ('requests of the opening window are not counted against a limit', add("    def refused(self, h, n):\n        if self.R >= 18 and self.g(h, 0, 1) and not self.g(h + self.p.a, 30, 2):\n            return False\n        return super().refused(h, n)\n")),
 ('requests before the opening are not counted against a limit', add("    def refused(self, h, n):\n        if self.R >= 18 and not self.g(h, 0, 1):\n            return False\n        return super().refused(h, n)\n")),
 ('a clearing before the opening is lost', add("    def clearing(self, h, ts, val):\n        a = (h - self.ap0) // self.p.n\n        if self.R >= 18 and not self.g(self.auth(a), 0, 1):\n            return\n        super().clearing(h, ts, val)\n")),
 ('a payment before the opening is lost', add("    def payment(self, h, val, num):\n        if self.R >= 18 and not self.g(h - self.p.a, 0, 1):\n            return\n        super().payment(h, val, num)\n")),
 ('approvals of the opening window are confirmed a step later', add("    def settle(self, a, h, now, closes_day):\n" + G + "        if not (f and self.g(self.auth(a), 0, 1)):\n            super().settle(a, h, now, closes_day)\n")),
 ('the repeat amount for the first late fee', add("    def due_test(self, a, d):\n        k = self.p.late_fee_first\n        if self.R >= 18 and self.g(self.ledger(a), 24, 2) == 1:\n            self.p.late_fee_first = self.p.late_fee_repeat\n        super().due_test(a, d)\n        self.p.late_fee_first = k\n")),
 ('an opening is refused when the postings already pass its limit', op('(self.g(h, 8, 8, True) + val >= 0) and ' + oc.OPENS)),
 ('the opening clips the open-to-buy at 0', op(oc.OPENS + '; self.s(h, 8, 8, max(0, self.g(h, 8, 8, True)))')),
 ('the opening clears the decisions of the window', op(oc.OPENS + '; self.s(h, 16, 8, 0)')),
 ('the opening sets the payment numbers back', op(oc.OPENS + '; self.s(led, 38, 2, 0); self.s(led, 32, 6, self.g(led, 32, 6) % 2**43)')),
 ('the opening forgets which payment numbers are owed', op(oc.OPENS + '; self.s(led, 32, 6, self.g(led, 32, 6) % 2**43)')),
 ('the last closed day is the opening day', (oc.SET, 'self.s(led, 30, 2, self.g(0, 20, 4) + 1)')),
 ('a repeated opening with a greater limit raises it', op(oc.OPENS, 'val > self.g(h, 24, 4) and (self.add(h, 8, 8, val - self.g(h, 24, 4)), self.s(h, 24, 4, val))')),
 ('a repeated opening with a smaller limit lowers it', op(oc.OPENS, 'val < self.g(h, 24, 4) and (self.add(h, 8, 8, val - self.g(h, 24, 4)), self.s(h, 24, 4, val))')),
 ('a repeated opening adds its limit to the open-to-buy alone', op(oc.OPENS, 'self.add(h, 8, 8, val)')),
 ('a repeated opening gives room for the window: holds are forgotten', op(oc.OPENS, 'self.s(h, 28, 4, 0)')),
 ('a repeated opening sets the count of requests back', op(oc.OPENS, 'self.s(h, 42, 2, 0)')),
 ('a repeated opening removes the request limit', op(oc.OPENS, 'self.s(h, 40, 2, 0)')),
 ('a repeated opening before the first statement clears the cycle purchases', op(oc.OPENS, 'self.g(led, 24, 2) == 0 and (self.s(led, 16, 8, 0), self.s(led, 26, 2, 0))')),
 ('the first statement is flagged past due', (oc.CUT, oc.HEAD + "        if self.R >= 18 and c == 0 and self.g(self.auth(a), 1, 1) == parts.limit.life.dom(d):\n            self.s(self.ledger(a), 56, 1, 1)\n" + oc.CUT)),
 ('an empty first cycle has no statement', (oc.CUT, oc.HEAD + "        if self.R >= 18 and c == 0 and not self.g(self.ledger(a), 26, 2) and not self.g(self.ledger(a), 48, 8):\n            return\n" + oc.CUT)),
 ('the count of a request limit is not set back by the first close', (oc.CUT, oc.HEAD + "        k = self.g(self.auth(a), 42, 2)\n" + oc.CUT + "        if self.R >= 18 and c == 0 and self.g(self.ledger(a), 24, 2) == 1:\n            self.s(self.auth(a), 42, 2, k)\n")),
 ('a request of the opening window is approved above the limit', add("    def decide(self, rec, a, n, x, issuer):\n" + G + "        h = self.auth(a)\n        if f and self.g(h, 0, 1):\n            k = self.g(h, 8, 8)\n            self.s(h, 8, 8, 10**12)\n            super().decide(rec, a, n, x, issuer)\n            self.s(h, 8, 8, k)\n        else:\n            super().decide(rec, a, n, x, issuer)\n")),
 ('a request beside clearings from before the opening sees the full limit', add("    def decide(self, rec, a, n, x, issuer):\n" + G + "        h = self.auth(a)\n        if f and self.g(h, 0, 1):\n            k = self.g(h, 8, 8)\n            self.s(h, 8, 8, self.g(h, 24, 4))\n            super().decide(rec, a, n, x, issuer)\n            self.s(h, 8, 8, k)\n        else:\n            super().decide(rec, a, n, x, issuer)\n")),
]
CASES = [c[1:] for c in oc.pool(48)] if __name__ == "__main__" else []; MY = []
for s in range(60 if __name__ == "__main__" else 0):
    p, recs, _ = rv.make(5000 + s); MY.append((dict(R=18, A=p.A, START_DAY=p.START_DAY, DAYS=p.DAYS, N=p.N, I=p.I, RUN_TAG=5, LATE_FEE_FIRST=p.LATE_FEE_FIRST, LATE_FEE_REPEAT=p.LATE_FEE_REPEAT, HOLD_DAYS=p.HOLD_DAYS), recs))
def one(k):
    what, *pairs = W[k]
    try: mod = oc.plant(pairs)
    except AssertionError as e: return what, 'plant failed ' + str(e)[:80]
    make = lambda d: oc.new_b(d, mod)
    th = [c for c in CASES if oc.life.differ(oc.new_a(c[0]), make(c[0]), c[1]) is not None]; me = [c for c in MY if oc.life.differ(oc.new_a(c[0]), make(c[0]), c[1]) is not None]
    inv = collections.Counter(v for c in (th + me)[:24] for v in oc.judged(*c, onto=make))
    return what, len(th), len(me), dict(inv) or 'SILENT', [s.split(':')[0] for s in ex.sections() if ex.example(s, make)[1]] or 'NO EXAMPLE'
if __name__ == '__main__':
    import multiprocessing
    lo, hi = (int(x) for x in sys.argv[1:3]) if len(sys.argv) > 2 else (0, len(W))
    for k in range(lo, min(hi, len(W))): print(k, *one(k), sep=' | ', flush=True)
