"""Model B of rules version 23: version 11's model B (../disputes/disputes_b.py) and another way to say chargebacks.

A purchase is a purse: one pass over the slots that name it gives what was posted, what came back, what is claimed and who holds
the rest, old and new apart. An ending does not ask what is left; it asks how far the money that came back lies below the money
that the merchant's side has let go. The account's running sum is still taken forward from event to event."""
import os
import struct
import sys
from collections import namedtuple
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'disputes'))
import disputes_b as eleven
from disputes_b import DAY_NS, IN_EFFECT, MAX, NS, Refused, crc_of, least  # noqa: F401

XSLOT = struct.Struct('<BBHIIIIIIIIIIBBBBBBBBHHII')          # a CHARGEBACK slot
Deal = namedtuple('Deal', 'legs reason hole item case amount back other sent_s back_s o0 o1 o2 f0 f1 f2 hole2 state marks cycle hole3 by day credit new')
Purse = namedtuple('Purse', 'posted fresh back back_new claims open_all open_auth gone deals')
NONE, OPEN, SILENCE, WHOLE, PART, NO_RIGHT, LATE, MUCH = range(8)


@dataclass
class Params(eleven.Params):
    rules_version: int = 23
    chargebacks: int = 16
    send_days: int = 60
    answer_days: int = 30
    tip_percent: int = 30


