"""Model B of the card year with every rules version that the design has (1 to 10, 12, 17, 20, 21) and a changed year, written straight
down without tables of rules.

It says the same rules another way than joined_a.py.  A request goes through two stations, the network and the issuer, and the first
that knows an answer returns it.  An approval is not taken through five rules but asked one question, "what does the slot say after
this step?".  Interest is not added day by day: between two events of an account its balance stands still, and the days since the last
event are added at once.  A purchase is two pots, what it had posted before the running cycle and in it, and a refund empties the first
before the second.  A record of version 21 is turned into the record of version 20 that says the same (NUMBER-027) and played as that.
The numbers of requirement lines in docs/intent/gym/card-year/rules/ stand where the wording decides.

Model(R=21, A=2, ...).push(record) and the rest as in joined_a.py; the fields are read by offset."""
import datetime
import os
import sys
from binascii import crc32
from collections import defaultdict
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path'))
import evidence_b

DAY = 86_400 * 10**9
MAX = 10**8 - 1
YEAR = 3_650_000
LOW43 = (1 << 43) - 1
DEFAULTS = dict(A=2, START_DAY=21_184, DAYS=31, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7,
                STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5,
                STANDIN_DAY2_SUM=75_000, STANDIN_DAY3_SUM=75_000, STANDIN_DAY4_SUM=75_000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8,
                STANDIN_DAY4_COUNT=8, F=4, ENTRY_MAX_SWIPED=50_000, ENTRY_MAX_KEYED=20_000, ENTRY_MAX_ON_FILE=100_000,
                ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100)


class Refused(Exception):
    pass


class Damaged(Exception):
    pass


def le(b, i, n):
    return int.from_bytes(b[i:i + n], 'little')


def with_bytes(r, *changes):
    """The record with (offset, width, value) written into it and its checksum made anew."""
    r = bytearray(r)
    for i, n, v in changes:
        r[i:i + n] = v.to_bytes(n, 'little')
    r[40:44] = bytes(4)
    r[40:44] = crc32(r).to_bytes(4, 'little')
    return bytes(r)


def calendar(day):
    return datetime.date.fromordinal(datetime.date(1970, 1, 1).toordinal() + day)


def number(cls, issuer, drawn):
    """9, the class, the issuer in five digits, eight digits, the check digit."""
    v, total, rest = (9 * 10**6 + cls * 10**5 + issuer) * 10**8 + drawn, 0, 0
    rest = v
    for k in range(15):                                     # from the right: the last of the fifteen is doubled, then every other one
        d = rest % 10 * (2 - k % 2)
        total += d // 10 + d % 10
        rest //= 10
    return v * 10 + (10 - total % 10) % 10


def class_of(v):
    return v // 10**14 - 90 if v else 0


