"""Model A of rules version 13: version 7's model A (../approval-parts/parts_a.py) with estimates, extending requests and the
settling between the numbers of a purchase, written phase by phase in the order of the step.
Below version 13 it is version 7's model."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_a as parts
from parts_a import *  # noqa: F401,F403  the builders and constants of versions 4, 5 and 7

F['APPROVAL'].update(first_number=(44, 2, 0), first_day=(46, 2, 0))
SERVED, UNMATCHED, DAY = 6, 8, 86_400
ESTIMATE, EXTENDING = 64, 128                               # bits 6 and 7 of legs
FINAL_KIND, ESTIMATE_KIND, EXTENDING_KIND = 0, 1, 2         # payload byte 33
ENDED = CLEARED, EXPIRED, REVERSED, SERVED
MAX = 99_999_999


class Model(parts.Model):
    def __init__(self, R=13, ESTIMATE_DAYS=30, ESTIMATE_LIFE_DAYS=90, **kw):
        if R not in (1, 2, 3, 4, 5, 7, 13):
            raise Refused('R')
        if R == 13 and not (1 <= ESTIMATE_DAYS <= 3_660 and 1 <= ESTIMATE_LIFE_DAYS <= 3_660):
            raise Refused('ESTIMATE')
        super().__init__(R=min(R, 7), **kw)
        self.R, self.ESTIMATE, self.LIFE = R, ESTIMATE_DAYS, ESTIMATE_LIFE_DAYS

    # -- intake
    def push(self, rec):
        rec = bytes(rec)
        kind = u(rec, 20, 2)
        if self.R < 13 or self.ended or rec[22] != 1 or kind not in (2, 3) or self.host(rec):
            return super().push(rec)
        if not self.request_fits(rec, kind):
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.auth_decide(rec) if kind == 2 else self.auth_record(rec)

    def request_fits(self, r, kind):
        acc, app, mark, first = u(r, 64, 4), u(r, 68, 4), r[97], u(r, 98, 2)
        if not (r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS and not any(r[32:40])
                and 1 <= acc <= self.A and self.P0 <= app < self.slot_count and (app - self.P0) // self.N == acc - 1
                and u(r, 16, 4) == (acc if kind == 2 else app) and not any(r[80:97]) and not any(r[100:])):
            return False
        x = int.from_bytes(r[24:32], 'little', signed=True)
        if mark == EXTENDING_KIND:
            return 0 <= x <= MAX and first < (app - self.P0) % self.N
        return mark in (FINAL_KIND, ESTIMATE_KIND) and first == 0 and 1 <= x <= MAX

    def auth_decide(self, r):
        if self.R < 13 or u(r, 24, 8):
            return super().auth_decide(r)
        s = self.auth((u(r, 68, 4) - self.P0) // self.N)    # an amount of 0 is not tested against the credit
        free = s.open_to_buy
        s.open_to_buy = max(free, s.holds_window)
        did = super().auth_decide(r)
        s.open_to_buy = free
        return did

    def auth_record(self, r):
        s, first = self.slot(u(r, 16, 4)), not self.slot(u(r, 16, 4)).legs & 1
        did = super().auth_record(r)
        if self.R >= 13:
            if first and r[97]:
                s.legs |= ESTIMATE if r[97] == ESTIMATE_KIND else ESTIMATE | EXTENDING
            if r[97] == EXTENDING_KIND and s.first_number == 0:
                s.first_number = u(r, 98, 2) + 1
        return did

    # -- settlement: the approvals of one account together
    def tick(self, S):
        p = self.slot(0).last_settle_ns or self.START_NS
        self.step = self.sec(S), S // DAY_NS > p // DAY_NS
        return super().tick(S)

    def window_close(self, a, w):
        super().window_close(a, w)
        if self.R >= 13:
            self.settle_account(a, *self.step)

    def settle_approval(self, s, led, now, closes):
        if self.R < 13:
            super().settle_approval(s, led, now, closes)

    def purchases(self, a):
        """The recorded and named approvals of the account by first approval, each a list in the order of the numbers."""
        out, root = {}, {}
        for n in range(self.N):
            s = self.slots.get(self.P0 + a * self.N + n)
            if s is not None:
                m = s.first_number - 1 if s.legs & EXTENDING else n
                root[n] = root.get(m, m)
                out.setdefault(root[n], []).append(s)
        return out

    def settle_account(self, a, now, closes):
        led = self.ledger(a)
        groups = list(self.purchases(a).values())
        fresh, joined, given = set(), set(), set()          # approvals of this step, by identity
        before = {id(s) for g in groups for s in g if s.state == OPEN}
        for s in (s for g in groups for s in g):
            was = s.state
            self.confirm(s, led, now)
            if was == PENDING and s.state == OPEN:
                fresh.add(id(s))
            elif was == PENDING and s.state == DECLINED and s.legs & ESTIMATE:
                s.request_amount = 0
        for g in groups:
            self.join(g, led, now, closes, fresh, joined)
            live = any(s.state == OPEN for s in g)
            quiet = {id(s) for s in g if s.state == EXPIRED and s.legs & ESTIMATE and s.posted == s.clearing_amount}
            for s in g:
                self.post_one(s, led, now, live)
            self.settle_numbers(g, fresh, before, given)
            shut = any(s.legs & FINAL or s.state == CLEARED and s.flags & NO_APPROVAL for s in g)
            for s in g:
                self.release_one(s, led, now, shut, id(s) in given)
                if id(s) in fresh - joined and s.state == SERVED and s.legs & EXTENDING:
                    s.flags |= UNMATCHED
                if s.state in ENDED and not s.flags & NO_APPROVAL and s.posted > self.stands(s) and id(s) not in quiet:
                    s.flags |= OVER_CLEARED
            if closes:
                open_now = [s for s in g if s.state == OPEN]
                for s in open_now:
                    if self.over(s, now):
                        led.confirmed_holds -= s.hold
                        if s.legs & ESTIMATE or len(open_now) > 1:
                            s.legs |= ESTIMATE
                            s.request_amount = s.clearing_amount + s.reversed_amount
                        s.state, s.hold, s.settled_s = EXPIRED, 0, now

    def post_one(self, s, led, now, live):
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
        if s.state in ENDED:
            s.flags |= 0 if live else AFTER_END             # late only when no request of the purchase is open
        else:
            s.flags |= NO_APPROVAL
            s.state = CLEARED if s.state == PENDING else s.state

    def life_over(self, s, now):
        day = s.first_day or -(-s.settled_s // DAY)
        return now >= (day + self.LIFE) * DAY

    def over(self, s, now):
        if s.legs & ESTIMATE:
            return now - s.settled_s >= self.ESTIMATE * DAY or self.life_over(s, now)
        return now - s.settled_s >= self.HOLD * DAY

    def join(self, g, led, now, closes, fresh, joined):
        def last(s):                                        # ends in this step, whatever joins it
            return closes and (self.life_over(s, now) if s.legs & ESTIMATE else self.over(s, now))
        bearer = next((s for s in g if s.state == OPEN and s.request_amount and not last(s)), None)
        for s in g:
            if s.state != OPEN or not s.legs & EXTENDING or s is bearer:
                continue
            x = s.request_amount
            if bearer is not None and bearer.request_amount + x <= MAX:
                if x or bearer.legs & ESTIMATE:
                    joined.add(id(s))
                if bearer.legs & ESTIMATE:
                    bearer.first_day = bearer.first_day or -(-bearer.settled_s // DAY)
                    bearer.settled_s = max(bearer.settled_s, s.settled_s)
                bearer.request_amount += x
                bearer.hold += x
                led.confirmed_holds += x - s.hold
            elif x:
                continue                                    # stands by itself
            s.request_amount, s.hold, s.state, s.settled_s = 0, 0, SERVED, now
        first = g[0]
        if any(s.state == OPEN and s.legs & EXTENDING for s in g) and not first.legs & ESTIMATE and first.legs & 1 \
                and first.state in (DECLINED, *ENDED):
            first.legs |= ESTIMATE
            if first.state == DECLINED:
                first.request_amount = 0
            elif first.state == EXPIRED:
                first.request_amount = min(first.request_amount, first.posted + first.reversed_amount)

    def settle_numbers(self, g, fresh, before, given):
        def left(s):
            return max(0, s.request_amount - s.reversed_amount - s.clearing_amount)

        def beyond(s):
            if s.state == PENDING or s.state == CLEARED and s.flags & NO_APPROVAL:
                return 0
            return max(0, s.reversed_amount + s.clearing_amount - s.request_amount)
        # the full amount: an extension that begins to stand where nothing was open and something has expired
        begun = [s for s in g if s.state == OPEN and s.legs & EXTENDING and id(s) in fresh]
        if begun and any(s.state == EXPIRED for s in g) and not any(id(s) in before for s in g):
            n = begun[0]
            for m in g:
                if m.state != OPEN:
                    k = min(left(n), m.clearing_amount)
                    n.request_amount -= k
                    m.request_amount += min(k + m.reversed_amount, beyond(m))   # what was reversed before takes nothing from n
                    if k:
                        given.add(id(n))
        for m in g:
            for o in g:
                if o is not m and o.state == OPEN and beyond(m) and left(o):
                    t = min(beyond(m), left(o))
                    m.request_amount += t
                    o.request_amount -= t
                    given.add(id(o))

    def release_one(self, s, led, now, shut, gave):
        if s.state != OPEN:
            return
        own = 0 if s.legs & FINAL else max(0, self.stands(s) - s.posted)
        rest = 0 if shut else own
        led.confirmed_holds -= s.hold - rest
        s.hold = rest
        if rest == 0:
            s.settled_s = now
            s.state = SERVED if own else CLEARED if s.posted else SERVED if gave else REVERSED


def EST(cat, acc, app, x, t, **k):
    return leg(cat, acc, app, x, t, tail=bytes(17) + b'\1', **k)


def EXT(cat, acc, app, x, t, first, **k):
    return leg(cat, acc, app, x, t, tail=bytes(17) + b'\2' + first.to_bytes(2, 'little'), **k)
