"""Model A of rules version 5: version 4's model A (../approval-life/model_a.py) and the request limit, written from
mid-year-rule-specs.md alone, line by line: the limit test first, then the decision with one test more.

Model(...).load(table, epoch) goes on from a table alone, as a resumed run does; with another R it is a change of version."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-life'))
import model_a as life
from model_a import *  # noqa: F401,F403  the builders and constants of version 4

F['AUTH'].update(request_limit=(40, 2, 0), cycle_requests=(42, 2, 0), limit_next=(44, 2, 0))
DECLINED_LIMIT = 5


class Model(life.Model):
    def __init__(self, R=5, **kw):
        if R not in (1, 2, 3, 4, 5):
            raise Refused('R')
        super().__init__(R=min(R, 4), **kw)                 # LIMIT-002: the ranges of version 4
        self.R = R

    def push(self, rec):
        rec = bytes(rec)
        if self.R < 5 or self.ended or rec[22] != 1 or u(rec, 20, 2) != 6 or self.host(rec):
            return super().push(rec)
        if not self.limit_fits(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.limit_set(rec)

    def limit_fits(self, r):                                # LIMIT-007 to -010
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and self.kind(u(r, 16, 4)) == 'AUTH'
                    and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 65_535
                    and not any(r[32:40]) and not any(r[64:]))

    def limit_set(self, r):                                 # LIMIT-016 to -019
        s = self.slot(u(r, 16, 4))
        if s.request_limit:
            return 'ignored'
        s.request_limit = u(r, 24, 8)
        return 'applied'

    def limit_test(self, s, n):                             # LIMIT-020 to -027; True: within the limit
        if s.request_limit == 0:
            return True
        if n < s.limit_next:
            return False
        s.limit_next = n + 1
        if s.cycle_requests < s.request_limit:
            s.cycle_requests += 1
            return True
        return False

    def auth_decide(self, r):
        if self.R < 5:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s = u(r, 24, 8), self.auth(a)
        within = self.limit_test(s, n)
        i = n - s.window_base
        if i < 0:
            return 'ignored'
        if i >= 16:
            s.window_next = max(s.window_next, n + 1)
            return 'unlogged'
        if s.decision_log >> 4 * i & 15:
            return 'ignored'
        if u(r, 78, 2) != 1 + a % self.I:
            code = 4
        elif s.status == 0:
            code = 3
        elif not within:
            code = DECLINED_LIMIT
        elif x > s.open_to_buy - s.holds_window:
            code = 2
        else:
            code = 1
        s.decision_log |= code << 4 * i
        s.window_next = max(s.window_next, n + 1)
        if code == 1:
            s.holds_window += x
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

    def cycle_close(self, a, d, cut):                       # LIMIT-039 to -041
        before = self.ledger(a).cycles_closed
        super().cycle_close(a, d, cut)
        if self.R >= 5 and self.ledger(a).cycles_closed != before:
            self.auth(a).cycle_requests = 0

    def load(self, table, epoch):
        """Goes on from a table and the last accepted epoch. What model A keeps beside the table is read back from it: the
        payment numbers that count as seen are all up to the highest but those the slot marks as owed."""
        for h in range(self.slot_count):
            if any(table[64 * h:64 * h + 64]):
                self.slot(h).b[:] = table[64 * h:64 * h + 64]
        self.epoch = epoch
        for a in range(self.A):
            led = self.ledger(a)
            top = led.payment_next - 1
            self.payments[a] = {m: 0 for m in range(top + 1)
                                if not (m < top and top - 1 - m < 5 and led.payments_u48 >> 43 + top - 1 - m & 1)}
        return self


def LIMIT(acc, value, t, payload=b'', seq=0):
    return data(6, acc, value, t, payload, seq)
