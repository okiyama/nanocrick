U='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/gym/card-year/third-model/'
p=U+'joined/joined_b.py'
t=open(p,encoding='utf-8').read()
k=open(U+'approval-kinds/kinds_b.py',encoding='utf-8').read()
def sub(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a)
    t=t.replace(a,b)
sub('(1 to 10, 12, 17, 20, 21) and a changed year, written straight','(1 to 13, 17, 20, 21) and a changed year, written straight')
sub('''before the second.  A record of version 21''','''before the second.  From version 13 on the approvals of a purchase are taken together: two rows of amounts side by side, what the numbers
claim beyond their approval and what the open ones have left (purchase).  The kept book of disputes is that of ../disputes/disputes_b.py,
replayed level by level, with the refunds of version 9 laid into it here.  A record of version 21''')
sub("""sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'front-of-path'))
import evidence_b
""","""for _d in 'disputes', 'front-of-path':
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', _d))
import evidence_b
from disputes_b import IN_EFFECT, SLOT, Case, Kept, Line, least, money, out_of_balance, reach
""")
sub("ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100)","ENTRY_MAX_ONLINE=50_000, ENTRY_POINTS=100, D=8, ESTIMATE_DAYS=30, ESTIMATE_LIFE_DAYS=90)")
# helper: overlaps, Req, found, Year
i=k.index("class Req:"); j=k.index("class Card(")
sub("class Model:\n    def __init__",k[i:j].replace('"""One approval as the step sees it."""','"""One approval as a step of version 13 sees it."""')+'''def found(c):
    """What a case was found to be worth, whoever has returned it: DISP-160."""
    return {2: c.disputed, 3: min(c.found, c.disputed), 5: c.disputed}.get(c.state, 0)


Back = namedtuple('Back', 'cycle item net new day gross mark')  # a credited refund; net: what it takes off


def reached(whole, won, most):
    """`reach` with each case at what it was found to be worth; most(approval): the cap of a purchase that a refund names, or None."""
    lots = defaultdict(lambda: ([], []))
    for n, cs in enumerate((whole, won)):
        for c in cs:
            lots[c.item if c.reason != 4 else 0][n].append(c)
    out = {}
    for item, (w, g) in lots.items():
        cap = most(item) if item else None
        rest = [c for c in g if all(c is not e for e in w)]  # a case in both is one of `whole`
        x = reach(*([c._replace(credited=found(c)) for c in cs] for cs in (w, rest)))
        out[item] = x if cap is None else min(x, cap)
    return out


class Year(Kept):
    """The kept book beside refunds: DISP-139, -161 to -163.  alone: with the purchases of the running cycle only."""

    def __init__(self, card, a, s0, rate, st, flags, cs, backs, alone=False):
        super().__init__(card, s0, rate, st, flags, cs, [c for c in cs if c.state in (2, 3, 5)])
        self.a, self.backs, self.named, self.alone = a, backs, {b.item for b in backs if b.item}, alone
        self.taken = [sum(c.fee + c.interest for c in self.won if c.closed <= i) for i in range(len(st))]

    def of_cycle(self, v):
        return Year(self.card, self.a, self.s0, self.rate, self.st, self.flags, [c for c in self.cs if c.g == v and c.reason != 4], self.backs, True)

    def posted(self, item, upto):
        """What a purchase had posted when cycle `upto` ended."""
        return self.card.g(item, 56, 4) - (self.card.g(item, 32, 4) if self.card.g(item, 51, 1) > upto else 0)

    def returned(self, i, item=None):                       # DISP-161
        return sum(b.net - b.new for b in self.backs if b.cycle == i + 1 and not b.mark & 4 and item in (None, b.item))

    def charged(self, i, item):                             # DISP-162 without its term for disputes
        if item in self.named:
            return max(0, self.posted(item, i) - sum(b.net for b in self.backs if b.item == item and b.cycle <= i) - self.returned(i, item))

    def most(self, j, from_start, d, item):                 # DISP-163
        if item not in self.named:
            return None
        g, mine = self.card.g, [b for b in self.backs if b.item == item]
        here = g(item, 32, 4) if g(item, 51, 1) == j else g(item, 56, 4) if g(item, 51, 1) > j else 0
        here -= sum(b.new for b in mine if b.cycle == j and b.day <= d)
        if self.alone:
            return here
        if j and not from_start and d <= self.st[j - 1].due:
            return self.charged(j - 1, item) + here
        return max(0, g(item, 56, 4) - sum(b.net for b in mine if b.day <= d))

    def lifted(self, j, from_start, last, was, now, fees, costs):
        z = self.st[j - 1] if j else None
        begin = (z.closing + 1 if from_start else z.cut) if z else self.s0
        total = max(0, last + 1 - begin) * (sum(costs) + sum(fees[:j - 1] if j else [])) + (max(0, last - z.due) * fees[j - 1] if j else 0)
        was, now = ([{id(c) for c in part} for part in pair] for pair in (was, now))
        known = {}
        for d in range(begin, last + 1) if was != now else ():
            sight = tuple(self.balance_of(c, j, from_start, d) for c in self.cs)
            caps = {item: self.most(j, from_start, d, item) for item in self.named}
            key = sight, tuple(caps.values())
            if key not in known:
                left = lambda pair: sum(reached([c for c, (there, idle) in zip(self.cs, sight) if idle or there and id(c) in pair[0]],
                                                [c for c, (there, _) in zip(self.cs, sight) if there and id(c) in pair[1]], caps.get).values())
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

        def most(item):
            cap = self.charged(i, item)
            return None if cap is None else max(0, cap - sum(c.credited for c in self.cs if c.item == item and c.reason != 4 and c.state in (2, 3, 5) and c.closed <= i))
        out = lambda mine: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], most).values())
        bare = z.nb + self.taken[i] - sum(self.st[h].fee for h in range(i)) - sum(self.st[h].cost for h in range(i + 1)) - self.returned(i)
        owed = bare + sum(K[:i]) + sum(J[:i + 1]) - sum(c.credited for c in since if c.g <= i)
        asked = bare + sum(fees) + sum(costs) - out(lambda c: c.g <= i)
        missing = out(lambda c: c.reason == 4 and c.g == i + 1)
        cap = max(0, min(asked, least(asked + self.returned(i), costs[i] + (fees[-1] if i else 0))))
        return asked - missing, cap - missing, cap, owed

    def tariff(self, i, K):
        return self.card.p['LATE_FEE_REPEAT' if any(K[max(0, i - 6):i]) else 'LATE_FEE_FIRST']


class Model:
    def __init__''')
