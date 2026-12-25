"""Model of the card year, rules versions 1 to 4, from the requirement lines.

Standard library only, integers only. Input: a list of 128-byte records (data legs,
TICKs, CHECKPOINTs, END_OF_STREAM). Output: table bytes, egress, dead letters.
Provisional: built on the draft's recommended option. Julian has not ruled."""
import struct
import zlib
from datetime import date, timedelta

DAY_NS = 86_400_000_000_000
EPOCH = date(1970, 1, 1)
U16, U32, U48, U64 = (1 << 16) - 1, (1 << 32) - 1, (1 << 48) - 1, (1 << 64) - 1
TICK, EOS, CKPT, DATA = 0xFC, 0xFE, 0xFF, 0x01


def civil(d):
    return EPOCH + timedelta(days=d)


def dom(d):
    return civil(d).day


def epoch_day(y, m, d):
    return (date(y, m, d) - EPOCH).days


def resolve_by_for(r, cycle_day):
    """DISP-038."""
    e = r
    while dom(e) != cycle_day:
        e += 1
    c = civil(e)
    month0 = c.year * 12 + (c.month - 1) + 2
    return min(r + 90, epoch_day(month0 // 12, month0 % 12 + 1, cycle_day))


def due_day_for(cut_day, cycle_day):
    """STMT-031."""
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    u = cut_day + 21
    while dom(u) != e:
        u += 1
    return u


def M(b, f):
    if b <= 0:
        return 0
    return min(b, 99_999_999, max(2500, b // 100 + f))


class Refused(Exception):
    pass


# name: (offset, width, signed)
WORLD = dict(run_tag=(0, 8, False), last_settle_ns=(8, 8, False), windows_settled=(16, 4, False),
             days_closed=(20, 4, False), ticks_ignored=(24, 4, False), recon_breaks=(28, 4, False))
AUTH = dict(status=(0, 1, False), cycle_day=(1, 1, False), window_base=(2, 2, False), window_next=(4, 2, False),
            open_to_buy=(8, 8, True), decision_log=(16, 8, False), credit_limit=(24, 4, False),
            holds_window=(28, 4, False))
LEDGER = dict(posted_balance=(0, 8, True), confirmed_holds=(8, 8, True), cycle_purchases=(16, 8, True),
              cycles_closed=(24, 2, False), cycle_purchase_count=(26, 2, False), payments_window=(32, 6, False),
              payment_next=(38, 2, False), cycle_payments=(48, 8, True), past_due=(56, 1, False),
              cycle_late_fee=(58, 2, False))
STATEMENT = dict(previous_balance=(0, 8, True), purchases=(8, 8, True), new_balance=(16, 8, True),
                 closing_day=(24, 4, False), cut_day=(28, 4, False), due_day=(32, 4, False),
                 purchase_count=(36, 2, False), cycle_index=(38, 2, False), status=(40, 1, False),
                 flags=(41, 1, False), late_fee=(42, 2, False), minimum_due=(44, 4, False), payments=(48, 8, True))
APPROVAL = dict(legs=(0, 1, False), mcc=(2, 2, False), request_amount=(4, 4, False), request_s=(8, 4, False),
                merchant=(12, 4, False), clearing_amount=(16, 4, False), clearing_s=(20, 4, False),
                state=(48, 1, False), response=(49, 1, False), flags=(50, 1, False), posted_cycle=(51, 1, False),
                hold=(52, 4, False), posted=(56, 4, False), settled_s=(60, 4, False))
DISPUTE = dict(legs=(0, 1, False), reason=(1, 1, False), verdict=(2, 1, False), approval_slot=(4, 4, False),
               claim_amount=(8, 4, False), claim_s=(12, 4, False), verdict_amount=(16, 4, False),
               verdict_s=(20, 4, False), fee_credited=(24, 4, False), state=(48, 1, False),
               closed_cycle=(49, 1, False), opened_day=(52, 4, False), resolve_by=(56, 4, False),
               credited=(60, 4, False))


class Rec:
    """A view of one slot: attribute reads and writes go to the table bytes (wrapping, WIRE-021)."""

    def __init__(self, table, slot, layout):
        object.__setattr__(self, "_t", table)
        object.__setattr__(self, "_o", slot * 64)
        object.__setattr__(self, "_l", layout)

    def __getattr__(self, n):
        off, w, s = self._l[n]
        o = self._o + off
        return int.from_bytes(self._t[o:o + w], "little", signed=s)

    def __setattr__(self, n, v):
        off, w, _ = self._l[n]
        o = self._o + off
        self._t[o:o + w] = (v & ((1 << (8 * w)) - 1)).to_bytes(w, "little")

    def fields(self):
        return {n: getattr(self, n) for n in self._l}


def record(seq=0, ts=0, domain=0, cat=0, status=DATA, layout=0xA0, value=0, secondary=0, flags=1, payload=b""):
    b = bytearray(128)
    struct.pack_into("<QQIHBBqQ", b, 0, seq, ts, domain, cat, status, layout, value, secondary)
    b[44] = flags
    b[64:64 + len(payload)] = payload
    if flags & 1:
        struct.pack_into("<I", b, 40, zlib.crc32(bytes(b)))
    return bytes(b)


def control(status, ts=0, seq=0):
    return record(seq=seq, ts=ts, status=status, layout=0)


class Model:
    def __init__(self, A=2, START_DAY=21184, DAYS=366, N=4, I=4, R=4, D=8, RUN_TAG=1,
                 LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100):
        if not (A >= 1 and 1 <= START_DAY <= 60000 and 1 <= DAYS <= 3660 and 1 <= N <= 65535
                and 1 <= I <= 65535 and R in (1, 2, 3, 4) and RUN_TAG != 0):
            raise Refused("parameters")
        if R >= 3 and not (0 <= LATE_FEE_FIRST <= 65535 and 0 <= LATE_FEE_REPEAT <= 65535):
            raise Refused("fees")
        if R == 4:
            if not 0 <= D <= 65535:
                raise Refused("D")
        else:
            D = 0
        self.A, self.START_DAY, self.DAYS, self.N, self.I, self.R, self.D = A, START_DAY, DAYS, N, I, R, D
        self.RUN_TAG, self.FEE1, self.FEE2 = RUN_TAG, LATE_FEE_FIRST, LATE_FEE_REPEAT
        months = {(civil(d).year, civil(d).month) for d in range(START_DAY, START_DAY + DAYS)}
        self.C = len(months)
        self.slot_count = 1 + A * (2 + self.C + N + D)
        if self.slot_count > U32:
            raise Refused("slot_count")
        self.START_NS = START_DAY * DAY_NS
        self.END_NS = (START_DAY + DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.t = bytearray(64 * self.slot_count)
        self.egress, self.dlq = [], []
        self.last_ckpt = 0
        self.ended = False

    # slot ids
    def auth_id(self, a): return 1 + a
    def ledger_id(self, a): return 1 + self.A + a
    def statement_id(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def approval_id(self, a, n): return 1 + 2 * self.A + self.A * self.C + a * self.N + n
    def dispute_id(self, a, k): return 1 + 2 * self.A + self.A * self.C + self.A * self.N + a * self.D + k

    # views
    def world(self): return Rec(self.t, 0, WORLD)
    def auth(self, a): return Rec(self.t, self.auth_id(a), AUTH)
    def ledger(self, a): return Rec(self.t, self.ledger_id(a), LEDGER)
    def statement(self, a, c): return Rec(self.t, self.statement_id(a, c), STATEMENT)
    def approval(self, a, n): return Rec(self.t, self.approval_id(a, n), APPROVAL)
    def dispute(self, a, k): return Rec(self.t, self.dispute_id(a, k), DISPUTE)

    def appr_at(self, slot):
        return Rec(self.t, slot, APPROVAL)

    def slot(self, s):
        return bytes(self.t[64 * s:64 * s + 64])

    # ------------------------------------------------------------ records
    def run(self, records):
        for r in records:
            self.push(r)
        return self

    def dead(self, r, reason, op):
        b = bytearray(r)
        b[45] = op
        struct.pack_into("<H", b, 46, reason)
        self.dlq.append(bytes(b))

    def host_reason(self, r):
        status, layout = r[22], r[23]
        if r[44] & 1:
            z = bytearray(r)
            z[40:44] = bytes(4)
            if zlib.crc32(bytes(z)) != struct.unpack_from("<I", r, 40)[0]:
                return 4
        if status == 0x02:
            return 3
        if status == 0xEE:
            return 1
        if status not in (DATA, TICK, EOS, CKPT):
            return 2
        if r[44] & 0xFE or r[45] or any(r[46:64]):
            return 5
        if status != DATA:
            if layout or any(r[16:22]) or any(r[24:40]) or any(r[64:128]):
                return 10
            if status == CKPT and struct.unpack_from("<Q", r, 0)[0] <= self.last_ckpt:
                return 9
            return 0
        if layout != 0xA0:
            return 6 if not 1 <= layout <= 5 else 7
        if struct.unpack_from("<I", r, 16)[0] >= self.slot_count:
            return 8
        return 0

    def push(self, r):
        if self.ended:
            return
        why = self.host_reason(r)
        if why:
            self.dead(r, why, 0xFF)
            return
        status = r[22]
        ts = struct.unpack_from("<Q", r, 8)[0]
        if status == TICK:
            self.tick(ts)
        elif status == EOS:
            self.ended = True
        elif status == CKPT:
            self.last_ckpt = struct.unpack_from("<Q", r, 0)[0]
        elif not self.data(r, ts):
            self.dead(r, 11, 0)

    def data(self, r, ts):
        """Returns False when the record is rejected."""
        domain, cat = struct.unpack_from("<IH", r, 16)
        value, secondary = struct.unpack_from("<qQ", r, 24)
        p = r[64:128]
        A, N, C, D = self.A, self.N, self.C, self.D
        top = {1: 0, 2: 4, 3: 5, 4: 7}[self.R]
        if not (r[44] & 1 and self.OPEN_NS <= ts < self.END_NS and 1 <= cat <= top
                and 1 <= value <= 99_999_999 and secondary == 0):
            return False
        appr0 = self.approval_id(0, 0)
        appr_end = appr0 + A * N

        def is_appr(s):
            return appr0 <= s < appr_end

        second = ((ts - self.OPEN_NS) // 1_000_000_000) & U32
        if cat == 1:
            if not 1 <= domain <= A or not 1 <= p[0] <= 28 or any(p[1:]):
                return False
            x = Rec(self.t, domain, AUTH)
            if x.status == 0:
                x.status, x.cycle_day, x.credit_limit = 1, p[0], value
                x.open_to_buy = x.open_to_buy + value
        elif cat in (2, 3, 4):
            acct_slot, appr_slot, merchant, mcc, issuer = struct.unpack_from("<IIIHH", p, 0)
            if any(p[16:]):
                return False
            if cat == 2 and not 1 <= domain <= A:
                return False
            if cat in (3, 4) and not is_appr(domain):
                return False
            if not 1 <= acct_slot <= A or not is_appr(appr_slot):
                return False
            a, n = (appr_slot - appr0) // N, (appr_slot - appr0) % N
            if acct_slot != 1 + a or domain != (acct_slot if cat == 2 else appr_slot):
                return False
            if cat == 2:
                self.decide(r, a, n, value, issuer)
            else:
                x = self.appr_at(domain)
                bit = 1 if cat == 3 else 2
                if not x.legs & bit:
                    x.legs = x.legs | bit
                    if cat == 3:
                        x.mcc, x.request_amount, x.request_s, x.merchant = mcc, value, second, merchant
                    else:
                        x.clearing_amount, x.clearing_s = value, second
        elif cat == 5:
            acct_slot, number = struct.unpack_from("<IH", p, 0)
            if not A + 1 <= domain <= 2 * A or acct_slot + A != domain or number == 65535 or any(p[6:]):
                return False
            x = Rec(self.t, domain, LEDGER)
            if number >= x.payment_next:
                x.payments_window = x.payments_window + value
                x.payment_next = number + 1
        else:
            d0 = self.dispute_id(0, 0)
            if not d0 <= domain < self.slot_count:
                return False
            a = (domain - d0) // D
            acct_slot, appr_slot = struct.unpack_from("<II", p, 0)
            code = p[8]
            if acct_slot != self.auth_id(a) or any(p[9:]):
                return False
            x = Rec(self.t, domain, DISPUTE)
            if cat == 6:
                if not self.approval_id(a, 0) <= appr_slot < self.approval_id(a, 0) + N or code not in (1, 3):
                    return False
                if not x.legs & 1:
                    x.legs = x.legs | 1
                    x.reason, x.approval_slot, x.claim_amount, x.claim_s = code, appr_slot, value, second
            else:
                if appr_slot != 0 or code not in (1, 2):
                    return False
                if not x.legs & 2:
                    x.legs = x.legs | 2
                    x.verdict, x.verdict_amount, x.verdict_s = code, value, second
        return True

    def decide(self, r, a, n, value, issuer):
        x = self.auth(a)
        i = n - x.window_base
        if i < 0:
            return
        if i >= 16:
            x.window_next = max(x.window_next, n + 1)
            return
        if (x.decision_log >> (4 * i)) & 15:
            return
        if issuer != 1 + a % self.I:
            code = 4
        elif x.status == 0:
            code = 3
        elif value > x.open_to_buy - x.holds_window:
            code = 2
        else:
            code = 1
        x.decision_log = x.decision_log | (code << (4 * i))
        x.window_next = max(x.window_next, n + 1)
        if code == 1:
            x.holds_window = x.holds_window + value
            e = bytearray(r)
            e[22] = 0x02
            e[40:44] = bytes(4)
            struct.pack_into("<I", e, 40, zlib.crc32(bytes(e)))
            self.egress.append(bytes(e))

    # ------------------------------------------------------------ settlement
    def tick(self, S):
        w = self.world()
        w.run_tag = self.RUN_TAG
        if not (self.START_NS <= S <= self.END_NS and S > w.last_settle_ns):
            w.ticks_ignored = w.ticks_ignored + 1
            return
        p = w.last_settle_ns or self.START_NS
        first_day, last_day = p // DAY_NS, (S - 1) // DAY_NS
        cut_day = S // DAY_NS
        w.last_settle_ns = S
        w.windows_settled = w.windows_settled + 1
        for a in range(self.A):
            self.window_close(a)
            self.approvals(a, S)
            if self.R >= 2:
                led = self.ledger(a)
                pw = led.payments_window
                led.posted_balance = led.posted_balance - pw
                led.cycle_payments = led.cycle_payments + pw
                led.payments_window = 0
            if self.R >= 4:
                self.raise_fee_credit(a)
                self.intake(a, first_day)
                self.verdicts(a, last_day)
        for d in range(p // DAY_NS, S // DAY_NS):
            for a in range(self.A):
                if self.R >= 2:
                    self.due_test(a, d)
                if self.R >= 4:
                    for k in range(self.D):
                        x = self.dispute(a, k)
                        if x.state == 1 and x.resolve_by == d:
                            self.end(a, k, 5, self.disputed(x))
            for a in range(self.A):
                x = self.auth(a)
                if x.status == 1 and x.cycle_day == dom(d) and self.ledger(a).cycles_closed < self.C:
                    self.close(a, d, cut_day)
            w.days_closed = w.days_closed + 1
        for a in range(self.A):
            led, x = self.ledger(a), self.auth(a)
            x.open_to_buy = x.credit_limit - led.posted_balance - led.confirmed_holds

    def window_close(self, a):
        x = self.auth(a)
        base, nxt, log, holds = x.window_base, x.window_next, x.decision_log, x.holds_window
        total = 0
        for i in range(16):
            n = base + i
            if n < self.N and (log >> (4 * i)) & 15 == 1:
                ap = self.approval(a, n)
                if ap.legs & 1:
                    total += ap.request_amount
        if total != holds:
            self.world().recon_breaks = self.world().recon_breaks + 1
        for n in range(base, min(nxt, self.N)):
            i = n - base
            code = (log >> (4 * i)) & 15 if i <= 15 else 0
            self.approval(a, n).response = code or 15
        x.decision_log = 0
        x.holds_window = 0
        x.window_base = x.window_next

    def approvals(self, a, S):
        led = self.ledger(a)
        second = ((S - self.OPEN_NS) // 1_000_000_000) & U32
        for n in range(self.N):
            x = self.approval(a, n)
            if x.state == 0 and x.legs & 1:
                if x.response == 1:
                    x.state, x.hold = 1, x.request_amount
                    led.confirmed_holds = led.confirmed_holds + x.request_amount
                    x.settled_s = second
                elif 2 <= x.response <= 15:
                    x.state = 3
                    x.settled_s = second
            if x.legs & 2 and x.posted == 0:
                state, hold, req, amt = x.state, x.hold, x.request_amount, x.clearing_amount
                x.posted = amt
                led.posted_balance = led.posted_balance + amt
                led.cycle_purchases = led.cycle_purchases + amt
                led.cycle_purchase_count = led.cycle_purchase_count + 1
                if state == 1:
                    led.confirmed_holds = led.confirmed_holds - hold
                    x.hold, x.state = 0, 2
                    if amt > req:
                        x.flags = 2
                elif state == 0:
                    x.state, x.flags = 2, 1
                elif state == 3:
                    x.flags = 1
                x.settled_s = second
                if self.R >= 4:
                    x.posted_cycle = led.cycles_closed

    # ------------------------------------------------------------ disputes
    def disputes(self, a):
        return [self.dispute(a, k) for k in range(self.D)]

    def disputed(self, x):
        return min(x.claim_amount, self.appr_at(x.approval_slot).posted)

    def intake(self, a, first_day):
        v = self.ledger(a).cycles_closed
        for x in self.disputes(a):
            if not (x.legs & 1 and x.state == 0):
                continue
            item = self.appr_at(x.approval_slot)
            au = self.auth(a)
            if au.status == 0:
                x.state = 6
            elif item.posted == 0:
                x.state = 7
            elif any(1 <= o.state <= 5 and o.approval_slot == x.approval_slot for o in self.disputes(a)):
                x.state = 8
            elif (x.reason == 3 and item.posted_cycle < v
                  and first_day > self.statement(a, item.posted_cycle).cut_day + 60):
                x.state = 9
            else:
                x.state = 1
                x.opened_day = first_day
                x.resolve_by = resolve_by_for(first_day, au.cycle_day)

    def verdicts(self, a, last_day):
        for k in range(self.D):
            x = self.dispute(a, k)
            if x.state == 1 and x.legs & 2 and x.resolve_by >= last_day:
                amount = self.disputed(x)
                if x.verdict == 2:
                    self.end(a, k, 4, 0)
                elif x.verdict_amount >= amount:
                    self.end(a, k, 2, amount)
                else:
                    self.end(a, k, 3, x.verdict_amount)

    def end(self, a, k, state, credited):
        led = self.ledger(a)
        x = self.dispute(a, k)
        x.state, x.credited, x.closed_cycle = state, credited, led.cycles_closed
        if credited:
            others = sum(self.dispute(a, j).fee_credited for j in range(self.D) if j != k)
            x.fee_credited = self.fee_credit_total(a, self.cut_count(a)) - others
            led.posted_balance = led.posted_balance - (credited + x.fee_credited)

    def cut_count(self, a):
        return min(self.ledger(a).cycles_closed, self.C)

    def opened(self, a):
        return [x for x in self.disputes(a) if 1 <= x.state <= 5]

    def counting(self, a, c):
        due = self.statement(a, c).due_day
        return [x for x in self.opened(a)
                if self.appr_at(x.approval_slot).posted_cycle <= c and x.opened_day <= due
                and (x.state == 1 or x.closed_cycle > c)]

    def touching(self, a, i):
        due = self.statement(a, i).due_day
        return [x for x in self.opened(a)
                if self.appr_at(x.approval_slot).posted_cycle <= i and x.opened_day > due]

    def X(self, a, c):
        return sum(self.disputed(x) for x in self.counting(a, c))

    def req(self, a, c):
        """DISP-056."""
        if self.R < 4:
            return self.statement(a, c).minimum_due
        return self.fee_tables(a, c)[1][c]

    def F_P(self, a, i):
        if i + 1 < self.cut_count(a):
            n = self.statement(a, i + 1)
            return n.late_fee, n.payments
        led = self.ledger(a)
        return led.cycle_late_fee, led.cycle_payments

    def fee_tables(self, a, last):
        """One forward pass over statements 0 ..= last. kept[t][j] is K(j, t) for j < t; asked[i] is req(i)."""
        kept, asked, facts = {}, [], []
        for i in range(last + 1):
            counting = self.counting(a, i)
            first_touched, touched = None, set()
            for x in counting:
                for j in range(i):
                    if self.appr_at(x.approval_slot).posted_cycle <= j and x.opened_day > self.statement(a, j).due_day:
                        touched.add(j)
            if touched:
                first_touched = min(touched)
            kept[i] = self.sweep(a, i, facts)
            facts.append(dict(X=self.X(a, i), touched=touched, first=first_touched, base=kept[i], ask=None))
            facts[i]["ask"] = self.asked(a, i, i, kept[i], facts[i])
            asked.append(facts[i]["ask"])
        return kept, asked, facts

    def sweep(self, a, t, facts):
        """K(j, t) for j = 0 .. t - 1, ascending. DISP-063, DISP-082."""
        row = []
        for j in range(t):
            fee, paid = self.F_P(a, j)
            if fee:
                ask = self.asked(a, j, t, row, facts[j])
                if ask < facts[j]["ask"] and paid >= ask:
                    fee = 0
                else:
                    amount = self.FEE2 if any(row[max(0, j - 6):j]) else self.FEE1
                    fee = min(fee, amount, ask)
            row.append(fee)
        return row

    def asked(self, a, i, t, row, fact):
        """DISP-054, DISP-055: the minimum of statement i with the credits of cycles up to t taken off."""
        b = self.statement(a, i).new_balance - fact["X"]
        for x in self.touching(a, i):
            if x.state in (2, 3, 5) and x.closed_cycle <= t:
                b -= x.credited
        left = 0
        for j in range(i):
            left = row[j]
            if j in fact["touched"]:
                left = 0
            elif fact["first"] is not None and fact["first"] < j and left > self.FEE1:
                left = self.FEE1
            b += left - fact["base"][j]
        return M(b, left)

    def fee_credit_total(self, a, t):
        if t == 0:
            return 0
        facts = self.fee_tables(a, t - 1)[2]
        return sum(self.F_P(a, i)[0] - k for i, k in enumerate(self.sweep(a, t, facts)))

    def raise_fee_credit(self, a):
        """DISP-083."""
        led = self.ledger(a)
        v = led.cycles_closed
        if not any(x.credited and x.closed_cycle == v for x in self.disputes(a)):
            return
        given = sum(x.fee_credited for x in self.disputes(a))
        more = self.fee_credit_total(a, v) - given
        for x in self.disputes(a):
            if more and x.credited and x.closed_cycle == v:
                x.fee_credited = x.fee_credited + more
                led.posted_balance = led.posted_balance - more
                more = 0
        assert more == 0, "a fee credit that no dispute carries"

    # ------------------------------------------------------------ statements
    def due_test(self, a, d):
        led = self.ledger(a)
        v = led.cycles_closed
        if not 1 <= v <= self.C:
            return
        if self.statement(a, v - 1).due_day != d:
            return
        need = self.req(a, v - 1)
        if need > led.cycle_payments:
            led.past_due = 1
            if self.R >= 3:
                if self.R >= 4:
                    row = self.sweep(a, v, self.fee_tables(a, v - 1)[2])[:v - 1]
                    repeat = any(row[max(0, v - 7):])
                else:
                    repeat = any(self.statement(a, j).late_fee for j in range(max(0, v - 6), v))
                fee = min(self.FEE2 if repeat else self.FEE1, need)
                led.cycle_late_fee = fee
                led.posted_balance = led.posted_balance + fee

    def close(self, a, d, cut_day):
        led = self.ledger(a)
        c = led.cycles_closed
        z = self.statement(a, c)
        z.previous_balance = self.statement(a, c - 1).new_balance if c else 0
        z.purchases, z.purchase_count = led.cycle_purchases, led.cycle_purchase_count
        z.new_balance = led.posted_balance
        z.closing_day, z.cut_day, z.cycle_index, z.status = d, cut_day, c, 1
        z.due_day = due_day_for(cut_day, self.auth(a).cycle_day)
        f = led.cycle_late_fee if self.R >= 3 else 0
        if self.R >= 4 and c:  # DISP-059, before the LEDGER fields are cleared
            f = self.sweep(a, c, self.fee_tables(a, c - 1)[2])[c - 1]
        flags = 0
        if self.R >= 2:
            z.payments = led.cycle_payments
            flags = 1 if led.past_due == 1 else 0
            led.cycle_payments = 0
            led.past_due = 0
        if self.R >= 3:
            z.late_fee = led.cycle_late_fee
            led.cycle_late_fee = 0
        if self.R >= 4 and any(x.state == 1 for x in self.disputes(a)):
            flags |= 2
        if self.R >= 2:
            z.flags = flags
            b = z.new_balance
            z.minimum_due = M(b, f)
        led.cycle_purchases, led.cycle_purchase_count = 0, 0
        led.cycles_closed = c + 1

    # ------------------------------------------------------------ DV1..DV10, DV13 (DISP-067..079)
    def check(self):
        bad = []
        w = self.world()
        for a in range(self.A):
            led = self.ledger(a)
            m = self.cut_count(a)
            ds = self.disputes(a)
            apps = [self.approval(a, n) for n in range(self.N)]
            sts = [self.statement(a, c) for c in range(m)]
            gives = lambda x: x.credited + x.fee_credited
            posted = sum(x.posted for x in apps)
            inv2 = posted - sum(s.payments for s in sts) - led.cycle_payments + sum(s.late_fee for s in sts) + led.cycle_late_fee
            if led.posted_balance != inv2 - sum(gives(x) for x in ds):
                bad.append((a, "DV1"))
            prev = 0
            for c, s in enumerate(sts):
                cr = sum(gives(x) for x in ds if 2 <= x.state <= 5 and x.closed_cycle == c)
                if s.new_balance != prev + s.purchases - s.payments + s.late_fee - cr:
                    bad.append((a, "DV2", c))
                prev = s.new_balance
                inp = any(1 <= x.state <= 5 and x.opened_day < s.cut_day and (x.state == 1 or x.closed_cycle > c) for x in ds)
                if bool(s.flags & 2) != inp:
                    bad.append((a, "DV9", c))
                if s.purchases != sum(x.posted for x in apps if x.posted and x.posted_cycle == c):
                    bad.append((a, "DV10", c))
            L = sts[m - 1].new_balance if m else 0
            inv4 = L + led.cycle_purchases - led.cycle_payments + led.cycle_late_fee
            if led.posted_balance != inv4 - sum(gives(x) for x in ds if 2 <= x.state <= 5 and x.closed_cycle == m):
                bad.append((a, "DV3"))
            seen = []
            for k, x in enumerate(ds):
                if x.state == 1 and x.resolve_by < self.START_DAY + w.days_closed:
                    bad.append((a, "DV4", k))
                if 1 <= x.state <= 5:
                    item = self.appr_at(x.approval_slot)
                    g = item.posted_cycle
                    ok = (x.resolve_by == resolve_by_for(x.opened_day, self.auth(a).cycle_day)
                          and self.START_DAY <= x.opened_day <= self.START_DAY + w.days_closed and item.posted
                          and not (x.reason == 3 and g < m and x.opened_day > self.statement(a, g).cut_day + 60))
                    if not ok:
                        bad.append((a, "DV5", k))
                    seen.append(x.approval_slot)
                want = {2: None, 5: None, 3: x.verdict_amount}.get(x.state, 0)
                if want is None:
                    want = self.disputed(x)
                ok = x.credited == want and (x.state != 3 or x.verdict_amount < self.disputed(x))
                ok = ok and (x.state == 0 or x.legs & 1)
                if x.state in (2, 3, 4):
                    ok = ok and x.legs & 2 and x.verdict == (2 if x.state == 4 else 1)
                if not ok:
                    bad.append((a, "DV7", k))
                if x.credited == 0 and x.fee_credited:
                    bad.append((a, "DV8", k))
                s = self.slot(self.dispute_id(a, k))
                if s[3] or any(s[28:48]) or any(s[50:52]):
                    bad.append((a, "DV13", k))
            if len(seen) != len(set(seen)):
                bad.append((a, "DV6"))
            for t in range(m + 1):
                if sum(x.fee_credited for x in ds if x.closed_cycle <= t) != self.fee_credit_total(a, t):
                    bad.append((a, "DV8", t))
            if any((x.posted and x.posted_cycle > m) or (not x.posted and x.posted_cycle) for x in apps):
                bad.append((a, "DV10"))
        return bad


# ---------------------------------------------------------------- stream building
def day(y, m, d):
    return epoch_day(y, m, d)


def at(d, h=0, mi=0, s=0):
    """Nanoseconds at h:mi:s of epoch day d."""
    return d * DAY_NS + (h * 3600 + mi * 60 + s) * 1_000_000_000


class World:
    """Builds a stream step by step and applies it as it goes. Time is what each call names."""

    def __init__(self, **kw):
        self.m = Model(**kw)
        self.seq = 0
        self.log = []

    def _push(self, r):
        self.log.append(r)
        n = len(self.m.dlq)
        self.m.push(r)
        return len(self.m.dlq) == n

    def data(self, ts, domain, cat, value, payload):
        self.seq += 1
        return self._push(record(seq=self.seq, ts=ts, domain=domain, cat=cat, value=value, payload=payload))

    def open(self, a=0, limit=1_000_000, cycle_day=1, ts=None):
        ts = self.m.OPEN_NS + 23 * 3600 * 10**9 if ts is None else ts
        return self.data(ts, 1 + a, 1, limit, bytes([cycle_day]))

    def _appr(self, a, n):
        return struct.pack("<IIIHH", 1 + a, self.m.approval_id(a, n), 7, 5411, 1 + a % self.m.I)

    def decide(self, ts, n, amt, a=0):
        return self.data(ts, 1 + a, 2, amt, self._appr(a, n))

    def auth(self, ts, n, amt, a=0):
        self.decide(ts, n, amt, a)
        return self.data(ts, self.m.approval_id(a, n), 3, amt, self._appr(a, n))

    def clear(self, ts, n, amt, a=0):
        return self.data(ts, self.m.approval_id(a, n), 4, amt, self._appr(a, n))

    def buy(self, ts, n, amt, a=0):
        self.auth(ts, n, amt, a)
        return self.clear(ts, n, amt, a)

    def pay(self, ts, number, amt, a=0):
        return self.data(ts, self.m.ledger_id(a), 5, amt, struct.pack("<IH", 1 + a, number))

    def claim(self, ts, k, n, amt, reason=1, a=0):
        return self.data(ts, self.m.dispute_id(a, k), 6, amt,
                         struct.pack("<IIB", 1 + a, self.m.approval_id(a, n), reason))

    def verdict(self, ts, k, verdict, amt, a=0):
        return self.data(ts, self.m.dispute_id(a, k), 7, amt, struct.pack("<IIB", 1 + a, 0, verdict))

    def tick(self, ts):
        self._push(control(TICK, ts=ts))

    def ticks_to(self, ts, step_days=1):
        """A TICK at each midnight (every step_days) after the last one, up to and including ts."""
        last = self.m.world().last_settle_ns
        t = self.m.START_NS if not last else (last // DAY_NS + step_days) * DAY_NS
        while t <= ts:
            self.tick(t)
            t += step_days * DAY_NS
