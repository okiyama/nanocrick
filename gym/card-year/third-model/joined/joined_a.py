"""Model A of the card year with every rules version that the design has (1 to 10, 12, 17, 20, 21) and a changed year, driven by tables.

What a version adds is a row with the versions it holds for: PARAMETERS (the run parameters and their ranges), F (the fields of the
slots), RECORDS (the record kinds), ZERO (the bytes that must be zero), ANSWERS (the response codes, the first row that applies
decides), APPROVAL_RULES and DAY_RULES (the settlement step, in order).  The rows and the functions they name are written from the
requirement lines of docs/intent/gym/card-year/rules/, whose numbers stand beside them.  Integers only, standard library only.

Model(R=21, A=2, ...).push(record); slot(h) is the 64 bytes of a slot, t the table, egress and dlq the output records.
Model(PRIOR_R=5, PRIOR_TAG=1, CHANGE_EPOCH=9, R=6, RUN_TAG=2, ...) is a changed year.
load(table, epoch) goes on from a table alone, at version 21 load(table, epoch, disk, committed, index) with the number file."""
import datetime
import os
import struct
import sys
import types
import zlib
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path'))
import evidence_a

DAY_NS, NS = 86_400_000_000_000, 1_000_000_000
MOST, TOP = 99_999_999, 999                                 # the greatest amount; "and every later version"
VERSIONS = (*range(1, 11), 12, 17, 20, 21)
PAIRS = ((4, 5), (5, 6))                                    # SWITCH-057
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED = range(6)
RECORDED, TAKEN, ADVISED, FINAL, SECOND_FINAL, BACK = 1, 2, 4, 8, 16, 32                  # APPROVAL.legs
NO_APPROVAL, OVER_CLEARED, AFTER_END, UNREPORTED = 1, 2, 4, 32                            # APPROVAL.flags
FROM_START, NOT_IN_FULL = 1, 2                              # LEDGER.grace
OVER_REFUNDED, NOT_POSTED, AFTER_TEST = 1, 2, 4             # REFUND.marks
PROVEN, CLAIMED, REFUSED = 1, 2, 3
CARD, MARK = 3, 128
NEVER_ISSUED, ACTIVE, ENDED = range(3)

PARAMETERS = [  # name, default, lowest, highest, from version, to version
    ('A', 2, 1, 2**32, 1, TOP), ('START_DAY', 21_184, 1, 60_000, 1, TOP), ('DAYS', 31, 1, 3_660, 1, TOP),
    ('N', 4, 1, 65_535, 1, 6), ('N', 4, 1, 2_047, 7, TOP), ('I', 4, 1, 65_535, 1, TOP), ('RUN_TAG', 1, 1, 2**64 - 1, 1, TOP),
    ('LATE_FEE_FIRST', 3_000, 0, 65_535, 3, TOP), ('LATE_FEE_REPEAT', 4_100, 0, 65_535, 3, TOP), ('HOLD_DAYS', 7, 1, 3_660, 4, TOP),
    ('STANDIN_TIMER_MS', 2_000, 0, 2**32 - 2, 6, TOP), ('STANDIN_MAX_AMOUNT', 20_000, 0, MOST, 6, TOP),
    ('STANDIN_DAY_SUM', 50_000, 0, MOST, 6, TOP), ('STANDIN_DAY_COUNT', 5, 0, 255, 6, 16), ('STANDIN_DAY_COUNT', 5, 0, 31, 17, TOP),
    ('STANDIN_DAY2_SUM', 75_000, 0, MOST, 17, TOP), ('STANDIN_DAY3_SUM', 75_000, 0, MOST, 17, TOP), ('STANDIN_DAY4_SUM', 75_000, 0, MOST, 17, TOP),
    ('STANDIN_DAY2_COUNT', 8, 0, 31, 17, TOP), ('STANDIN_DAY3_COUNT', 8, 0, 31, 17, TOP), ('STANDIN_DAY4_COUNT', 8, 0, 31, 17, TOP),
    ('F', 4, 0, 65_535, 9, TOP), ('ENTRY_MAX_SWIPED', 50_000, 0, MOST, 20, TOP), ('ENTRY_MAX_KEYED', 20_000, 0, MOST, 20, TOP),
    ('ENTRY_MAX_ON_FILE', 100_000, 0, MOST, 20, TOP), ('ENTRY_MAX_ONLINE', 50_000, 0, MOST, 20, TOP), ('ENTRY_POINTS', 100, 0, 255, 20, TOP)]
CEILING = {3: 'ENTRY_MAX_SWIPED', 4: 'ENTRY_MAX_KEYED', 5: 'ENTRY_MAX_ON_FILE', 6: 'ENTRY_MAX_ONLINE'}

