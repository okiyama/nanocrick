"""Model B of rules version 20: version 12's model B (../tokens/tokens_b.py), overruled afterwards.

Version 12 decides every request and settles every step without knowing of limits by entry method.  Then this layer looks at what it
did.  A request that the entry limits refuse and that version 12 answered with 1, 2 or 10 is taken back: the account's bytes are put
as they were, the egress record goes away, and the log entry says 11.  What a virtual card gets back is read off two pictures of the
account's approvals, one from before the step and one from after it."""
import os
import sys
from dataclasses import dataclass, replace
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tokens')]
import tokens_b as tokens
from tokens_b import BOUND, DAY_NS, LEFT, MODE, PLACE, Refused, read  # noqa: F401

USED = 39                                                   # points used
OVERRULED = (1, 2, 10)                                      # what comes after the entry limits
HUNDRED_DOLLARS = 10_000
CEILINGS = ('', '', '', 'entry_max_swiped', 'entry_max_keyed', 'entry_max_on_file', 'entry_max_online')     # by entry mode
FLOOR, TOP = -(1 << 31), 10**8 - 1


@dataclass
class Params(tokens.Params):
    rules_version: int = 20
    entry_max_swiped: int = 50_000
    entry_max_keyed: int = 20_000
    entry_max_on_file: int = 100_000
    entry_max_online: int = 50_000
    entry_points: int = 100


class Card(tokens.Card):
    def __init__(self, p):
        v = p.rules_version
        self.limits = v == 20
        super().__init__(replace(p, rules_version=12 if v == 20 else v))
        self.p = p
        if self.limits and not (0 <= p.entry_points < 256 and all(0 <= getattr(p, c) < 10**8 for c in CEILINGS[3:])):
            raise Refused("entry limits")

    def g(self, h, off, size, signed=False):                # the amount left is the one field whose sign changes
        return super().g(h, off, size, signed or off == LEFT and size == 4 and self.limits and 0 < h <= self.p.a)

    # -- the decision
    def price(self, x):
        return x // HUNDRED_DOLLARS + 1

    def refused_at_the_door(self, h, n, x, mode, known):
        """The ceiling, the order of the numbers, the points; what passes pays."""
        ceiling, used, most = getattr(self.p, CEILINGS[mode]), self.g(h, USED, 1), self.p.entry_points
        if 0 < ceiling < x:
            return True
        if not most:
            return False
        if n < known or self.price(x) > most - used:
            return True
        self.s(h, USED, 1, used + self.price(x))
        return False

    def token_out_of_place(self, h, rec):
        if self.cls not in (1, 2):
            return False
        w = self.g(h, PLACE[self.cls], 4)
        return w >> 3 & 3 != 1 or MODE[w & 7] != rec[84] or w & 7 == 2 and w >> 12 != int.from_bytes(rec[72:76], "little")

    def decide(self, rec, a, n, x, issuer):
        if not self.limits:
            return super().decide(rec, a, n, x, issuer)
        h, sent = self.auth(a), len(self.egress)
        place, known = n - self.g(h, 2, 2), self.g(h, 36, 2)
        if self.byte >> 5 > 1 and n - known > 15:           # without a proof nobody leaps over a whole window
            return
        fresh = place > 15 or place >= 0 and not self.g(h, 16, 8) >> 4 * place & 15
        late = int.from_bytes(rec[80:84], "little") > self.p.standin_timer_ms
        asked = fresh and not late and self.byte >> 5 == 2 and issuer == 1 + a % self.p.issuers and not self.token_out_of_place(h, rec)
        money, card = self.g(h, 28, 4), self.t[h * 64 + 56:h * 64 + 64]
        super().decide(rec, a, n, x, issuer)
        if asked and self.refused_at_the_door(h, n, x, rec[84], known) and place < 16:
            code = self.g(h, 16, 8) >> 4 * place & 15
            if code in OVERRULED:
                del self.egress[sent:]
                self.s(h, 28, 4, money)
                self.t[h * 64 + 56:h * 64 + 64] = card
                self.add(h, 16, 8, 11 - code << 4 * place)

    # -- the mark
    def record(self, h, ts, val, merchant, mcc):
        legs = self.g(h, 0, 1)
        super().record(h, ts, val, merchant, mcc)
        if self.limits and self.cls == 3 and not legs & 1 and not self.g(h, 56, 4):
            self.add(h, 1, 1, 128)

    # -- giving back
    def picture(self, a):
        return [(self.g(h, 48, 1), self.g(h, 49, 1), self.g(h, 50, 1) & 1, self.g(h, 52, 4) + self.g(h, 56, 4), self.g(h, 4, 4))
                for h in range(self.approval(a, 0), self.approval(a, 0) + self.p.n)]

    def tick(self, S):
        if not self.limits:
            return super().tick(S)
        settled, accounts = self.g(0, 16, 4), range(self.p.a)
        before, closed = [self.picture(a) for a in accounts], [self.g(self.ledger(a), 24, 2) for a in accounts]
        super().tick(S)
        if self.g(0, 16, 4) == settled:
            return
        for a in accounts:
            h, first, second = self.auth(a), [], []
            for n, (old, new) in enumerate(zip(before[a], self.picture(a))):
                if self.g(self.approval(a, n), 1, 1) < 128:
                    continue
                state, answer, _, use, _ = old
                state_now, answer_now, unapproved, use_now, amount = new
                if state and not answer and answer_now == 1:
                    first.append(amount)                    # an approval that was closed before its answer was known
                taken = amount if not state and state_now in (1, 2, 4) and not unapproved else 0
                second.append(use + taken - use_now)
            for d in first + second:
                if self.g(h, 60, 4) & 7:
                    self.s(h, LEFT, 4, min(TOP, max(FLOOR, self.g(h, LEFT, 4) + d)))
            if self.g(self.ledger(a), 24, 2) != closed[a]:
                self.s(h, USED, 1, 0)
