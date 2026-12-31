"""Version 20 on versions 7, 10, 12 and 17 in one model: the entry limits of entry_a over the parts of parts_a and the blocks and late answers of
complete_a.  Interest and refunds are not in it.  Made to hold the examples and older lines; not a model of the tree."""
import os
import sys
T = (sys.argv[1] if len(sys.argv) > 1 else '.') + '/gym/card-year/third-model/'
sys.path[:0] = [T + d for d in ('entry-limits', 'tokens', 'front-of-path', 'stand-in-complete', 'stand-in', 'approval-parts', 'mid-year-rule', 'approval-life')]
import complete_a as C
import parts_a as P
import entry_a as E
from entry_a import CARD, CLAIMED, FIRST, MARK, OPEN, PENDING, PROVEN, SECOND, WINDOW, result, u


class J(E.Model, P.Model, C.Model):
    def __init__(self, R=20, **kw):
        new = {k: kw.pop(k) for k in list(kw) if k in C.NEW}
        entry = {k: kw.pop(k) for k in list(kw) if k.startswith('ENTRY_')}
        E.tokens.Model.__init__  # noqa: B018
        self.low = {k: v for k, v in kw.items()}
        C.standin.Model.__init__(self, R=6, **kw)
        plain = C.Model(R=17, **{**kw, **new})
        self.SUMS, self.COUNTS = plain.SUMS, plain.COUNTS
        e = E.Model(R=20, **{**kw, **entry, 'A': 1}) if kw.get('A', 2) else None
        self.CEILING, self.POINTS, self.R = e.CEILING, e.POINTS, R

    def application(self, r):                               # the late answer is formed like an AUTH_DECIDE without number and presentation
        return E.tokens.Model.application(self, r)

    def push(self, rec):
        rec = bytes(rec)
        if rec[22] == 1 and u(rec, 20, 2) == 17 and not self.ended and not self.host(rec):
            if any(rec[32:40]) or any(rec[84:]) or not C.standin.Model.application(self, rec[:20] + b'\2' + rec[21:]):
                return self.dead(rec, 11, 0)
            self.clean = False
            return self.late_answer(rec)
        return super().push(rec)

    def auth_decide(self, r):
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        s = self.auth(a)
        i, next_, block = n - s.window_base, s.network_next, self.block(s)
        fresh = i >= 16 or i >= 0 and not s.decision_log >> 4 * i & 15
        asked = u(r, 78, 2) == 1 + a % self.I and u(r, 80, 4) <= self.TIMER and not (self.cls(r) in (FIRST, SECOND) and not self.token_good(s, r))
        if fresh and asked and n >= next_ and block in (1, 2, 3) and (result(r) == PROVEN or n < next_ + WINDOW):
            self.put(s, block + 4, self.count(s))
        return super().auth_decide(r)

    def settle_approval(self, s, led, now, closes):         # what E does around the rules of version 7
        use = s.hold + s.posted
        was = s.state
        P.Model.settle_approval(self, s, led, now, closes)
        if s.presentation & MARK:
            opened = was == PENDING and (s.hold or s.state in (OPEN, 4, 5) or s.response in (1, 12)) and s.response in (1, 6, 12) and self.confirmed
            d = use + (s.request_amount if opened else 0) - s.hold - s.posted
            if d:
                self.move(self.closing, d)

    def confirm(self, s, led, now):
        self.confirmed = False
        if s.state == PENDING and s.response == 6 and s.legs & 5 != 5:
            return
        if s.state == PENDING and s.legs & 1 and s.response in (6, 12):
            s.state, s.hold, s.settled_s = OPEN, s.request_amount, now
            led.confirmed_holds += s.hold
            self.confirmed = True
            return
        was = s.state
        P.Model.confirm(self, s, led, now)
        self.confirmed = was == PENDING and s.state == OPEN


def make(p):
    return J(**p)


if __name__ == '__main__':
    import entry_examples as ex
    n = bad = 0
    ex.COUNTS.clear()
    for s in ex.sections():
        if s.split('.')[0] in ('E34', 'E35'):
            continue
        try:
            c, e = ex.example(s, make)
        except Exception as z:
            c, e = 0, [repr(z)]
        n += c
        bad += len(e)
        for x in e:
            print(s.split('.')[0], x)
    print(n, 'values', bad, 'differ')
