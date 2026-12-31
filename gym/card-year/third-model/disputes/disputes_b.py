"""Model B of rules version 11: version 8's model B (../interest/interest_b.py) and another way to say disputes.

The kept book is replayed forward, level by level: the level t is a list of kept fees, kept interest and marks, made in one pass
over the statements. What an earlier credit has already taken off a statement is not worked out again but read from the DISPUTE
slots, as the sum of their three amounts. How long an amount stood in a sum is counted day by day, by asking for each day whether
it was in the balance and whether it was set aside. Money that is disputed more than once is counted by laying the disputes on the
cents of the purchase, one after another, and looking how far they reach. Claims are taken in at the first closed day of a step, or after the step when
it closes none."""
import datetime
import os
import struct
import sys
from collections import namedtuple
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_b as eight
from interest_b import DAY_NS, NS, Refused, YEAR, crc_of, dom, envelope  # noqa: F401

MAX = 99_999_999
SLOT = struct.Struct('<BBBBIIIIIHBBIQqBBHHHII')            # a DISPUTE slot; the 8 bytes from 32 on belong to nobody here
Case = namedtuple('Case', 'legs reason verdict part item claim claim_s found found_s posted g aside disputed net interest state closed '
                          'day opened until fee credited')
Line = namedtuple('Line', 'nb closing cut due q flag fee paid cost')
IN_EFFECT = range(1, 7)


def money(c):
    """Which money a dispute is about: a part of an approval, or a payment by its day and amount."""
    return (c.item, c.part) if c.reason != 4 else (0, c.posted, c.claim)


