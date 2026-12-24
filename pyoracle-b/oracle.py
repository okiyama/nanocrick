#!/usr/bin/env python3
"""Model B of the card year: a table-driven model of `rules-design.md`, versions 1, 2 and 3.

    oracle.py RUN_DIR --out OUT_DIR [--epochs last|all|LIST] [--full-scan]

Reads RUN_DIR/ingress.manifest and RUN_DIR/ingress.bin and nothing else.

The state is one bytearray of 64-byte slots. Every field is a triple (offset, width, signed) in one of the
layout tables below, and every rule is a function over byte offsets into that table. Settlement is a list of
passes over the table. "RD" is rules-design.md, "RS" rules-specs.md. Integers only.

--full-scan makes settlement visit every account and every approval at every step, as RD section 6 is written.
Without it a step visits the slots that a leg or a window close has touched since the last one, which RD section 8
allows because the others would not change. Both must give the same bytes.
"""
import datetime
import hashlib
import os
import sys
import zlib

# ---------------------------------------------------------------------------------------------- layout tables

U8, U16, U32, U48, U64, I64 = (1, False), (2, False), (4, False), (6, False), (8, False), (8, True)


def layout(**fields):
    """name=(offset, type) -> name: (offset, width, signed); refuses overlap."""
    out, used = {}, set()
    for name, (off, (width, signed)) in fields.items():
        span = set(range(off, off + width))
        assert not span & used, name
        used |= span
        out[name] = (off, width, signed)
    return out


RECORD = layout(                                                                                      # RD 3.1
    sequence_id=(0, U64), timestamp_ns=(8, U64), domain_id=(16, U32), category_code=(20, U16),
    status_flag=(22, U8), layout_id=(23, U8), primary_value=(24, I64), secondary_value=(32, U64),
    record_crc32=(40, U32), record_flags=(44, U8), dlq_op_index=(45, U8), dlq_reason=(46, U16))
SCRATCH = (48, 64)
PAYLOAD = (64, 128)
P_OPEN = layout(cycle_day=(64, U8))                                                                   # RD 3.2
P_LEG = layout(account_slot=(64, U32), approval_slot=(68, U32), merchant=(72, U32), mcc=(76, U16),
               issuer=(78, U16))
P_PAY = layout(account_slot=(64, U32), payment_number=(68, U16))

WORLD = layout(                                                                                       # RD 4.2
    run_tag=(0, U64), last_settle_ns=(8, U64), windows_settled=(16, U32), days_closed=(20, U32),
    ticks_ignored=(24, U32), recon_breaks=(28, U32))
AUTH = layout(                                                                                        # RD 4.3
    status=(0, U8), cycle_day=(1, U8), window_base=(2, U16), window_next=(4, U16), open_to_buy=(8, I64),
    decision_log=(16, U64), credit_limit=(24, U32), holds_window=(28, U32))
LEDGER = layout(                                                                                      # RD 4.4
    posted_balance=(0, I64), confirmed_holds=(8, I64), cycle_purchases=(16, I64), cycles_closed=(24, U16),
    cycle_purchase_count=(26, U16), payments_window=(32, U48), payment_next=(38, U16),
    cycle_payments=(48, I64), past_due=(56, U8), cycle_late_fee=(58, U16))
STATEMENT = layout(                                                                                   # RD 4.5
    previous_balance=(0, I64), purchases=(8, I64), new_balance=(16, I64), closing_day=(24, U32),
    cut_day=(28, U32), due_day=(32, U32), purchase_count=(36, U16), cycle_index=(38, U16), status=(40, U8),
    flags=(41, U8), late_fee=(42, U16), minimum_due=(44, U32), payments=(48, I64))
APPROVAL = layout(                                                                                    # RD 4.6
    legs=(0, U8), mcc=(2, U16), request_amount=(4, U32), request_s=(8, U32), merchant=(12, U32),
    clearing_amount=(16, U32), clearing_s=(20, U32), state=(48, U8), response=(49, U8), flags=(50, U8),
    hold=(52, U32), posted=(56, U32), settled_s=(60, U32))
VERSION2 = {'LEDGER': ('payments_window', 'payment_next', 'cycle_payments', 'past_due'),
            'STATEMENT': ('flags', 'minimum_due', 'payments')}
VERSION3 = {'LEDGER': ('cycle_late_fee',), 'STATEMENT': ('late_fee',)}
SLOT = 64
REC = 128


