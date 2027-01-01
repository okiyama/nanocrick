import subprocess
W='/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/'; T='gym/card-year/third-model/'
t=subprocess.run(['git','-C',W,'show','HEAD:'+T+'joined/joined_b.py'],capture_output=True,text=True,check=True).stdout
def ed(t,*p):
    for a,b in p:
        assert t.count(a)==1,(t.count(a),a[:130]); t=t.replace(a,b)
    return t
t=ed(t,
# the book
("""    def __init__(self, card, a, s0, rate, st, flags, cs, backs, alone=False):
        super()""","""    def __init__(self, card, a, s0, rate, st, flags, cs, backs, alone=False, base=None, in_time=None):
        self.base, self.in_time = base, in_time or {}       # PAY-196, -197: where a payment came back, what each statement holds beside its fees and
        super()"""),
("""        return Year(self.card, self.a, self.s0, self.rate, self.st, self.flags, [c for c in self.cs if c.g == v and c.reason != 4], self.backs, True)
""","""        return Year(self.card, self.a, self.s0, self.rate, self.st, self.flags, [c for c in self.cs if c.g == v and c.reason != 4], self.backs, True)

    def level(self, t):
        \"\"\"Where the test of a cycle was met by a payment that came back, its mark is worked out as soon as statement t - 1 is judged at level t.\"\"\"
        if t not in self.in_time:
            return super().level(t)
        keep, self.flags = self.flags, [*self.flags[:t], 1, *self.flags[t + 1:]]
        super().level(t)                                    # nothing that it works out before its last mark reads that mark
        b, b0 = self.asks[t][t - 1][0], self.asks[t - 1][t - 1][0]
        on = int(self.in_time[t] < b and not (b < b0 and self.st[t - 1].paid >= b))
        self.G[t][t] = on
        self.flags = [*keep[:t], on, *keep[t + 1:]]

    def kept_out(self, j, d, won, own=False):
        \"\"\"What the cases keep out of a figure of day d of cycle j, with the credits `won` known: of its balance, or of its purchases.\"\"\"
        side = self.of_cycle(j) if own else self
        ids = {id(c) for c in won}
        sight = [(c, side.balance_of(c, j, not own, d)) for c in side.cs]
        return sum(reached([c for c, (_, idle) in sight if idle], [c for c, (there, _) in sight if there and id(c) in ids],
                           lambda item: side.most(j, not own, d, item), lambda c: side.rest_of(c, None, d)).values())
"""),
("""        if c.refunded and any(b.item == c.item and b.day >= self.s0 + c.opened and (b.day <= d < b.until or i is not None and (b.cycle <= i < b.gone or self.off(b, i, lenient)))
                              for b in self.backs):
            return c.disputed - c.refunded
        return MAX
""","""        since = [b for b in self.backs if b.item == c.item and b.day >= self.s0 + c.opened]
        here = [b.day <= d < b.until or i is not None and (b.cycle <= i < b.gone or self.off(b, i, lenient)) for b in since]
        if not c.refunded or not any(here):
            return MAX
        to_come = sum(b.net for b, yes in zip(since, here) if b.until == EVER and not yes)                 # a later refund has returned nothing yet
        return min(c.disputed, c.disputed - c.refunded + to_come)
"""),
("""        bare = z.nb + self.taken[i] - sum(self.st[h].fee for h in range(i)) - sum(self.st[h].cost for h in range(i + 1)) - self.returned(i)
""","""        if self.base is None:
            bare = z.nb + self.taken[i] - sum(self.st[h].fee for h in range(i)) - sum(self.st[h].cost for h in range(i + 1))
        else:
            bare = self.base[i] + sum(c.credited for c in self.cs if c.credited and c.closed <= i)
            bare -= sum(c.credited for c in self.cs if c.credited and c.closed <= i)
        bare -= self.returned(i)
"""),
# refunds of which a part stays
("""        return [(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1) == 1]
""","""        return [(b.cycle, b.item, b.net, b.new) for z in slots for b in self.pieces(z) if b.until == EVER]

    def pieces(self, z):
        \"\"\"The refunds that a REFUND slot counts as: none, one, or two where a part of one that was withdrawn stays (PAYOUT-144).\"\"\"
        if not self.g(z, 48, 1):
            return []
        b, stays = self.back_of(z), self.g(z, 36, 4)
        if not stays:
            return [b]
        young = min(b.new, b.net - stays)                   # what goes, goes from the new money first
        return [b._replace(net=stays, gross=stays, new=b.new - young, until=EVER, gone=EVER)] + ([b._replace(net=b.net - stays, new=young)] if b.net > stays else [])
"""),
("gross = x + sum(self.g(o, 8, 4) for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(o, 48, 1) == 1 and self.g(o, 4, 4) == q)",
 "gross = x + sum(b.gross for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) for b in self.pieces(o) if b.until == EVER and b.item == q)"),
("""            if c.item == q and c.state == 1:
                self.put(k, refunded=max(c.refunded, c.disputed - self.remainder(a, q)))
""","""            if c.item == q and c.state == 1:
                more = max(0, c.disputed - self.remainder(a, q) - c.refunded)
                self.put(k, refunded=c.refunded + more)
                if self.R >= 14:                            # PAYOUT-142
                    self.s(z, 32, 4, max(more, self.g(z, 32, 4)))
"""),
("""        net = self.g(z, 8, 4) - self.g(z, 28, 4)
        if (state and""","""        net, raised, about = self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 32, 4), {}
        free = self.remainder(a, self.g(z, 4, 4)) + net if self.g(z, 4, 4) else 0               # PAYOUT-146: what is left without it
        for k, c in self.cases(a).items():                  # what the desk found wrong since, and would have credited without the refund: PAYOUT-143
            if c.item and c.item == self.g(z, 4, 4) and c.reason != 4 and c.state in IN_EFFECT:
                short = c.state > 1 and self.start + c.day >= self.g(z, 52, 4) and min(found(c), c.disputed - max(0, c.refunded - raised)) - c.credited
                about[k] = c, max(0, min(free, short or 0))
        stays = min(net, sum(x for _, x in about.values()))
        net -= stays
        if (state and"""),
("""            was, item = self.back_of(z), self.g(z, 4, 4)
""","""            was, item = self.back_of(z), self.g(z, 4, 4)
            was = was._replace(net=net, new=min(was.new, net))
            self.s(z, 36, 4, stays)
"""),
("""            for k, c in self.cases(a).items():
                if item and c.item == item and c.state == 1 and c.reason != 4:
                    self.put(k, refunded=max(c.refunded, net) - net)
            return was
""","""            more = 0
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
"""),
("backs = [self.back_of(z) for z in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(z, 48, 1)]","backs = [b for z in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) for b in self.pieces(z)]"),
# what the network approved in the block
("min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True) - self.stuck(a, d + 1))","min(0, self.g(h, 24, 4) - self.g(led, 8, 8, True) - self.stuck(a, d + 1) - self.unheard(h))"),
("self.g(led, 8, 8, True) + self.stuck(a, d + 1) <= self.g(1 + a, 24, 4):\n            self.hand_out","self.g(led, 8, 8, True) + self.stuck(a, d + 1) + self.unheard(1 + a) <= self.g(1 + a, 24, 4):\n            self.hand_out"),
("""    def of_age(self, a, led, c, d):
""","""    def unheard(self, h):                                   # PAYOUT-145
        return self.g(h, 32, 4) if self.R >= 17 else 0

    def of_age(self, a, led, c, d):
"""),
# payments that come back
("""        v, f = self.g(led, 24, 2), self.first
        gone = self.taken(a, led, v, f) ""","""        v, f = self.g(led, 24, 2), self.first
        self.unread = set()
        gone = self.taken(a, led, v, f) """),
("""            if self.file_of(a):
                raise Undecided
            self.relive(a, led, v, f, gone)
""","""            (self.relive_disputed if self.file_of(a) else self.relive)(a, led, v, f, gone)
"""),
("""                    gone.append((m, self.g(m, 4, 4), self.g(m, 50, 2), day))
""","""                    gone.append((m, self.g(m, 4, 4), self.g(m, 50, 2), day))
                    self.unread.add(m)
"""),
("self.g(h, 50, 2)) for h in self.paid(a) if self.g(h, 48, 1) == 2 and self.g(h, 50, 2) == c]" if False else "for h in self.paid(a) if self.g(h, 48, 1) == 2 and self.g(h, 50, 2) == c]","for h in self.paid(a) if self.g(h, 48, 1) == 2 and h not in self.unread and self.g(h, 50, 2) == c]"),
("""                lifted += more
                bills[c][1:] = due, failed
""","""                lifted += more
                self.sum_of(a, c, total if began or failed else 0)
                bills[c][1:] = due, failed
"""),
("""        for m in [m for m, _, cycle, _ in gone if cycle < v][:1]:
            self.s(m, 40, 8, lifted)

""","""        for m in [m for m, _, cycle, _ in gone if cycle < v][:1]:
            self.s(m, 40, 8, lifted)
        self.unread = set()

    SUMS = 12, 36, 60                                       # PAY-195: of the cycle of a payment that came back and of the two after it

    def sum_of(self, a, c, q):
        for m in self.paid(a):
            if self.g(m, 48, 1) == 2 and self.g(m, 50, 2) <= c < self.g(m, 54, 2):
                self.s(m, self.SUMS[c - self.g(m, 50, 2)], 4, min(q, 2**32 - 1))

    def relive_disputed(self, a, led, v, f, gone):
        \"\"\"PAY-198 to -203: cycle by cycle the same, with a book that is opened anew for each, and the fees and the interest that it judges.\"\"\"
        c0, old, rate = min(cycle for _, _, cycle, _ in gone), self.book(a), self.g(1 + a, 6, 2)
        for c in range(v):
            self.sum_of(a, c, old.st[c].q)
        self.unread = set()
        for d in range(min(day for *_, day in gone), f):
            self.shift(a, d, sum(x for _, x, _, day in gone if day <= d), 0)
        for c in range(c0, v + 1):
            z = self.book(a, c).st[c - 1] if c else None
            begin, end = z.closing + 1 if c else self.start, f - 1 if c == v else old.st[c].closing
            book = self.book(a, c if c and z.due <= end else None)
            fees, costs = [sum(x) - sum(y) for x, y in ((book.K[c][:c], old.K[c][:c]), (book.J[c][:c], old.J[c][:c]))]
            for d in range(begin, end + 1):
                self.shift(a, d, fees + costs, 0)
            if c:
                self.less(a, c - 1, -fees - costs - sum(x for _, x, cycle, day in gone if cycle < c or cycle == c and day <= z.due))
            began, failed = (book.G[c][c - 1] if c else 0), (book.G[c][c] if c and z.due <= end else 0)
            for k, e in self.cases(a).items():              # PAY-201: whether interest ran when the claim came
                day = self.start + e.opened
                aside = int(not began and not (failed and day > z.due))
                if e.state in IN_EFFECT and begin <= day <= end + (c == v) and aside != e.aside:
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
        \"\"\"{day: what is kept out of its two figures} from cycle c on, each with the credits given by the end of its cycle.\"\"\"
        book, out = self.book(a), {}
        for j in range(c, v + 1):
            won = [e for e in book.won if e.closed <= j]
            for d in range(book.st[j - 1].closing + 1 if j else self.start, book.st[j].closing + 1 if j < v else f):
                out[d] = book.kept_out(j, d, won), book.kept_out(j, d, won, True)
        return out

"""),
("""            known = self.g(led, 56, 1) if here""","""            need = book.asks[v][c - 1] if book.cs else None                                    # PAY-204
            known = self.g(led, 56, 1) if here"""),
("""            least = self.least_of(a, c - 1, book)
            if known""","""            least = need[1] if need else self.least_of(a, c - 1, book)
            if known"""),
("""            self.bits(came[0], 49, 2)
            if here:""","""            least = need[2] if need else least
            self.bits(came[0], 49, 2)
            if here:"""),
("                least = min(least, self.least_of(a, v - 1, book))\n","                least = min(least, book.asks[v][v - 1][2] if need else self.least_of(a, v - 1, book))\n"),
("""                self.charge(a, led, v - 1, least)
                self.s(came""","""                self.charge(a, led, v - 1, least, book.tariff(v - 1, book.K[v]) if need else None)
                self.s(came"""),
("""    def charge(self, a, led, c, most):
""","""    def charge(self, a, led, c, most, fee=None):
"""),
("        fee = min(most, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'])\n","        fee = min(most, self.p['LATE_FEE_REPEAT' if again else 'LATE_FEE_FIRST'] if fee is None else fee)\n"),
# the book of an account
("""    def book(self, a):
        led, v""","""    def book(self, a, tested=None):
        \"\"\"tested: the cycle whose whole-balance test is being judged again.\"\"\"
        led, v"""),
("late = [x for h in self.paid(a) if self.g(h, 48, 1) == 2 and","late = [x for h in self.paid(a) if self.g(h, 48, 1) == 2 and h not in self.unread and not self.g(h, 49, 1) & 4 and"),
("return [(self.g(h, 4, 4), self.g(h, 58, 2), self.g(h, 54, 2))","return [(self.g(h, 4, 4), 0 if self.g(h, 49, 1) & 4 else self.g(h, 58, 2), self.g(h, 54, 2))"),
("            q = self.g(z, 56, 8)\n            st.append(","            q = next((self.g(h, self.SUMS[c - k], 4) for h in back_again for k in [self.g(h, 50, 2)] if k <= c < self.g(h, 54, 2)), self.g(z, 56, 8))\n            st.append("),
("""        st, rate = [], self.g(1 + a, 6, 2)
        for c in range(v):
""","""        st, rate = [], self.g(1 + a, 6, 2)
        slots = [h for h in self.paid(a) if self.g(h, 48, 1)]
        back_again = [h for h in slots if self.g(h, 48, 1) == 2 and h not in self.unread]
        for c in range(v):
"""),
("""        y = Year(self, a, self.start, rate, st, [z.flag for z in st] + [self.g(led, 57, 1) >> 1], self.file_of(a), backs)
""","""        base = in_time = None
        if any(self.g(h, 50, 2) < v for h in back_again) or tested:
            stands = [(self.g(h, 50, 2), self.g(h, 52, 2), self.g(h, 4, 4)) for h in slots if h not in back_again]
            moved = [(self.g(y, 50, 1), self.g(y, 56, 8)) for y in range(self.Y0 + a * self.Y + 1, self.Y0 + (a + 1) * self.Y) if self.g(y, 48, 1)] if self.R >= 14 else []
            base = [sum(self.g(self.statement_slot(a, h), 8, 8, True) for h in range(c + 1)) - sum(x for k, _, x in stands if k <= c) - sum(b.net for b in backs if b.cycle <= c < b.gone)
                    - sum(k.credited for k in self.file_of(a) if k.closed <= c) + sum(x for k, x in moved if k <= c) for c in range(v)]
            hit = {c for h in back_again for c in range(self.g(h, 50, 2), self.g(h, 54, 2))} | {tested}
            in_time = {c: sum(x for k, day, x in stands if k == c and day <= st[c - 1].due) for c in hit if c and c <= v}
        y = Year(self, a, self.start, rate, st, [z.flag for z in st] + [self.g(led, 57, 1) >> 1], self.file_of(a), backs, False, base, in_time)
"""),
# claims and verdicts write into HISTORY
("""        before = self.book(a) if wrong else None
        self.put(z, state=state""","""        before = self.book(a) if wrong else None
        v = self.g(led, 24, 2)
        late = wrong and self.R >= 15 and v and self.g(self.statement_slot(a, v - 1), 32, 4) <= counted_to
        was = self.short(a, v - 1) if late else 0
        self.put(z, state=state"""),
("""            self.correct(a, z, before, counted_to, True)
""","""            self.correct(a, z, before, counted_to, True)
            if late:                                        # PAY-206
                self.less(a, v - 1, was - self.short(a, v - 1))

    def short(self, a, c):
        \"\"\"What is missing on statement c of a disputed account at its due day, also below 0: PAY-205.\"\"\"
        book, file, v = self.book(a), self.file_of(a), c + 1
        there = [k for k in file if k.g <= c or k.reason == 4]
        paid = self.g(self.ledger_slot(a), 48, 8, True) - sum(x for x, _, _ in self.bounced(a, v))
        return book.asks[v][c][3] - paid - sum(k.credited for k in file if k.reason == 4 and k.g == v) - self.idle(book, book.st[c].due, there, lambda item: book.charged(c, item), i=c)
"""),
("""        old, new, total = b0.marks(v), b1.marks(v), self.g(led, 40, 8)
""","""        if self.R >= 15:                                    # PAY-199, -200
            earlier, due = [e for e in b1.won if not ended or e is not mine], b1.st[v - 1].due if v else 0
            for q in range(b1.st[v - 1].closing + 1 if v else self.start, counted_to + 1):
                x, y = (b1.kept_out(v, q, earlier, own) - b1.kept_out(v, q, b1.won, own) for own in (False, True))
                self.shift(a, q, x - sum(costs) - sum(fees[:-1]) - (fees[-1] if v and q > due else 0), y)
        old, new, total = b0.marks(v), b1.marks(v), self.g(led, 40, 8)
"""),
("""        if any(self.g(h, 48, 1) == 2 for h in self.paid(a)):
            raise Undecided
        book, file, v = self.book(a), self.file_of(a), c + 1
""","""        book, file, v = self.book(a), self.file_of(a), c + 1
        if self.R >= 15:
            self.less(a, c, self.bill(a, c)[0] - self.short(a, c))                          # PAY-205
"""),
)
t=t.replace("""            bare = self.base[i] + sum(c.credited for c in self.cs if c.credited and c.closed <= i)
            bare -= sum(c.credited for c in self.cs if c.credited and c.closed <= i)
""","""            bare = self.base[i]
""")
i=t.index("        self.fresh, self.came, self.gone_from"); t=t[:i]+"        self.unread = set()\n"+t[i:]
open(W+T+'joined/joined_b.py','w').write(t)