F = {  # name: (offset, width, signed)
    'WORLD': dict(run_tag=(0, 8, 0), last_settle_ns=(8, 8, 0), windows_settled=(16, 4, 0), days_closed=(20, 4, 0),
                  ticks_ignored=(24, 4, 0), recon_breaks=(28, 4, 0), standin_breaks=(32, 4, 0)),
    'AUTH': dict(status=(0, 1, 0), cycle_day=(1, 1, 0), window_base=(2, 2, 0), window_next=(4, 2, 0), rate=(6, 2, 0), open_to_buy=(8, 8, 1),
                 decision_log=(16, 8, 0), credit_limit=(24, 4, 0), holds_window=(28, 4, 0), standin_sum=(32, 4, 0), network_next=(36, 2, 0),
                 byte38=(38, 1, 0), entry_points=(39, 1, 0), request_limit=(40, 2, 0), cycle_requests=(42, 2, 0), limit_next=(44, 2, 0),
                 token_1=(48, 4, 0), token_2=(52, 4, 0), card_left=(56, 4, 1), card_word=(60, 4, 0)),
    'LEDGER': dict(posted_balance=(0, 8, 1), confirmed_holds=(8, 8, 1), cycle_purchases=(16, 8, 1), cycles_closed=(24, 2, 0),
                   cycle_purchase_count=(26, 2, 0), block_first=(28, 2, 0), payments_u48=(32, 6, 0), payment_next=(38, 2, 0),
                   interest_sum=(40, 8, 1), cycle_payments=(48, 8, 1), past_due=(56, 1, 0), grace=(57, 1, 0), cycle_late_fee=(58, 2, 0)),
    'STATEMENT': dict(previous_balance=(0, 8, 1), purchases=(8, 8, 1), new_balance=(16, 8, 1), closing_day=(24, 4, 0), cut_day=(28, 4, 0),
                      due_day=(32, 4, 0), purchase_count=(36, 2, 0), cycle_index=(38, 2, 0), status=(40, 1, 0), flags=(41, 1, 0),
                      late_fee=(42, 2, 0), minimum_due=(44, 4, 0), payments=(48, 8, 1), interest_sum=(56, 8, 1)),
    'APPROVAL': dict(legs=(0, 1, 0), presentation=(1, 1, 0), mcc=(2, 2, 0), request_amount=(4, 4, 0), request_s=(8, 4, 0), merchant=(12, 4, 0),
                     clearing_amount=(16, 4, 0), clearing_s=(20, 4, 0), parts=(24, 4, 0), reversed_amount=(28, 4, 0),
                     last_cycle_posted=(32, 4, 0), state=(48, 1, 0), response=(49, 1, 0), flags=(50, 1, 0), last_cycle=(51, 1, 0),
                     hold=(52, 4, 0), posted=(56, 4, 0), settled_s=(60, 4, 0)),
    'REFUND': dict(legs=(0, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0),
                   state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0)),
}

RECORDS = {  # category_code: (from version, the slot it is addressed to, the greatest amount, the function that applies it)
    1: (1, 'AUTH', MOST, 'account_open'), 2: (1, 'AUTH', MOST, 'auth_decide'), 3: (1, 'APPROVAL', MOST, 'auth_record'),
    4: (1, 'APPROVAL', MOST, 'clearing'), 5: (2, 'LEDGER', MOST, 'payment'), 6: (5, 'AUTH', 65_535, 'limit_set'),
    7: (6, 'APPROVAL', MOST, 'advice'), 8: (7, 'APPROVAL', MOST, 'reversal'), 11: (9, 'REFUND', MOST, 'refund'),
    12: (12, 'AUTH', MOST, 'credential'), 17: (17, 'AUTH', MOST, 'late_answer')}
LEGS = 2, 3
NAMES_AN_APPROVAL = 2, 3, 4, 7, 8, 17

ZERO = [  # category_code, from version, to version, the record bytes that must be zero
    (1, 1, 7, range(65, 128)), (1, 8, TOP, (65, *range(68, 128))),
    *((k, 1, 5, range(80, 128)) for k in LEGS), *((k, 6, 9, range(84, 128)) for k in LEGS), *((k, 10, TOP, (86, 87, *range(96, 128))) for k in LEGS),
    (4, 1, 6, range(80, 128)), (4, 7, TOP, range(82, 128)), (5, 1, TOP, range(70, 128)), (6, 1, TOP, range(64, 128)),
    (7, 1, TOP, range(80, 128)), (8, 1, TOP, range(80, 128)), (11, 1, TOP, range(80, 128)), (12, 1, TOP, (67, *range(72, 128))),
    (17, 1, TOP, range(84, 128))]

ANSWERS = [  # response code, from version, to version, when.  f: the facts of one request, made by auth_decide
    (4, 1, TOP, lambda f: not f.routed),
    (9, 12, TOP, lambda f: f.cls in (1, 2) and not f.good),                               # TOKEN-033
    (7, 12, TOP, lambda f: f.late and f.cls == CARD),                                     # TOKEN-040
    (6, 6, TOP, lambda f: f.late and f.network_yes),                                      # STANDIN-121
    (7, 6, TOP, lambda f: f.late),
    (9, 12, TOP, lambda f: f.cls == CARD and not f.good),                                 # TOKEN-034
    (3, 1, TOP, lambda f: not f.open),
    (5, 5, TOP, lambda f: not f.within),
    (11, 20, TOP, lambda f: f.limited and not f.passed),                                  # ENTRY-016
    (10, 12, TOP, lambda f: f.cls == CARD and f.controlled),                              # TOKEN-037, ENTRY-017
    (2, 1, TOP, lambda f: f.amount > f.left),
    (1, 1, TOP, lambda f: True)]

APPROVAL_RULES = [  # from version, to version, rule: LIFE-072
    (1, TOP, 'confirm'), (1, 6, 'post_whole'), (7, TOP, 'post_parts'), (7, TOP, 'release'), (7, TOP, 'over_clearing'), (4, TOP, 'expire')]
DAY_RULES = [  # the rules of a closed day, each for every account before the next: INTEREST-019, REFUND-034
    (8, TOP, 'day_addition'), (2, TOP, 'due_test'), (8, TOP, 'full_balance_test'), (1, TOP, 'cycle_close')]

CODE_OPENS = {1: 1, 6: 6, 12: 17}                           # response code: from this version on it opens a hold
FITS = {1: 2, 2: 5, 3: 6}                                   # kind of a token: the one entry mode it is good for (TOKEN-029)


class Refused(Exception):
    """Run parameters that the card year does not accept."""


class Damaged(Exception):
    """A number file that the start refuses."""


def u(b, o, n):
    return int.from_bytes(b[o:o + n], 'little')


def date(d):
    return datetime.date(1970, 1, 1) + datetime.timedelta(days=d)


def crc(rec):
    return zlib.crc32(bytes(rec[:40]) + b'\0\0\0\0' + bytes(rec[44:]))


def seal(r):
    r = bytearray(r)
    r[40:44] = crc(r).to_bytes(4, 'little')
    return bytes(r)