class Card(eleven.Card):
    def __init__(self, p):
        v = p.rules_version
        super().__init__(replace(p, rules_version=11 if v == 23 else v))
        self.p, self.R, self.x0, self.start = p, v, len(self.t) // 64, 0
        if v >= 23:
            if not (0 <= p.chargebacks < 65_536 and 1 <= p.send_days <= 366 and 1 <= p.answer_days <= 50 and 0 <= p.tip_percent <= 100):
                raise Refused('chargebacks')
            if self.x0 + p.a * p.chargebacks >= 2**32:
                raise Refused('H')
            self.t += bytes(64 * p.a * p.chargebacks)

    # ---- CHARGEBACK slots ----
    def deals(self, a):
        n = self.p.chargebacks if self.R >= 23 else 0
        return {h: Deal(*XSLOT.unpack_from(self.t, 64 * h)) for h in range(self.x0 + a * n, self.x0 + a * n + n) if self.t[64 * h]}

    def deal(self, h, **new):
        x = Deal(*XSLOT.unpack_from(self.t, 64 * h))._replace(**new)
        XSLOT.pack_into(self.t, 64 * h, *x)
        return x

    def purse(self, a, item):
        v = self.g(self.ledger(a), 24, 2)
        cs = [c for c in self.cases(a).values() if c.state in IN_EFFECT and c.item == item]
        xs = [x for x in self.deals(a).values() if 0 < x.state < NO_RIGHT and x.item == item]
        lost = lambda x: x.amount if x.state == WHOLE else x.back if x.state == PART else 0
        return Purse(posted=self.g(item, 56, 4), fresh=self.g(item, 32, 4) * (self.g(item, 51, 1) == v),
                     back=sum(c.credited for c in cs) + sum(x.credit for x in xs),
                     back_new=sum(c.credited for c in cs if c.g == v) + sum(x.new for x in xs if x.credit and x.cycle == v),
                     claims=sum(c.disputed for c in cs if c.state == 1),
                     open_all=sum(x.amount for x in xs if x.state == OPEN),
                     open_auth=sum(x.amount for x in xs if x.state == OPEN and x.reason == 2),
                     gone=sum(x.amount - lost(x) for x in xs if x.state != OPEN), deals=xs)

    # ---- intake ----
    def push(self, rec):
        rec = bytes(rec)
        if self.R < 23 or self.ended or rec[22] != 1 or rec[23] != 0xA0:
            return super().push(rec)
        h, kind = struct.unpack_from('<IH', rec, 16)
        if rec[44] & 1 and crc_of(rec) != int.from_bytes(rec[40:44], 'little') or rec[44] > 1 or any(rec[45:64]):
            return super().push(rec)
        if h * 64 >= len(self.t):
            return self.dead(rec, 8, 0xFF)
        if h < self.x0 and kind not in (18, 19):
            return super().push(rec)
        if h < self.x0 or not self.goes_in(rec, h, kind):
            return self.dead(rec, 11, 0)
        x, amount, when = Deal(*XSLOT.unpack_from(self.t, 64 * h)), rec[24:32], (int.from_bytes(rec[8:16], 'little') - self.open_ns) // NS
        amount = int.from_bytes(amount, 'little')
        item, case = struct.unpack_from('<II', rec, 68)
        if kind == 18 and x.legs % 2 == 0:
            self.deal(h, legs=x.legs + 1, reason=rec[76], item=item, case=case, amount=amount, sent_s=when)
        elif kind == 19 and x.legs < 2:
            self.deal(h, legs=x.legs + 2, back=amount, other=item, back_s=when)

    def goes_in(self, rec, h, kind):
        if kind not in (18, 19) or not rec[44] & 1 or not self.open_ns <= int.from_bytes(rec[8:16], 'little') < self.end_ns:
            return False
        x, second, account, item, case = *struct.unpack_from('<qQ', rec, 24), *struct.unpack_from('<III', rec, 64)
        a = (h - self.x0) // self.p.chargebacks
        if not 0 < x <= MAX or second or account != a + 1 or not self.ap0 + a * self.p.n <= item < self.ap0 + (a + 1) * self.p.n:
            return False
        if kind == 19:
            return rec[72:] == bytes(56)
        mine = self.dp0 + a * self.p.disputes <= case < self.dp0 + (a + 1) * self.p.disputes
        return rec[77:] == bytes(51) and (rec[76] == 2 and case == 0 or rec[76] == 1 and mine)

    # ---- postings ----
    def tick(self, S):
        self.start = self.g(0, 8, 8) or self.start_ns
        super().tick(S)

    def settle(self, a, h, now, closes_day):
        if self.R < 23:
            return super().settle(a, h, now, closes_day)
        state, flags, posted, since, cycle = (self.g(h, *f) for f in ((48, 1), (50, 1), (56, 4), (60, 4), (51, 1)))
        super().settle(a, h, now, closes_day)               # which leaves 0 in byte 51
        self.s(h, 51, 1, cycle)
        more = self.g(h, 56, 4) - posted
        if not more:
            return
        led = self.ledger(a)
        ended = state == 4 or state in (2, 5) and (self.start - self.open_ns) // NS >= since + 86_400 * self.p.hold_days
        if flags & 64 or ended and self.in_arrears(a) and more > self.g(self.auth(a), 8, 8, True):
            self.add(h, 36, 4, more)
        parts = self.g(h, 24, 4)
        if self.g(h, 0, 1) & 8 and parts == 2**parts.bit_length() - 1:
            self.s(h, 50, 1, self.g(h, 50, 1) | 64)
        v = self.g(led, 24, 2)
        if self.g(h, 51, 1) == v:
            more += self.g(h, 32, 4)
        self.s(h, 32, 4, more)
        self.s(h, 51, 1, v)

    def in_arrears(self, a):
        """Whether the last due day before this step was missed: the ledger knows until the next cut, that statement after it."""
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        if v and self.g(self.stmt(a, v - 1), 32, 4) >= self.lo:
            return self.g(self.stmt(a, v - 1), 41, 1) & 1
        return self.g(led, 56, 1)

    def contestable(self, h):
        asked, posted, back = self.g(h, 4, 4), self.g(h, 56, 4), self.g(h, 28, 4)
        legs = self.g(h, 0, 1)
        if not (legs & 4 or legs & 1 and self.g(h, 49, 1) == 1):
            return posted
        stands = max(asked - back, 0)
        tip = legs % 2 == 0 or posted <= stands or 100 * posted <= (100 + self.p.tip_percent) * stands
        return max(0 if tip else posted - stands, self.g(h, 36, 4))

    # ---- the desk ----
    def desk(self, a):
        super().desk(a)
        for h in self.deals(a):
            self.word(a, h, self.lo, self.hi)

    def word(self, a, h, first, day):
        """An order that can be judged is judged, then its answer read. first: the first day not closed; day: that of what is done."""
        x = self.deals(a)[h]
        if x.legs & 1 and x.state == NONE:
            c = self.cases(a).get(x.case) if x.reason == 1 else None
            if c and c.state == 1 and c.item == x.item:
                return
            x = self.deal(h, state=self.verdict_on_order(a, x, c, first))
            if x.state == OPEN:
                x = self.deal(h, by=day + self.p.answer_days - self.p.start_day)
        if x.legs & 2 and x.state in (OPEN, SILENCE):
            if x.other != x.item:
                self.deal(h, marks=x.marks | 4)
            elif x.state == SILENCE:
                self.deal(h, marks=x.marks | 1)
            else:
                self.deal(h, marks=x.marks | 2 * (x.back > x.amount))
                self.over(a, h, WHOLE if x.back >= x.amount else PART, day, first)

    def verdict_on_order(self, a, x, c, first):
        b = self.purse(a, x.item)
        mine = sum(y.amount for y in b.deals if (y.reason, y.case) == (x.reason, x.case))
        bounds = [b.posted - sum(y.amount for y in b.deals)]
        if x.reason == 1:
            if c is None or c.item != x.item or c.credited == 0:
                return NO_RIGHT
            cause = self.p.start_day + c.day
            bounds += [c.credited - mine, b.back - b.gone - b.open_all]
        else:
            most = self.contestable(x.item)
            if most == 0:
                return NO_RIGHT
            cause = (self.open_ns // NS + self.g(x.item, 60, 4) - 1) // 86_400
            bounds.append(most - mine)
        if first - cause > self.p.send_days:
            return LATE
        return MUCH if x.amount > min(bounds) else OPEN

    def over(self, a, h, state, day, first):
        """The end of an exchange: the money that came back is raised to what the merchant's side has let go, claims left aside."""
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        x = self.deal(h, state=state, cycle=v, day=day - self.p.start_day)
        b = self.purse(a, x.item)
        credit = min(b.gone, b.posted - b.claims) - b.back
        if credit < 1:
            return
        old = max(0, b.posted - b.fresh - b.back + b.back_new)
        tested = v > 0 and self.g(self.stmt(a, v - 1), 32, 4) < first
        self.deal(h, credit=credit, new=credit - min(credit, old), marks=x.marks | 8 * tested)
        self.add(led, 0, 8, -credit)

    def verdict_on_claim(self, a, h, c):
        given = [k for k, e in self.cases(a).items() if self.R >= 23 and e.verdict == 3 and e.state in (2, 3)]
        kept = [self.g(k, 48, 1) for k in given]            # version 11 passes over a claim that stands as withdrawn, and over no other
        for k in given:
            self.s(k, 48, 1, 6)
        new = super().verdict_on_claim(a, h, c)
        for k, state in zip(given, kept):
            self.s(k, 48, 1, state)
        if self.R < 23 or new['state'] != 1 or c.reason == 4:
            return new
        b = self.purse(a, c.item)
        room = b.posted - b.back - b.claims
        return {**new, 'disputed': min(c.claim, room)} if room > 0 else dict(state=11)

    def finish(self, a, h, state, x, day, counted_to):
        c = self.cases(a)[h]
        if self.R >= 23 and state != 5 and c.reason != 4:
            b = self.purse(a, c.item)
            x = max(x, min(c.disputed, b.gone - b.back))
            if x > 0:
                state = 2 if x == c.disputed else 3
        super().finish(a, h, state, x, day, counted_to)

    # ---- days ----
    def off_sum(self, a, d):
        """As in version 11, but what is set aside for a purchase that this area has credited ends where nothing is left of it."""
        paid = {x.item for x in self.deals(a).values() if x.credit}
        given_back = lambda c: c.verdict == 3 and c.state == 3
        if not paid and not any(given_back(c) for c in self.cases(a).values()):
            return super().off_sum(a, d)
        s0, v, cs = self.p.start_day, self.g(self.ledger(a), 24, 2), list(self.cases(a).values())
        lasts = lambda c: c.state == 1 or c.state in (3, 4) and not given_back(c) and (c.closed == v or d <= self.g(self.stmt(a, c.closed), 32, 4))
        still = [c for c in cs if c.aside & 1 and s0 + c.opened <= d and lasts(c)]
        whole = lambda c: c.disputed if c in still else c.credited
        hold = eleven.shares([c for c in cs if c in still or c.credited], whole, whole)
        rests = [(c.item if c.reason != 4 else 0, c.g == v and c.reason != 4, hold[id(c)] - c.credited) for c in still]
        gave = sum(c.credited for c in cs if c.credited and c.g == v and c.reason != 4)
        out = [0, gave + sum(x.new for x in self.deals(a).values() if x.credit and x.cycle == v), 0]
        for item in {r[0] for r in rests}:
            new, old = (sum(x for i, n, x in rests if i == item and n == side) for side in (True, False))
            every = new + old
            if item in paid:
                b = self.purse(a, item)
                every = min(every, max(0, b.posted - b.back))
                new = min(new, max(0, b.fresh - b.back_new))
                old = min(old, max(0, b.posted - b.fresh - b.back + b.back_new))
            out = [out[0] + every, out[1] + new, out[2] + old]
        return tuple(out)

    def run_to(self, a, d):
        if self.R < 23 or not self.deals(a):
            return super().run_to(a, d)
        led = self.ledger(a)
        lo, self.since[a] = self.since[a], d + 1
        if self.g(self.auth(a), 0, 1):
            charged = self.g(led, 57, 1) > 0
            for q in range(lo, d + 1):
                x = self.g(led, 0 if charged else 16, 8, True) - self.off_sum(a, q)[not charged]
                self.add(led, 40, 8, max(0, x - (self.fresh.get(led, 0) if self.S != (q + 1) * DAY_NS else 0)))

    def due_test(self, a, d):
        if self.R < 23:
            return super().due_test(a, d)
        if a in self.todo:
            self.desk(a)
        for h, x in self.deals(a).items():
            if x.state == OPEN and x.by == d - self.p.start_day:
                self.run_to(a, d - 1)
                self.over(a, h, SILENCE, d, d)
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        touched = any(0 < x.state < NO_RIGHT for x in self.deals(a).values())
        if not touched:
            super().due_test(a, d)
        else:
            if v and self.g(self.stmt(a, v - 1), 32, 4) == d:
                self.run_to(a, d)
                self.note(a, v - 1)
                b, paid = self.book(a), self.g(led, 48, 8, True)
                asked, need, cap, owed = b.asks[v][v - 1]
                if paid < asked:
                    marks = self.g(led, 57, 1)
                    if not marks:
                        found = sum(c.credited for c in self.cases(a).values() if c.reason == 4 and c.g == v)
                        rest = owed - paid - found - self.off_sum(a, d)[2] - b.back_since(v - 1)
                        self.add(led, 40, 8, max(0, rest) * (d + 1 - b.st[-1].cut))
                    self.s(led, 57, 1, marks | 2)
                if paid < need:
                    fee = min(cap, b.tariff(v - 1, b.K[v]))
                    self.s(led, 56, 1, 1)
                    self.s(led, 58, 2, fee)
                    self.add(led, 0, 8, fee)
            for h, c in self.cases(a).items():
                if c.state == 1 and self.p.start_day + c.until == d:
                    self.run_to(a, d)
                    self.finish(a, h, 5, c.disputed, d, d)
        for h, x in self.deals(a).items():
            if x.state == NONE and x.legs & 1:
                self.word(a, h, d, d)

    def note(self, a, i):
        """Writes down what the test of statement i does not ask for on behalf of this area, purchase by purchase."""
        b, xs = self.book(a), self.deals(a)
        now = b.counting(i)
        hold = eleven.shares(now, lambda c: c.disputed, lambda c: c.disputed)
        done = set()
        for h, x in xs.items():
            came = x.credit and x.cycle == i + 1 and not x.marks & 8
            if x.item in done or not (came or x.state == OPEN and x.reason == 2):
                continue
            done.add(x.item)
            p = self.purse(a, x.item)
            claimed = sum(hold[id(c)] - c.credited for c in now if c.item == x.item and c.reason != 4)
            old = p.posted - p.fresh - sum(y.credit - (y.new if y.cycle == i + 1 else 0) for y in p.deals if y.credit)
            old -= sum(c.credited for c in b.cs if c.item == x.item and c.reason != 4 and c.g <= i and (c in now or c.closed <= i))
            off = min(max(claimed, p.open_auth), max(0, old)) + b.back_since(i, x.item) - claimed
            if off > 0:
                k = 0 if not x.f0 else 1 if not x.f1 else 2
                self.deal(h, **{f'o{k}': off, f'f{k}': i + 1})

    def book(self, a, paid=None):
        self.now = list(self.deals(a).values())
        return super().book(a, paid)


class Kept(eleven.Kept):
    """Version 11's kept book with what the due tests left out for chargebacks."""
    def __init__(self, card, *rest):
        self.deals = card.now
        super().__init__(card, *rest)

    def counting(self, i):
        z = self.st[i]
        return [c for c in self.cs if c.g <= i + (c.reason == 4) and self.s0 + c.opened <= z.due and (c.state == 1 or c.closed > i)]

    def back_since(self, i, item=None):
        return sum(x.credit - x.new for x in self.deals if x.credit and x.cycle == i + 1 and not x.marks & 8 and item in (None, x.item))

    def early(self, j, t):
        z = self.st[j - 1]
        return super().early(j, t) + self.back_since(j - 1) * (z.due - z.cut)

    def ask(self, i, t, K, J, Q):
        """The statement is asked for as if its balance were lower by what was left out; what stays owed is not."""
        notes = [(x.item, o) for x in self.deals for o, f in ((x.o0, x.f0), (x.o1, x.f1), (x.o2, x.f2)) if f == i + 1]
        if not notes:
            return super().ask(i, t, K, J, Q)
        now, off, z = self.counting(i), 0, self.st[i]
        for item, o in notes:
            later = sum(c.credited for c in self.won if c.item == item and c.reason != 4 and c.g <= i < c.closed <= t and c not in now)
            off += max(o - later, min(o, self.back_since(i, item)))
        self.st[i] = z._replace(nb=z.nb - off)
        asked, need, cap, owed = super().ask(i, t, K, J, Q)
        self.st[i] = z
        return asked, need, cap, owed + off


eleven.Kept = Kept