def rd(buf, base, field):
    off, width, signed = field
    off += base
    return int.from_bytes(buf[off:off + width], 'little', signed=signed)


def wr(buf, base, field, value):
    """Store with two's-complement wrapping at the width of the field (RS WIRE-021)."""
    off, width, _ = field
    off += base
    buf[off:off + width] = (value & ((1 << (8 * width)) - 1)).to_bytes(width, 'little')


def add(buf, base, field, delta):
    wr(buf, base, field, rd(buf, base, field) + delta)


# ------------------------------------------------------------------------------------------------- constants

DAY_NS = 86_400_000_000_000
SECOND_NS = 1_000_000_000
MAX_AMOUNT = 99_999_999
LOG_ENTRIES = 16
MINIMUM_FLOOR = 2_500
LATE_FEE_FIRST, LATE_FEE_REPEAT = 3_000, 4_100                                        # defaults, RD 2.1
LOOK_BACK = 6                                                                                         # RD 6.6
OUR_LAYOUT = 0xA0
PROFILE = 0x8020                                                                       # card-year-design section 4

NORMAL, ALERT, POISON, TICK, END, CHECKPOINT = 0x01, 0x02, 0xEE, 0xFC, 0xFE, 0xFF
ACCOUNT_OPEN, AUTH_DECIDE, AUTH_RECORD, CLEARING, PAYMENT = 1, 2, 3, 4, 5
APPROVED, NO_FUNDS, NOT_OPEN, NO_ROUTE, UNLOGGED = 1, 2, 3, 4, 15
PENDING, OPEN, CLEARED, DECLINED = 0, 1, 2, 3
LEG_RECORD, LEG_CLEARING = 1, 2
NO_APPROVAL, OVER_CLEARED = 1, 2


def day_of_month(epoch_day):
    return datetime.date.fromordinal(719_163 + epoch_day).day


def record_crc(rec):
    return zlib.crc32(rec[44:128], zlib.crc32(b'\0\0\0\0', zlib.crc32(rec[0:40])))


class Refused(Exception):
    pass


# ------------------------------------------------------------------------------------------------- the model

