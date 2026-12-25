"""Model of the card year, rules versions 1 to 5, written from rules-specs.md and
approval-life-specs.md. Standard library only, integers only.

A record is 128 bytes (a tick is a record with status 0xFC).
    t = Card(Params(rules_version=5, hold_days=7, ...)); t.push(rec); t.slot(h); t.egress; t.dlq
    or  run(params, records) -> Card
"""
import datetime
import struct
import zlib
from dataclasses import dataclass

DAY_NS = 86_400_000_000_000
NS = 1_000_000_000
MAX = 99_999_999
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED = range(6)


@dataclass
class Params:
    a: int = 2
    start_day: int = 21_184
    days: int = 31
    n: int = 4
    issuers: int = 4
    rules_version: int = 5
    run_tag: int = 1
    late_fee_first: int = 3_000
    late_fee_repeat: int = 4_100
    hold_days: int = 7


class Refused(Exception):
    pass


def date(d):
    return datetime.date(1970, 1, 1) + datetime.timedelta(days=d)


def dom(d):
    return date(d).day


class Card:
    def __init__(self, p):
        R = p.rules_version
        if not (R in (1, 2, 3, 4, 5) and p.a >= 1 and 1 <= p.start_day <= 60_000
                and 1 <= p.days <= 3_660 and 1 <= p.n <= 65_535
                and 1 <= p.issuers <= 65_535 and p.run_tag != 0):
            raise Refused("parameters")
        if R >= 3 and not (0 <= p.late_fee_first <= 65_535 and 0 <= p.late_fee_repeat <= 65_535):
            raise Refused("late fee")
        if R >= 4 and not 1 <= p.hold_days <= 3_660:
            raise Refused("HOLD_DAYS")
        if R == 5 and p.n > 2_047:
            raise Refused("N")
        self.p, self.R = p, R
        self.C = len({(date(d).year, date(d).month) for d in range(p.start_day, p.start_day + p.days)})
        self.slots = 1 + p.a * (2 + self.C + p.n)
        if self.slots > 2**32 - 1:
            raise Refused("slots")
        self.t = bytearray(self.slots * 64)
        self.start_ns = p.start_day * DAY_NS
        self.end_ns = (p.start_day + p.days) * DAY_NS
        self.open_ns = self.start_ns - DAY_NS
        self.ap0 = 1 + 2 * p.a + p.a * self.C
        self.egress, self.dlq = [], []
        self.ckpt = 0
        self.ended = False

    # slot access
    def g(self, h, off, size, signed=False):
        i = h * 64 + off
        return int.from_bytes(self.t[i:i + size], "little", signed=signed)

    def s(self, h, off, size, v):
        i = h * 64 + off
        self.t[i:i + size] = (v % (1 << (8 * size))).to_bytes(size, "little")

    def add(self, h, off, size, v):
        self.s(h, off, size, self.g(h, off, size) + v)

    def slot(self, h):
        return bytes(self.t[h * 64:h * 64 + 64])

    def auth(self, a):
        return 1 + a

    def ledger(self, a):
        return 1 + self.p.a + a

    def stmt(self, a, c):
        return 1 + 2 * self.p.a + a * self.C + c

    def approval(self, a, n):
        return self.ap0 + a * self.p.n + n

    # ---- intake ----
    def push(self, rec):
        assert len(rec) == 128
        if self.ended:
            return
        seq, ts, dom_id, cat, status, layout, val, sec, crc, flags, opi, reason = struct.unpack_from(
            "<QQIHBBqQIBBH", rec)
        if flags & 1 and crc != crc_of(rec):
            return self.dead(rec, 4, 0xFF)
        if status == 0x02:
            return self.dead(rec, 3, 0xFF)
        if status == 0xEE:
            return self.dead(rec, 1, 0xFF)
        if status not in (0x01, 0xFC, 0xFE, 0xFF):
            return self.dead(rec, 2, 0xFF)
        if flags & 0xFE or opi or reason or any(rec[48:64]):
            return self.dead(rec, 5, 0xFF)
        if status != 0x01:
            if layout or dom_id or cat or val or sec or any(rec[64:]):
                return self.dead(rec, 10, 0xFF)
            if status == 0xFF:
                if seq <= self.ckpt:
                    return self.dead(rec, 9, 0xFF)
                self.ckpt = seq
            elif status == 0xFE:
                self.ended = True
            else:
                self.tick(ts)
            return
        if not (1 <= layout <= 5 or layout == 0xA0):
            return self.dead(rec, 6, 0xFF)
        if layout != 0xA0:
            return self.dead(rec, 7, 0xFF)
        if dom_id >= self.slots:
            return self.dead(rec, 8, 0xFF)
        if not self.app_ok(rec, ts, dom_id, cat, val, sec, flags):
            return self.dead(rec, 11, 0)
        if cat == 1:
            self.account_open(dom_id, val, rec[64])
        elif cat == 5:
            self.payment(dom_id, val, struct.unpack_from("<H", rec, 68)[0])
        else:
            _, h, merchant, mcc, issuer = struct.unpack_from("<IIIHH", rec, 64)
            a, n = divmod(h - self.ap0, self.p.n)
            if cat == 2:
                self.decide(rec, a, n, val, issuer)
            elif cat == 3:
                self.record(h, ts, val, merchant, mcc)
            elif cat == 4:
                self.clearing(h, ts, val, rec[80], rec[81])
            else:
                self.reversal(h, val)

    def dead(self, rec, reason, opi):
        out = bytearray(rec)
        out[45] = opi
        struct.pack_into("<H", out, 46, reason)
        self.dlq.append(bytes(out))

    def app_ok(self, rec, ts, dom_id, cat, val, sec, flags):
        p, R = self.p, self.R
        top = {1: 4, 2: 5, 3: 5, 4: 5, 5: 6}[R]
        if not flags & 1 or not self.open_ns <= ts < self.end_ns or not 1 <= cat <= top:
            return False
        if not 1 <= val <= MAX or sec != 0:
            return False
        is_auth = 1 <= dom_id <= p.a
        is_ap = self.ap0 <= dom_id < self.slots
        if cat == 1:
            return is_auth and 1 <= rec[64] <= 28 and not any(rec[65:])
        acct = struct.unpack_from("<I", rec, 64)[0]
        if cat == 5:
            num = struct.unpack_from("<H", rec, 68)[0]
            return (1 + p.a <= dom_id <= 2 * p.a and acct + p.a == dom_id
                    and num != 65_535 and not any(rec[70:]))
        h = struct.unpack_from("<I", rec, 68)[0]
        if not 1 <= acct <= p.a or not self.ap0 <= h < self.slots:
            return False
        if (h - self.ap0) // p.n != acct - 1:
            return False
        if cat == 2:
            if not is_auth or dom_id != acct:
                return False
        elif not is_ap or dom_id != h:
            return False
        if cat == 4 and R == 5:
            return rec[80] <= 31 and rec[81] <= 1 and not any(rec[82:])
        return not any(rec[80:])

    def account_open(self, h, val, cycle_day):
        if self.g(h, 0, 1) == 0:
            self.s(h, 0, 1, 1)
            self.s(h, 1, 1, cycle_day)
            self.s(h, 24, 4, val)
            self.add(h, 8, 8, val)

    def decide(self, rec, a, n, x, issuer):
        h = self.auth(a)
        base, nxt, log = self.g(h, 2, 2), self.g(h, 4, 2), self.g(h, 16, 8)
        if n < base:
            return
        i = n - base
        if i >= 16:
            self.s(h, 4, 2, max(nxt, n + 1))
            return
        if (log >> (4 * i)) & 15:
            return
        if issuer != 1 + a % self.p.issuers:
            code = 4
        elif self.g(h, 0, 1) == 0:
            code = 3
        elif x > self.g(h, 8, 8, True) - self.g(h, 28, 4):
            code = 2
        else:
            code = 1
        self.s(h, 16, 8, log | (code << (4 * i)))
        self.s(h, 4, 2, max(nxt, n + 1))
        if code == 1:
            self.add(h, 28, 4, x)
            out = bytearray(rec)
            out[22] = 2
            struct.pack_into("<I", out, 40, crc_of(out))
            self.egress.append(bytes(out))

    def record(self, h, ts, val, merchant, mcc):
        legs = self.g(h, 0, 1)
        if legs & 1:
            return
        self.s(h, 0, 1, legs | 1)
        self.s(h, 2, 2, mcc)
        self.s(h, 4, 4, val)
        self.s(h, 8, 4, (ts - self.open_ns) // NS)
        self.s(h, 12, 4, merchant)

    def clearing(self, h, ts, val, part, more):
        legs = self.g(h, 0, 1)
        if self.R < 5:
            if legs & 2:
                return
            self.s(h, 0, 1, legs | 2)
            self.s(h, 16, 4, val)
            self.s(h, 20, 4, (ts - self.open_ns) // NS)
            return
        parts = self.g(h, 24, 4)
        if parts >> part & 1:
            return
        self.s(h, 24, 4, parts | (1 << part))
        self.add(h, 16, 4, val)
        self.s(h, 20, 4, (ts - self.open_ns) // NS)
        new = legs | 2
        if more == 0:
            new |= 8 if legs & 4 else 4
        self.s(h, 0, 1, new)

    def reversal(self, h, val):
        self.s(h, 28, 4, max(self.g(h, 28, 4), val))
        self.s(h, 0, 1, self.g(h, 0, 1) | 16)

    def payment(self, h, val, num):
        if num >= self.g(h, 38, 2):
            self.add(h, 32, 6, val)
            self.s(h, 38, 2, num + 1)

    # ---- settlement ----
    def tick(self, S):
        self.s(0, 0, 8, self.p.run_tag)
        last = self.g(0, 8, 8)
        if not (self.start_ns <= S <= self.end_ns and S > last):
            self.add(0, 24, 4, 1)
            return
        prev = last or self.start_ns
        days = range(prev // DAY_NS, S // DAY_NS)
        now = (S - self.open_ns) // NS
        self.s(0, 8, 8, S)
        self.add(0, 16, 4, 1)
        for a in range(self.p.a):
            self.window_close(a)
            for n in range(self.p.n):
                self.settle(a, self.approval(a, n), now, len(days) > 0)
            if self.R >= 2:
                led = self.ledger(a)
                pay = self.g(led, 32, 6)
                self.add(led, 0, 8, -pay)
                self.add(led, 48, 8, pay)
                self.s(led, 32, 6, 0)
        for d in days:
            if self.R >= 2:
                for a in range(self.p.a):
                    self.due_test(a, d)
            for a in range(self.p.a):
                self.cycle_close(a, d, S // DAY_NS)
        self.add(0, 20, 4, len(days))
        for a in range(self.p.a):
            au, led = self.auth(a), self.ledger(a)
            self.s(au, 8, 8, self.g(au, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True))

    def window_close(self, a):
        h, N = self.auth(a), self.p.n
        base, nxt = self.g(h, 2, 2), self.g(h, 4, 2)
        log, holds = self.g(h, 16, 8), self.g(h, 28, 4)
        total = 0
        for i in range(16):
            n = base + i
            if n < N and (log >> (4 * i)) & 15 == 1:
                ap = self.approval(a, n)
                if self.g(ap, 0, 1) & 1:
                    total += self.g(ap, 4, 4)
        if total != holds:
            self.add(0, 28, 4, 1)
        for n in range(base, min(nxt, N)):
            code = (log >> (4 * (n - base))) & 15 if n - base <= 15 else 0
            self.s(self.approval(a, n), 49, 1, code or 15)
        self.s(h, 16, 8, 0)
        self.s(h, 28, 4, 0)
        self.s(h, 2, 2, nxt)

    def post_amount(self, led, d):
        self.add(led, 0, 8, d)
        self.add(led, 16, 8, d)
        self.add(led, 26, 2, 1)

    def settle(self, a, h, now, closes_day):
        R, led = self.R, self.ledger(a)
        confirmed = False
        # confirm
        if self.g(h, 48, 1) == PENDING and self.g(h, 0, 1) & 1:
            resp = self.g(h, 49, 1)
            if resp == 1:
                req = self.g(h, 4, 4)
                self.s(h, 48, 1, OPEN)
                self.s(h, 52, 4, req)
                self.add(led, 8, 8, req)
                confirmed = True
            elif resp >= 2:
                self.s(h, 48, 1, DECLINED)
                confirmed = True
            if confirmed:
                self.s(h, 60, 4, now)
        if R <= 4:
            self.post_v4(h, led, now)
        else:
            self.post_v5(h, led, now)
            self.release(h, led, now)
            self.over_clear(h)
        # expiry
        if (R >= 4 and closes_day and self.g(h, 48, 1) == OPEN
                and now - self.g(h, 60, 4) >= self.p.hold_days * 86_400):
            self.add(led, 8, 8, -self.g(h, 52, 4))
            self.s(h, 48, 1, EXPIRED)
            self.s(h, 52, 4, 0)
            self.s(h, 60, 4, now)

    def post_v4(self, h, led, now):
        legs, posted, state = self.g(h, 0, 1), self.g(h, 56, 4), self.g(h, 48, 1)
        if not (legs & 2 and posted == 0):
            return
        hold, req, clr = self.g(h, 52, 4), self.g(h, 4, 4), self.g(h, 16, 4)
        self.s(h, 56, 4, clr)
        self.post_amount(led, clr)
        if state == OPEN:
            self.add(led, 8, 8, -hold)
            self.s(h, 52, 4, 0)
            self.s(h, 48, 1, CLEARED)
            self.s(h, 50, 1, 2 if clr > req else 0)
        elif state == PENDING:
            self.s(h, 48, 1, CLEARED)
            self.s(h, 50, 1, 1)
        elif state == DECLINED:
            self.s(h, 50, 1, 1)
        elif state == EXPIRED:
            self.s(h, 50, 1, 6 if clr > req else 4)
        self.s(h, 60, 4, now)

    def post_v5(self, h, led, now):
        posted, state = self.g(h, 56, 4), self.g(h, 48, 1)
        d = self.g(h, 16, 4) - posted
        if d <= 0:
            return
        self.s(h, 56, 4, posted + d)
        self.post_amount(led, d)
        if state != OPEN:
            self.s(h, 60, 4, now)
        flags = self.g(h, 50, 1)
        if state == PENDING:
            self.s(h, 48, 1, CLEARED)
        if state in (PENDING, DECLINED):
            flags |= 1
        if state in (CLEARED, EXPIRED, REVERSED):
            flags |= 4
        self.s(h, 50, 1, flags)

    def stands(self, h):
        return max(0, self.g(h, 4, 4) - self.g(h, 28, 4))

    def release(self, h, led, now):
        if self.g(h, 48, 1) != OPEN:
            return
        posted = self.g(h, 56, 4)
        rest = 0 if self.g(h, 0, 1) & 4 else max(0, self.stands(h) - posted)
        self.add(led, 8, 8, -(self.g(h, 52, 4) - rest))
        self.s(h, 52, 4, rest)
        if rest == 0:
            self.s(h, 48, 1, CLEARED if posted else REVERSED)
            self.s(h, 60, 4, now)

    def over_clear(self, h):
        if (self.g(h, 48, 1) in (CLEARED, EXPIRED, REVERSED) and not self.g(h, 50, 1) & 1
                and self.g(h, 56, 4) > self.stands(h)):
            self.s(h, 50, 1, self.g(h, 50, 1) | 2)

    def due_test(self, a, d):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        if not 1 <= v <= self.C:
            return
        z = self.stmt(a, v - 1)
        due = self.g(z, 44, 4)
        if self.g(z, 32, 4) != d or not due > self.g(led, 48, 8, True):
            return
        self.s(led, 56, 1, 1)
        if self.R >= 3:
            recent = any(self.g(self.stmt(a, j), 42, 2) for j in range(max(0, v - 6), v))
            fee = min(self.p.late_fee_repeat if recent else self.p.late_fee_first, due)
            self.s(led, 58, 2, fee)
            self.add(led, 0, 8, fee)

    def cycle_close(self, a, d, cut):
        au, led = self.auth(a), self.ledger(a)
        c = self.g(led, 24, 2)
        if self.g(au, 0, 1) != 1 or self.g(au, 1, 1) != dom(d) or c >= self.C:
            return
        z = self.stmt(a, c)
        cd = self.g(au, 1, 1)
        e = cd + 23 if cd <= 5 else cd - 5
        due = cut + 21
        while dom(due) != e:
            due += 1
        bal = self.g(led, 0, 8, True)
        self.s(z, 0, 8, self.g(self.stmt(a, c - 1), 16, 8) if c else 0)
        self.s(z, 8, 8, self.g(led, 16, 8))
        self.s(z, 16, 8, bal)
        self.s(z, 24, 4, d)
        self.s(z, 28, 4, cut)
        self.s(z, 32, 4, due)
        self.s(z, 36, 2, self.g(led, 26, 2))
        self.s(z, 38, 2, c)
        self.s(z, 40, 1, 1)
        if self.R >= 2:
            fee = 0
            if self.R >= 3:
                fee = self.g(led, 58, 2)
                self.s(z, 42, 2, fee)
                self.s(led, 58, 2, 0)
            self.s(z, 41, 1, self.g(led, 56, 1))
            self.s(z, 48, 8, self.g(led, 48, 8))
            mindue = 0 if bal <= 0 else min(bal, MAX, max(2_500, bal // 100 + fee))
            self.s(z, 44, 4, mindue)
            self.s(led, 56, 1, 0)
            self.s(led, 48, 8, 0)
        self.s(led, 16, 8, 0)
        self.s(led, 26, 2, 0)
        self.s(led, 24, 2, c + 1)


def crc_of(rec):
    return zlib.crc32(bytes(rec[:40]) + b"\0\0\0\0" + bytes(rec[44:128]))


def run(params, records):
    card = Card(params)
    for r in records:
        card.push(r)
    return card


# ---- record builders ----
def envelope(seq, ts, dom_id, cat, status, val=0, payload=b"", layout=0xA0, flags=1, sec=0):
    r = bytearray(128)
    struct.pack_into("<QQIHBBqQ", r, 0, seq, ts, dom_id, cat, status, layout, val, sec)
    r[44] = flags
    r[64:64 + len(payload)] = payload
    struct.pack_into("<I", r, 40, crc_of(r))
    return bytes(r)
