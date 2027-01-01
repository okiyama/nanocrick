"""Model B of the card year with every rules version that the design has (1 to 18, 20, 21) and a changed year, written straight
down without tables of rules.

It says the same rules another way than joined_a.py.  A request goes through two stations, the network and the issuer, and the first
that knows an answer returns it.  An approval is not taken through five rules but asked one question, "what does the slot say after
this step?".  Interest is not added day by day: between two events of an account its balance stands still, and the days since the last
event are added at once.  A purchase is two pots, what it had posted before the running cycle and in it, and a refund empties the first
before the second.  From version 13 on the approvals of a purchase are taken together: two rows of amounts side by side, what the numbers
claim beyond their approval and what the open ones have left (purchase).  The kept book of disputes is that of ../disputes/disputes_b.py,
replayed level by level, with the refunds of version 9 laid into it here.  When a payment comes back, the account's days are lived again one
by one from the kept ones, as in ../payments/pay_b.py (relive).  An offer of version 16 is worked out when the money of a step has come
(divide): the cents of the last statement lie in a row in the order in which money reaches them, what comes is laid along that row, and the
rest along the row of the debits that no statement has.  A record of version 21 is turned into the record of version 20 that says the same (NUMBER-027) and played as that.
The numbers of requirement lines in docs/intent/gym/card-year/rules/ stand where the wording decides.

Model(R=21, A=2, ...).push(record) and the rest as in joined_a.py; the fields are read by offset."""
import datetime
import os
import sys
from binascii import crc32
from collections import defaultdict, namedtuple
for _d in 'disputes', 'front-of-path':
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', _d))
import evidence_b
from disputes_b import IN_EFFECT, SLOT, Case, Kept, Line, least, money, out_of_balance, reach

DAY = 86_400 * 10**9
MAX = 10**8 - 1
YEAR = 3_650_000
LOW43 = (1 << 43) - 1
PENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)                  # APPROVAL.state
DEFAULTS = dict(A=2, START_DAY=21_184, DAYS=31, N=4, I=4, RUN_TAG=1, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100, HOLD_DAYS=7,
                STANDIN_TIMER_MS=2_000, STANDIN_MAX_AMOUNT=20_000, STANDIN_DAY_SUM=50_000, STANDIN_DAY_COUNT=5,
                STANDIN_DAY2_SUM=75_000, STANDIN_DAY3_SUM=75_000, STANDIN_DAY4_SUM=75_000, STANDIN_DAY2_COUNT=8, STANDIN_DAY3_COUNT=8,
                STANDIN_DAY4_COUNT=8, F=4, ENTRY_MAX_SWIPED=50_000, ENTRY_MAX_KEYED=20_000, ENTRY_MAX_ON_FILE=100_000,
                ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100, D=8, ESTIMATE_DAYS=30, ESTIMATE_LIFE_DAYS=90, PAYOUT_DAYS=5, PAYOUT_CYCLES=6, PLACES=0, OFFERS=0)      # PLACES 0: the least
SHUT = -1 << 63                                             # HISTORY: the balance of a day before the account was open
EVER = 1 << 40                                              # the day on which a refund is withdrawn that nobody withdraws


class Refused(Exception):
    pass


class Damaged(Exception):
    pass


class Undecided(Exception):
    """A payment came back to an account with a dispute (payments-design.md §19, questions 5 and 6), or one of the two stands beside an offer (OFFER-134)."""


def lay(row, supply):
    """Lays the supply along a row of (whose, cents) -> what is left of each owner's cents, and of the supply."""
    left = {}
    for whose, cents in row:
        x = min(cents, supply)
        supply -= x
        left[whose] = left.get(whose, 0) + cents - x
    return left, supply


def le(b, i, n):
    return int.from_bytes(b[i:i + n], 'little')


def with_bytes(r, *changes):
    """The record with (offset, width, value) written into it and its checksum made anew."""
    r = bytearray(r)
    for i, n, v in changes:
        r[i:i + n] = v.to_bytes(n, 'little')
    r[40:44] = bytes(4)
    r[40:44] = crc32(r).to_bytes(4, 'little')
    return bytes(r)


def calendar(day):
    return datetime.date.fromordinal(datetime.date(1970, 1, 1).toordinal() + day)


def number(cls, issuer, drawn):
    """9, the class, the issuer in five digits, eight digits, the check digit."""
    v, total, rest = (9 * 10**6 + cls * 10**5 + issuer) * 10**8 + drawn, 0, 0
    rest = v
    for k in range(15):                                     # from the right: the last of the fifteen is doubled, then every other one
        d = rest % 10 * (2 - k % 2)
        total += d // 10 + d % 10
        rest //= 10
    return v * 10 + (10 - total % 10) % 10


def class_of(v):
    return v // 10**14 - 90 if v else 0


class Req:
    """One approval as a step of version 13 sees it."""
    __slots__ = 'h n legs asked claimed back link day0 state answer flags hold posted since was new now got lost joined use'.split()


def overlaps(rows, cols):
    """Two lists of (key, amount) laid end to end from 0: yields (row, col, how much of the two lies over each other)."""
    i = j = at = 0
    ri, cj = (rows[0][1] if rows else 0), (cols[0][1] if cols else 0)
    while i < len(rows) and j < len(cols):
        end = min(ri, cj)
        if end > at:
            yield rows[i][0], cols[j][0], end - at
        at = end
        if ri == end:
            i += 1
            ri += rows[i][1] if i < len(rows) else 0
        if cj == end:
            j += 1
            cj += cols[j][1] if j < len(cols) else 0


def found(c):
    """What a case was found to be worth, whoever has returned it: DISP-160."""
    return {2: c.disputed, 3: min(c.found, c.disputed), 5: c.disputed}.get(c.state, 0)


Back = namedtuple('Back', 'cycle item net new day gross mark until gone')  # a refund that was credited; net: what it takes off; until, gone:
                                                            # the day and the cycle from which on it no longer does


def reached(whole, won, most, rest_of=lambda c: MAX):
    """`reach` with each case at what it was found to be worth; most(approval): the cap of a purchase that a refund names, or None;
    rest_of(case): the most that a refund has left of it, DISP-168."""
    lots = defaultdict(lambda: ([], []))
    for n, cs in enumerate((whole, won)):
        for c in cs:
            lots[c.item if c.reason != 4 else 0][n].append(c)
    out = {}
    for item, (w, g) in lots.items():
        cap = most(item) if item else None
        rest = [c for c in g if all(c is not e for e in w)]  # a case in both is one of `whole`
        x = reach(*([c._replace(credited=min(found(c), rest_of(c)), disputed=min(c.disputed, rest_of(c))) for c in cs] for cs in (w, rest)))
        out[item] = x if cap is None else min(x, cap)
    return out


class Year(Kept):
    """The kept book beside refunds: DISP-139, -161 to -163.  alone: with the purchases of the running cycle only."""

    def __init__(self, card, a, s0, rate, st, flags, cs, backs, alone=False, base=None, in_time=None):
        self.base, self.in_time = base, in_time or {}       # PAY-196, -197: where a payment came back, what each statement holds beside its fees and
        super().__init__(card, s0, rate, st, flags, cs, [c for c in cs if c.state in (2, 3, 5)])
        self.a, self.backs, self.named, self.alone = a, backs, {b.item for b in backs if b.item}, alone
        self.taken = [sum(c.fee + c.interest for c in self.won if c.closed <= i) for i in range(len(st))]

    def of_cycle(self, v):
        return Year(self.card, self.a, self.s0, self.rate, self.st, self.flags, [c for c in self.cs if c.g == v and c.reason != 4], self.backs, True)

    def level(self, t):
        """Where the test of a cycle was met by a payment that came back, its mark is worked out as soon as statement t - 1 is judged at level t."""
        if t not in self.in_time:
            return super().level(t)
        keep, self.flags = self.flags, [*self.flags[:t], 1, *self.flags[t + 1:]]
        super().level(t)                                    # nothing that it works out before its last mark reads that mark
        b, b0 = self.asks[t][t - 1][0], self.asks[t - 1][t - 1][0]
        on = int(self.in_time[t] < b and not (b < b0 and self.st[t - 1].paid >= b))
        self.G[t][t] = on
        self.flags = [*keep[:t], on, *keep[t + 1:]]

    def kept_out(self, j, d, won, own=False):
        """What the cases keep out of a figure of day d of cycle j, with the credits `won` known: of its balance, or of its purchases."""
        side = self.of_cycle(j) if own else self
        ids = {id(c) for c in won}
        sight = [(c, side.balance_of(c, j, not own, d)) for c in side.cs]
        return sum(reached([c for c, (_, idle) in sight if idle], [c for c, (there, _) in sight if there and id(c) in ids],
                           lambda item: side.most(j, not own, d, item), lambda c: side.rest_of(c, None, d)).values())

    def posted(self, item, upto):
        """What a purchase had posted when cycle `upto` ended."""
        return self.card.g(item, 56, 4) - (self.card.g(item, 32, 4) if self.card.g(item, 51, 1) > upto else 0)

    def off(self, b, i, lenient=False):
        """Whether the old part of b came off statement i before its tests; one withdrawn before the due day did for the minimum only."""
        return b.cycle == i + 1 and not b.mark & 4 and (lenient or b.until >= self.st[i].due)

    def returned(self, i, item=None, lenient=False):        # DISP-161, PAYOUT-044, -137
        return sum(b.net - b.new for b in self.backs if self.off(b, i, lenient) and item in (None, b.item))

    def lent(self, i, d, rest):
        """The cent-days, from the cut of statement i to day d, on which a refund stood that was withdrawn in time: PAYOUT-136."""
        brief = [b for b in self.backs if self.off(b, i, True) and not self.off(b, i)]
        return sum(min(rest, sum(b.net - b.new for b in brief if b.day <= q < b.until)) for b in brief[:1] for q in range(self.st[i].cut, d + 1))

    def rest_of(self, c, i=None, d=-1, lenient=False):
        """What a refund has left of a case, where such a refund has come off statement i or off the balance of day d."""
        since = [b for b in self.backs if b.item == c.item and b.day >= self.s0 + c.opened]
        here = [b.day <= d < b.until or i is not None and (b.cycle <= i < b.gone or self.off(b, i, lenient)) for b in since]
        if not c.refunded or not any(here):
            return MAX
        to_come = sum(b.net for b, yes in zip(since, here) if b.until == EVER and not yes)                 # a later refund has returned nothing yet
        return min(c.disputed, c.disputed - c.refunded + to_come)

    def charged(self, i, item, lenient=False):              # DISP-162 without its term for disputes
        if item in self.named:
            return max(0, self.posted(item, i) - sum(b.net for b in self.backs if b.item == item and b.cycle <= i < b.gone) - self.returned(i, item, lenient))

    def most(self, j, from_start, d, item):                 # DISP-163
        if item not in self.named:
            return None
        g, mine = self.card.g, [b for b in self.backs if b.item == item]
        here = g(item, 32, 4) if g(item, 51, 1) == j else g(item, 56, 4) if g(item, 51, 1) > j else 0
        here -= sum(b.new for b in mine if b.cycle == j and b.day <= d < b.until)
        if self.alone:
            return here
        if j and not from_start and d <= self.st[j - 1].due:
            return self.charged(j - 1, item) + here
        return max(0, self.posted(item, j) - sum(b.net for b in mine if b.day <= d < b.until))

    def lifted(self, j, from_start, last, was, now, fees, costs):
        z = self.st[j - 1] if j else None
        begin = (z.closing + 1 if from_start else z.cut) if z else self.s0
        total = max(0, last + 1 - begin) * (sum(costs) + sum(fees[:j - 1] if j else [])) + (max(0, last - z.due) * fees[j - 1] if j else 0)
        was, now = ([{id(c) for c in part} for part in pair] for pair in (was, now))
        known = {}
        for d in range(begin, last + 1) if was != now else ():
            sight = tuple(self.balance_of(c, j, from_start, d) for c in self.cs)
            caps = {item: self.most(j, from_start, d, item) for item in self.named}
            z_of = j - 1 if j and not from_start and not self.alone and d <= self.st[j - 1].due else None
            rests = {c: self.rest_of(c, z_of, d) for c in self.cs}
            key = sight, tuple(caps.values()), tuple(rests.values())
            if key not in known:
                left = lambda pair: sum(reached([c for c, (there, idle) in zip(self.cs, sight) if idle or there and id(c) in pair[0]],
                                                [c for c, (there, _) in zip(self.cs, sight) if there and id(c) in pair[1]], caps.get, rests.get).values())
                known[key] = left(now) - left(was)
            total += known[key]
        return total

    def ask(self, i, t, K, J, Q):
        z, s0 = self.st[i], self.s0
        now = [c for c in self.cs if c.g <= i + (c.reason == 4) and s0 + c.opened <= z.due and (c.state == 1 or c.closed > i)]
        given = [c for c in self.won if c.closed <= t]
        fees, costs, seen = [], [], False
        for j in range(i + 1):
            r = 0
            if now and Q[j]:
                was = self.G[j][j - 1] if j else 0
                r = self.lifted(j, was, self.st[j].closing, ([], given), (now, given), [x - y for x, y in zip(K, fees)], [x - y for x, y in zip(J[:j], costs)])
            costs.append(self.cents(Q[j] - r) if now else J[j])
            if j < i:
                touched = any(c.g <= j + (c.reason == 4) and s0 + c.opened > self.st[j].due for c in now)
                fees.append(0 if touched else min(K[j], self.card.p['LATE_FEE_FIRST']) if seen else K[j])
                seen |= touched
        since = [c for c in given if c.closed > i]

        def most(item, lenient=False):
            cap = self.charged(i, item, lenient)
            return None if cap is None else max(0, cap - sum(c.credited for c in self.cs if c.item == item and c.reason != 4 and c.state in (2, 3, 5) and c.closed <= i))
        out = lambda mine, soft=False: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], lambda item: most(item, soft),
                                                   lambda c: self.rest_of(c, i, lenient=soft)).values())
        if self.base is None:
            bare = z.nb + self.taken[i] - sum(self.st[h].fee for h in range(i)) - sum(self.st[h].cost for h in range(i + 1))
        else:
            bare = self.base[i]
        bare -= self.returned(i)
        owed = bare + sum(K[:i]) + sum(J[:i + 1]) - sum(c.credited for c in since if c.g <= i)
        asked = bare + sum(fees) + sum(costs) - out(lambda c: c.g <= i)
        missing = out(lambda c: c.reason == 4 and c.g == i + 1)
        soft = bare + self.returned(i) + sum(fees) + sum(costs) - out(lambda c: c.g <= i, True)         # what the minimum is taken of
        cap = max(0, min(soft - self.returned(i, None, True), least(soft, costs[i] + (fees[-1] if i else 0))))
        return asked - missing, cap - missing, cap, owed

    def tariff(self, i, K):
        return self.card.p['LATE_FEE_REPEAT' if any(K[max(0, i - 6):i]) else 'LATE_FEE_FIRST']


