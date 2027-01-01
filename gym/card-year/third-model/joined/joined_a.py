"""Model A of the card year with every rules version that the design has (1 to 18, 20, 21) and a changed year, driven by tables.

What a version adds is a row with the versions it holds for: PARAMETERS (the run parameters and their ranges), F (the fields of the
slots), RECORDS (the record kinds), ZERO (the bytes that must be zero), ANSWERS (the response codes, the first row that applies
decides), APPROVAL_RULES and DAY_RULES (the settlement step, in order).  The rows and the functions they name are written from the
requirement lines of docs/intent/gym/card-year/rules/, whose numbers stand beside them.  Integers only, standard library only.
From version 13 on a step takes the approvals of a purchase together (settle_account).  What is judged again after a dispute is worked
out by the Book of ../disputes/disputes_refunds.py, which reads the table alone; the step around it stands here.

Model(R=21, A=2, ...).push(record); slot(h) is the 64 bytes of a slot, t the table, egress and dlq the output records.
Model(PRIOR_R=5, PRIOR_TAG=1, CHANGE_EPOCH=9, R=6, RUN_TAG=2, ...) is a changed year.
load(table, epoch) goes on from a table alone, at version 21 load(table, epoch, disk, committed, index) with the number file."""
import datetime
import os
import struct
import sys
import types
import zlib
for _d in 'disputes', 'front-of-path':
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', _d))
import evidence_a
import disputes_refunds

DAY_NS, NS = 86_400_000_000_000, 1_000_000_000
MOST, TOP = 99_999_999, 999                                 # the greatest amount; "and every later version"
VERSIONS = (*range(1, 19), 20, 21)
PAIRS = ((4, 5), (5, 6))                                    # SWITCH-057
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)
RECORDED, TAKEN, ADVISED, FINAL, SECOND_FINAL, BACK, ESTIMATE, EXTENDING = (1 << k for k in range(8))                 # APPROVAL.legs
NO_APPROVAL, OVER_CLEARED, AFTER_END, UNMATCHED, UNREPORTED = 1, 2, 4, 8, 32              # APPROVAL.flags
DAY = 86_400
FROM_START, NOT_IN_FULL = 1, 2                              # LEDGER.grace
OVER_REFUNDED, NOT_POSTED, AFTER_TEST, TAKE_BACK_REFUSED, PAID_SINCE = 1, 2, 4, 8, 16         # REFUND.marks
TAKEN_BACK, HELD_BACK = 2, 1                                # REFUND.state, PAYOUT.marks
PROVEN, CLAIMED, REFUSED = 1, 2, 3
CARD, MARK = 3, 128
NEVER_ISSUED, ACTIVE, ENDED = range(3)
ENDS = CLEARED, EXPIRED, REVERSED, SERVED                   # the states of an approval that is over and was not declined
DISPUTED, CREDITED, CREDITED_PART, DENIED, LAPSED, WITHDRAWN = range(1, 7)                # DISPUTE.state
NOT_OPEN, NO_SUCH_POSTING, DUPLICATE, TOO_LATE, NOTHING_LEFT = range(7, 12)
UPHELD, DENY, WITHDRAW = 1, 2, 3                            # DISPUTE.verdict
UNAUTHORIZED, NOT_AS_AGREED, NOT_CREDITED = 1, 3, 4         # DISPUTE.reason
IN_DISPUTE = 4                                              # STATEMENT.flags
RETURNED, OVERDUE, MISSED, FEE_AGAIN, RETURN_DAYS = 2, 1, 2, 4, 60                         # PAYMENT.state, its marks TOO_LATE, MINIMUM_MISSED and FEE_AGAIN, PAY-043
KEPT_DAYS, KEPT_STATEMENTS, HISTORY, SHUT = 92, 4, 24, -1 << 63                                # of HISTORY: PAY-035, -036
IN_OFFER = 16                                               # APPROVAL.flags
PROMOTIONAL, DEFERRED = 1, 2                                # OFFER.offer_kind
RUNNING, OFFER_ENDED, REFUSED_NOT_OPEN, REFUSED_RATE = range(1, 5)                        # OFFER.state
BOOK = disputes_refunds.Book

PARAMETERS = [  # name, default, lowest, highest, from version, to version
    ('A', 2, 1, 2**32, 1, TOP), ('START_DAY', 21_184, 1, 60_000, 1, TOP), ('DAYS', 31, 1, 3_660, 1, TOP),
    ('N', 4, 1, 65_535, 1, 6), ('N', 4, 1, 2_047, 7, TOP), ('I', 4, 1, 65_535, 1, TOP), ('RUN_TAG', 1, 1, 2**64 - 1, 1, TOP),
    ('LATE_FEE_FIRST', 3_000, 0, 65_535, 3, TOP), ('LATE_FEE_REPEAT', 4_100, 0, 65_535, 3, TOP), ('HOLD_DAYS', 7, 1, 3_660, 4, TOP),
    ('STANDIN_TIMER_MS', 2_000, 0, 2**32 - 2, 6, TOP), ('STANDIN_MAX_AMOUNT', 20_000, 0, MOST, 6, TOP),
    ('STANDIN_DAY_SUM', 50_000, 0, MOST, 6, TOP), ('STANDIN_DAY_COUNT', 5, 0, 255, 6, 16), ('STANDIN_DAY_COUNT', 5, 0, 31, 17, TOP),
    ('STANDIN_DAY2_SUM', 75_000, 0, MOST, 17, TOP), ('STANDIN_DAY3_SUM', 75_000, 0, MOST, 17, TOP), ('STANDIN_DAY4_SUM', 75_000, 0, MOST, 17, TOP),
    ('STANDIN_DAY2_COUNT', 8, 0, 31, 17, TOP), ('STANDIN_DAY3_COUNT', 8, 0, 31, 17, TOP), ('STANDIN_DAY4_COUNT', 8, 0, 31, 17, TOP),
    ('F', 4, 0, 65_535, 9, TOP), ('ENTRY_MAX_SWIPED', 50_000, 0, MOST, 20, TOP), ('ENTRY_MAX_KEYED', 20_000, 0, MOST, 20, TOP),
    ('ENTRY_MAX_ON_FILE', 100_000, 0, MOST, 20, TOP), ('ENTRY_MAX_ONLINE', 50_000, 0, MOST, 20, TOP), ('ENTRY_POINTS', 100, 0, 255, 20, TOP),
    ('D', 8, 0, 65_535, 11, TOP), ('ESTIMATE_DAYS', 30, 1, 3_660, 13, TOP), ('ESTIMATE_LIFE_DAYS', 90, 1, 3_660, 13, TOP),
    ('PAYOUT_DAYS', 5, 0, 6, 14, TOP), ('PAYOUT_CYCLES', 6, 0, 255, 14, TOP), ('PLACES', 0, 0, 65_535, 15, TOP), ('OFFERS', 0, 0, 1, 16, TOP)]       # PLACES 0: the least
CEILING = {3: 'ENTRY_MAX_SWIPED', 4: 'ENTRY_MAX_KEYED', 5: 'ENTRY_MAX_ON_FILE', 6: 'ENTRY_MAX_ONLINE'}

F = {  # name: (offset, width, signed)
    'WORLD': dict(run_tag=(0, 8, 0), last_settle_ns=(8, 8, 0), windows_settled=(16, 4, 0), days_closed=(20, 4, 0),
                  ticks_ignored=(24, 4, 0), recon_breaks=(28, 4, 0), standin_breaks=(32, 4, 0)),
    'AUTH': dict(status=(0, 1, 0), cycle_day=(1, 1, 0), window_base=(2, 2, 0), window_next=(4, 2, 0), rate=(6, 2, 0), open_to_buy=(8, 8, 1),
                 decision_log=(16, 8, 0), credit_limit=(24, 4, 0), holds_window=(28, 4, 0), standin_sum=(32, 4, 0), network_next=(36, 2, 0),
                 byte38=(38, 1, 0), entry_points=(39, 1, 0), request_limit=(40, 2, 0), cycle_requests=(42, 2, 0), limit_next=(44, 2, 0), stated_day=(46, 2, 0),
                 token_1=(48, 4, 0), token_2=(52, 4, 0), card_left=(56, 4, 1), card_word=(60, 4, 0)),
    'LEDGER': dict(posted_balance=(0, 8, 1), confirmed_holds=(8, 8, 1), cycle_purchases=(16, 8, 1), cycles_closed=(24, 2, 0),
                   cycle_purchase_count=(26, 2, 0), block_first=(28, 2, 0), opening_day=(30, 2, 0), payments_u48=(32, 6, 0), payment_next=(38, 2, 0),
                   returned_interest=(32, 8, 1),
                   interest_sum=(40, 8, 1), cycle_payments=(48, 8, 1), past_due=(56, 1, 0), grace=(57, 1, 0), cycle_late_fee=(58, 2, 0)),
    'STATEMENT': dict(previous_balance=(0, 8, 1), purchases=(8, 8, 1), new_balance=(16, 8, 1), closing_day=(24, 4, 0), cut_day=(28, 4, 0),
                      due_day=(32, 4, 0), purchase_count=(36, 2, 0), cycle_index=(38, 2, 0), status=(40, 1, 0), flags=(41, 1, 0),
                      late_fee=(42, 2, 0), minimum_due=(44, 4, 0), payments=(48, 8, 1), interest_sum=(56, 8, 1)),
    'APPROVAL': dict(legs=(0, 1, 0), presentation=(1, 1, 0), mcc=(2, 2, 0), request_amount=(4, 4, 0), request_s=(8, 4, 0), merchant=(12, 4, 0),
                     clearing_amount=(16, 4, 0), clearing_s=(20, 4, 0), parts=(24, 4, 0), reversed_amount=(28, 4, 0),
                     last_cycle_posted=(32, 4, 0), first_number=(44, 2, 0), first_day=(46, 2, 0), state=(48, 1, 0), response=(49, 1, 0), flags=(50, 1, 0), last_cycle=(51, 1, 0),
                     hold=(52, 4, 0), posted=(56, 4, 0), settled_s=(60, 4, 0)),
    'REFUND': dict(legs=(0, 1, 0), reason=(1, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0),
                   take_back_s=(20, 4, 0), take_back_amount=(24, 4, 0), debit=(28, 4, 0), raised=(32, 4, 0), stays=(36, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0),
                   taken_back_cycle=(51, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0), taken_back_day=(60, 4, 0)),
    'PAYOUT': dict(legs=(0, 1, 0), request_s=(4, 4, 0), state=(48, 1, 0), marks=(49, 1, 0), cycle=(50, 1, 0), day=(52, 4, 0), amount=(56, 8, 0),
                   received_day=(52, 4, 0), ended=(56, 4, 0)),  # a request place has the last two, the others day and amount: PAYOUT-026, -027
    'PAYMENT': dict(legs=(0, 1, 0), returns_refused=(2, 2, 0), amount=(4, 4, 0), refused_count=(8, 4, 0), sum0=(12, 4, 0), sum1=(36, 4, 0), sum2=(60, 4, 0), refused_sum=(16, 8, 0), paid_ns=(24, 8, 0),
                    held=(32, 4, 0), interest_added=(40, 8, 1), state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 2, 0), credited_day=(52, 2, 0),
                    returned_cycle=(54, 2, 0), returned_day=(56, 2, 0), fee_charged=(58, 2, 0)),                                                 # PAY-033, -034
    'HISTORY': {**{f'balance{k}': (16 * k, 8, 1) for k in range(4)}, **{f'purchases{k}': (16 * k + 8, 8, 1) for k in range(4)},
                **{f'missing{k}': (16 * k, 8, 1) for k in range(4)}, **{f'charged{k}': (16 * k + 8, 7, 0) for k in range(4)},
                **{f'next_charged{k}': (16 * k + 15, 1, 0) for k in range(4)}},
    'OFFER': dict(received=(0, 1, 0), offer_kind=(1, 1, 0), rate=(2, 2, 0), least_amount=(4, 4, 0), window_cycles=(8, 1, 0), further_cycles=(9, 1, 0),
                  state=(10, 1, 0), grace=(11, 1, 0), first_day=(12, 2, 0), last_day=(14, 2, 0), end_day=(16, 2, 0), offer_interest_sum=(24, 8, 1),
                  offer_balance=(40, 8, 1), offer_purchases=(48, 8, 1), accrued_sum=(56, 8, 1)),                                                 # OFFER-027
    'OFFER_STATEMENT': dict(offer_balance=(0, 8, 1), offer_purchases=(8, 8, 1), offer_paid=(16, 8, 1), offer_interest_sum=(24, 8, 1), accrued_sum=(32, 8, 1),
                            status=(40, 1, 0), flags=(41, 1, 0)),                                                                                # OFFER-030
    'DISPUTE': {f: w for f, w in disputes_refunds.F['DISPUTE'].items()},                  # DISP-011 to -019
}

