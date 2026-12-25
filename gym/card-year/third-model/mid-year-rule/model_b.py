"""Card-year rules versions 1 to 4, written from rules-specs.md and mid-year-rule-specs.md alone.
Standard library, integers only. Input: a list of 128-byte records (ticks included)."""
import datetime, zlib

DAY_NS = 86_400_000_000_000
TICK, EOS, CHECKPOINT = 0xFC, 0xFE, 0xFF


class Refused(Exception):
    pass


def u(b, off, n):
    return int.from_bytes(b[off:off + n], 'little')


def date_of(d):
    return datetime.date(1970, 1, 1) + datetime.timedelta(days=d)


def dom(d):
    return date_of(d).day


def crc_of(rec):
    return zlib.crc32(rec[:40] + b'\0\0\0\0' + rec[44:])


def record(seq=0, ts=0, domain=0, cat=0, status=1, layout=0xA0, pv=0, sv=0, flags=1, payload=b''):
    r = bytearray(128)
    for off, n, v in ((0, 8, seq), (8, 8, ts), (16, 4, domain), (20, 2, cat), (22, 1, status),
                      (23, 1, layout), (24, 8, pv), (32, 8, sv), (44, 1, flags)):
        r[off:off + n] = (v % (1 << 8 * n)).to_bytes(n, 'little')
    r[64:64 + len(payload)] = payload
    if flags & 1:
        r[40:44] = crc_of(bytes(r)).to_bytes(4, 'little')
    return bytes(r)


