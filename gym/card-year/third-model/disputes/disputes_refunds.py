"""Merchant refunds beside disputes: model A of version 11 (disputes_a.py) with the REFUND slots of version 9 and the joined lines
DISP-155 to DISP-168. It checks disputes-refunds-examples.md, and that a stream without a claim gives what the refunds examples say.

    python3 disputes_refunds.py            the examples; how each joined rule shows when it is left out; the examples of disputes with
                                           no place for a refund, and those of refunds with no place for a dispute
    python3 disputes_refunds.py runs [N]   N seeded runs of refunds and disputes on one account: DV4, DV5, VI2 and VR1 at every step"""
import os
import re
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'interest'))
import disputes_a as A
from disputes_a import DAY_NS, F, LAPSED, CREDITED, CREDITED_PART, NOT_CREDITED, NOT_IN_FULL, FROM_START, OPENED, error_place, minimum8, takes_over, u

F['APPROVAL'].update(last_cycle_posted=(32, 4, 0), last_cycle=(51, 1, 0))
F['DISPUTE'].update(refunded=(36, 4, 0))
F['REFUND'] = dict(legs=(0, 1, 0), approval_slot=(4, 4, 0), refund_amount=(8, 4, 0), refund_s=(12, 4, 0), merchant=(16, 4, 0), debit=(28, 4, 0),
                   state=(48, 1, 0), marks=(49, 1, 0), credited_cycle=(50, 1, 0), credited_day=(52, 4, 0), new_part=(56, 4, 0))
FIELDS = {k: dict(F[k]) for k in ('APPROVAL', 'REFUND', 'DISPUTE')}
OVER_REFUNDED, NOT_POSTED, AFTER_TEST = 1, 2, 4
WRONG = set()                                               # the joined rules that are left out: T1 to T10


def found(d):                                               # what was found wrong, whoever has returned it (DISP-160)
    if 'T4' in WRONG:
        return d.credited
    return d.disputed if d.state in (CREDITED, LAPSED) else min(d.verdict_amount, d.disputed) if d.state == CREDITED_PART else 0


def net(r): return r.refund_amount - r.debit                # what a refund lowers a balance by (DISP-157)
def returned(d, since, there):
    """What the refunds that have come off there have returned of a dispute: all that is returned, less what the later ones take off (DISP-168)."""
    return max(0, d.refunded - (0 if 'T10' in WRONG else sum(net(r) for r in since if all(r is not s for s in there))))


def old_part(r): return net(r) - r.new_part


def left_out(whole, credits, charged, rule='T2', lives=lambda d, x: x):
    """H of DISP-141 with what was found wrong, and for each purchase not above what is still charged for it (DISP-139);
    lives(d, x): x of dispute d without what a refund has returned of it there (DISP-168)."""
    by, r = {}, {}
    for n, ds in enumerate((whole, credits)):
        for d in ds:
            by.setdefault(error_place(d), ([], []))[n].append(d)
    for w, g in by.values():
        some = list({id(d): d for d in (*w, *g)}.values())
        won = {id(d): lives(d, found(d)) for d in some}
        rest = {id(d): lives(d, d.disputed) - won[id(d)] for d in w}
        x = max(sum(won[id(d)] + (0 if takes_over(e, d) else rest.get(id(d), 0)) for d in some if d.turn <= e.turn) for e in some)
        app = some[0].approval_slot if some[0].reason != NOT_CREDITED else 0
        r[app] = r.get(app, 0) + x
    return {h: x if not h or charged(h) is None or rule in WRONG else min(x, charged(h)) for h, x in r.items()}


