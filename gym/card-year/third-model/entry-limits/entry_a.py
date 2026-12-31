"""Model A of rules version 20: version 12's model A (../tokens/tokens_a.py) with limits on claimed requests and a virtual card that
gets back what was not used, written from entry-limits-specs.md alone, line by line.

Model(R=20, ENTRY_POINTS=100, ...).push(record); load(table, epoch) goes on from a table alone.  Versions 7 to 9, 11 and 13 to 19 are
not in this tree and are refused."""
import os
import sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens')]
import tokens_a as tokens
from tokens_a import *  # noqa: F401,F403  the builders and constants of the versions before
from tokens_a import DAY_NS, parts, u, word
from model_a import EXPIRED, PENDING

F['AUTH'].update(entry_points=(39, 1, 0), card_left=(56, 4, 1))
DECLINED_ENTRY = 11
MARK = 128                                                  # bit 7 of APPROVAL.presentation: made with the virtual card
LOWEST = -2**31
WINDOW = 16                                                 # the numbers that a log holds
POINT = 10_000                                              # cents: a request costs 1 point, and 1 more for each full 100 dollars


def cost(x):
    return 1 + x // POINT


class Model(tokens.Model):
    def __init__(self, R=20, ENTRY_MAX_SWIPED=50_000, ENTRY_MAX_KEYED=20_000, ENTRY_MAX_ON_FILE=100_000, ENTRY_MAX_ONLINE=50_000,
                 ENTRY_POINTS=100, **kw):
        if R not in (1, 2, 3, 4, 5, 6, 10, 12, 20):
            raise Refused('R')
        if R >= 20:
            for name, v, top in (('ENTRY_MAX_SWIPED', ENTRY_MAX_SWIPED, MOST), ('ENTRY_MAX_KEYED', ENTRY_MAX_KEYED, MOST),
                                 ('ENTRY_MAX_ON_FILE', ENTRY_MAX_ON_FILE, MOST), ('ENTRY_MAX_ONLINE', ENTRY_MAX_ONLINE, MOST),
                                 ('ENTRY_POINTS', ENTRY_POINTS, 255)):
                if not 0 <= v <= top:
                    raise Refused(name)
        super().__init__(R=min(R, 12), **kw)
        self.R = R
        self.CEILING = {SWIPE: ENTRY_MAX_SWIPED, KEYED: ENTRY_MAX_KEYED, ON_FILE: ENTRY_MAX_ON_FILE, ONLINE: ENTRY_MAX_ONLINE}
        self.POINTS = ENTRY_POINTS

    # -- the decision
    def entry_test(self, s, n, x, mode):
        """True when the request passes; its points are then used. s.network_next is the one before the request."""
        if self.CEILING[mode] and x > self.CEILING[mode]:
            return False
        if self.POINTS:
            if n < s.network_next or s.entry_points + cost(x) > self.POINTS:
                return False
            s.entry_points += cost(x)
        return True

    def auth_decide(self, r):
        if self.R < 20:
            return super().auth_decide(r)
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s, c, proof = u(r, 24, 8), self.auth(a), self.cls(r), result(r)
        if proof != PROVEN and n >= s.network_next + WINDOW:
            return 'dropped'                                # it leaves nothing at all
        within = self.limit_test(s, n)
        i = n - s.window_base
        if i < 0 or i <= 15 and s.decision_log >> 4 * i & 15:
            return 'ignored'
        routed, late = u(r, 78, 2) == 1 + a % self.I, u(r, 80, 4) > self.TIMER
        kind, state, month, lock = parts(s.card_word)
        bad_token = c in (FIRST, SECOND) and not self.token_good(s, r)
        passed = True
        if routed and not late and proof == CLAIMED and not bad_token:
            passed = self.entry_test(s, n, x, r[84])
        if not routed:
            code = 4
        elif bad_token:
            code = DECLINED_CREDENTIAL
        elif late and proof == REFUSED:
            code = DECLINED_PRESENTATION
        elif late and c == CARD:
            code = STANDIN_DECLINED
        elif late:
            code = self.network_answers(s, n, x)
        elif c == CARD and not (state == ACTIVE and r[84] in (KEYED, ON_FILE, ONLINE)):
            code = DECLINED_CREDENTIAL
        elif s.status == 0:
            code = 3
        elif proof == REFUSED:
            code = DECLINED_PRESENTATION
        elif not within:
            code = 5
        elif not passed:
            code = DECLINED_ENTRY
        elif c == CARD and (x > s.card_left or kind in (REUSABLE_LOCKED, SINGLE_LOCKED) and lock != u(r, 72, 4)):
            code = DECLINED_CONTROL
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
            if c == CARD:
                s.card_left -= x
                if kind in (SINGLE, SINGLE_LOCKED):
                    s.card_word = word(kind, ENDED, month, lock)
        if code in (1, STANDIN_APPROVED):
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

    # -- the mark
    def auth_record(self, r):
        did = super().auth_record(r)
        if self.R >= 20 and did == 'applied' and self.cls(r) == CARD:
            q = self.slot(u(r, 16, 4))
            if not q.legs & 2:                              # after a charge that came before this leg the approval stays unmarked
                q.presentation |= MARK
        return did

    # -- giving back
    def move(self, a, d):
        s = self.auth(a)
        if parts(s.card_word)[0]:                           # an account that never had a virtual card has nothing to move
            s.card_left = max(LOWEST, min(MOST, s.card_left + d))

    def window_close(self, a, w):
        s = self.auth(a)
        said = [s.window_base + i for i in range(16) if s.decision_log >> 4 * i & 15 == 1 and s.window_base + i < self.N]
        super().window_close(a, w)
        self.closing = a
        for n in said if self.R >= 20 else ():
            q = self.approval(a, n)
            if q.presentation & MARK and q.state != PENDING:
                self.move(a, q.request_amount)              # no hold will form for it

    def settle_approval(self, s, led, now, closes):
        before, self.sum, self.held = s.state, 0, 0
        super().settle_approval(s, led, now, closes)
        if self.R >= 20 and s.presentation & MARK:
            if s.state == EXPIRED != before:
                self.sum += self.held
            if self.sum:
                self.move(self.closing, self.sum)

    def post(self, s, led, now):
        hold, posted = s.hold, s.posted                     # after the confirm rule: what it held is what the decision took
        super().post(s, led, now)
        self.sum, self.held = hold - s.hold - (s.posted - posted), s.hold

    def cycle_close(self, a, d, cut):
        before = self.ledger(a).cycles_closed
        super().cycle_close(a, d, cut)
        if self.R >= 20 and self.ledger(a).cycles_closed != before:
            self.auth(a).entry_points = 0
