"""Model B of rules version 12: version 10's model B (../front-of-path/front_b.py) behind a second door, that of the numbers.

Version 10 never hears of a number.  The door reads it with arithmetic, says 9, 10 or 7 itself where version 10 would have said
something else, and otherwise lets version 10 decide and looks at the egress afterwards: when a purchase by the virtual card went
out, it is paid from what the card may still spend.  The last sixteen bytes of an AUTH slot are one table of four numbers of
32 bits.  What ends in a settlement step is found by a date and not by counting months."""
import datetime
import os
import sys
from dataclasses import dataclass, replace
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path')]
import front_b as front
from front_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

PLACE = {1: 48, 2: 52, 3: 60}                               # by class: where the word stands
LEFT = 56
MODE = {1: 2, 2: 5, 3: 6}                                   # by kind of token: the entry mode it is good for
BOUND = (2, 6, 7)                                           # kinds that name a merchant
ONCE = (5, 7)
EIGHT = 10**8


def digit_sum(v):
    total, twice = 0, False
    while v:
        v, d = divmod(v, 10)
        total += sum(divmod(d * 2, 10)) if twice else d
        twice = not twice
    return total


def read(v):
    """A number -> (class, issuer, account within the issuer), or None when it is no number."""
    if v // 10**15 != 9 or digit_sum(v) % 10:
        return None
    return v // 10**14 % 10, v // 10**9 % 10**5, v // 10 % EIGHT


@dataclass
class Params(front.Params):
    rules_version: int = 12


class Card(front.Card):
    def __init__(self, p):
        v = p.rules_version
        if v == 12 and p.issuers > 0 and p.a > EIGHT * p.issuers:
            raise Refused("a ninth digit")
        super().__init__(replace(p, rules_version=10 if v == 12 else v))
        self.p, self.numbers, self.cls = p, v == 12, 0

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        self.cls, self.issue = 0, None
        if not self.numbers or cat not in (2, 3, 12) or cat != 12 and not sec:
            ok = super().app_ok(rec, ts, dom_id, cat, val, sec, flags)
            return ok and (cat not in (2, 3) or self.byte < 96)
        got = read(sec)
        a = (dom_id if cat == 12 else int.from_bytes(rec[64:68], "little")) - 1
        if not got or got[0] not in PLACE or a < 0 or got[1] - 1 + got[2] * self.p.issuers != a or got[1] > self.p.issuers:
            return False
        if cat != 12:
            ok = super().app_ok(rec, ts, dom_id, cat, val, 0, flags)
            self.cls = got[0]
            return ok and self.byte < 96                    # a wrong value: the leg does not arrive
        action, kind, month, zero = rec[64:68]
        merchant = int.from_bytes(rec[68:72], "little")
        if not flags & 1 or not self.open_ns <= ts < self.end_ns or a >= self.p.a or zero or any(rec[72:]):
            return False
        if action == 2:
            self.issue = 0
            return kind == month == merchant == 0 and val == EIGHT - 1
        self.issue = kind + 8 + 32 * month + 4096 * merchant
        return (action == 1 and kind in ((4, 5, 6, 7) if got[0] == 3 else (1, 2, 3)) and month < 128 and merchant < 1 << 20
                and (kind in BOUND or not merchant) and (0 < val < EIGHT if got[0] == 3 else val == EIGHT - 1))

    def push(self, rec):
        self.door = rec
        return super().push(rec)

    def clearing(self, h, ts, val):                         # a category that version 10 does not know arrives here
        if int.from_bytes(self.door[20:22], "little") != 12:
            return super().clearing(h, ts, val)
        h, cls = int.from_bytes(self.door[16:20], "little"), read(int.from_bytes(self.door[32:40], "little"))[0]
        now = self.g(h, PLACE[cls], 4)
        if not self.issue:
            self.s(h, PLACE[cls], 4, now & ~24 | 16)
        elif not now & 24:
            self.s(h, PLACE[cls], 4, self.issue)
            if cls == 3:
                self.s(h, LEFT, 4, val)

    def say(self, h, n, code):
        """An answer that version 10 did not give, with the bookkeeping that every answer brings."""
        place = n - self.g(h, 2, 2)
        if place < 0 or place < 16 and self.g(h, 16, 8) >> 4 * place & 15:
            return
        for off in (4, 36):
            self.s(h, off, 2, max(self.g(h, off, 2), n + 1))
        if place < 16:
            self.add(h, 16, 8, code << 4 * place)

    def decide(self, rec, a, n, x, issuer):
        if not self.cls or issuer != 1 + a % self.p.issuers:
            return super().decide(rec, a, n, x, issuer)
        h, late = self.auth(a), int.from_bytes(rec[80:84], "little") > self.p.standin_timer_ms
        kind, merchant = self.g(h, PLACE[self.cls], 4) & 31, self.g(h, PLACE[self.cls], 4) >> 12
        here = merchant == int.from_bytes(rec[72:76], "little")
        live, kind, mode = kind >> 3 == 1, kind & 7, rec[84]
        if self.cls < 3:
            good = live and MODE[kind] == mode and (kind != 2 or here)
        else:
            good = late or live and mode > 3
        if not good:
            self.refused(h, n)
            return self.say(h, n, 9)
        if self.cls == 3 and late:
            self.refused(h, n)
            return self.say(h, n, 7)
        if self.cls == 3 and not late and self.g(h, 0, 1) and (x > self.g(h, LEFT, 4) or kind in BOUND and not here):
            over = self.refused(h, n)
            return self.say(h, n, 5 if over else 10)
        before = len(self.egress)
        super().decide(rec, a, n, x, issuer)
        if self.cls == 3 and len(self.egress) > before:
            self.add(h, LEFT, 4, -x)
            if kind in ONCE:
                self.add(h, PLACE[3], 4, 8)                 # from active to ended

    def tick(self, S):
        settled = self.g(0, 16, 4)
        super().tick(S)
        if not self.numbers or self.g(0, 16, 4) == settled:
            return
        first = datetime.date(1970, 1, 1) + datetime.timedelta(days=self.p.start_day)
        for a in range(self.p.a):
            for off in PLACE.values():
                w = self.g(self.auth(a), off, 4)
                if w >> 3 & 3 == 1:
                    y, m = divmod(first.month - 1 + (w >> 5 & 127) + 1, 12)
                    over = datetime.date(first.year + y, m + 1, 1) - datetime.date(1970, 1, 1)
                    if S >= over.days * DAY_NS:
                        self.s(self.auth(a), off, 4, w + 8)
