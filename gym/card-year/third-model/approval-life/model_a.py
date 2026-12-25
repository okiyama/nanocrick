"""Model A of the card year's rules, versions 1 to 5, written from rules-specs.md and approval-life-specs.md alone.

Integers only, standard library only.  Model(params).push(record bytes) applies one record; m.get(slot, field)
reads a field; m.table() is the table; m.egress and m.dlq hold the output records.
"""
import binascii
import datetime

DAY_NS = 86_400_000_000_000
NS = 1_000_000_000
M32, M64 = 2**32 - 1, 2**64 - 1

F = {  # name: (offset, width, signed)
    'WORLD': dict(run_tag=(0, 8, 0), last_settle_ns=(8, 8, 0), windows_settled=(16, 4, 0), days_closed=(20, 4, 0),
                  ticks_ignored=(24, 4, 0), recon_breaks=(28, 4, 0)),
    'AUTH': dict(status=(0, 1, 0), cycle_day=(1, 1, 0), window_base=(2, 2, 0), window_next=(4, 2, 0),
                 open_to_buy=(8, 8, 1), decision_log=(16, 8, 0), credit_limit=(24, 4, 0), holds_window=(28, 4, 0)),
    'LEDGER': dict(posted_balance=(0, 8, 1), confirmed_holds=(8, 8, 1), cycle_purchases=(16, 8, 1),
                   cycles_closed=(24, 2, 0), cycle_purchase_count=(26, 2, 0), payments_window=(32, 6, 0),
                   payment_next=(38, 2, 0), cycle_payments=(48, 8, 1), past_due=(56, 1, 0), cycle_late_fee=(58, 2, 0)),
    'STATEMENT': dict(previous_balance=(0, 8, 1), purchases=(8, 8, 1), new_balance=(16, 8, 1), closing_day=(24, 4, 0),
                      cut_day=(28, 4, 0), due_day=(32, 4, 0), purchase_count=(36, 2, 0), cycle_index=(38, 2, 0),
                      status=(40, 1, 0), flags=(41, 1, 0), late_fee=(42, 2, 0), minimum_due=(44, 4, 0),
                      payments=(48, 8, 1)),
    'APPROVAL': dict(legs=(0, 1, 0), mcc=(2, 2, 0), request_amount=(4, 4, 0), request_s=(8, 4, 0), merchant=(12, 4, 0),
                     clearing_amount=(16, 4, 0), clearing_s=(20, 4, 0), parts=(24, 4, 0), reversed_amount=(28, 4, 0),
                     state=(48, 1, 0), response=(49, 1, 0), flags=(50, 1, 0), hold=(52, 4, 0), posted=(56, 4, 0),
                     settled_s=(60, 4, 0)),
}
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED = range(6)
NO_APPROVAL, OVER_CLEARED, AFTER_END = 1, 2, 4


class Refused(Exception):
    pass


def date(d):
    return datetime.date(1970, 1, 1) + datetime.timedelta(days=d)


def dom(d):
    return date(d).day


def crc(rec):
    return binascii.crc32(bytes(rec[:40]) + b'\0\0\0\0' + bytes(rec[44:]))


def tdiv(a, b):  # truncating toward zero, b > 0
    return a // b if a >= 0 else -(-a // b)


def u(b, o, n):
    return int.from_bytes(b[o:o + n], 'little')


class Slot:
    __slots__ = ('kind', 'b')

    def __init__(self, kind):
        object.__setattr__(self, 'kind', F[kind])
        object.__setattr__(self, 'b', bytearray(64))

    def __getattr__(self, f):
        o, n, s = self.kind[f]
        return int.from_bytes(self.b[o:o + n], 'little', signed=bool(s))

    def __setattr__(self, f, v):
        o, n, _ = self.kind[f]
        self.b[o:o + n] = (v & ((1 << 8 * n) - 1)).to_bytes(n, 'little')