RECORDS = {  # category_code: (from version, the slot it is addressed to, the greatest amount, the function that applies it)
    1: (1, 'AUTH', MOST, 'account_open'), 2: (1, 'AUTH', MOST, 'auth_decide'), 3: (1, 'APPROVAL', MOST, 'auth_record'),
    4: (1, 'APPROVAL', MOST, 'clearing'), 5: (2, 'LEDGER', MOST, 'payment'), 6: (5, 'AUTH', 65_535, 'limit_set'),
    7: (6, 'APPROVAL', MOST, 'advice'), 8: (7, 'APPROVAL', MOST, 'reversal'), 11: (9, 'REFUND', MOST, 'refund'),
    9: (11, 'DISPUTE', MOST, 'claim'), 10: (11, 'DISPUTE', MOST, 'verdict'), 12: (12, 'AUTH', MOST, 'credential'),
    14: (14, 'PAYOUT', 1, 'payout_request'), 15: (14, 'REFUND', MOST, 'take_back_record'), 16: (16, 'OFFER', MOST, 'rate_offer'),
    17: (17, 'AUTH', MOST, 'late_answer')}
PLACED = {5: (15, 'PAYMENT', MOST, 'placed_payment'), 20: (15, 'PAYMENT', MOST, 'payment_return')}              # from version 15 on
LEGS = 2, 3
NAMES_AN_APPROVAL = 2, 3, 4, 7, 8, 17

ZERO = [  # category_code, from version, to version, the record bytes that must be zero
    (1, 1, 7, range(65, 128)), (1, 8, TOP, (65, *range(68, 128))),
    *((k, 1, 5, range(80, 128)) for k in LEGS), *((k, 6, 9, range(84, 128)) for k in LEGS), *((k, 10, 12, (86, 87, *range(96, 128))) for k in LEGS),
    *((k, 13, TOP, (86, 87, 96, *range(100, 128))) for k in LEGS), (9, 1, TOP, (75, *range(80, 128))), (10, 1, TOP, (*range(68, 72), *range(73, 128))),
    (4, 1, 6, range(80, 128)), (4, 7, TOP, range(82, 128)), (5, 1, TOP, range(70, 128)), (6, 1, TOP, range(64, 128)),
    (7, 1, TOP, range(80, 128)), (8, 1, TOP, range(80, 128)), (11, 1, TOP, range(80, 128)), (12, 1, TOP, (67, *range(72, 128))),
    (14, 1, TOP, range(68, 128)), (15, 1, TOP, range(69, 128)), (17, 1, TOP, range(84, 128)),
    (20, 1, TOP, (70, 71, *range(80, 128))), (16, 1, TOP, range(73, 128))]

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
    (2, 1, TOP, lambda f: f.amount > f.left and f.amount),                                # an amount of 0 asks for no credit: KINDS of version 13
    (1, 1, TOP, lambda f: True)]

APPROVAL_RULES = [  # from version, to version, rule: LIFE-072
    (1, TOP, 'confirm'), (1, 6, 'post_whole'), (7, TOP, 'post_parts'), (7, TOP, 'release'), (7, TOP, 'over_clearing'), (4, TOP, 'expire')]
DAY_RULES = [  # the rules of a closed day, each for every account before the next: INTEREST-019, REFUND-034
    (8, TOP, 'day_addition'), (2, TOP, 'due_test'), (8, TOP, 'full_balance_test'), (11, TOP, 'silence'),
    (14, TOP, 'asked_payout'), (1, TOP, 'cycle_close')]

CODE_OPENS = {1: 1, 6: 6, 12: 17}                           # response code: from this version on it opens a hold
FITS = {1: 2, 2: 5, 3: 6}                                   # kind of a token: the one entry mode it is good for (TOKEN-029)


class Refused(Exception):
    """Run parameters that the card year does not accept."""


def closing(d, day):
    """The first day from d on whose day of the month is `day`."""
    return next(k for k in range(d, d + 32) if date(k).day == day)


def later(d, day, n):
    """The closing day n cycles after the closing day d."""
    return later(closing(d + 1, day), day, n - 1) if n else d


def split(P, S, O, m, turned):
    """What of the payments P of a cycle the offer part and the standard part of the last statement get: OFFER-046, -047."""
    least = min(P, m)
    to_offer = min(least, O)
    to_standard, rest = least - to_offer, P - least
    if turned:
        x = min(rest, O - to_offer)
        return to_offer + x, to_standard + min(rest - x, S - to_standard)
    x = min(rest, S - to_standard)
    return to_offer + min(rest - x, O - to_offer), to_standard + x


class Undecided(Exception):
    """What a run asks for that no line says: payments-design.md §19, questions 5 and 6."""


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


class Reading:
    """A table as the Book of ../disputes/disputes_refunds.py reads it."""

    def __init__(self, m):
        self.C, self.START_DAY, self.FIRST, self.REPEAT = m.C, m.START_DAY, m.LATE_FEE_FIRST, m.LATE_FEE_REPEAT
        self.ledger, self.statement, self.auth, self.disputes, self.credited, self.slot = m.ledger, m.statement, m.auth, m.disputes, m.credited, m.at
        self.places, self.R, self.went_back, self.unjudged, self.payouts = m.places, m.R, m.went_back, m.unjudged, m.payouts


class Judged:
    """A cut statement as it would be without the payments that came back (PAY-195 to -198): the fields are worked out when the Book asks for them."""

    def __init__(self, book, k, z, sum_):
        self.book, self.k, self.z, self.interest_sum = book, k, z, sum_

    def __getattr__(self, name):
        if name == 'new_balance':
            x = self.book.recount(self.k)
        elif name == 'flags':
            x = self.z.flags & ~NOT_IN_FULL | NOT_IN_FULL * self.book.failed(self.k)
        else:
            return getattr(self.z, name)
        setattr(self, name, x)
        return x


class Piece:
    """One of the two refunds that a refund counts as when a part of it stays (PAYOUT-144)."""

    def __init__(self, r, amount, new, **more):
        self.r = r
        self.__dict__.update(refund_amount=amount, debit=0, new_part=new, **more)

    def __getattr__(self, name): return getattr(self.r, name)


def older_credits(book, new): return [e for e in book.credits(book.v) if e is not new]