def number(cls, issuer, drawn):
    """The 16 digits of a number: TOKEN-006, NUMBER-005."""
    body = '9%d%05d%08d' % (cls, issuer, drawn)
    total = sum(sum(map(int, str(int(c) * (2 - i % 2)))) for i, c in enumerate(body))
    return int(body + str(-total % 10))


def result(rec):
    """What the front says of a well-formed leg: FRONT-019 to FRONT-021."""
    mode, present, online = rec[84], rec[85] & 1, rec[85] >> 1
    proves = mode in (1, 2) and online == 0 or mode == 6 and online == 2
    if proves:
        return PROVEN if present and rec[88:96] == evidence_a.value(rec) else REFUSED
    if present or mode in (1, 2) or mode != 6 and online:
        return REFUSED
    return CLAIMED


class Slot:
    """The named fields of one slot of the table."""
    __slots__ = 't', 'o', 'f'

    def __init__(self, t, h, kind):
        for k, v in (('t', t), ('o', 64 * h), ('f', F[kind])):
            object.__setattr__(self, k, v)

    def __getattr__(self, name):
        o, n, signed = self.f[name]
        return int.from_bytes(self.t[self.o + o:self.o + o + n], 'little', signed=bool(signed))

    def __setattr__(self, name, v):
        o, n, _ = self.f[name]
        self.t[self.o + o:self.o + o + n] = (v % (1 << 8 * n)).to_bytes(n, 'little')