def minimum_due(b, f):
    return 0 if b <= 0 else min(b, 99_999_999, max(2_500, b // 100 + f))


class Model:
    def __init__(self, A=2, START_DAY=21_184, DAYS=31, N=4, I=4, R=1, RUN_TAG=1, LATE_FEE_FIRST=3_000,
                 LATE_FEE_REPEAT=4_100, HOLD_DAYS=7):
        def need(ok, what):
            if not ok:
                raise Refused(what)
        need(R in (1, 2, 3, 4, 5), 'R')
        need(A >= 1, 'A')
        need(1 <= START_DAY <= 60_000, 'START_DAY')
        need(1 <= DAYS <= 3_660, 'DAYS')
        need(1 <= N <= (2_047 if R == 5 else 65_535), 'N')
        need(1 <= I <= 65_535, 'I')
        need(1 <= RUN_TAG <= M64, 'RUN_TAG')
        if R >= 3:
            need(0 <= LATE_FEE_FIRST <= 65_535 and 0 <= LATE_FEE_REPEAT <= 65_535, 'LATE_FEE')
        if R >= 4:
            need(1 <= HOLD_DAYS <= 3_660, 'HOLD_DAYS')
        self.C = len({(date(d).year, date(d).month) for d in range(START_DAY, START_DAY + DAYS)})
        self.slot_count = 1 + A * (2 + self.C + N)
        need(self.slot_count <= M32, 'slot_count')
        self.A, self.START_DAY, self.DAYS, self.N, self.I, self.R, self.RUN_TAG = A, START_DAY, DAYS, N, I, R, RUN_TAG
        self.FIRST, self.REPEAT, self.HOLD = LATE_FEE_FIRST, LATE_FEE_REPEAT, HOLD_DAYS
        self.START_NS, self.END_NS = START_DAY * DAY_NS, (START_DAY + DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.S0 = 1 + 2 * A                 # first STATEMENT slot
        self.P0 = self.S0 + A * self.C      # first APPROVAL slot
        self.slots = {}
        self.egress, self.dlq = [], []
        self.epoch, self.ended = 0, False
        self.clean = True                   # no accepted data record since the last effective TICK (or the start)
        self.payments = {}                  # for V22: taken payments, by account

    # -- slots
    def kind(self, s):
        return 'WORLD' if s == 0 else 'AUTH' if s <= self.A else 'LEDGER' if s <= 2 * self.A \
            else 'STATEMENT' if s < self.P0 else 'APPROVAL'

    def slot(self, s):
        assert 0 <= s < self.slot_count
        if s not in self.slots:
            self.slots[s] = Slot(self.kind(s))
        return self.slots[s]

    def auth(self, a): return self.slot(1 + a)
    def ledger(self, a): return self.slot(1 + self.A + a)
    def statement(self, a, c): return self.slot(self.S0 + a * self.C + c)
    def approval(self, a, n): return self.slot(self.P0 + a * self.N + n)

    def table(self):
        return b''.join(bytes(self.slots[s].b) if s in self.slots else bytes(64) for s in range(self.slot_count))

    def sec(self, ts): return (ts - self.OPEN_NS) // NS

    # -- records
    def push(self, rec):
        assert len(rec) == 128
        rec = bytes(rec)
        if self.ended:
            return 'after-end'
        reason = self.host(rec)
        if reason:
            return self.dead(rec, reason, 0xFF)
        st = rec[22]
        if st == 0xFC:
            return self.tick(u(rec, 8, 8))
        if st == 0xFE:
            self.ended = True
            return 'end'
        if st == 0xFF:
            self.epoch = u(rec, 0, 8)
            return 'checkpoint'
        if not self.application(rec):
            return self.dead(rec, 11, 0)
        self.clean = False
        return {1: self.account_open, 2: self.auth_decide, 3: self.auth_record, 4: self.clearing, 5: self.payment,
                6: self.reversal}[u(rec, 20, 2)](rec)

    def dead(self, rec, reason, op):
        self.dlq.append(rec[:45] + bytes([op]) + reason.to_bytes(2, 'little') + rec[48:])
        return 'dead %d' % reason

    def host(self, r):
        if r[44] & 1 and u(r, 40, 4) != crc(r):
            return 4
        st = r[22]
        if st == 2:
            return 3
        if st == 0xEE:
            return 1
        if st not in (1, 0xFC, 0xFE, 0xFF):
            return 2
        if r[44] & 0xFE or r[45] or u(r, 46, 2) or any(r[48:64]):
            return 5
        if st != 1:
            if r[23] or any(r[16:22]) or any(r[24:40]) or any(r[64:]):
                return 10
            if st == 0xFF and u(r, 0, 8) <= self.epoch:
                return 9
            return 0
        if r[23] != 0xA0:
            return 7 if 1 <= r[23] <= 5 else 6
        return 8 if u(r, 16, 4) >= self.slot_count else 0

    def application(self, r):
        dom_id, cat = u(r, 16, 4), u(r, 20, 2)
        if not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS:
            return False
        if not 1 <= cat <= {1: 4, 2: 5, 3: 5, 4: 5, 5: 6}[self.R]:
            return False
        if not 1 <= int.from_bytes(r[24:32], 'little', signed=True) <= 99_999_999 or any(r[32:40]):
            return False
        if cat == 1:
            return self.kind(dom_id) == 'AUTH' and 1 <= r[64] <= 28 and not any(r[65:])
        if cat == 5:
            return (self.kind(dom_id) == 'LEDGER' and u(r, 64, 4) + self.A == dom_id and u(r, 68, 2) != 65_535
                    and not any(r[70:]))
        acc, app = u(r, 64, 4), u(r, 68, 4)
        if not 1 <= acc <= self.A or not self.P0 <= app < self.slot_count or (app - self.P0) // self.N != acc - 1:
            return False
        if dom_id != (acc if cat == 2 else app):
            return False
        if cat == 4 and self.R == 5:
            return r[80] <= 31 and r[81] <= 1 and not any(r[82:])
        return not any(r[80:])

    def account_open(self, r):
        s = self.slot(u(r, 16, 4))
        if s.status:
            return 'ignored'
        s.status, s.cycle_day, s.credit_limit = 1, r[64], u(r, 24, 8)
        s.open_to_buy += u(r, 24, 8)
        return 'applied'

    def auth_decide(self, r):
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        x, s = u(r, 24, 8), self.auth(a)
        i = n - s.window_base
        if i < 0:
            return 'ignored'
        if i >= 16:
            s.window_next = max(s.window_next, n + 1)
            return 'unlogged'
        if s.decision_log >> 4 * i & 15:
            return 'ignored'
        if u(r, 78, 2) != 1 + a % self.I:
            code = 4
        elif s.status == 0:
            code = 3
        else:
            code = 1 if x <= s.open_to_buy - s.holds_window else 2
        s.decision_log |= code << 4 * i
        s.window_next = max(s.window_next, n + 1)
        if code == 1:
            s.holds_window += x
            out = bytearray(r)
            out[22] = 2
            out[40:44] = crc(out).to_bytes(4, 'little')
            self.egress.append(bytes(out))
        return 'code %d' % code

    def auth_record(self, r):
        s = self.slot(u(r, 16, 4))
        if s.legs & 1:
            return 'ignored'
        s.legs |= 1
        s.mcc, s.request_amount, s.merchant = u(r, 76, 2), u(r, 24, 8), u(r, 72, 4)
        s.request_s = self.sec(u(r, 8, 8))
        return 'applied'

    def clearing(self, r):
        s = self.slot(u(r, 16, 4))
        if self.R < 5:
            if s.legs & 2:
                return 'ignored'
            s.legs |= 2
            s.clearing_amount = u(r, 24, 8)
        else:                                               # LIFE-039 to -047
            k, more = r[80], r[81]
            if s.parts >> k & 1:
                return 'ignored'
            s.parts |= 1 << k
            s.clearing_amount += u(r, 24, 8)
            if not more:
                s.legs |= 8 if s.legs & 4 else 4
            s.legs |= 2
        s.clearing_s = self.sec(u(r, 8, 8))
        return 'applied'

    def payment(self, r):
        s, m = self.slot(u(r, 16, 4)), u(r, 68, 2)
        if m < s.payment_next:
            return 'ignored'
        s.payments_window += u(r, 24, 8)
        s.payment_next = m + 1
        self.payments.setdefault(u(r, 64, 4) - 1, []).append((m, u(r, 24, 8)))
        return 'applied'

    def reversal(self, r):                                  # LIFE-048 to -052
        s = self.slot(u(r, 16, 4))
        s.reversed_amount = max(s.reversed_amount, u(r, 24, 8))
        s.legs |= 16
        return 'applied'

    # -- the settlement step
    def tick(self, S):
        w = self.slot(0)
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored += 1
            return 'tick ignored'
        p = w.last_settle_ns or self.START_NS
        first, last = p // DAY_NS, S // DAY_NS              # closes the days first ..= last - 1
        now = self.sec(S)
        for a in range(self.A):
            self.window_close(a, w)
            led = self.ledger(a)
            for n in range(self.N):
                s = self.slots.get(self.P0 + a * self.N + n)
                if s is not None:                           # an untouched slot is all zero: no rule applies
                    self.settle_approval(s, led, now, last > first)
            if self.R >= 2:
                led.posted_balance -= led.payments_window
                led.cycle_payments += led.payments_window
                led.payments_window = 0
        for d in range(first, last):
            for a in range(self.A):
                if self.R >= 2:
                    self.due_test(a, d)
                self.cycle_close(a, d, last)
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
        w.last_settle_ns = S
        w.windows_settled += 1
        w.days_closed += last - first
        self.clean = True
        return 'tick'

    def window_close(self, a, w):
        s = self.auth(a)
        B, X, log = s.window_base, s.window_next, s.decision_log
        total = 0
        for i in range(16):
            if log >> 4 * i & 15 == 1 and B + i < self.N:
                q = self.approval(a, B + i)
                if q.legs & 1:
                    total += q.request_amount
        if total != s.holds_window:
            w.recon_breaks += 1
        for n in range(B, X):
            i = n - B
            self.approval(a, n).response = (log >> 4 * i & 15 if i <= 15 else 0) or 15
        s.decision_log, s.holds_window, s.window_base = 0, 0, X

    def settle_approval(self, s, led, now, closes):
        # confirm: SETTLE-023 to -030
        if s.state == PENDING and s.legs & 1 and s.response:
            if s.response == 1:
                s.state, s.hold = OPEN, s.request_amount
                led.confirmed_holds += s.request_amount
            else:
                s.state = DECLINED
            s.settled_s = now
        if self.R <= 4:
            self.post_v1(s, led, now)
        else:
            self.post_v5(s, led, now)
            self.release(s, led, now)
            stands = max(0, s.request_amount - s.reversed_amount)
            if s.state in (CLEARED, EXPIRED, REVERSED) and not s.flags & NO_APPROVAL and s.posted > stands:
                s.flags |= OVER_CLEARED
        # expiry: LIFE-057 to -067
        if self.R >= 4 and closes and s.state == OPEN and now - s.settled_s >= self.HOLD * 86_400:
            led.confirmed_holds -= s.hold
            s.state, s.hold, s.settled_s = EXPIRED, 0, now

    def post_v1(self, s, led, now):                         # SETTLE-032 to -048, LIFE-068 to -073
        if not s.legs & 2 or s.posted:
            return
        x, over = s.clearing_amount, s.clearing_amount > s.request_amount
        s.posted = x
        led.posted_balance += x
        led.cycle_purchases += x
        led.cycle_purchase_count += 1
        s.settled_s = now
        if s.state == OPEN:
            led.confirmed_holds -= s.hold
            s.hold, s.state = 0, CLEARED
            s.flags = OVER_CLEARED if over else 0
        elif s.state == PENDING:
            s.state, s.flags = CLEARED, NO_APPROVAL
        elif s.state == DECLINED:
            s.flags = NO_APPROVAL
        elif s.state == EXPIRED:
            s.flags = AFTER_END | (OVER_CLEARED if over else 0)

    def post_v5(self, s, led, now):                         # LIFE-074 to -084
        d, before = s.clearing_amount - s.posted, s.state
        if d <= 0:
            return
        s.posted += d
        led.posted_balance += d
        led.cycle_purchases += d
        led.cycle_purchase_count += 1
        if before != OPEN:
            s.settled_s = now
        if before == PENDING:
            s.state = CLEARED
        if before in (PENDING, DECLINED):
            s.flags |= NO_APPROVAL
        if before in (CLEARED, EXPIRED, REVERSED):
            s.flags |= AFTER_END

    def release(self, s, led, now):                         # LIFE-085 to -093
        if s.state != OPEN:
            return
        rest = 0 if s.legs & 4 else max(0, max(0, s.request_amount - s.reversed_amount) - s.posted)
        led.confirmed_holds -= s.hold - rest
        s.hold = rest
        if rest == 0:
            s.state = CLEARED if s.posted else REVERSED
            s.settled_s = now

    def due_test(self, a, d):                               # STMT-045 to -052, SETTLE-069 to -076
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C:
            return
        z = self.statement(a, v - 1)
        if z.due_day != d or z.minimum_due <= led.cycle_payments:
            return
        led.past_due = 1
        if self.R >= 3:
            repeat = any(self.statement(a, j).late_fee for j in range(max(0, v - 6), v))
            fee = min(self.REPEAT if repeat else self.FIRST, z.minimum_due)
            led.cycle_late_fee = fee
            led.posted_balance += fee

    def cycle_close(self, a, d, cut):                       # STMT-005 to -031, -036 to -059
        s, led = self.auth(a), self.ledger(a)
        c = led.cycles_closed
        if s.status != 1 or s.cycle_day != dom(d) or c >= self.C:
            return
        t = self.statement(a, c)
        t.previous_balance = self.statement(a, c - 1).new_balance if c else 0
        t.purchases, t.purchase_count = led.cycle_purchases, led.cycle_purchase_count
        t.new_balance = led.posted_balance
        t.closing_day, t.cut_day, t.cycle_index, t.status = d, cut, c, 1
        e = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
        due = cut + 21
        while dom(due) != e:
            due += 1
        t.due_day = due
        led.cycle_purchases, led.cycle_purchase_count, led.cycles_closed = 0, 0, c + 1
        if self.R >= 2:
            t.payments, t.flags = led.cycle_payments, led.past_due
            led.cycle_payments, led.past_due = 0, 0
            if self.R >= 3:
                t.late_fee, led.cycle_late_fee = led.cycle_late_fee, 0
            t.minimum_due = minimum_due(t.new_balance, t.late_fee)


# -- builders ------------------------------------------------------------------------------------------------------
def ts(text):
    """'2028-01-02T12:30' or with seconds, UTC, to nanoseconds."""
    d = datetime.datetime.fromisoformat(text) - datetime.datetime(1970, 1, 1)
    return (d.days * 86_400 + d.seconds) * NS


def seal(r):
    r = bytearray(r)
    r[44] |= 1
    r[40:44] = crc(r).to_bytes(4, 'little')
    return bytes(r)


def control(status, t=0, seq=0):
    r = bytearray(128)
    r[0:8], r[8:16], r[22] = seq.to_bytes(8, 'little'), t.to_bytes(8, 'little'), status
    return seal(r)


def TICK(t, seq=0): return control(0xFC, t, seq)
def CHECKPOINT(epoch, t=0): return control(0xFF, t, epoch)
def END(): return control(0xFE)


def data(cat, domain, amount, t, payload=b'', seq=0):
    r = bytearray(128)
    r[0:8], r[8:16], r[16:20] = seq.to_bytes(8, 'little'), t.to_bytes(8, 'little'), domain.to_bytes(4, 'little')
    r[20:22], r[22], r[23] = cat.to_bytes(2, 'little'), 1, 0xA0
    r[24:32] = amount.to_bytes(8, 'little', signed=True)
    r[64:64 + len(payload)] = payload
    return seal(r)


def OPENACC(acc, limit, cycle_day, t, seq=0): return data(1, acc, limit, t, bytes([cycle_day]), seq)


def leg(cat, acc, app, amount, t, seq=0, issuer=None, merchant=77, mcc=5411, part=0, more=0, I=4, tail=b''):
    if issuer is None:
        issuer = 1 + (acc - 1) % I
    p = (acc.to_bytes(4, 'little') + app.to_bytes(4, 'little') + merchant.to_bytes(4, 'little')
         + mcc.to_bytes(2, 'little') + issuer.to_bytes(2, 'little') + bytes([part, more]) + tail)
    return data(cat, acc if cat == 2 else app, amount, t, p, seq)


def DECIDE(acc, app, x, t, **k): return leg(2, acc, app, x, t, **k)
def RECORD(acc, app, x, t, **k): return leg(3, acc, app, x, t, **k)
def CLEAR(acc, app, x, t, part=0, more=0, **k): return leg(4, acc, app, x, t, part=part, more=more, **k)
def REVERSE(acc, app, total, t, **k): return leg(6, acc, app, total, t, **k)
def PAY(acc, A, number, x, t): return data(5, acc + A, x, t, acc.to_bytes(4, 'little') + number.to_bytes(2, 'little'))