sub("from collections import defaultdict\n","from collections import defaultdict, namedtuple\n")
sub("if R not in (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, 20, 21):","if not (1 <= R <= 13 or R in (17, 20, 21)):")
sub("        ok &= R < 9 or within(0, 65_535, 'F')\n","        ok &= R < 9 or within(0, 65_535, 'F')\n        ok &= R < 11 or within(0, 65_535, 'D')\n        ok &= R < 13 or within(1, 3_660, 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')\n")
sub("        self.F = p['F'] if R >= 9 else 0\n","        self.F, self.D = p['F'] if R >= 9 else 0, p['D'] if R >= 11 else 0\n")
sub("        self.slot_count = self.Q0 + self.A * self.F\n","        self.D0 = self.Q0 + self.A * self.F                 # the first DISPUTE slot\n        self.slot_count = self.D0 + self.A * self.D\n")
# form
sub("        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and 1 <= amount <= MAX):\n            return False\n",
"""        empty = R >= 13 and (kind == 7 or kind in (2, 3) and r[97] == 2)                # asks for nothing and is taken
        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and not empty <= amount - 1 < MAX - 1 + empty * 0 and False):
            pass
        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and (amount > 0 or empty) and amount <= MAX):
            return False
""")
sub("""        if not (r[44] and (self.start - 1) * DAY <= le(r, 8, 8) < self.stop * DAY and not empty <= amount - 1 < MAX - 1 + empty * 0 and False):
            pass
""","")
sub("        account, approval = le(r, 64, 4), le(r, 68, 4)\n        if not 1 <= account <= self.A:\n            return False\n","""        account, approval = le(r, 64, 4), le(r, 68, 4)
        if not 1 <= account <= self.A:
            return False
        if kind in (9, 10):
            return R >= 11 and h >= self.D0 and account == 1 + (h - self.D0) // self.D and self.dispute_form(r, account - 1, kind)
""")
sub("            return not le(r, 86, 2) and zero_from(96) and self.front(r) in ('proven', 'claimed')\n","""            if R >= 13:
                extends, first = r[97] == 2, le(r, 98, 2)
                if r[97] > 2 or first and not extends or extends and approval - self.approval_slot(account - 1, 0) <= first:
                    return False
            return not le(r, 86, 2) and not r[96] and zero_from(97 if R < 13 else 100) and self.front(r) in ('proven', 'claimed')
""")
sub("    def front(self, r):\n",'''    def dispute_form(self, r, a, kind):
        if kind == 10:
            return not any(r[68:72]) and 1 <= r[72] <= 3 and not any(r[73:])
        item, reason, part, g = le(r, 68, 4), r[72], r[73], r[74]
        if r[75] or any(r[80:]) or g > self.C or not self.start <= le(r, 76, 4) < self.stop:
            return False
        return item == part == 0 if reason == 4 else reason in (1, 3) and part < 32 and self.approval_slot(a, 0) <= item < self.approval_slot(a + 1, 0)

    def front(self, r):
''')
sub("        elif kind == 3:\n            if not self.g(h, 0, 1) & 1:\n                self.bits(h, 0, 1)\n","""        elif kind == 3:
            if R >= 13 and r[97] == 2 and not self.g(h, 44, 2):
                self.s(h, 44, 2, 1 + le(r, 98, 2))
            if not self.g(h, 0, 1) & 1:
                self.bits(h, 0, 1 | (64 * r[97] + 64 * (r[97] == 2) if R >= 13 else 0))
""")
sub("        elif kind == 12:\n            self.credential(r, h, x)\n        else:","""        elif kind == 12:
            self.credential(r, h, x)
        elif kind in (9, 10):
            c = Case(*SLOT.unpack_from(self.t, 64 * h))
            bit = kind - 8
            said = dict(reason=r[72], part=r[73], item=le(r, 68, 4), claim=x, posted=le(r, 76, 4) - self.start, g=r[74]) if kind == 9 else dict(verdict=r[72], found=x)
            if not c.legs & bit:
                self.put(h, legs=c.legs | bit, **said, **{'claim_s' if kind == 9 else 'found_s': second})
            elif c._replace(**said) != c:
                self.put(h, legs=c.legs | 4 * bit)
        else:""")