class Model:
    def __init__(self, R=21, PRIOR_R=None, PRIOR_TAG=1, CHANGE_EPOCH=1, **given):
        if R not in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, 20, 21):
            raise Refused('no such version')
        assert not set(given) - set(DEFAULTS), given
        p = self.p = {**DEFAULTS, **given}
        within = lambda low, high, *names: all(low <= p[n] <= high for n in names)
        ok = within(1, 2**32, 'A') and within(1, 60_000, 'START_DAY') and within(1, 3_660, 'DAYS') and within(1, 65_535, 'I')
        ok &= within(1, 2_047 if R >= 7 else 65_535, 'N') and within(1, 2**64 - 1, 'RUN_TAG')
        ok &= R < 3 or within(0, 65_535, 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT')
        ok &= R < 4 or within(1, 3_660, 'HOLD_DAYS')
        ok &= R < 6 or within(0, 2**32 - 2, 'STANDIN_TIMER_MS') and within(0, MAX, 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM')
        ok &= not 6 <= R <= 16 or within(0, 255, 'STANDIN_DAY_COUNT')
        ok &= R < 9 or within(0, 65_535, 'F')
        self.limits = [(p['STANDIN_DAY%s_SUM' % d], p['STANDIN_DAY%s_COUNT' % d]) for d in ('', 2, 3, 4)]
        if R >= 17:
            low = 0, 0
            for pair in self.limits:                        # each day allows at least what the day before does
                ok &= low[0] <= pair[0] <= MAX and low[1] <= pair[1] <= 31
                low = pair
        ok &= R < 20 or within(0, MAX, *(n for n in p if n.startswith('ENTRY_MAX'))) and within(0, 255, 'ENTRY_POINTS')
        if not ok:
            raise Refused('a run parameter')
        if R >= 12 and (p['A'] - 1) // p['I'] >= 10**8:
            raise Refused('I')
        if PRIOR_R is not None:
            if R - PRIOR_R != 1 or PRIOR_R not in (4, 5) or p['RUN_TAG'] == PRIOR_TAG or not (0 < CHANGE_EPOCH < 2**64 and 0 < PRIOR_TAG < 2**64):
                raise Refused('no such change')
        self.last_R, self.last_tag, self.prior, self.change = R, p['RUN_TAG'], PRIOR_R and (PRIOR_R, PRIOR_TAG), CHANGE_EPOCH
        self.R, self.tag = self.prior or (R, p['RUN_TAG'])
        self.A, self.N, self.I = p['A'], p['N'], p['I']
        self.F = p['F'] if R >= 9 else 0
        self.start, self.stop = p['START_DAY'], p['START_DAY'] + p['DAYS']
        a, b = calendar(self.start), calendar(self.stop - 1)
        self.C = 12 * (b.year - a.year) + b.month - a.month + 1
        self.P0 = 1 + self.A * (2 + self.C)                 # the first APPROVAL slot
        self.Q0 = self.P0 + self.A * self.N                 # the first REFUND slot
        self.slot_count = self.Q0 + self.A * self.F
        if self.slot_count >= 2**32:
            raise Refused('slot_count')
        self.t = bytearray(64 * self.slot_count)
        self.egress, self.dlq, self.epoch, self.ended = [], [], 0, False
        self.owner, self.file, self.waiting, self.committed, self.read = {}, b'', b'', 0, 0

    disk = property(lambda self: self.file)

    # -- bytes of a slot
    def g(self, h, o, n, signed=False):
        return int.from_bytes(self.t[64 * h + o:64 * h + o + n], 'little', signed=signed)

    def s(self, h, o, n, v):
        self.t[64 * h + o:64 * h + o + n] = (v & (1 << 8 * n) - 1).to_bytes(n, 'little')

    def add(self, h, o, n, v):
        self.s(h, o, n, self.g(h, o, n) + v)

    def bits(self, h, o, b):
        self.t[64 * h + o] |= b

    def slot(self, h):
        return bytes(self.t[64 * h:64 * h + 64])

    def ledger_slot(self, a): return 1 + self.A + a
    def statement_slot(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def approval_slot(self, a, n): return self.P0 + a * self.N + n

    # -- a record as it comes
    def push(self, rec):
        rec = bytes(rec)
        if self.ended:
            return
        if self.R < 21:
            return self.take(rec, rec)
        if rec[22] == 0xFF:
            self.file, self.waiting = self.file + self.waiting, b''
        self.read += 1
        kind = le(rec, 20, 2) if rec[22] == 1 and not self.host(rec) else 0
        came, twin = rec, rec
        if kind in (2, 3) and rec[44]:
            came, twin = self.resolved(rec)
        elif kind == 1:
            v = le(rec, 32, 8)
            twin = with_bytes(rec, (32, 8, 0)) if self.drawn(v, le(rec, 16, 4), (0,)) and rec[44] else None
        elif kind == 12:
            v, h = le(rec, 32, 8), le(rec, 16, 4)
            good = 1 <= h <= self.A and self.drawn(v, h, (1, 2, 3)) and rec[44]
            twin = with_bytes(rec, (32, 8, self.made(class_of(v), h))) if good else None
        if twin is None:
            return self.dead(came, 11, 0)
        sent = len(self.egress)
        if self.take(twin, came) and kind in (1, 12):
            self.creation(rec, binds=kind == 1 or rec[64] == 1)
        if len(self.egress) > sent:
            self.egress[sent] = with_bytes(came, (22, 1, 2))

    def dead(self, rec, reason, op):
        self.dlq.append(rec[:45] + bytes((op, reason, 0)) + rec[48:])

    def take(self, r, came):
        """Judges r and applies it; a dead letter has the bytes of `came`. True when r is accepted."""
        reason = self.host(r)
        if reason:
            return self.dead(came, reason, 0xFF)
        status, stamp = r[22], le(r, 8, 8)
        if status == 0xFF:
            self.epoch, self.committed = le(r, 0, 8), len(self.file)
            if self.prior and self.epoch == self.change:
                self.R, self.tag = self.last_R, self.last_tag
        elif status == 0xFE:
            self.ended = True
        elif status == 0xFC:
            self.tick(stamp)
        elif not self.form(r):
            self.dead(came, 11, 0)
        else:
            self.apply(r, (stamp - (self.start - 1) * DAY) // 10**9)
            return True

    def host(self, r):
        if r[44] & 1 and le(r, 40, 4) != le(with_bytes(r), 40, 4):
            return 4
        status, layout = r[22], r[23]
        if status == 2:
            return 3
        if status == 0xEE:
            return 1
        if status not in (1, 0xFC, 0xFE, 0xFF):
            return 2
        if r[44] > 1 or le(r, 45, 19):
            return 5
        if status == 1:
            return 0 if layout == 0xA0 and le(r, 16, 4) < self.slot_count else 8 if layout == 0xA0 else 7 if 0 < layout < 6 else 6
        if le(r, 16, 6) or layout or le(r, 24, 16) or any(r[64:]):
            return 10
        return 9 if status == 0xFF and le(r, 0, 8) <= self.epoch else 0

    def form(self, r):
        """The application's checks, kind by kind."""
        R, h, kind, amount, second = self.R, le(r, 16, 4), le(r, 20, 2), le(r, 24, 8), le(r, 32, 8)
        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and 1 <= amount <= MAX):
            return False
        zero_from = lambda i: not any(r[i:])
        account_ok = 1 <= h <= self.A
        if kind == 12 and R >= 12:
            return account_ok and self.credential_form(r, h, amount, second)
        if kind in (2, 3):
            if second and not (R >= 12 and second in [self.made(c, le(r, 64, 4)) for c in (1, 2, 3)]):
                return False
        elif second:
            return False
        if kind == 1:
            return account_ok and 1 <= r[64] <= 28 and r[65] == 0 and le(r, 66, 2) <= (10_000 if R >= 8 else 0) and zero_from(68)
        if kind == 5:
            return R >= 2 and self.A < h <= 2 * self.A and le(r, 64, 4) == h - self.A and le(r, 68, 2) < 65_535 and zero_from(70)
        if kind == 6:
            return R >= 5 and account_ok and amount < 65_536 and zero_from(64)
        account, approval = le(r, 64, 4), le(r, 68, 4)
        if not 1 <= account <= self.A:
            return False
        own = 0 <= approval - self.approval_slot(account - 1, 0) < self.N
        if kind == 11:
            return R >= 9 and 0 <= h - self.Q0 - (account - 1) * self.F < self.F and (own or approval == 0) and zero_from(80)
        if not own or h != (account if kind in (2, 17) else approval):
            return False
        if kind in (2, 3):
            if R < 10:
                return zero_from(84 if R >= 6 else 80)
            return not le(r, 86, 2) and zero_from(96) and self.front(r) in ('proven', 'claimed')
        if kind == 4:
            return zero_from(80) if R < 7 else r[80] < 32 and r[81] < 2 and zero_from(82)
        if kind == 7:
            return R >= 6 and zero_from(80)
        if kind == 8:
            return R >= 7 and zero_from(80)
        return kind == 17 and R >= 17 and zero_from(84)

    def front(self, r):
        """How the card was shown: malformed, refused, claimed or proven."""
        mode, value = r[84], r[88:96]
        online, there = divmod(r[85], 2)
        if not 1 <= mode <= 6 or online > 2 or not there and any(value):
            return 'malformed'
        if there:                                           # a value is there where a chip or a completed checkout makes one
            if mode <= 2 and online == 0 or mode == 6 and online == 2:
                return 'proven' if value == evidence_b.value(r) else 'refused'
            return 'refused'
        if mode == 6:
            return 'claimed' if online < 2 else 'refused'
        return 'claimed' if mode >= 3 and online == 0 else 'refused'

    def credential_form(self, r, h, amount, second):
        cls = next((c for c in (1, 2, 3) if second == self.made(c, h)), 0)
        action, kind, month = r[64], r[65], r[66]
        merchant = le(r, 68, 4)
        if not cls or r[67] or any(r[72:]):
            return False
        if action == 2:
            return amount == MAX and kind == month == merchant == 0
        if action != 1 or month > 127 or merchant >> 20:
            return False
        if cls == 3:
            return kind in (4, 5) and not merchant or kind in (6, 7)
        return amount == MAX and (kind in (1, 3) and not merchant or kind == 2)

    # -- numbers
    def made(self, cls, h):
        """The number of version 12 of a class for the account of AUTH slot h."""
        d, i = divmod(h - 1, self.I)
        return number(cls, 1 + i, d)

    def drawn(self, v, h, classes):
        """Whether v is a number of version 21 of one of the classes and of the issuer of AUTH slot h."""
        return 9 * 10**15 <= v < 94 * 10**14 and class_of(v) in classes and v == number(class_of(v), 1 + (h - 1) % self.I, v // 10 % 10**8)

    def resolved(self, r):
        """(the resolved record, its twin or None): NUMBER-018 to -022, -027."""
        v, n = le(r, 32, 8), le(r, 68, 4)
        if le(r, 16, 4):
            return with_bytes(r, (16, 4, 0)), None
        if v not in self.owner or le(r, 64, 4) or n >= self.N:
            return r, None
        h = self.owner[v]
        slot = self.approval_slot(h - 1, n)
        came = with_bytes(r, (16, 4, h if r[20] == 2 else slot), (64, 4, h), (68, 4, slot))
        twin = with_bytes(came, (32, 8, self.made(class_of(v), h) if class_of(v) else 0))
        if r[85] % 2:                                       # right stays right, wrong stays wrong
            right = came[88:96] == evidence_b.value(came)
            twin = with_bytes(twin, (88, 8, le(evidence_b.value(twin), 0, 8) ^ (not right)))
        return came, twin

    def places(self):
        """What the file and what waits for it say is settled."""
        lines = self.file + self.waiting
        return {(le(lines, i + 8, 4), lines[i + 12]) for i in range(0, len(lines), 32)}

    def checksum(self, k, line):
        return crc32(self.last_tag.to_bytes(8, 'little') + k.to_bytes(8, 'little') + line)

    def creation(self, r, binds):
        v, h, done = le(r, 32, 8), le(r, 16, 4), self.places()
        if (h, class_of(v)) in done:
            return
        binds = binds and v not in self.owner
        line = r[32:40] + r[16:20] + bytes((class_of(v), binds, 0, 0)) + (self.read - 1).to_bytes(8, 'little')
        self.waiting += line + self.checksum(len(done), line).to_bytes(8, 'little')
        if binds:
            self.owner[v] = h

    # -- what a record writes
    def apply(self, r, second):
        R, h, kind, x = self.R, le(r, 16, 4), le(r, 20, 2), le(r, 24, 8)
        if kind == 1:
            if not self.g(h, 0, 1):
                self.s(h, 0, 2, 1 | r[64] << 8)
                self.s(h, 6, 2, le(r, 66, 2))
                self.add(h, 8, 8, x)
                self.s(h, 24, 4, x)
        elif kind == 2:
            self.decide(r, h, x)
        elif kind == 3:
            if not self.g(h, 0, 1) & 1:
                self.bits(h, 0, 1)
                self.s(h, 2, 2, le(r, 76, 2))
                self.s(h, 4, 12, x | second << 32 | le(r, 72, 4) << 64)
                if R >= 10:
                    shown = r[84] | r[85] >> 1 << 3 | (32 if self.front(r) == 'proven' else 64)
                    by_card = R >= 20 and class_of(le(r, 32, 8)) == 3 and not self.g(h, 56, 4)
                    self.s(h, 1, 1, shown | 128 * by_card)
        elif kind == 4:
            part = 1 << r[80] if R >= 7 else 1
            seen = self.g(h, 24, 4) if R >= 7 else self.g(h, 0, 1) >> 1 & 1
            if not seen & part:
                self.s(h, 16, 8, self.g(h, 16, 4) + x | second << 32)
                self.bits(h, 0, 2)
                if R >= 7:
                    self.s(h, 24, 4, seen | part)
                    if r[81] == 0:
                        self.bits(h, 0, 16 if self.g(h, 0, 1) & 8 else 8)
        elif kind == 5:
            self.payment(h, x, le(r, 68, 2))
        elif kind == 6:
            if not self.g(h, 40, 2):
                self.s(h, 40, 2, x)
        elif kind == 7:
            if R < 17 or self.g(h, 0, 1) & 1 == 0 or self.g(h, 4, 4) == x:
                self.bits(h, 0, 4)
        elif kind == 8:
            self.bits(h, 0, 32)
            if x > self.g(h, 28, 4):
                self.s(h, 28, 4, x)
        elif kind == 11:
            if not self.g(h, 0, 1):
                self.s(h, 0, 20, 1 | le(r, 68, 4) << 32 | x << 64 | second << 96 | le(r, 72, 4) << 128)
        elif kind == 12:
            self.credential(r, h, x)
        else:
            self.late(r, h, x)

    def payment(self, h, x, m):
        """Byte 32: the payments of the window in 43 bits and, from version 3 on, five bits for the numbers below the highest that are owed."""
        word, following = self.g(h, 32, 6), self.g(h, 38, 2)
        if m >= following:
            if self.R >= 3:
                skipped = m - following
                owed = word >> 43 << 1 if following else 0  # the highest until now came: a 0 in front of the older bits
                owed = (owed << skipped | (1 << skipped) - 1) & 31 if skipped < 5 else 31
                word = word & LOW43 | owed << 43
            self.s(h, 38, 2, m + 1)
        else:
            bit = 1 << 43 + following - 2 - m if following - 2 - m >= 0 else 0
            if self.R < 3 or not 0 <= following - 2 - m < 5 or not word & bit:
                return
            word -= bit
        self.s(h, 32, 6, word + x)

    def credential(self, r, h, x):
        """The three words are a kind, a state from bit 3, a last month from bit 5, a merchant from bit 12."""
        cls = class_of(le(r, 32, 8))
        o = {1: 48, 2: 52, 3: 60}[cls]
        if r[64] == 2:
            self.s(h, o, 4, self.g(h, o, 4) & ~(3 << 3) | 2 << 3)
        elif not self.g(h, o, 4) >> 3 & 3:
            self.s(h, o, 4, r[65] | 1 << 3 | r[66] << 5 | le(r, 68, 4) << 12)
            if cls == 3:
                self.s(h, 56, 4, x)

    # -- a request: the network, then the issuer
    def decide(self, r, h, x):
        R, n = self.R, (le(r, 68, 4) - self.P0) % self.N
        known = self.g(h, 36, 2)                            # the number after the highest that the network has seen
        claimed = R >= 20 and self.front(r) == 'claimed'
        if claimed and n > known + 15:
            return
        full = R >= 5 and self.counted_out(h, n)
        i = n - self.g(h, 2, 2)
        answered = i < 0 or i < 16 and self.g(h, 16, 8) >> 4 * i & 15
        if answered:
            if R == 6 and self.prior and self.prior[0] == 5 and self.g(0, 0, 8) != self.tag:
                if le(r, 78, 2) == 1 + (h - 1) % self.I and le(r, 80, 4) > self.p['STANDIN_TIMER_MS']:
                    self.instead(h, n, x, known)            # until the first TICK the network may see again what the account has answered
                self.s(h, 36, 2, max(known, n + 1))
            return
        code = self.network(r, h, n, x, known, claimed)
        if code in (0, 11):                                 # the issuer is asked; 11: a limit on claimed requests stands against it
            code = self.issuer(r, h, x, full, code)
        self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))
        if R >= 6:
            self.s(h, 36, 2, max(known, n + 1))
        if i > 15:
            return
        self.add(h, 16, 8, code << 4 * i)
        if code == 1:
            self.add(h, 28, 4, x)
            if class_of(le(r, 32, 8)) == 3:
                self.add(h, 56, 4, -x)
                if self.g(h, 60, 4) & 7 in (5, 7):
                    self.add(h, 60, 4, 1 << 3)              # single use: from active to ended
        if code in (1, 6):
            self.egress.append(with_bytes(r, (22, 1, 2)))

    def counted_out(self, h, n):
        """Counts request n; True where the account's limit of requests a cycle refuses it."""
        limit, count, following = self.g(h, 40, 2), self.g(h, 42, 2), self.g(h, 44, 2)
        if not limit or n < following:
            return limit > 0
        self.s(h, 44, 2, n + 1)
        if count < limit:
            self.s(h, 42, 2, count + 1)
        return count >= limit

    def network(self, r, h, n, x, known, claimed):
        """4, 9, 6 or 7 where the network answers, else 0 for the issuer, or 11 with it where the entry test fails."""
        R, cls = self.R, class_of(le(r, 32, 8))
        if le(r, 78, 2) != 1 + (h - 1) % self.I:
            return 4
        if cls in (1, 2):
            word = self.g(h, 44 + 4 * cls, 4)
            fits = word & 7 == {2: 1, 5: 2, 6: 3}.get(r[84], -1) and (word & 7 != 2 or word >> 12 == le(r, 72, 4))
            if word >> 3 & 3 != 1 or not fits:
                return 9
        if R >= 6 and le(r, 80, 4) > self.p['STANDIN_TIMER_MS']:
            return 7 if cls == 3 else self.instead(h, n, x, known)
        if R >= 17 and n >= known and 32 <= self.g(h, 38, 1) < 128:
            self.add(h, 38, 1, 128)                         # days 1, 2 and 3 become 5, 6 and 7
        if not claimed:
            return 0
        name = {3: 'SWIPED', 4: 'KEYED', 5: 'ON_FILE', 6: 'ONLINE'}[r[84]]
        most, points = self.p['ENTRY_MAX_' + name], self.p['ENTRY_POINTS']
        if most and x > most:
            return 11
        if points:
            used = self.g(h, 39, 1) + x // 10_000 + 1
            if n < known or used > points:
                return 11
            self.s(h, 39, 1, used)
        return 0

    def instead(self, h, n, x, known):
        """The network answers for an issuer that is late: 6 or 7."""
        word = self.g(h, 38, 1)
        block, count = divmod(word, 32) if self.R >= 17 else (0, word)
        total, (most, times) = self.g(h, 32, 4) + x, self.limits[(block - 1) % 4 if block else 0]
        if n < known or x > self.p['STANDIN_MAX_AMOUNT'] or total > most or count >= times:
            return 7
        self.s(h, 32, 4, total)
        self.s(h, 38, 1, word + 1 + 32 * (self.R >= 17 and block == 0))
        return 6

    def issuer(self, r, h, x, full, against):
        cls, word = class_of(le(r, 32, 8)), self.g(h, 60, 4)
        if cls == 3 and (word >> 3 & 3 != 1 or not 4 <= r[84] <= 6):
            return 9
        if not self.g(h, 0, 1):
            return 3
        if full:
            return 5
        if against:
            return against
        if cls == 3 and (x > self.g(h, 56, 4, True) or word & 6 == 6 and word >> 12 != le(r, 72, 4)):
            return 10
        return 1 if x + self.g(h, 28, 4) <= self.g(h, 8, 8, True) else 2

    def late(self, r, h, y):
        i = (le(r, 68, 4) - self.P0) % self.N - self.g(h, 2, 2)
        if not 0 <= i < 16 or self.g(h, 16, 8) >> 4 * i & 15 != 6 or le(r, 78, 2) != 1 + (h - 1) % self.I or not self.g(h, 0, 1):
            return
        limit = self.g(h, 40, 2)
        if limit and self.g(h, 42, 2) == limit or y + self.g(h, 28, 4) > self.g(h, 8, 8, True):
            return
        self.add(h, 16, 8, 6 << 4 * i)
        self.add(h, 28, 4, y)

    # -- the settlement step, account by account
    def tick(self, S):
        levelled = not (self.R == 6 and self.prior and self.prior[0] == 5 and self.g(0, 0, 8) != self.tag)
        self.s(0, 0, 8, self.tag)
        before = self.g(0, 8, 8)
        if before < S and self.start * DAY <= S <= self.stop * DAY:
            self.S, self.first, self.end = S, (before or self.start * DAY) // DAY, S // DAY
            self.now = (S - (self.start - 1) * DAY) // 10**9
            for a in range(self.A):
                self.account(a)
            self.s(0, 8, 8, S)
            self.add(0, 16, 4, 1)
            self.add(0, 20, 4, self.end - self.first)
        else:
            self.add(0, 24, 4, 1)
        if not levelled:
            for h in range(1, 1 + self.A):
                self.s(h, 36, 2, self.g(h, 4, 2))

    def account(self, a):
        R, h, led, days = self.R, 1 + a, self.ledger_slot(a), self.end - self.first
        base = self.g(h, 2, 2)
        self.answers(a, h, led)
        self.fresh = {}                                     # APPROVAL slot: what this step posts to it
        for q in range(self.approval_slot(a, 0), self.approval_slot(a + 1, 0)):
            if any(self.t[64 * q:64 * q + 64]):
                self.settle(h, led, q)
        word = self.g(led, 32, 6)
        paid = word & LOW43 if R >= 3 else word
        self.add(led, 32, 6, -paid)
        self.add(led, 48, 8, paid)
        self.add(led, 0, 8, -paid)
        for k in range(self.F):
            z = self.Q0 + a * self.F + k
            if self.g(z, 0, 1) and not self.g(z, 48, 1):
                self.credit(a, led, z)
        self.days(a, h, led)
        self.s(h, 8, 8, self.g(h, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True))
        if days and 6 <= R < 17:
            self.s(h, 32, 4, 0)
            self.s(h, 38, 1, 0)
        if days and R >= 17:
            self.block(a, h, led, days)
        if R >= 12:
            one, two = calendar(self.start), calendar(self.end)
            month = 12 * (two.year - one.year) + two.month - one.month
            for o in (48, 52, 60):
                w = self.g(h, o, 4)
                if w >> 3 & 3 == 1 and w >> 5 & 127 < month:
                    self.s(h, o, 4, w + 8)
        assert base <= self.g(h, 2, 2)

    def answers(self, a, h, led):
        """The end of the window: the log goes to the approvals."""
        R, base, following, log = self.R, self.g(h, 2, 2), self.g(h, 4, 2), self.g(h, 16, 8)
        if R >= 17 and self.g(h, 38, 1) >= 32 and not self.g(led, 28, 2):
            self.s(led, 28, 2, base + 1)
        held = 0
        for n in range(base, min(max(following, base + 16), self.N)):
            code = log >> 4 * (n - base) & 15 if n < base + 16 else 0
            q = self.approval_slot(a, n)
            if self.g(q, 0, 1) & 1 and (code == 1 or code == 12 and R >= 17):
                held += self.g(q, 4, 4)
            if n < following:
                self.s(q, 49, 1, code or 15)
            if R >= 20 and code == 1 and self.g(q, 1, 1) >= 128 and self.g(q, 48, 1):
                self.back(h, self.g(q, 4, 4))               # charged or ended before its answer was known: no hold will form
        if held != self.g(h, 28, 4):
            self.add(0, 28, 4, 1)
        self.s(h, 16, 8, 0)
        self.s(h, 28, 4, 0)
        self.s(h, 2, 2, following)

    def back(self, h, d):
        """The virtual card gets d back, or pays it."""
        if self.g(h, 60, 4) & 7:
            v = self.g(h, 56, 4, True) + d
            self.s(h, 56, 4, -2**31 if v < -2**31 else MAX if v > MAX else v)

    def settle(self, h, led, q):
        """What does the slot say after this step?"""
        R = self.R
        legs, state, answer, flags = self.g(q, 0, 1), self.g(q, 48, 1), self.g(q, 49, 1), self.g(q, 50, 1)
        asked, claimed, undone = self.g(q, 4, 4), self.g(q, 16, 4), self.g(q, 28, 4)
        hold, posted, since = self.g(q, 52, 4), self.g(q, 56, 4), self.g(q, 60, 4)
        last_part = legs & 8 if R >= 7 else legs & 2        # below version 7 the one clearing is the whole purchase
        fresh, use = claimed - posted, hold + posted
        if state == 0 and legs & 1 and answer:
            yes = answer == 1 or answer == 6 and R >= 6 and legs & 4 or answer == 12 and R >= 17
            if yes:
                state, use = 1, asked                       # a confirmation moves nothing on a virtual card
            elif answer != 6 or R < 6:
                state = 3
            since = self.now if state else since
        left = 0
        over = 0 < claimed > asked - undone                 # more is posted than the approval stands at
        if state == 1:
            left = 0 if last_part else asked - undone - claimed
            if left <= 0:
                state = 2 if claimed else 5
            elif R >= 4 and self.end > self.first and self.now - since >= 86_400 * self.p['HOLD_DAYS']:
                state = 4
            if state != 1:
                left, since, flags = 0, self.now, flags | 2 * over
        else:
            if fresh:
                flags |= 1 if state in (0, 3) else 4
                since, state = self.now, state or 2
            if state in (2, 4, 5) and over and not flags & 1:
                flags |= 2
        self.add(led, 8, 8, left - hold)
        if fresh:
            self.fresh[q] = fresh
            for o, n, d in (0, 8, fresh), (16, 8, fresh), (26, 2, 1):
                self.add(led, o, n, d)
            if R >= 9:
                c = self.g(led, 24, 2)
                self.s(q, 32, 4, fresh + self.g(q, 32, 4) * (self.g(q, 51, 1) == c))
                self.s(q, 51, 1, c)
        for o, n, v in (48, 1, state), (50, 1, flags), (52, 4, left), (56, 4, claimed), (60, 4, since):
            self.s(q, o, n, v)
        if R >= 20 and self.g(q, 1, 1) >= 128:
            self.back(h, use - left - claimed)

    # -- refunds
    def given_back(self, a):
        """[(cycle, approval, amount, new part)] of the credited refunds of an account."""
        slots = range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F)
        return [(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4), self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1)]

    def credit(self, a, led, z):
        c, q, x = self.g(led, 24, 2), self.g(z, 4, 4), self.g(z, 8, 4)
        mark = new = 0
        if q:
            posted = self.g(q, 56, 4)
            young = self.g(q, 32, 4) if self.g(q, 51, 1) == c else 0
            old = posted - young                            # the two pots of the purchase
            before = [(k, amount, part) for k, name, amount, part in self.given_back(a) if name == q]
            for k, amount, part in before:
                old -= amount if k != c else amount - part
                young -= part if k == c else 0
            new = max(0, min(young, x - max(0, old)))
            if posted == 0:
                mark = 2
            elif sum(amount for _, amount, _ in before) + x > posted:
                mark = 1
        if 1 <= c <= self.C and self.g(self.statement_slot(a, c - 1), 32, 4) < self.first:
            mark |= 4
        self.add(led, 0, 8, -x)
        self.s(z, 48, 3, 1 | mark << 8 | c << 16)
        self.s(z, 52, 8, (self.S - 1) // DAY | new << 32)

    # -- the closed days of one account: from event to event
    def days(self, a, h, led):
        self.since = {a: self.first}
        given, c = self.given_back(a), self.g(led, 24, 2)
        took = defaultdict(int)                             # what the refunds of the cycle took from each purchase of the cycle
        for k, q, _, new in given:
            took[q] += new if k == c else 0
        self.unsettled = 0                                  # money of this step that is owed only from its end on
        for q, x in self.fresh.items():
            self.unsettled += min(x, self.g(q, 32, 4) - took[q]) if self.R >= 9 else x
        for d in range(self.first, self.end):
            c = self.g(led, 24, 2)
            if self.R >= 2 and 1 <= c <= self.C and self.g(self.statement_slot(a, c - 1), 32, 4) == d:
                self.due(a, led, c - 1, d)
            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8:
                self.cycle_close(a, d, self.end)
        self.run_to(a, self.end - 1)

    def run_to(self, a, d):
        """Adds to the interest sum the days since the account's last event, up to and including d."""
        n, h, led = d + 1 - self.since[a], 1 + a, self.ledger_slot(a)
        self.since[a] = d + 1
        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
        if self.g(led, 57, 1):
            owed = self.g(led, 0, 8, True)
        else:
            owed = self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == self.g(led, 24, 2))
        whole = self.S == (d + 1) * DAY                     # the day that ends with the step owes the money of the step too
        self.add(led, 40, 8, max(0, owed - self.unsettled) * (n - whole) + max(0, owed) * whole)

    def due(self, a, led, c, d):
        """The two tests of a due day: the least that is asked, and the whole balance."""
        self.run_to(a, d)
        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True)
        least, balance = self.g(z, 44, 4), self.g(z, 16, 8, True)
        if self.R >= 9:                                     # refunds of older purchases take from the statement
            balance = max(0, balance - sum(x - new for k, _, x, new in self.given_back(a) if k == c + 1))
            least = min(least, balance)
        if least > paid:
            self.s(led, 56, 1, 1)
            if self.R >= 3:
                again = any(self.g(self.statement_slot(a, j), 42, 2) for j in range(c, max(-1, c - 6), -1))
                fee = min(least, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'])
                self.s(led, 58, 2, fee)
                self.add(led, 0, 8, fee)
        if self.R >= 8 and balance > paid:
            if not self.g(led, 57, 1) & 1:
                self.add(led, 40, 8, (balance - paid) * (d + 1 - self.g(z, 28, 4)))
            self.bits(led, 57, 2)

    def cycle_close(self, a, d, cut):
        self.run_to(a, d)
        h, led = 1 + a, self.ledger_slot(a)
        c, day = self.g(led, 24, 2), self.g(h, 1, 1)
        z, marks, i = self.statement_slot(a, c), self.g(led, 57, 1), 0
        if marks:
            q = self.g(led, 40, 8)
            whole, rest = divmod(q, YEAR)                   # no product above 64 bits
            i = whole * self.g(h, 6, 2) + rest * self.g(h, 6, 2) // YEAR
            self.s(z, 56, 8, q)
        balance = self.g(led, 0, 8, True) + i
        self.s(led, 0, 8, balance)
        due = calendar(cut + 21)                            # the first day of the month from there on that the account pays on
        want = day - 5 if day > 5 else day + 23
        due_day = cut + 21 + want - due.day
        if want < due.day:
            due_day += (due.replace(day=28) + datetime.timedelta(4)).replace(day=1).toordinal() - due.replace(day=1).toordinal()
        fee, count = self.g(led, 58, 2), self.g(led, 26, 2)
        fields = [(0, 8, self.g(self.statement_slot(a, c - 1), 16, 8) if c else 0), (8, 8, self.g(led, 16, 8)), (16, 8, balance), (24, 4, d),
                  (28, 4, cut), (32, 4, due_day), (36, 2, count), (38, 2, c), (40, 1, 1), (41, 1, self.g(led, 56, 1) | marks & 2),
                  (42, 2, fee), (48, 8, self.g(led, 48, 8))]
        for o, n, v in fields:
            self.s(z, o, n, v)
        if self.R >= 2 and balance > 0:
            self.s(z, 44, 4, min(MAX, balance, max(2_500, balance // 100 + fee + i)))
        for o, n in (16, 8), (26, 2), (40, 8), (48, 8), (56, 1), (58, 2):
            self.s(led, o, n, 0)
        self.s(led, 57, 1, marks // 2)
        self.s(led, 24, 2, c + 1)
        for first, o, n in (5, 42, 2), (20, 39, 1):         # a version touches no counter that it does not know
            if self.R >= first:
                self.s(h, o, n, 0)

    def block(self, a, h, led, days):
        """The days of a block of the network's approvals, and the count when it ends."""
        day, count = divmod(self.g(h, 38, 1), 32)
        if day == 0:
            return
        if day + days <= 4:
            return self.add(h, 38, 1, 32 * days)
        total = self.g(h, 32, 4)
        for n in range(self.g(led, 28, 2) - 1, self.g(h, 2, 2)):
            q = self.approval_slot(a, n)
            answer = self.g(q, 49, 1)
            if answer == 12 or answer == 6 and self.g(q, 0, 1) & 4:
                count, total = count - 1, total - self.g(q, 4, 4)
            elif answer == 6:
                self.bits(q, 50, 32)
        if count or total:
            self.add(0, 32, 4, 1)
        self.s(h, 32, 4, 0)
        self.s(h, 38, 1, 0)
        self.s(led, 28, 2, 0)

    # -- a restart
    def load(self, table, epoch, disk=b'', committed=0, index=0):
        self.t[:], self.epoch = table, epoch
        if self.prior and epoch >= self.change:
            self.R, self.tag = self.last_R, self.last_tag
        if self.R >= 21:
            self.read, self.committed = index, committed
            if disk is None or not 0 <= committed <= min(len(disk), 128 * self.A) or committed & 31:
                raise Damaged('length')
            self.file = bytes(disk[:committed])
            for k in range(committed // 32):
                line = self.file[32 * k:32 * k + 32]
                if le(line, 24, 8) != self.checksum(k, line[:24]):
                    raise Damaged(k)
                if line[13]:
                    self.owner[le(line, 0, 8)] = le(line, 8, 4)
        return self

    # -- a statement shown as text
    def texts(self, a):
        """For each cut statement: rate, sum of the daily balances, interest, interest of the year to date, date or words."""
        rate, years, out = self.g(1 + a, 6, 2), defaultdict(int), []
        for c in range(min(self.C, self.g(self.ledger_slot(a), 24, 2))):
            z = self.statement_slot(a, c)
            q, year = self.g(z, 56, 8), calendar(self.g(z, 24, 4)).year
            i = q * rate // YEAR
            years[year] += i
            said = None
            if rate and self.g(z, 16, 8, True) > 0:
                said = 'none' if self.g(z, 41, 1) & 2 else calendar(self.g(z, 32, 4)).isoformat()
            out.append((f'{rate / 100:.2f}%', q, i, years[year], said))
        return out
