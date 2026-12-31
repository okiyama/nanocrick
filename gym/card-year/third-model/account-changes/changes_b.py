"""Model B of rules version 24: version 7's model B (../approval-parts/parts_b.py) and another way to say version 24.

Intake: a record of kind 21 is one that version 7 dead-letters with reason 11; version 24 takes the dead letter back when the
record is good. Settlement: one walk over an account's places from the first to the last, with a count of the empty ones since
the last place that was taken. What the walk lets pass competes, for each term, with the change that holds the term already."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_b as parts
from parts_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

KNOWN = 1, 2, 3, 4, 5, 7, 24
TERM = {1: (24, 4), 2: (40, 2)}                             # kind: offset and width of the term in the AUTH slot


@dataclass
class Params(parts.Params):
    rules_version: int = 24
    q: int = 8


def slots_of(p):
    """Slots of the run. Refuses a Q out of range and a table that is too large, before anything is allocated."""
    v = p.rules_version
    if v not in KNOWN:
        raise Refused("rules version")
    q = p.q if v == 24 else 0
    if not 0 <= q < 256:
        raise Refused("Q")
    first, last = parts.limit.life.date(p.start_day), parts.limit.life.date(p.start_day + p.days - 1)
    months = 12 * (last.year - first.year) + last.month - first.month + 1
    if 1 + p.a * (2 + months + p.n + q) >= 2**32:
        raise Refused("slots")
    return p.a * q


class Card(parts.Card):
    def __init__(self, p):
        v, more = p.rules_version, slots_of(p)
        super().__init__(replace(p, rules_version=min(v, 7)))
        self.p, self.R, self.ch0 = p, v, self.slots
        self.slots += more
        self.t.extend(bytes(64 * more))

    # ---- intake ----
    def push(self, rec):
        k = len(self.dlq)
        super().push(rec)
        if self.R < 24 or len(self.dlq) == k or rec[20:22] != b"\x15\0" or self.dlq[k][45:48] != b"\0\x0b\0" or not self.sound(rec):
            return
        self.dlq.pop()
        h, value = struct.unpack_from("<I", rec, 16)[0], struct.unpack_from("<q", rec, 24)[0]
        told = struct.pack("<BxxxI", rec[68], value)        # kind and value, as bytes 1 to 7 of the slot hold them
        legs = self.g(h, 0, 1)
        if legs == 0:
            self.t[64 * h:64 * h + 16] = struct.pack("<BB2xI4xI", 1, rec[68], value, (struct.unpack_from("<Q", rec, 8)[0] - self.open_ns) // NS)
        elif told != struct.pack("<BxxxI", self.g(h, 1, 1), self.g(h, 4, 4)):
            self.s(h, 0, 1, 3)

    def sound(self, rec):
        ts, h, value, second = *struct.unpack_from("<QI", rec, 8), *struct.unpack_from("<qQ", rec[:40], 24)
        account, kind = struct.unpack_from("<IB", rec, 64)
        if not rec[44] & 1 or not self.open_ns <= ts < self.end_ns or second or any(rec[69:]):
            return False
        a, inside = account - 1, h - self.ch0
        if not 0 <= a < self.p.a or not a * self.p.q <= inside < (a + 1) * self.p.q:
            return False
        low, high = {1: (0, 10**8), 2: (1, 65_536)}.get(kind, (0, 0))
        return low <= value < high

    def refused(self, h, n):
        if self.R < 24:
            return super().refused(h, n)
        limit, count, seen = (self.g(h, at, 2) for at in (40, 42, 44))
        if limit in (0, 65_535):
            return False
        if n >= seen:
            self.s(h, 44, 2, n + 1)
            if count < limit:                               # a lowered limit can stand below the count
                self.s(h, 42, 2, count + 1)
                return False
        return True

    # ---- settlement ----
    def tick(self, S):
        settled = self.g(0, 16, 4)
        super().tick(S)
        if self.R >= 24 and self.g(0, 16, 4) != settled:
            for a in range(self.p.a):
                if self.g(self.auth(a), 0, 1):
                    self.settle_changes(a, (S - 1) // DAY_NS)

    def settle_changes(self, a, day):
        first = self.ch0 + a * self.p.q
        holder, best, empty, taken = {}, {}, 0, first - 1   # by kind: the slot whose value holds; the highest that passed
        for h in range(first, first + self.p.q):
            if self.g(h, 48, 1) in (1, 2):
                taken = h
            if self.g(h, 48, 1) == 1:
                holder[self.g(h, 1, 1)] = h
        for h in range(first, first + self.p.q):
            if not self.g(h, 0, 1):
                empty += h > taken
            elif not self.g(h, 48, 1):
                late = empty > 2
                self.t[64 * h + 48:64 * h + 56] = struct.pack("<B3xI", 3 if late else 2, day)
                if not late:
                    empty = 0
                    best[self.g(h, 1, 1)] = h
        au, led = self.auth(a), self.ledger(a)
        for kind, h in best.items():
            if h < holder.get(kind, 0):
                continue
            at, width = TERM[kind]
            old, new = self.g(au, at, width), self.g(h, 4, 4)
            self.s(au, at, width, new)
            self.s(h, 48, 1, 1)
            self.s(h, 56, 4, old)
            if kind == 1:
                self.t[64 * h + 40:64 * h + 48] = self.t[64 * led + 8:64 * led + 16]
                self.t[64 * h + 60:64 * h + 62] = self.t[64 * au + 4:64 * au + 6]
                self.add(au, 8, 8, new - old)

    # ---- a payout ----
    def payout_limit(self, a):
        """One walk back over the changes of the credit limit, from the last to the first."""
        first, base = self.ch0 + a * self.p.q, self.ch0 - self.p.a * self.p.n + a * self.p.n
        best, top = 2**63, self.g(self.auth(a), 24, 4)
        for h in range(first + (self.p.q if self.R >= 24 else 0) - 1, first - 1, -1):
            if self.t[64 * h + 1] != 1 or self.t[64 * h + 48] != 1:
                continue
            old = sum(self.g(base + n, 52, 4) for n in range(min(self.p.n, self.g(h, 60, 2))))
            best = min(best, top + min(old, self.g(h, 40, 8)))
            top = max(top, self.g(h, 56, 4))
        return min(best, top)

    def asked(self, a):
        led, top = self.ledger(a), self.payout_limit(a)
        debt = self.g(led, 0, 8, True)
        room = top - debt - self.g(led, 8, 8)
        return top, max(0, -debt), room, max(0, min(-debt, room))