class Model:
    def __init__(self, accounts, start_day, days, approvals, issuers, version, run_tag, full_scan=False,
                 late_fee_first=LATE_FEE_FIRST, late_fee_repeat=LATE_FEE_REPEAT):
        for name, value, low, high in (('A', accounts, 1, 2**32), ('START_DAY', start_day, 1, 60_000),
                                       ('DAYS', days, 1, 3_660), ('N', approvals, 1, 65_535),
                                       ('I', issuers, 1, 65_535), ('R', version, 1, 3),
                                       ('RUN_TAG', run_tag, 1, 2**64 - 1)):
            if not low <= value <= high:
                raise Refused(f'{name} = {value} is not in {low} ..= {high}')
        if version >= 3:                                                         # RS WIRE-141, WIRE-142, WIRE-144
            for name, value in (('LATE_FEE_FIRST', late_fee_first), ('LATE_FEE_REPEAT', late_fee_repeat)):
                if not 0 <= value <= 65_535:
                    raise Refused(f'{name} = {value} is not in 0 ..= 65535')
        self.fees = (late_fee_first, late_fee_repeat)
        self.A, self.N, self.I, self.R, self.run_tag = accounts, approvals, issuers, version, run_tag
        self.start_day, self.end_day = start_day, start_day + days
        months = {datetime.date.fromordinal(719_163 + d).timetuple()[:2] for d in range(start_day, self.end_day)}
        self.C = len(months)
        self.slot_count = 1 + accounts * (2 + self.C + approvals)
        if self.slot_count > 2**32 - 1:
            raise Refused(f'slot_count = {self.slot_count} is above 2^32 - 1')
        self.start_ns, self.end_ns = start_day * DAY_NS, self.end_day * DAY_NS
        self.open_ns = self.start_ns - DAY_NS
        # first slot id of each kind (RD 2.4)
        self.auth0, self.ledger0 = 1, 1 + accounts
        self.statement0 = 1 + 2 * accounts
        self.approval0 = self.statement0 + accounts * self.C
        self.table = bytearray(self.slot_count * SLOT)
        self.full = full_scan
        self.touched_accounts, self.touched_approvals = set(), set()
        self.last_epoch = 0
        self.ended = False
        self.effects = {ACCOUNT_OPEN: self.account_open, AUTH_DECIDE: self.auth_decide,
                        AUTH_RECORD: self.auth_record, CLEARING: self.clearing, PAYMENT: self.payment}

    # byte offsets of slots
    def auth(self, a):
        return (self.auth0 + a) * SLOT

    def ledger(self, a):
        return (self.ledger0 + a) * SLOT

    def statement(self, a, c):
        assert 0 <= c < self.C
        return (self.statement0 + a * self.C + c) * SLOT

    def approval(self, a, n):
        assert 0 <= n < self.N
        return (self.approval0 + a * self.N + n) * SLOT

    def kind_of(self, slot):
        for first, kind in ((self.approval0, 'APPROVAL'), (self.statement0, 'STATEMENT'),
                            (self.ledger0, 'LEDGER'), (self.auth0, 'AUTH')):
            if slot >= first:
                return kind
        return 'WORLD'

    def stored_second(self, ts):
        return (ts - self.open_ns) // SECOND_NS                              # never negative: ts >= OPEN_NS

    # ------------------------------------------------------------------ acceptance: RD 3.3, then RD 3.4
    def host_check(self, rec):
        flags = rec[44]
        if flags & 1 and record_crc(rec) != rd(rec, 0, RECORD['record_crc32']):
            return 4
        status = rec[22]
        if status == ALERT:
            return 3
        if status == POISON:
            return 1
        if status not in (NORMAL, TICK, END, CHECKPOINT):
            return 2
        if flags & 0xFE or any(rec[45:64]):                                  # op index, reason and scratch
            return 5
        if status != NORMAL:
            if any(rec[16:22]) or any(rec[23:40]) or any(rec[64:128]):       # all but the status byte
                return 10
            if status == CHECKPOINT and rd(rec, 0, RECORD['sequence_id']) <= self.last_epoch:
                return 9
            return 0
        layout_id = rec[23]
        if layout_id != OUR_LAYOUT:
            return 7 if 1 <= layout_id <= 5 else 6
        if rd(rec, 0, RECORD['domain_id']) >= self.slot_count:
            return 8
        return 0

    def application_check(self, rec):
        """True when the leg is accepted (RD 3.4, tests 1 to 10)."""
        if not rec[44] & 1:
            return False
        if not self.open_ns <= rd(rec, 0, RECORD['timestamp_ns']) < self.end_ns:
            return False
        if not 1 <= rd(rec, 0, RECORD['primary_value']) <= MAX_AMOUNT:
            return False
        if rd(rec, 0, RECORD['secondary_value']) != 0:
            return False
        kind, slot = rd(rec, 0, RECORD['category_code']), rd(rec, 0, RECORD['domain_id'])
        if kind == ACCOUNT_OPEN:
            return (self.auth0 <= slot < self.ledger0 and 1 <= rd(rec, 0, P_OPEN['cycle_day']) <= 28
                    and not any(rec[65:128]))
        if kind in (AUTH_DECIDE, AUTH_RECORD, CLEARING):
            account_slot, approval_slot = rd(rec, 0, P_LEG['account_slot']), rd(rec, 0, P_LEG['approval_slot'])
            if not self.auth0 <= account_slot < self.ledger0:
                return False
            if not self.approval0 <= approval_slot < self.slot_count:
                return False
            if (approval_slot - self.approval0) // self.N != account_slot - self.auth0:
                return False
            if slot != (account_slot if kind == AUTH_DECIDE else approval_slot):
                return False
            return not any(rec[80:128])
        if kind == PAYMENT and self.R >= 2:
            return (self.ledger0 <= slot < self.statement0
                    and rd(rec, 0, P_PAY['account_slot']) + self.A == slot
                    and rd(rec, 0, P_PAY['payment_number']) <= 65_534 and not any(rec[70:128]))
        return False

    # ------------------------------------------------------------------------------------ intake: RD 5
    # Each returns True when the leg is emitted to egress.
    def account_open(self, rec):
        t, s = self.table, rd(rec, 0, RECORD['domain_id']) * SLOT
        if rd(t, s, AUTH['status']) == 0:
            limit = rd(rec, 0, RECORD['primary_value'])
            wr(t, s, AUTH['status'], 1)
            wr(t, s, AUTH['cycle_day'], rd(rec, 0, P_OPEN['cycle_day']))
            wr(t, s, AUTH['credit_limit'], limit)
            add(t, s, AUTH['open_to_buy'], limit)
            self.touched_accounts.add(s // SLOT - self.auth0)
        return False

    def auth_decide(self, rec):
        t, s = self.table, rd(rec, 0, RECORD['domain_id']) * SLOT
        a, n = divmod(rd(rec, 0, P_LEG['approval_slot']) - self.approval0, self.N)
        i = n - rd(t, s, AUTH['window_base'])
        if i < 0:
            return False
        self.touched_accounts.add(a)
        nxt = max(rd(t, s, AUTH['window_next']), n + 1)
        if i >= LOG_ENTRIES:
            wr(t, s, AUTH['window_next'], nxt)
            return False
        log = rd(t, s, AUTH['decision_log'])
        if log >> (4 * i) & 15:
            return False
        x, held = rd(rec, 0, RECORD['primary_value']), rd(t, s, AUTH['holds_window'])
        if rd(rec, 0, P_LEG['issuer']) != 1 + a % self.I:                                        # RD 5.3
            code = NO_ROUTE
        elif rd(t, s, AUTH['status']) != 1:
            code = NOT_OPEN
        elif x > rd(t, s, AUTH['open_to_buy']) - held:
            code = NO_FUNDS
        else:
            code = APPROVED
            wr(t, s, AUTH['holds_window'], held + x)
        wr(t, s, AUTH['decision_log'], log | code << (4 * i))
        wr(t, s, AUTH['window_next'], nxt)
        return code == APPROVED

    def approval_leg(self, rec, bit, fields):
        """The common half of RD 5.4 and 5.5: the first leg of its kind is recorded, any other has no effect."""
        t, slot = self.table, rd(rec, 0, RECORD['domain_id'])
        s = slot * SLOT
        legs = rd(t, s, APPROVAL['legs'])
        if not legs & bit:
            wr(t, s, APPROVAL['legs'], legs | bit)
            for name, value in fields:
                wr(t, s, APPROVAL[name], value)
            self.touched_approvals.add(slot)
        return False

    def auth_record(self, rec):
        return self.approval_leg(rec, LEG_RECORD, (
            ('mcc', rd(rec, 0, P_LEG['mcc'])), ('request_amount', rd(rec, 0, RECORD['primary_value'])),
            ('request_s', self.stored_second(rd(rec, 0, RECORD['timestamp_ns']))),
            ('merchant', rd(rec, 0, P_LEG['merchant']))))

    def clearing(self, rec):
        return self.approval_leg(rec, LEG_CLEARING, (
            ('clearing_amount', rd(rec, 0, RECORD['primary_value'])),
            ('clearing_s', self.stored_second(rd(rec, 0, RECORD['timestamp_ns'])))))

    def payment(self, rec):                                                                     # RD 5.6
        t, s, m = self.table, rd(rec, 0, RECORD['domain_id']) * SLOT, rd(rec, 0, P_PAY['payment_number'])
        if m >= rd(t, s, LEDGER['payment_next']):
            add(t, s, LEDGER['payments_window'], rd(rec, 0, RECORD['primary_value']))
            wr(t, s, LEDGER['payment_next'], m + 1)
            self.touched_accounts.add(s // SLOT - self.ledger0)
        return False

    # -------------------------------------------------------------------------------- settlement: RD 6
    def tick(self, S):
        t = self.table
        wr(t, 0, WORLD['run_tag'], self.run_tag)
        last = rd(t, 0, WORLD['last_settle_ns'])
        if not (self.start_ns <= S <= self.end_ns and S > last):
            add(t, 0, WORLD['ticks_ignored'], 1)
            return
        if self.full:
            accounts, approvals = range(self.A), range(self.approval0, self.slot_count)
        else:
            accounts, approvals = sorted(self.touched_accounts), self.touched_approvals
        self.pass_window_close(accounts)                     # adds the approvals it gives a response
        if not self.full:
            approvals = sorted(approvals)
            accounts = sorted(self.touched_accounts.union(
                (h - self.approval0) // self.N for h in approvals))
        self.pass_approvals(approvals, self.stored_second(S))
        if self.R >= 2:
            self.pass_payments(accounts)
        first, end = (last or self.start_ns) // DAY_NS, S // DAY_NS                              # RD 6.4
        charged = set()
        for d in range(first, end):
            if self.R >= 2:
                failed = self.pass_due_tests(d)
                if self.R >= 3:
                    self.pass_late_fees(failed)
                    charged.update(failed)
            self.pass_cycle_closes(d, end)
        add(t, 0, WORLD['days_closed'], end - first)
        self.pass_open_to_buy(charged.union(accounts))
        wr(t, 0, WORLD['last_settle_ns'], S)
        add(t, 0, WORLD['windows_settled'], 1)
        self.touched_accounts, self.touched_approvals = set(), set()

    def pass_window_close(self, accounts):                                                      # RD 6.2
        t = self.table
        for a in accounts:
            s = self.auth(a)
            base, nxt = rd(t, s, AUTH['window_base']), rd(t, s, AUTH['window_next'])
            log, held = rd(t, s, AUTH['decision_log']), rd(t, s, AUTH['holds_window'])
            for n in range(base, nxt):
                code = log >> (4 * (n - base)) & 15 if n - base < LOG_ENTRIES else 0
                h = self.approval(a, n)
                wr(t, h, APPROVAL['response'], code or UNLOGGED)
                self.touched_approvals.add(h // SLOT)
            total = 0
            for i in range(LOG_ENTRIES):
                if log >> (4 * i) & 15 == APPROVED and base + i < self.N:
                    h = self.approval(a, base + i)
                    if rd(t, h, APPROVAL['legs']) & LEG_RECORD:
                        total += rd(t, h, APPROVAL['request_amount'])
            if total != held:
                add(t, 0, WORLD['recon_breaks'], 1)
            wr(t, s, AUTH['decision_log'], 0)
            wr(t, s, AUTH['holds_window'], 0)
            wr(t, s, AUTH['window_base'], nxt)

    def pass_approvals(self, slots, now_s):                                                     # RD 6.3
        t = self.table
        for h in slots:
            s = h * SLOT
            book = self.ledger((h - self.approval0) // self.N)
            legs, state = rd(t, s, APPROVAL['legs']), rd(t, s, APPROVAL['state'])
            response = rd(t, s, APPROVAL['response'])
            applied = False
            if state == PENDING and legs & LEG_RECORD and response != 0:                        # confirm
                if response == APPROVED:
                    amount = rd(t, s, APPROVAL['request_amount'])
                    state = OPEN
                    wr(t, s, APPROVAL['hold'], amount)
                    add(t, book, LEDGER['confirmed_holds'], amount)
                else:
                    state = DECLINED
                wr(t, s, APPROVAL['state'], state)
                applied = True
            if legs & LEG_CLEARING and rd(t, s, APPROVAL['posted']) == 0:                       # post
                k, flags = rd(t, s, APPROVAL['clearing_amount']), NO_APPROVAL
                if state == OPEN:
                    flags = OVER_CLEARED if k > rd(t, s, APPROVAL['request_amount']) else 0
                    add(t, book, LEDGER['confirmed_holds'], -rd(t, s, APPROVAL['hold']))
                    wr(t, s, APPROVAL['hold'], 0)
                assert state != CLEARED
                wr(t, s, APPROVAL['flags'], flags)
                wr(t, s, APPROVAL['state'], DECLINED if state == DECLINED else CLEARED)
                wr(t, s, APPROVAL['posted'], k)
                add(t, book, LEDGER['posted_balance'], k)
                add(t, book, LEDGER['cycle_purchases'], k)
                add(t, book, LEDGER['cycle_purchase_count'], 1)
                applied = True
            if applied:
                wr(t, s, APPROVAL['settled_s'], now_s)

    def pass_payments(self, accounts):                                                   # RD 6.5, credit
        t = self.table
        for a in accounts:
            book = self.ledger(a)
            k = rd(t, book, LEDGER['payments_window'])
            add(t, book, LEDGER['posted_balance'], -k)
            add(t, book, LEDGER['cycle_payments'], k)
            wr(t, book, LEDGER['payments_window'], 0)

    def pass_due_tests(self, d):                                                       # RD 6.5, due test
        t, failed = self.table, []
        for a in range(self.A):
            book = self.ledger(a)
            closed = rd(t, book, LEDGER['cycles_closed'])
            if closed == 0:
                continue
            z = self.statement(a, closed - 1)
            if (rd(t, z, STATEMENT['due_day']) == d
                    and rd(t, book, LEDGER['cycle_payments']) < rd(t, z, STATEMENT['minimum_due'])):
                wr(t, book, LEDGER['past_due'], 1)
                failed.append(a)
        return failed

    def pass_late_fees(self, failed):                                                           # RD 6.6
        t = self.table
        for a in failed:
            book = self.ledger(a)
            v = rd(t, book, LEDGER['cycles_closed'])
            earlier = any(rd(t, self.statement(a, j), STATEMENT['late_fee'])
                          for j in range(max(0, v - LOOK_BACK), v))
            fee = min(self.fees[earlier], rd(t, self.statement(a, v - 1), STATEMENT['minimum_due']))
            wr(t, book, LEDGER['cycle_late_fee'], fee)
            add(t, book, LEDGER['posted_balance'], fee)

    def year_to_date(self, a, c):                                              # RD 6.6, derived and never stored
        field = lambda j, name: rd(self.table, self.statement(a, j), STATEMENT[name])
        year = lambda j: datetime.date.fromordinal(719_163 + field(j, 'closing_day')).year
        return sum(field(j, 'late_fee') for j in range(c + 1) if year(j) == year(c))

    def pass_cycle_closes(self, d, cut_day):                                                    # RD 6.4
        t, dom = self.table, day_of_month(d)
        for a in range(self.A):
            s = self.auth(a)
            if rd(t, s, AUTH['cycle_day']) != dom or rd(t, s, AUTH['status']) != 1:
                continue
            book = self.ledger(a)
            c = rd(t, book, LEDGER['cycles_closed'])
            assert c <= self.C
            if c == self.C:
                continue
            z = self.statement(a, c)
            balance = rd(t, book, LEDGER['posted_balance'])
            row = {'previous_balance': rd(t, self.statement(a, c - 1), STATEMENT['new_balance']) if c else 0,
                   'purchases': rd(t, book, LEDGER['cycle_purchases']),
                   'purchase_count': rd(t, book, LEDGER['cycle_purchase_count']),
                   'new_balance': balance, 'closing_day': d, 'cut_day': cut_day,
                   'due_day': due_day(cut_day, dom), 'cycle_index': c, 'status': 1}
            after = {'cycle_purchases': 0, 'cycle_purchase_count': 0, 'cycles_closed': c + 1}
            if self.R >= 2:
                mark = rd(t, book, LEDGER['past_due'])
                assert mark in (0, 1)
                fee = rd(t, book, LEDGER['cycle_late_fee']) if self.R >= 3 else 0
                row |= {'payments': rd(t, book, LEDGER['cycle_payments']),
                        'minimum_due': minimum_payment(balance, fee), 'flags': mark}
                after |= {'cycle_payments': 0, 'past_due': 0}
                if self.R >= 3:
                    row['late_fee'] = fee
                    after['cycle_late_fee'] = 0
            for name, value in row.items():
                wr(t, z, STATEMENT[name], value)
            for name, value in after.items():
                wr(t, book, LEDGER[name], value)

    def pass_open_to_buy(self, accounts):                                                # RD 6.1, step 3.3
        t = self.table
        for a in accounts:
            s, book = self.auth(a), self.ledger(a)
            wr(t, s, AUTH['open_to_buy'], rd(t, s, AUTH['credit_limit']) - rd(t, book, LEDGER['posted_balance'])
               - rd(t, book, LEDGER['confirmed_holds']))

    # ------------------------------------------------------------------------------------- one record
    def push(self, rec):
        """-> (egress record or None, dead letter or None, epoch of an accepted CHECKPOINT or 0)"""
        if self.ended:
            return None, None, 0
        reason = self.host_check(rec)
        if reason:
            return None, dead_letter(rec, reason, 0xFF), 0
        status = rec[22]
        if status == NORMAL:
            if not self.application_check(rec):
                return None, dead_letter(rec, 11, 0), 0
            if self.effects[rd(rec, 0, RECORD['category_code'])](rec):
                return egress_record(rec), None, 0
        elif status == TICK:
            self.tick(rd(rec, 0, RECORD['timestamp_ns']))
        elif status == CHECKPOINT:
            self.last_epoch = rd(rec, 0, RECORD['sequence_id'])
            return None, None, self.last_epoch
        else:
            self.ended = True
        return None, None, 0


def due_day(cut_day, cycle_day):
    e = cycle_day + 23 if cycle_day <= 5 else cycle_day - 5
    d = cut_day + 21
    while day_of_month(d) != e:
        d += 1
    return d


def minimum_payment(b, fee=0):                                                                  # RD 6.5
    return 0 if b <= 0 else min(b, MAX_AMOUNT, max(MINIMUM_FLOOR, b // 100 + fee))


def dead_letter(rec, reason, op_index):                                                         # RD 3.5
    out = bytearray(rec)
    wr(out, 0, RECORD['dlq_op_index'], op_index)
    wr(out, 0, RECORD['dlq_reason'], reason)
    return bytes(out)


def egress_record(rec):
    out = bytearray(rec)
    wr(out, 0, RECORD['status_flag'], ALERT)
    wr(out, 0, RECORD['record_crc32'], record_crc(out))
    return bytes(out)


# ------------------------------------------------------------------------- the export: state-design section 4

# Offsets read from the first 128 bytes of a file the pipeline wrote (fork F2); confirmed by the known-answer
# header_crc32 0xc902d889 of state-design section 11 (tests.py).
HEADER = layout(
    layout_version=(8, U16), header_size=(10, U16), slot_size=(12, U16), profile_id=(14, U16), chunk_size=(16, U32),
    chunk_count=(20, U32), slot_count=(24, U64), epoch_id=(32, U64), ingress_offset=(40, U64),
    egress_offset=(48, U64), dlq_offset=(56, U64), barrier_timestamp_ns=(96, U64), slab_write_offset=(104, U64),
    header_crc32=(124, U32))
STATE_ROOT = 64


def align4096(n):
    return (n + 4095) // 4096 * 4096


def merkle(table):
    view = memoryview(table)
    leaves = [hashlib.sha256(b'\0' + view[i:i + 65536]).digest() for i in range(0, len(view), 65536)]
    return leaves, hashlib.sha256(b'\1' + b''.join(leaves)).digest()


def header_page(slot_count, chunk_count, root, epoch, ingress, egress, dlq, barrier_ns, profile=PROFILE):
    page = bytearray(4096)
    page[0:8] = b'NCRKSVPT'
    for name, value in (('layout_version', 1), ('header_size', 128), ('slot_size', SLOT), ('chunk_size', 65536),
                        ('slot_count', slot_count), ('chunk_count', chunk_count), ('profile_id', profile),
                        ('epoch_id', epoch), ('ingress_offset', ingress), ('egress_offset', egress),
                        ('dlq_offset', dlq), ('barrier_timestamp_ns', barrier_ns)):
        wr(page, 0, HEADER[name], value)
    page[STATE_ROOT:STATE_ROOT + 32] = root
    wr(page, 0, HEADER['header_crc32'], zlib.crc32(page[0:124]))
    return page


def write_export(path, table, **cursors):
    leaves, root = merkle(table)
    with open(path, 'wb') as f:
        f.write(header_page(len(table) // SLOT, len(leaves), root, **cursors))
        f.write(table)
        f.write(bytes(align4096(len(table)) - len(table)))
        trailer = b''.join(leaves)
        f.write(trailer + bytes(align4096(len(trailer)) - len(trailer)))


# ------------------------------------------------------------------------------------------------ the command

def read_manifest(run_dir):
    text = open(os.path.join(run_dir, 'ingress.manifest'), 'rb').read()
    # a last line `identity = <SHA-256 of the bytes before it>` is not among the bytes of the run tag
    start = text.rstrip(b'\n').rfind(b'\n') + 1
    if text[start:].startswith(b'identity = '):
        stated, text = text[start:].decode('ascii').strip().split(' = ')[1], text[:start]
        if stated != hashlib.sha256(text).hexdigest():
            sys.exit('refused: the identity line does not fit the manifest')
    lines = {}
    for line in text.decode('ascii').splitlines():
        name, value = line.split(' = ', 1)
        if 'fee' in name and name not in ('late_fee_first', 'late_fee_repeat'):
            sys.exit(f'refused: unknown fee line {name}')
        lines.setdefault(name, value)
    day = lambda s: datetime.date.fromisoformat(s).toordinal() - 719_163
    start, end = day(lines['start_date']), day(lines['end_date'])
    params = dict(accounts=int(lines['accounts']), start_day=start, days=end - start + 1,
                  approvals=int(lines['approvals_per_account']), issuers=int(lines['issuers']),
                  version=int(lines['rules_version']),
                  late_fee_first=int(lines.get('late_fee_first', LATE_FEE_FIRST)),
                  late_fee_repeat=int(lines.get('late_fee_repeat', LATE_FEE_REPEAT)),
                  run_tag=int.from_bytes(hashlib.sha256(text).digest()[:8], 'little'))              # fork F1
    return params, lines


def main(argv):
    args, opts, full = [], {'--out': None, '--epochs': 'last'}, False
    it = iter(argv)
    for x in it:
        if x in opts:
            opts[x] = next(it)
        elif x == '--full-scan':
            full = True
        else:
            args.append(x)
    if len(args) != 1 or not opts['--out']:
        sys.exit(__doc__)
    run_dir, out = args[0], opts['--out']
    params, lines = read_manifest(run_dir)
    try:
        model = Model(full_scan=full, **params)
    except Refused as why:
        print(f'refused: {why}', file=sys.stderr)
        return 64
    assert int(lines['statements_per_account']) == model.C and int(lines['slot_count']) == model.slot_count
    data = open(os.path.join(run_dir, 'ingress.bin'), 'rb').read()
    os.makedirs(out, exist_ok=True)
    wanted = opts['--epochs']
    if wanted == 'last':
        # the last accepted CHECKPOINT is only known at the end, so each one is held until the next
        chosen = lambda e: False
    elif wanted == 'all':
        chosen = lambda e: True
    else:
        ids = {int(x) for x in wanted.split(',')}
        chosen = lambda e: e in ids
    egress, dlq, held, epochs = bytearray(), bytearray(), None, []
    source = open(os.path.join(out, 'sources.tsv'), 'w')
    whole = len(data) // REC
    # Only the table at the last barrier is needed for "last": copy it at the barrier when a later record could
    # change it. The last CHECKPOINT candidate is found from the raw bytes, so most barriers need no copy.
    later = {}
    if wanted == 'last':
        candidates = [i for i in range(whole) if data[i * REC + 22] == CHECKPOINT]
        later = set(candidates[-8:])
    for i in range(whole):
        out_rec, letter, epoch = model.push(data[i * REC:i * REC + REC])
        if out_rec:
            egress += out_rec
            source.write(f'egress\t{len(egress) // REC - 1}\t{i}\n')
        elif letter:
            dlq += letter
            source.write(f'dlq\t{len(dlq) // REC - 1}\t{i}\n')
        elif epoch:
            epochs.append(epoch)
            cursors = dict(epoch=epoch, ingress=i + 1, egress=len(egress) // REC, dlq=len(dlq) // REC,
                           barrier_ns=rd(data, i * REC, RECORD['timestamp_ns']))
            if chosen(epoch):
                write_export(os.path.join(out, f'export-{epoch}.bin'), model.table, **cursors)
            if wanted == 'last' and i in later or wanted != 'last':
                held = (bytes(model.table) if not chosen(epoch) else None, cursors)
            else:
                held = None
        if model.ended:
            break
    source.close()
    if held and held[0] is not None:
        write_export(os.path.join(out, f'export-{held[1]["epoch"]}.bin'), held[0], **held[1])
    for name, blob in (('egress.bin', egress), ('dlq.bin', dlq)):
        open(os.path.join(out, name), 'wb').write(blob)
        print(f'{name:<16}{len(blob) // REC} records  {hashlib.sha256(blob).hexdigest()}')
    if not epochs:
        print('no accepted CHECKPOINT: no export, no digest')
    else:
        assert held is not None, 'more than seven rejected CHECKPOINTs at the end'
        last = open(os.path.join(out, f'export-{epochs[-1]}.bin'), 'rb').read()
        print(f'export          epoch {epochs[-1]}, {len(last)} bytes  {hashlib.sha256(last).hexdigest()}')
        h = hashlib.sha256(b'nanocrick card-year digest 1\n')                      # proof-design section 4
        for blob in (egress, dlq, last):
            h.update(len(blob).to_bytes(8, 'little'))
            h.update(blob)
        print(f'digest          {h.hexdigest()}')
    print(f'epochs          {len(epochs)}')
    if len(data) % REC and not model.ended:
        print(f'truncated: {len(data) % REC} bytes after the last complete record', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
