"""Model A of rules version 17: version 6's model A (../stand-in/standin_a.py) with stand-in completed, written from
stand-in-complete-specs.md alone, line by line: a block of up to four days, the issuer's late answer, the amount in a report, and
the comparison when a block ends.

Model(R=17, STANDIN_DAY2_SUM=..., ...).push(record); load(table, epoch) goes on from a table alone, as a resumed run does."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'stand-in'))
import standin_a as standin
from standin_a import *  # noqa: F401,F403  the builders and constants of the versions before

V = 17                                                      # the number of this version, here and in complete_b.py
F['LEDGER'].update(block_first=(28, 2, 0))
F['WORLD'].update(standin_breaks=(32, 4, 0))
LATE_KIND = 17
STANDIN_CONFIRMED = 12                                      # yes from the network and a late yes from the issuer
UNREPORTED = 32                                             # bit 5 of APPROVAL.flags
SUMS = ('STANDIN_DAY_SUM', 'STANDIN_DAY2_SUM', 'STANDIN_DAY3_SUM', 'STANDIN_DAY4_SUM')
COUNTS = ('STANDIN_DAY_COUNT', 'STANDIN_DAY2_COUNT', 'STANDIN_DAY3_COUNT', 'STANDIN_DAY4_COUNT')
NEW = dict(STANDIN_DAY2_SUM=75_000, STANDIN_DAY3_SUM=75_000, STANDIN_DAY4_SUM=75_000,
           STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8, STANDIN_DAY4_COUNT=8)


def day_of(block):                                          # AUTH byte 38, bits 5 to 7: 0 none, 1 to 4 the day, 5 to 7 marked
    return block - 4 if block > 4 else block


class Model(standin.Model):
    def __init__(self, R=V, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5, **kw):
        if R not in (1, 2, 3, 4, 5, 6, V):
            raise Refused('R')
        new = {k: kw.pop(k, v) for k, v in NEW.items()}
        super().__init__(R=min(R, 6), STANDIN_DAY_SUM=STANDIN_DAY_SUM, STANDIN_DAY_COUNT=STANDIN_DAY_COUNT, **kw)
        self.R = R
        have = dict(new, STANDIN_DAY_SUM=STANDIN_DAY_SUM, STANDIN_DAY_COUNT=STANDIN_DAY_COUNT)
        self.SUMS, self.COUNTS = [have[k] for k in SUMS], [have[k] for k in COUNTS]
        if R >= V:
            for name in SUMS:
                if not 0 <= have[name] <= 99_999_999:
                    raise Refused(name)
            for name in COUNTS:
                if not 0 <= have[name] <= 31:
                    raise Refused(name)
            for row in (self.SUMS, self.COUNTS):
                if any(b < a for a, b in zip(row, row[1:])):
                    raise Refused('falling limits')

    # -- the two parts of AUTH byte 38
    def block(self, s): return s.standin_count >> 5
    def count(self, s): return s.standin_count & 31
    def put(self, s, block, count): s.standin_count = block << 5 | count

    # -- records
    def push(self, rec):
        rec = bytes(rec)
        if self.R < V or self.ended or rec[22] != 1 or u(rec, 20, 2) != LATE_KIND or self.host(rec):
            return super().push(rec)
        amount = rec[24:32] if any(rec[24:32]) else b'\1' + bytes(7)      # 0 answers an extension for 0 (LIFE-218)
        if not self.application(rec[:20] + b'\2' + rec[21:24] + amount + rec[32:]):    # formed like the AUTH_DECIDE it answers
            return self.dead(rec, 11, 0)
        self.clean = False
        return self.late_answer(rec)

    def advice(self, r):
        s = self.slot(u(r, 16, 4))
        if self.R >= V and s.legs & RECORDED and u(r, 24, 8) != s.request_amount:
            return 'another amount'
        return super().advice(r)

    def late_answer(self, r):
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s = u(r, 24, 8), self.auth(a)
        i = n - s.window_base
        if not 0 <= i <= 15 or s.decision_log >> 4 * i & 15 != STANDIN_APPROVED:
            return 'nothing to answer'
        if u(r, 78, 2) != 1 + a % self.I:
            return 'not its issuer'
        if s.status == 0 or s.request_limit and s.cycle_requests == s.request_limit or x > s.open_to_buy - s.holds_window:
            return 'late no'
        s.decision_log += STANDIN_CONFIRMED - STANDIN_APPROVED << 4 * i
        s.holds_window += x
        return 'late yes'

    # -- the decision leg
    def auth_decide(self, r):
        if self.R < V:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s = u(r, 24, 8), self.auth(a)
        within = self.limit_test(s, n)
        i = n - s.window_base
        if i < 0 or i <= 15 and s.decision_log >> 4 * i & 15:
            return 'ignored'
        routed, late = u(r, 78, 2) == 1 + a % self.I, u(r, 80, 4) > self.TIMER
        if routed and not late and n >= s.network_next and self.block(s) in (1, 2, 3):
            self.put(s, self.block(s) + 4, self.count(s))   # an answer in time marks the open block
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
        if self.R < V:
            return super().network_answers(s, n, x)
        block, count = self.block(s), self.count(s)
        day = day_of(block) or 1                            # without a block the limits of day 1 hold
        if n < s.network_next or x > self.MAX or s.standin_sum + x > self.SUMS[day - 1] or count + 1 > self.COUNTS[day - 1]:
            return STANDIN_DECLINED
        s.standin_sum += x
        self.put(s, block or 1, count + 1)
        return STANDIN_APPROVED

    # -- settlement
    def tick(self, S):
        if self.R < V:
            return super().tick(S)
        before = self.slot(0).days_closed
        did = super(standin.Model, self).tick(S)            # the step of version 5, without the reset of version 6
        k = self.slot(0).days_closed - before
        if k:
            for a in range(self.A):
                self.move_block(a, k)
        return did

    def window_close(self, a, w):
        if self.R < V:
            return super().window_close(a, w)
        s, led = self.auth(a), self.ledger(a)
        B, X, log = s.window_base, s.window_next, s.decision_log
        if self.block(s) and led.block_first == 0:          # the block opened in the window that ends here
            led.block_first = B + 1
        total = 0
        for i in range(16):
            if log >> 4 * i & 15 in (1, STANDIN_CONFIRMED) and B + i < self.N:
                q = self.approval(a, B + i)
                if q.legs & RECORDED:
                    total += q.request_amount
        if total != s.holds_window:
            w.recon_breaks += 1
        for n in range(B, X):
            i = n - B
            self.approval(a, n).response = (log >> 4 * i & 15 if i <= 15 else 0) or 15
        s.decision_log, s.holds_window, s.window_base = 0, 0, X

    def settle_approval(self, s, led, now, closes):
        if self.R >= V and s.state == PENDING and s.response == STANDIN_CONFIRMED and s.legs & RECORDED:
            s.state, s.hold, s.settled_s = OPEN, s.request_amount, now
            led.confirmed_holds += s.request_amount
        return super().settle_approval(s, led, now, closes)

    def post(self, s, led, now):
        mark = s.flags & UNREPORTED
        super().post(s, led, now)
        s.flags |= mark

    def move_block(self, a, k):
        s, led, w = self.auth(a), self.ledger(a), self.slot(0)
        block = self.block(s)
        if not block:
            return
        if block <= 4 and block + k <= 4:                   # no mark, and the fourth day not passed
            return self.put(s, block + k, self.count(s))
        known = total = 0
        for n in range(led.block_first - 1, s.window_base):
            q = self.approval(a, n)
            if q.response == STANDIN_CONFIRMED or q.response == STANDIN_APPROVED and q.legs & ADVISED:
                known += 1
                total += q.request_amount
            elif q.response == STANDIN_APPROVED:
                q.flags |= UNREPORTED
        if (known, total) != (self.count(s), s.standin_sum):
            w.standin_breaks += 1
        s.standin_sum, s.standin_count, led.block_first = 0, 0, 0


def LATE(acc, app, x, t, answer_ms=9_000, **k):             # addressed to the account, like the request it answers
    r = bytearray(DECIDE(acc, app, x, t, answer_ms=answer_ms, **k))
    r[20] = LATE_KIND
    return seal(r)