class Book(A.Book):
    def __init__(self, m, a):
        super().__init__(m, a)
        self.rs = m.credited(a)

    def given(self, d, t): return found(d) if d.state in (CREDITED, CREDITED_PART, LAPSED) and d.closed_cycle <= t else 0

    # -- refunds
    def old(self, i, app=None):                             # old parts that came off statement i before its due tests
        return sum(old_part(r) for r in self.rs if r.credited_cycle == i + 1 and not r.marks & AFTER_TEST and app in (None, r.approval_slot))

    def named(self, app): return [r for r in self.rs if r.approval_slot == app]

    def charged(self, i, app):                              # of a purchase by statement i, before dispute credits (DISP-162)
        if not self.named(app):
            return None
        q = self.m.slot(app)
        posted = q.posted - (q.last_cycle_posted if q.last_cycle > i else 0)
        return max(0, posted - sum(net(r) for r in self.named(app) if r.credited_cycle <= i) - self.old(i, app))

    def lives(self, i=None, day=None):                      # DISP-168, for statement i or a day, or for either
        def rest(d, x):
            since = [r for r in self.named(d.approval_slot) if self.m.START_DAY + d.opened_on <= r.credited_day]
            there = [r for r in since if day is not None and r.credited_day <= day
                     or i is not None and (r.credited_cycle <= i or r.credited_cycle == i + 1 and not r.marks & AFTER_TEST)]
            return min(x, d.disputed - returned(d, since, there)) if d.refunded and there and 'T7' not in WRONG else x
        return rest

    def back(self, j, from_start, day):                     # the statement that a day of the sum of cycle j is charged for (DISP-075)
        return j - 1 if j and not from_start and day <= self.st[j - 1].due_day else None

    def fresh_left(self, j, app, day):                      # of what was posted in cycle j, without the new parts credited by a day
        q = self.m.slot(app)
        posted = q.last_cycle_posted if q.last_cycle == j else q.posted if q.last_cycle > j else 0
        return posted - sum(r.new_part for r in self.named(app) if r.credited_cycle == j and r.credited_day <= day)

    def on_day(self, j, from_start, app, day, new_only=False):                               # what day q of the sum of cycle j has of it (DISP-163)
        if not self.named(app):
            return None
        if new_only:
            return self.fresh_left(j, app, day)
        if self.back(j, from_start, day) is not None:
            return self.charged(j - 1, app) + self.fresh_left(j, app, day)
        q = self.m.slot(app)
        return max(0, q.posted - (q.last_cycle_posted if q.last_cycle > j else 0) - sum(net(r) for r in self.named(app) if r.credited_day <= day))

    # -- what disputes_a.py works out without refunds
    def left_out(self, i, t, missing=False):
        mine = (lambda d: d.reason == NOT_CREDITED and d.shown_on == i + 1) if missing else (lambda d: d.shown_on <= i)

        def charged(app):
            x = self.charged(i, app)
            return None if x is None else max(0, x - sum(d.credited for d in self.ds if d.approval_slot == app and d.credited and d.closed_cycle <= i))
        return sum(left_out([d for d in self.counts(i) if mine(d)], [d for d in self.credits(t) if mine(d) and d.closed_cycle > i], charged,
                            lives=self.lives(i)).values())

    def weighed(self, j, from_start, last, old, new, only=None):
        due, r = self.st[j - 1].due_day if j and not from_start else 0, 0
        some = list({id(d): d for ds in (*old, *new) for d in ds}.values())
        if not some:
            return 0
        some += [d for d in self.ds if d.marks & A.SET_ASIDE and all(d is not e for e in some)]
        for q in range(self.first(j, from_start), last + 1):
            here = [d for d in some if (not only or only(d)) and self.in_sum(d, j, from_start, q)]
            aside = [d for d in here if self.aside_on(d, max(q, due) if d.shown_on < j or d.reason == NOT_CREDITED else q)]

            def at(pair):
                return sum(left_out(aside + [d for d in pair[0] if any(d is e for e in here) and all(d is not e for e in aside)],
                                    [d for d in pair[1] if any(d is e for e in here)], lambda app: self.on_day(j, from_start, app, q, bool(only)),
                                    lives=self.lives(None if only else self.back(j, from_start, q), q)).values())
            r += at(new) - at(old)
        return r

    def owed(self, i, t):
        return (self.st[i].new_balance - self.old(i) - sum(d.credited for d in self.ds if d.shown_on <= i < d.closed_cycle <= t)
                - sum(self.K(j, i) - self.K(j, t) for j in range(i)) - sum(self.J(j, i) - self.J(j, t) for j in range(i + 1)))

    def asked(self, i, t): return super().asked(i, t) - self.old(i)

    def cap(self, i, t):                                    # the minimum without the refunds, but not above what is asked for in full
        x = self.asked(i, t)
        return max(0, min(x, minimum8(x + self.old(i), self.AF(i, i - 1, t) if i else 0, self.AJ(i, i, t))))