class Model:
    def __init__(self, R=21, PRIOR_R=None, PRIOR_TAG=1, CHANGE_EPOCH=1, **given):
        if not (1 <= R <= 18 or R in (20, 21)):
            raise Refused('no such version')
        assert not set(given) - set(DEFAULTS), given
        p = self.p = {**DEFAULTS, **given}
        within = lambda low, high, *names: all(low <= p[n] <= high for n in names)
        ok = within(1, 2**32, 'A') and within(1, 60_000, 'START_DAY') and within(1, 3_660, 'DAYS') and within(1, 65_535, 'I')
        ok &= within(1, 2_047 if R >= 7 else 65_535, 'N') and within(1, 2**64 - 1, 'RUN_TAG')
        ok &= R < 3 or within(0, 65_535, 'LATE_FEE_FIRST', 'LATE_FEE_REPEAT')
        ok &= R < 4 or within(1, 3_660, 'HOLD_DAYS')
        ok &= R < 6 or within(0, 2**32 - 2, 'STANDIN_TIMER_MS') and within(0, MAX, 'STANDIN_MAX_AMOUNT', 'STANDIN_DAY_SUM')
        ok &= not 6 <= R <= 16 or within(0, 255, 'STANDIN_DAY_COUNT')
        ok &= R < 9 or within(0, 65_535, 'F')
        ok &= R < 11 or within(0, 65_535, 'D')
        ok &= R < 13 or within(1, 3_660, 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')
        ok &= R < 14 or within(0, 6, 'PAYOUT_DAYS') and within(0, 255, 'PAYOUT_CYCLES') and p['PAYOUT_CYCLES'] != 1
        self.limits = [(p['STANDIN_DAY%s_SUM' % d], p['STANDIN_DAY%s_COUNT' % d]) for d in ('', 2, 3, 4)]
        if R >= 17:
            low = 0, 0
            for pair in self.limits:                        # each day allows at least what the day before does
                ok &= low[0] <= pair[0] <= MAX and low[1] <= pair[1] <= 31
                low = pair
        ok &= R < 20 or within(0, MAX, *(n for n in p if n.startswith('ENTRY_MAX'))) and within(0, 255, 'ENTRY_POINTS')
        ok &= R < 16 or within(0, 1, 'OFFERS')
        if not ok:
            raise Refused('a run parameter')
        if R >= 12 and (p['A'] - 1) // p['I'] >= 10**8:
            raise Refused('I')
        if PRIOR_R is not None:
            if R - PRIOR_R != 1 or PRIOR_R not in (4, 5) or p['RUN_TAG'] == PRIOR_TAG or not (0 < CHANGE_EPOCH < 2**64 and 0 < PRIOR_TAG < 2**64):
                raise Refused('no such change')
        self.last_R, self.last_tag, self.prior, self.change = R, p['RUN_TAG'], PRIOR_R and (PRIOR_R, PRIOR_TAG), CHANGE_EPOCH
        self.R, self.tag = self.prior or (R, p['RUN_TAG'])
        self.A, self.N, self.I = p['A'], p['N'], p['I']
        self.F, self.D = p['F'] if R >= 9 else 0, p['D'] if R >= 11 else 0
        self.start, self.stop = p['START_DAY'], p['START_DAY'] + p['DAYS']
        a, b = calendar(self.start), calendar(self.stop - 1)
        self.C = 12 * (b.year - a.year) + b.month - a.month + 1
        self.P0 = 1 + self.A * (2 + self.C)                 # the first APPROVAL slot
        self.Q0 = self.P0 + self.A * self.N                 # the first REFUND slot
        self.D0 = self.Q0 + self.A * self.F                 # the first DISPUTE slot
        self.Y0 = self.D0 + self.A * self.D                 # the first PAYOUT slot: one that waits, those asked for, those of age
        self.late_places = 1 + (p['DAYS'] + p['PAYOUT_DAYS']) // (p['PAYOUT_DAYS'] + 1)
        self.Y = 0 if R < 14 else self.late_places + (p['PAYOUT_CYCLES'] and 1 + (self.C - 1) // p['PAYOUT_CYCLES'])
        self.slot_count = self.M0 = self.Y0 + self.A * self.Y  # from version 15 on the first place of a payment
        self.M = 0
        if R >= 15:
            self.M = (p['PLACES'] or 2 * self.C + 51) + 1   # the places of an account, the one for all higher numbers included
            if not 2 * self.C + 52 <= self.M <= 65_536:
                raise Refused('PLACES')
            self.H0 = self.M0 + self.A * self.M             # the first HISTORY slot
            self.slot_count = self.H0 + 24 * self.A
        self.on, self.O0 = p['OFFERS'] * (R >= 16), self.slot_count                       # one OFFER slot for each account, then their statements
        self.slot_count += self.on * self.A * (1 + self.C)
        if self.slot_count >= 2**32:
            raise Refused('slot_count')
        self.t = bytearray(64 * self.slot_count)
        self.egress, self.dlq, self.epoch, self.ended = [], [], 0, False
        self.owner, self.file, self.waiting, self.committed, self.read = {}, b'', b'', 0, 0

    disk = property(lambda self: self.file)

    # -- bytes of a slot
    def g(self, h, o, n, signed=False):
        return int.from_bytes(self.t[64 * h + o:64 * h + o + n], 'little', signed=signed)

    def s(self, h, o, n, v):
        self.t[64 * h + o:64 * h + o + n] = (v & (1 << 8 * n) - 1).to_bytes(n, 'little')

    def add(self, h, o, n, v):
        self.s(h, o, n, self.g(h, o, n) + v)

    def bits(self, h, o, b):
        self.t[64 * h + o] |= b

    def slot(self, h):
        return bytes(self.t[64 * h:64 * h + 64])

    def ledger_slot(self, a): return 1 + self.A + a
    def statement_slot(self, a, c): return 1 + 2 * self.A + a * self.C + c
    def offer_bill(self, a, c): return self.O0 + self.A + a * self.C + c
    def approval_slot(self, a, n): return self.P0 + a * self.N + n

    # -- a record as it comes
    def push(self, rec):
        rec = bytes(rec)
        if self.ended:
            return
        if self.R < 21:
            return self.take(rec, rec)
        if rec[22] == 0xFF:
            self.file, self.waiting = self.file + self.waiting, b''
        self.read += 1
        kind = le(rec, 20, 2) if rec[22] == 1 and not self.host(rec) else 0
        came, twin = rec, rec
        if kind in (2, 3) and rec[44]:
            came, twin = self.resolved(rec)
        elif kind == 1:
            v = le(rec, 32, 8)
            twin = with_bytes(rec, (32, 8, 0)) if self.drawn(v, le(rec, 16, 4), (0,)) and rec[44] else None
        elif kind == 12:
            v, h = le(rec, 32, 8), le(rec, 16, 4)
            good = 1 <= h <= self.A and self.drawn(v, h, (1, 2, 3)) and rec[44]
            twin = with_bytes(rec, (32, 8, self.made(class_of(v), h))) if good else None
        if twin is None:
            return self.dead(came, 11, 0)
        sent = len(self.egress)
        if self.take(twin, came) and kind in (1, 12):
            self.creation(rec, binds=kind == 1 or rec[64] == 1)
        if len(self.egress) > sent:
            self.egress[sent] = with_bytes(came, (22, 1, 2))

    def dead(self, rec, reason, op):
        self.dlq.append(rec[:45] + bytes((op, reason, 0)) + rec[48:])

    def take(self, r, came):
        """Judges r and applies it; a dead letter has the bytes of `came`. True when r is accepted."""
        reason = self.host(r)
        if reason:
            return self.dead(came, reason, 0xFF)
        status, stamp = r[22], le(r, 8, 8)
        if status == 0xFF:
            self.epoch, self.committed = le(r, 0, 8), len(self.file)
            if self.prior and self.epoch == self.change:
                self.R, self.tag = self.last_R, self.last_tag
        elif status == 0xFE:
            self.ended = True
        elif status == 0xFC:
            self.tick(stamp)
        elif not self.form(r):
            self.dead(came, 11, 0)
        else:
            self.apply(r, (stamp - (self.start - 1) * DAY) // 10**9)
            return True

    def host(self, r):
        if r[44] & 1 and le(r, 40, 4) != le(with_bytes(r), 40, 4):
            return 4
        status, layout = r[22], r[23]
        if status == 2:
            return 3
        if status == 0xEE:
            return 1
        if status not in (1, 0xFC, 0xFE, 0xFF):
            return 2
        if r[44] > 1 or le(r, 45, 19):
            return 5
        if status == 1:
            return 0 if layout == 0xA0 and le(r, 16, 4) < self.slot_count else 8 if layout == 0xA0 else 7 if 0 < layout < 6 else 6
        if le(r, 16, 6) or layout or le(r, 24, 16) or any(r[64:]):
            return 10
        return 9 if status == 0xFF and le(r, 0, 8) <= self.epoch else 0

    def form(self, r):
        """The application's checks, kind by kind."""
        R, h, kind, amount, second = self.R, le(r, 16, 4), le(r, 20, 2), le(r, 24, 8), le(r, 32, 8)
        empty = R >= 13 and (kind == 7 or kind in (2, 3) and r[97] == 2) or R >= 17 and kind == 17      # asks for nothing and is taken
        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and (amount > 0 or empty) and amount <= MAX):
            return False
        zero_from = lambda i: not any(r[i:])
        account_ok = 1 <= h <= self.A
        if kind == 12 and R >= 12:
            return account_ok and self.credential_form(r, h, amount, second)
        if kind in (2, 3):
            if second and not (R >= 12 and second in [self.made(c, le(r, 64, 4)) for c in (1, 2, 3)]):
                return False
        elif second:
            return False
        if kind == 1:
            return account_ok and 1 <= r[64] <= 28 and r[65] == 0 and le(r, 66, 2) <= (10_000 if R >= 8 else 0) and zero_from(68)
        if kind in (5, 20) and R >= 15:
            a, m = le(r, 64, 4), le(r, 68, 2)
            return 1 <= a <= self.A and h == self.M0 + (a - 1) * self.M + min(m, self.M - 1) and (zero_from(70) if kind == 5 else not le(r, 70, 2) and zero_from(80))
        if kind == 5:
            return R >= 2 and self.A < h <= 2 * self.A and le(r, 64, 4) == h - self.A and le(r, 68, 2) < 65_535 and zero_from(70)
        if kind == 6:
            return R >= 5 and account_ok and amount < 65_536 and zero_from(64)
        account, approval = le(r, 64, 4), le(r, 68, 4)
        if not 1 <= account <= self.A:
            return False
        if kind in (9, 10):
            return R >= 11 and self.D0 <= h < self.Y0 and account == 1 + (h - self.D0) // self.D and self.dispute_form(r, account - 1, kind)
        if kind == 14:
            return R >= 14 and amount == 1 and h == self.Y0 + (account - 1) * self.Y and zero_from(68)
        if kind == 15:
            return R >= 14 and 0 <= h - self.Q0 - (account - 1) * self.F < self.F and zero_from(69)
        if kind == 16:                                      # its terms: kind, window, rate, further cycles
            return self.on == 1 and h == self.O0 + account - 1 and 0 < r[69] < 13 and 5 < r[72] < 37 and zero_from(73) \
                and (r[68] == 1 and le(r, 70, 2) <= 10_000 or r[68] == 2 and not le(r, 70, 2))
        own = 0 <= approval - self.approval_slot(account - 1, 0) < self.N
        if kind == 11:
            return R >= 9 and 0 <= h - self.Q0 - (account - 1) * self.F < self.F and (own or approval == 0) and zero_from(80)
        if not own or h != (account if kind in (2, 17) else approval):
            return False
        if kind in (2, 3):
            if R < 10:
                return zero_from(84 if R >= 6 else 80)
            if R >= 13:
                extends, first = r[97] == 2, le(r, 98, 2)
                if r[97] > 2 or first and not extends or extends and approval - self.approval_slot(account - 1, 0) <= first:
                    return False
            return not le(r, 86, 2) and not r[96] and zero_from(97 if R < 13 else 100) and self.front(r) in ('proven', 'claimed')
        if kind == 4:
            return zero_from(80) if R < 7 else r[80] < 32 and r[81] < 2 and zero_from(82)
        if kind == 7:
            return R >= 6 and zero_from(80)
        if kind == 8:
            return R >= 7 and zero_from(80)
        return kind == 17 and R >= 17 and zero_from(84)

    def dispute_form(self, r, a, kind):
        if kind == 10:
            return not any(r[68:72]) and 1 <= r[72] <= 3 and not any(r[73:])
        item, reason, part, g = le(r, 68, 4), r[72], r[73], r[74]
        if r[75] or any(r[80:]) or g > self.C or not self.start <= le(r, 76, 4) < self.stop:
            return False
        return item == part == 0 if reason == 4 else reason in (1, 3) and part < 32 and self.approval_slot(a, 0) <= item < self.approval_slot(a + 1, 0)

    def front(self, r):
        """How the card was shown: malformed, refused, claimed or proven."""
        mode, value = r[84], r[88:96]
        online, there = divmod(r[85], 2)
        if not 1 <= mode <= 6 or online > 2 or not there and any(value):
            return 'malformed'
        if there:                                           # a value is there where a chip or a completed checkout makes one
            if mode <= 2 and online == 0 or mode == 6 and online == 2:
                return 'proven' if value == evidence_b.value(r) else 'refused'
            return 'refused'
        if mode == 6:
            return 'claimed' if online < 2 else 'refused'
        return 'claimed' if mode >= 3 and online == 0 else 'refused'

    def credential_form(self, r, h, amount, second):
        cls = next((c for c in (1, 2, 3) if second == self.made(c, h)), 0)
        action, kind, month = r[64], r[65], r[66]
        merchant = le(r, 68, 4)
        if not cls or r[67] or any(r[72:]):
            return False
        if action == 2:
            return amount == MAX and kind == month == merchant == 0
        if action != 1 or month > 127 or merchant >> 20:
            return False
        if cls == 3:
            return kind in (4, 5) and not merchant or kind in (6, 7)
        return amount == MAX and (kind in (1, 3) and not merchant or kind == 2)

    # -- numbers
    def made(self, cls, h):
        """The number of version 12 of a class for the account of AUTH slot h."""
        d, i = divmod(h - 1, self.I)
        return number(cls, 1 + i, d)

    def drawn(self, v, h, classes):
        """Whether v is a number of version 21 of one of the classes and of the issuer of AUTH slot h."""
        return 9 * 10**15 <= v < 94 * 10**14 and class_of(v) in classes and v == number(class_of(v), 1 + (h - 1) % self.I, v // 10 % 10**8)

    def resolved(self, r):
        """(the resolved record, its twin or None): NUMBER-018 to -022, -027."""
        v, n = le(r, 32, 8), le(r, 68, 4)
        if le(r, 16, 4):
            return with_bytes(r, (16, 4, 0)), None
        if v not in self.owner or le(r, 64, 4) or n >= self.N:
            return r, None
        h = self.owner[v]
        slot = self.approval_slot(h - 1, n)
        came = with_bytes(r, (16, 4, h if r[20] == 2 else slot), (64, 4, h), (68, 4, slot))
        twin = with_bytes(came, (32, 8, self.made(class_of(v), h) if class_of(v) else 0))
        if r[85] % 2:                                       # right stays right, wrong stays wrong
            right = came[88:96] == evidence_b.value(came)
            twin = with_bytes(twin, (88, 8, le(evidence_b.value(twin), 0, 8) ^ (not right)))
        return came, twin

    def places(self):
        """What the file and what waits for it say is settled."""
        lines = self.file + self.waiting
        return {(le(lines, i + 8, 4), lines[i + 12]) for i in range(0, len(lines), 32)}

    def checksum(self, k, line):
        return crc32(self.last_tag.to_bytes(8, 'little') + k.to_bytes(8, 'little') + line)

    def creation(self, r, binds):
        v, h, done = le(r, 32, 8), le(r, 16, 4), self.places()
        if (h, class_of(v)) in done:
            return
        binds = binds and v not in self.owner
        line = r[32:40] + r[16:20] + bytes((class_of(v), binds, 0, 0)) + (self.read - 1).to_bytes(8, 'little')
        self.waiting += line + self.checksum(len(done), line).to_bytes(8, 'little')
        if binds:
            self.owner[v] = h

    # -- what a record writes
    def apply(self, r, second):
        R, h, kind, x = self.R, le(r, 16, 4), le(r, 20, 2), le(r, 24, 8)
        if kind == 1:
            if not self.g(h, 0, 1):
                self.s(h, 0, 2, 1 | r[64] << 8)
                self.s(h, 6, 2, le(r, 66, 2))
                self.add(h, 8, 8, x)
                self.s(h, 24, 4, x)
                if R >= 18:
                    self.s(h, 46, 2, self.numbered(le(r, 8, 8)))
        elif kind == 2:
            self.decide(r, h, x)
        elif kind == 3:
            if R >= 13 and r[97] == 2 and not self.g(h, 44, 2):
                self.s(h, 44, 2, 1 + le(r, 98, 2))
            if not self.g(h, 0, 1) & 1:
                self.bits(h, 0, 1 | (64 * r[97] + 64 * (r[97] == 2) if R >= 13 else 0))
                self.s(h, 2, 2, le(r, 76, 2))
                self.s(h, 4, 12, x | second << 32 | le(r, 72, 4) << 64)
                if R >= 10:
                    shown = r[84] | r[85] >> 1 << 3 | (32 if self.front(r) == 'proven' else 64)
                    by_card = R >= 20 and class_of(le(r, 32, 8)) == 3 and not self.g(h, 56, 4)
                    self.s(h, 1, 1, shown | 128 * by_card)
        elif kind == 4:
            part = 1 << r[80] if R >= 7 else 1
            seen = self.g(h, 24, 4) if R >= 7 else self.g(h, 0, 1) >> 1 & 1
            if not seen & part:
                self.s(h, 16, 8, self.g(h, 16, 4) + x | second << 32)
                self.bits(h, 0, 2)
                if R >= 7:
                    self.s(h, 24, 4, seen | part)
                    if r[81] == 0:
                        self.bits(h, 0, 16 if self.g(h, 0, 1) & 8 else 8)
        elif kind in (5, 20) and R >= 15:
            self.place(h, kind == 5, x, le(r, 8 if kind == 5 else 72, 8), (h - self.M0) % self.M == self.M - 1)
        elif kind == 5:
            self.payment(h, x, le(r, 68, 2))
        elif kind == 6:
            if not self.g(h, 40, 2):
                self.s(h, 40, 2, x)
        elif kind == 7:
            if R < 17 or self.g(h, 0, 1) & 1 == 0 or self.g(h, 4, 4) == x:
                self.bits(h, 0, 4)
        elif kind == 8:
            self.bits(h, 0, 32)
            if x > self.g(h, 28, 4):
                self.s(h, 28, 4, x)
        elif kind == 11:
            if not self.g(h, 0, 1) & 1:
                self.bits(h, 0, 1)
                self.s(h, 4, 16, le(r, 68, 4) | x << 32 | second << 64 | le(r, 72, 4) << 96)
        elif kind == 14:
            if not self.g(h, 0, 1):
                self.s(h, 0, 8, 1 | second << 32)
        elif kind == 15:
            if not self.g(h, 0, 1) & 2:
                self.bits(h, 0, 2)
                self.s(h, 1, 1, r[68])
                self.s(h, 20, 8, second | x << 32)
        elif kind == 12:
            self.credential(r, h, x)
        elif kind == 16:
            if not self.g(h, 0, 1):
                self.s(h, 0, 10, 1 | r[68] << 8 | le(r, 70, 2) << 16 | x << 32 | r[69] << 64 | r[72] << 72)
        elif kind in (9, 10):
            c = Case(*SLOT.unpack_from(self.t, 64 * h))
            bit = kind - 8
            said = dict(reason=r[72], part=r[73], item=le(r, 68, 4), claim=x, posted=le(r, 76, 4) - self.start, g=r[74]) if kind == 9 else dict(verdict=r[72], found=x)
            if not c.legs & bit:
                self.put(h, legs=c.legs | bit, **said, **{'claim_s' if kind == 9 else 'found_s': second})
            elif c._replace(**said) != c:
                self.put(h, legs=c.legs | 4 * bit)
        else:
            self.late(r, h, x)

    def payment(self, h, x, m):
        """Byte 32: the payments of the window in 43 bits and, from version 3 on, five bits for the numbers below the highest that are owed."""
        word, following = self.g(h, 32, 6), self.g(h, 38, 2)
        if m >= following:
            if self.R >= 3:
                skipped = m - following
                owed = word >> 43 << 1 if following else 0  # the highest until now came: a 0 in front of the older bits
                owed = (owed << skipped | (1 << skipped) - 1) & 31 if skipped < 5 else 31
                word = word & LOW43 | owed << 43
            self.s(h, 38, 2, m + 1)
        else:
            bit = 1 << 43 + following - 2 - m if following - 2 - m >= 0 else 0
            if self.R < 3 or not 0 <= following - 2 - m < 5 or not word & bit:
                return
            word -= bit
        self.s(h, 32, 6, word + x)

    def place(self, h, pays, x, at, last):
        """A payment or a return at a place: (amount, time) of the two records are compared, PAY-021 to -032."""
        legs, there = self.g(h, 0, 1), (self.g(h, 4, 4), self.g(h, 24, 8))
        mine, other = (1, 2) if pays else (2, 1)
        fits = not last and (not legs or there == (x, at))
        if pays and not last and legs == 2 and not fits:    # a return waited for another payment
            self.s(h, 2, 2, min(self.g(h, 2, 2) + 1, 65_535))
            legs, fits = 0, True
        if fits and not (legs & mine and not pays):
            self.s(h, 0, 1, legs | mine)
            self.s(h, 4, 4, x)
            self.s(h, 24, 8, at)
        elif pays:
            self.add(h, 8, 4, 1)
            self.add(h, 16, 8, x)
        else:
            self.s(h, 2, 2, min(self.g(h, 2, 2) + 1, 65_535))

    def credential(self, r, h, x):
        """The three words are a kind, a state from bit 3, a last month from bit 5, a merchant from bit 12."""
        cls = class_of(le(r, 32, 8))
        o = {1: 48, 2: 52, 3: 60}[cls]
        if r[64] == 2:
            self.s(h, o, 4, self.g(h, o, 4) & ~(3 << 3) | 2 << 3)
        elif not self.g(h, o, 4) >> 3 & 3:
            self.s(h, o, 4, r[65] | 1 << 3 | r[66] << 5 | le(r, 68, 4) << 12)
            if cls == 3:
                self.s(h, 56, 4, x)

    # -- a request: the network, then the issuer
    def decide(self, r, h, x):
        R, n = self.R, (le(r, 68, 4) - self.P0) % self.N
        known = self.g(h, 36, 2)                            # the number after the highest that the network has seen
        claimed = R >= 20 and self.front(r) == 'claimed'
        if claimed and n > known + 15:
            return
        full = R >= 5 and self.counted_out(h, n)
        i = n - self.g(h, 2, 2)
        answered = i < 0 or i < 16 and self.g(h, 16, 8) >> 4 * i & 15
        if answered:
            if R == 6 and self.prior and self.prior[0] == 5 and self.g(0, 0, 8) != self.tag:
                if le(r, 78, 2) == 1 + (h - 1) % self.I and le(r, 80, 4) > self.p['STANDIN_TIMER_MS']:
                    self.instead(h, n, x, known)            # until the first TICK the network may see again what the account has answered
                self.s(h, 36, 2, max(known, n + 1))
            return
        code = self.network(r, h, n, x, known, claimed)
        if code in (0, 11):                                 # the issuer is asked; 11: a limit on claimed requests stands against it
            code = self.issuer(r, h, x, full, code)
        self.s(h, 4, 2, max(self.g(h, 4, 2), n + 1))
        if R >= 6:
            self.s(h, 36, 2, max(known, n + 1))
        if i > 15:
            return
        self.add(h, 16, 8, code << 4 * i)
        if code == 1:
            self.add(h, 28, 4, x)
            if class_of(le(r, 32, 8)) == 3:
                self.add(h, 56, 4, -x)
                if self.g(h, 60, 4) & 7 in (5, 7):
                    self.add(h, 60, 4, 1 << 3)              # single use: from active to ended
        if code in (1, 6):
            self.egress.append(with_bytes(r, (22, 1, 2)))

    def counted_out(self, h, n):
        """Counts request n; True where the account's limit of requests a cycle refuses it."""
        limit, count, following = self.g(h, 40, 2), self.g(h, 42, 2), self.g(h, 44, 2)
        if not limit or n < following:
            return limit > 0
        self.s(h, 44, 2, n + 1)
        if count < limit:
            self.s(h, 42, 2, count + 1)
        return count >= limit

    def network(self, r, h, n, x, known, claimed):
        """4, 9, 6 or 7 where the network answers, else 0 for the issuer, or 11 with it where the entry test fails."""
        R, cls = self.R, class_of(le(r, 32, 8))
        if le(r, 78, 2) != 1 + (h - 1) % self.I:
            return 4
        if cls in (1, 2):
            word = self.g(h, 44 + 4 * cls, 4)
            fits = word & 7 == {2: 1, 5: 2, 6: 3}.get(r[84], -1) and (word & 7 != 2 or word >> 12 == le(r, 72, 4))
            if word >> 3 & 3 != 1 or not fits:
                return 9
        if R >= 6 and le(r, 80, 4) > self.p['STANDIN_TIMER_MS']:
            return 7 if cls == 3 else self.instead(h, n, x, known)
        if R >= 17 and n >= known and 32 <= self.g(h, 38, 1) < 128:
            self.add(h, 38, 1, 128)                         # days 1, 2 and 3 become 5, 6 and 7
        if not claimed:
            return 0
        name = {3: 'SWIPED', 4: 'KEYED', 5: 'ON_FILE', 6: 'ONLINE'}[r[84]]
        most, points = self.p['ENTRY_MAX_' + name], self.p['ENTRY_POINTS']
        if most and x > most:
            return 11
        if points:
            used = self.g(h, 39, 1) + x // 10_000 + 1
            if n < known or used > points:
                return 11
            self.s(h, 39, 1, used)
        return 0

    def instead(self, h, n, x, known):
        """The network answers for an issuer that is late: 6 or 7."""
        word = self.g(h, 38, 1)
        block, count = divmod(word, 32) if self.R >= 17 else (0, word)
        total, (most, times) = self.g(h, 32, 4) + x, self.limits[(block - 1) % 4 if block else 0]
        if n < known or x > self.p['STANDIN_MAX_AMOUNT'] or total > most or count >= times:
            return 7
        self.s(h, 32, 4, total)
        self.s(h, 38, 1, word + 1 + 32 * (self.R >= 17 and block == 0))
        return 6

    def issuer(self, r, h, x, full, against):
        cls, word = class_of(le(r, 32, 8)), self.g(h, 60, 4)
        if cls == 3 and (word >> 3 & 3 != 1 or not 4 <= r[84] <= 6):
            return 9
        if not self.g(h, 0, 1):
            return 3
        if full:
            return 5
        if against:
            return against
        if cls == 3 and (x and x > self.g(h, 56, 4, True) or word & 6 == 6 and word >> 12 != le(r, 72, 4)):
            return 10
        return 1 if x == 0 or x + self.g(h, 28, 4) <= self.g(h, 8, 8, True) else 2

    def late(self, r, h, y):
        i = (le(r, 68, 4) - self.P0) % self.N - self.g(h, 2, 2)
        if not 0 <= i < 16 or self.g(h, 16, 8) >> 4 * i & 15 != 6 or le(r, 78, 2) != 1 + (h - 1) % self.I or not self.g(h, 0, 1):
            return
        limit = self.g(h, 40, 2)
        if limit and self.g(h, 42, 2) == limit or y + self.g(h, 28, 4) > self.g(h, 8, 8, True):
            return
        self.add(h, 16, 8, 6 << 4 * i)
        self.add(h, 28, 4, y)

    # -- the settlement step, account by account
    def tick(self, S):
        levelled = not (self.R == 6 and self.prior and self.prior[0] == 5 and self.g(0, 0, 8) != self.tag)
        self.s(0, 0, 8, self.tag)
        before = self.g(0, 8, 8)
        if before < S and self.start * DAY <= S <= self.stop * DAY:
            self.S, self.first, self.end = S, (before or self.start * DAY) // DAY, S // DAY
            self.now = (S - (self.start - 1) * DAY) // 10**9
            for a in range(self.A):
                self.account(a)
            self.s(0, 8, 8, S)
            self.add(0, 16, 4, 1)
            self.add(0, 20, 4, self.end - self.first)
        else:
            self.add(0, 24, 4, 1)
        if not levelled:
            for h in range(1, 1 + self.A):
                self.s(h, 36, 2, self.g(h, 4, 2))

    def numbered(self, ns):
        """The number of the day of a time: 1 for the one before the first."""
        return ns // DAY - self.start + 2

    def account(self, a):
        R, h, led, days = self.R, 1 + a, self.ledger_slot(a), self.end - self.first
        base = self.g(h, 2, 2)
        self.answers(a, h, led)
        self.unread = set()
        self.fresh, self.came, self.gone_from, self.still = {}, [], [], (0, 0)  # APPROVAL slot: what this step posts to it; the refunds it credits
        was = (self.g(led, 0, 8, True), self.g(led, 48, 8, True)) if self.on else ()
        for q in range(self.approval_slot(a, 0), self.approval_slot(a + 1, 0)) if R < 13 else ():
            if any(self.t[64 * q:64 * q + 64]):
                self.settle(h, led, q)
        if R >= 13:
            self.purchases(a, h, led)
        if R >= 15:
            self.money(a, h, led)
        else:
            word = self.g(led, 32, 6)
            paid = word & LOW43 if R >= 3 else word
            self.add(led, 32, 6, -paid)
            if paid:
                self.paid_in(a, led, paid)
        for k in range(self.F):
            z = self.Q0 + a * self.F + k
            if self.g(z, 0, 1) & 1 and not self.g(z, 48, 1):
                self.credit(a, led, z)
        self.gone = [b for b in (self.withdraw(a, led, self.Q0 + a * self.F + k) for k in range(self.F)) if b] if R >= 14 else []
        if R >= 14 and self.g(self.Y0 + a * self.Y, 0, 1) and not self.g(self.Y0 + a * self.Y, 48, 1):
            self.s(self.Y0 + a * self.Y, 48, 8, 1 | (self.S - 1) // DAY << 32)
        if self.on:
            self.divide(a, h, led, *was)
        # version 18: an account that no step has met yet takes part from the middle one of three days: that on
        # which the window begins, that which its message states and the last of the window; when the step is over it is entered under it
        three = self.numbered(self.g(0, 8, 8)), self.g(h, 46, 2), self.numbered(self.S - 1)
        self.met = (self.g(led, 30, 2) or sorted(three)[1]) if R >= 18 else 0
        self.days(a, h, led)
        if R >= 18 and self.g(h, 0, 1) and not self.g(led, 30, 2):
            self.s(led, 30, 2, sorted(three)[1])
        self.s(h, 8, 8, self.g(h, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True) - self.stuck(a, self.end))
        if days and 6 <= R < 17:
            self.s(h, 32, 4, 0)
            self.s(h, 38, 1, 0)
        if days and R >= 17:
            self.block(a, h, led, days)
        if R >= 12:
            one, two = calendar(self.start), calendar(self.end)
            month = 12 * (two.year - one.year) + two.month - one.month
            for o in (48, 52, 60):
                w = self.g(h, o, 4)
                if w >> 3 & 3 == 1 and w >> 5 & 127 < month:
                    self.s(h, o, 4, w + 8)
        assert base <= self.g(h, 2, 2)

    def paid_in(self, a, led, *sums):
        recent = [z for z, c in self.cases(a).items() if found(c) and c.closed == self.g(led, 24, 2)] if self.R >= 11 else []
        book = recent and self.book(a)
        self.add(led, 48, 8, sum(sums))
        self.add(led, 0, 8, -sum(sums))
        if recent:
            self.correct(a, recent[0], book, self.first - 1)

    # -- an offer, from version 16 on
    def offered(self, a):
        return self.on and self.g(self.O0 + a, 10, 1) == 1

    def own(self, item, marks=0):
        """Whether a purchase, or a refund that names it, belongs to the running offer."""
        return bool(item and self.g(item, 50, 1) & 16 and not marks & 2 and self.offered((item - self.P0) // self.N))

    def order(self, a, day):
        """In which order money above the minimum reaches the standard part S and the offer part O."""
        o = self.O0 + a
        cut = self.g(1 + a, 1, 1)
        here, end = calendar(day), calendar(self.g(o, 16, 2))
        ahead = 12 * (end.year - here.year) + end.month - here.month - (here.day > cut)
        return 'OS' if self.offered(a) and self.g(o, 1, 1) == 2 and ahead < 2 else 'SO'

    def rows(self, a, c, backs, paid, day):
        """What is left of the offer part and of the standard part of statement c, and how much of the money it has taken."""
        if not 0 <= c < self.C:
            return {'S': 0, 'O': 0}, 0
        z = self.statement_slot(a, c)
        O = self.g(self.offer_bill(a, c), 0, 8)
        left = {'O': O, 'S': max(0, self.g(z, 16, 8, True) - O)}
        whole = sum(left.values())
        for b in backs:                                     # a refund reaches the part of its purchase first
            left = lay([(k, left[k]) for k in ('OS' if self.own(b.item, b.mark) else 'SO')], b.net - b.new)[0]
        least = min(self.g(z, 44, 4), sum(left.values()))
        lead = min(least, left['O'])
        row = [('O', lead), ('S', least - lead)]
        left['O'], left['S'] = left['O'] - lead, left['S'] - least + lead
        left = lay(row + [(k, left[k]) for k in self.order(a, day)], paid)[0]
        return left, whole - sum(left.values())

    def divide(self, a, h, led, whole, had):
        """The offer balance after everything that the step did before the closed days, and the taking in of an offer."""
        o, v, paid = self.O0 + a, self.g(led, 24, 2), self.g(led, 48, 8, True)
        self.mine = sum(x for q, x in self.fresh.items() if self.own(q))
        if self.offered(a):
            order = self.order(a, self.first)
            offer = self.g(o, 40, 8)
            self.add(o, 48, 8, self.mine)
            new, gone = dict(self.came), dict(zip(self.gone_from, self.gone))
            standing = {z: self.back_of(z) for z in self.credits(a) if z not in new and z not in gone}
            standing = {z: b for z, b in [*standing.items(), *gone.items()] if z not in new and b.cycle == v and b.until == EVER}
            look = lambda p: self.rows(a, v - 1, standing.values(), p, self.first)
            left, took = look(had)
            free = {'O': offer - left['O'], 'S': whole - offer - left['S']}                # what no statement has; S below 0 is a credit

            def lower(names, x):
                rest, x = lay([(k, max(0, free[k])) for k in names], x + max(0, -free['S']))
                free.update(rest)
                free['S'] -= x

            credit = max(0, -free['S'])
            free['O'], free['S'] = free['O'] + self.mine, max(0, free['S']) + sum(self.fresh.values()) - self.mine
            lower(order, credit)
            now, done = look(paid)
            lower(order, paid - had - (done - took))
            for z, b in new.items():
                standing[z], took = b, done
                now, done = look(paid)
                lower('OS' if self.own(b.item, b.mark) else 'SO', b.new)
                lower(order, b.net - b.new - (done - took))
            stood = now['O'] + free['O']
            for z, b in gone.items():
                standing.pop(z, None)
                took = done
                now, done = look(paid)
                mine, credit, x = self.own(b.item, b.mark), max(0, -free['S']), b.net + done - took
                row, credit = lay([(k, x * (mine == (k == 'O'))) for k in order], credit)
                free['O'], free['S'] = free['O'] + row['O'], max(0, free['S']) + row['S'] - credit
            self.s(o, 40, 8, now['O'] + free['O'])
            assert now['S'] + free['S'] + now['O'] + free['O'] == self.g(led, 0, 8, True)
            self.still = sum(b.net for b in self.gone) - now['O'] - free['O'] + stood, now['O'] + free['O'] - stood
        elif self.g(o, 0, 1) and not self.g(o, 10, 1):
            rate, cut = self.g(h, 6, 2), self.g(h, 1, 1)
            if self.g(h, 0, 1) and self.g(o, 2, 2) < rate:
                t = calendar((self.S - 1) // DAY)
                m = 12 * t.year + t.month - 1 + (t.day > cut)
                k = [datetime.date((m + n) // 12, (m + n) % 12 + 1, cut).toordinal() - datetime.date(1970, 1, 1).toordinal()
                     for n in (0, self.g(o, 8, 1), self.g(o, 8, 1) + self.g(o, 9, 1))]
                self.s(o, 10, 8, 1 | k[0] + 1 << 16 | k[1] << 32 | k[2] << 48)
            else:
                self.s(o, 10, 1, 4 if self.g(h, 0, 1) else 3)
        if self.g(o, 10, 1) in (1, 2) and (self.R >= 11 and self.file_of(a) or any(self.g(m, 48, 1) == 2 for m in self.paid(a))):
            raise Undecided

    def credits(self, a):
        return [z for z in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(z, 48, 1)]

    def two_days(self, a, led, q, early):
        """The day q of an account with a running offer: the offer's share is cut out of what is owed in all."""
        o, v = self.O0 + a, self.g(led, 24, 2)
        here = [b for b in map(self.back_of, self.credits(a)) if b.cycle == v and b.until == EVER] + [b for b in self.gone if b.cycle == v] * early
        mine = sum(b.new for b in here if self.own(b.item, b.mark))
        late = sum(min(x, self.g(k, 32, 4) - sum(b.new for b in here if b.item == k)) for k, x in self.fresh.items() if self.own(k)) * early
        every = max(0, self.g(led, 0, 8, True) - (self.unsettled + self.stands(1, v)) * early)
        its = min(every, max(0, self.g(o, 40, 8) - late - self.still[1] * early))
        bought = self.g(o, 48, 8) - mine - late
        other = self.g(led, 16, 8) - sum(b.new for b in here) - self.unsettled * early - bought
        self.add(led, 40, 8, every - its if self.g(led, 57, 1) else max(0, other))
        if self.g(o, 1, 1) == 2:
            self.add(o, 56, 8, its)
        else:
            self.add(o, 24, 8, its if self.g(o, 11, 1) else max(0, bought))

    def two_dues(self, a, led, c, d, paid):
        """Which part of statement c is not paid in full on its due day d."""
        o, cut = self.O0 + a, self.g(self.statement_slot(a, c), 28, 4)
        every = [b for b in map(self.back_of, self.credits(a)) if b.cycle == c + 1 and not b.mark & 4]
        there = lambda day: [b for b in every if b.until >= d or b.day <= day < b.until]
        left = self.rows(a, c, there(-1), paid, d)[0]
        bare = self.rows(a, c, there(-1), 0, d)[0]
        lent = {'S': 0, 'O': 0}
        for day in range(cut, d + 1) if len(there(-1)) < len(every) else ():
            less = self.rows(a, c, there(day), 0, d)[0]
            for k in lent:
                lent[k] += min(left[k], bare[k] - less[k])
        for k, slot, mark, total in ('S', led, 57, 40), ('O', o, 11, 24):
            if left[k] and (slot == led or self.g(o, 1, 1) == 1):
                if not self.g(slot, mark, 1) & 1:
                    self.add(slot, total, 8, left[k] * (d + 1 - cut) - lent[k])
                self.bits(slot, mark, 2)

    def two_closes(self, a, led, c, d, i):
        """The interest of the offer, its statement, and its end -> the interest of the cycle."""
        o, rate = self.O0 + a, self.g(1 + a, 6, 2)
        offer, bought, saved = (self.g(o, k, 8) for k in (40, 48, 56))
        q = self.g(o, 24, 8) if self.g(o, 11, 1) else 0
        own = q // YEAR * self.g(o, 2, 2) + q % YEAR * self.g(o, 2, 2) // YEAR
        self.add(led, 0, 8, own)
        left = max(0, min(offer + own, self.g(led, 0, 8, True)))                           # a credit takes it off
        ends = d == self.g(o, 16, 2)
        at_once = saved // YEAR * rate + saved % YEAR * rate // YEAR if ends and left else 0
        self.add(led, 0, 8, at_once)
        if d + 1 >= self.g(o, 12, 2):
            z = self.offer_bill(a, c)
            had = self.g(z - 1, 0, 8) if c else 0
            for k, x in enumerate((0 if ends else left, bought, had + bought + own - left, q, saved)):
                self.s(z, 8 * k, 8, x)
            self.s(z, 40, 2, 1 | self.g(o, 11, 1) >> 1 << 8)
        self.s(o, 11, 1, self.g(o, 11, 1) >> 1)
        self.s(o, 24, 8, 0)
        self.s(o, 40, 16, left)
        if ends:
            self.s(o, 10, 2, 2)
            self.s(o, 24, 40, 0)
        return i + own + at_once

    # -- payments with places, from version 15 on
    def paid(self, a):
        return [h for h in range(self.M0 + a * self.M, self.M0 + (a + 1) * self.M - 1) if self.t[64 * h]] if self.R >= 15 else []

    def stuck(self, a, day):
        """The held money of an account on a day."""
        return sum(self.g(h, 32, 4) for h in self.paid(a) if self.g(h, 48, 1) == 1 and day <= self.g(h, 52, 2) + 60)

    def bounced(self, a, c):
        """[(amount, fee charged at the return, cycle of the return)] of the payments of cycle c that came back."""
        return [(self.g(h, 4, 4), 0 if self.g(h, 49, 1) & 4 else self.g(h, 58, 2), self.g(h, 54, 2)) for h in self.paid(a) if self.g(h, 48, 1) == 2 and h not in self.unread and self.g(h, 50, 2) == c]

    def bill_at(self, a, c):
        return 4 * (self.H0 + 24 * a + 23) * 16 + c % 4 * 16

    def bill(self, a, c):
        """What is missing on statement c, the interest charged for its cycle, and whether the next one began charged."""
        o = self.bill_at(a, c)
        return [int.from_bytes(self.t[o:o + 8], 'little', signed=True), le(self.t, o + 8, 7), self.t[o + 15]]

    def set_bill(self, a, c, missing, charged, mark):
        o = self.bill_at(a, c)
        self.t[o:o + 16] = missing.to_bytes(8, 'little', signed=True) + charged.to_bytes(7, 'little') + bytes([mark])

    def less(self, a, c, x):
        """x less is missing on statement c."""
        missing, *rest = self.bill(a, c)
        self.set_bill(a, c, missing - x, *rest)

    def day_at(self, a, d):
        return 64 * (self.H0 + 24 * a) + d % 92 * 16

    def write_day(self, a, d, owed, bought):
        o = self.day_at(a, d)
        self.t[o:o + 16] = owed.to_bytes(8, 'little', signed=True) + bought.to_bytes(8, 'little', signed=True)

    def money(self, a, h, led):
        v, f = self.g(led, 24, 2), self.first
        self.unread = set()
        gone = self.taken(a, led, v, f)                     # money that came back frees what it had paid before new money is weighed
        new = [m for m in self.paid(a) if self.g(m, 0, 1) & 1 and not self.g(m, 48, 1)]
        owed = self.g(led, 0, 8, True) + self.g(led, 8, 8, True)
        for m in new:
            x = self.g(m, 4, 4)
            self.s(m, 32, 4, max(0, x - max(0, owed)))
            self.s(m, 48, 6, 1 | v << 16 | f << 32)
            owed -= x
        if new:
            sums = [self.g(m, 4, 4) for m in new]
            if v and self.g(self.statement_slot(a, v - 1), 32, 4) >= f:
                self.less(a, v - 1, sum(sums))
            self.paid_in(a, led, *sums)
        gone = sorted(gone + self.taken(a, led, v, f))
        if gone:
            (self.relive_disputed if self.file_of(a) else self.relive)(a, led, v, f, gone)
            self.missed_after_all(a, led, v, f, gone)

    def taken(self, a, led, v, f):
        gone = []
        for m in self.paid(a):
            day = self.g(m, 52, 2)
            if self.g(m, 0, 1) == 3 and self.g(m, 48, 1) == 1 and not self.g(m, 49, 1) & 1:
                if f > day + 60:
                    self.bits(m, 49, 1)
                else:
                    gone.append((m, self.g(m, 4, 4), self.g(m, 50, 2), day))
                    self.unread.add(m)
                    self.s(m, 48, 1, 2)
                    self.s(m, 54, 4, v | f << 16)
        self.add(led, 0, 8, sum(x for _, x, _, _ in gone))
        return gone

    def relive(self, a, led, v, f, gone):
        c = min(cycle for _, _, cycle, _ in gone)
        book, rate = self.book(a), self.g(1 + a, 6, 2)
        bills = {k: self.bill(a, k) for k in range(max(0, c - 1), v)}
        began = bills[c - 1][2] if c else 0
        failed = total = lifted = 0
        for k, b in bills.items():                          # a payment had counted for k before its cut, or after it up to the due day
            b[0] += sum(x for _, x, cycle, day in gone if day <= book.st[k].due and cycle < k + 2)
        for d in range(max(book.st[c - 1].closing + 1 if c else self.start, f - 92), f):
            o = self.day_at(a, d)
            owed, bought = (int.from_bytes(self.t[i:i + 8], 'little', signed=True) for i in (o, o + 8))
            if owed != SHUT:
                owed += lifted + sum(x for _, x, _, day in gone if day <= d)
                self.write_day(a, d, owed, bought)
                total += max(0, owed if began or failed else bought)
            if c and d == book.st[c - 1].due and bills[c - 1][0] > 0:
                failed, rest = 1, bills[c - 1][0]
                if not began:
                    total += rest * (d + 1 - book.st[c - 1].cut) - book.lent(c - 1, d, rest)
            if c < v and d == book.st[c].closing:
                due = total * rate // YEAR if began or failed else 0
                more = due - bills[c][1]
                assert more >= 0                            # PAY-072
                lifted += more
                self.sum_of(a, c, total if began or failed else 0)
                bills[c][1:] = due, failed
                for k in range(c, v):
                    bills[k][0] += more
                began, failed, total, c = failed, 0, 0, c + 1
        for k, b in bills.items():
            self.set_bill(a, k, *b)
        self.s(led, 40, 8, total)
        self.s(led, 57, 1, began + 2 * failed)
        self.add(led, 0, 8, lifted)
        self.add(led, 32, 8, lifted)
        for m in [m for m, _, cycle, _ in gone if cycle < v][:1]:
            self.s(m, 40, 8, lifted)
        self.unread = set()

    SUMS = 12, 36, 60                                       # PAY-195: of the cycle of a payment that came back and of the two after it

    def sum_of(self, a, c, q):
        for m in self.paid(a):
            if self.g(m, 48, 1) == 2 and self.g(m, 50, 2) <= c < self.g(m, 54, 2):
                self.s(m, self.SUMS[c - self.g(m, 50, 2)], 4, min(q, 2**32 - 1))

    def relive_disputed(self, a, led, v, f, gone):
        """PAY-198 to -203: cycle by cycle the same, with a book that is opened anew for each, and the fees and the interest that it judges."""
        c0, old, rate = min(cycle for _, _, cycle, _ in gone), self.book(a), self.g(1 + a, 6, 2)
        for c in range(v):
            self.sum_of(a, c, old.st[c].q)
        self.unread = set()
        for d in range(min(day for *_, day in gone), f):
            self.shift(a, d, sum(x for _, x, _, day in gone if day <= d), 0)
        flips = [0]                                         # by cycle: whether this return gives the test another end
        for c in range(c0, v + 1):
            z = self.book(a, c).st[c - 1] if c else None
            begin, end = z.closing + 1 if c else self.start, f - 1 if c == v else old.st[c].closing
            book = self.book(a, c if c and z.due <= end else None)
            fees, costs = [sum(x) - sum(y) for x, y in ((book.K[c][:c], old.K[c][:c]), (book.J[c][:c], old.J[c][:c]))]
            for d in range(begin, end + 1):
                self.shift(a, d, fees + costs, 0)
            had = self.bill(a, c - 1)[0] if c else 0
            if c:
                self.less(a, c - 1, -fees - costs - sum(x for _, x, cycle, day in gone if cycle < c or cycle == c and day <= z.due))
            began, failed = (book.G[c][c - 1] if c else 0), (book.G[c][c] if c and z.due <= end else 0)
            flips.append(int(c > 0 and z.due <= end and (had > 0) != (self.bill(a, c - 1)[0] > 0)))
            for k, e in self.cases(a).items():              # PAY-201: whether interest ran when the claim came
                day = self.start + e.opened
                aside = int(not began and not (failed and day > z.due))
                if any(flips[-2:]) and e.state in IN_EFFECT and begin <= day <= end + (c == v) and aside != e.aside:
                    was = self.out_of_days(a, c, v, f)
                    self.put(k, aside=aside)
                    for (d, x), y in zip(was.items(), self.out_of_days(a, c, v, f).values()):
                        self.shift(a, d, x[0] - y[0], x[1] - y[1])
            total = 0
            for d in range(begin, end + 1):
                owed, bought = self.figures(a, d)
                total += max(0, owed) if began or failed and d > z.due else bought if c == v or failed else 0
            if failed and not began:
                rest = max(0, self.bill(a, c - 1)[0])
                total += rest * (z.due + 1 - z.cut) - book.lent(c - 1, z.due, rest)
            total = max(0, total)
            if c < v:
                self.sum_of(a, c, total)
        self.s(led, 40, 8, total)
        self.s(led, 57, 1, began + 2 * failed)
        self.add(led, 0, 8, fees + costs)
        self.add(led, 32, 8, costs)
        for m in [m for m, _, cycle, _ in gone if cycle < v][:1]:
            self.s(m, 40, 8, costs)
        if fees:                                            # PAY-203: what a case had given back of a fee is charged again
            h = min((cycle, m) for m, _, cycle, _ in gone)[1]                               # the one that was credited in the earliest cycle
            self.s(h, 58, 2, fees)
            self.bits(h, 49, 4)

    def figures(self, a, d):
        o = self.day_at(a, d)
        return [int.from_bytes(self.t[i:i + 8], 'little', signed=True) for i in (o, o + 8)]

    def shift(self, a, d, owed, bought):
        x, y = self.figures(a, d)
        if x != SHUT:
            self.write_day(a, d, x + owed, y + bought)

    def out_of_days(self, a, c, v, f):
        """{day: what is kept out of its two figures} from cycle c on, each with the credits given by the end of its cycle."""
        book, out = self.book(a), {}
        for j in range(c, v + 1):
            won = [e for e in book.won if e.closed <= j]
            for d in range(book.st[j - 1].closing + 1 if j else self.start, book.st[j].closing + 1 if j < v else f):
                out[d] = book.kept_out(j, d, won), book.kept_out(j, d, won, True)
        return out

    def missed_after_all(self, a, led, v, f, gone):
        book = self.book(a)
        for c in v - 1, v:                                  # the payments of the cycle before, then those of this one
            if c < 1:
                continue
            due, here = book.st[c - 1].due, c == v
            came = [m for m, _, cycle, day in gone if cycle == c and day <= due]
            if not came or due >= f or not here and due > book.st[c].closing:
                continue
            all_of = [m for m in self.paid(a) if self.g(m, 48, 1) and self.g(m, 50, 2) == c]
            need = book.asks[v][c - 1] if book.cs else None                                    # PAY-204
            known = self.g(led, 56, 1) if here else self.g(self.statement_slot(a, c), 41, 1) & 1
            stood = sum(self.g(m, 4, 4) for m in all_of if self.g(m, 48, 1) == 1 and self.g(m, 52, 2) <= due)
            least = need[1] if need else self.least_of(a, c - 1, book)
            if known or stood >= least or any(self.g(m, 49, 1) & 2 for m in all_of):
                continue
            least = need[2] if need else least
            self.bits(came[0], 49, 2)
            if here:
                self.s(led, 56, 1, 1)
            elif book.st[v - 1].due < f:
                least = min(least, book.asks[v][v - 1][2] if need else self.least_of(a, v - 1, book))
            if not self.g(led, 58, 2):
                self.charge(a, led, v - 1, least, book.tariff(v - 1, book.K[v]) if need else None)
                self.s(came[0], 58, 2, self.g(led, 58, 2))

    def least_of(self, a, c, book):
        """What has to be paid for statement c of an account without disputes: refunds of older purchases take from it."""
        z = self.statement_slot(a, c)
        return min(self.g(z, 44, 4), max(0, self.g(z, 16, 8, True) - book.returned(c, None, True)))

    def charge(self, a, led, c, most, fee=None):
        """A late fee; c is the last statement."""
        again = any(self.g(self.statement_slot(a, j), 42, 2) for j in range(c, max(-1, c - 6), -1))
        fee = min(most, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'] if fee is None else fee)
        self.s(led, 58, 2, fee)
        self.add(led, 0, 8, fee)

    def answers(self, a, h, led):
        """The end of the window: the log goes to the approvals."""
        R, base, following, log = self.R, self.g(h, 2, 2), self.g(h, 4, 2), self.g(h, 16, 8)
        if R >= 17 and self.g(h, 38, 1) >= 32 and not self.g(led, 28, 2):
            self.s(led, 28, 2, base + 1)
        held = 0
        for n in range(base, min(max(following, base + 16), self.N)):
            code = log >> 4 * (n - base) & 15 if n < base + 16 else 0
            q = self.approval_slot(a, n)
            if self.g(q, 0, 1) & 1 and (code == 1 or code == 12 and R >= 17):
                held += self.g(q, 4, 4)
            if n < following:
                self.s(q, 49, 1, code or 15)
            if R >= 20 and code == 1 and self.g(q, 1, 1) >= 128 and self.g(q, 48, 1):
                self.back(h, self.g(q, 4, 4))               # charged or ended before its answer was known: no hold will form
        if held != self.g(h, 28, 4):
            self.add(0, 28, 4, 1)
        self.s(h, 16, 8, 0)
        self.s(h, 28, 4, 0)
        self.s(h, 2, 2, following)

    def back(self, h, d):
        """The virtual card gets d back, or pays it."""
        if self.g(h, 60, 4) & 7:
            v = self.g(h, 56, 4, True) + d
            self.s(h, 56, 4, -2**31 if v < -2**31 else MAX if v > MAX else v)

    def settle(self, h, led, q):
        """What does the slot say after this step?"""
        R = self.R
        legs, state, answer, flags = self.g(q, 0, 1), self.g(q, 48, 1), self.g(q, 49, 1), self.g(q, 50, 1)
        asked, claimed, undone = self.g(q, 4, 4), self.g(q, 16, 4), self.g(q, 28, 4)
        hold, posted, since = self.g(q, 52, 4), self.g(q, 56, 4), self.g(q, 60, 4)
        last_part = legs & 8 if R >= 7 else legs & 2        # below version 7 the one clearing is the whole purchase
        fresh = claimed - posted
        if state == 0 and legs & 1 and answer:
            yes = answer == 1 or answer == 6 and R >= 6 and legs & 4 or answer == 12 and R >= 17
            if yes:
                state = 1
            elif answer != 6 or R < 6:
                state = 3
            since = self.now if state else since
        left = 0
        over = 0 < claimed > asked - undone                 # more is posted than the approval stands at
        if state == 1:
            left = 0 if last_part else asked - undone - claimed
            if left <= 0:
                state = 2 if claimed else 5
            elif R >= 4 and self.end > self.first and self.now - since >= 86_400 * self.p['HOLD_DAYS']:
                state = 4
            if state != 1:
                left, since, flags = 0, self.now, flags | 2 * over
        else:
            if fresh:
                flags |= 1 if state in (0, 3) else 4
                since, state = self.now, state or 2
            if state in (2, 4, 5) and over and not flags & 1:
                flags |= 2
        self.add(led, 8, 8, left - hold)
        if fresh:
            self.book_in(led, q, fresh)
        for o, n, v in (48, 1, state), (50, 1, flags), (52, 4, left), (56, 4, claimed), (60, 4, since):
            self.s(q, o, n, v)

    def book_in(self, led, q, x):
        """x more is posted to the approval q."""
        self.fresh[q] = x
        for o, n, d in (0, 8, x), (16, 8, x), (26, 2, 1):
            self.add(led, o, n, d)
        if self.R >= 9:
            c = self.g(led, 24, 2)
            self.s(q, 32, 4, x + self.g(q, 32, 4) * (self.g(q, 51, 1) == c))
            self.s(q, 51, 1, c)

    # -- the approvals of a purchase together, from version 13 on
    def purchases(self, a, h, led):
        groups, top, holds = {}, {}, 0
        for n in range(self.N):
            q = Req()
            q.h, q.n, q.new, q.got, q.lost, q.joined = self.approval_slot(a, n), n, False, 0, 0, False
            q.legs, q.asked, q.claimed, q.back = self.g(q.h, 0, 1), self.g(q.h, 4, 4), self.g(q.h, 16, 4), self.g(q.h, 28, 4)
            q.link, q.day0, q.state, q.answer, q.flags = (self.g(q.h, o, w) for o, w in ((44, 2), (46, 2), (48, 1), (49, 1), (50, 1)))
            q.hold, q.posted, q.since = (self.g(q.h, o, 4) for o in (52, 56, 60))
            q.use = q.hold + q.posted
            top[n] = top[q.link - 1] if q.legs & 128 else n
            groups.setdefault(top[n], []).append(q)
        for g in groups.values():
            holds -= sum(q.hold for q in g)
            self.purchase(g, led, self.now, self.end > self.first)
            holds += sum(q.hold for q in g)
            for q in g:
                for o, w, v in ((0, 1, q.legs), (4, 4, q.asked), (46, 2, q.day0), (48, 1, q.state), (50, 1, q.flags), (52, 4, q.hold), (56, 4, q.posted), (60, 4, q.since)):
                    self.s(q.h, o, w, v)
                if self.R >= 20 and self.g(q.h, 1, 1) >= 128:
                    self.back(h, q.use - q.hold - q.posted)
        self.add(led, 8, 8, holds)

    def born(self, q):
        """The end of the day on which the approval was first confirmed."""
        return q.day0 * 86_400 or (q.since + 86_399) // 86_400 * 86_400

    def ends(self, q):
        """(the end that an extension moves, the end that none moves)"""
        last = self.born(q) + self.p['ESTIMATE_LIFE_DAYS'] * 86_400
        return (q.since + self.p['ESTIMATE_DAYS'] * 86_400, last) if q.legs & 64 else (q.since + self.p['HOLD_DAYS'] * 86_400,) * 2

    def purchase(self, g, led, now, closes):
        some_open_before = any(q.state == OPEN for q in g)
        expired_before = any(q.state == EXPIRED for q in g)
        for q in g:
            q.was, q.now = q.state, False
            if q.state == PENDING and q.legs & 1 and q.answer and (q.answer != 6 or q.legs & 4):
                q.state, q.since, q.new = OPEN if q.answer in (1, 6) or q.answer == 12 and self.R >= 17 else DECLINED, now, True
                q.use += q.asked * (q.state == OPEN)        # for the virtual card: nothing has moved by the confirmation
                if q.state == DECLINED and q.legs & 64:
                    q.asked = 0
        # who bears the hold
        able = [q for q in g if q.state == OPEN and q.asked and not (closes and now >= self.ends(q)[1])]
        if able:
            b = able[0]
            for q in g:
                if q is not b and q.state == OPEN and q.legs & 128 and b.asked + q.asked <= MAX:
                    if b.legs & 64:
                        b.day0 = self.born(b) // 86_400
                        b.since = max(b.since, q.since)
                    q.joined = q.asked > 0 or b.legs & 64 > 0
                    b.asked, q.asked, q.state, q.since = b.asked + q.asked, 0, SERVED, now
        for q in g:
            if q.state == OPEN and q.asked == 0:
                q.state, q.since = SERVED, now
        stand = [q for q in g if q.state == OPEN and q.legs & 128]
        f = g[0]
        if stand and f.legs & 65 == 1 and f.state not in (PENDING, OPEN):
            f.legs |= 64
            if f.state in (DECLINED, EXPIRED):
                f.asked = 0 if f.state == DECLINED else min(f.asked, f.posted + f.back)
        live = any(q.state == OPEN for q in g)
        for q in g:                                         # what is claimed is posted, whatever else holds
            if q.claimed > q.posted:
                if not q.posted and self.offered(a := (q.h - self.P0) // self.N):
                    o, sure = self.O0 + a, q.legs & 1 and (q.answer == 1 or q.answer == 6 and q.legs & 4 or q.answer == 12 and self.R >= 17)
                    x, t = (q.asked, self.g(q.h, 8, 4)) if sure else (q.claimed, self.g(q.h, 20, 4))
                    q.flags |= 16 * (x >= self.g(o, 4, 4) and self.g(o, 12, 2) <= self.start - 1 + t // 86_400 <= self.g(o, 14, 2))
                self.book_in(led, q.h, q.claimed - q.posted)
                q.posted, q.now = q.claimed, True
                if q.state != OPEN:
                    q.since = now
                    q.flags |= 1 if q.state in (PENDING, DECLINED) else 0 if live else 4
                    if q.state == PENDING:
                        q.state = CLEARED
        # the two rows
        void = lambda q: q.state == PENDING or q.state == CLEARED and q.flags & 1
        beyond = lambda q: 0 if void(q) else max(0, q.claimed + q.back - q.asked)
        spare = lambda q: max(0, q.asked - q.claimed - q.back)
        full = [q for q in stand if q.new][:1]
        if full and expired_before and not some_open_before:
            q, done = full[0], sum(m.claimed for m in g if m.state != OPEN)
            cut = min(spare(q), done)
            used = {m.n: x for m, _, x in overlaps([(m, m.claimed) for m in g if m.state != OPEN], [(q, cut)])}
            for m in g:                                     # the new amount pays for claims, not for what was taken back before
                if m.state != OPEN:
                    m.asked += min(used.get(m.n, 0) + m.back, beyond(m))
            q.asked, q.lost = q.asked - cut, cut
        for m, o, x in list(overlaps([(q, beyond(q)) for q in g], [(q, spare(q)) for q in g if q.state == OPEN])):
            m.asked, o.asked, o.lost = m.asked + x, o.asked - x, o.lost + x
        shut = any(q.legs & 8 or q.state == CLEARED and q.flags & 1 for q in g)
        for q in g:
            if q.state == OPEN:
                q.hold = 0 if shut or q.legs & 8 else spare(q)
                if not q.hold:
                    q.since = now
                    if spare(q) and not q.legs & 8 or not q.posted and q.lost:
                        q.state = SERVED
                    else:
                        q.state = CLEARED if q.posted else REVERSED
            else:
                q.hold = 0
            if q.state == SERVED and q.legs & 128 and q.new and not q.joined:
                q.flags |= 8
            if q.state not in (PENDING, OPEN, DECLINED) and not q.flags & 1 and q.posted > max(0, q.asked - q.back) \
                    and (q.now or q.state != EXPIRED or not q.legs & 64):
                q.flags |= 2
        left = [q for q in g if q.state == OPEN]
        for q in left if closes else ():
            if now >= min(self.ends(q)):
                if q.legs & 64 or len(left) > 1:
                    q.legs |= 64
                    q.asked = q.claimed + q.back
                q.state, q.hold, q.since = EXPIRED, 0, now

    # -- refunds
    def given_back(self, a):
        """[(cycle, approval, what it takes off, new part)] of the credited refunds of an account."""
        slots = range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F)
        return [(b.cycle, b.item, b.net, b.new) for z in slots for b in self.pieces(z) if b.until == EVER]

    def pieces(self, z):
        """The refunds that a REFUND slot counts as: none, one, or two where a part of one that was withdrawn stays (PAYOUT-144)."""
        if not self.g(z, 48, 1):
            return []
        b, stays = self.back_of(z), self.g(z, 36, 4)
        if not stays:
            return [b]
        young = min(b.new, b.net - stays)                   # what goes, goes from the new money first
        return [b._replace(net=stays, gross=stays, new=b.new - young, until=EVER, gone=EVER)] + ([b._replace(net=b.net - stays, new=young)] if b.net > stays else [])

    def credit(self, a, led, z):
        c, q, x = self.g(led, 24, 2), self.g(z, 4, 4), self.g(z, 8, 4)
        mark = new = 0
        if q:
            posted = self.g(q, 56, 4)
            young = self.g(q, 32, 4) if self.g(q, 51, 1) == c else 0
            old = posted - young                            # the two pots of the purchase
            gross = x + sum(b.gross for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) for b in self.pieces(o) if b.until == EVER and b.item == q)
            before = [(k, amount, part) for k, name, amount, part in self.given_back(a) if name == q]
            for k, amount, part in before:
                old -= amount if k != c else amount - part
                young -= part if k == c else 0
            won = [c for c in self.cases(a).values() if c.item == q and c.credited]
            if won:                                         # the desk has paid a part of it already: what comes twice is taken back
                standing = sum(c.credited for c in won) - sum(self.g(o, 28, 4) for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(o, 48, 1) == 1 and self.g(o, 4, 4) == q)
                twice = max(0, min(standing, gross + standing - posted))
                self.s(z, 28, 4, twice)
                x -= twice
                old -= sum(c.credited for c in won if c.g < self.g(led, 24, 2))
                young -= sum(c.credited for c in won if c.g == self.g(led, 24, 2))
            held = [[c.disputed - c.refunded for c in self.cases(a).values() if c.item == q and c.state == 1 and (c.g == self.g(led, 24, 2)) == k] for k in (False, True)]
            old, young = max(0, old), max(0, young)
            calm = max(0, old - sum(held[0]))               # old money that nobody disputes; then the new, then what is in dispute
            bold = max(0, young - sum(held[1]))
            new = min(young, max(0, min(x - calm, bold)) + max(0, x - old - bold))
            if posted == 0:
                mark = 2
            elif gross > posted:
                mark = 1
        if 1 <= c <= self.C and self.g(self.statement_slot(a, c - 1), 32, 4) < self.first:
            mark |= 4
        elif c and self.R >= 15:
            self.less(a, c - 1, x - new)
        self.add(led, 0, 8, -x)
        self.s(z, 48, 3, 1 | (mark | self.g(z, 49, 1)) << 8 | c << 16)
        self.s(z, 52, 8, (self.S - 1) // DAY | new << 32)
        self.came.append((z, self.back_of(z)))
        for k, c in (self.cases(a) if q and self.R >= 11 else {}).items():                 # DISP-167
            if c.item == q and c.state == 1:
                more = max(0, c.disputed - self.remainder(a, q) - c.refunded)
                self.put(k, refunded=c.refunded + more)
                if self.R >= 14:                            # PAYOUT-142
                    self.s(z, 32, 4, max(more, self.g(z, 32, 4)))

    # -- what version 14 adds: a refund is withdrawn, and a credit balance is paid out
    def withdraw(self, a, led, z):
        """Judges the take-back that waits for a refund -> the refund as it stood, when it is accepted."""
        legs, state, mark, day = self.g(z, 0, 1), self.g(z, 48, 1), self.g(z, 49, 1), (self.S - 1) // DAY
        if not legs & 2 or state == 2:
            return None
        net, raised, about = self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 32, 4), {}
        free = self.remainder(a, self.g(z, 4, 4)) + net if self.g(z, 4, 4) else 0               # PAYOUT-146: what is left without it
        for k, c in self.cases(a).items():                  # what the desk found wrong since, and would have credited without the refund: PAYOUT-143
            if c.item and c.item == self.g(z, 4, 4) and c.reason != 4 and c.state in IN_EFFECT:
                short = c.state > 1 and self.start + c.day >= self.g(z, 52, 4) and min(found(c), c.disputed - max(0, c.refunded - raised)) - c.credited
                about[k] = c, max(0, min(free, short or 0))
        stays = min(net, sum(x for _, x in about.values()))
        net -= stays
        if (state and self.g(z, 24, 4) == self.g(z, 8, 4) and 0 < self.g(z, 1, 1) < 4 and day - self.g(z, 52, 4) < 2 and not mark & 16
                and self.g(led, 0, 8, True) + self.g(led, 8, 8, True) + net + self.stuck(a, self.first) <= self.g(1 + a, 24, 4)):
            was, item = self.back_of(z), self.g(z, 4, 4)
            was = was._replace(net=net, new=min(was.new, net))
            self.s(z, 36, 4, stays)
            self.gone_from.append(z)
            if self.R >= 15 and was.cycle and was.cycle == self.g(led, 24, 2) and not mark & 4 and day < self.g(self.statement_slot(a, was.cycle - 1), 32, 4):
                self.less(a, was.cycle - 1, was.new - net)
            self.add(led, 0, 8, net)
            self.s(z, 48, 1, 2)
            self.s(z, 51, 1, self.g(led, 24, 2))
            self.s(z, 60, 4, day)
            more = 0
            for k, (c, x) in about.items():                 # PAYOUT-140, -147
                if c.state > 1 and (not found(c) or self.start + c.day < was.day):
                    continue
                held = c.disputed - (self.remainder(a, item) if c.state == 1 else free + c.credited)                  # by what else has come back
                more = max(more, held - max(0, c.refunded - raised))
                self.put(k, refunded=min(c.refunded, max(0, c.refunded - raised, held) + x))
            last = max(((self.g(h, 52, 4), h) for h in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(h, 48, 1) == 1 and item and self.g(h, 4, 4) == item), default=None)
            if last and more:                               # PAYOUT-150
                self.s(last[1], 32, 4, min(self.g(last[1], 8, 4), self.g(last[1], 32, 4) + more))
            return was
        self.s(z, 0, 1, legs - 2)
        self.bits(z, 49, 8)

    def back_of(self, z):
        over = self.g(z, 48, 1) == 2
        return Back(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4), self.g(z, 52, 4), self.g(z, 8, 4), self.g(z, 49, 1),
                    self.g(z, 60, 4) if over else EVER, self.g(z, 51, 1) if over else EVER)

    def hand_out(self, a, led, y, d, x, kept_back):
        z = self.Y0 + a * self.Y + y
        if self.g(z, 48, 1):
            return False
        self.s(z, 48, 16, 1 | kept_back << 8 | self.g(led, 24, 2) << 16 | d << 32 | x << 64)
        self.add(led, 0, 8, x)
        for k in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F):
            if self.g(k, 48, 1) == 1:
                self.bits(k, 49, 16)
        return True

    def asked_for(self, a, led, d):
        """The request that ends with day d: the balance rises to 0, or to what the limit and the holds leave."""
        z, h = self.Y0 + a * self.Y, 1 + a
        if self.R < 14 or not self.g(z, 48, 1) or self.g(z, 52, 4) + self.p['PAYOUT_DAYS'] > d:
            return
        self.run_to(a, d)
        now, top = self.g(led, 0, 8, True), min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True) - self.stuck(a, d + 1) - self.unheard(h))
        if self.g(h, 0, 1) != 1 or top <= now or self.hand_out(a, led, 1 + (d - self.start) // (self.p['PAYOUT_DAYS'] + 1), d, top - now, top < 0):
            self.s(z, 0, 60, self.g(z, 56, 4) + 1 << 448)

    def unheard(self, h):                                   # PAYOUT-145
        return self.g(h, 32, 4) if self.R >= 17 else 0

    def of_age(self, a, led, c, d):
        k, now = self.p['PAYOUT_CYCLES'] if self.R >= 14 else 0, self.g(led, 0, 8, True)
        if k and now < 0 and c + 1 >= k and max(self.g(self.statement_slot(a, j), 16, 8, True) for j in range(c + 1 - k, c)) < 0 and self.g(led, 8, 8, True) + self.stuck(a, d + 1) + self.unheard(1 + a) <= self.g(1 + a, 24, 4):
            self.hand_out(a, led, self.late_places + c // k, d, -now, 0)

    # -- the dispute desk
    def cases(self, a):
        """The DISPUTE slots of an account that hold something: {slot: Case}."""
        places = range(self.D0 + a * self.D, self.D0 + (a + 1) * self.D)
        return {z: Case(*SLOT.unpack_from(self.t, 64 * z)) for z in places if self.t[64 * z]}

    def put(self, z, **new):
        c = Case(*SLOT.unpack_from(self.t, 64 * z))._replace(**new)
        SLOT.pack_into(self.t, 64 * z, *c)
        return c

    def file_of(self, a):
        return [c for c in self.cases(a).values() if c.state in IN_EFFECT]

    def book(self, a, tested=None):
        """tested: the cycle whose whole-balance test is being judged again."""
        led, v = self.ledger_slot(a), self.g(self.ledger_slot(a), 24, 2)
        st, rate = [], self.g(1 + a, 6, 2)
        slots = [h for h in self.paid(a) if self.g(h, 48, 1)]
        back_again = [h for h in slots if self.g(h, 48, 1) == 2 and h not in self.unread]
        for c in range(v):
            z, n = self.statement_slot(a, c), self.statement_slot(a, c + 1)
            fee, paid = (self.g(n, 42, 2), self.g(n, 48, 8, True)) if c + 1 < v else (self.g(led, 58, 2), self.g(led, 48, 8, True))
            if self.R >= 15:                                # PAY-188, -189: a payment that came back was none, and its fee is that of its statement
                back = self.bounced(a, c + 1)
                late = [x for h in self.paid(a) if self.g(h, 48, 1) == 2 and h not in self.unread and not self.g(h, 49, 1) & 4 and self.g(h, 54, 2) == c + 1 for x in [self.g(h, 58, 2)] if x]
                fee, paid = sum(x for _, x, _ in back) + (0 if late else fee), paid - sum(x for x, _, _ in back)
            q = next((self.g(h, self.SUMS[c - k], 4) for h in back_again for k in [self.g(h, 50, 2)] if k <= c < self.g(h, 54, 2)), self.g(z, 56, 8))
            st.append(Line(self.g(z, 16, 8, True), self.g(z, 24, 4), self.g(z, 28, 4), self.g(z, 32, 4), q, self.g(z, 41, 1) >> 1 & 1, fee, paid, q * rate // YEAR))
        backs = [b for z in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) for b in self.pieces(z)]
        base = in_time = None
        if any(self.g(h, 50, 2) < v for h in back_again) or tested:
            stands = [(self.g(h, 50, 2), self.g(h, 52, 2), self.g(h, 4, 4)) for h in slots if h not in back_again]
            moved = [(self.g(y, 50, 1), self.g(y, 56, 8)) for y in range(self.Y0 + a * self.Y + 1, self.Y0 + (a + 1) * self.Y) if self.g(y, 48, 1)] if self.R >= 14 else []
            base = [sum(self.g(self.statement_slot(a, h), 8, 8, True) for h in range(c + 1)) - sum(x for k, _, x in stands if k <= c) - sum(b.net for b in backs if b.cycle <= c < b.gone)
                    - sum(k.credited for k in self.file_of(a) if k.closed <= c) + sum(x for k, x in moved if k <= c) for c in range(v)]
            hit = {c for h in back_again for c in range(self.g(h, 50, 2), self.g(h, 54, 2))} | {tested}
            in_time = {c: sum(x for k, day, x in stands if k == c and day <= st[c - 1].due) for c in hit if c and c <= v}
        y = Year(self, a, self.start, rate, st, [z.flag for z in st] + [self.g(led, 57, 1) >> 1], self.file_of(a), backs, False, base, in_time)
        for t in range(v + 1):
            y.level(t)
        return y

    def moment(self, second):
        """The day of a stored second, inside the window of this step."""
        return sorted((self.first, self.start - 1 + second // 86_400, (self.S - 1) // DAY))[1]

    def desk(self, a):
        """The claims of a step, then its verdicts."""
        for z, c in self.cases(a).items():
            if c.legs & 1 and not c.state:
                new = self.put(z, **self.looked_at(a, z, c))
                if new.state == 1:
                    file = {e.nth: e.state for k, e in self.cases(a).items() if k != z and e.state in IN_EFFECT and money(e) == money(new)}
                    self.put(z, nth=max(file, default=0) + 1, along=next((n for n, state in file.items() if state == 1), 0))
        for z in self.cases(a):
            c = self.cases(a)[z]
            if c.state == 1 and c.legs & 2 and self.moment(c.found_s) <= self.start + c.until:
                x = min(c.found, c.disputed) if c.verdict == 1 else 0
                self.finish(a, z, {1: 2 + (x < c.disputed), 2: 4, 3: 6}[c.verdict], x, (self.S - 1) // DAY, self.first - 1)

    def looked_at(self, a, z, c):
        led, now, day, today = self.ledger_slot(a), self.moment(c.claim_s), self.start + c.posted, (self.S - 1) // DAY
        v = self.g(led, 24, 2)
        if not self.g(1 + a, 0, 1):
            return dict(state=7)
        low = self.g(self.statement_slot(a, c.g - 1), 28, 4) if 0 < c.g <= v else self.start
        high = self.g(self.statement_slot(a, c.g), 28, 4) if c.g < v else today
        there = c.reason == 4 or self.g(c.item, 24, 4) >> c.part & 1 and self.g(c.item, 56, 4)
        if c.g > v or not low <= day <= min(high, today) or not there:
            return dict(state=8)
        others = [e for k, e in self.cases(a).items() if k != z and e.state in IN_EFFECT]
        if any(e.state != 6 and e.reason == c.reason and money(e) == money(c) for e in others):
            return dict(state=9)
        if c.reason != 1 and c.g < v and now - high > 60:
            return dict(state=10)
        rest = c.claim if c.reason == 4 else self.remainder(a, c.item) - sum(e.disputed - e.refunded for e in others if e.item == c.item and e.state == 1)
        if rest < 1:
            return dict(state=11)
        d, cd = calendar(now), self.g(1 + a, 1, 1)
        months = d.year * 12 + d.month - 1 + (d.day > cd) + 2
        end = datetime.date(months // 12, months % 12 + 1, cd).toordinal() - datetime.date(1970, 1, 1).toordinal()
        return dict(state=1, disputed=min(c.claim, rest), opened=now - self.start, until=min(now + 90, end) - self.start, aside=int(self.g(led, 57, 1) == 0))

    def remainder(self, a, item):                           # DISP-142
        return max(0, self.g(item, 56, 4) - sum(x for _, q, x, _ in self.given_back(a) if q == item) - sum(c.credited for c in self.file_of(a) if c.item == item and c.reason != 4))

    def finish(self, a, z, state, wrong, day, counted_to):
        led, c = self.ledger_slot(a), self.cases(a)[z]
        x = wrong if c.reason == 4 else min(wrong, self.remainder(a, c.item), c.disputed - c.refunded)
        before = self.book(a) if wrong else None
        v = self.g(led, 24, 2)
        late = wrong and self.R >= 15 and v and self.g(self.statement_slot(a, v - 1), 32, 4) <= counted_to
        was = self.short(a, v - 1) if late else 0
        self.put(z, state=state, closed=self.g(led, 24, 2), credited=x, day=day - self.start if wrong else self.moment(c.found_s) - self.start if state == 6 else 0)
        if wrong:
            self.add(led, 0, 8, -x)
            self.correct(a, z, before, counted_to, True)
            if late:                                        # PAY-206
                self.less(a, v - 1, was - self.short(a, v - 1))

    def short(self, a, c):
        """What is missing on statement c of a disputed account at its due day, also below 0: PAY-205."""
        book, file, v = self.book(a), self.file_of(a), c + 1
        there = [k for k in file if k.g <= c or k.reason == 4]
        paid = self.g(self.ledger_slot(a), 48, 8, True) - sum(x for x, _, _ in self.bounced(a, v))
        return book.asks[v][c][3] - paid - sum(k.credited for k in file if k.reason == 4 and k.g == v) - self.idle(book, book.st[c].due, there, lambda item: book.charged(c, item), i=c)

    def correct(self, a, z, b0, counted_to, ended=False):
        """Gives back what the book of today no longer charges and that of before (b0) did, and sets the running cycle right."""
        led, b1, c = self.ledger_slot(a), self.book(a), self.cases(a)[z]
        v, mine = len(b1.st), next(e for e in b1.cs if e == c)
        fees, costs = ([p - q for p, q in zip(x[v], y[v])] for x, y in ((b0.K, b1.K), (b0.J, b1.J)))
        self.put(z, fee=c.fee + sum(fees), interest=c.interest + sum(costs))
        self.add(led, 0, 8, -sum(fees) - sum(costs))
        if self.R >= 15:                                    # PAY-199, -200
            earlier, due = [e for e in b1.won if not ended or e is not mine], b1.st[v - 1].due if v else 0
            for q in range(b1.st[v - 1].closing + 1 if v else self.start, counted_to + 1):
                x, y = (b1.kept_out(v, q, earlier, own) - b1.kept_out(v, q, b1.won, own) for own in (False, True))
                self.shift(a, q, x - sum(costs) - sum(fees[:-1]) - (fees[-1] if v and q > due else 0), y)
        old, new, total = b0.marks(v), b1.marks(v), self.g(led, 40, 8)
        if new != (0, 0):
            total -= b1.lifted(v, old[0], counted_to, ([], [e for e in b1.won if not ended or e is not mine]), ([], b1.won), fees, costs)
            total -= b1.early(v, v) if old[0] and not new[0] else 0
        elif old != new:
            total = 0
        elif ended and c.g == v and c.reason != 4:
            own = b1.of_cycle(v)
            total -= own.lifted(v, 0, counted_to, ([], [e for e in own.won if e is not mine]), ([], own.won), [0] * v, [])
        self.s(led, 40, 8, max(0, total))
        self.s(led, 57, 1, new[0] + 2 * new[1])

    def idle(self, book, d, cs, most, beside=True, i=None):
        """What of the balance of day d is not charged because of the cases cs, beside what they have been credited."""
        v, due_of = len(book.st), lambda i: book.st[i].due
        out = reached([c for c in cs if out_of_balance(c, self.start, v, due_of, d)], [c for c in cs if c.state in (2, 3, 5)], most, lambda c: book.rest_of(c, i, d if i is None else -1))
        for c in cs if beside else ():
            if c.credited:
                out[c.item if c.reason != 4 else 0] -= c.credited
        return sum(max(0, x) for x in out.values())

    # -- the closed days of one account: from event to event
    def days(self, a, h, led):
        self.since = {a: self.first}
        given, c = self.given_back(a), self.g(led, 24, 2)
        took = defaultdict(int)                             # what the refunds of the cycle took from each purchase of the cycle
        for k, q, _, new in given + [(b.cycle, b.item, b.net, b.new) for b in self.gone]:
            took[q] += new if k == c else 0
        self.unsettled = 0                                  # money of this step that is owed only from its end on
        for q, x in self.fresh.items():
            self.unsettled += min(x, self.g(q, 32, 4) - took[q]) if self.R >= 9 else x
        if self.R >= 11:
            self.desk(a)
        for d in range(self.first, self.end):
            c = self.g(led, 24, 2)
            if self.R >= 2 and 1 <= c <= self.C and self.g(self.statement_slot(a, c - 1), 32, 4) == d:
                self.due(a, led, c - 1, d)
            for z, k in self.cases(a).items():
                if k.state == 1 and self.start + k.until == d:                          # nobody decided
                    self.run_to(a, d)
                    self.finish(a, z, 5, k.disputed, d, d)
            self.asked_for(a, led, d)
            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8 and d - self.start > self.met - 2:
                self.cycle_close(a, d, self.end)
        self.run_to(a, self.end - 1)

    def run_to(self, a, d):
        """Adds to the interest sum the days since the account's last event, up to and including d."""
        n, h, led = d + 1 - self.since[a], 1 + a, self.ledger_slot(a)
        self.since[a] = d + 1
        if self.R >= 15:
            return self.keep(a, led, self.g(h, 0, 1), range(d + 1 - n, d + 1))
        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
        file = self.file_of(a)
        if file:                                            # day by day: what is set aside changes between events too
            book, v, charged = self.book(a), self.g(led, 24, 2), self.g(led, 57, 1)
            for q in range(d + 1 - n, d + 1):
                if charged:
                    owed = self.g(led, 0, 8, True) - self.idle(book, q, file, lambda item: book.most(v, True, q, item))
                else:
                    own = book.of_cycle(v)
                    owed = self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == v) \
                        - self.idle(book, q, own.cs, lambda item: own.most(v, False, q, item), False)
                early = self.S != (q + 1) * DAY             # before the last day what the step withdrew still stands
                self.add(led, 40, 8, max(0, owed - (self.unsettled + self.stands(charged, v)) * early))
            return
        if self.g(led, 57, 1):
            owed = self.g(led, 0, 8, True)
        else:
            owed = self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == self.g(led, 24, 2))
        whole = self.S == (d + 1) * DAY                     # the day that ends with the step owes the money of the step too
        self.add(led, 40, 8, max(0, owed - self.unsettled - self.stands(self.g(led, 57, 1), self.g(led, 24, 2))) * (n - whole) + max(0, owed) * whole)

    def keep(self, a, led, is_open, days):
        """Version 15: both figures of each closed day go into HISTORY, and the one that counts joins the sum."""
        file, v = self.file_of(a), self.g(led, 24, 2)
        book = self.book(a) if file else None
        for q in days:
            if not is_open or q - self.start < self.met - 2:
                self.write_day(a, q, SHUT, 0)
                continue
            early = self.S != (q + 1) * DAY
            owed, bought = self.g(led, 0, 8, True), self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == v)
            if file:
                own = book.of_cycle(v)
                owed -= self.idle(book, q, file, lambda item: book.most(v, True, q, item))
                bought -= self.idle(book, q, own.cs, lambda item: own.most(v, False, q, item), False)
            owed, bought = owed - (self.unsettled + self.stands(1, v)) * early, max(0, bought - (self.unsettled + self.stands(0, v)) * early)
            self.write_day(a, q, owed, bought)
            if self.offered(a):
                self.two_days(a, led, q, early)
            else:
                self.add(led, 40, 8, max(0, owed) if self.g(led, 57, 1) else bought)

    def stands(self, charged, v):                           # PAYOUT-135
        return sum(b.net if charged else b.new * (b.cycle == v) for b in self.gone)

    def due(self, a, led, c, d):
        """The two tests of a due day: the least that is asked, and the whole balance."""
        self.run_to(a, d)
        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True) - sum(x for x, _, _ in self.bounced(a, c + 1))
        if self.file_of(a):
            return self.disputed_due(a, led, c, d, paid)
        least, balance = self.g(z, 44, 4), self.g(z, 16, 8, True)
        book = self.book(a) if self.R >= 9 else None
        if self.R >= 15:
            missing = self.bill(a, c)[0]
            assert missing == balance - book.returned(c) - paid or any(self.g(h, 48, 1) == 2 for h in self.paid(a))             # PAY-187
        if book:                                            # refunds of older purchases take from the statement
            least = min(least, max(0, balance - book.returned(c, None, True)))
            balance = max(0, balance - book.returned(c))
        if least > paid:
            self.s(led, 56, 1, 1)
            if self.R >= 3 and not (self.R >= 15 and self.g(led, 58, 2)):                   # one fee in a cycle
                self.charge(a, led, c, least)
        if self.R >= 15:
            balance = missing + paid
        if self.offered(a):
            return self.two_dues(a, led, c, d, paid)
        if self.R >= 8 and balance > paid:
            if not self.g(led, 57, 1) & 1:
                self.add(led, 40, 8, (balance - paid) * (d + 1 - self.g(z, 28, 4)) - (book.lent(c, d, balance - paid) if book else 0))
            self.bits(led, 57, 2)

    def disputed_due(self, a, led, c, d, paid):
        book, file, v = self.book(a), self.file_of(a), c + 1
        if self.R >= 15:
            self.less(a, c, self.bill(a, c)[0] - self.short(a, c))                          # PAY-205
        asked, need, cap, owed = book.asks[v][c]
        if paid < asked:
            if not self.g(led, 57, 1) & 1:
                there = [k for k in file if k.g <= c or k.reason == 4]
                unpaid = owed - paid - sum(k.credited for k in file if k.reason == 4 and k.g == v) - self.idle(book, d, there, lambda item: book.charged(c, item), i=c)
                self.add(led, 40, 8, max(0, unpaid) * (d + 1 - book.st[c].cut) - book.lent(c, d, max(0, unpaid)))
            self.bits(led, 57, 2)
        if paid < need:
            fee = min(cap, book.tariff(c, book.K[v]))
            self.s(led, 56, 1, 1)
            if not (self.R >= 15 and self.g(led, 58, 2)):
                self.s(led, 58, 2, fee)
                self.add(led, 0, 8, fee)

    def cycle_close(self, a, d, cut):
        self.run_to(a, d)
        h, led = 1 + a, self.ledger_slot(a)
        c, day = self.g(led, 24, 2), self.g(h, 1, 1)
        z, marks, i = self.statement_slot(a, c), self.g(led, 57, 1), 0
        if marks:
            q = self.g(led, 40, 8)
            whole, rest = divmod(q, YEAR)                   # no product above 64 bits
            i = whole * self.g(h, 6, 2) + rest * self.g(h, 6, 2) // YEAR
            self.s(z, 56, 8, q)
        self.add(led, 0, 8, i)
        if self.offered(a):
            i = self.two_closes(a, led, c, d, i)
        self.of_age(a, led, c, d)
        balance = self.g(led, 0, 8, True)
        due = calendar(cut + 21)                            # the first day of the month from there on that the account pays on
        want = day - 5 if day > 5 else day + 23
        due_day = cut + 21 + want - due.day
        if want < due.day:
            due_day += (due.replace(day=28) + datetime.timedelta(4)).replace(day=1).toordinal() - due.replace(day=1).toordinal()
        fee, count, file = self.g(led, 58, 2), self.g(led, 26, 2), self.file_of(a)
        kept = self.book(a).K[c] if file and c else []
        fields = [(0, 8, self.g(self.statement_slot(a, c - 1), 16, 8) if c else 0), (8, 8, self.g(led, 16, 8)), (16, 8, balance), (24, 4, d),
                  (28, 4, cut), (32, 4, due_day), (36, 2, count), (38, 2, c), (40, 1, 1), (41, 1, self.g(led, 56, 1) | marks & 2),
                  (42, 2, fee), (48, 8, self.g(led, 48, 8))]
        for o, n, v in fields:
            self.s(z, o, n, v)
        if self.R >= 2 and balance > 0:
            self.s(z, 44, 4, min(MAX, balance, max(2_500, balance // 100 + (kept[-1] if kept else fee) + i + (self.g(led, 32, 8) if self.R >= 15 else 0))))
        if any(k.state == 1 for k in file):
            self.bits(z, 41, 4)
        if self.R >= 15:
            self.set_bill(a, c, balance, i, marks // 2)
            self.s(led, 32, 8, 0)
        for o, n in (16, 8), (26, 2), (40, 8), (48, 8), (56, 1), (58, 2):
            self.s(led, o, n, 0)
        self.s(led, 57, 1, marks // 2)
        self.s(led, 24, 2, c + 1)
        for first, o, n in (5, 42, 2), (20, 39, 1):         # a version touches no counter that it does not know
            if self.R >= first:
                self.s(h, o, n, 0)

    def block(self, a, h, led, days):
        """The days of a block of the network's approvals, and the count when it ends."""
        day, count = divmod(self.g(h, 38, 1), 32)
        if day == 0:
            return
        if day + days <= 4:
            return self.add(h, 38, 1, 32 * days)
        total = self.g(h, 32, 4)
        for n in range(self.g(led, 28, 2) - 1, self.g(h, 2, 2)):
            q = self.approval_slot(a, n)
            answer = self.g(q, 49, 1)
            if answer == 12 or answer == 6 and self.g(q, 0, 1) & 4:
                count, total = count - 1, total - self.g(q, 4, 4)
            elif answer == 6:
                self.bits(q, 50, 32)
        if count or total:
            self.add(0, 32, 4, 1)
        self.s(h, 32, 4, 0)
        self.s(h, 38, 1, 0)
        self.s(led, 28, 2, 0)

    # -- a restart
    def load(self, table, epoch, disk=b'', committed=0, index=0):
        self.t[:], self.epoch = table, epoch
        if self.prior and epoch >= self.change:
            self.R, self.tag = self.last_R, self.last_tag
        if self.R >= 21:
            self.read, self.committed = index, committed
            if disk is None or not 0 <= committed <= min(len(disk), 128 * self.A) or committed & 31:
                raise Damaged('length')
            self.file = bytes(disk[:committed])
            for k in range(committed // 32):
                line = self.file[32 * k:32 * k + 32]
                if le(line, 24, 8) != self.checksum(k, line[:24]):
                    raise Damaged(k)
                if line[13]:
                    self.owner[le(line, 0, 8)] = le(line, 8, 4)
        return self

    # -- a statement shown as text
    def texts(self, a):
        """For each cut statement: rate, sum of the daily balances, interest, interest of the year to date, date or words."""
        rate, years, out = self.g(1 + a, 6, 2), defaultdict(int), []
        o, held = self.O0 + a, 0
        if self.on:
            kind, low, end = self.g(o, 1, 1), self.g(o, 2, 2), self.g(o, 16, 2)
        for c in range(min(self.C, self.g(self.ledger_slot(a), 24, 2))):
            z = self.statement_slot(a, c)
            q, year = self.g(z, 56, 8), calendar(self.g(z, 24, 4)).year
            i = q * rate // YEAR
            years[year] += i
            said = None
            if rate and self.g(z, 16, 8, True) > 0:
                said = 'none' if self.g(z, 41, 1) & 2 else calendar(self.g(z, 32, 4)).isoformat()
            line = f'{rate / 100:.2f}%', q, i, years[year], said
            out.append(line)
            y = self.offer_bill(a, c) if self.on else 0
            if not y or not self.g(y, 40, 1):
                held = 0
                continue
            part, bought, paid, sum_, saved = (self.g(y, 8 * k, 8, True) for k in range(5))
            whole, due, closes, cut = self.g(z, 16, 8, True), calendar(self.g(z, 32, 4)).isoformat(), calendar(self.g(z, 24, 4)), calendar(end)
            cost, once, ahead = sum_ * low // YEAR, 0, 12 * (cut.year - closes.year) + cut.month - closes.month
            if kind == 2 and not ahead and held + bought > paid:
                once = saved * rate // YEAR
            years[year] += cost + once
            held, need = part, None
            if rate and whole <= part:
                said = None
            if said not in (None, 'none'):
                need = whole if kind == 2 and 0 < ahead <= 2 else whole - part + min(part, self.g(z, 44, 4))
            tail = (None if kind == 2 else f'{low / 100:.2f}%', part, bought, paid) + (
                (saved * rate // YEAR if ahead else 0, once, 0 < ahead <= 2 and part > 0) if kind == 2
                else (sum_, cost, due if part and low and not self.g(y, 41, 1) else None))
            out[-1] = (line[0], q, i, years[year], said, need, 'deferred' if kind == 2 else 'promotional') + tail + (cut.isoformat(),)
        return out