sub("        return 1 if x + self.g(h, 28, 4) <= self.g(h, 8, 8, True) else 2","        return 1 if x == 0 or x + self.g(h, 28, 4) <= self.g(h, 8, 8, True) else 2")
sub("""        for q in range(self.approval_slot(a, 0), self.approval_slot(a + 1, 0)):
            if any(self.t[64 * q:64 * q + 64]):
                self.settle(h, led, q)
""","""        for q in range(self.approval_slot(a, 0), self.approval_slot(a + 1, 0)) if R < 13 else ():
            if any(self.t[64 * q:64 * q + 64]):
                self.settle(h, led, q)
        if R >= 13:
            self.purchases(a, h, led)
""")
sub("        self.add(led, 32, 6, -paid)\n","        recent = [z for z, c in self.cases(a).items() if found(c) and c.closed == self.g(led, 24, 2)] if paid and R >= 11 else []\n        book = recent and self.book(a)\n        self.add(led, 32, 6, -paid)\n")
sub("        self.add(led, 0, 8, -paid)\n        for k in range(self.F):","        self.add(led, 0, 8, -paid)\n        if recent:\n            self.correct(a, recent[0], book, self.first - 1)\n        for k in range(self.F):")
# posted factor
sub("""        if fresh:
            self.fresh[q] = fresh
            for o, n, d in (0, 8, fresh), (16, 8, fresh), (26, 2, 1):
                self.add(led, o, n, d)
            if R >= 9:
                c = self.g(led, 24, 2)
                self.s(q, 32, 4, fresh + self.g(q, 32, 4) * (self.g(q, 51, 1) == c))
                self.s(q, 51, 1, c)
""","""        if fresh:
            self.book_in(led, q, fresh)
""")
sub("    # -- refunds\n    def given_back(self, a):\n","""    def book_in(self, led, q, x):
        \"\"\"x more is posted to the approval q.\"\"\"
        self.fresh[q] = x
        for o, n, d in (0, 8, x), (16, 8, x), (26, 2, 1):
            self.add(led, o, n, d)
        if self.R >= 9:
            c = self.g(led, 24, 2)
            self.s(q, 32, 4, x + self.g(q, 32, 4) * (self.g(q, 51, 1) == c))
            self.s(q, 51, 1, c)

@@KINDS@@
    # -- refunds
    def given_back(self, a):
""")
# kinds account / purchase
i=k.index("    def born(self, q):"); body=k[i:].rstrip()+'\n'
body=body.replace('self.p.estimate_life_days','self.p["ESTIMATE_LIFE_DAYS"]').replace('self.p.estimate_days','self.p["ESTIMATE_DAYS"]').replace('self.p.hold_days','self.p["HOLD_DAYS"]').replace('"',"'").replace("'''",'"""').replace("* DAY","* 86_400").replace("DAY - 1","86_399").replace("// DAY","// 86_400").replace('TOP','MAX')
for a,b in [('PENDING','0'),('OPEN','1'),('CLEARED','2'),('DECLINED','3'),('EXPIRED','4'),('REVERSED','5'),('SERVED','6')]:
    pass