def over_before(c, e):
    """Case c had ended when case e, on the same money, was opened."""
    if not (c.aside & 2 and e.aside & 4):
        return False
    last = c.until if c.state == 5 else sorted((c.opened, c.found_s // 86_400 - 1, c.until))[1]
    return (last, c.state == 5) < (e.opened, True)


def reach(whole, won=()):
    """How many cents some cases have at one time or another out of what is asked for: `whole` with all they dispute, `won` with what
    they were credited. In the order of their opening each case lies down on the lowest cents that are free; a credit stays, the rest
    gets up when the case ends."""
    lots, n = {}, 0
    for c in {id(c): c for c in (*whole, *won)}.values():
        lots.setdefault(money(c), []).append(c)
    for cs in lots.values():
        down = []                                           # (first cent, cent after the last, case, stays for good)
        for e in sorted(cs, key=lambda c: (c.opened, c.claim_s)):
            busy = sorted((lo, hi) for lo, hi, c, stays in down if stays or not over_before(c, e))
            for x, stays in ((e.credited, True), (e.disputed - e.credited if any(e is c for c in whole) else 0, False)):
                at = 0
                for lo, hi in busy + [(MAX * 99, 0)]:
                    if x and lo > at:
                        down.append((at, at + min(x, lo - at), e, stays))
                        x -= min(x, lo - at)
                    at = max(at, hi)
                busy = sorted(busy + [(lo, hi) for lo, hi, c, _ in down if c is e])
        n += max(hi for _, hi, *_ in down) if down else 0
    return n


def out_of_balance(c, s0, v, due_of, d):
    """Whether day d found the money of c set aside. due_of(i): the due day of statement i."""
    if not c.aside & 1 or d < s0 + c.opened:
        return False
    if c.state == 6:
        return d < s0 + sorted((c.opened, c.found_s // 86_400 - 1, c.until))[1]
    return c.state == 1 or c.closed == v or d <= due_of(c.closed)


def least(b, rest):
    return 0 if b <= 0 else min(b, MAX, max(2_500, b // 100 + rest))


@dataclass
class Params(eight.Params):
    rules_version: int = 11
    disputes: int = 8


class Card(eight.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=8 if v == 11 else 0 if v in (6, 9, 10) else v))
        self.p, self.R, self.dp0, self.todo = p, v, self.slots, {}
        if v >= 11:
            if not 0 <= p.disputes < 65_536 or self.slots + p.a * p.disputes >= 2**32:
                raise Refused('D')
            self.t += bytes(64 * p.a * p.disputes)
            self.all = self.slots + p.a * p.disputes

    # ---- DISPUTE slots ----
    def cases(self, a):
        n = self.p.disputes if self.R >= 11 else 0
        return {h: Case(*SLOT.unpack_from(self.t, 64 * h)) for h in range(self.dp0 + a * n, self.dp0 + a * n + n) if self.t[64 * h]}

    def put(self, h, **new):
        c = Case(*SLOT.unpack_from(self.t, 64 * h))._replace(**new)
        SLOT.pack_into(self.t, 64 * h, *c)
        return c

    # ---- intake ----
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 11 or self.ended or rec[22] != 1 or rec[23] != 0xA0:
            return super().push(rec)
        h, kind = struct.unpack_from('<IH', rec, 16)
        intact = not rec[44] & 1 or crc_of(rec) == int.from_bytes(rec[40:44], 'little')
        if not intact or rec[44] > 1 or any(rec[45:64]):
            return super().push(rec)
        if h >= self.all:
            return self.dead(rec, 8, 0xFF)
        if h < self.dp0 and kind not in (9, 10):
            return super().push(rec)
        if h < self.dp0 or not self.fits(rec, h, kind):
            return self.dead(rec, 11, 0)
        c = Case(*SLOT.unpack_from(self.t, 64 * h))
        x, when = int.from_bytes(rec[24:32], 'little'), (int.from_bytes(rec[8:16], 'little') - self.open_ns) // NS
        if kind == 9:
            item, reason, part, g, _, day = struct.unpack_from('<IBBBBI', rec, 68)
            said = dict(reason=reason, part=part, item=item, claim=x, posted=day - self.p.start_day, g=g)
            if not c.legs & 1:
                self.put(h, legs=c.legs | 1, claim_s=when, **said)
            elif c._replace(**said) != c:
                self.put(h, legs=c.legs | 4)
        elif not c.legs & 2:
            self.put(h, legs=c.legs | 2, verdict=rec[72], found=x, found_s=when)
        elif (c.verdict, c.found) != (rec[72], x):
            self.put(h, legs=c.legs | 8)

    def fits(self, rec, h, kind):
        if kind not in (9, 10) or not rec[44] & 1 or not self.open_ns <= int.from_bytes(rec[8:16], 'little') < self.end_ns:
            return False
        x, second, account = *struct.unpack_from('<qQ', rec, 24), int.from_bytes(rec[64:68], 'little')
        if not 0 < x <= MAX or second or account != 1 + (h - self.dp0) // self.p.disputes:
            return False
        if kind == 10:
            return rec[68:72] == bytes(4) and rec[72] in (1, 2, 3) and rec[73:] == bytes(55)
        item, reason, part, g, hole, day = struct.unpack_from('<IBBBBI', rec, 68)
        if hole or any(rec[80:]) or g > self.C or not 0 <= day - self.p.start_day < self.p.days:
            return False
        if reason == 4:
            return item == part == 0
        return reason in (1, 3) and part < 32 and self.ap0 <= item < self.dp0 and (item - self.ap0) // self.p.n == account - 1

    # ---- the statements of an account, judged again ----
    def book(self, a, paid=None):
        """The levels 0 to v of the account, v its running cycle. `paid`: the payments of v, when not those of the table."""
        led, rate = self.ledger(a), self.g(self.auth(a), 6, 2)
        v, s0 = self.g(led, 24, 2), self.p.start_day
        st = []
        for c in range(v):
            z, nx = self.stmt(a, c), self.stmt(a, c + 1)
            fee, pay = (self.g(nx, 42, 2), self.g(nx, 48, 8, True)) if c + 1 < v else (self.g(led, 58, 2), self.g(led, 48, 8, True) if paid is None else paid)
            q = self.g(z, 56, 8, True)
            st.append(Line(self.g(z, 16, 8, True), self.g(z, 24, 4), self.g(z, 28, 4), self.g(z, 32, 4), q, self.g(z, 41, 1) >> 1 & 1, fee, pay, q * rate // YEAR))
        flags = [z.flag for z in st] + [self.g(led, 57, 1) >> 1]
        cs = [c for c in self.cases(a).values() if c.state in IN_EFFECT]
        won = [c for c in cs if c.credited]
        b = Kept(self, s0, rate, st, flags, cs, won)
        for t in range(v + 1):
            b.level(t)
        return b

    # ---- settlement ----
    def tick(self, S):
        last = self.g(0, 8, 8)
        if self.R < 11 or not (self.start_ns <= S <= self.end_ns and S > last):
            return super().tick(S)
        self.lo, self.hi = (last or self.start_ns) // DAY_NS, (S - 1) // DAY_NS
        self.todo = {a: self.g(self.ledger(a), 48, 8, True) for a in range(self.p.a)}
        super().tick(S)
        for a in list(self.todo):                           # no day was closed
            self.desk(a)
            au, led = self.auth(a), self.ledger(a)
            self.s(au, 8, 8, self.g(au, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True))

    def moment(self, second):
        return sorted((self.lo, (self.open_ns + second * NS) // DAY_NS, self.hi))[1]

    def desk(self, a):
        """What the dispute desk does between the payments of a step and its first closed day."""
        was, led = self.todo.pop(a), self.ledger(a)
        cases = self.cases(a)
        v = self.g(led, 24, 2)
        recent = [h for h, c in cases.items() if c.credited and c.closed == v]
        if recent and was != self.g(led, 48, 8, True):
            self.correct(a, recent[0], self.book(a, was), self.lo - 1)
        for h, c in cases.items():
            if c.legs & 1 and not c.state:
                new = self.put(h, **self.verdict_on_claim(a, h, c))
                if new.state == 1:                          # what ended on the same money is claimed again
                    old = [(k, e) for k, e in self.cases(a).items() if e.state in range(2, 7) and e.credited < e.disputed and money(e) == money(new)]
                    self.put(h, aside=new.aside + 4 * bool(old))
                    for k, e in old:
                        self.put(k, aside=e.aside | 2)
        for h in cases:
            c = self.cases(a)[h]
            if c.state == 1 and c.legs & 2 and self.moment(c.found_s) - self.p.start_day <= c.until:
                x = min(c.found, c.disputed) if c.verdict == 1 else 0
                self.finish(a, h, {1: 2 + (x < c.disputed), 2: 4, 3: 6}[c.verdict], x, self.hi, self.lo - 1)

    def verdict_on_claim(self, a, h, c):
        led, s0, now = self.ledger(a), self.p.start_day, self.moment(c.claim_s)
        v, day = self.g(led, 24, 2), s0 + c.posted
        if not self.g(self.auth(a), 0, 1):
            return dict(state=7)
        lo = self.g(self.stmt(a, c.g - 1), 28, 4) if 0 < c.g <= v else s0
        hi = self.g(self.stmt(a, c.g), 28, 4) if c.g < v else self.hi
        money = c.claim
        if c.reason != 4:
            money = self.g(c.item, 56, 4) if self.g(c.item, 24, 4) >> c.part & 1 else 0
        if c.g > v or not lo <= day <= min(hi, self.hi) or not money:
            return dict(state=8)
        key = lambda e: (e.reason, e.item, e.part) + ((e.posted, e.claim) if e.reason == 4 else ())
        mine = [e for k, e in self.cases(a).items() if k != h and e.state in IN_EFFECT]
        if any(key(e) == key(c) and e.state != 6 for e in mine):
            return dict(state=9)
        if c.reason != 1 and c.g < v and now - hi > 60:
            return dict(state=10)
        if c.reason != 4:
            money = self.remainder(a, c.item) - sum(e.disputed for e in mine if e.item == c.item and e.state == 1)
        if money < 1:
            return dict(state=11)
        # the last day: the cycle day two months after the close of the cycle of the notice, or 90 days
        d0 = datetime.date(1970, 1, 1) + datetime.timedelta(now)
        cd = self.g(self.auth(a), 1, 1)
        months = d0.year * 12 + d0.month - 1 + (d0.day > cd) + 2
        end = (datetime.date(months // 12, months % 12 + 1, cd) - datetime.date(1970, 1, 1)).days
        return dict(state=1, disputed=min(c.claim, money), opened=now - s0, until=min(now + 90, end) - s0, aside=int(self.g(led, 57, 1) == 0))

    def remainder(self, a, item):
        """What is left of a posting; disputes are the only thing that credits it in this version."""
        return max(0, self.g(item, 56, 4) - sum(c.credited for c in self.cases(a).values() if c.item == item and c.state in IN_EFFECT))

    def finish(self, a, h, state, x, day, counted_to):
        led, c = self.ledger(a), self.cases(a)[h]
        if x and c.reason != 4 and x > self.remainder(a, c.item):
            x = self.remainder(a, c.item)
        before = self.book(a) if x else None
        self.put(h, state=state, closed=self.g(led, 24, 2), credited=x, day=day - self.p.start_day if x else 0)
        if x:
            self.add(led, 0, 8, -x)
            self.correct(a, h, before, counted_to, x)

    def correct(self, a, h, b0, counted_to, x=0):
        """Pays back what the kept book of today leaves out and that of before (b0) still had, and sets the running cycle right."""
        led, b1, c = self.ledger(a), self.book(a), self.cases(a)[h]
        v, mine = len(b1.st), next(e for e in b1.cs if e == c)
        fees = [p - q for p, q in zip(b0.K[v], b1.K[v])]
        costs = [p - q for p, q in zip(b0.J[v], b1.J[v])]
        self.put(h, fee=c.fee + sum(fees), interest=c.interest + sum(costs))
        self.add(led, 0, 8, -sum(fees) - sum(costs))
        old, new, total = b0.marks(v), b1.marks(v), self.g(led, 40, 8, True)
        z = b1.st[v - 1] if v else None
        if new == (0, 0):
            if old != new:
                total = 0
            elif x and c.g == v and c.reason != 4:
                own = b1.of_cycle(v)
                total -= own.lifted(v, 0, counted_to, ([], [e for e in own.won if e is not mine]), ([], own.won), [0] * v, [])
        else:
            total -= b1.lifted(v, old[0], counted_to, ([], [e for e in b1.won if not x or e is not mine]), ([], b1.won), fees, costs)
            if old[0] and not new[0]:
                total -= b1.early(v, v)
        self.s(led, 40, 8, max(0, total))
        self.s(led, 57, 1, new[0] + 2 * new[1])

    def off_sum(self, a, d):
        """What stands in the balance on day d and is not charged; and the part of it that is a purchase of the running cycle."""
        s0, v = self.p.start_day, self.g(self.ledger(a), 24, 2)
        cs = [c for c in self.cases(a).values() if c.state in IN_EFFECT]
        due_of = lambda i: self.g(self.stmt(a, i), 32, 4)

        def both(some):
            won = [c for c in some if c.credited]
            return reach([c for c in some if out_of_balance(c, s0, v, due_of, d)], won), sum(c.credited for c in won)
        every, new, before = both(cs), both([c for c in cs if c.g == v and c.reason != 4]), both([c for c in cs if c.g != v or c.reason == 4])
        return every[0] - every[1], new[0], before[0] - before[1]

    def run_to(self, a, d):
        if self.R < 11 or not self.cases(a):
            return super().run_to(a, d)
        led = self.ledger(a)
        lo, self.since[a] = self.since[a], d + 1
        if self.g(self.auth(a), 0, 1):
            charged = self.g(led, 57, 1) > 0
            for q in range(lo, d + 1):
                x = self.g(led, 0 if charged else 16, 8, True) - self.off_sum(a, q)[not charged]
                self.add(led, 40, 8, max(0, x - (self.fresh.get(led, 0) if self.S != (q + 1) * DAY_NS else 0)))

    def due_test(self, a, d):
        if self.R < 11:
            return super().due_test(a, d)
        if a in self.todo:
            self.desk(a)
        cases, led = self.cases(a), self.ledger(a)
        if not any(c.state in IN_EFFECT for c in cases.values()):
            return super().due_test(a, d)
        v = self.g(led, 24, 2)
        if v and self.g(self.stmt(a, v - 1), 32, 4) == d:
            self.run_to(a, d)
            b, paid = self.book(a), self.g(led, 48, 8, True)
            asked, need, cap, owed = b.asks[v][v - 1]
            if paid < asked:
                marks = self.g(led, 57, 1)
                if not marks:
                    found = sum(c.credited for c in cases.values() if c.reason == 4 and c.g == v)
                    self.add(led, 40, 8, max(0, owed - paid - found - self.off_sum(a, d)[2]) * (d + 1 - b.st[-1].cut))
                self.s(led, 57, 1, marks | 2)
            if paid < need:
                fee = min(cap, b.tariff(v - 1, b.K[v]))
                self.s(led, 56, 1, 1)
                self.s(led, 58, 2, fee)
                self.add(led, 0, 8, fee)
        for h, c in cases.items():
            if c.state == 1 and self.p.start_day + c.until == d:
                self.run_to(a, d)
                self.finish(a, h, 5, c.disputed, d, d)

    def cycle_close(self, a, d, cut):
        led = self.ledger(a)
        c = self.g(led, 24, 2)
        super().cycle_close(a, d, cut)
        if self.R < 11 or self.g(led, 24, 2) == c:
            return
        z, cases = self.stmt(a, c), self.cases(a).values()
        if any(k.state == 1 for k in cases):
            self.add(z, 41, 1, 4)
        back = self.g(z, 42, 2) - self.book(a).K[c][c - 1] if c and any(k.credited for k in cases) else 0
        if back:
            rest = self.g(z, 56, 8, True) * self.g(self.auth(a), 6, 2) // YEAR + self.g(z, 42, 2) - back
            self.s(z, 44, 4, least(self.g(z, 16, 8, True), rest))


class Kept:
    """The kept book of one account. K[t], J[t], G[t]: fees by missed statement, interest by statement, marks by cycle, at level t;
    asks[t][i]: what statement i asks for in all and at least, both less missing payments, the cap of its fee, and its kept balance."""
    def __init__(self, card, s0, rate, st, flags, cs, won):
        self.card, self.s0, self.rate, self.st, self.flags, self.cs, self.won = card, s0, rate, st, flags, cs, won
        self.K, self.J, self.G, self.Q, self.asks = [], [], [], [], []
        self.taken = [sum(c.credited + c.fee + c.interest for c in won if c.closed <= i) for i in range(len(st))]

    def of_cycle(self, v):
        """The same book with only the cases about purchases of cycle v."""
        own = [c for c in self.cs if c.g == v and c.reason != 4]
        return Kept(self.card, self.s0, self.rate, self.st, self.flags, own, [c for c in own if c.credited])

    def cents(self, q):
        return max(0, q) * self.rate // YEAR

    def tariff(self, i, K):
        return self.card.p.late_fee_repeat if any(K[max(0, i - 6):i]) else self.card.p.late_fee_first

    def marks(self, v):
        return (self.G[v][v - 1] if v else 0), self.G[v][v]

    def balance_of(self, c, j, from_start, d):
        """Whether the money of case c is in the balance that day d of cycle j is charged for, and whether it was set aside there."""
        z = self.st[j - 1] if j else None
        a = self.s0 + c.posted
        back = z is not None and not from_start and d <= z.due          # such a day is charged for what the statement leaves unpaid
        missing = c.reason == 4 and c.g == j
        there = c.g <= j and (a <= z.due or a <= d if missing and back else a <= d)
        of_statement = c.g < j or c.reason == 4
        return there, there and out_of_balance(c, self.s0, len(self.st), lambda k: self.st[k].due, z.due if back and of_statement else d)

    def lifted(self, j, from_start, last, was, now, fees, costs):
        """Cent-days that leave the sum of cycle j up to the day `last`: of fees, of interest, and of the money of cases, when `now` is
        left out beside what was set aside on each day, and `was` had been. Both are (cases with all, cases with their credit)."""
        z = self.st[j - 1] if j else None
        begin = (z.closing + 1 if from_start else z.cut) if z else self.s0
        n = max(0, last + 1 - begin)
        total = n * (sum(costs) + sum(fees[:j - 1] if j else [])) + (max(0, last - z.due) * fees[j - 1] if j else 0)
        ids = lambda pair: [{id(c) for c in part} for part in pair]
        was, now, known = ids(was), ids(now), {}
        if was == now:
            return total
        for d in range(begin, last + 1):
            sight = tuple(self.balance_of(c, j, from_start, d) for c in self.cs)
            if sight not in known:
                left = lambda pair: reach([c for c, (there, idle) in zip(self.cs, sight) if idle or there and id(c) in pair[0]],
                                          [c for c, (there, _) in zip(self.cs, sight) if there and id(c) in pair[1]])
                known[sight] = left(now) - left(was)
            total += known[sight]
        return total

    def early(self, j, t):
        z = self.st[j - 1]
        return z.paid * (z.due - z.cut) + max(0, self.asks[t][j - 1][3]) * (z.cut - z.closing - 1)

    def level(self, t):
        st, K, J, G, Q = self.st, [], [], [0], []
        self.K.append(K), self.J.append(J), self.G.append(G), self.Q.append(Q), self.asks.append([])
        for i in range(min(t + 1, len(st))):
            z = st[i]
            q = z.q if i == t else self.rework(i, t, K, J, G)
            Q.append(q), J.append(self.cents(q))
            self.asks[t].append(self.ask(i, t, K, J, Q))
            if i == t:
                break
            (b, need, cap, _), (b0, need0, *_) = self.asks[t][i], self.asks[i][i]
            K.append(0 if not z.fee or need < need0 and z.paid >= need else min(z.fee, cap, self.tariff(i, K)))
            on = self.flags[i + 1]
            G.append(on if i + 1 == t < len(st) else int(on and not (b < b0 and z.paid >= b)))

    def rework(self, i, t, K, J, G):
        """The sum of statement i at level t > i."""
        z, was = self.st[i], self.G[i][i - 1] if i else 0
        first = G[i - 1] if i else 0
        if not z.q or not first and not G[i]:
            return 0
        won = [([], [c for c in self.won if c.closed <= k]) for k in (i, t)]
        q = z.q - self.lifted(i, was, z.closing, *won, [x - y for x, y in zip(self.K[i], K)], [x - y for x, y in zip(self.J[i][:i], J)])
        if was and not first:
            q -= self.early(i, t)
        return max(0, q)

    def ask(self, i, t, K, J, Q):
        z, s0 = self.st[i], self.s0
        now = [c for c in self.cs if c.g <= i + (c.reason == 4) and s0 + c.opened <= z.due and (c.state == 1 or c.closed > i)]
        given = [c for c in self.won if c.closed <= t]
        fees, costs, seen = [], [], False
        for j in range(i + 1):
            if not now:
                costs.append(J[j])
            else:
                was = self.G[j][j - 1] if j else 0
                r = self.lifted(j, was, self.st[j].closing, ([], given), (now, given), [x - y for x, y in zip(K, fees)], [x - y for x, y in zip(J[:j], costs)])
                costs.append(self.cents(Q[j] - r) if Q[j] else 0)
            if j < i:
                touched = any(c.g <= j + (c.reason == 4) and s0 + c.opened > self.st[j].due for c in now)
                fees.append(0 if touched else min(K[j], self.card.p.late_fee_first) if seen else K[j])
                seen |= touched
        out = lambda mine: reach([c for c in now if mine(c)], [c for c in given if mine(c)])
        paid_in = self.taken[i] - sum(self.st[h].fee for h in range(i)) - sum(self.st[h].cost for h in range(i + 1))
        owed = z.nb + paid_in + sum(K[:i]) + sum(J[:i + 1]) - sum(c.credited for c in given if c.g <= i)
        asked = z.nb + paid_in + sum(fees) + sum(costs) - out(lambda c: c.g <= i)
        missing = out(lambda c: c.reason == 4 and c.g == i + 1)
        cap = least(asked, costs[i] + (fees[-1] if i else 0))
        return asked - missing, cap - missing, cap, owed