class TakenBack(BOOK):
    """The Book with refunds that were taken back: they came off for the statements and the days on which they stood (PAYOUT-137, -138), and
    `least` is the reading for the minimum (PAYOUT-044)."""

    def __init__(self, m, a):
        super().__init__(m, a)
        self.stand, self.back_ = self.rs, m.went_back(a)
        self.kept_payments = [y for _, y in m.places(a) if y.state]
        self.bounced = [y for y in self.kept_payments if y.state == RETURNED and all(y is not x and y.o != x.o for x in m.unjudged)]
        self.payouts = [y for y in m.payouts(a) if y.state] if self.bounced else []
        for k in range(min((y.credited_cycle for y in self.bounced), default=self.v), len(self.st)):
            of = [y for y in self.bounced if y.credited_cycle <= k < y.returned_cycle]
            if of:                                          # each has the same sum
                self.st[k] = Judged(self, k, self.st[k], getattr(of[0], 'sum%d' % (k - of[0].credited_cycle)))

    def recount(self, k):                                   # PAY-196
        st = self.st
        return (sum(st[c].purchases for c in range(k + 1)) - sum(y.amount for y in self.kept_payments if y.credited_cycle <= k and all(y is not x for x in self.bounced))
                - sum(r.refund_amount - r.debit for r in self.stand if r.credited_cycle <= k)
                - sum(r.refund_amount - r.debit for r in self.back_ if r.credited_cycle <= k < r.taken_back_cycle)
                - sum(d.credited for d in self.ds if d.credited and d.closed_cycle <= k) + sum(y.amount for y in self.payouts if y.cycle <= k)
                + sum(self.J(h, k) for h in range(k + 1)) + sum(self.K(h, k) for h in range(k)))

    def failed(self, k):                                    # PAY-197: the whole-balance test of cycle k, without the payments that came back
        if not k:
            return False
        i, due = k - 1, self.st[k - 1].due_day
        in_time = sum(y.amount for y in self.kept_payments if y.credited_cycle == k and y.credited_day <= due and all(y is not x for x in self.bounced))
        return in_time < self.B(i, k) and not (self.B(i, k) < self.B(i, i) and super().paid(i) - self.came_back(i) >= self.B(i, k))

    def came_back(self, i): return sum(y.amount for y in self.bounced if y.credited_cycle == i + 1)

    def fee(self, i):                                       # PAY-188
        late = any(y.fee_charged for y in self.bounced if y.returned_cycle == i + 1 and not y.marks & FEE_AGAIN)
        return sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1 and not y.marks & FEE_AGAIN) + (0 if late else super().fee(i))

    def paid(self, i):                                      # PAY-189
        return super().paid(i) - self.came_back(i)

    def off(self, i, least):                                # the refunds whose old part is off statement i
        rs = self.rs + [r for r in self.back_ if least or r.taken_back_day >= self.st[i].due_day]
        return [r for r in rs if r.credited_cycle == i + 1 and not r.marks & AFTER_TEST]

    def old(self, i, app=None, least=False):
        return sum(r.refund_amount - r.debit - r.new_part for r in self.off(i, least) if app in (None, r.approval_slot))

    def charged(self, i, app, least=False):
        before = [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i and r.approval_slot == app]
        if not self.named(app) and not before and not any(r.approval_slot == app for r in self.off(i, least)):
            return None
        q = self.m.slot(app)
        return max(0, q.posted - (q.last_cycle_posted if q.last_cycle > i else 0) - sum(r.refund_amount - r.debit for r in before) - self.old(i, app, least))

    def lives(self, i=None, day=None, least=False):
        def rest(d, x):
            there = day is not None and [r for r in self.on(day) if r.credited_day <= day] or []
            if i is not None:
                there = there + [r for r in self.rs + [r for r in self.back_ if r.taken_back_cycle > i] if r.credited_cycle <= i] + self.off(i, least)
            since = lambda rs: [r for r in rs if r.approval_slot == d.approval_slot and r.credited_day >= self.m.START_DAY + d.opened_on]
            there = since(there)
            return min(x, d.disputed - disputes_refunds.returned(d, since(self.stand), there)) if d.refunded and there else x
        return rest

    def on(self, day): return self.stand + [r for r in self.back_ if r.credited_day <= day < r.taken_back_day]

    def fresh_left(self, j, app, day):
        keep, self.rs = self.rs, self.on(day)
        x = super().fresh_left(j, app, day)
        self.rs = keep
        return x

    def on_day(self, j, from_start, app, day, new_only=False):
        if new_only or self.back(j, from_start, day) is None:
            keep, self.rs = self.rs, self.on(day)
            x = super().on_day(j, from_start, app, day, new_only)
            self.rs = keep
            return x
        was = self.charged(j - 1, app)
        return None if was is None and not any(r.approval_slot == app for r in self.on(day)) else \
            (self.m.slot(app).posted if was is None else was) + self.fresh_left(j, app, day)

    def out_of(self, j, q, credits, bought=False):
        """What the disputes keep out of a figure of day q of cycle j: of its balance, or of its purchases."""
        mine = lambda d: not bought or d.shown_on == j and d.reason != NOT_CREDITED
        some = [d for d in credits if mine(d)] + [d for d in self.ds if d.marks & disputes_refunds.A.SET_ASIDE and mine(d) and all(d is not e for e in credits)]
        here = [d for d in some if self.in_sum(d, j, not bought, q)]
        due = self.st[j - 1].due_day if j and bought else 0
        aside = [d for d in here if self.aside_on(d, max(q, due) if d.shown_on < j or d.reason == NOT_CREDITED else q)]
        return sum(disputes_refunds.left_out(aside, [d for d in credits if any(d is e for e in here)], lambda app: self.on_day(j, not bought, app, q, bought),
                                             lives=self.lives(None if bought else self.back(j, not bought, q), q)).values())

    def left_out(self, i, t, missing=False, least=False):
        mine = (lambda d: d.reason == NOT_CREDITED and d.shown_on == i + 1) if missing else (lambda d: d.shown_on <= i)

        def most(app):
            x = self.charged(i, app, least)
            return None if x is None else max(0, x - sum(d.credited for d in self.ds if d.approval_slot == app and d.credited and d.closed_cycle <= i))
        return sum(disputes_refunds.left_out([d for d in self.counts(i) if mine(d)], [d for d in self.credits(t) if mine(d) and d.closed_cycle > i], most,
                                             lives=self.lives(i, least=least)).values())

    def cap(self, i, t):
        x, r = self.asked(i, t) + self.old(i) + self.left_out(i, t), self.old(i, least=True)
        x -= r + self.left_out(i, t, least=True)
        return max(0, min(x, disputes_refunds.minimum8(x + r, self.AF(i, i - 1, t) if i else 0, self.AJ(i, i, t))))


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
        if R >= 14 and self.PAYOUT_CYCLES == 1:             # PAYOUT-002
            raise Refused('PAYOUT_CYCLES')
        if R >= 12 and (self.A - 1) // self.I > MOST:
            raise Refused('I')
        self.C = len({(date(d).year, date(d).month) for d in range(self.START_DAY, self.START_DAY + self.DAYS)})
        self.L0, self.S0, self.P0 = 1 + self.A, 1 + 2 * self.A, 1 + self.A * (2 + self.C)
        self.Q0 = self.P0 + self.A * self.N                 # the first REFUND slot, or the end of the table
        self.D0 = self.Q0 + self.A * self.F                 # the first DISPUTE slot
        self.Y0 = self.D0 + self.A * self.D                 # the first PAYOUT slot
        self.asked, aged = (-(-self.DAYS // (self.PAYOUT_DAYS + 1)), -(-self.C // self.PAYOUT_CYCLES) if self.PAYOUT_CYCLES else 0) if R >= 14 else (0, 0)
        self.Y = (1 + self.asked + aged) * (R >= 14)        # PAYOUT-008
        self.M0 = self.Y0 + self.A * self.Y                 # the first PAYMENT slot: BASE
        if R >= 15:
            self.PLACES = self.PLACES or 2 * self.C + 51
            if self.PLACES < 2 * self.C + 51:
                raise Refused('PLACES')
        self.H0 = self.M0 + self.A * (self.PLACES + 1) * (R >= 15)
        self.O0 = self.H0 + self.A * HISTORY * (R >= 15)    # the first OFFER slot
        self.Z0 = self.O0 + self.A * self.OFFERS            # the first OFFER_STATEMENT slot
        self.slot_count = self.Z0 + self.A * self.C * self.OFFERS
        self.records = {**RECORDS, **PLACED} if R >= 15 else RECORDS
        self.cases, self.unjudged = {}, []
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
                                     ('APPROVAL', self.Q0), ('REFUND', self.D0), ('DISPUTE', self.Y0), ('PAYOUT', self.M0), ('PAYMENT', self.H0),
                                     ('HISTORY', self.O0), ('OFFER', self.Z0), ('OFFER_STATEMENT', self.slot_count)) if h < end)

    def slot(self, h): return bytes(self.t[64 * h:64 * h + 64])
    def at(self, h): return Slot(self.t, h, self.kind(h))
    def world(self): return Slot(self.t, 0, 'WORLD')
    def auth(self, a): return Slot(self.t, 1 + a, 'AUTH')
    def ledger(self, a): return Slot(self.t, self.L0 + a, 'LEDGER')
    def statement(self, a, c): return Slot(self.t, self.S0 + a * self.C + c, 'STATEMENT')
    def approval(self, a, n): return Slot(self.t, self.P0 + a * self.N + n, 'APPROVAL')
    def refunds(self, a): return [Slot(self.t, self.Q0 + a * self.F + k, 'REFUND') for k in range(self.F)]
    def payouts(self, a): return [self.payout(a, y) for y in range(1, self.Y)]

    def went_back(self, a):
        """What refunds were taken back of: of one of which a part stays only the rest (PAYOUT-144)."""
        return [Piece(r, x, min(r.new_part, x)) if r.stays else r for r in self.refunds(a) if r.state == TAKEN_BACK and (x := r.refund_amount - r.debit - r.stays)]
    def offer(self, a): return Slot(self.t, self.O0 + a, 'OFFER')
    def offer_statement(self, a, c): return Slot(self.t, self.Z0 + a * self.C + c, 'OFFER_STATEMENT')
    def payout(self, a, y): return Slot(self.t, self.Y0 + a * self.Y + y, 'PAYOUT')

    def places(self, a):
        """[(number, place)] of the payments of an account that have come, or whose return has."""
        first = self.M0 + a * (self.PLACES + 1)
        return [(m, Slot(self.t, first + m, 'PAYMENT')) for m in range(self.PLACES) if self.t[64 * (first + m)]] if self.R >= 15 else []

    def figure(self, a, d): return Slot(self.t, self.H0 + a * HISTORY + d % KEPT_DAYS // 4, 'HISTORY'), d % KEPT_DAYS % 4
    def figures(self, a): return Slot(self.t, self.H0 + a * HISTORY + HISTORY - 1, 'HISTORY')
    def known(self, a, c, f): return getattr(self.figures(a), f'{f}{c % KEPT_STATEMENTS}')
    def note(self, a, c, f, v): setattr(self.figures(a), f'{f}{c % KEPT_STATEMENTS}', v)

    def held(self, a, day):                                 # the held money of an account on a day
        return sum(y.held for _, y in self.places(a) if y.state == 1 and day - y.credited_day <= RETURN_DAYS)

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
            getattr(self, self.records[u(rec, 20, 2)][3])(rec)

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
        first, slot, most, _ = self.records.get(k, (TOP, None, 0, None))
        least = 0 if self.R >= 13 and (k in LEGS and r[97] == 2 or k == 7) or self.R >= 17 and k == 17 else 1
        if self.R < first or not r[44] & 1 or not self.OPEN_NS <= u(r, 8, 8) < self.END_NS or not least <= x <= most or self.kind(h) != slot:
            return False
        if any(any(r[b] for b in places) for kind, first, last, places in ZERO if kind == k and first <= self.R <= last):
            return False
        acc, app = u(r, 64, 4), u(r, 68, 4)
        if k in NAMES_AN_APPROVAL and not (1 <= acc <= self.A and self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1
                                           and h == (acc if slot == 'AUTH' else app)):
            return False
        if k in LEGS and self.R >= 13 and not (r[97] < 2 and u(r, 98, 2) == 0 or r[97] == 2 and u(r, 98, 2) < (app - self.P0) % self.N):
            return False
        if k in LEGS and self.R >= 10 and not self.presented(r) or not self.second_value(k, h, acc, u(r, 32, 8)):
            return False
        if slot == 'PAYMENT':
            m = u(r, 68, 2)
            return 1 <= acc <= self.A and h == self.M0 + (acc - 1) * (self.PLACES + 1) + min(m, self.PLACES)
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

    def fits_9(self, r):
        h, acc, app, reason, part = u(r, 16, 4), u(r, 64, 4), u(r, 68, 4), r[72], r[73]
        if (h - self.D0) // self.D != acc - 1 or r[74] > self.C or not self.START_DAY <= u(r, 76, 4) < self.START_DAY + self.DAYS:
            return False
        if reason == NOT_CREDITED:
            return app == part == 0
        return reason in (UNAUTHORIZED, NOT_AS_AGREED) and part <= 31 and self.P0 <= app < self.Q0 and (app - self.P0) // self.N == acc - 1

    def fits_10(self, r):
        return (u(r, 16, 4) - self.D0) // self.D == u(r, 64, 4) - 1 and r[72] in (UPHELD, DENY, WITHDRAW)

    def fits_14(self, r):                                   # PAYOUT-012, -013
        return divmod(u(r, 16, 4) - self.Y0, self.Y) == (u(r, 64, 4) - 1, 0)

    def fits_15(self, r):                                   # PAYOUT-017
        return (u(r, 16, 4) - self.Q0) // self.F == u(r, 64, 4) - 1

    def fits_16(self, r):                                   # OFFER-013 to -018
        acc, kind = u(r, 64, 4), r[68]
        return (1 <= acc <= self.A and u(r, 16, 4) == self.O0 + acc - 1 and kind in (PROMOTIONAL, DEFERRED) and 1 <= r[69] <= 12 and 6 <= r[72] <= 36
                and u(r, 70, 2) <= 10_000 * (kind == PROMOTIONAL))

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
            s.stated_day = u(r, 8, 8) // DAY_NS - self.START_DAY + 2 if self.R >= 18 else 0                              # OPEN-027
            s.rate = u(r, 66, 2) if self.R >= 8 else 0

    def auth_record(self, r):
        s = self.at(u(r, 16, 4))
        if self.R >= 13 and r[97] == 2 and s.first_number == 0:
            s.first_number = u(r, 98, 2) + 1
        if s.legs & RECORDED:
            return
        s.legs |= RECORDED
        s.request_amount, s.request_s, s.merchant, s.mcc = u(r, 24, 8), self.sec(r), u(r, 72, 4), u(r, 76, 2)
        if self.R >= 10:                                    # FRONT-040, ENTRY-027
            marked = self.R >= 20 and self.cls(u(r, 32, 8)) == CARD and s.posted == 0
            s.presentation = r[84] + 8 * (r[85] >> 1) + 32 * result(r) + MARK * marked
        if self.R >= 13:
            s.legs |= (0, ESTIMATE, ESTIMATE | EXTENDING)[r[97]]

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
        if not s.legs & 1:                                  # a take-back may have come first
            s.legs, s.approval_slot, s.refund_amount, s.refund_s, s.merchant = s.legs | 1, u(r, 68, 4), u(r, 24, 8), self.sec(r), u(r, 72, 4)

    def take_back_record(self, r):                          # PAYOUT-031, -032
        s = self.at(u(r, 16, 4))
        if not s.legs & 2:
            s.legs, s.reason, s.take_back_s, s.take_back_amount = s.legs | 2, r[68], self.sec(r), u(r, 24, 8)

    def payout_request(self, r):                            # PAYOUT-029, -030
        s = self.at(u(r, 16, 4))
        if not s.legs:
            s.legs, s.request_s = 1, self.sec(r)

    def claim(self, r):
        d = self.at(u(r, 16, 4))
        said = dict(reason=r[72], part=r[73], approval_slot=u(r, 68, 4), claim_amount=u(r, 24, 8), shown_on=r[74], posted_on=u(r, 76, 4) - self.START_DAY)
        if d.legs & 1:
            d.legs |= 4 * any(getattr(d, f) != x for f, x in said.items())
            return
        d.legs, d.claim_s = d.legs | 1, self.sec(r)
        for f, x in said.items():
            setattr(d, f, x)

    def verdict(self, r):
        d = self.at(u(r, 16, 4))
        if d.legs & 2:
            d.legs |= 8 * ((d.verdict, d.verdict_amount) != (r[72], u(r, 24, 8)))
            return
        d.legs, d.verdict, d.verdict_amount, d.verdict_s = d.legs | 2, r[72], u(r, 24, 8), self.sec(r)

    def rate_offer(self, r):                                # OFFER-023 to -025
        o = self.at(u(r, 16, 4))
        if not o.received:
            o.received, o.offer_kind, o.rate, o.least_amount, o.window_cycles, o.further_cycles = 1, r[68], u(r, 70, 2), u(r, 24, 8), r[69], r[72]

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

    def placed_payment(self, r):                            # PAY-021 to -027
        y, x, t = self.at(u(r, 16, 4)), u(r, 24, 8), u(r, 8, 8)
        same = (y.amount, y.paid_ns) == (x, t)
        if u(r, 68, 2) >= self.PLACES or y.legs & 1 and not same:
            y.refused_count, y.refused_sum = y.refused_count + 1, y.refused_sum + x
        elif not y.legs & 1:
            if y.legs and not same:                         # the return that waits speaks of another payment
                y.returns_refused, y.legs = min(65_535, y.returns_refused + 1), 0
            y.legs, y.amount, y.paid_ns = y.legs | 1, x, t

    def payment_return(self, r):                            # PAY-028 to -031
        y, x, t = self.at(u(r, 16, 4)), u(r, 24, 8), u(r, 72, 8)
        if u(r, 68, 2) >= self.PLACES or y.legs & 2 or y.legs and (y.amount, y.paid_ns) != (x, t):
            y.returns_refused = min(65_535, y.returns_refused + 1)
        else:
            y.legs, y.amount, y.paid_ns = y.legs | 2, x, t

    def window(self, led):
        if self.R >= 15:
            return 0                                        # bytes 32 to 39 are the interest that returns added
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
        f.controlled = 0 < x > s.card_left or kind in (6, 7) and lock != u(r, 72, 4)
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
        self.find(S, w.last_settle_ns)
        rules, self.added, self.fresh_money, self.undone, self.new2, self.late2 = self.rows(APPROVAL_RULES), {}, {}, {}, {}, {}
        for a in range(self.A):
            led = self.ledger(a)
            self.window_close(a, w, led)
            if self.R >= 13:
                self.settle_account(a, led)
            for n in range(self.N if self.R < 13 else 0):
                s = self.approval(a, n)
                if any(self.t[s.o:s.o + 64]):               # no rule applies to an untouched slot
                    self.settle_approval(a, s, led, rules)
            if self.runs(a):
                self.new_debits(a, led)
            if self.R >= 15:
                self.payments_and_returns(a, led)
            elif x := self.window(led):                     # the payments
                led.payments_u48 -= x
                self.pay_in(a, led, x)
            self.step_cycle = led.cycles_closed
            for r in self.refunds(a):
                if r.legs & 1 and r.state == 0:
                    self.credit(a, r, led)
            q = self.payout(a, 0) if self.R >= 14 else None
            if q and q.legs and not q.state:                # PAYOUT-047
                q.state, q.received_day = 1, (S - 1) // DAY_NS
            self.late2[a] = 0, 0
            done = [r.o for r in self.refunds(a) if r.legs & 2 and r.state != TAKEN_BACK and self.take_back(a, r, led)]
            self.undone[a] = [r for r in self.went_back(a) if r.o in done]
            self.fresh_money[a] = self.kept(a, led)
            self.claims(a)
            if self.OFFERS:
                self.take_in(a)
                if self.offer(a).state in (RUNNING, OFFER_ENDED) and (self.disputed(a) or any(y.state == RETURNED for _, y in self.places(a))):
                    raise Undecided('a dispute or a returned payment beside an offer')                                    # OFFER-134
        for d in range(self.first, self.last):
            for rule in self.rows(DAY_RULES):
                for a in range(self.A):
                    rule(a, d, self.last)
        closed = self.last - self.first
        for a in range(self.A):
            s, led = self.auth(a), self.ledger(a)
            s.open_to_buy = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.last)
            if closed and 6 <= self.R <= 16:
                s.standin_sum = s.byte38 = 0
            if closed and self.R >= 17:
                self.move_block(a, s, led, closed, w)
            if self.R >= 12:
                self.end_numbers(s)
        w.last_settle_ns, w.windows_settled, w.days_closed = S, w.windows_settled + 1, w.days_closed + closed

    def find(self, S, before):                              # OPEN-005
        for a in range(self.A if self.R >= 18 else 0):
            s, led = self.auth(a), self.ledger(a)
            if s.status == 1 and led.opening_day == 0:
                day = min((S - 1) // DAY_NS, max(self.START_DAY + s.stated_day - 2, before // DAY_NS))
                led.opening_day = day - self.START_DAY + 2

    def open_on(self, a, d):                                # OPEN-033: on a closed day; below version 18 on every one of the step
        return self.auth(a).status == 1 and (self.R < 18 or d >= self.opened(a))

    def opened(self, a): return self.START_DAY + self.ledger(a).opening_day - 2

    def pay_in(self, a, led, x):
        again = self.credited_now(a) if self.R >= 11 else []
        before = self.book(a).kept() if again else None
        taken = self.taken(a)
        led.posted_balance, led.cycle_payments = led.posted_balance - x, led.cycle_payments + x
        self.less(a, led, x, taken)
        if again:                                           # a payment after a credit of the same cycle: judged again
            self.set_right(a, again[0], before, self.first - 1)

    # -- payments with a place each: PAY-039 to -048, -060 to -074
    def payments_and_returns(self, a, led):
        f, v = self.first, led.cycles_closed
        self.unjudged = []
        back = self.back(a, led, f)                         # first what was credited before: new money is then weighed against it
        for _, y in self.places(a):
            if y.legs & 1 and not y.state:
                y.held = max(0, y.amount - max(0, led.posted_balance + led.confirmed_holds))
                y.state, y.credited_cycle, y.credited_day = 1, v, f
                if v and f <= self.statement(a, v - 1).due_day:
                    self.note(a, v - 1, 'missing', self.known(a, v - 1, 'missing') - y.amount)
                self.pay_in(a, led, y.amount)
        back = [y for _, y in sorted(back + self.back(a, led, f), key=lambda p: p[0])]
        if back:
            if self.disputed(a):
                self.judge_disputed(a, f, back)
            else:
                self.judge_again(a, f, back)
            self.test_minimum_again(a, f, back)

    def back(self, a, led, f):
        back = []
        for m, y in self.places(a):
            if y.state == 1 and y.legs == 3 and not y.marks & OVERDUE:
                if f - y.credited_day > RETURN_DAYS:
                    y.marks |= OVERDUE
                else:
                    y.state, y.returned_cycle, y.returned_day = RETURNED, led.cycles_closed, f
                    led.posted_balance += y.amount
                    back.append((m, y))
                    self.unjudged.append(y)
        return back

    def shift(self, a, d, x):
        s, k = self.figure(a, d)
        if getattr(s, f'balance{k}') != SHUT:
            setattr(s, f'balance{k}', getattr(s, f'balance{k}') + x)

    def judge_again(self, a, f, back):
        led, rate = self.ledger(a), self.auth(a).rate
        v, k0 = led.cycles_closed, min(y.credited_cycle for y in back)
        on = lambda d, name: getattr(self.figure(a, d)[0], f'{name}{self.figure(a, d)[1]}')
        for y in back:
            for d in range(y.credited_day, f):
                self.shift(a, d, y.amount)
            for c in range(max(0, k0 - 1), v):              # it had lowered what was missing: credited before the cut, or by the due day
                if y.credited_cycle <= c or y.credited_cycle == c + 1 and y.credited_day <= self.statement(a, c).due_day:
                    self.note(a, c, 'missing', self.known(a, c, 'missing') + y.amount)
        began, added = k0 > 0 and self.known(a, k0 - 1, 'next_charged') == 1, 0
        for k in range(k0, v + 1):
            end = self.statement(a, k).closing_day if k < v else f - 1
            z = self.statement(a, k - 1) if k else None
            unpaid = self.known(a, k - 1, 'missing') if z and z.due_day <= end else 0
            days = range(max(z.closing_day + 1 if z else self.START_DAY, f - KEPT_DAYS), end + 1)
            if began:
                q = sum(max(0, on(d, 'balance')) for d in days)
            elif unpaid > 0:                                # PAY-142
                q = unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, k - 1, z.due_day, unpaid)
                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(on(d, 'purchases') for d in days)
            if k == v:
                led.interest_sum, led.grace = q, FROM_START * began + NOT_IN_FULL * (unpaid > 0)
                break
            self.sum_up(a, k, q)
            i = q * rate // 3_650_000
            more = i - self.known(a, k, 'charged')
            self.note(a, k, 'charged', i)
            self.note(a, k, 'next_charged', int(unpaid > 0))
            added += more
            for d in range(end + 1, f):
                self.shift(a, d, more)
            for c in range(k, v):
                self.note(a, c, 'missing', self.known(a, c, 'missing') + more)
            began = unpaid > 0
        led.posted_balance += added
        led.returned_interest += added
        if added:                                           # only one that a close had passed can have cost interest
            next(y for y in back if y.credited_cycle < v).interest_added = added
        self.unjudged = []

    def sum_up(self, a, k, q):                              # PAY-195
        for _, y in self.places(a):
            if y.state == RETURNED and y.credited_cycle <= k < y.returned_cycle:
                setattr(y, 'sum%d' % (k - y.credited_cycle), min(q, 2**32 - 1))

    # -- and where the account is disputed: PAY-198 to -204
    def levels(self, a):
        """{(h, c): interest and fee of statement h as judged with the credits given up to cycle c}"""
        b, v = self.book(a), self.ledger(a).cycles_closed
        return {(h, c): (b.J(h, c), b.K(h, c) if h < c else 0) for c in range(v + 1) for h in range(min(c + 1, v))}

    def withheld(self, a, k, f):
        """{day: what the disputes keep out of its two figures} from cycle k on, each day with the credits given up to its cycle"""
        b, v, out = self.book(a), self.ledger(a).cycles_closed, {}
        for j in range(k, v + 1):
            for q in range(self.statement(a, j - 1).closing_day + 1 if j else self.START_DAY, self.statement(a, j).closing_day + 1 if j < v else f):
                out[q] = b.out_of(j, q, b.credits(j)), b.out_of(j, q, b.credits(j), True)
        return out

    def move(self, a, d, owed, bought):
        s, k = self.figure(a, d)
        if getattr(s, f'balance{k}') != SHUT:
            setattr(s, f'balance{k}', getattr(s, f'balance{k}') + owed)
            setattr(s, f'purchases{k}', getattr(s, f'purchases{k}') + bought)

    def judge_disputed(self, a, f, back):
        led, old = self.ledger(a), self.levels(a)
        v, k0 = led.cycles_closed, min(y.credited_cycle for y in back)
        on = lambda d, name: getattr(self.figure(a, d)[0], f'{name}{self.figure(a, d)[1]}')
        for y in back:
            for d in range(y.credited_day, f):
                self.shift(a, d, y.amount)
        for k in range(v):                                  # until it is judged a statement stands as the return before has left it
            self.sum_up(a, k, self.book(a).st[k].interest_sum)
        self.unjudged, other = [], False                    # whether the cycle has come to begin charged, or free, by this return
        for k in range(k0, v + 1):
            b, z = self.book(a), self.statement(a, k - 1) if k else None
            new = [(b.J(h, k), b.K(h, k)) for h in range(k)]
            more = sum(x + y - sum(old[h, k]) for h, (x, y) in enumerate(new))
            first, end = z.closing_day + 1 if z else self.START_DAY, self.statement(a, k).closing_day if k < v else f - 1
            for d in range(first, end + 1):
                self.shift(a, d, more)
            turned = False                                  # whether the test in this cycle has another end by it
            if k:
                short = self.known(a, k - 1, 'missing') > 0
                paid = sum(y.amount for y in back if y.credited_cycle < k or y.credited_cycle == k and y.credited_day <= z.due_day)
                self.note(a, k - 1, 'missing', self.known(a, k - 1, 'missing') + paid + more)
                turned = z.due_day <= end and short != (self.known(a, k - 1, 'missing') > 0)
            began, fails = k > 0 and b.mark(k - 1, k), k > 0 and z.due_day <= end and b.failed(k)
            for e in self.disputes(a):                      # PAY-201: opened while no interest ran, or not
                r = self.START_DAY + e.opened_on
                if (other or turned) and DISPUTED <= e.state <= WITHDRAWN and first <= r <= (end if k < v else f):
                    was, mark = self.withheld(a, k, f), 0 if began or fails and z.due_day < r else disputes_refunds.A.SET_ASIDE
                    if mark != e.marks & disputes_refunds.A.SET_ASIDE:
                        e.marks ^= disputes_refunds.A.SET_ASIDE
                        for d, x in self.withheld(a, k, f).items():
                            self.move(a, d, was[d][0] - x[0], was[d][1] - x[1])
            other = turned
            days = range(first, end + 1)
            if began:
                q = sum(max(0, on(d, 'balance')) for d in days)
            elif fails:
                unpaid = max(0, self.known(a, k - 1, 'missing'))
                q = unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, k - 1, z.due_day, unpaid)
                q += sum(on(d, 'purchases') if d <= z.due_day else max(0, on(d, 'balance')) for d in days)
            else:
                q = 0 if k < v else sum(on(d, 'purchases') for d in days)
            q = max(0, q)
            if k < v:
                self.sum_up(a, k, q)
        led.interest_sum, led.grace = q, FROM_START * bool(began) + NOT_IN_FULL * bool(fails)
        interest, fees = (sum(x[n] - old[h, v][n] for h, x in enumerate(new)) for n in (0, 1))
        led.posted_balance += interest + fees
        led.returned_interest += interest
        if interest:
            next(y for y in back if y.credited_cycle < v).interest_added = interest
        assert fees >= 0
        if fees:                                            # PAY-203: a fee that a dispute had given back is charged again
            first = min(back, key=lambda y: y.credited_cycle)                                 # the one that was credited in the earliest cycle
            first.fee_charged, first.marks = fees, first.marks | FEE_AGAIN

    def needed(self, a, c):
        """U of a statement of an account without a dispute: its minimum, or what the refunds have left of it."""
        z = self.statement(a, c)
        return min(z.minimum_due, max(0, z.new_balance - self.old_parts(a, c, True)))

    def late_fee(self, a, c, limit):                        # c is the last statement
        repeat = any(self.statement(a, j).late_fee for j in range(max(0, c - 5), c + 1))
        return min(limit, self.LATE_FEE_REPEAT if repeat else self.LATE_FEE_FIRST)

    def test_minimum_again(self, a, f, back):
        led = self.ledger(a)
        v = led.cycles_closed
        for c in sorted({y.credited_cycle for y in back}):
            z = self.statement(a, c - 1) if c and c >= v - 1 else None
            if z is None or z.due_day > (self.statement(a, c).closing_day if c < v else f - 1):                      # or the test was not made
                continue
            came_back = [y for y in back if y.credited_cycle == c and y.credited_day <= z.due_day]
            own = [y for _, y in self.places(a) if y.state and y.credited_cycle == c]
            missed = led.past_due if c == v else self.statement(a, c).flags & 1
            book = self.book(a) if self.disputed(a) else None                                     # PAY-204
            limit, cap = (book.Q(c - 1, v), book.cap(c - 1, v)) if book else (self.needed(a, c - 1),) * 2
            if not came_back or missed or any(y.marks & MISSED for y in own) or sum(y.amount for y in own if y.state == 1 and y.credited_day <= z.due_day) >= limit:
                continue
            came_back[0].marks |= MISSED
            if c == v:
                led.past_due = 1
            elif self.statement(a, c).due_day < f:
                cap = min(cap, book.cap(c, v) if book else self.needed(a, c))
            if led.cycle_late_fee == 0:
                came_back[0].fee_charged = led.cycle_late_fee = min(cap, book.amount(v - 1, v)) if book else self.late_fee(a, v - 1, cap)
                led.posted_balance += led.cycle_late_fee

    def counted(self, a):
        """The payments of the running cycle that count for a due test."""
        led = self.ledger(a)
        return led.cycle_payments - sum(y.amount for _, y in self.places(a) if y.state == RETURNED and y.credited_cycle == led.cycles_closed)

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
        self.confirmed = False
        for rule in rules:
            rule(s, led)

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
        if self.runs(led.o // 64 - self.L0) and not s.posted and self.member(s):
            s.flags |= IN_OFFER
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

    # -- an offer of the issuer: OFFER-034 to -083, -122 to -133.  `standard` is the balance of the account less the offer balance
    def runs(self, a):
        return self.OFFERS == 1 and self.offer(a).state == RUNNING

    def member(self, s):                                    # OFFER-040, -041
        o = self.offer((s.o // 64 - self.P0) // self.N)
        confirmed = s.legs & RECORDED and self.R >= CODE_OPENS.get(s.response, TOP) and (s.response != 6 or s.legs & ADVISED)
        second, amount = (s.request_s, s.request_amount) if confirmed else (s.clearing_s, s.clearing_amount)
        return o.first_day <= self.START_DAY - 1 + second // DAY <= o.last_day and amount >= o.least_amount

    def turned(self, a, day):                               # the last two cycles of deferred interest
        o, k = self.offer(a), self.auth(a).cycle_day
        return o.state == RUNNING and o.offer_kind == DEFERRED and o.end_day <= later(closing(day, k), k, 1)

    def of_offer(self, a, r):                               # a refund of a purchase of the running offer
        return self.runs(a) and r.approval_slot and not r.marks & NOT_POSTED and self.at(r.approval_slot).flags & IN_OFFER

    def parts_left(self, a, c, refunds):                    # OFFER-122: S, O and m of statement c less the old parts of refunds
        z = self.statement(a, c)
        O = self.offer_statement(a, c).offer_balance
        S = max(0, z.new_balance - O)
        for r in refunds:
            old = r.refund_amount - r.debit - r.new_part
            if self.of_offer(a, r):
                O -= old
            else:
                S -= old
        S, O = max(0, S + min(0, O)), max(0, O + min(0, S))
        return S, O, min(z.minimum_due, S + O)

    def taken(self, a):
        """What the payments and the refunds of the cycle have taken from the offer part and the standard part of the last statement."""
        led = self.ledger(a)
        v = led.cycles_closed
        if not self.runs(a) or not 1 <= v <= self.C:
            return 0, 0
        whole, left = self.parts_left(a, v - 1, []), self.parts_left(a, v - 1, self.credited(a, v))
        to_offer, to_standard = split(led.cycle_payments, *left, self.turned(a, self.first))
        return whole[1] - left[1] + to_offer, whole[0] - left[0] + to_standard

    def less(self, a, led, x, before, new=0, of_offer=False):
        """The balance has fallen by x, `new` of it for a purchase of this cycle: OFFER-045, -050, -123, -124."""
        if not self.runs(a):
            return
        o, now = self.offer(a), self.taken(a)
        standard = led.posted_balance + x - o.offer_balance
        b = {'standard': standard - (now[1] - before[1]), 'offer': o.offer_balance - (now[0] - before[0])}
        rest = x - sum(now) + sum(before) - new
        order = ('offer', 'standard') if self.turned(a, self.first) else ('standard', 'offer')
        for amount, names in (new, ('offer', 'standard') if of_offer else ('standard', 'offer')), (rest, order):
            for name in names:
                y = min(amount, max(0, b[name]))
                b[name], amount = b[name] - y, amount - y
            b['standard'] -= amount                         # a credit
        o.offer_balance = b['offer']
        assert sum(b.values()) == led.posted_balance and b['offer'] >= 0 and not (b['offer'] and b['standard'] < 0), b

    def debit(self, a, led, standard, offer):
        """The balance has risen by new debits; a credit covers them, the dearer first, in the last two cycles the offer's first: OFFER-051."""
        o = self.offer(a)
        credit = max(0, o.offer_balance + standard + offer - led.posted_balance)
        o.offer_balance += offer - min(offer, credit if self.turned(a, self.first) else max(0, credit - standard))

    def new_debits(self, a, led):
        o, mine = self.offer(a), [d for s, d in self.added.get(led.o, ()) if s.flags & IN_OFFER]
        o.offer_purchases += sum(mine)
        self.debit(a, led, sum(d for _, d in self.added.get(led.o, ())) - sum(mine), sum(mine))

    def take_in(self, a):                                   # OFFER-035 to -037
        o, s = self.offer(a), self.auth(a)
        if not o.received or o.state:
            return
        if s.status != 1:
            o.state = REFUSED_NOT_OPEN
        elif o.rate >= s.rate:
            o.state = REFUSED_RATE
        else:
            k = closing((self.S - 1) // DAY_NS, s.cycle_day)
            o.state, o.first_day = RUNNING, k + 1
            o.last_day = later(k, s.cycle_day, o.window_cycles)
            o.end_day = later(o.last_day, s.cycle_day, o.further_cycles)

    def two_sums(self, a, d, led, late):                    # OFFER-054 to -057, -125
        o, v = self.offer(a), led.cycles_closed
        u, w = self.new2[a] if late else (0, 0)
        gone, back = self.late2[a] if late else (0, 0)
        standing = self.credited(a, v) + [r for r in self.undone[a] * late if r.credited_cycle == v]
        x, y = led.posted_balance - o.offer_balance - u - gone, o.offer_balance - w - back
        x, y = max(0, x + min(0, y)), max(0, y + min(0, x))
        theirs = sum(r.new_part for r in standing if not self.of_offer(a, r))
        mine = sum(r.new_part for r in standing if self.of_offer(a, r))
        led.interest_sum += x if led.grace else max(0, led.cycle_purchases - o.offer_purchases - theirs - u)
        if o.offer_kind == DEFERRED:
            o.accrued_sum += y
        else:
            o.offer_interest_sum += y if o.grace else max(0, o.offer_purchases - mine - w)

    def two_tests(self, a, c, d):                           # OFFER-061 to -064, -126, -130
        led, o, z = self.ledger(a), self.offer(a), self.statement(a, c)
        gone = [r for r in self.refunds(a) if r.state == TAKEN_BACK and r.credited_cycle == c + 1 and not r.marks & AFTER_TEST]
        stood = [r for r in self.credited(a, c + 1) if not r.marks & AFTER_TEST] + [r for r in gone if r.taken_back_day >= z.due_day]
        gone = [r for r in gone if r.taken_back_day < z.due_day]
        left = self.parts_left(a, c, stood)
        paid = split(led.cycle_payments, *left, self.turned(a, d))
        for slot, k, total in (led, 0, 'interest_sum'), (o, 1, 'offer_interest_sum'):
            unpaid = left[k] - paid[1 - k]
            if unpaid > 0 and (slot is led or o.offer_kind == PROMOTIONAL):
                if not slot.grace & FROM_START:
                    lent = sum(min(unpaid, left[k] - self.parts_left(a, c, stood + [r for r in gone if r.credited_day <= q < r.taken_back_day])[k])
                               for q in range(z.cut_day, d + 1)) if gone else 0
                    setattr(slot, total, getattr(slot, total) + unpaid * (z.due_day + 1 - z.cut_day) - lent)
                slot.grace |= NOT_IN_FULL

    def offer_close(self, a, c, d, led, i):
        """The interest of the offer and, on its last day, its end -> the interest of the cycle: OFFER-067 to -079."""
        o, z, rate = self.offer(a), self.offer_statement(a, c), self.auth(a).rate
        q = o.offer_interest_sum if o.grace else 0
        own, accrued = q * o.rate // 3_650_000, 0
        led.posted_balance += own
        o.offer_balance = max(0, o.offer_balance + min(own, led.posted_balance - o.offer_balance))                     # a credit takes i1 first, then i2
        left, ends = o.offer_balance, d == o.end_day
        if ends and left and o.offer_kind == DEFERRED:
            accrued = o.accrued_sum * rate // 3_650_000
            led.posted_balance += accrued
        if d >= o.first_day - 1:
            z.offer_balance, z.offer_purchases = 0 if ends else left, o.offer_purchases
            z.offer_paid = (self.offer_statement(a, c - 1).offer_balance if c else 0) + o.offer_purchases + own - left
            z.offer_interest_sum, z.accrued_sum, z.status, z.flags = q, o.accrued_sum, 1, o.grace >> 1
        o.offer_purchases = o.offer_interest_sum = 0
        o.grace >>= 1
        if ends:
            o.state, o.grace, o.offer_balance, o.accrued_sum = OFFER_ENDED, 0, 0, 0
        return i + own + accrued

    # -- the approvals of a purchase together: KINDS of version 13
    def stands(self, s): return max(0, s.request_amount - s.reversed_amount)

    def purchases(self, a):
        out, root = {}, {}
        for n in range(self.N):
            s = self.approval(a, n)
            if any(self.t[s.o:s.o + 64]):
                m = s.first_number - 1 if s.legs & EXTENDING else n
                root[n] = root.get(m, m)
                out.setdefault(root[n], []).append(s)
        return out

    def settle_account(self, a, led):
        now, closes = self.now, self.last > self.first
        groups = list(self.purchases(a).values())
        every = [s for g in groups for s in g]                # every rule reads the slots of one purchase together
        fresh, joined, given = set(), set(), set()
        before = {s.o for s in every if s.state == OPEN}
        was = {s.o: s.hold + s.posted for s in every}
        for s in every:
            st, self.confirmed = s.state, False
            self.confirm(s, led)
            if self.confirmed:
                fresh.add(s.o)
                was[s.o] += s.request_amount
            elif st == PENDING and s.state == DECLINED and s.legs & ESTIMATE:
                s.request_amount = 0
        for g in groups:
            self.join(g, led, now, closes, fresh, joined)
            live = any(s.state == OPEN for s in g)
            quiet = {s.o for s in g if s.state == EXPIRED and s.legs & ESTIMATE and s.posted == s.clearing_amount}
            for s in g:
                d = s.clearing_amount - s.posted
                if d:
                    self.post(s, led, d)
                    if s.state != OPEN:
                        s.settled_s = now
                        if s.state in ENDS:
                            s.flags |= 0 if live else AFTER_END
                        else:
                            s.flags |= NO_APPROVAL
                            s.state = CLEARED if s.state == PENDING else s.state
            self.settle_numbers(g, fresh, before, given)
            shut = any(s.legs & FINAL or s.state == CLEARED and s.flags & NO_APPROVAL for s in g)
            for s in g:
                if s.state == OPEN:
                    own = 0 if s.legs & FINAL else max(0, self.stands(s) - s.posted)
                    rest = 0 if shut else own
                    led.confirmed_holds -= s.hold - rest
                    s.hold = rest
                    if rest == 0:
                        s.settled_s = now
                        s.state = SERVED if own else CLEARED if s.posted else SERVED if s.o in given else REVERSED
                if s.o in fresh - joined and s.state == SERVED and s.legs & EXTENDING:
                    s.flags |= UNMATCHED
                if s.state in ENDS and not s.flags & NO_APPROVAL and s.posted > self.stands(s) and s.o not in quiet:
                    s.flags |= OVER_CLEARED
            if closes:
                open_now = [s for s in g if s.state == OPEN]
                for s in open_now:
                    if self.over(s, now):
                        led.confirmed_holds -= s.hold
                        if s.legs & ESTIMATE or len(open_now) > 1:
                            s.legs |= ESTIMATE
                            s.request_amount = s.clearing_amount + s.reversed_amount
                        s.state, s.hold, s.settled_s = EXPIRED, 0, now
        if self.R >= 20:                                    # ENTRY-029
            for s in every:
                if s.presentation & MARK:
                    self.give_back(self.auth(a), was[s.o] - s.hold - s.posted)

    def life_over(self, s, now):
        return now >= ((s.first_day or -(-s.settled_s // DAY)) + self.ESTIMATE_LIFE_DAYS) * DAY

    def over(self, s, now):
        if s.legs & ESTIMATE:
            return now - s.settled_s >= self.ESTIMATE_DAYS * DAY or self.life_over(s, now)
        return now - s.settled_s >= self.HOLD_DAYS * DAY

    def join(self, g, led, now, closes, fresh, joined):
        def last(s):
            return closes and (self.life_over(s, now) if s.legs & ESTIMATE else self.over(s, now))
        bearer = next((s for s in g if s.state == OPEN and s.request_amount and not last(s)), None)
        for s in g:
            if s.state != OPEN or not s.legs & EXTENDING or bearer is not None and s.o == bearer.o:
                continue
            x = s.request_amount
            if bearer is not None and bearer.request_amount + x <= MOST:
                if x or bearer.legs & ESTIMATE:
                    joined.add(s.o)
                if bearer.legs & ESTIMATE:
                    bearer.first_day = bearer.first_day or -(-bearer.settled_s // DAY)
                    bearer.settled_s = max(bearer.settled_s, s.settled_s)
                bearer.request_amount += x
                bearer.hold += x
                led.confirmed_holds += x - s.hold
            elif x:
                continue
            s.request_amount, s.hold, s.state, s.settled_s = 0, 0, SERVED, now
        first = g[0]
        if any(s.state == OPEN and s.legs & EXTENDING for s in g) and not first.legs & ESTIMATE and first.legs & 1 and first.state in (DECLINED, *ENDS):
            first.legs |= ESTIMATE
            if first.state == DECLINED:
                first.request_amount = 0
            elif first.state == EXPIRED:
                first.request_amount = min(first.request_amount, first.posted + first.reversed_amount)

    def settle_numbers(self, g, fresh, before, given):
        def left(s):
            return max(0, s.request_amount - s.reversed_amount - s.clearing_amount)
        def beyond(s):
            if s.state == PENDING or s.state == CLEARED and s.flags & NO_APPROVAL:
                return 0
            return max(0, s.reversed_amount + s.clearing_amount - s.request_amount)
        begun = [s for s in g if s.state == OPEN and s.legs & EXTENDING and s.o in fresh]
        if begun and any(s.state == EXPIRED for s in g) and not any(s.o in before for s in g):
            n = begun[0]
            for m in g:
                if m.state != OPEN:
                    k = min(left(n), m.clearing_amount)
                    n.request_amount -= k
                    m.request_amount += min(k + m.reversed_amount, beyond(m))
                    if k:
                        given.add(n.o)
        for m in g:
            for o in g:
                if o.o != m.o and o.state == OPEN and beyond(m) and left(o):
                    t = min(beyond(m), left(o))
                    m.request_amount += t
                    o.request_amount -= t
                    given.add(o.o)

    # -- refunds
    def credited(self, a, cycle=None, approval=None):
        rs = [r if r.state == 1 else Piece(r, r.stays, r.new_part - min(r.new_part, r.refund_amount - r.debit - r.stays), state=1)
              for r in self.refunds(a) if r.state == 1 or r.state == TAKEN_BACK and r.stays]
        return [r for r in rs if (cycle is None or r.credited_cycle == cycle) and (approval is None or r.approval_slot == approval)]

    def credit(self, a, r, led):                            # REFUND-035 to -044
        c, x, had = led.cycles_closed, r.refund_amount, self.taken(a)
        led.posted_balance -= x
        if r.approval_slot:
            q = self.at(r.approval_slot)
            T = sum(o.refund_amount for o in self.credited(a, None, r.approval_slot))
            T_new = sum(o.new_part for o in self.credited(a, c, r.approval_slot))
            in_cycle = q.last_cycle_posted if q.last_cycle == c else 0
            if self.R >= 11:                                # DISP-156, -165: with no dispute the same as below
                won = [(d.credited, d.shown_on == c) for d in self.disputes(a) if d.approval_slot == r.approval_slot]
                taken = sum(o.debit for o in self.credited(a, None, r.approval_slot))
                standing = sum(y for y, _ in won) - taken
                r.debit = min(standing, max(0, T + x + standing - q.posted))
                led.posted_balance += r.debit
                off = x - r.debit
                old = max(0, q.posted - in_cycle - (T - taken - T_new) - sum(y for y, new in won if not new))
                young = max(0, in_cycle - T_new - sum(y for y, new in won if new))
                idle = [0, 0]                               # what open disputes are about goes last, the older first: DISP-165
                for d in self.disputes(a):
                    if d.approval_slot == r.approval_slot and d.state == DISPUTED:
                        idle[d.shown_on == c] += d.disputed - d.refunded
                for size in old - min(old, idle[0]), young - min(young, idle[1]), min(old, idle[0]), min(young, idle[1]):
                    idle.append(min(size, off))
                    off -= idle[-1]
                r.new_part = idle[3] + idle[5]
            else:
                r.new_part = max(0, min(in_cycle - T_new, x - max(0, q.posted - in_cycle - (T - T_new))))
            r.marks |= NOT_POSTED if q.posted == 0 else OVER_REFUNDED if q.posted < T + x else 0
        if 1 <= c <= self.C and self.statement(a, c - 1).due_day < self.first:
            r.marks |= AFTER_TEST
        elif c and self.R >= 15:                            # PAY-190
            self.note(a, c - 1, 'missing', self.known(a, c - 1, 'missing') - (x - r.debit - r.new_part))
        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS
        self.less(a, led, x - r.debit, had, r.new_part, self.of_offer(a, r))
        if self.R >= 11 and r.approval_slot:                # DISP-167
            left = self.left(a, r.approval_slot)
            for d in self.disputes(a):
                if d.approval_slot == r.approval_slot and d.state == DISPUTED and d.disputed - left > d.refunded:
                    if self.R >= 14:                        # PAYOUT-142
                        r.raised = max(r.raised, d.disputed - left - d.refunded)
                    d.refunded = d.disputed - left

    def kept(self, a, led):
        """`u` of REFUND-086: what this step posted, less what the refunds of the cycle have given back of it."""
        total, self.new2[a] = 0, (0, 0)
        for s, x in self.added.get(led.o, ()):
            h = sum(r.new_part for r in self.credited(a, self.step_cycle, s.o // 64)) + sum(r.new_part for r in self.undone[a] if r.approval_slot == s.o // 64 and r.credited_cycle == self.step_cycle)
            x = min(x, s.last_cycle_posted - h) if self.R >= 9 else x
            total += x
            mine = x if self.runs(a) and s.flags & IN_OFFER else 0
            self.new2[a] = self.new2[a][0] + x - mine, self.new2[a][1] + mine
        return total

    def old_parts(self, a, c, least=False):
        """What the refunds credited since statement c was cut have taken from it; least: for the minimum (PAYOUT-044, -137)."""
        back = [r for r in self.went_back(a) if r.credited_cycle == c + 1 and (least or r.taken_back_day >= self.statement(a, c).due_day)]
        return sum(r.refund_amount - r.debit - r.new_part for r in self.credited(a, c + 1) + back if not r.marks & AFTER_TEST)

    def take_back(self, a, r, led):                         # PAYOUT-038 to -042, -099 to -106, -140
        s, off, today = self.auth(a), r.refund_amount - r.debit, (self.S - 1) // DAY_NS
        room = s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, self.first)
        about = [d for d in self.disputes(a) if r.approval_slot and d.approval_slot == r.approval_slot and d.reason != NOT_CREDITED and DISPUTED <= d.state <= WITHDRAWN]
        own, bare = {}, self.left(a, r.approval_slot) + off if about else 0                   # PAYOUT-146: what was found wrong, and only the refund has returned; what is left without it
        for d in about:
            if d.state != DISPUTED and disputes_refunds.found(d) and self.START_DAY + d.credited_on >= r.credited_day:
                own[d.o] = max(0, min(bare, min(disputes_refunds.found(d), d.disputed - max(0, d.refunded - r.raised)) - d.credited))
        stays = min(off, sum(own.values()))
        off -= stays
        if r.state != 1 or r.take_back_amount != r.refund_amount or r.reason not in (1, 2, 3) or today > r.credited_day + 1 or r.marks & PAID_SINCE or room < off:
            r.marks |= TAKE_BACK_REFUSED
            r.legs &= ~2
            return False
        taken, had = self.taken(a), self.offer(a).offer_balance if self.OFFERS else 0
        r.state, r.taken_back_cycle, r.taken_back_day, r.stays = TAKEN_BACK, led.cycles_closed, today, stays
        if self.runs(a):                                    # OFFER-127, -128: the rest is a new debit, and what it had taken from the statement comes back there
            o, now = self.offer(a), self.taken(a)
            rest = off - sum(taken) + sum(now)
            led.posted_balance += rest
            self.debit(a, led, *((0, rest) if self.of_offer(a, r) else (rest, 0)))
            led.posted_balance += sum(taken) - sum(now)
            o.offer_balance += taken[0] - now[0]
            s_, o_ = self.late2.get(a, (0, 0))
            self.late2[a] = s_ + off - (o.offer_balance - had), o_ + o.offer_balance - had
        else:
            led.posted_balance += off
        c = r.credited_cycle
        if self.R >= 15 and c and c == led.cycles_closed and not r.marks & AFTER_TEST and today < self.statement(a, c - 1).due_day:                # PAY-191
            self.note(a, c - 1, 'missing', self.known(a, c - 1, 'missing') + off - min(r.new_part, off))
        stands, carried = [e for e in self.refunds(a) if r.approval_slot and e.state == 1 and e.approval_slot == r.approval_slot], 0
        for d in about:                                     # PAYOUT-140, -147
            rest = max(0, d.refunded - r.raised)
            if d.state == DISPUTED or d.o in own:
                there = max(rest, d.disputed - self.left(a, r.approval_slot) if d.state == DISPUTED else d.disputed - d.credited - bare)
                carried = max(carried, there - rest)
                d.refunded = min(d.refunded, there + own.get(d.o, 0))
        if stands and carried:                              # PAYOUT-150: what another refund returns as well is from now on raised by that one
            e = max(stands, key=lambda e: (e.credited_day, e.o))
            e.raised = min(e.refund_amount, e.raised + carried)
        return True

    def lent(self, a, c, d, unpaid):
        """The cent-days of an unpaid rest on which a refund stood that was then taken back in time: PAYOUT-136."""
        z = self.statement(a, c)
        back = [r for r in self.went_back(a) if r.credited_cycle == c + 1 and not r.marks & AFTER_TEST and r.taken_back_day < z.due_day]
        return sum(min(unpaid, sum(r.refund_amount - r.debit - r.new_part for r in back if r.credited_day <= q < r.taken_back_day)) for q in range(z.cut_day, d + 1)) if back else 0

    # -- payouts of a credit balance: PAYOUT-047 to -061
    def pay(self, a, y, d, x, marks=0):
        q, led = self.payout(a, y), self.ledger(a)
        if q.state:
            return False
        q.state, q.marks, q.cycle, q.day, q.amount = 1, marks, led.cycles_closed, d, x
        led.posted_balance += x
        for r in self.refunds(a):
            r.marks |= PAID_SINCE * (r.state == 1)
        return True

    def unknown(self, s): return s.standin_sum if self.R >= 17 else 0                         # PAYOUT-145: what the network approved in the block

    def asked_payout(self, a, d, cut):
        q, s, led = self.payout(a, 0), self.auth(a), self.ledger(a)
        if not q.state or q.received_day + self.PAYOUT_DAYS > d:
            return
        credit = -led.posted_balance
        x = min(credit, s.credit_limit - led.posted_balance - led.confirmed_holds - self.held(a, d + 1) - self.unknown(s))
        if s.status == 1 and x > 0 and not self.pay(a, 1 + (d - self.START_DAY) // (self.PAYOUT_DAYS + 1), d, x, HELD_BACK * (x < credit)):
            return
        q.legs = q.request_s = q.state = q.received_day = 0
        q.ended += 1

    def aged_payout(self, a, c, d):                         # at the close of cycle c, its interest posted
        s, led, k = self.auth(a), self.ledger(a), self.PAYOUT_CYCLES
        credit = -led.posted_balance
        if k and c >= k - 1 and credit > 0 and all(self.statement(a, j).new_balance < 0 for j in range(c - k + 1, c)) and led.confirmed_holds + self.held(a, d + 1) + self.unknown(s) <= s.credit_limit:
            self.pay(a, 1 + self.asked + c // k, d, credit)

    # -- the rules of a closed day
    def last_statement(self, a, d):
        """The last statement of the account where day d is its due day."""
        v = self.ledger(a).cycles_closed
        return v - 1 if 1 <= v <= self.C and self.statement(a, v - 1).due_day == d else None

    def day_addition(self, a, d, cut):                      # INTEREST-020, -021, REFUND-084 to -086
        led = self.ledger(a)
        if self.R >= 15:
            return self.kept_day(a, d, led)
        if self.disputed(a):
            return self.disputed_day(a, d)
        if self.auth(a).status == 1:
            u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]
            late = [] if self.S == (d + 1) * DAY_NS else self.undone[a]                       # PAYOUT-135
            owed = led.posted_balance - sum(r.refund_amount - r.debit for r in late) if led.grace else \
                led.cycle_purchases - sum(r.new_part for r in self.credited(a, led.cycles_closed) + [r for r in late if r.credited_cycle == led.cycles_closed])
            led.interest_sum += max(0, owed - u)

    def kept_day(self, a, d, led):
        """Both figures of the day go into HISTORY, and the one that the running cycle is charged by joins the sum: PAY-049, -133."""
        s, k = self.figure(a, d)
        balance, purchases = SHUT, 0
        if self.open_on(a, d):
            v, last = led.cycles_closed, self.S == (d + 1) * DAY_NS
            u, late = (0, []) if last else (self.fresh_money[a], self.undone[a])
            balance = led.posted_balance - sum(r.refund_amount - r.debit for r in late) - u
            purchases = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v) + [r for r in late if r.credited_cycle == v]) - u
            if ds := [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]:
                balance -= self.set_aside(a, d, ds, lambda book, app: book.on_day(v, True, app, d), True)
                new = [e for e in ds if e.shown_on == v and e.reason != NOT_CREDITED]
                purchases -= self.set_aside(a, d, new, lambda book, app: book.on_day(v, False, app, d, True), False)
            purchases = max(0, purchases)
            if self.runs(a):
                self.two_sums(a, d, led, not last)
            else:
                led.interest_sum += max(0, balance) if led.grace else purchases
        setattr(s, f'balance{k}', balance)
        setattr(s, f'purchases{k}', purchases)

    def due_test(self, a, d, cut):                          # STMT-045 to -052, REFUND-046 to -050
        led, c = self.ledger(a), self.last_statement(a, d)
        if c is None:
            return
        if self.disputed(a):
            return self.disputed_tests(a, c, d)
        z = self.statement(a, c)
        asked = min(z.minimum_due, max(0, z.new_balance - self.old_parts(a, c, True))) if self.R >= 9 else z.minimum_due
        if asked <= self.counted(a):
            return
        led.past_due = 1
        if self.R >= 3 and not (self.R >= 15 and led.cycle_late_fee):                       # PAY-054
            led.cycle_late_fee = self.late_fee(a, c, asked)
            led.posted_balance += led.cycle_late_fee

    def full_balance_test(self, a, d, cut):                 # INTEREST-032 to -035, REFUND-088, -089
        led, c = self.ledger(a), self.last_statement(a, d)
        if c is None or self.disputed(a):
            return
        if self.runs(a):
            return self.two_tests(a, c, d)
        z = self.statement(a, c)
        unpaid = max(0, self.known(a, c, 'missing')) if self.R >= 15 else max(0, z.new_balance - self.old_parts(a, c)) - led.cycle_payments       # PAY-187
        if unpaid > 0:
            if not led.grace & FROM_START:
                led.interest_sum += unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, c, d, unpaid)
            led.grace |= NOT_IN_FULL

    def cycle_close(self, a, d, cut):                       # STMT-005 to -059, INTEREST-041 to -054
        s, led = self.auth(a), self.ledger(a)
        c = led.cycles_closed
        if s.status != 1 or s.cycle_day != date(d).day or c >= self.C or self.R >= 18 and d <= self.opened(a):              # OPEN-011, -012
            return
        kept = self.book(a).K(c - 1, c) if c and self.disputed(a) else None
        t, i = self.statement(a, c), 0
        if self.R >= 8:
            t.interest_sum = led.interest_sum if led.grace else 0
            i = t.interest_sum * s.rate // 3_650_000
            led.posted_balance += i
            if self.runs(a):
                i = self.offer_close(a, c, d, led, i)
        if self.R >= 14:
            self.aged_payout(a, c, d)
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
            t.minimum_due = 0 if b <= 0 else min(b, MOST, max(2_500, b // 100 + (t.late_fee if kept is None else kept) + i + (led.returned_interest if self.R >= 15 else 0)))
            t.flags |= IN_DISPUTE * any(d.state == DISPUTED for d in self.disputes(a))
            led.cycle_payments, led.past_due, led.cycle_late_fee = 0, 0, 0
        if self.R >= 15:
            for name, x in ('missing', t.new_balance), ('charged', i), ('next_charged', led.grace >> 1):
                self.note(a, c, name, x)
            led.returned_interest = 0
        led.interest_sum, led.grace = 0, led.grace >> 1
        if self.R >= 5:                                     # an older version leaves the bytes as they stand: N5 of SWITCH-034
            s.cycle_requests = 0                            # LIMIT-039
        if self.R >= 20:
            s.entry_points = 0                              # ENTRY-024

    # -- disputes: DISP-040 to -165
    def disputes(self, a):
        """The DISPUTE slots that hold something; each is one object for the whole run, since a Book tells them apart by it."""
        out = []
        for h in range(self.D0 + a * self.D, self.D0 + (a + 1) * self.D):
            if self.t[64 * h]:
                out.append(self.cases.setdefault(h, Slot(self.t, h, 'DISPUTE')))
        return out

    def disputed(self, a):
        return self.R >= 11 and any(DISPUTED <= d.state <= WITHDRAWN for d in self.disputes(a))

    def book(self, a):
        return (TakenBack if self.R >= 14 else BOOK)(Reading(self), a)

    def credited_now(self, a):
        v = self.ledger(a).cycles_closed
        return [d for d in self.disputes(a) if disputes_refunds.found(d) and d.state != DISPUTED and d.closed_cycle == v]

    def takes_off(self, a, app):
        """What the credited refunds that name an approval take off: DISP-157."""
        return sum(r.refund_amount - r.debit for r in self.credited(a, None, app))

    def left(self, a, app):                                 # DISP-142
        won = sum(d.credited for d in self.disputes(a) if d.reason != NOT_CREDITED and d.approval_slot == app)
        return max(0, self.at(app).posted - self.takes_off(a, app) - won)

    def day_of(self, second):
        return max(self.first, min((self.S - 1) // DAY_NS, self.START_DAY - 1 + second // DAY))

    def claims(self, a):                                    # the claims of a step, then its verdicts
        ds = self.disputes(a)
        for d in ds:
            if d.legs & 1 and d.state == 0:
                self.open_dispute(a, d)
        for d in ds:
            if d.state == DISPUTED and d.legs & 2 and self.day_of(d.verdict_s) <= self.START_DAY + d.resolve_on:
                x = min(d.verdict_amount, d.disputed) if d.verdict == UPHELD else 0
                state = {UPHELD: CREDITED if x == d.disputed else CREDITED_PART, DENY: DENIED, WITHDRAW: WITHDRAWN}[d.verdict]
                self.end_dispute(a, d, state, x, (self.S - 1) // DAY_NS, self.first - 1)
                if state == WITHDRAWN:
                    d.credited_on = self.day_of(d.verdict_s) - self.START_DAY

    def open_dispute(self, a, d):
        led, r, day, g = self.ledger(a), self.day_of(d.claim_s), self.START_DAY + d.posted_on, d.shown_on
        v, of_purchase = led.cycles_closed, d.reason != NOT_CREDITED
        others = [e for e in self.disputes(a) if e is not d and DISPUTED <= e.state <= WITHDRAWN]
        about = disputes_refunds.error_place
        again = [e for e in others if e.state != WITHDRAWN and e.reason == d.reason and about(e) == about(d)]
        shown = g <= v and day <= (self.S - 1) // DAY_NS and (g == 0 or day >= self.statement(a, g - 1).cut_day) \
            and (g == v or day <= self.statement(a, g).cut_day)
        posting = not of_purchase or self.at(d.approval_slot).posted and self.at(d.approval_slot).parts >> d.part & 1
        room = d.claim_amount if not of_purchase else self.left(a, d.approval_slot) \
            - sum(e.disputed - e.refunded for e in others if e.state == DISPUTED and e.approval_slot == d.approval_slot)
        for state, applies in ((NOT_OPEN, self.auth(a).status != 1), (NO_SUCH_POSTING, not shown or not posting), (DUPLICATE, again),
                               (TOO_LATE, d.reason != UNAUTHORIZED and g < v and r > self.statement(a, g).cut_day + 60), (NOTHING_LEFT, room <= 0)):
            if applies:
                d.state = state
                return
        d.state, d.disputed, d.opened_on = DISPUTED, min(d.claim_amount, room), r - self.START_DAY
        cuts = [k for k in range(r, r + 124) if date(k).day == self.auth(a).cycle_day]        # the close of the cycle of the receipt and the two after it
        d.resolve_on = min(r + 90, cuts[2]) - self.START_DAY
        d.marks = 0 if led.grace else disputes_refunds.A.SET_ASIDE
        file = [e for e in others if about(e) == about(d)]
        d.turn, d.beside = len(file) + 1, sum(e.turn for e in file if e.state == DISPUTED)

    def end_dispute(self, a, d, state, wrong, day, summed):
        """Ends a dispute of which `wrong` was found wrong; `summed`: the last day whose addition is in LEDGER.interest_sum."""
        led = self.ledger(a)
        x = min(wrong, self.left(a, d.approval_slot), d.disputed - d.refunded) if d.reason != NOT_CREDITED else wrong                # DISP-143
        before = self.book(a).kept() if wrong else None
        v = led.cycles_closed
        due = self.statement(a, v - 1).due_day if v and self.R >= 15 else summed + 1
        was = self.unpaid(a, v - 1, due) if wrong and due <= summed else 0
        d.state, d.closed_cycle = state, led.cycles_closed
        if wrong:
            d.credited, d.credited_on = x, day - self.START_DAY
            led.posted_balance -= x
            self.set_right(a, d, before, summed, d)
            if due <= summed:                               # PAY-206
                self.note(a, v - 1, 'missing', self.known(a, v - 1, 'missing') + self.unpaid(a, v - 1, due) - was)

    def set_right(self, a, d, before, summed, new=None):
        """The fees and the interest that the cut statements no longer bear go back, and the running cycle is made to fit: DISP-085 to -094."""
        led, now = self.ledger(a), self.book(a)
        (fees0, costs0, first0, second0), (fees1, costs1, first1, second1) = before, now.kept()
        fees, costs = ([x - y for x, y in zip(*pair)] for pair in ((fees0, fees1), (costs0, costs1)))
        d.fee_credited += sum(fees)
        d.interest_credited += sum(costs)
        if self.R >= 15:                                    # PAY-199, -200: the days of the running cycle that are closed
            bought = [now.out_of(led.cycles_closed, q, x, True) for q in range(self.first_day(a), summed + 1) for x in (older_credits(now, new), now.credits(led.cycles_closed))]
            for n, q in enumerate(range(self.first_day(a), summed + 1)):
                due = self.statement(a, led.cycles_closed - 1).due_day if led.cycles_closed else 0
                owed = now.out_of(led.cycles_closed, q, now.credits(led.cycles_closed)) - now.out_of(led.cycles_closed, q, older_credits(now, new))
                self.move(a, q, -owed - sum(x for h, x in enumerate(fees) if h < len(fees) - 1 or q > due) - sum(costs), bought[2 * n] - bought[2 * n + 1])
        led.posted_balance -= sum(fees) + sum(costs)
        v = led.cycles_closed
        every = now.credits(v)
        older = [e for e in every if e is not new]
        if first1 or second1:
            fall = now.weigh(v, first0, summed, ([], older), ([], every), fees, costs) + (now.regained(v, v) if first0 and not first1 else 0)
        elif first0 or second0:
            fall = led.interest_sum
        else:
            fall = now.weighed(v, False, summed, ([], older), ([], every), lambda e: e.shown_on == v and e.reason != NOT_CREDITED)
        led.interest_sum, led.grace = max(0, led.interest_sum - fall), first1 * FROM_START | second1 * NOT_IN_FULL

    def set_aside(self, a, d, ds, most, below, i=None):
        """What the disputes ds keep out of the balance of day d: at most `most(approval)` of a purchase; `below`: beside what they have credited."""
        book, found = self.book(a), disputes_refunds.found
        out = disputes_refunds.left_out([e for e in ds if book.aside_on(e, d)], [e for e in ds if found(e) and e.state != DISPUTED], lambda app: most(book, app),
                                        lives=book.lives(i, d if i is None else None))
        won = lambda app: sum(e.credited for e in ds if (e.approval_slot if e.reason != NOT_CREDITED else 0) == app) if below else 0
        return sum(max(0, x - won(app)) for app, x in out.items())

    def disputed_day(self, a, d):                           # DISP-097, -098
        led = self.ledger(a)
        if self.auth(a).status != 1:
            return
        v, ds = led.cycles_closed, [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
        u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]
        late = [] if self.S == (d + 1) * DAY_NS else self.undone[a]                           # PAYOUT-135
        if led.grace:
            owed = led.posted_balance - sum(r.refund_amount - r.debit for r in late) - self.set_aside(a, d, ds, lambda book, app: book.on_day(v, True, app, d), True)
        else:
            new = [e for e in ds if e.shown_on == v and e.reason != NOT_CREDITED]
            owed = led.cycle_purchases - sum(r.new_part for r in self.credited(a, v) + [r for r in late if r.credited_cycle == v]) \
                - self.set_aside(a, d, new, lambda book, app: book.on_day(v, False, app, d, True), False)
        led.interest_sum += max(0, owed - u)

    def unpaid(self, a, i, d):                              # what DISP-102 multiplies, also below 0
        v, book = i + 1, self.book(a)
        ds = [e for e in self.disputes(a) if DISPUTED <= e.state <= WITHDRAWN]
        missing = sum(e.credited for e in ds if e.reason == NOT_CREDITED and e.shown_on == v)
        shown = [e for e in ds if e.shown_on <= i or e.reason == NOT_CREDITED]
        return book.owed(i, v) - self.counted(a) - missing - self.set_aside(a, d, shown, lambda book, app: book.charged(i, app), True, i)

    def first_day(self, a):                                 # of the running cycle
        v = self.ledger(a).cycles_closed
        return self.statement(a, v - 1).closing_day + 1 if v else self.START_DAY

    def disputed_tests(self, a, i, d):
        """Both tests of a due day for an account with a dispute: the minimum, then the whole balance."""
        led, book, z, v = self.ledger(a), self.book(a), self.statement(a, i), i + 1
        paid, fee, unpaid = self.counted(a), 0, self.unpaid(a, i, d)
        if self.R >= 15:
            self.note(a, i, 'missing', unpaid)              # PAY-205
        if paid < book.Q(i, v):
            fee = 0 if self.R >= 15 and led.cycle_late_fee else min(book.cap(i, v), book.amount(i, v))
            led.past_due = 1
        if paid < book.B(i, v):
            if not led.grace & FROM_START:
                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day) - self.lent(a, i, d, max(0, unpaid))
            led.grace |= NOT_IN_FULL
        led.cycle_late_fee = fee or led.cycle_late_fee
        led.posted_balance += fee

    def silence(self, a, d, cut):                           # DISP-063: nobody decided until the last day
        for e in self.disputes(a):
            if e.state == DISPUTED and self.START_DAY + e.resolve_on == d:
                self.end_dispute(a, e, LAPSED, e.disputed, d, d)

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
        return self.texts_2(a) if self.OFFERS else self.texts_1(a)

    def texts_2(self, a):                                   # OFFER-084 to -091, -121
        """The same, and where the statement has an offer: the amount for that date, and the figures of the offer."""
        rate, o, out, total, year = self.auth(a).rate, self.offer(a), [], 0, None
        percent = lambda r: '%d.%02d%%' % divmod(r, 100)
        for c in range(min(self.C, self.ledger(a).cycles_closed)):
            t, z = self.statement(a, c), self.offer_statement(a, c)
            own, due = [q * r // 3_650_000 for q, r in ((t.interest_sum, rate), (z.offer_interest_sum, o.rate), (z.accrued_sum, rate))], str(date(t.due_day))
            left = (self.offer_statement(a, c - 1).offer_balance if c else 0) + z.offer_purchases + own[1] - z.offer_paid
            ends = z.status and t.closing_day == o.end_day
            pending, charged = (0, own[2] if left > 0 and o.offer_kind == DEFERRED else 0) if ends else (own[2], 0)
            total = (total if date(t.closing_day).year == year else 0) + own[0] + own[1] + charged
            year = date(t.closing_day).year
            O, S = z.offer_balance, t.new_balance - z.offer_balance
            ahead = z.status and o.offer_kind == DEFERRED and t.closing_day < o.end_day <= later(t.closing_day, self.auth(a).cycle_day, 2)
            avoid = None if S <= 0 or rate == 0 else 'none' if t.flags & NOT_IN_FULL else due
            line = (percent(rate), t.interest_sum, own[0], total, avoid)
            if z.status:
                need = None if avoid in (None, 'none') else S + O if ahead else S + min(t.minimum_due, O)
                line += (need, 'deferred', None) if o.offer_kind == DEFERRED else (need, 'promotional', percent(o.rate))
                line += O, z.offer_purchases, z.offer_paid
                line += (pending, charged, bool(ahead and O)) if o.offer_kind == DEFERRED else \
                    (z.offer_interest_sum, own[1], due if O and o.rate and not z.flags & 1 else None)
                line += str(date(o.end_day)),
            out.append(line)
        return out

    def texts_1(self, a):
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