class Card:
    def __init__(self, A, START_DAY, DAYS, N, I, R, RUN_TAG=1, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100):
        if not (A >= 1 and 1 <= START_DAY <= 60000 and 1 <= DAYS <= 3660 and 1 <= N <= 65535
                and 1 <= I <= 65535 and R in (1, 2, 3, 4) and RUN_TAG):
            raise Refused('parameters')
        if R >= 3 and not (0 <= LATE_FEE_FIRST <= 65535 and 0 <= LATE_FEE_REPEAT <= 65535):
            raise Refused('late fee')
        self.A, self.START_DAY, self.DAYS, self.N, self.I, self.R = A, START_DAY, DAYS, N, I, R
        self.RUN_TAG, self.FIRST, self.REPEAT = RUN_TAG, LATE_FEE_FIRST, LATE_FEE_REPEAT
        self.C = len({(x.year, x.month) for x in map(date_of, range(START_DAY, START_DAY + DAYS))})
        self.slot_count = 1 + A * (2 + self.C + N)
        if self.slot_count > 2**32 - 1:
            raise Refused('slot count')
        self.START_NS = START_DAY * DAY_NS
        self.END_NS = (START_DAY + DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.table = bytearray(64 * self.slot_count)
        self.egress, self.dlq, self.barriers = [], [], {}
        self.last_epoch, self.ended = 0, False

    # slots
    def auth(self, a): return 1 + a
    def ledger(self, a): return 1 + self.A + a
    def stmt(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def appr(self, a, n): return 1 + 2 * self.A + self.A * self.C + a * self.N + n

    def g(self, s, off, n, signed=False):
        p = 64 * s + off
        return int.from_bytes(self.table[p:p + n], 'little', signed=signed)

    def p(self, s, off, n, v):
        p = 64 * s + off
        self.table[p:p + n] = (v % (1 << 8 * n)).to_bytes(n, 'little')

    def add(self, s, off, n, v):
        self.p(s, off, n, self.g(s, off, n) + v)

    def slot(self, s):
        return bytes(self.table[64 * s:64 * s + 64])

    # records
    def dead(self, r, reason, op):
        d = bytearray(r)
        d[45] = op
        d[46:48] = reason.to_bytes(2, 'little')
        self.dlq.append(bytes(d))
        return ('dlq', reason, op)

    def host_check(self, r):
        if r[44] & 1 and u(r, 40, 4) != crc_of(r):
            return 4
        st = r[22]
        if st == 0x02: return 3
        if st == 0xEE: return 1
        if st not in (0x01, TICK, EOS, CHECKPOINT): return 2
        if r[44] & 0xFE or r[45] or u(r, 46, 2) or any(r[48:64]):
            return 5
        if st != 0x01:
            if r[23] or u(r, 16, 4) or u(r, 20, 2) or u(r, 24, 8) or u(r, 32, 8) or any(r[64:]):
                return 10
            if st == CHECKPOINT and u(r, 0, 8) <= self.last_epoch:
                return 9
            return None
        lay = r[23]
        if lay != 0xA0:
            return 7 if 1 <= lay <= 5 else 6
        if u(r, 16, 4) >= self.slot_count:
            return 8
        return None

    def push(self, r):
        assert len(r) == 128
        if self.ended:
            return ('after-end',)
        reason = self.host_check(r)
        if reason is not None:
            return self.dead(r, reason, 0xFF)
        st = r[22]
        if st == TICK:
            return self.tick(u(r, 8, 8))
        if st == EOS:
            self.ended = True
            return ('eos',)
        if st == CHECKPOINT:
            self.last_epoch = u(r, 0, 8)
            self.barriers[self.last_epoch] = bytes(self.table)
            return ('barrier', self.last_epoch)
        if not self.app_ok(r):
            return self.dead(r, 11, 0)
        cat = u(r, 20, 2)
        return getattr(self, 'k%d' % cat)(r)

    def app_ok(self, r):
        ts, dmn, cat = u(r, 8, 8), u(r, 16, 4), u(r, 20, 2)
        pv = int.from_bytes(r[24:32], 'little', signed=True)
        if not r[44] & 1: return False
        if not (self.OPEN_NS <= ts < self.END_NS): return False
        kinds = {1: (1, 2, 3, 4), 2: (1, 2, 3, 4, 5), 3: (1, 2, 3, 4, 5), 4: (1, 2, 3, 4, 5, 6)}[self.R]
        if cat not in kinds: return False
        if u(r, 32, 8): return False
        A = self.A
        is_auth = 1 <= dmn <= A
        is_appr = self.appr(0, 0) <= dmn <= self.slot_count - 1
        if cat == 6:
            return is_auth and 1 <= pv <= 65535 and not any(r[64:])
        if not 1 <= pv <= 99_999_999: return False
        if cat == 1:
            return is_auth and 1 <= r[64] <= 28 and not any(r[65:])
        if cat in (2, 3, 4):
            acct, ap = u(r, 64, 4), u(r, 68, 4)
            if not 1 <= acct <= A: return False
            if not self.appr(0, 0) <= ap <= self.slot_count - 1: return False
            if (ap - self.appr(0, 0)) // self.N != acct - 1: return False
            if cat == 2 and not (is_auth and dmn == acct): return False
            if cat != 2 and not (is_appr and dmn == ap): return False
            return not any(r[80:])
        # PAYMENT
        if not A + 1 <= dmn <= 2 * A: return False
        if u(r, 64, 4) + A != dmn: return False
        return u(r, 68, 2) != 65535 and not any(r[70:])

    def k1(self, r):
        s = u(r, 16, 4)
        if self.g(s, 0, 1) == 0:
            self.p(s, 0, 1, 1)
            self.p(s, 1, 1, r[64])
            self.p(s, 24, 4, u(r, 24, 8))
            self.add(s, 8, 8, u(r, 24, 8))
        return ('ok',)

    def limit_test(self, s, n):
        """True when the request is within the limit. AUTH-060 to AUTH-063."""
        limit = self.g(s, 40, 2)
        if limit == 0: return True
        if n < self.g(s, 44, 2): return False
        count = self.g(s, 42, 2)
        self.p(s, 44, 2, n + 1)
        if count < limit:
            self.p(s, 42, 2, count + 1)
            return True
        return False

    def k2(self, r):
        s = u(r, 16, 4)
        a = s - 1
        n = (u(r, 68, 4) - self.appr(0, 0)) % self.N
        x = u(r, 24, 8)
        within = self.limit_test(s, n) if self.R >= 4 else True
        wb = self.g(s, 2, 2)
        if n < wb:
            return ('below', within)
        i = n - wb
        if i >= 16:
            self.p(s, 4, 2, max(self.g(s, 4, 2), n + 1))
            return ('beyond', within)
        log = self.g(s, 16, 8)
        if (log >> 4 * i) & 15:
            return ('taken', within)
        status = self.g(s, 0, 1)
        if u(r, 78, 2) != 1 + a % self.I:
            code = 4
        elif status == 0:
            code = 3
        elif not within:
            code = 5
        elif x > self.g(s, 8, 8, True) - self.g(s, 28, 4):
            code = 2
        else:
            code = 1
        self.p(s, 16, 8, log | code << 4 * i)
        self.p(s, 4, 2, max(self.g(s, 4, 2), n + 1))
        if code == 1:
            self.add(s, 28, 4, x)
            e = bytearray(r)
            e[22] = 0x02
            e[40:44] = crc_of(bytes(e)).to_bytes(4, 'little')
            self.egress.append(bytes(e))
        return ('code', code)

    def k3(self, r):
        s = u(r, 16, 4)
        legs = self.g(s, 0, 1)
        if not legs & 1:
            self.p(s, 0, 1, legs | 1)
            self.p(s, 2, 2, u(r, 76, 2))
            self.p(s, 4, 4, u(r, 24, 8))
            self.p(s, 8, 4, (u(r, 8, 8) - self.OPEN_NS) // 10**9)
            self.p(s, 12, 4, u(r, 72, 4))
        return ('ok',)

    def k4(self, r):
        s = u(r, 16, 4)
        legs = self.g(s, 0, 1)
        if not legs & 2:
            self.p(s, 0, 1, legs | 2)
            self.p(s, 16, 4, u(r, 24, 8))
            self.p(s, 20, 4, (u(r, 8, 8) - self.OPEN_NS) // 10**9)
        return ('ok',)

    def k5(self, r):
        s = u(r, 16, 4)
        m = u(r, 68, 2)
        if m >= self.g(s, 38, 2):
            self.add(s, 32, 6, u(r, 24, 8))
            self.p(s, 38, 2, m + 1)
        return ('ok',)

    def k6(self, r):
        s = u(r, 16, 4)
        if self.g(s, 40, 2) == 0:
            self.p(s, 40, 2, u(r, 24, 8))
        return ('ok',)

    # settlement
    def tick(self, S):
        self.p(0, 0, 8, self.RUN_TAG)
        last = self.g(0, 8, 8)
        if not (self.START_NS <= S <= self.END_NS and S > last):
            self.add(0, 24, 4, 1)
            return ('ignored',)
        self.p(0, 8, 8, S)
        self.add(0, 16, 4, 1)
        for a in range(self.A):
            self.window_close(a)
            for n in range(self.N):
                self.settle_approval(a, n, S)
        if self.R >= 2:
            for a in range(self.A):
                L = self.ledger(a)
                w = self.g(L, 32, 6)
                self.add(L, 0, 8, -w)
                self.add(L, 48, 8, w)
                self.p(L, 32, 6, 0)
        first, end = (last or self.START_NS) // DAY_NS, S // DAY_NS
        self.add(0, 20, 4, end - first)
        for d in range(first, end):
            if self.R >= 2:
                for a in range(self.A):
                    self.due_test(a, d)
            for a in range(self.A):
                self.cycle_close(a, d, end)
        for a in range(self.A):
            s, L = self.auth(a), self.ledger(a)
            self.p(s, 8, 8, self.g(s, 24, 4) - self.g(L, 0, 8, True) - self.g(L, 8, 8, True))
        return ('effective',)

    def window_close(self, a):
        s = self.auth(a)
        wb, wn, log = self.g(s, 2, 2), self.g(s, 4, 2), self.g(s, 16, 8)
        total = 0
        for i in range(16):
            n = wb + i
            if n < self.N and (log >> 4 * i) & 15 == 1 and self.g(self.appr(a, n), 0, 1) & 1:
                total += self.g(self.appr(a, n), 4, 4)
        if total != self.g(s, 28, 4):
            self.add(0, 28, 4, 1)
        for n in range(wb, min(wn, self.N)):
            e = (log >> 4 * (n - wb)) & 15 if n - wb <= 15 else 0
            self.p(self.appr(a, n), 49, 1, e or 15)
        self.p(s, 16, 8, 0)
        self.p(s, 28, 4, 0)
        self.p(s, 2, 2, wn)

    def settle_approval(self, a, n, S):
        h, L = self.appr(a, n), self.ledger(a)
        legs = self.g(h, 0, 1)
        if not legs:
            return
        touched = False
        req = self.g(h, 4, 4)
        if self.g(h, 48, 1) == 0 and legs & 1 and self.g(h, 49, 1):
            if self.g(h, 49, 1) == 1:
                self.p(h, 48, 1, 1)
                self.p(h, 52, 4, req)
                self.add(L, 8, 8, req)
            else:
                self.p(h, 48, 1, 3)
            touched = True
        if legs & 2 and self.g(h, 56, 4) == 0:
            state, hold, clr = self.g(h, 48, 1), self.g(h, 52, 4), self.g(h, 16, 4)
            self.p(h, 56, 4, clr)
            self.add(L, 0, 8, clr)
            self.add(L, 16, 8, clr)
            self.add(L, 26, 2, 1)
            if state == 1:
                self.add(L, 8, 8, -hold)
                self.p(h, 52, 4, 0)
                self.p(h, 48, 1, 2)
                if clr > req:
                    self.p(h, 50, 1, 2)
            elif state == 0:
                self.p(h, 48, 1, 2)
                self.p(h, 50, 1, 1)
            elif state == 3:
                self.p(h, 50, 1, 1)
            touched = True
        if touched:
            self.p(h, 60, 4, (S - self.OPEN_NS) // 10**9)

    def due_test(self, a, d):
        L = self.ledger(a)
        v = self.g(L, 24, 2)
        if not 1 <= v <= self.C:
            return
        z = self.stmt(a, v - 1)
        md = self.g(z, 44, 4)
        if self.g(z, 32, 4) != d or not md > self.g(L, 48, 8, True):
            return
        self.p(L, 56, 1, 1)
        if self.R >= 3:
            prior = any(self.g(self.stmt(a, j), 42, 2) for j in range(max(0, v - 6), v))
            fee = min(self.REPEAT if prior else self.FIRST, md)
            self.p(L, 58, 2, fee)
            self.add(L, 0, 8, fee)

    def cycle_close(self, a, d, cut):
        s, L = self.auth(a), self.ledger(a)
        c = self.g(L, 24, 2)
        if not (self.g(s, 0, 1) == 1 and self.g(s, 1, 1) == dom(d) and c < self.C):
            return
        z = self.stmt(a, c)
        bal = self.g(L, 0, 8, True)
        self.p(z, 0, 8, self.g(self.stmt(a, c - 1), 16, 8) if c else 0)
        self.p(z, 8, 8, self.g(L, 16, 8))
        self.p(z, 16, 8, bal)
        self.p(z, 24, 4, d)
        self.p(z, 28, 4, cut)
        cd = self.g(s, 1, 1)
        e = cd + 23 if cd <= 5 else cd - 5
        due = cut + 21
        while dom(due) != e:
            due += 1
        self.p(z, 32, 4, due)
        self.p(z, 36, 2, self.g(L, 26, 2))
        self.p(z, 38, 2, c)
        self.p(z, 40, 1, 1)
        if self.R >= 2:
            f = 0
            if self.R >= 3:
                f = self.g(L, 58, 2)
                self.p(z, 42, 2, f)
                self.p(L, 58, 2, 0)
            self.p(z, 41, 1, self.g(L, 56, 1))
            md = 0 if bal <= 0 else min(bal, 99_999_999, max(2500, bal // 100 + f))
            self.p(z, 44, 4, md)
            self.p(z, 48, 8, self.g(L, 48, 8))
            self.p(L, 48, 8, 0)
            self.p(L, 56, 1, 0)
        self.p(L, 16, 8, 0)
        self.p(L, 26, 2, 0)
        self.p(L, 24, 2, c + 1)
        if self.R >= 4:
            self.p(s, 42, 2, 0)


def run(params, records):
    card = Card(**params)
    for r in records:
        card.push(r)
    return card


def changed_run(params, records, switches):
    """params carries the starting R; switches maps an accepted epoch to the R applied after it."""
    card = Card(**params)
    for r in records:
        out = card.push(r)
        if out[0] == 'barrier' and out[1] in switches:
            card.R = switches[out[1]]
    return card


def may_apply(params, records, version, stop_epoch=None, last_committed=0):
    """SWITCH-009 to 011, 037 and 038: may the records be applied with `version` up to stop_epoch?"""
    own = params['R']
    if version == own:
        return True
    if own != 4 or version != 3 or stop_epoch is None or last_committed > stop_epoch:
        return False
    card, seen6 = Card(**params), False
    for r in records:
        if r[22] == 1 and u(r, 20, 2) == 6:
            seen6 = True
        if card.push(r) == ('barrier', stop_epoch):
            return not seen6
    return False


def offer_r3_until(params, records, stop_epoch):
    return may_apply(params, records, 3, stop_epoch)
