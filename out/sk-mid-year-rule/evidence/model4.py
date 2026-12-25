#!/usr/bin/env python3
"""The card year's rules in Python, written from rules-design.md and rules-specs.md alone (model A).

    oracle.py RUN_DIR --out OUT_DIR [--epochs last|all|LIST]

Reads RUN_DIR/ingress.manifest and RUN_DIR/ingress.bin and nothing else. The order of this file is the order of the
rules text: parameters and ids (2), records (3), slots (4), intake (5), settlement (6). Integers only.
"""
import argparse
import datetime
import hashlib
import os
import struct
import sys
import zlib

# ---------------------------------------------------------------------------------------------------------------------
# Section 2: run parameters, time, money, identifiers
# ---------------------------------------------------------------------------------------------------------------------

DAY_NS = 86_400_000_000_000
MAX_AMOUNT = 99_999_999
U32 = 0xFFFF_FFFF
LOG_ENTRIES = 16
EPOCH = datetime.date(1970, 1, 1).toordinal()


class Refused(Exception):
    """The run is refused because of its parameters (WIRE-009)."""


def civil(day):
    """The proleptic Gregorian date of an epoch day."""
    return datetime.date.fromordinal(EPOCH + day)


def dom(day):
    return civil(day).day


class Params:
    """2.1 and 2.4: the run parameters, what follows from them, and the id plan."""

    def __init__(self, accounts, start_day, days, approvals, issuers, rules_version, run_tag,
                 late_fee_first=None, late_fee_repeat=None):
        def within(name, value, low, high):
            if not low <= value <= high:
                raise Refused(f"{name} = {value} is outside {low} ..= {high}")

        within("R", rules_version, 1, 4)
        within("A", accounts, 1, 2**32)
        within("START_DAY", start_day, 1, 60_000)
        within("DAYS", days, 1, 3_660)
        within("N", approvals, 1, 65_535)
        within("I", issuers, 1, 65_535)
        within("RUN_TAG", run_tag, 1, 2**64 - 1)
        if rules_version >= 3:                              # version 3; below it the two amounts are not looked at
            late_fee_first = 3_000 if late_fee_first is None else late_fee_first
            late_fee_repeat = 4_100 if late_fee_repeat is None else late_fee_repeat
            within("LATE_FEE_FIRST", late_fee_first, 0, 65_535)
            within("LATE_FEE_REPEAT", late_fee_repeat, 0, 65_535)
            self.LATE_FEE_FIRST, self.LATE_FEE_REPEAT = late_fee_first, late_fee_repeat
        self.A, self.START_DAY, self.DAYS = accounts, start_day, days
        self.N, self.I, self.R, self.RUN_TAG = approvals, issuers, rules_version, run_tag
        months = {(civil(d).year, civil(d).month) for d in range(start_day, start_day + days)}
        self.C = len(months)
        self.START_NS = start_day * DAY_NS
        self.END_NS = (start_day + days) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.first_ledger = 1 + self.A
        self.first_statement = 1 + 2 * self.A
        self.first_approval = 1 + 2 * self.A + self.A * self.C
        self.slot_count = 1 + self.A * (2 + self.C + self.N)
        if self.slot_count > 2**32 - 1:
            raise Refused(f"slot_count = {self.slot_count} is above 2^32 - 1")

    def auth(self, a):
        return 1 + a

    def ledger(self, a):
        return self.first_ledger + a

    def statement(self, a, c):
        return self.first_statement + a * self.C + c

    def approval(self, a, n):
        return self.first_approval + a * self.N + n

    def is_auth(self, slot):
        return 1 <= slot <= self.A

    def is_ledger(self, slot):
        return self.first_ledger <= slot < self.first_statement

    def is_approval(self, slot):
        return self.first_approval <= slot < self.slot_count

    def request_of(self, slot):
        """Account and request number of an APPROVAL slot id."""
        return divmod(slot - self.first_approval, self.N)

    def issuer_of(self, a):
        return 1 + a % self.I

    def stored_second(self, ts):
        """2.2: a stored second."""
        return ((ts - self.OPEN_NS) // 1_000_000_000) & U32


# ---------------------------------------------------------------------------------------------------------------------
# Section 3: records
# ---------------------------------------------------------------------------------------------------------------------

NORMAL, ALERT, POISON, TICK, END_OF_STREAM, CHECKPOINT = 0x01, 0x02, 0xEE, 0xFC, 0xFE, 0xFF
LAYOUT = 0xA0
ACCOUNT_OPEN, AUTH_DECIDE, AUTH_RECORD, CLEARING, PAYMENT = 1, 2, 3, 4, 5
CRC_PRESENT = 1
HOST, EDGE = 0xFF, 0

ENVELOPE = struct.Struct("<QQIHBBqQIBBH")   # bytes 0 to 47
AUTH_LEG = struct.Struct("<IIIHH")          # payload bytes 0 to 15
PAYMENT_LEG = struct.Struct("<IH")          # payload bytes 0 to 5
ZERO = bytes(64)
FOUR = bytes(4)


def record_crc(rec):
    """CRC-32/ISO-HDLC with bytes 40 to 43 taken as zero."""
    return zlib.crc32(rec[44:], zlib.crc32(FOUR, zlib.crc32(rec[:40])))


# ---------------------------------------------------------------------------------------------------------------------
# Section 4: slots. One class per kind; FIELDS is the table of the rules, in its order: offset, width, name
# ---------------------------------------------------------------------------------------------------------------------


class World:
    """4.2"""
    KIND = "WORLD"
    FIELDS = [(0, 8, "run_tag"), (8, 8, "last_settle_ns"), (16, 4, "windows_settled"), (20, 4, "days_closed"),
              (24, 4, "ticks_ignored"), (28, 4, "recon_breaks")]
    SIGNED = ()
    LAYOUT = struct.Struct("<QQIIII32x")
    __slots__ = [f[2] for f in FIELDS]

    def __init__(self):
        self.run_tag = self.last_settle_ns = 0
        self.windows_settled = self.days_closed = self.ticks_ignored = self.recon_breaks = 0

    def pack(self):
        return self.LAYOUT.pack(self.run_tag, self.last_settle_ns, self.windows_settled, self.days_closed,
                                self.ticks_ignored, self.recon_breaks)

    @classmethod
    def unpack(cls, raw):
        s = cls()
        (s.run_tag, s.last_settle_ns, s.windows_settled, s.days_closed, s.ticks_ignored,
         s.recon_breaks) = cls.LAYOUT.unpack(raw)
        return s


class Auth:
    """4.3"""
    KIND = "AUTH"
    FIELDS = [(0, 1, "status"), (1, 1, "cycle_day"), (2, 2, "window_base"), (4, 2, "window_next"),
              (8, 8, "open_to_buy"), (16, 8, "decision_log"), (24, 4, "credit_limit"), (28, 4, "holds_window"),
              (40, 2, "request_limit"), (42, 2, "cycle_requests"), (44, 2, "limit_next")]
    SIGNED = ("open_to_buy",)
    LAYOUT = struct.Struct("<BBHH2xqQII8xHHH18x")
    __slots__ = [f[2] for f in FIELDS]

    def __init__(self):
        self.status = self.cycle_day = self.window_base = self.window_next = 0
        self.open_to_buy = self.decision_log = self.credit_limit = self.holds_window = 0
        self.request_limit = self.cycle_requests = self.limit_next = 0

    def log_entry(self, i):
        return self.decision_log >> (4 * i) & 0xF

    def pack(self):
        return self.LAYOUT.pack(self.status, self.cycle_day, self.window_base, self.window_next, self.open_to_buy,
                                self.decision_log, self.credit_limit, self.holds_window, self.request_limit, self.cycle_requests, self.limit_next)

    @classmethod
    def unpack(cls, raw):
        s = cls()
        (s.status, s.cycle_day, s.window_base, s.window_next, s.open_to_buy, s.decision_log, s.credit_limit,
         s.holds_window, s.request_limit, s.cycle_requests, s.limit_next) = cls.LAYOUT.unpack(raw)
        return s


class Ledger:
    """4.4"""
    KIND = "LEDGER"
    FIELDS = [(0, 8, "posted_balance"), (8, 8, "confirmed_holds"), (16, 8, "cycle_purchases"),
              (24, 2, "cycles_closed"), (26, 2, "cycle_purchase_count"), (32, 6, "payments_window"),
              (38, 2, "payment_next"), (48, 8, "cycle_payments"), (56, 1, "past_due"),
              (58, 2, "cycle_late_fee")]
    SIGNED = ("posted_balance", "confirmed_holds", "cycle_purchases", "cycle_payments")
    LAYOUT = struct.Struct("<qqqHH4x6sH8xqBxH4x")
    __slots__ = [f[2] for f in FIELDS]

    def __init__(self):
        self.posted_balance = self.confirmed_holds = self.cycle_purchases = 0
        self.cycles_closed = self.cycle_purchase_count = 0
        self.payments_window = self.payment_next = self.cycle_payments = self.past_due = self.cycle_late_fee = 0

    def pack(self):
        return self.LAYOUT.pack(self.posted_balance, self.confirmed_holds, self.cycle_purchases, self.cycles_closed,
                                self.cycle_purchase_count, self.payments_window.to_bytes(6, "little"),
                                self.payment_next, self.cycle_payments, self.past_due, self.cycle_late_fee)

    @classmethod
    def unpack(cls, raw):
        s = cls()
        (s.posted_balance, s.confirmed_holds, s.cycle_purchases, s.cycles_closed, s.cycle_purchase_count, window,
         s.payment_next, s.cycle_payments, s.past_due, s.cycle_late_fee) = cls.LAYOUT.unpack(raw)
        s.payments_window = int.from_bytes(window, "little")
        return s


class Statement:
    """4.5"""
    KIND = "STATEMENT"
    FIELDS = [(0, 8, "previous_balance"), (8, 8, "purchases"), (16, 8, "new_balance"), (24, 4, "closing_day"),
              (28, 4, "cut_day"), (32, 4, "due_day"), (36, 2, "purchase_count"), (38, 2, "cycle_index"),
              (40, 1, "status"), (41, 1, "flags"), (42, 2, "late_fee"), (44, 4, "minimum_due"), (48, 8, "payments")]
    SIGNED = ("previous_balance", "purchases", "new_balance", "payments")
    LAYOUT = struct.Struct("<qqqIIIHHBBHIq8x")
    __slots__ = [f[2] for f in FIELDS]
    PAST_DUE = 1

    def __init__(self):
        self.previous_balance = self.purchases = self.new_balance = 0
        self.closing_day = self.cut_day = self.due_day = self.purchase_count = self.cycle_index = 0
        self.status = self.flags = self.late_fee = self.minimum_due = self.payments = 0

    def pack(self):
        return self.LAYOUT.pack(self.previous_balance, self.purchases, self.new_balance, self.closing_day,
                                self.cut_day, self.due_day, self.purchase_count, self.cycle_index, self.status,
                                self.flags, self.late_fee, self.minimum_due, self.payments)

    @classmethod
    def unpack(cls, raw):
        s = cls()
        (s.previous_balance, s.purchases, s.new_balance, s.closing_day, s.cut_day, s.due_day, s.purchase_count,
         s.cycle_index, s.status, s.flags, s.late_fee, s.minimum_due, s.payments) = cls.LAYOUT.unpack(raw)
        return s


class Approval:
    """4.6"""
    KIND = "APPROVAL"
    FIELDS = [(0, 1, "legs"), (2, 2, "mcc"), (4, 4, "request_amount"), (8, 4, "request_s"), (12, 4, "merchant"),
              (16, 4, "clearing_amount"), (20, 4, "clearing_s"), (48, 1, "state"), (49, 1, "response"),
              (50, 1, "flags"), (52, 4, "hold"), (56, 4, "posted"), (60, 4, "settled_s")]
    SIGNED = ()
    LAYOUT = struct.Struct("<BxHIIIII24xBBBxIII")
    __slots__ = [f[2] for f in FIELDS]
    REQUESTED, CLEARED_LEG = 1, 2                      # bits of legs
    PENDING, OPEN, CLEARED, DECLINED = 0, 1, 2, 3      # state
    NO_APPROVAL, OVER_CLEARED = 1, 2                   # bits of flags

    def __init__(self):
        self.legs = self.mcc = self.request_amount = self.request_s = self.merchant = 0
        self.clearing_amount = self.clearing_s = 0
        self.state = self.response = self.flags = self.hold = self.posted = self.settled_s = 0

    def pack(self):
        return self.LAYOUT.pack(self.legs, self.mcc, self.request_amount, self.request_s, self.merchant,
                                self.clearing_amount, self.clearing_s, self.state, self.response, self.flags,
                                self.hold, self.posted, self.settled_s)

    @classmethod
    def unpack(cls, raw):
        s = cls()
        (s.legs, s.mcc, s.request_amount, s.request_s, s.merchant, s.clearing_amount, s.clearing_s, s.state,
         s.response, s.flags, s.hold, s.posted, s.settled_s) = cls.LAYOUT.unpack(raw)
        return s


# 5.3 the response codes
APPROVED, DECLINED_FUNDS, DECLINED_NOT_OPEN, DECLINED_NO_ROUTE, UNLOGGED = 1, 2, 3, 4, 15


class Model:
    """The table and what each record does to it.

    A slot no record and no rule has reached reads as zeros and has no object. `window` holds, per account, the request
    numbers whose approval a leg of this window reached: only these, and those the window close gives a response, can
    satisfy a condition of 6.3 that they did not satisfy at the step before, so a step visits no other approval.
    """

    def __init__(self, params):
        self.p = params
        self.world = World()
        self.auths = [Auth() for _ in range(params.A)]
        self.ledgers = [Ledger() for _ in range(params.A)]
        self.statements = {}     # slot id -> Statement
        self.approvals = {}      # slot id -> Approval
        self.window = {}         # account -> set of request numbers reached in this window
        self.last_epoch = 0      # sequence_id of the last accepted CHECKPOINT
        self.ended = False       # an END_OF_STREAM was accepted
        self.dirty = {}          # slot id -> slot object, changed since the last take_dirty

    # -- the event loop's one step -------------------------------------------------------------------------------------

    def push(self, rec):
        """Apply one record. Returns (egress record or None, dead letter or None, True for a barrier)."""
        if self.ended:
            return None, None, False
        env = ENVELOPE.unpack_from(rec)
        reason = self.host_checks(rec, env)
        if reason:
            return None, dead_letter(rec, reason, HOST), False
        status = env[4]
        if status == TICK:
            self.tick(env[1])
            return None, None, False
        if status == CHECKPOINT:
            self.last_epoch = env[0]
            return None, None, True
        if status == END_OF_STREAM:
            self.ended = True
            return None, None, False
        if not self.application_checks(rec, env):
            return None, dead_letter(rec, 11, EDGE), False
        if self.intake(rec, env):
            return egress_record(rec), None, False
        return None, None, False

    # -- 3.3 -----------------------------------------------------------------------------------------------------------

    def host_checks(self, rec, env):
        """The reason of the first host check that fails, or 0."""
        (seq, _ts, domain, category, status, layout, primary, secondary, crc, flags, dlq_op, dlq_reason) = env
        if flags & CRC_PRESENT and record_crc(rec) != crc:
            return 4
        if status == ALERT:
            return 3
        if status == POISON:
            return 1
        if status not in (NORMAL, TICK, END_OF_STREAM, CHECKPOINT):
            return 2
        if flags & 0xFE or dlq_op or dlq_reason or any(rec[48:64]):
            return 5
        if status != NORMAL:
            if layout or domain or category or primary or secondary or any(rec[64:128]):
                return 10
            if status == CHECKPOINT and seq <= self.last_epoch:
                return 9
            return 0
        if not (1 <= layout <= 5 or layout == LAYOUT):
            return 6
        if layout != LAYOUT:
            return 7
        if domain >= self.p.slot_count:
            return 8
        return 0

    # -- 3.4 -----------------------------------------------------------------------------------------------------------

    def application_checks(self, rec, env):
        p = self.p
        _seq, ts, domain, category, _st, _lay, primary, secondary, _crc, flags, _o, _r = env
        if not flags & CRC_PRESENT:                                             # 1
            return False
        if not p.OPEN_NS <= ts < p.END_NS:                                      # 2
            return False
        if not 1 <= primary <= MAX_AMOUNT or secondary != 0:                    # 5
            return False
        if category == ACCOUNT_OPEN:
            return p.is_auth(domain) and 1 <= rec[64] <= 28 and not any(rec[65:128])           # 4, 6, 10
        if category in (AUTH_DECIDE, AUTH_RECORD, CLEARING):
            account_slot, approval_slot = struct.unpack_from("<II", rec, 64)
            if not p.is_auth(account_slot) or not p.is_approval(approval_slot):                # 7
                return False
            if p.request_of(approval_slot)[0] != account_slot - 1:
                return False
            if domain != (account_slot if category == AUTH_DECIDE else approval_slot):         # 4, 8
                return False
            return not any(rec[80:128])                                                        # 10
        if category == 6 and p.R >= 4:
            return p.is_auth(domain) and primary <= 65535 and not any(rec[64:128])
        if category == PAYMENT and p.R >= 2:
            account_slot, number = PAYMENT_LEG.unpack_from(rec, 64)
            if not p.is_ledger(domain):                                                        # 4
                return False
            if account_slot + p.A != domain or number > 65_534:                                # 9
                return False
            return not any(rec[70:128])                                                        # 10
        return False                                                            # 3

    # -- section 5 -----------------------------------------------------------------------------------------------------

    def approval_at(self, slot):
        """The approval at a slot id, made as 64 zero bytes when nothing has reached it yet; it is about to change."""
        v = self.approvals.get(slot)
        if v is None:
            v = self.approvals[slot] = Approval()
        self.dirty[slot] = v
        return v

    def intake(self, rec, env):
        """Apply an accepted data record to its slot. True when the leg is emitted."""
        p = self.p
        ts, domain, category, x = env[1], env[2], env[3], env[6]

        if category == ACCOUNT_OPEN:                                            # 5.1
            a = domain - 1
            u = self.auths[a]
            self.window.setdefault(a, set())
            if u.status == 0:
                u.status = 1
                u.cycle_day = rec[64]
                u.credit_limit = x
                u.open_to_buy += x
                self.dirty[domain] = u
            return False

        if category == 6:
            a = domain - 1
            u = self.auths[a]
            self.window.setdefault(a, set())
            if u.request_limit == 0:
                u.request_limit = x
                self.dirty[domain] = u
            return False

        if category == PAYMENT:                                                 # 5.6
            a = domain - p.first_ledger
            l = self.ledgers[a]
            m = PAYMENT_LEG.unpack_from(rec, 64)[1]
            self.window.setdefault(a, set())
            if m >= l.payment_next:
                l.payments_window += x
                l.payment_next = m + 1
                self.dirty[domain] = l
            return False

        _account_slot, approval_slot, merchant, mcc, issuer = AUTH_LEG.unpack_from(rec, 64)
        a, n = p.request_of(approval_slot)
        reached = self.window.setdefault(a, set())

        if category == AUTH_DECIDE:                                             # 5.2
            u = self.auths[a]
            refused = False
            if p.R >= 4 and u.request_limit:
                self.dirty[domain] = u
                if n < u.limit_next:
                    refused = True
                else:
                    u.limit_next = n + 1
                    if u.cycle_requests < u.request_limit:
                        u.cycle_requests += 1
                    else:
                        refused = True
            i = n - u.window_base
            if i < 0:
                return False
            if i >= LOG_ENTRIES:
                u.window_next = max(u.window_next, n + 1)
                self.dirty[domain] = u
                return False
            if u.log_entry(i) != 0:
                return False
            if issuer != p.issuer_of(a):                                        # 5.3
                code = DECLINED_NO_ROUTE
            elif u.status != 1:
                code = DECLINED_NOT_OPEN
            elif refused:
                code = 5
            elif x > u.open_to_buy - u.holds_window:
                code = DECLINED_FUNDS
            else:
                code = APPROVED
            u.decision_log |= code << (4 * i)
            u.window_next = max(u.window_next, n + 1)
            if code == APPROVED:
                u.holds_window += x
            self.dirty[domain] = u
            return code == APPROVED

        reached.add(n)
        if category == AUTH_RECORD:                                             # 5.4
            v = self.approval_at(approval_slot)
            if not v.legs & Approval.REQUESTED:
                v.legs |= Approval.REQUESTED
                v.mcc = mcc
                v.request_amount = x
                v.request_s = p.stored_second(ts)
                v.merchant = merchant
            return False

        v = self.approval_at(approval_slot)                                     # 5.5, CLEARING
        if not v.legs & Approval.CLEARED_LEG:
            v.legs |= Approval.CLEARED_LEG
            v.clearing_amount = x
            v.clearing_s = p.stored_second(ts)
        return False

    # -- section 6 -----------------------------------------------------------------------------------------------------

    def tick(self, S):
        """6.1"""
        p, w = self.p, self.world
        self.dirty[0] = w
        w.run_tag = p.RUN_TAG
        if not (p.START_NS <= S <= p.END_NS and S > w.last_settle_ns):
            w.ticks_ignored = (w.ticks_ignored + 1) & U32
            return

        # Accounts no leg has reached since the last step have an empty log, no waiting payment and no approval to
        # move: steps 1 and 3 leave them as they are.
        reached = sorted(self.window.items())
        self.window = {}
        for a, numbers in reached:
            self.window_close(a, numbers)
            self.settle_approvals(a, sorted(numbers), p.stored_second(S))
            if p.R >= 2:
                self.credit_payments(a)

        charged = set()                                                         # 6.6, accounts charged by this step
        before = w.last_settle_ns if w.last_settle_ns != 0 else p.START_NS      # 6.4, closed days
        for d in range(before // DAY_NS, S // DAY_NS):
            if p.R >= 2:
                charged |= self.due_tests(d)
            self.cycle_closes(d, S // DAY_NS)
            w.days_closed += 1

        for a in charged.union(a for a, _ in reached):
            u, l = self.auths[a], self.ledgers[a]
            u.open_to_buy = u.credit_limit - l.posted_balance - l.confirmed_holds
            self.dirty[p.auth(a)] = u

        w.last_settle_ns = S
        w.windows_settled = (w.windows_settled + 1) & U32

    def window_close(self, a, numbers):
        """6.2. Adds to `numbers` the requests that get a response, because 6.3 must look at them."""
        p, u = self.p, self.auths[a]
        B, X = u.window_base, u.window_next
        for n in range(B, X):
            code = u.log_entry(n - B) if n - B < LOG_ENTRIES else 0
            self.approval_at(p.approval(a, n)).response = code if code != 0 else UNLOGGED
            numbers.add(n)
        total = 0
        for i in range(LOG_ENTRIES):
            if u.log_entry(i) == APPROVED and B + i < p.N:
                v = self.approvals.get(p.approval(a, B + i))
                if v is not None and v.legs & Approval.REQUESTED:
                    total += v.request_amount
        if total != u.holds_window:
            self.world.recon_breaks += 1
        u.decision_log = 0
        u.holds_window = 0
        u.window_base = X
        self.dirty[p.auth(a)] = u

    def settle_approvals(self, a, numbers, now_s):
        """6.3"""
        p, l = self.p, self.ledgers[a]
        for n in numbers:
            v = self.approval_at(p.approval(a, n))

            # Confirm
            if v.state == Approval.PENDING and v.legs & Approval.REQUESTED and v.response != 0:
                if v.response == APPROVED:
                    v.state = Approval.OPEN
                    v.hold = v.request_amount
                    l.confirmed_holds += v.hold
                else:
                    v.state = Approval.DECLINED
                v.settled_s = now_s
                self.dirty[p.ledger(a)] = l

            # Post
            if v.legs & Approval.CLEARED_LEG and v.posted == 0:
                k = v.clearing_amount
                if v.state == Approval.OPEN:
                    l.confirmed_holds -= v.hold
                    v.hold = 0
                    if k > v.request_amount:
                        v.flags = Approval.OVER_CLEARED
                    v.state = Approval.CLEARED
                elif v.state == Approval.PENDING:
                    v.flags = Approval.NO_APPROVAL
                    v.state = Approval.CLEARED
                elif v.state == Approval.DECLINED:
                    v.flags = Approval.NO_APPROVAL
                v.posted = k
                l.posted_balance += k
                l.cycle_purchases += k
                l.cycle_purchase_count += 1
                v.settled_s = now_s
                self.dirty[p.ledger(a)] = l

    def credit_payments(self, a):
        """6.5, Credit"""
        l = self.ledgers[a]
        k = l.payments_window
        l.posted_balance -= k
        l.cycle_payments += k
        l.payments_window = 0
        self.dirty[self.p.ledger(a)] = l

    def due_tests(self, d):
        """6.5, Due test, for closed day d. Returns the accounts charged a late fee."""
        p = self.p
        charged = set()
        for a, l in enumerate(self.ledgers):
            if l.cycles_closed >= 1:
                z = self.statements[p.statement(a, l.cycles_closed - 1)]
                if z.due_day == d and l.cycle_payments < z.minimum_due:
                    l.past_due = 1
                    self.dirty[p.ledger(a)] = l
                    if p.R >= 3:
                        fee = self.late_fee(a, l.cycles_closed, z)
                        l.cycle_late_fee = fee
                        l.posted_balance += fee
                        charged.add(a)
        return charged

    def late_fee(self, a, v, z):
        """6.6, How much: v is the current cycle, z the statement that failed"""
        p = self.p
        amount = p.LATE_FEE_FIRST
        for j in range(max(0, v - 6), v):
            if self.statements[p.statement(a, j)].late_fee != 0:
                amount = p.LATE_FEE_REPEAT
        return min(amount, z.minimum_due)

    def fees_year_to_date(self, a, c):
        """6.6, Year-to-date total of fees of the cut statement(a, c)"""
        cut = [self.statements[self.p.statement(a, j)] for j in range(c + 1)]
        year = civil(cut[c].closing_day).year
        return sum(z.late_fee for z in cut if civil(z.closing_day).year == year)

    def cycle_closes(self, d, cut_day):
        """6.4, Cycle close, for closed day d"""
        p, day = self.p, dom(d)
        for a, u in enumerate(self.auths):
            l = self.ledgers[a]
            if not (u.status == 1 and u.cycle_day == day and l.cycles_closed < p.C):
                continue
            c = l.cycles_closed
            z = Statement()
            z.previous_balance = self.statements[p.statement(a, c - 1)].new_balance if c > 0 else 0
            z.purchases = l.cycle_purchases
            z.purchase_count = l.cycle_purchase_count
            z.new_balance = l.posted_balance
            z.closing_day = d
            z.cut_day = cut_day
            z.due_day = due_day(u.cycle_day, cut_day)
            z.cycle_index = c
            z.status = 1
            l.cycle_purchases = 0
            l.cycle_purchase_count = 0
            l.cycles_closed = c + 1
            if p.R >= 4:
                u.cycle_requests = 0
                self.dirty[p.auth(a)] = u
            if p.R >= 3:
                z.late_fee = l.cycle_late_fee
                l.cycle_late_fee = 0
            if p.R >= 2:
                z.payments = l.cycle_payments
                z.minimum_due = minimum_payment(z.new_balance, z.late_fee)
                z.flags = Statement.PAST_DUE if l.past_due == 1 else 0
                l.cycle_payments = 0
                l.past_due = 0
            slot = p.statement(a, c)
            self.statements[slot] = z
            self.dirty[slot] = z
            self.dirty[p.ledger(a)] = l

    # -- reading the table ---------------------------------------------------------------------------------------------

    def write_changes(self, table):
        """Bring `table`, slot_count x 64 bytes, up to date."""
        for slot, obj in self.dirty.items():
            table[64 * slot:64 * slot + 64] = obj.pack()
        self.dirty = {}


def due_day(cycle_day, cut_day):
    """6.4, Due date"""
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    u = cut_day + 21
    while dom(u) != e:
        u += 1
    return u


def minimum_payment(b, f=0):
    """6.5, Minimum payment, for a balance b and a late fee f"""
    if b <= 0:
        return 0
    return min(b, MAX_AMOUNT, max(2_500, b // 100 + f))


# ---------------------------------------------------------------------------------------------------------------------
# 3.5: output records
# ---------------------------------------------------------------------------------------------------------------------


def dead_letter(rec, reason, op_index):
    return rec[:45] + bytes([op_index]) + reason.to_bytes(2, "little") + rec[48:]


def egress_record(rec):
    out = rec[:22] + bytes([ALERT]) + rec[23:]
    return out[:40] + record_crc(out).to_bytes(4, "little") + out[44:]


# ---------------------------------------------------------------------------------------------------------------------
# The export (state-design 4 and 7) and the digest (proof-design 4)
# ---------------------------------------------------------------------------------------------------------------------

PROFILE = 0x8020
CHUNK = 65_536
# magic, layout_version, header_size, slot_size, profile_id, chunk_size, chunk_count, slot_count, epoch_id, the ingress,
# egress and dead-letter cursors, state_root, barrier_timestamp_ns, slab_write_offset, 12 reserved bytes. The text names
# the fields and fixes the last 24 bytes; this order gives the header CRC of state-design 11 (FORKS F2).
HEADER = struct.Struct("<8sHHHHIIQQQQQ32sQQ12x")


def pad_page(length):
    return bytes(-length % 4096)


def header_bytes(slot_count, chunk_count, profile, epoch, ingress, egress, dlq, barrier_ns, root):
    head = HEADER.pack(b"NCRKSVPT", 1, 128, 64, profile, CHUNK, chunk_count, slot_count, epoch, ingress, egress, dlq,
                       root, barrier_ns, 0)
    return head + zlib.crc32(head).to_bytes(4, "little")


def export_image(table, slot_count, epoch, ingress, egress, dlq, barrier_ns):
    """The parts of an export, in order."""
    view = memoryview(table)
    leaves = b"".join(hashlib.sha256(b"\0" + view[i:i + CHUNK]).digest() for i in range(0, len(table), CHUNK))
    root = hashlib.sha256(b"\1" + leaves).digest()
    head = header_bytes(slot_count, len(leaves) // 32, PROFILE, epoch, ingress, egress, dlq, barrier_ns, root)
    return [head, bytes(4096 - len(head)), view, pad_page(len(table)), leaves, pad_page(len(leaves))]


def digest(egress, dlq, export_parts):
    h = hashlib.sha256(b"nanocrick card-year digest 1\n")
    for parts in ([egress], [dlq], export_parts):
        h.update(sum(len(x) for x in parts).to_bytes(8, "little"))
        for x in parts:
            h.update(x)
    return h.hexdigest()


# ---------------------------------------------------------------------------------------------------------------------
# The program
# ---------------------------------------------------------------------------------------------------------------------


def read_params(manifest):
    """The run parameters of a manifest (world-design 6.1)."""
    head, mark, value = manifest.rpartition(b"\nidentity = ")
    if mark and value.count(b"\n") <= 1 and value.find(b"\n") in (-1, len(value) - 1):       # FORKS-v3 G5
        manifest = head + b"\n"
        if value.strip().decode("ascii") != hashlib.sha256(manifest).hexdigest():
            raise Refused("the manifest's identity line does not fit the bytes before it")
    m = dict(line.split(" = ", 1) for line in manifest.decode("ascii").splitlines())
    day = lambda text: datetime.date.fromisoformat(text).toordinal() - EPOCH
    start, end = day(m["start_date"]), day(m["end_date"])
    tag = int.from_bytes(hashlib.sha256(manifest).digest()[:8], "little") or 1      # FORKS F1
    R = int(m["rules_version"])
    fee = lambda name: int(m[name]) if R >= 3 and name in m else None                      # FORKS-v3 G1, G3
    return Params(int(m["accounts"]), start, end - start + 1, int(m["approvals_per_account"]), int(m["issuers"]),
                  R, tag, fee("late_fee_first"), fee("late_fee_repeat"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("run_dir")
    ap.add_argument("--out", required=True)
    ap.add_argument("--epochs", default="last")
    args = ap.parse_args()
    with open(os.path.join(args.run_dir, "ingress.manifest"), "rb") as f:
        manifest = f.read()
    try:
        p = read_params(manifest)
    except Refused as e:
        print(f"refused: {e}", file=sys.stderr)
        return 64
    with open(os.path.join(args.run_dir, "ingress.bin"), "rb") as f:
        data = f.read()
    wanted = None if args.epochs in ("last", "all") else {int(e) for e in args.epochs.split(",")}
    os.makedirs(args.out, exist_ok=True)

    model = Model(p)
    table = bytearray(64 * p.slot_count)      # as of the last barrier
    egress, dlq, barrier = [], [], None
    exports = []

    def write_export():
        parts = export_image(table, p.slot_count, *barrier)
        name = f"export-{barrier[0]}.bin"
        h = hashlib.sha256()
        with open(os.path.join(args.out, name), "wb") as f:
            for x in parts:
                f.write(x)
                h.update(x)
        exports.append((name, h.hexdigest()))
        return parts

    whole = len(data) // 128
    for i in range(whole):
        rec = data[128 * i:128 * i + 128]
        out, dead, is_barrier = model.push(rec)
        if out is not None:
            egress.append(out)
        elif dead is not None:
            dlq.append(dead)
        elif is_barrier:
            model.write_changes(table)
            barrier = (model.last_epoch, i + 1, len(egress), len(dlq), int.from_bytes(rec[8:16], "little"))
            if args.epochs == "all" or wanted is not None and barrier[0] in wanted:
                write_export()
        elif model.ended:
            break

    egress, dlq = b"".join(egress), b"".join(dlq)
    for name, content in (("egress.bin", egress), ("dlq.bin", dlq)):
        with open(os.path.join(args.out, name), "wb") as f:
            f.write(content)
        print(f"{name:<18} {len(content) // 128:>8} records  {hashlib.sha256(content).hexdigest()}")
    parts = None
    if barrier is not None:
        if args.epochs == "last":
            parts = write_export()
        else:
            parts = export_image(table, p.slot_count, *barrier)
    for name, h in exports:
        print(f"{name:<18} {'':>16}  {h}")
    if parts is None:
        print("no accepted CHECKPOINT: no export, no digest")
    else:
        print(f"digest     {digest(egress, dlq, parts)}")
    if len(data) % 128 and not model.ended:
        print(f"the input ends in {len(data) % 128} bytes that are no record", file=sys.stderr)
        return 65
    return 0


if __name__ == "__main__":
    sys.exit(main())