class Model(A.Model):
    Book = Book

    def __init__(self, R=11, F=8, **kw):
        super().__init__(R=11 if R == 9 else R, **kw)
        self.F = F
        self.Q0 += self.A * F
        self.slot_count += self.A * F

    def kind(self, s): return 'REFUND' if self.P1 <= s < self.Q0 else super().kind(s)
    def credited(self, a): return [r for r in self.refunds(a) if r.state]
    def refunds(self, a): return [self.slots[h] for h in range(self.P1 + a * self.F, self.P1 + (a + 1) * self.F) if h in self.slots]
    def named(self, a, app): return [r for r in self.credited(a) if r.approval_slot == app]

    def push(self, rec):
        rec = bytes(rec)
        if self.ended or rec[22] != 1 or u(rec, 20, 2) != 11 or self.host(rec):
            return super().push(rec)
        h, acc, app = u(rec, 16, 4), u(rec, 64, 4), u(rec, 68, 4)
        if not (rec[44] & 1 and self.OPEN_NS <= u(rec, 8, 8) < self.END_NS and not any(rec[32:40]) and not any(rec[80:])
                and 1 <= int.from_bytes(rec[24:32], 'little', signed=True) <= 99_999_999
                and self.P1 <= h < self.Q0 and acc == 1 + (h - self.P1) // self.F
                and (app == 0 or self.P0 <= app < self.P1 and (app - self.P0) // self.N == acc - 1)):
            return self.dead(rec, 11, 0)
        self.clean, r = False, self.slot(h)
        if r.legs & 1:
            return 'ignored'
        r.legs, r.approval_slot, r.refund_amount, r.refund_s, r.merchant = 1, app, u(rec, 24, 8), self.sec(u(rec, 8, 8)), u(rec, 72, 4)
        return 'applied'

    def tick(self, S):
        self.posted_now, self.held = [], {}
        return super().tick(S)

    def post_parts(self, s, led, now):
        x = s.clearing_amount - s.posted
        super().post_parts(s, led, now)
        if x:
            s.last_cycle_posted = x + (s.last_cycle_posted if s.last_cycle == led.cycles_closed else 0)
            s.last_cycle = led.cycles_closed
            self.posted_now.append((led, s, x))

    def standing(self, a, app):                             # what disputes have credited for a purchase and no refund has taken back
        return sum(d.credited for d in self.disputes(a) if d.approval_slot == app) - sum(r.debit for r in self.named(a, app))

    def settle_refunds(self, a):
        led = self.ledger(a)
        v = led.cycles_closed
        for r in self.refunds(a):
            if not r.legs & 1 or r.state:
                continue
            app = r.approval_slot
            if app:
                q, before = self.slot(app), self.named(a, app)
                T, s = sum(o.refund_amount for o in before), self.standing(a, app)
                r.debit = 0 if 'T6' in WRONG else min(s, max(0, T + r.refund_amount + s - q.posted))
                now = q.last_cycle_posted if q.last_cycle == v else 0
                back = {w: sum(d.credited for d in self.disputes(a) if d.approval_slot == app and (d.shown_on == v) == w) for w in (False, True)}
                old = max(0, q.posted - now - sum(old_part(o) if o.credited_cycle == v else net(o) for o in before) - back[False])
                new = max(0, now - sum(o.new_part for o in before if o.credited_cycle == v) - back[True])
                idle = {w: 0 if 'T8' in WRONG else sum(d.disputed - d.refunded for d in self.disputes(a) if d.approval_slot == app and d.state == OPENED and (d.shown_on == v) == w) for w in (False, True)}
                old_idle, new_idle = min(old, idle[False]), min(new, idle[True])     # DISP-165: what nobody disputes goes first
                free = new - new_idle
                r.new_part = min(free, max(0, net(r) - (old - old_idle))) + min(new_idle, max(0, net(r) - old - free))
                r.marks |= NOT_POSTED if q.posted == 0 else OVER_REFUNDED if T + r.refund_amount > q.posted else 0
            if 1 <= v <= self.C and self.statement(a, v - 1).due_day < self.from_day:
                r.marks |= AFTER_TEST
            led.posted_balance -= net(r)
            r.state, r.credited_cycle, r.credited_day = 1, v, self.last_day
            for d in self.disputes(a):                      # DISP-167
                if app and d.state == OPENED and d.approval_slot == app and 'T7' not in WRONG:
                    d.refunded = max(d.refunded, d.disputed - self.left(a, app))
        self.held[a] = {}                                   # u of REFUND-086: what is left of the money this step has posted
        for l, s, x in self.posted_now:
            if l is led:
                back = sum(r.new_part for r in self.credited(a) if r.approval_slot and self.slot(r.approval_slot) is s and r.credited_cycle == v)
                self.held[a][id(s)] = min(x, s.last_cycle_posted - back)

    def credited_now(self, a):
        v = self.ledger(a).cycles_closed
        return [d for d in self.disputes(a) if found(d) and d.state != OPENED and d.closed_cycle == v]

    def returned_of(self, d): return 0 if 'T9' in WRONG else d.refunded

    def left(self, a, h):
        x = 0 if 'T1' in WRONG else sum(net(r) for r in self.named(a, h))
        return max(0, self.slot(h).posted - x - sum(d.credited for d in self.disputes(a) if d.reason != NOT_CREDITED and d.approval_slot == h))

    def end(self, a, d, state, x, day, summed):
        led, wrong = self.ledger(a), x
        if d.reason != NOT_CREDITED and 'T3' not in WRONG:
            x = min(x, self.left(a, d.approval_slot), d.disputed - d.refunded)
        if 'T4' in WRONG:
            wrong = x
        before = self.Book(self, a).kept() if wrong else None
        d.state, d.closed_cycle = state, led.cycles_closed
        if wrong:
            d.credited, d.credited_on = x, day - self.START_DAY
            led.posted_balance -= x
            self.set_right(a, d, before, summed, d)

    def due_test(self, a, d):
        self.day(a, d)
        v = self.ledger(a).cycles_closed
        if 1 <= v <= self.C and self.statement(a, v - 1).due_day == d:
            self.tests(a, v - 1, d)
        for e in self.disputes(a):
            if e.state == OPENED and self.START_DAY + e.resolve_on == d:
                self.end(a, e, LAPSED, e.disputed, d, d)

    def aside(self, a, d, wanted, charged=None, lives=None):
        """What is set aside on day d of the disputes that `wanted` takes, beside what they have credited."""
        ds, book, v = [e for e in self.disputes(a) if 1 <= e.state <= 6 and wanted(e)], self.Book(self, a), self.ledger(a).cycles_closed
        charged = charged or (lambda app: book.on_day(v, True, app, d))
        r = left_out([e for e in ds if book.aside_on(e, d)], [e for e in ds if found(e) and e.state != OPENED], lambda app: charged(app), lives=lives or book.lives(None, d))
        for app in r:
            r[app] = r[app] - sum(e.credited for e in ds if (e.approval_slot if e.reason != NOT_CREDITED else 0) == app)
        return sum(max(0, x) for x in r.values())

    def day(self, a, d):
        led = self.ledger(a)
        if self.auth(a).status != 1:
            return
        v = led.cycles_closed
        late = 0 if self.S == (d + 1) * DAY_NS else sum(self.held.get(a, {}).values())
        if led.grace:
            owed = led.posted_balance - self.aside(a, d, lambda e: True)
        else:
            new, book = (lambda e: e.shown_on == v and e.reason != NOT_CREDITED), self.Book(self, a)
            owed = led.cycle_purchases - sum(r.new_part for r in self.credited(a) if r.credited_cycle == v)
            ds = [e for e in self.disputes(a) if 1 <= e.state <= 6 and new(e)]
            owed -= sum(left_out([e for e in ds if book.aside_on(e, d)], [e for e in ds if found(e) and e.state != OPENED],
                                 lambda app: book.on_day(v, False, app, d, True), 'T5', book.lives(None, d)).values())
        led.interest_sum += max(0, owed - late)

    def tests(self, a, i, d):
        led, book, z = self.ledger(a), self.Book(self, a), self.statement(a, i)
        paid, v = led.cycle_payments, i + 1
        fee = min(book.cap(i, v), book.amount(i, v)) if paid < book.Q(i, v) else 0
        led.past_due |= paid < book.Q(i, v)
        if paid < book.B(i, v):
            if not led.grace & FROM_START:
                unpaid = book.owed(i, v) - paid - self.aside(a, d, lambda e: e.shown_on <= i or e.reason == NOT_CREDITED, lambda app: book.charged(i, app), book.lives(i)) \
                    - sum(e.credited for e in self.disputes(a) if e.reason == NOT_CREDITED and e.shown_on == v)
                led.interest_sum += max(0, unpaid) * (d + 1 - z.cut_day)
            led.grace |= NOT_IN_FULL
        led.cycle_late_fee = fee or led.cycle_late_fee
        led.posted_balance += fee


def REFUND(slot, acc, app, x, t, merchant=77, mcc=5411, issuer=1, seq=0):
    p = b''.join(v.to_bytes(n, 'little') for v, n in ((acc, 4), (app, 4), (merchant, 4), (mcc, 2), (issuer, 2)))
    return A.data(11, slot, x, t, p, seq)


# -- the examples of disputes-refunds-examples.md: records at 12:00 of their day, and what stands after the TICK that ends a day --------
TWO = [(1, 'buy', 0, 100_000), (1, 'buy', 1, 50_000)]
CLAIM = (5, 'claim', 0, 0, 100_000, 1, 0)                   # day, kind, place, purchase, amount, day of the posting, statement
BACK, UPHELD = (10, 'refund', 0, 0, 100_000), lambda d, x: (d, 'found', 0, 1, x)
HIGH = dict(rate=7_300, late=(2_500, 3_500))
PARTED = [(1, 'buy', 0, 100_000, 1), (1, 'buy', 1, 50_000), (3, 'claim', 0, 0, 100_000, 1, 0), (5, 'refund', 0, 0, 100_000)]
HALVES = lambda day, shown: [(5 + day // 5, 'claim', 0, 0, 60_000, day, shown), (6 + day // 5, 'claim', 1, 0, 40_000, day, shown, 0, 1)]
CASES = [                                                   # example, records, the run, {day: {what: value}}
    ('RD1', [*TWO, CLAIM], {}, {5: dict(asked=50_000, need=2_500)}),              # `asked`: in full; `need`: the minimum
    ('RD1', [*TWO, BACK], {}, {10: dict(asked=50_000, need=2_500)}),
    ('RD1', [*TWO, CLAIM, BACK, UPHELD(30, 100_000)], dict(late=(2_500, 3_500)), {10: dict(asked=50_000, need=2_500, posted_balance=50_000), 24: dict(cycle_late_fee=2_500), 30: dict(credited=0)}),
    ('RD2', [*TWO, CLAIM, (10, 'refund', 0, 0, 40_000), UPHELD(20, 100_000)], {}, {10: dict(asked=50_000), 20: dict(credited=60_000, posted_balance=50_000)}),
    ('RD3', [*TWO, (5, 'claim', 0, 0, 30_000, 1, 0), (10, 'refund', 0, 0, 40_000), UPHELD(20, 30_000)], {}, {10: dict(asked=80_000), 20: dict(credited=30_000, posted_balance=80_000)}),
    ('RD3', [*TWO, (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 40_000)], {}, {8: dict(credited=30_000), 10: dict(debit=0, posted_balance=80_000)}),
    ('RD4', [*TWO, (3, 'refund', 0, 0, 100_000), CLAIM], {}, {5: dict(state=11, disputed=0)}),
    ('RD4', [*TWO, (3, 'refund', 0, 0, 40_000), CLAIM], {}, {5: dict(state=1, disputed=60_000)}),
    ('RD5', [*TWO, CLAIM, UPHELD(8, 100_000), BACK], {}, {8: dict(posted_balance=50_000), 10: dict(debit=100_000, posted_balance=50_000, credited=100_000)}),
    ('RD6', [(1, 'buy', 0, 100_000), (26, 'claim', 0, 0, 100_000, 1, 0), (41, 'refund', 0, 0, 100_000), UPHELD(51, 100_000)], HIGH,
     {32: dict(posted_balance=108_740), 41: dict(posted_balance=8_740), 51: dict(credited=0, fee_credited=2_500, interest_credited=6_240, posted_balance=0)}),
    ('RD7', [(1, 'buy', 0, 50_000), (5, 'buy', 1, 60_000), (5, 'buy', 2, 20_000), (10, 'claim', 0, 1, 60_000, 5, 1), (15, 'refund', 0, 1, 60_000)], HIGH,
     {10: dict(asked=50_000, day_sum=20_000), 14: dict(day_sum=20_000), 15: dict(asked=50_000, new_part=60_000, day_sum=20_000), 16: dict(day_sum=20_000)}),
    ('RD8', [*TWO, (8, 'missing', 0, 100_000, 5, 1)], {}, {8: dict(state=1, asked_less_missing=150_000)}),
    ('RD8', [*TWO, (8, 'missing', 0, 100_000, 5, 1), (20, 'refund', 0, 0, 100_000)], {}, {20: dict(state=1, asked_less_missing=50_000)}),
    ('RD9', [(1, 'buy', 0, 60_000), (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 30_000)], {}, {10: dict(debit=0, posted_balance=0)}),
    ('RD9', [(1, 'buy', 0, 60_000), (5, 'claim', 0, 0, 30_000, 1, 0), UPHELD(8, 30_000), (10, 'refund', 0, 0, 40_000)], {}, {10: dict(debit=10_000, posted_balance=0)}),
    ('RD10', [*TWO, CLAIM, BACK], HIGH, {91: dict(state=1, disputed=100_000), 92: dict(state=5, credited=0)}),
    ('RD11', [(1, 'buy', 0, 100_000), (1, 'buy', 1, 50_000), (5, 'claim', 0, 0, 100_000, 1, 0), (20, 'found', 0, 1, 100_000), (20, 'refund', 0, 0, 100_000)], {},
     {20: dict(credited=0, debit=0, posted_balance=50_000)}),
    *(('RD12', [*PARTED, (day, 'found', 0, 1, 100_000), (10, 'part', 0, 100_000, 1)], HIGH,
       {12: dict(credited=0, posted_balance=150_000), 24: dict(cycle_late_fee=2_500), 32: dict(posted_balance=160_240), 33: dict(day_sum=160_240)}) for day in (8, 12)),
    *(('RD13', [(1, 'buy', 0, 100_000, 1), (1, 'buy', 1, 500_000), (26, 'claim', 0, 0, 100_000, 1, 0), (30, 'refund', 0, 0, 100_000), (day, 'found', 0, 1, 100_000), (41, 'part', 0, 100_000, 1)], HIGH,
       {42: dict(credited=0, interest_credited=5_600, posted_balance=633_540)}) for day in (36, 42)),
    ('RD14', [(1, 'buy', 0, 100_000, 1), (5, 'part', 0, 50_000, 1), (10, 'claim', 0, 0, 100_000, 1, 0), (15, 'refund', 0, 0, 120_000), UPHELD(20, 100_000)], HIGH,
     {15: dict(new_part=50_000, asked=0, day_sum=0), 20: dict(credited=30_000, posted_balance=0, day_sum=0)}),
    ('RD15', [*TWO, *HALVES(1, 0), (10, 'refund', 0, 0, 30_000), UPHELD(20, 60_000), (20, 'found', 1, 1, 40_000)], {}, {10: dict(asked=50_000), 20: dict(credited=60_000, second=10_000, posted_balance=50_000)}),
    ('RD15', [(1, 'buy', 1, 50_000), (5, 'buy', 0, 100_000), (5, 'buy', 2, 20_000), *HALVES(5, 1), (15, 'refund', 0, 0, 30_000)], HIGH, {14: dict(day_sum=20_000), 15: dict(new_part=30_000, day_sum=20_000)}),
    ('RD16', [(1, 'buy', 0, 60_000, 1), (5, 'claim', 0, 0, 60_000, 1, 0), (10, 'refund', 0, 0, 40_000), (15, 'part', 0, 50_000, 1), (20, 'claim', 1, 0, 50_000, 15, 1, 1),
              UPHELD(25, 60_000), (25, 'found', 1, 1, 50_000)], {}, {20: dict(open_second=50_000), 25: dict(credited=20_000, second=50_000, posted_balance=0)}),
    *(('RD17', [(1, 'buy', 0, 100_000, 1), (1, 'buy', 1, 500_000), (28, 'claim', 0, 0, 100_000, 1, 0), *back, UPHELD(day, 100_000)], HIGH,
       {day: dict(credited=0, interest_credited=given, interest_sum=left, posted_balance=owed)})
      for back, day, given, left, owed in (([(36, 'refund', 0, 0, 40_000), (46, 'refund', 1, 0, 60_000)], 51, 6_200, 10_137_260, 533_540),
                                           ([(36, 'refund', 0, 0, 40_000), (46, 'refund', 1, 0, 60_000)], 65, 8_359, 2_272_108, 568_027))),
]


RUN = dict(R=11, F=8, A=2, START_DAY=21_184, DAYS=100, N=8, I=4, D=8, RUN_TAG=1, HOLD_DAYS=7)


def play(events, rate=0, late=(3_000, 4_100), look=None):
    m = Model(**RUN, LATE_FEE_FIRST=late[0], LATE_FEE_REPEAT=late[1])
    p, recs, paid = (lambda n: m.P0 + n), [(m.START_NS, A.OPENRATE(1, 99_999_999, 1, rate, m.START_NS))], 0
    for i, (d, kind, *x) in enumerate(events):
        t = m.START_NS + (d - 1) * DAY_NS + DAY_NS // 2 + i
        if kind == 'buy':                                   # number, amount, whether more parts come
            r = [A.DECIDE(1, p(x[0]), x[1], t, issuer=1), A.RECORD(1, p(x[0]), x[1], t, issuer=1), A.PART(1, p(x[0]), x[1], t, 0, int(len(x) > 2))]
        elif kind == 'part':
            r = [A.PART(1, p(x[0]), x[1], t, x[2], 1)]
        elif kind == 'claim':
            r = [A.CLAIMED(1, m.Q0 + x[0], p(x[1]), x[2], m.START_DAY - 1 + x[3], t, x[6] if len(x) > 6 else 3, x[5] if len(x) > 5 else 0, x[4])]
        elif kind == 'missing':
            r = [A.CLAIMED(1, m.Q0 + x[0], 0, x[1], m.START_DAY - 1 + x[2], t, NOT_CREDITED, 0, x[3])]
        elif kind == 'found':
            r = [A.FOUND(1, m.Q0 + x[0], x[1], x[2], t)]
        elif kind == 'refund':
            r = [REFUND(m.P1 + x[0], 1, p(x[1]), x[2], t)]
        else:
            r, paid = [A.PAY(1, m.A, paid, x[0], t)], paid + 1
        recs += [(t, q) for q in r]
    recs += [(m.START_NS + d * DAY_NS, A.TICK(m.START_NS + d * DAY_NS)) for d in range(1, RUN['DAYS'] + 1)]
    for t, q in sorted(recs, key=lambda e: e[0]):
        told = m.push(q)
        assert told != 'dead' and not m.dlq, (told, events)
        if told == 'tick' and look:
            look(m, (t - m.START_NS) // DAY_NS)
    return m


def told(events, **run):
    """{day: {what: value}} after the TICK that ends each day."""
    out = {}

    def look(m, day):
        led, d, r, book = m.ledger(0), m.dispute(0, 0), m.slot(m.P1), Book(m, 0)
        v, was = led.cycles_closed, out.get(day - 1, {}).get('interest_sum', 0)
        have = dict(posted_balance=led.posted_balance, cycle_late_fee=led.cycle_late_fee, interest_sum=led.interest_sum, day_sum=led.interest_sum - was)
        have.update({f: getattr(d, f) for f in ('state', 'disputed', 'credited', 'fee_credited', 'interest_credited')}, debit=r.debit, new_part=r.new_part, second=m.dispute(0, 1).credited,
                    open_second=m.dispute(0, 1).disputed)
        if v == 1:
            have.update(asked=book.B(0, 1), need=book.Q(0, 1), asked_less_missing=book.B(0, 1) + 100_000)
        out[day] = have
    play(events, look=look, **run)
    return out


def text(name):
    s = open(os.path.join(HERE, '..', '..', '..', '..', 'docs', 'intent', 'gym', 'card-year', 'rules', 'disputes-refunds-examples.md'), encoding='utf-8').read()
    return re.split(r'\n## ', s[s.index(f'\n## {name}: ') + 4:])[0]


def cases():
    """The examples that disagree with the model, with the values they state."""
    n, bad = 0, []
    for name, events, run, want in CASES:
        have, said = told(events, **run), text(name)
        for day, values in want.items():
            for f, v in values.items():
                n += 1
                if have[day][f] != v:
                    bad.append((name, day, f, have[day][f], v))
                if v and f != 'state' and f'{v:,}' not in said:
                    bad.append((name, day, f, v, 'is not in the text'))
    return n, bad


def alone():
    """Version 11 with one of the two kinds of slots missing: (examples, values, what differs) for each."""
    import disputes_examples as E
    sys.path.insert(0, os.path.join(HERE, '..', 'refunds'))
    mine = {k: dict(F[k]) for k in ('APPROVAL', 'REFUND')}
    import refunds_examples as R                            # its model lays the slots out as at version 9
    for k, fields in mine.items():
        F[k].update(fields)
    ds, n, bad = 0, 0, []
    for s in E.sections():
        if 'beside version' not in s:
            c, err = E.example(s, lambda par: Model(**{**par, 'F': 0}))
            ds, n, bad = ds + 1, n + c, bad + [(s.split(':')[0], *e) for e in err]
    print(ds, 'examples of disputes without a refund,', n, 'values,', len(bad), 'wrong', *bad[:3])
    rs, k, other = 0, 0, []
    for s in R.sections():
        if re.match(r'RF|RI', s):
            c, err = R.example(s, lambda par: Model(**{**{a: b for a, b in par.items() if a != 'R'}, 'R': 11, 'D': 0}))
            rs, k = rs + 1, k + c
            other += [(s.split()[0], *e) for e in err if not grace(e)]
    print(rs, 'examples of refunds without a dispute,', k, 'values,', len(other), 'wrong', *other[:3])
    import refunds_interest as I
    n, bad9, pairs = 0, [], []
    for s in open(I.FILE, encoding='utf-8').read().split('\n## ')[1:]:
        par, events, _ = R.records(s)
        m = Model(**{**par, 'R': 11, 'D': 0, 'LATE_FEE_FIRST': 0, 'LATE_FEE_REPEAT': 0})
        for q, *_ in events:
            m.push(q)
            if m.auth(0).status:
                m.auth(0).rate = m.auth(0).rate or 3_650    # the run of these examples: a rate of 36.5%
        for c, row in enumerate(next(x for x in R.tables(s) if x[0][0] == 'Statement')[1:]):
            z, back = m.statement(0, c), sum(net(q) for q in m.credited(0) if q.credited_cycle == c)
            have, n = (z.purchases, z.payments, back, z.interest_sum, z.interest_sum * 3_650 // 3_650_000, z.new_balance, z.minimum_due, z.flags >> 1 & 1), n + 8
            if have != tuple(map(R.num, row[1:])):
                bad9.append((s[:20], c, have))
    print('refunds-interest-examples.md without a dispute,', n, 'values,', len(bad9), 'wrong', *bad9[:3])
    import refunds_a

    def bare(m, h):                                         # refunds_a.py stands on version 7: without the sums and the marks of interest
        b, k = bytearray(m.slot(h).b), m.kind(h)
        for f in {'LEDGER': ('interest_sum', 'grace'), 'STATEMENT': ('interest_sum',)}.get(k, ()):
            o, n, _ = F[k][f]
            b[o:o + n] = bytes(n)
        b[41] &= 253 if k == 'STATEMENT' else 255
        return bytes(b)
    for s in R.sections():
        if re.match(r'RF', s):                              # DISP-007, byte for byte at every barrier but for interest, which refunds-interest-examples.md shows
            par, events, _ = R.records(s)
            old, new = refunds_a.Model(**{**par, 'R': 9}), Model(**{**par, 'R': 11, 'D': 8})
            same = True
            for q, *_ in events:
                old.push(q), new.push(q)
                if q[22] == 0xFF:
                    a, b = ([bare(m, h) for h in range(m.slot_count)] for m in (old, new))
                    same &= a == b[:len(a)] and not any(map(any, b[len(a):]))
            pairs += [s.split()[0]] * (not same or (old.egress, old.dlq) != (new.egress, new.dlq))
    print('refunds examples at versions 9 and 11 with other bytes:', len(pairs), *pairs[:9])
    return not bad and not other and not bad9 and not pairs


def grace(e):
    """The refunds examples state bit 0 of STATEMENT.flags alone; bit 1 is the mark of grace."""
    numbers = [x for x in e if isinstance(x, int)]
    return 'flags' in str(e) and len(numbers) >= 2 and numbers[-2] ^ numbers[-1] == 2


def broken(m, *_):
    """What of DV4, DV5, VI2 and VR1 does not hold."""
    out, led, book = [], m.ledger(0), Book(m, 0)
    v, ds = led.cycles_closed, [d for d in m.disputes(0) if 2 <= d.state <= 6]
    k = min(v, m.C)
    for t in range(k + 1):
        for name, field, lost in (('DV4', 'fee_credited', lambda i: book.fee(i) - book.K(i, t)), ('DV5', 'interest_credited', lambda i: book.J(i, i) - book.J(i, t))):
            if sum(getattr(d, field) for d in ds if d.closed_cycle <= t) != sum(lost(i) for i in range(min(t, k))):
                out.append(name)
    if 1 < v <= m.C and bool(led.grace & FROM_START) != bool(book.mark(v - 1, v)):
        out.append('VI2')
    for d in m.disputes(0):                                 # the part of VR1 about `refunded` (DISP-164)
        if d.refunded > d.disputed - d.credited or d.refunded and (d.reason == NOT_CREDITED or not m.named(0, d.approval_slot)):
            out.append('VR1')
    return out


def drawn(seed):
    """Up to three purchases in one or two parts, claims, some of them two about one part, verdicts, refunds and payments, at any order."""
    import random
    r, events, k, c = random.Random(seed), [], 0, 0
    for b in range(r.randint(1, 3)):
        x, d0 = r.choice((3, 10, 50, 60)) * 1_000 * r.randint(1, 3), r.choice((1, 1, 5, 20, 28, 40))
        parts = [(d0, x)]
        if r.random() < .5:
            parts = [(d0, x // 2), (d0 + r.choice((10, 33, 40)), x - x // 2)]
            events += [(d0, 'buy', b, x // 2, 1), (parts[1][0], 'part', b, x - x // 2, 1)]
        else:
            events.append((d0, 'buy', b, x))
        for n_, (d, y) in enumerate(parts):
            if c < 8 and r.random() < .7:
                q = d + r.randint(1, 45)
                events.append((q, 'claim', c, b, r.choice((y, y, y // 2)), d, 0 if d <= 1 else 1 if d <= 32 else 2 if d <= 60 else 3, n_))
                if r.random() < .8:
                    events.append((q + r.randint(0, 60), 'found', c, r.choice((1, 1, 1, 2, 3)), r.choice((y, y, y // 3))))
                c += 1
                if c < 7 and r.random() < .4:               # another claim about the same part, for another reason
                    q = max(q, d + r.randint(1, 45))
                    events.append((q, 'claim', c, b, r.choice((y // 2, y // 3)), d, 0 if d <= 1 else 1 if d <= 32 else 2 if d <= 60 else 3, n_, 1))
                    if r.random() < .8:
                        events.append((q + r.randint(0, 60), 'found', c, r.choice((1, 1, 1, 2, 3)), r.choice((y // 2, y // 3))))
                    c += 1
        for _ in range(r.choice((0, 1, 1, 2))):
            events.append((d0 + r.randint(1, 70), 'refund', k, b, r.choice((x, x // 2, x // 3, x + 500))))
            k += 1
    events += [(r.randint(3, 95), 'pay', r.choice((2_500, 10_000, 40_000, 100_000))) for _ in range(r.randint(0, 4))]
    return [e for e in events if e[0] < 100]


def runs(n):
    bad = []
    for seed in range(n):
        seen = []
        play(drawn(seed), look=lambda m, day: seen.extend((day, *broken(m)) for _ in [0] if broken(m)), **HIGH)
        if seen:
            bad.append((seed, seen[0]))
    print(n, 'runs;', len(bad), 'with a broken invariant', *bad[:5])
    return not bad


def main(argv):
    if argv[:1] == ['runs']:
        return runs(int(argv[1]) if argv[1:] else 300)
    n, bad = cases()
    print(len(CASES), 'runs of', len({c[0] for c in CASES}), 'examples,', n, 'values,', len(bad), 'wrong', *bad[:5])
    silent = []
    for rule in ('T1', 'T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'T8', 'T9', 'T10'):
        WRONG.clear()
        WRONG.add(rule)
        found_by = sorted({b[0] for b in cases()[1]}, key=lambda s: int(s[2:]))
        print('without', rule, 'wrong:', *found_by)
        silent += [rule] * (not found_by)
    WRONG.clear()
    return alone() and not bad and not silent


if __name__ == '__main__':
    sys.exit(not main(sys.argv[1:]))