class Model:
    def __init__(self, R=21, PRIOR_R=None, PRIOR_TAG=1, CHANGE_EPOCH=1, **kw):
        if R not in VERSIONS:
            raise Refused('R')
        if PRIOR_R is not None and ((PRIOR_R, R) not in PAIRS or not 1 <= CHANGE_EPOCH < 2**64 or not 1 <= PRIOR_TAG < 2**64
                                    or PRIOR_TAG == kw.get('RUN_TAG', 1)):
            raise Refused('the change')
        for name, default, low, high, first, last in PARAMETERS:
            if first <= R:
                v = kw.get(name, default)
                if R <= last and not low <= v <= high:
                    raise Refused(name)
                setattr(self, name, v)
            elif not hasattr(self, name):
                setattr(self, name, 0)                      # a parameter that this version does not read
        if unknown := set(kw) - {p[0] for p in PARAMETERS}:
            raise TypeError(unknown)
        self.SUMS = [self.STANDIN_DAY_SUM, self.STANDIN_DAY2_SUM, self.STANDIN_DAY3_SUM, self.STANDIN_DAY4_SUM]
        self.COUNTS = [self.STANDIN_DAY_COUNT, self.STANDIN_DAY2_COUNT, self.STANDIN_DAY3_COUNT, self.STANDIN_DAY4_COUNT]
        if R >= 17 and (self.SUMS != sorted(self.SUMS) or self.COUNTS != sorted(self.COUNTS)):
            raise Refused('falling limits')                 # STANDIN-094, -095
        if R >= 12 and (self.A - 1) // self.I > MOST:
            raise Refused('I')
        self.C = len({(date(d).year, date(d).month) for d in range(self.START_DAY, self.START_DAY + self.DAYS)})
        self.L0, self.S0, self.P0 = 1 + self.A, 1 + 2 * self.A, 1 + self.A * (2 + self.C)
        self.Q0 = self.P0 + self.A * self.N                 # the first REFUND slot, or the end of the table
        self.slot_count = self.Q0 + self.A * self.F
        if self.slot_count > 2**32 - 1:
            raise Refused('slot_count')
        self.START_NS, self.END_NS = self.START_DAY * DAY_NS, (self.START_DAY + self.DAYS) * DAY_NS
        self.OPEN_NS = self.START_NS - DAY_NS
        self.parts = (PRIOR_R, PRIOR_TAG), (R, self.RUN_TAG)
        self.PRIOR_R, self.E = PRIOR_R, CHANGE_EPOCH
        self.t, self.egress, self.dlq, self.epoch, self.ended = bytearray(64 * self.slot_count), [], [], 0, False
        self.bound, self.settled, self.disk, self.fresh, self.committed, self.index = {}, set(), b'', b'', 0, 0
        self.enter(PRIOR_R is None)

    def enter(self, second):
        self.second = second
        self.R, self.RUN_TAG = self.parts[second]

    def rows(self, table):
        """What of a table of (from, to, name) holds at this version."""
        return [getattr(self, name) for first, last, name in table if first <= self.R <= last]

    # -- slots
    def kind(self, h):
        return next(k for k, end in (('WORLD', 1), ('AUTH', self.L0), ('LEDGER', self.S0), ('STATEMENT', self.P0),
                                     ('APPROVAL', self.Q0), ('REFUND', self.slot_count)) if h < end)

    def slot(self, h): return bytes(self.t[64 * h:64 * h + 64])
    def at(self, h): return Slot(self.t, h, self.kind(h))
    def world(self): return Slot(self.t, 0, 'WORLD')
    def auth(self, a): return Slot(self.t, 1 + a, 'AUTH')
    def ledger(self, a): return Slot(self.t, self.L0 + a, 'LEDGER')
    def statement(self, a, c): return Slot(self.t, self.S0 + a * self.C + c, 'STATEMENT')
    def approval(self, a, n): return Slot(self.t, self.P0 + a * self.N + n, 'APPROVAL')
    def refunds(self, a): return [Slot(self.t, self.Q0 + a * self.F + k, 'REFUND') for k in range(self.F)]

    # -- a record: the host's checks, the application's, the function of its kind
    def push(self, rec):
        rec = bytes(rec)
        if self.ended:
            return
        rec = self.resolve(rec) if self.R >= 21 else rec
        if self.R >= 21 and rec[22] == 0xFF:
            self.disk, self.fresh = self.disk + self.fresh, b''
        self.index += 1
        reason, op = self.host(rec), 0xFF
        if not reason and rec[22] == 1 and not self.application(rec):
            reason, op = 11, 0
        if reason:
            self.dlq.append(rec[:45] + bytes([op]) + reason.to_bytes(2, 'little') + rec[48:])
        elif rec[22] == 0xFC:
            self.tick(u(rec, 8, 8))
        elif rec[22] == 0xFE:
            self.ended = True
        elif rec[22] == 0xFF:
            self.epoch, self.committed = u(rec, 0, 8), len(self.disk)
            if self.PRIOR_R and self.epoch == self.E:       # SWITCH-059: the CHECKPOINT itself is the last record of the first part
                self.enter(True)
        else:
            getattr(self, RECORDS[u(rec, 20, 2)][3])(rec)

    def host(self, r):
        status = r[22]
        data = status == 1
        CHECKS = [(4, r[44] & 1 and u(r, 40, 4) != crc(r)), (3, status == 2), (1, status == 0xEE), (2, status not in (1, 0xFC, 0xFE, 0xFF)),
                  (5, r[44] & 0xFE or r[45] or any(r[46:48]) or any(r[48:64])),
                  (10, not data and (r[23] or any(r[16:22]) or any(r[24:40]) or any(r[64:]))), (9, status == 0xFF and u(r, 0, 8) <= self.epoch),
                  (7, data and 1 <= r[23] <= 5), (6, data and r[23] != 0xA0), (8, data and u(r, 16, 4) >= self.slot_count)]
        return next((reason for reason, wrong in CHECKS if wrong), 0)

    def application(self, r):
        h, k, x = u(r, 16, 4), u(r, 20, 2), int.from_bytes(r[24:32], 'little', signed=True)
        first, slot, most, _ = RECORDS.get(k, (TOP, None, 0, None))
        if self.R < first or not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or not 1 <= x <= most or self.kind(h) != slot:
            return False
        if any(any(r[b] for b in places) for kind, first, last, places in ZERO if kind == k and first <= self.R <= last):
            return False
        acc, app = u(r, 64, 4), u(r, 68, 4)
        if k in NAMES_AN_APPROVAL and not (1 <= acc <= self.A and self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1
                                           and h == (acc if slot == 'AUTH' else app)):
            return False
        if k in LEGS and self.R >= 10 and not self.presented(r) or not self.second_value(k, h, acc, u(r, 32, 8)):
            return False
        return getattr(self, 'fits_%d' % k, lambda r: True)(r)

    def presented(self, r):                                 # FRONT-011
        return 1 <= r[84] <= 6 and r[85] <= 5 and (r[85] & 1 or not any(r[88:96])) and result(r) != REFUSED

    def second_value(self, k, h, acc, v):
        """The number of a record: none, one that a class and an account make (TOKEN-005), or one that was drawn (NUMBER-005)."""
        if self.R < 12 or k not in (1, *LEGS, 12) or k == 1 and self.R < 21:
            return v == 0
        if self.R < 21:
            a = (acc if k in LEGS else h) - 1
            return v == 0 and k in LEGS or v in [number(c, 1 + a % self.I, a // self.I) for c in (1, 2, 3)]
        issuer = 1 + ((acc if k in LEGS else h) - 1) % self.I   # a leg is here with a bound number only
        return self.cls(v) in {1: (0,), 12: (1, 2, 3)}.get(k, (0, 1, 2, 3)) and v == number(self.cls(v), issuer, v // 10 % 10**8)

    def cls(self, v):
        """The class of a number; 0 without one, and for the card's own."""
        return v // 10**14 % 10 if v < 10**16 else 9

    def fits_1(self, r):
        return 1 <= r[64] <= 28 and (self.R < 8 or u(r, 66, 2) <= 10_000)

    def fits_4(self, r):
        return self.R < 7 or r[80] <= 31 and r[81] <= 1

    def fits_5(self, r):
        return u(r, 64, 4) + self.A == u(r, 16, 4) and u(r, 68, 2) != 65_535

    def fits_11(self, r):
        a, app = (u(r, 16, 4) - self.Q0) // self.F, u(r, 68, 4)
        return u(r, 64, 4) == 1 + a and (app == 0 or 0 <= app - self.P0 - a * self.N < self.N)

    def fits_12(self, r):                                   # TOKEN-013 to TOKEN-018
        action, kind, month, merchant, card = r[64], r[65], r[66], u(r, 68, 4), self.cls(u(r, 32, 8)) == CARD
        if u(r, 24, 8) != MOST and (action == 2 or not card):
            return False
        if action == 2:
            return not any(r[65:72])
        return (action == 1 and kind in ((4, 5, 6, 7) if card else (1, 2, 3)) and month <= 127
                and merchant <= (1_048_575 if kind in (2, 6, 7) else 0))

    # -- numbers of version 21: NUMBER-012 to NUMBER-022
    def resolve(self, r):
        if r[22] != 1 or u(r, 20, 2) not in LEGS or not r[44] & 1 or self.host(r):
            return r
        account, n = self.bound.get(u(r, 32, 8)), u(r, 68, 4)
        if account is None or any(r[16:20]) or any(r[64:68]) or n >= self.N:
            return seal(r[:16] + bytes(4) + r[20:])
        app = self.P0 + (account - 1) * self.N + n
        return seal(r[:16] + struct.pack('<I', account if r[20] == 2 else app) + r[20:64] + struct.pack('<II', account, app) + r[72:])

    def entry(self, place, v, account, cls, binds, index):
        head = struct.pack('<QIBBHQ', v, account, cls, binds, 0, index)
        return head + struct.pack('<II', zlib.crc32(struct.pack('<QQ', self.RUN_TAG, place) + head), 0)

    def settles(self, r, binds):
        account, v = u(r, 16, 4), u(r, 32, 8)
        if self.R < 21 or (account, self.cls(v)) in self.settled:
            return
        binds = binds and v not in self.bound
        self.fresh += self.entry(len(self.settled), v, account, self.cls(v), binds, self.index - 1)
        self.settled.add((account, self.cls(v)))
        if binds:
            self.bound[v] = account

    # -- intake
    def sec(self, r):
        return (u(r, 8, 8) - self.OPEN_NS) // NS

    def account_open(self, r):
        s, x = self.at(u(r, 16, 4)), u(r, 24, 8)
        self.settles(r, True)
        if s.status == 0:
            s.status, s.cycle_day, s.credit_limit, s.open_to_buy = 1, r[64], x, s.open_to_buy + x
            s.rate = u(r, 66, 2) if self.R >= 8 else 0

    def auth_record(self, r):
        s = self.at(u(r, 16, 4))
        if s.legs & RECORDED:
            return
        s.legs |= RECORDED
        s.request_amount, s.request_s, s.merchant, s.mcc = u(r, 24, 8), self.sec(r), u(r, 72, 4), u(r, 76, 2)
        if self.R >= 10:                                    # FRONT-040, ENTRY-027
            marked = self.R >= 20 and self.cls(u(r, 32, 8)) == CARD and s.posted == 0
            s.presentation = r[84] + 8 * (r[85] >> 1) + 32 * result(r) + MARK * marked

    def clearing(self, r):
        s, part, more = self.at(u(r, 16, 4)), r[80], r[81]
        if s.parts >> part & 1 if self.R >= 7 else s.legs & TAKEN:
            return
        s.clearing_amount += u(r, 24, 8)
        s.clearing_s = self.sec(r)
        s.legs |= TAKEN
        if self.R >= 7:
            s.parts |= 1 << part
            s.legs |= 0 if more else SECOND_FINAL if s.legs & FINAL else FINAL

    def reversal(self, r):
        s = self.at(u(r, 16, 4))
        s.reversed_amount, s.legs = max(s.reversed_amount, u(r, 24, 8)), s.legs | BACK

    def advice(self, r):
        s = self.at(u(r, 16, 4))
        if self.R < 17 or not s.legs & RECORDED or s.request_amount == u(r, 24, 8):   # STANDIN-135
            s.legs |= ADVISED

    def refund(self, r):
        s = self.at(u(r, 16, 4))
        if s.legs == 0:
            s.legs, s.approval_slot, s.refund_amount, s.refund_s, s.merchant = 1, u(r, 68, 4), u(r, 24, 8), self.sec(r), u(r, 72, 4)

    def limit_set(self, r):
        s = self.at(u(r, 16, 4))
        s.request_limit = s.request_limit or u(r, 24, 8)

    def payment(self, r):                                   # AUTH-049 to -057, -073, -074
        s, m, x = self.at(u(r, 16, 4)), u(r, 68, 2), u(r, 24, 8)
        top = s.payment_next - 1
        owed = {top - 1 - k for k in range(5) if self.R >= 3 and s.payments_u48 >> 43 + k & 1}
        window = self.window(s) + x
        if m > top:
            owed |= set(range(top + 1, m)) if m - top < 9 else set(range(m - 5, m))
            top = m
        elif m not in owed:
            return
        owed.discard(m)
        s.payments_u48 = window + (sum(1 << 43 + top - 1 - k for k in owed if 0 <= top - 1 - k < 5) if self.R >= 3 else 0)
        s.payment_next = top + 1

    def window(self, led):
        return led.payments_u48 % 2**43 if self.R >= 3 else led.payments_u48

    # -- numbers that stand in for the card
    def word(self, s, cls):
        """The name of the word of a class, and its kind, state, last good month and merchant (TOKEN-024)."""
        name = {1: 'token_1', 2: 'token_2', CARD: 'card_word'}[cls]
        w = getattr(s, name)
        return name, w & 7, w >> 3 & 3, w >> 5 & 127, w >> 12

    def put(self, s, name, kind, state, month, merchant):
        setattr(s, name, kind | state << 3 | month << 5 | merchant << 12)

    def credential(self, r):
        s, cls = self.at(u(r, 16, 4)), self.cls(u(r, 32, 8))
        self.settles(r, r[64] == 1)
        name, kind, state, month, merchant = self.word(s, cls)
        if r[64] == 2:
            self.put(s, name, kind, ENDED, month, merchant)
        elif state == NEVER_ISSUED:
            self.put(s, name, r[65], ACTIVE, r[66], u(r, 68, 4))
            if cls == CARD:
                s.card_left = u(r, 24, 8)

    def good(self, s, cls, r):                              # TOKEN-029, -030
        _, kind, state, _, merchant = self.word(s, cls)
        if cls == CARD:
            return state == ACTIVE and r[84] in (4, 5, 6)
        return state == ACTIVE and FITS[kind] == r[84] and (kind != 2 or merchant == u(r, 72, 4))

    # -- the decision
    def place(self, r):
        """(account, request number, place in the window, whether the log has no answer for it)."""
        a, n = divmod(u(r, 68, 4) - self.P0, self.N)
        i = n - self.auth(a).window_base
        return a, n, i, i >= 16 or i >= 0 and not self.auth(a).decision_log >> 4 * i & 15

    def limit_test(self, s, n):                             # LIMIT-020 to -027
        if s.request_limit == 0 or self.R < 5:
            return True
        if n < s.limit_next:
            return False
        s.limit_next = n + 1
        if s.cycle_requests >= s.request_limit:
            return False
        s.cycle_requests += 1
        return True

    def day(self, s):
        """The day of the open block (17 and higher), 0 without one."""
        block = s.byte38 >> 5
        return block - 4 if block > 4 else block

    def network_yes(self, s, n, x):                         # STANDIN-034 to -040, -118 to -123
        blocks = self.R >= 17
        d = max(self.day(s), 1) - 1 if blocks else 0
        count = s.byte38 & 31 if blocks else s.byte38
        if n < s.network_next or x > self.STANDIN_MAX_AMOUNT or s.standin_sum + x > self.SUMS[d] or count + 1 > self.COUNTS[d]:
            return False
        s.standin_sum += x
        s.byte38 += 1 + (32 if blocks and s.byte38 < 32 else 0)
        return True

    def entry_test(self, s, n, x, mode):                    # ENTRY-006 to -011
        cost, ceiling = 1 + x // 10_000, getattr(self, CEILING[mode])
        if ceiling and x > ceiling or self.ENTRY_POINTS and (n < s.network_next or s.entry_points + cost > self.ENTRY_POINTS):
            return False
        s.entry_points += cost if self.ENTRY_POINTS else 0
        return True

    def auth_decide(self, r):
        a, n, i, fresh = self.place(r)
        s, x, R = self.auth(a), u(r, 24, 8), self.R
        claimed = R >= 20 and result(r) == CLAIMED
        if claimed and n >= s.network_next + 16:            # ENTRY-058: out of reach
            return
        f = types.SimpleNamespace(amount=x, left=s.open_to_buy - s.holds_window, open=s.status == 1, network_yes=False, passed=True, good=True)
        f.within = self.limit_test(s, n)
        f.routed, f.late = u(r, 78, 2) == 1 + a % self.I, R >= 6 and u(r, 80, 4) > self.STANDIN_TIMER_MS
        f.cls = self.cls(u(r, 32, 8))
        if not fresh:
            if self.unlevelled():                           # SWITCH-062, -063: the account drops it, the network has answered it
                f.routed and f.late and self.network_yes(s, n, x)
                s.network_next = max(s.network_next, n + 1)
            return
        if f.cls:
            f.good = self.good(s, f.cls, r)
        kind, lock = self.word(s, CARD)[1::3]
        f.controlled = x > s.card_left or kind in (6, 7) and lock != u(r, 72, 4)
        asked = f.routed and (f.good or f.cls == CARD)      # the network passes it on, or answers it for want of an answer in time
        if asked and f.late and f.cls != CARD:
            f.network_yes = self.network_yes(s, n, x)
        if R >= 17 and asked and not f.late and n >= s.network_next and s.byte38 >> 5 in (1, 2, 3):
            s.byte38 += 4 << 5                              # STANDIN-124
        f.limited = asked and not f.late and claimed
        if f.limited:
            f.passed = self.entry_test(s, n, x, r[84])
        code = next(c for c, first, last, applies in ANSWERS if first <= R <= last and applies(f))
        s.window_next = max(s.window_next, n + 1)
        if R >= 6:
            s.network_next = max(s.network_next, n + 1)
        if i >= 16:
            return
        s.decision_log |= code << 4 * i
        if code == 1:
            s.holds_window += x
            if f.cls == CARD:                               # TOKEN-050, -051
                s.card_left -= x
                if kind in (5, 7):
                    s.card_word = s.card_word & ~24 | ENDED << 3
        if code in (1, 6):
            self.egress.append(seal(r[:22] + b'\2' + r[23:]))

    def late_answer(self, r):                               # STANDIN-127 to -132
        a, _, i, _ = self.place(r)
        s, y = self.auth(a), u(r, 24, 8)
        if (0 <= i <= 15 and s.decision_log >> 4 * i & 15 == 6 and u(r, 78, 2) == 1 + a % self.I and s.status == 1
                and not (s.request_limit and s.cycle_requests == s.request_limit) and y <= s.open_to_buy - s.holds_window):
            s.decision_log += 6 << 4 * i                    # 6 becomes 12
            s.holds_window += y

    # -- the settlement step
    def unlevelled(self):
        """From the change on to the first accepted TICK: SWITCH-062."""
        return self.PRIOR_R == 5 and self.second and self.world().run_tag != self.RUN_TAG

    def tick(self, S):
        w, first_after_change = self.world(), self.unlevelled()
        w.run_tag = self.RUN_TAG
        if not self.START_NS <= S <= self.END_NS or S <= w.last_settle_ns:
            w.ticks_ignored += 1
        else:
            self.step(w, S)
        if first_after_change:                              # SWITCH-064
            for a in range(self.A):
                self.auth(a).network_next = self.auth(a).window_next

    def step(self, w, S):
        self.S, self.now = S, (S - self.OPEN_NS) // NS
        self.first, self.last = (w.last_settle_ns or self.START_NS) // DAY_NS, S // DAY_NS
        rules, self.added, self.fresh_money = self.rows(APPROVAL_RULES), {}, {}
        for a in range(self.A):
            led = self.ledger(a)
            self.window_close(a, w, led)
            for n in range(self.N):
                s = self.approval(a, n)
                if any(self.t[s.o:s.o + 64]):               # no rule applies to an untouched slot
                    self.settle_approval(a, s, led, rules)
            x = self.window(led)                            # the payments
            led.posted_balance, led.cycle_payments, led.payments_u48 = led.posted_balance - x, led.cycle_payments + x, led.payments_u48 - x
            self.step_cycle = led.cycles_closed
            for r in self.refunds(a):
                if r.legs and r.state == 0:
                    self.credit(a, r, led)
            self.fresh_money[a] = self.kept(a, led)
        for d in range(self.first, self.last):
            for rule in self.rows(DAY_RULES):
                for a in range(self.A):
                    rule(a, d, self.last)
        closed = self.last - self.first
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds
            if closed and 6 <= self.R <= 16:
                s.standin_sum = s.byte38 = 0
            if closed and self.R >= 17:
                self.move_block(a, s, led, closed, w)
            if self.R >= 12:
                self.end_numbers(s)
        w.last_settle_ns, w.windows_settled, w.days_closed = S, w.windows_settled + 1, w.days_closed + closed

    def window_close(self, a, w, led):
        s = self.auth(a)
        codes = [s.decision_log >> 4 * i & 15 for i in range(16)]
        inside = [(self.approval(a, s.window_base + i), c) for i, c in enumerate(codes) if s.window_base + i < self.N]
        counted = (1, 12) if self.R >= 17 else (1,)
        if s.holds_window != sum(q.request_amount for q, c in inside if c in counted and q.legs & RECORDED):
            w.recon_breaks += 1
        if self.R >= 17 and s.byte38 >> 5 and led.block_first == 0:
            led.block_first = s.window_base + 1
        for n in range(s.window_base, s.window_next):
            i = n - s.window_base
            self.approval(a, n).response = (codes[i] if i < 16 else 0) or 15
        for q, c in inside:                                 # ENTRY-031: no hold will form for it
            if self.R >= 20 and c == 1 and q.presentation & MARK and q.state != PENDING:
                self.give_back(s, q.request_amount)
        s.decision_log, s.holds_window, s.window_base = 0, 0, s.window_next

    def give_back(self, s, d):
        if s.card_word & 7:
            s.card_left = max(-2**31, min(MOST, s.card_left + d))

    def settle_approval(self, a, s, led, rules):
        before, was = s.hold + s.posted, s.state
        self.confirmed = False
        for rule in rules:
            rule(s, led)
        if self.R >= 20 and s.presentation & MARK:          # ENTRY-029
            self.give_back(self.auth(a), before + (s.request_amount if self.confirmed else 0) - s.hold - s.posted)

    def confirm(self, s, led):
        code = s.response
        if s.state != PENDING or not s.legs & RECORDED or not code:
            return
        opens = self.R >= CODE_OPENS.get(code, TOP)
        if opens and code == 6 and not s.legs & ADVISED:
            return
        s.settled_s = self.now
        if opens:
            s.state, s.hold, self.confirmed = OPEN, s.request_amount, True
            led.confirmed_holds += s.hold
        else:
            s.state = DECLINED

    def post(self, s, led, d):
        """What every posting does to the account, and what version 9 remembers of it."""
        s.posted += d
        led.posted_balance += d
        led.cycle_purchases += d
        led.cycle_purchase_count += 1
        if self.R >= 9:                                     # REFUND-030 to -032
            c = led.cycles_closed
            s.last_cycle_posted = d + (s.last_cycle_posted if s.last_cycle == c else 0)
            s.last_cycle = c
        self.added.setdefault(led.o, []).append((s, d))

    def post_whole(self, s, led):                           # SETTLE-032 to -048
        if not s.legs & TAKEN or s.posted:
            return
        self.post(s, led, s.clearing_amount)
        over = OVER_CLEARED if s.posted > s.request_amount else 0
        s.flags = {PENDING: NO_APPROVAL, DECLINED: NO_APPROVAL, OPEN: over, EXPIRED: AFTER_END | over}[s.state]
        s.settled_s = self.now
        led.confirmed_holds -= s.hold
        s.hold = 0
        s.state = {PENDING: CLEARED, OPEN: CLEARED}.get(s.state, s.state)

    def post_parts(self, s, led):                           # LIFE-075 to -084
        d = s.clearing_amount - s.posted
        if d == 0:
            return
        self.post(s, led, d)
        if s.state != OPEN:
            s.settled_s = self.now
            s.flags |= NO_APPROVAL if s.state in (PENDING, DECLINED) else AFTER_END
            s.state = CLEARED if s.state == PENDING else s.state

    def release(self, s, led):                              # LIFE-085 to -089
        if s.state != OPEN:
            return
        rest = 0 if s.legs & FINAL else max(0, s.request_amount - s.reversed_amount - s.posted)
        led.confirmed_holds -= s.hold - rest
        s.hold = rest
        if rest == 0:
            s.state, s.settled_s = CLEARED if s.posted else REVERSED, self.now

    def over_clearing(self, s, led):                        # LIFE-091
        if s.state in (CLEARED, EXPIRED, REVERSED) and not s.flags & NO_APPROVAL and s.posted > max(0, s.request_amount - s.reversed_amount):
            s.flags |= OVER_CLEARED

    def expire(self, s, led):                               # LIFE-009 to -020
        if self.last > self.first and s.state == OPEN and self.now - s.settled_s >= self.HOLD_DAYS * 86_400:
            led.confirmed_holds -= s.hold
            s.state, s.hold, s.settled_s = EXPIRED, 0, self.now

    # -- refunds
    def credited(self, a, cycle=None, approval=None):
        return [r for r in self.refunds(a) if r.state == 1 and (cycle is None or r.credited_cycle == cycle)
                and (approval is None or r.approval_slot == approval)]

    def credit(self, a, r, led):                            # REFUND-035 to -044
        c, x = led.cycles_closed, r.refund_amount
        led.posted_balance -= x
        if r.approval_slot:
            q = self.at(r.approval_slot)
            T = sum(o.refund_amount for o in self.credited(a, None, r.approval_slot))
            T_new = sum(o.new_part for o in self.credited(a, c, r.approval_slot))
            in_cycle = q.last_cycle_posted if q.last_cycle == c else 0
            r.new_part = max(0, min(in_cycle - T_new, x - max(0, q.posted - in_cycle - (T - T_new))))
            r.marks = NOT_POSTED if q.posted == 0 else OVER_REFUNDED if q.posted < T + x else 0
        if 1 <= c <= self.C and self.statement(a, c - 1).due_day < self.first:
            r.marks |= AFTER_TEST
        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS

    def kept(self, a, led):
        """`u` of REFUND-086: what this step posted, less what the refunds of the cycle have given back of it."""
        total = 0
        for s, x in self.added.get(led.o, ()):
            h = sum(r.new_part for r in self.credited(a, self.step_cycle, s.o // 64))
            total += min(x, s.last_cycle_posted - h) if self.R >= 9 else x
        return total

    def old_parts(self, a, c):
        """What the refunds credited since statement c was cut have taken from it."""
        return sum(r.refund_amount - r.new_part for r in self.credited(a, c + 1))

    # -- the rules of a closed day
    def last_statement(self, a, d):
        """The last statement of the account where day d is its due day."""
        v = self.ledger(a).cycles_closed
        return v - 1 if 1 <= v <= self.C and self.statement(a, v - 1).due_day == d else None

    def day_addition(self, a, d, cut):                      # INTEREST-020, -021, REFUND-084 to -086
        led = self.ledger(a)
        if self.auth(a).status == 1:
            u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]
            owed = led.posted_balance if led.grace else led.cycle_purchases - sum(r.new_part for r in self.credited(a, led.cycles_closed))
            led.interest_sum += max(0, owed - u)

    def due_test(self, a, d, cut):                          # STMT-045 to -052, REFUND-046 to -050
        led, c = self.ledger(a), self.last_statement(a, d)
        if c is None:
            return
        z = self.statement(a, c)
        asked = min(z.minimum_due, max(0, z.new_balance - self.old_parts(a, c))) if self.R >= 9 else z.minimum_due
        if asked <= led.cycle_payments:
            return
        led.past_due = 1
        if self.R >= 3:
            repeat = any(self.statement(a, j).late_fee for j in range(max(0, c - 5), c + 1))
            led.cycle_late_fee = min(asked, self.LATE_FEE_REPEAT if repeat else self.LATE_FEE_FIRST)
            led.posted_balance += led.cycle_late_fee

    def full_balance_test(self, a, d, cut):                 # INTEREST-032 to -035, REFUND-088, -089
        led, c = self.ledger(a), self.last_statement(a, d)
        if c is None:
            return
        z = self.statement(a, c)
        left = max(0, z.new_balance - self.old_parts(a, c))
        if left > led.cycle_payments:
            if not led.grace & FROM_START:
                led.interest_sum += (left - led.cycle_payments) * (z.due_day + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL

    def cycle_close(self, a, d, cut):                       # STMT-005 to -059, INTEREST-041 to -054
        s, led = self.auth(a), self.ledger(a)
        c = led.cycles_closed
        if s.status != 1 or s.cycle_day != date(d).day or c >= self.C:
            return
        t, i = self.statement(a, c), 0
        if self.R >= 8:
            t.interest_sum = led.interest_sum if led.grace else 0
            i = t.interest_sum * s.rate // 3_650_000
            led.posted_balance += i
        t.previous_balance = self.statement(a, c - 1).new_balance if c else 0
        t.purchases, t.purchase_count, t.new_balance = led.cycle_purchases, led.cycle_purchase_count, led.posted_balance
        t.closing_day, t.cut_day, t.cycle_index, t.status = d, cut, c, 1
        want = s.cycle_day + 23 if s.cycle_day <= 5 else s.cycle_day - 5
        t.due_day = next(k for k in range(cut + 21, cut + 60) if date(k).day == want)
        led.cycle_purchases, led.cycle_purchase_count, led.cycles_closed = 0, 0, c + 1
        if self.R >= 2:
            t.payments, t.late_fee = led.cycle_payments, led.cycle_late_fee
            t.flags = led.past_due | (led.grace & NOT_IN_FULL)
            b = t.new_balance
            t.minimum_due = 0 if b <= 0 else min(b, MOST, max(2_500, b // 100 + t.late_fee + i))
            led.cycle_payments, led.past_due, led.cycle_late_fee = 0, 0, 0
        led.interest_sum, led.grace = 0, led.grace >> 1
        if self.R >= 5:                                     # an older version leaves the bytes as they stand: N5 of SWITCH-034
            s.cycle_requests = 0                            # LIMIT-039
        if self.R >= 20:
            s.entry_points = 0                              # ENTRY-024

    # -- the end of a step for an account
    def move_block(self, a, s, led, closed, w):             # STANDIN-148 to -156
        block = s.byte38 >> 5
        if not block:
            return
        if block <= 4 and block + closed <= 4:
            s.byte38 += closed << 5
            return
        known = []
        for n in range(led.block_first - 1, s.window_base):
            q = self.approval(a, n)
            if q.response == 12 or q.response == 6 and q.legs & ADVISED:
                known.append(q.request_amount)
            elif q.response == 6:
                q.flags |= UNREPORTED
        if (len(known), sum(known)) != (s.byte38 & 31, s.standin_sum):
            w.standin_breaks += 1
        s.standin_sum = s.byte38 = led.block_first = 0

    def end_numbers(self, s):                               # TOKEN-056, -057, ENTRY-036
        first, today = date(self.START_DAY), date(self.last)
        month = 12 * (today.year - first.year) + today.month - first.month
        for cls in (1, 2, CARD):
            name, kind, state, last, merchant = self.word(s, cls)
            if state == ACTIVE and last < month:
                self.put(s, name, kind, ENDED, last, merchant)

    # -- a restart
    def load(self, table, epoch, disk=b'', committed=0, index=0):
        self.t[:], self.epoch = table, epoch
        if self.PRIOR_R:
            self.enter(epoch >= self.E)
        if self.R < 21:
            return self
        if committed % 32 or committed > 128 * self.A or disk is None or len(disk) < committed:
            raise Damaged('length')
        self.disk, self.committed, self.index = disk[:committed], committed, index
        for k in range(committed // 32):                    # NUMBER-035
            e = self.disk[32 * k:32 * k + 32]
            v, account, cls, binds, _, at = struct.unpack_from('<QIBBHQ', e)
            if self.entry(k, v, account, cls, binds, at) != e:
                raise Damaged('entry %d' % k)
            self.settled.add((account, cls))
            if binds:
                self.bound[v] = account
        return self

    # -- a statement shown as text
    def texts(self, a):
        """For each cut statement: rate, sum of the daily balances, interest, interest of the year to date, date or words."""
        rate, out = self.auth(a).rate, []
        for c in range(min(self.C, self.ledger(a).cycles_closed)):
            t = self.statement(a, c)
            i = t.interest_sum * rate // 3_650_000
            year = date(t.closing_day).year
            total = i + (out[-1][3] if out and date(self.statement(a, c - 1).closing_day).year == year else 0)
            avoid = None if t.new_balance <= 0 or rate == 0 else 'none' if t.flags & NOT_IN_FULL else str(date(t.due_day))
            out.append(('%d.%02d%%' % divmod(rate, 100), t.interest_sum, i, total, avoid))
        return out
