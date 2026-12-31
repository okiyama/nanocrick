"""Model B of rules version 13: version 7's model B (../approval-parts/parts_b.py) and another way to say version 13.

Intake: an authorization leg is judged as the version 7 record it would be without its mark and, when it extends, with an amount
of 1 in place of 0. Settlement: no phases that hand amounts from slot to slot. For each purchase the step is worked out on plain
numbers: who is open after the confirmations, who bears the hold, and then two rows of amounts laid side by side, what the numbers
claim beyond their approval and what the open ones have left. Where the two rows overlap, that much moves."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'approval-parts'))
import parts_b as parts
from parts_b import DAY_NS, NS, Refused, crc_of, envelope  # noqa: F401

PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)
TOP, DAY = 99_999_999, 86_400


@dataclass
class Params(parts.Params):
    rules_version: int = 13
    estimate_days: int = 30
    estimate_life_days: int = 90


class Req:
    """One approval as the step sees it."""
    __slots__ = 'h n legs asked claimed back link day0 state answer flags hold posted since was new now got lost joined'.split()


def overlaps(rows, cols):
    """Two lists of (key, amount) laid end to end from 0: yields (row, col, how much of the two lies over each other)."""
    i = j = at = 0
    ri, cj = (rows[0][1] if rows else 0), (cols[0][1] if cols else 0)
    while i < len(rows) and j < len(cols):
        end = min(ri, cj)
        if end > at:
            yield rows[i][0], cols[j][0], end - at
        at = end
        if ri == end:
            i += 1
            ri += rows[i][1] if i < len(rows) else 0
        if cj == end:
            j += 1
            cj += cols[j][1] if j < len(cols) else 0


class Card(parts.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=7 if v == 13 else v))
        if v == 13 and (p.estimate_days not in range(1, 3_661) or p.estimate_life_days not in range(1, 3_661)):
            raise Refused("ESTIMATE")
        self.p, self.R, self.mark = p, v, None

    # ---- intake ----
    def push(self, rec):
        kind = int.from_bytes(rec[20:22], "little")
        if self.R < 13 or rec[22] != 1 or kind not in (2, 3) or rec[44] & 1 and crc_of(rec) != int.from_bytes(rec[40:44], "little"):
            return super().push(rec)
        what, first = struct.unpack_from("<BH", rec, 97)
        own = (int.from_bytes(rec[68:72], "little") - self.ap0) % self.p.n
        twin = bytearray(rec)
        if what < 2 and first == 0 or what == 2 and first < own:
            twin[97:100] = bytes(3)
        if what == 2 and rec[24:32] == bytes(8):
            twin[24] = 1
        struct.pack_into("<I", twin, 40, crc_of(twin))
        self.mark = what, first + 1 if what == 2 else 0, twin[24:32] != rec[24:32]
        k, sent = len(self.dlq), len(self.egress)
        super().push(bytes(twin))
        self.mark = None
        if len(self.dlq) > k:                               # what arrived, not the twin
            self.dlq[k] = bytes(rec[:45]) + self.dlq[k][45:48] + bytes(rec[48:])
        if len(self.egress) > sent:
            out = bytearray(rec)
            out[22] = 2
            struct.pack_into("<I", out, 40, crc_of(out))
            self.egress[sent] = bytes(out)

    def decide(self, rec, a, n, x, issuer):
        if not (self.mark and self.mark[2]):
            return super().decide(rec, a, n, x, issuer)
        h, i = self.auth(a), n - self.g(self.auth(a), 2, 2)
        before = self.g(h, 16, 8)
        super().decide(rec, a, n, 0, issuer)
        log = self.g(h, 16, 8)
        if 0 <= i < 16 and log != before and log >> 4 * i & 15 == 2:    # 0 asks for no credit
            self.s(h, 16, 8, log ^ 3 << 4 * i)
            self.egress.append(bytes(rec))

    def record(self, h, ts, val, merchant, mcc):
        if self.R < 13 or not self.mark:
            return super().record(h, ts, val, merchant, mcc)
        (what, link, nil), full = self.mark, self.g(h, 0, 1) & 1
        super().record(h, ts, 0 if nil else val, merchant, mcc)
        if not full:
            self.bits(h, (0, 64, 192)[what])
        if link and self.g(h, 44, 2) == 0:
            self.s(h, 44, 2, link)

    # ---- settlement ----
    def settle(self, a, h, now, closes_day):
        if self.R < 13:
            return super().settle(a, h, now, closes_day)
        if h == self.approval(a, self.p.n - 1):             # the account is done at its last approval
            self.account(a, now, closes_day)

    def account(self, a, now, closes):
        led, groups, top = self.ledger(a), {}, {}
        for n in range(self.p.n):
            q = Req()
            q.h, q.n, q.new, q.got, q.lost, q.joined = self.approval(a, n), n, False, 0, 0, False
            q.legs, q.asked, q.claimed, q.back = self.g(q.h, 0, 1), self.g(q.h, 4, 4), self.g(q.h, 16, 4), self.g(q.h, 28, 4)
            q.link, q.day0 = struct.unpack_from("<HH", self.t, 64 * q.h + 44)
            q.state, q.answer, q.flags, _, q.hold, q.posted, q.since = struct.unpack_from("<BBBBIII", self.t, 64 * q.h + 48)
            top[n] = top[q.link - 1] if q.legs & 128 else n
            groups.setdefault(top[n], []).append(q)
        holds = 0
        for g in groups.values():
            holds -= sum(q.hold for q in g)
            self.purchase(g, led, now, closes)
            holds += sum(q.hold for q in g)
            for q in g:
                self.s(q.h, 0, 1, q.legs)
                self.s(q.h, 4, 4, q.asked)
                self.s(q.h, 46, 2, q.day0)
                struct.pack_into("<BBBBIII", self.t, 64 * q.h + 48, q.state, q.answer, q.flags, 0, q.hold, q.posted, q.since)
        self.add(led, 8, 8, holds)

    def born(self, q):
        """The end of the day on which the approval was first confirmed."""
        return q.day0 * DAY or (q.since + DAY - 1) // DAY * DAY

    def ends(self, q):
        """(the end that an extension moves, the end that none moves)"""
        last = self.born(q) + self.p.estimate_life_days * DAY
        return (q.since + self.p.estimate_days * DAY, last) if q.legs & 64 else (q.since + self.p.hold_days * DAY,) * 2

    def purchase(self, g, led, now, closes):
        some_open_before = any(q.state == OPEN for q in g)
        expired_before = any(q.state == EXPIRED for q in g)
        for q in g:
            q.was, q.now = q.state, False
            if q.state == PENDING and q.legs & 1 and q.answer:
                q.state, q.since, q.new = OPEN if q.answer == 1 else DECLINED, now, True
                if q.state == DECLINED and q.legs & 64:
                    q.asked = 0
        # who bears the hold
        able = [q for q in g if q.state == OPEN and q.asked and not (closes and now >= self.ends(q)[1])]
        if able:
            b = able[0]
            for q in g:
                if q is not b and q.state == OPEN and q.legs & 128 and b.asked + q.asked <= TOP:
                    if b.legs & 64:
                        b.day0 = self.born(b) // DAY
                        b.since = max(b.since, q.since)
                    q.joined = q.asked > 0 or b.legs & 64 > 0
                    b.asked, q.asked, q.state, q.since = b.asked + q.asked, 0, SERVED, now
        for q in g:
            if q.state == OPEN and q.asked == 0:
                q.state, q.since = SERVED, now
        stand = [q for q in g if q.state == OPEN and q.legs & 128]
        f = g[0]
        if stand and f.legs & 65 == 1 and f.state not in (PENDING, OPEN):
            f.legs |= 64
            if f.state in (DECLINED, EXPIRED):
                f.asked = 0 if f.state == DECLINED else min(f.asked, f.posted + f.back)
        live = any(q.state == OPEN for q in g)
        for q in g:                                         # what is claimed is posted, whatever else holds
            if q.claimed > q.posted:
                self.post_amount(led, q.claimed - q.posted)
                q.posted, q.now = q.claimed, True
                if q.state != OPEN:
                    q.since = now
                    q.flags |= 1 if q.state in (PENDING, DECLINED) else 0 if live else 4
                    if q.state == PENDING:
                        q.state = CLEARED
        # the two rows
        void = lambda q: q.state == PENDING or q.state == CLEARED and q.flags & 1
        beyond = lambda q: 0 if void(q) else max(0, q.claimed + q.back - q.asked)
        spare = lambda q: max(0, q.asked - q.claimed - q.back)
        full = [q for q in stand if q.new][:1]
        if full and expired_before and not some_open_before:
            q, done = full[0], sum(m.claimed for m in g if m.state != OPEN)
            cut = min(spare(q), done)
            used = {m.n: x for m, _, x in overlaps([(m, m.claimed) for m in g if m.state != OPEN], [(q, cut)])}
            for m in g:                                     # the new amount pays for claims, not for what was taken back before
                if m.state != OPEN:
                    m.asked += min(used.get(m.n, 0) + m.back, beyond(m))
            q.asked, q.lost = q.asked - cut, cut
        for m, o, x in list(overlaps([(q, beyond(q)) for q in g], [(q, spare(q)) for q in g if q.state == OPEN])):
            m.asked, o.asked, o.lost = m.asked + x, o.asked - x, o.lost + x
        shut = any(q.legs & 8 or q.state == CLEARED and q.flags & 1 for q in g)
        for q in g:
            if q.state == OPEN:
                q.hold = 0 if shut or q.legs & 8 else spare(q)
                if not q.hold:
                    q.since = now
                    if spare(q) and not q.legs & 8 or not q.posted and q.lost:
                        q.state = SERVED
                    else:
                        q.state = CLEARED if q.posted else REVERSED
            else:
                q.hold = 0
            if q.state == SERVED and q.legs & 128 and q.new and not q.joined:
                q.flags |= 8
            if q.state not in (PENDING, OPEN, DECLINED) and not q.flags & 1 and q.posted > max(0, q.asked - q.back) \
                    and (q.now or q.state != EXPIRED or not q.legs & 64):
                q.flags |= 2
        left = [q for q in g if q.state == OPEN]
        for q in left if closes else ():
            if now >= min(self.ends(q)):
                if q.legs & 64 or len(left) > 1:
                    q.legs |= 64
                    q.asked = q.claimed + q.back
                q.state, q.hold, q.since = EXPIRED, 0, now
