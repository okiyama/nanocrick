"""Model A of rules version 7: version 5's model A (../mid-year-rule/limit_a.py) with reversal and clearing in parts, written
from approval-parts-specs.md alone, rule by rule in the order of the settlement step: confirm, post, release, over-clearing,
expire. Below version 7 it is version 5's model.

It has nothing of stand-in: no answer time, no ADVICE, and `network_next` of an AUTH slot stays 0, where a table of version 7 has the
number after the account's highest request. So it speaks for streams in which every issuer answers in time, and for the other bytes."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'mid-year-rule'))
import limit_a as limit
from limit_a import *  # noqa: F401,F403  the builders and constants of versions 4 and 5

F['APPROVAL'].update(parts=(24, 4, 0), reversed_amount=(28, 4, 0))
REVERSED = 5
TAKEN, FINAL, SECOND_FINAL, BACK = 2, 8, 16, 32             # bits 1, 3, 4 and 5 of legs


class Model(limit.Model):
    def __init__(self, R=7, **kw):
        if R not in (1, 2, 3, 4, 5, 7):
            raise Refused('R')
        if R == 7 and kw.get('N', 4) > 2_047:
            raise Refused('N')
        super().__init__(R=min(R, 5), **kw)
        self.R = R

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R < 7 or self.ended or rec[22] != 1 or kind not in (4, 8) or self.host(rec):
            return super().push(rec)
        if not self.names_an_approval(rec) or not (self.part_fits(rec) if kind == 4 else not any(rec[80:])):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.part(rec) if kind == 4 else self.reversal(rec)

    def names_an_approval(self, r):
        acc, app = u(r, 64, 4), u(r, 68, 4)
        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS
                    and 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999 and not any(r[32:40])
                    and 1 <= acc <= self.A and self.P0 <= app < self.slot_count and (app - self.P0) // self.N == acc - 1
                    and u(r, 16, 4) == app)

    def part_fits(self, r):
        return r[80] <= 31 and r[81] <= 1 and not any(r[82:])

    def part(self, r):
        s, k, more = self.slot(u(r, 16, 4)), r[80], r[81]
        if s.parts >> k & 1:
            return 'ignored'
        s.parts |= 1 << k
        s.clearing_amount += u(r, 24, 8)
        s.clearing_s = self.sec(u(r, 8, 8))
        s.legs |= TAKEN
        if more == 0:
            s.legs |= SECOND_FINAL if s.legs & FINAL else FINAL
        return 'applied'

    def reversal(self, r):
        s = self.slot(u(r, 16, 4))
        s.reversed_amount = max(s.reversed_amount, u(r, 24, 8))
        s.legs |= BACK
        return 'applied'

    # -- settlement of one approval
    def settle_approval(self, s, led, now, closes):
        if self.R < 7:
            return super().settle_approval(s, led, now, closes)
        self.confirm(s, led, now)
        self.post_parts(s, led, now)
        self.release(s, led, now)
        self.over_clearing(s)
        if closes and s.state == OPEN and now - s.settled_s >= self.HOLD * 86_400:
            led.confirmed_holds -= s.hold
            s.state, s.hold, s.settled_s = EXPIRED, 0, now

    def confirm(self, s, led, now):
        if s.state != PENDING or not s.legs & 1 or not s.response:
            return
        s.settled_s = now
        if s.response == 1:
            s.state, s.hold = OPEN, s.request_amount
            led.confirmed_holds += s.hold
        else:
            s.state = DECLINED

    def post_parts(self, s, led, now):
        d = s.clearing_amount - s.posted
        if d == 0:
            return
        s.posted += d
        led.posted_balance += d
        led.cycle_purchases += d
        led.cycle_purchase_count += 1
        if s.state == OPEN:
            return
        s.settled_s = now
        if s.state in (CLEARED, EXPIRED, REVERSED):
            s.flags |= AFTER_END
        else:
            s.flags |= NO_APPROVAL
            if s.state == PENDING:
                s.state = CLEARED

    def stands(self, s):
        return max(0, s.request_amount - s.reversed_amount)

    def release(self, s, led, now):
        if s.state != OPEN:
            return
        rest = 0 if s.legs & FINAL else max(0, self.stands(s) - s.posted)
        led.confirmed_holds -= s.hold - rest
        s.hold = rest
        if rest == 0:
            s.state, s.settled_s = CLEARED if s.posted else REVERSED, now

    def over_clearing(self, s):
        if s.state in (CLEARED, EXPIRED, REVERSED) and not s.flags & NO_APPROVAL and s.posted > self.stands(s):
            s.flags |= OVER_CLEARED


def PART(acc, app, x, t, part=0, more=0, tail=b'', **k):
    return leg(4, acc, app, x, t, tail=bytes([part, more]) + tail, **k)


def REVERSE(acc, app, total, t, **k):
    return leg(8, acc, app, total, t, **k)
