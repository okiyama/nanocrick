"""Model A of rules version 6: version 5's model A (../mid-year-rule/limit_a.py) and stand-in, written from stand-in-specs.md
alone, line by line: the limit test, then who answers, then what the account records.

Model(R=6, STANDIN_TIMER_MS=..., ...).push(record); load(table, epoch) goes on from a table alone, as a resumed run does."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_a as limit
from limit_a import *  # noqa: F401,F403  the builders and constants of the versions before

F['AUTH'].update(standin_sum=(32, 4, 0), network_next=(36, 2, 0), standin_count=(38, 1, 0))
NEVER = 2**32 - 1                                           # answer_ms of an issuer that never answers
STANDIN_APPROVED, STANDIN_DECLINED = 6, 7
RECORDED, CLEARED_LEG, ADVISED = 1, 2, 4                    # the bits of APPROVAL.legs


class Model(limit.Model):
    def __init__(self, R=6, STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5, **kw):
        if R not in (1, 2, 3, 4, 5, 6):                     # WIRE-124
            raise Refused('R')
        if R >= 6:                                          # STANDIN-001 to -004
            for name, v, top in (('STANDIN_TIMER_MS', STANDIN_TIMER_MS, NEVER - 1), ('STANDIN_MAX_AMOUNT', STANDIN_MAX_AMOUNT, 99_999_999),
                                 ('STANDIN_DAY_SUM', STANDIN_DAY_SUM, 99_999_999), ('STANDIN_DAY_COUNT', STANDIN_DAY_COUNT, 255)):
                if not 0 <= v <= top:
                    raise Refused(name)
        super().__init__(R=min(R, 5), **kw)
        self.R = R
        self.TIMER, self.MAX, self.DAY_SUM, self.DAY_COUNT = STANDIN_TIMER_MS, STANDIN_MAX_AMOUNT, STANDIN_DAY_SUM, STANDIN_DAY_COUNT

    # -- records
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 6 or self.ended or rec[22] != 1 or u(rec, 20, 2) != 7 or self.host(rec):
            return super().push(rec)
        if not self.application(rec[:20] + b'\4' + rec[21:]):   # an ADVICE is formed like a CLEARING
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.advice(rec)

    def application(self, r):
        if self.R >= 6 and u(r, 20, 2) in (2, 3):           # bytes 80 to 83 hold answer_ms, any value of it
            r = r[:80] + bytes(4) + r[84:]
        return super().application(r)

    def advice(self, r):
        s = self.slot(u(r, 16, 4))
        if s.legs & ADVISED:
            return 'ignored'
        s.legs |= ADVISED
        return 'applied'

    # -- the decision leg
    def auth_decide(self, r):
        if self.R < 6:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s = u(r, 24, 8), self.auth(a)
        within = self.limit_test(s, n)                      # LIMIT-020: on every accepted AUTH_DECIDE, late ones too
        i = n - s.window_base
        if i < 0 or i <= 15 and s.decision_log >> 4 * i & 15:
            return 'ignored'                                # answered already: nothing of stand-in moves either
        routed, late = u(r, 78, 2) == 1 + a % self.I, u(r, 80, 4) > self.TIMER
        if not routed:
            code = 4
        elif late:
            code = self.network_answers(s, n, x)
        elif s.status == 0:
            code = 3
        elif not within:
            code = 5
        elif x > s.open_to_buy - s.holds_window:
            code = 2
        else:
            code = 1
        s.network_next = max(s.network_next, n + 1)
        s.window_next = max(s.window_next, n + 1)
        if i >= 16:
            return 'unlogged'
        s.decision_log |= code << 4 * i
        if code == 1:
            s.holds_window += x
        if code in (1, STANDIN_APPROVED):
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

    def network_answers(self, s, n, x):
        if n < s.network_next or x > self.MAX or s.standin_sum + x > self.DAY_SUM or s.standin_count + 1 > self.DAY_COUNT:
            return STANDIN_DECLINED
        s.standin_sum += x
        s.standin_count += 1
        return STANDIN_APPROVED

    # -- settlement
    def tick(self, S):
        before = self.slot(0).days_closed
        did = super().tick(S)
        if self.R >= 6 and self.slot(0).days_closed != before:
            for a in range(self.A):
                self.auth(a).standin_sum = 0
                self.auth(a).standin_count = 0
        return did

    def settle_approval(self, s, led, now, closes):
        """An approval by stand-in is confirmed when both bits stand; until then the confirm rule does not apply to it."""
        if self.R >= 6 and s.state == PENDING and s.response == STANDIN_APPROVED:
            if s.legs & RECORDED and s.legs & ADVISED:
                s.state, s.hold, s.settled_s = OPEN, s.request_amount, now
                led.confirmed_holds += s.request_amount
                return super().settle_approval(s, led, now, closes)
            return self.post(s, led, now)                   # PENDING goes to CLEARED by a clearing and has no term to end
        return super().settle_approval(s, led, now, closes)


def DECIDE(acc, app, x, t, answer_ms=0, **k): return leg(2, acc, app, x, t, tail=answer_ms.to_bytes(4, 'little'), **k)
def RECORD(acc, app, x, t, answer_ms=0, **k): return leg(3, acc, app, x, t, tail=answer_ms.to_bytes(4, 'little'), **k)
def ADVICE(acc, app, x, t, **k): return leg(7, acc, app, x, t, **k)
