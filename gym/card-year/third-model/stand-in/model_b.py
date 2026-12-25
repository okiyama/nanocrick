"""Card year rules, versions 1 to 4, written from rules-specs.md and stand-in-specs.md alone. Model B of two."""
import datetime, struct, zlib

DAY_NS = 86_400_000_000_000
M64 = (1 << 64) - 1
NEVER = 0xFFFFFFFF
EPOCH = datetime.date(1970, 1, 1)


class Refused(Exception):
    pass


def date(d):
    return EPOCH + datetime.timedelta(days=d)


def dom(d):
    return date(d).day


def crc(rec):
    b = bytearray(rec)
    b[40:44] = bytes(4)
    return zlib.crc32(bytes(b))


class Model:
    def __init__(self, A=2, START_DAY=21184, DAYS=31, N=4, I=4, R=4, RUN_TAG=1,
                 FIRST=3000, REPEAT=4100, TIMER=2000, MAX=20000, DSUM=50000, DCOUNT=5):
        ok = (R in (1, 2, 3, 4) and A >= 1 and 1 <= START_DAY <= 60000 and 1 <= DAYS <= 3660
              and 1 <= N <= 65535 and 1 <= I <= 65535 and RUN_TAG != 0)
        if ok and R >= 3:
            ok = 0 <= FIRST <= 65535 and 0 <= REPEAT <= 65535
        if ok and R == 4:
            ok = (0 <= TIMER <= 4_294_967_294 and 0 <= MAX <= 99_999_999
                  and 0 <= DSUM <= 99_999_999 and 0 <= DCOUNT <= 255)
        if not ok:
            raise Refused()
        C = len({(date(d).year, date(d).month) for d in range(START_DAY, START_DAY + DAYS)})
        count = 1 + A * (2 + C + N)
        if count > 2**32 - 1:
            raise Refused()
        self.A, self.N, self.I, self.R, self.C, self.count = A, N, I, R, C, count
        self.tag, self.FIRST, self.REPEAT = RUN_TAG, FIRST, REPEAT
        self.TIMER, self.MAX, self.DSUM, self.DCOUNT = TIMER, MAX, DSUM, DCOUNT
        self.START = START_DAY * DAY_NS
        self.END = (START_DAY + DAYS) * DAY_NS
        self.OPEN = self.START - DAY_NS
        self.t = bytearray(count * 64)
        self.egress, self.dlq = [], []
        self.last_cp = 0
        self.ended = False

    # slot ids
    def auth(self, a): return 1 + a
    def ledger(self, a): return 1 + self.A + a
    def stmt(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def appr(self, a, n): return 1 + 2 * self.A + self.A * self.C + a * self.N + n

    # little-endian fields, stores wrap at field width
    def g(self, s, off, w, signed=False):
        o = s * 64 + off
        return int.from_bytes(self.t[o:o + w], "little", signed=signed)

    def p(self, s, off, w, v):
        o = s * 64 + off
        self.t[o:o + w] = (v % (1 << (8 * w))).to_bytes(w, "little")

    def add(self, s, off, w, v):
        self.p(s, off, w, self.g(s, off, w) + v)

    def slot(self, s):
        return bytes(self.t[s * 64:(s + 1) * 64])

    # intake
    def _dl(self, rec, reason, host):
        b = bytearray(rec)
        b[45] = 0xFF if host else 0
        b[46:48] = struct.pack("<H", reason)
        self.dlq.append(bytes(b))
        return ("dlq", reason)

    def push(self, rec):
        if self.ended:
            return ("ignored", None)
        assert len(rec) == 128
        seq, ts, dom_id, cat, status, layout = struct.unpack_from("<QQIHBB", rec, 0)
        value, = struct.unpack_from("<q", rec, 24)
        second, c32, flags, opi, reason = struct.unpack_from("<QIBBH", rec, 32)
        if flags & 1 and c32 != crc(rec):
            return self._dl(rec, 4, True)
        if status == 0x02:
            return self._dl(rec, 3, True)
        if status == 0xEE:
            return self._dl(rec, 1, True)
        if status not in (0x01, 0xFC, 0xFE, 0xFF):
            return self._dl(rec, 2, True)
        if flags & 0xFE or opi or reason or any(rec[48:64]):
            return self._dl(rec, 5, True)
        if status != 0x01:
            if layout or dom_id or cat or value or second or any(rec[64:128]):
                return self._dl(rec, 10, True)
            if status == 0xFF:
                if seq <= self.last_cp:
                    return self._dl(rec, 9, True)
                self.last_cp = seq
                return ("checkpoint", None)
            if status == 0xFE:
                self.ended = True
                return ("eos", None)
            self.tick(ts)
            return ("tick", None)
        if layout != 0xA0:
            return self._dl(rec, 7 if 1 <= layout <= 5 else 6, True)
        if dom_id >= self.count:
            return self._dl(rec, 8, True)
        if not self.apply(rec, ts, dom_id, cat, flags, value, second):
            return self._dl(rec, 11, False)
        return ("ok", None)

    def apply(self, rec, ts, dom_id, cat, flags, value, second):
        R, A = self.R, self.A
        cats = {1: (1, 2, 3, 4), 2: (1, 2, 3, 4, 5), 3: (1, 2, 3, 4, 5), 4: (1, 2, 3, 4, 5, 6)}[R]
        if not flags & 1 or not self.OPEN <= ts < self.END or cat not in cats:
            return False
        if not 1 <= value <= 99_999_999 or second:
            return False
        is_auth = lambda s: 1 <= s <= A
        is_appr = lambda s: self.appr(0, 0) <= s < self.count
        if cat == 1:
            cd = rec[64]
            if not is_auth(dom_id) or not 1 <= cd <= 28 or any(rec[65:128]):
                return False
            s = dom_id
            if self.g(s, 0, 1) == 0:
                self.p(s, 0, 1, 1)
                self.p(s, 1, 1, cd)
                self.p(s, 24, 4, value)
                self.add(s, 8, 8, value)
            return True
        if cat == 5:
            acct, number = struct.unpack_from("<IH", rec, 64)
            if not (1 + A <= dom_id <= 2 * A) or acct + A != dom_id or number == 65535 or any(rec[70:128]):
                return False
            if number >= self.g(dom_id, 38, 2):
                self.add(dom_id, 32, 6, value)
                self.p(dom_id, 38, 2, number + 1)
            return True
        acct, ap, merchant, mcc, issuer, answer = struct.unpack_from("<IIIHHI", rec, 64)
        if R == 4 and cat in (2, 3):
            if any(rec[84:128]):
                return False
        elif any(rec[80:128]):
            return False
        if cat == 2:
            if not is_auth(dom_id) or dom_id != acct:
                return False
        elif not is_appr(dom_id) or dom_id != ap:
            return False
        if not is_auth(acct) or not is_appr(ap):
            return False
        a, n = divmod(ap - self.appr(0, 0), self.N)
        if a != acct - 1:
            return False
        if cat == 2:
            self.decide(rec, acct, a, n, value, issuer, answer)
        elif cat == 3:
            if not self.g(ap, 0, 1) & 1:
                self.p(ap, 0, 1, self.g(ap, 0, 1) | 1)
                self.p(ap, 2, 2, mcc)
                self.p(ap, 4, 4, value)
                self.p(ap, 8, 4, (ts - self.OPEN) // 1_000_000_000)
                self.p(ap, 12, 4, merchant)
        elif cat == 4:
            if not self.g(ap, 0, 1) & 2:
                self.p(ap, 0, 1, self.g(ap, 0, 1) | 2)
                self.p(ap, 16, 4, value)
                self.p(ap, 20, 4, (ts - self.OPEN) // 1_000_000_000)
        else:
            self.p(ap, 0, 1, self.g(ap, 0, 1) | 4)
        return True

    def decide(self, rec, s, a, n, x, issuer, answer):
        routed = issuer == 1 + a % self.I
        late = self.R == 4 and answer > self.TIMER
        base = self.g(s, 2, 2)
        i = n - base
        dead = n < base or (0 <= i <= 15 and (self.g(s, 16, 8) >> (4 * i)) & 15 != 0)
        code = None
        if not routed:
            code = 4
        elif late:
            approve = (n >= self.g(s, 36, 2) and x <= self.MAX
                       and self.g(s, 32, 4) + x <= self.DSUM
                       and self.g(s, 38, 1) + 1 <= self.DCOUNT)
            code = 5 if approve else 6
        elif self.g(s, 0, 1) == 0:
            code = 3
        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):
            code = 2
        else:
            code = 1
        if dead:  # STANDIN-051: not one byte of the AUTH slot, no egress
            return
        if self.R == 4:
            if code == 5:
                self.add(s, 32, 4, x)
                self.add(s, 38, 1, 1)
            self.p(s, 36, 2, max(self.g(s, 36, 2), n + 1))
        if i >= 16:
            self.p(s, 4, 2, max(self.g(s, 4, 2), n + 1))
            return
        self.p(s, 16, 8, self.g(s, 16, 8) | code << (4 * i))
        self.p(s, 4, 2, max(self.g(s, 4, 2), n + 1))
        if code == 1:
            self.add(s, 28, 4, x)
        if code in (1, 5):
            e = bytearray(rec)
            e[22] = 2
            e[40:44] = struct.pack("<I", crc(e))
            self.egress.append(bytes(e))

    # settlement
    def tick(self, S):
        self.p(0, 0, 8, self.tag)
        last = self.g(0, 8, 8)
        if not (self.START <= S <= self.END and S > last):
            self.add(0, 24, 4, 1)
            return
        prev = last or self.START
        first_day, end_day = prev // DAY_NS, S // DAY_NS
        self.p(0, 8, 8, S)
        self.add(0, 16, 4, 1)
        self.add(0, 20, 4, end_day - first_day)
        now = (S - self.OPEN) // 1_000_000_000
        for a in range(self.A):
            self.window_close(a)
            for n in range(self.N):
                self.settle(a, n, now)
            if self.R >= 2:
                led = self.ledger(a)
                w = self.g(led, 32, 6)
                self.add(led, 0, 8, -w)
                self.add(led, 48, 8, w)
                self.p(led, 32, 6, 0)
        for d in range(first_day, end_day):
            if self.R >= 2:
                for a in range(self.A):
                    self.due_test(a, d)
            for a in range(self.A):
                s, led = self.auth(a), self.ledger(a)
                if self.g(s, 0, 1) == 1 and self.g(s, 1, 1) == dom(d) and self.g(led, 24, 2) < self.C:
                    self.cycle_close(a, d, S // DAY_NS)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            self.p(s, 8, 8, self.g(s, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True))
            if self.R == 4 and end_day > first_day:
                self.p(s, 32, 4, 0)
                self.p(s, 38, 1, 0)

    def window_close(self, a):
        s = self.auth(a)
        base, nxt, log, held = self.g(s, 2, 2), self.g(s, 4, 2), self.g(s, 16, 8), self.g(s, 28, 4)
        for n in range(base, min(nxt, self.N)):
            i = n - base
            e = (log >> (4 * i)) & 15 if i <= 15 else 0
            self.p(self.appr(a, n), 49, 1, e or 15)
        total = 0
        for i in range(16):
            n = base + i
            if n < self.N and (log >> (4 * i)) & 15 == 1 and self.g(self.appr(a, n), 0, 1) & 1:
                total += self.g(self.appr(a, n), 4, 4)
        if total != held:
            self.add(0, 28, 4, 1)
        self.p(s, 16, 8, 0)
        self.p(s, 28, 4, 0)
        self.p(s, 2, 2, nxt)

    def settle(self, a, n, now):
        h, led = self.appr(a, n), self.ledger(a)
        legs, resp = self.g(h, 0, 1), self.g(h, 49, 1)
        applied = False
        if self.g(h, 48, 1) == 0 and legs & 1 and resp:
            if resp == 1 or (resp == 5 and legs & 4):
                self.p(h, 48, 1, 1)
                self.p(h, 52, 4, self.g(h, 4, 4))
                self.add(led, 8, 8, self.g(h, 4, 4))
                applied = True
            elif resp != 5:
                self.p(h, 48, 1, 3)
                applied = True
        if legs & 2 and self.g(h, 56, 4) == 0:
            state, hold = self.g(h, 48, 1), self.g(h, 52, 4)
            clear, req = self.g(h, 16, 4), self.g(h, 4, 4)
            self.p(h, 56, 4, clear)
            self.add(led, 0, 8, clear)
            self.add(led, 16, 8, clear)
            self.add(led, 26, 2, 1)
            if state == 1:
                self.add(led, 8, 8, -hold)
                self.p(h, 52, 4, 0)
                self.p(h, 48, 1, 2)
                if clear > req:
                    self.p(h, 50, 1, 2)
            else:
                if state == 0:
                    self.p(h, 48, 1, 2)
                self.p(h, 50, 1, 1)
            applied = True
        if applied:
            self.p(h, 60, 4, now)

    def due_test(self, a, d):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        if not 1 <= v <= self.C:
            return
        z = self.stmt(a, v - 1)
        md = self.g(z, 44, 4)
        if self.g(z, 32, 4) != d or not md > self.g(led, 48, 8, True):
            return
        self.p(led, 56, 1, 1)
        if self.R >= 3:
            recent = any(self.g(self.stmt(a, j), 42, 2) for j in range(max(0, v - 6), v))
            fee = min(self.REPEAT if recent else self.FIRST, md)
            self.p(led, 58, 2, fee)
            self.add(led, 0, 8, fee)

    def cycle_close(self, a, d, cut):
        led = self.ledger(a)
        c = self.g(led, 24, 2)
        z = self.stmt(a, c)
        cd = self.g(self.auth(a), 1, 1)
        due_dom = cd + 23 if cd <= 5 else cd - 5
        due = cut + 21
        while dom(due) != due_dom:
            due += 1
        bal = self.g(led, 0, 8, True)
        self.p(z, 0, 8, self.g(self.stmt(a, c - 1), 16, 8) if c else 0)
        self.p(z, 8, 8, self.g(led, 16, 8))
        self.p(z, 16, 8, bal)
        self.p(z, 24, 4, d)
        self.p(z, 28, 4, cut)
        self.p(z, 32, 4, due)
        self.p(z, 36, 2, self.g(led, 26, 2))
        self.p(z, 38, 2, c)
        self.p(z, 40, 1, 1)
        if self.R >= 2:
            fee = self.g(led, 58, 2) if self.R >= 3 else 0
            self.p(z, 41, 1, self.g(led, 56, 1))
            self.p(z, 42, 2, fee)
            self.p(z, 44, 4, 0 if bal <= 0 else min(bal, 99_999_999, max(2500, bal // 100 + fee)))
            self.p(z, 48, 8, self.g(led, 48, 8))
            self.p(led, 48, 8, 0)
            self.p(led, 56, 1, 0)
            self.p(led, 58, 2, 0)
        self.p(led, 16, 8, 0)
        self.p(led, 26, 2, 0)
        self.p(led, 24, 2, c + 1)


def run(records, **params):
    m = Model(**params)
    for r in records:
        m.push(r)
    return m


# record builders
def rec(ts, cat=0, dom_id=0, value=0, payload=b"", status=1, layout=0xA0, seq=1):
    b = bytearray(128)
    struct.pack_into("<QQIHBBqQIB", b, 0, seq, ts, dom_id, cat, status, layout, value, 0, 0, 1)
    b[64:64 + len(payload)] = payload
    b[40:44] = struct.pack("<I", crc(b))
    return bytes(b)


def tick(ts):
    return rec(ts, status=0xFC, layout=0)
