"""Model B of payments completed: version 8's model B (../interest/interest_b.py) and another way to say what a return does.

Intake: a place is read and written as one block of 32 bytes; the verdict comes from comparing (amount, time) pairs.
After a return nothing is judged cycle by cycle. The account's days are lived again, one by one, from the first day of the cycle
of the credit: each day adds what it owed, a due day tests, a closing day charges, as an ordinary step does; what comes out more
than was charged is carried into the days that follow. The minimum is tested again from the list of the account's payments."""
import os
import struct
import sys
from dataclasses import dataclass, replace
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_b as eight
from interest_b import DAY_NS, MAX, NS, YEAR, Refused, crc_of, dom, envelope  # noqa: F401

VERSION, SHUT = 15, -1 << 63


@dataclass
class Params(eight.Params):
    rules_version: int = VERSION
    places: int = 0


class Card(eight.Card):
    def __init__(self, p):
        new = p.rules_version == VERSION
        super().__init__(replace(p, rules_version=8) if new else p)
        self.p, self.new = p, new
        if not new:
            return
        self.R = VERSION
        self.last_place = p.places or 51 + 2 * self.C
        if self.last_place < 51 + 2 * self.C or self.last_place > 65_535:
            raise Refused('places')
        self.old = self.slots + p.a * (1 + (p.days + 5) // 6)  # the slots of version 8, and those of version 14 for payouts, unused here
        self.days0 = self.old + p.a * self.last_place + p.a
        self.slots = self.days0 + 24 * p.a
        if self.slots >= 2**32:
            raise Refused('slots')
        self.t = bytearray(self.slots * 64)

    # ---- intake ----
    def push(self, rec):
        kind = int.from_bytes(rec[20:22], 'little')
        if not self.new or self.ended or rec[22] != 1 or kind not in (5, 20) or crc_of(rec) != int.from_bytes(rec[40:44], 'little') and rec[44] & 1:
            return super().push(rec)
        k = len(self.dlq)
        twin = bytearray(rec)                               # the host's checks are those of a record that version 8 always rejects
        twin[20] = 99
        struct.pack_into('<I', twin, 40, crc_of(twin))
        super().push(bytes(twin))
        code = self.dlq.pop()[45:48]
        assert len(self.dlq) == k
        if code != b'\0\x0b\0' or not self.fits(rec, kind):
            self.dlq.append(bytes(rec[:45]) + code + bytes(rec[48:]))
            return
        h, x, n = int.from_bytes(rec[16:20], 'little'), int.from_bytes(rec[24:32], 'little'), int.from_bytes(rec[68:70], 'little')
        said = x, int.from_bytes(rec[8:16] if kind == 5 else rec[72:80], 'little')
        legs, free, sent_back, amount, count, spare, total, at = struct.unpack_from('<BBHIIIQQ', self.t, 64 * h)
        mine = 1 if kind == 5 else 2
        if n >= self.last_place:
            took = False
        elif legs == 0:
            took = True
        elif legs & mine:
            took = kind == 5 and said == (amount, at)
        else:
            took = said == (amount, at)
            if not took and kind == 5:                      # a return waited for another payment
                sent_back, legs, took = min(sent_back + 1, 65_535), 0, True
        if took:
            legs, (amount, at) = legs | mine, said
        elif kind == 5:
            count, total = count + 1, total + x
        else:
            sent_back = min(sent_back + 1, 65_535)
        struct.pack_into('<BBHIIIQQ', self.t, 64 * h, legs, free, sent_back, amount, count, spare, total, at)

    def fits(self, rec, kind):
        ts, h = struct.unpack_from('<QI', rec, 8)
        x, second = struct.unpack_from('<qQ', rec, 24)
        account, n = struct.unpack_from('<IH', rec, 64)
        if not (rec[44] & 1 and self.open_ns <= ts < self.end_ns and 0 < x <= MAX and second == 0 and 0 < account <= self.p.a):
            return False
        return h == self.old + (account - 1) * (self.last_place + 1) + min(n, self.last_place) and not any(rec[70:128] if kind == 5 else rec[70:72] + rec[80:128])

    # ---- the slots of the version ----
    def payments(self, a):
        base = self.old + a * (self.last_place + 1)
        return [h for h in range(base, base + self.last_place) if self.t[64 * h]]

    def day_at(self, a, d):
        return 64 * (self.days0 + 24 * a) + d % 92 * 16

    def bill_at(self, a, c):
        return 64 * (self.days0 + 24 * a + 23) + c % 4 * 16

    def bill(self, a, c):
        """What is missing on statement c, the interest charged for its cycle, and whether the next one began charged."""
        missing, word = struct.unpack_from('<qQ', self.t, self.bill_at(a, c))
        return [missing, word % 2**56, word >> 56]

    def set_bill(self, a, c, missing, charged, mark):
        struct.pack_into('<qQ', self.t, self.bill_at(a, c), missing, charged + (mark << 56))

    # ---- settlement ----
    def tick(self, S):
        if not self.new:
            return super().tick(S)
        self.s(0, 0, 8, self.p.run_tag)
        last = self.g(0, 8, 8)
        if S < self.start_ns or S > self.end_ns or S <= last:
            self.add(0, 24, 4, 1)
            return
        f, today, now = (last or self.start_ns) // DAY_NS, S // DAY_NS, (S - self.open_ns) // NS
        self.S, self.fresh, self.since = S, {}, dict.fromkeys(range(self.p.a), f)
        self.s(0, 8, 8, S)
        self.add(0, 16, 4, 1)
        self.add(0, 20, 4, today - f)
        for a in range(self.p.a):
            self.window_close(a)
            for n in range(self.p.n):
                self.settle(a, self.approval(a, n), now, today > f)
            self.money(a, f)
        for d in range(f, today):
            for a in range(self.p.a):
                self.due_test(a, d)
            for a in range(self.p.a):
                self.cycle_close(a, d, today)
        for a in range(self.p.a):
            self.run_to(a, today - 1)
            au, led = self.auth(a), self.ledger(a)
            stuck = sum(self.g(h, 32, 4) for h in self.payments(a) if self.g(h, 48, 1) == 1 and today <= self.g(h, 52, 2) + 60)
            self.s(au, 8, 8, self.g(au, 24, 4) - self.g(led, 0, 8, True) - self.g(led, 8, 8, True) - stuck)

    def money(self, a, f):
        """Credits what is new and takes back what has come back."""
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        places = self.payments(a)
        gone = self.back(places, led, v, f)                 # money that came back frees what it had paid before new money is weighed
        for h in places:
            if self.g(h, 0, 1) & 1 and not self.g(h, 48, 1):
                x = self.g(h, 4, 4)
                debt = self.g(led, 0, 8, True) + self.g(led, 8, 8, True)
                self.s(h, 32, 4, x if debt < 0 else x - debt if x > debt else 0)
                self.add(led, 0, 8, -x)
                self.add(led, 48, 8, x)
                self.t[64 * h + 48:64 * h + 54] = struct.pack('<BBHH', 1, 0, v, f)
                if v and self.g(self.stmt(a, v - 1), 32, 4) >= f:
                    missing, charged, mark = self.bill(a, v - 1)
                    self.set_bill(a, v - 1, missing - x, charged, mark)
        gone = sorted(gone + self.back(places, led, v, f))
        if gone:
            self.live_again(a, f, gone)
            self.fees_again(a, f, gone)

    def back(self, places, led, v, f):
        gone = []
        for h in places:
            state, marks, cycle, day = struct.unpack_from('<BBHH', self.t, 64 * h + 48)
            if state == 1 and self.g(h, 0, 1) == 3 and not marks & 1:
                if f > day + 60:
                    self.s(h, 49, 1, marks | 1)
                else:
                    gone.append((h, self.g(h, 4, 4), cycle, day))
                    self.s(h, 48, 1, 2)
                    self.t[64 * h + 54:64 * h + 58] = struct.pack('<HH', v, f)
        self.add(led, 0, 8, sum(x for _, x, _, _ in gone))
        return gone

    def live_again(self, a, f, gone):
        led, v = self.ledger(a), self.g(self.ledger(a), 24, 2)
        c = min(cycle for _, _, cycle, _ in gone)
        statement = [(self.g(z, 24, 4), self.g(z, 28, 4), self.g(z, 32, 4)) for z in (self.stmt(a, k) for k in range(v))]
        bills = {k: self.bill(a, k) for k in range(max(0, c - 1), v)}
        began = bills[c - 1][2] if c else 0
        failed = total = lifted = 0
        d = max(statement[c - 1][0] + 1 if c else self.p.start_day, f - 92)
        rate = self.g(self.auth(a), 6, 2)
        # on statement k a payment had counted if it was credited before the cut, or after it and by the due day
        for k, b in bills.items():
            b[0] += sum(x for _, x, cycle, day in gone if day <= statement[k][2] and cycle < k + 2)
        while d < f:
            at = self.day_at(a, d)
            owed, bought = struct.unpack_from('<qq', self.t, at)
            if owed != SHUT:
                owed += lifted + sum(x for _, x, _, day in gone if day <= d)
                struct.pack_into('<q', self.t, at, owed)
                total += max(0, owed if began or failed else bought)
            if c and d == statement[c - 1][2] and bills[c - 1][0] > 0:
                failed = 1
                if not began:
                    total += bills[c - 1][0] * (d + 1 - statement[c - 1][1])
            if c < v and d == statement[c][0]:              # the day on which cycle c closed
                due = total * rate // YEAR if began or failed else 0
                for h in self.payments(a):                  # the cent-days stay on every payment that came back after this close
                    until = self.g(h, 54, 2)
                    since = self.g(h, 50, 2)
                    if self.g(h, 48, 1) == 2 and since <= c < until:
                        self.s(h, (12, 36, 60)[c - since], 4, min(total if began or failed else 0, 2**32 - 1))
                more = due - bills[c][1]
                lifted += more
                bills[c][1:] = due, failed
                for k in range(c, v):
                    bills[k][0] += more
                began, failed, total, c = failed, 0, 0, c + 1
            d += 1
        for k, b in bills.items():
            self.set_bill(a, k, *b)
        self.s(led, 40, 8, total)
        self.s(led, 57, 1, began + 2 * failed)
        self.add(led, 0, 8, lifted)
        self.add(led, 32, 8, lifted)
        for h in [h for h, _, cycle, _ in gone if cycle < v][:1]:
            self.s(h, 40, 8, lifted)

    def fees_again(self, a, f, gone):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        for c in v - 1, v:                                  # the payments of the cycle before, then those of this one
            if c < 1:
                continue
            z, here = self.stmt(a, c - 1), c == v
            due, least = self.g(z, 32, 4), self.g(z, 44, 4)
            came = [h for h, _, cycle, day in gone if cycle == c and day <= due]
            if not came or due >= f or not here and due > self.g(self.stmt(a, c), 24, 4):
                continue
            all_of = [h for h in self.payments(a) if self.g(h, 48, 1) and self.g(h, 50, 2) == c]
            known = self.g(led, 56, 1) if here else self.g(self.stmt(a, c), 41, 1) & 1
            stood = sum(self.g(h, 4, 4) for h in all_of if self.g(h, 48, 1) == 1 and self.g(h, 52, 2) <= due)
            if known or stood >= least or any(self.g(h, 49, 1) & 2 for h in all_of):
                continue
            self.s(came[0], 49, 1, self.g(came[0], 49, 1) | 2)
            if here:
                self.s(led, 56, 1, 1)
            else:
                after = self.stmt(a, v - 1)
                if self.g(after, 32, 4) < f:
                    least = min(least, self.g(after, 44, 4))
            if not self.g(led, 58, 2):
                self.fee(a, least)
                self.s(came[0], 58, 2, self.g(led, 58, 2))

    def fee(self, a, most):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        before = [self.g(self.stmt(a, j), 42, 2) for j in range(v)][-6:]
        x = min(self.p.late_fee_repeat if any(before) else self.p.late_fee_first, most)
        self.s(led, 58, 2, x)
        self.add(led, 0, 8, x)

    # ---- a closed day ----
    def run_to(self, a, d):
        if self.new:
            led, is_open = self.ledger(a), self.g(self.auth(a), 0, 1)
            owed, bought, late = self.g(led, 0, 8, True), self.g(led, 16, 8, True), self.fresh.get(self.ledger(a), 0)
            for e in range(max(self.since[a], d - 91), d + 1):
                u = 0 if self.S == (e + 1) * DAY_NS else late
                struct.pack_into('<qq', self.t, self.day_at(a, e), *((owed - u, max(0, bought - u)) if is_open else (SHUT, 0)))
        super().run_to(a, d)

    def due_test(self, a, d):
        led = self.ledger(a)
        v = self.g(led, 24, 2)
        z = self.stmt(a, v - 1)
        if not self.new or not 1 <= v <= self.C or self.g(z, 32, 4) != d:
            return super().due_test(a, d)
        self.run_to(a, d)
        stood = sum(self.g(h, 4, 4) for h in self.payments(a) if self.g(h, 48, 1) == 1 and self.g(h, 50, 2) == v)
        if stood < self.g(z, 44, 4):
            self.s(led, 56, 1, 1)
            if self.g(led, 58, 2) == 0:
                self.fee(a, self.g(z, 44, 4))
        missing, marks = self.bill(a, v - 1)[0], self.g(led, 57, 1)
        if missing > 0:
            if marks % 2 == 0:
                self.add(led, 40, 8, missing * (d + 1 - self.g(z, 28, 4)))
            self.s(led, 57, 1, marks | 2)

    def cycle_close(self, a, d, cut):
        led, was = self.ledger(a), 0
        c = self.g(led, 24, 2)
        if self.new:
            was, added = self.g(led, 57, 1), self.g(led, 32, 8)
        super().cycle_close(a, d, cut)
        if self.new and self.g(led, 24, 2) != c:
            z = self.stmt(a, c)
            self.set_bill(a, c, self.g(z, 16, 8, True), self.g(z, 56, 8) * self.g(self.auth(a), 6, 2) // YEAR, was // 2)
            if added and self.g(z, 16, 8, True) > 0:        # what returns added in the cycle is asked for with its interest
                parts = self.g(z, 16, 8, True) // 100 + self.g(z, 42, 2) + self.g(z, 56, 8) * self.g(self.auth(a), 6, 2) // YEAR + added
                self.s(z, 44, 4, min(max(2_500, parts), self.g(z, 16, 8, True), MAX))
            self.s(led, 32, 8, 0)