body=body.replace("if q.state == PENDING and q.legs & 1 and q.answer:\n                q.state, q.since, q.new = OPEN if q.answer == 1 else DECLINED, now, True",
 "if q.state == PENDING and q.legs & 1 and q.answer and (q.answer != 6 or q.legs & 4):\n                q.state, q.since, q.new = OPEN if q.answer in (1, 6) or q.answer == 12 and self.R >= 17 else DECLINED, now, True\n                q.use += q.asked * (q.state == OPEN)        # for the virtual card: nothing has moved by the confirmation")
assert "q.use" in body
body=body.replace("self.post_amount(led, q.claimed - q.posted)","self.book_in(led, q.h, q.claimed - q.posted)")
acc='''    # -- the approvals of a purchase together, from version 13 on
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

'''
t=t.replace("@@KINDS@@\n",acc+body+"\n")
t=t.replace("state answer flags hold posted since was new now got lost joined'","state answer flags hold posted since was new now got lost joined use'")
sub("LOW43 = (1 << 43) - 1\n","LOW43 = (1 << 43) - 1\nPENDING, OPEN, CLEARED, DECLINED, EXPIRED, REVERSED, SERVED = range(7)                  # APPROVAL.state\n")
# refunds
sub('''        """[(cycle, approval, amount, new part)] of the credited refunds of an account."""''','''        """[(cycle, approval, what it takes off, new part)] of the credited refunds of an account."""''')
sub("self.g(z, 8, 4), self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1)]","self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4)) for z in slots if self.g(z, 48, 1)]")
sub("""            old = posted - young                            # the two pots of the purchase
""","""            old = posted - young                            # the two pots of the purchase
            gross = x + sum(self.g(o, 8, 4) for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(o, 48, 1) and self.g(o, 4, 4) == q)
""")
sub("""            new = max(0, min(young, x - max(0, old)))
""","""            won = [c for c in self.cases(a).values() if c.item == q and c.credited]
            if won:                                         # the desk has paid a part of it already: what comes twice is taken back
                standing = sum(c.credited for c in won) - sum(self.g(o, 28, 4) for o in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(o, 48, 1) and self.g(o, 4, 4) == q)
                twice = max(0, min(standing, gross + standing - posted))
                self.s(z, 28, 4, twice)
                x -= twice
                old -= sum(c.credited for c in won if c.g < self.g(led, 24, 2))
                young -= sum(c.credited for c in won if c.g == self.g(led, 24, 2))
            new = max(0, min(young, x - max(0, old)))
""")
sub("            elif sum(amount for _, amount, _ in before) + x > posted:","            elif gross > posted:")
sub("    # -- the closed days of one account: from event to event\n",'''    # -- the dispute desk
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

    def book(self, a):
        led, v = self.ledger_slot(a), self.g(self.ledger_slot(a), 24, 2)
        st, rate = [], self.g(1 + a, 6, 2)
        for c in range(v):
            z, n = self.statement_slot(a, c), self.statement_slot(a, c + 1)
            fee, paid = (self.g(n, 42, 2), self.g(n, 48, 8, True)) if c + 1 < v else (self.g(led, 58, 2), self.g(led, 48, 8, True))
            q = self.g(z, 56, 8)
            st.append(Line(self.g(z, 16, 8, True), self.g(z, 24, 4), self.g(z, 28, 4), self.g(z, 32, 4), q, self.g(z, 41, 1) >> 1 & 1, fee, paid, q * rate // YEAR))
        backs = [Back(self.g(z, 50, 1), self.g(z, 4, 4), self.g(z, 8, 4) - self.g(z, 28, 4), self.g(z, 56, 4), self.g(z, 52, 4), self.g(z, 8, 4), self.g(z, 49, 1))
                 for z in range(self.Q0 + a * self.F, self.Q0 + (a + 1) * self.F) if self.g(z, 48, 1)]
        y = Year(self, a, self.start, rate, st, [z.flag for z in st] + [self.g(led, 57, 1) >> 1], self.file_of(a), backs)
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
        rest = c.claim if c.reason == 4 else self.remainder(a, c.item) - sum(e.disputed for e in others if e.item == c.item and e.state == 1)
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
        x = wrong if c.reason == 4 else min(wrong, self.remainder(a, c.item))
        before = self.book(a) if wrong else None
        self.put(z, state=state, closed=self.g(led, 24, 2), credited=x, day=day - self.start if wrong else self.moment(c.found_s) - self.start if state == 6 else 0)
        if wrong:
            self.add(led, 0, 8, -x)
            self.correct(a, z, before, counted_to, True)

    def correct(self, a, z, b0, counted_to, ended=False):
        """Gives back what the book of today no longer charges and that of before (b0) did, and sets the running cycle right."""
        led, b1, c = self.ledger_slot(a), self.book(a), self.cases(a)[z]
        v, mine = len(b1.st), next(e for e in b1.cs if e == c)
        fees, costs = ([p - q for p, q in zip(x[v], y[v])] for x, y in ((b0.K, b1.K), (b0.J, b1.J)))
        self.put(z, fee=c.fee + sum(fees), interest=c.interest + sum(costs))
        self.add(led, 0, 8, -sum(fees) - sum(costs))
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

    def idle(self, book, d, cs, most, beside=True):
        """What of the balance of day d is not charged because of the cases cs, beside what they have been credited."""
        v, due_of = len(book.st), lambda i: book.st[i].due
        out = reached([c for c in cs if out_of_balance(c, self.start, v, due_of, d)], [c for c in cs if c.state in (2, 3, 5)], most)
        for c in cs if beside else ():
            if c.credited:
                out[c.item if c.reason != 4 else 0] -= c.credited
        return sum(max(0, x) for x in out.values())

    # -- the closed days of one account: from event to event
''')
sub("""        for d in range(self.first, self.end):
            c = self.g(led, 24, 2)
""","""        if self.R >= 11:
            self.desk(a)
        for d in range(self.first, self.end):
            c = self.g(led, 24, 2)
""")
sub("                self.due(a, led, c - 1, d)\n","""                self.due(a, led, c - 1, d)
            for z, k in self.cases(a).items():
                if k.state == 1 and self.start + k.until == d:                          # nobody decided
                    self.run_to(a, d)
                    self.finish(a, z, 5, k.disputed, d, d)
""")
sub("""        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
""","""        if n < 1 or self.R < 8 or not self.g(h, 0, 1):
            return
        file = self.file_of(a)
        if file:                                            # day by day: what is set aside changes between events too
            book, v, charged = self.book(a), self.g(led, 24, 2), self.g(led, 57, 1)
            for q in range(d + 1 - n, d + 1):
                if charged:
                    owed = self.g(led, 0, 8, True) - self.idle(book, q, file, lambda item: book.most(v, True, q, item))
                else:
                    own = book.of_cycle(v)
                    owed = self.g(led, 16, 8, True) - sum(new for k, _, _, new in self.given_back(a) if k == v) \\
                        - self.idle(book, q, own.cs, lambda item: own.most(v, False, q, item), False)
                self.add(led, 40, 8, max(0, owed - self.unsettled * (self.S != (q + 1) * DAY)))
            return
""")
sub("        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True)\n        least, balance = self.g(z, 44, 4), self.g(z, 16, 8, True)\n","""        z, paid = self.statement_slot(a, c), self.g(led, 48, 8, True)
        if self.file_of(a):
            return self.disputed_due(a, led, c, d, paid)
        least, balance = self.g(z, 44, 4), self.g(z, 16, 8, True)
""")
sub("    def cycle_close(self, a, d, cut):\n        self.run_to(a, d)\n",'''    def disputed_due(self, a, led, c, d, paid):
        book, file, v = self.book(a), self.file_of(a), c + 1
        asked, need, cap, owed = book.asks[v][c]
        if paid < asked:
            if not self.g(led, 57, 1) & 1:
                there = [k for k in file if k.g <= c or k.reason == 4]
                unpaid = owed - paid - sum(k.credited for k in file if k.reason == 4 and k.g == v) - self.idle(book, d, there, lambda item: book.charged(c, item))
                self.add(led, 40, 8, max(0, unpaid) * (d + 1 - book.st[c].cut))
            self.bits(led, 57, 2)
        if paid < need:
            fee = min(cap, book.tariff(c, book.K[v]))
            self.s(led, 56, 1, 1)
            self.s(led, 58, 2, fee)
            self.add(led, 0, 8, fee)

    def cycle_close(self, a, d, cut):
        self.run_to(a, d)
''')
sub("        fee, count = self.g(led, 58, 2), self.g(led, 26, 2)\n","        fee, count, file = self.g(led, 58, 2), self.g(led, 26, 2), self.file_of(a)\n        kept = self.book(a).K[c] if file and c else []\n")
sub("max(2_500, balance // 100 + fee + i)))\n","max(2_500, balance // 100 + (kept[-1] if kept else fee) + i)))\n        if any(k.state == 1 for k in file):\n            self.bits(z, 41, 4)\n")
open(p,'w',encoding='utf-8').write(t)
t=open(p,encoding='utf-8').read()
sub("""        if R >= 20 and self.g(q, 1, 1) >= 128:
            self.back(h, use - left - claimed)
""","")
sub("        hold, posted, since = self.g(q, 52, 4), self.g(q, 56, 4), self.g(q, 60, 4)\n        last_part","        hold, posted, since = self.g(q, 52, 4), self.g(q, 56, 4), self.g(q, 60, 4)\n        last_part")
sub("fresh, use = claimed - posted, hold + posted","fresh = claimed - posted")
sub("                state, use = 1, asked                       # a confirmation moves nothing on a virtual card\n","                state = 1\n")
open(p,'w',encoding='utf-8').write(t)
