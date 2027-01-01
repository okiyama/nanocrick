"""joined_a.py and joined_b.py with rules version 18.  usage: model.py CLONE"""
import sys
T=sys.argv[1]+'/gym/card-year/third-model/joined/'
def ed(f,*p):
    t=open(T+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    open(T+f,'w',encoding='utf-8').write(t)
ed('joined_a.py',('(1 to 17, 20, 21)','(1 to 18, 20, 21)'),("(*range(1, 18), 20, 21)","(*range(1, 19), 20, 21)"),
("request_limit=(40, 2, 0), cycle_requests=(42, 2, 0), limit_next=(44, 2, 0),\n","request_limit=(40, 2, 0), cycle_requests=(42, 2, 0), limit_next=(44, 2, 0), stated_day=(46, 2, 0),\n"),
("block_first=(28, 2, 0), payments_u48","block_first=(28, 2, 0), opening_day=(30, 2, 0), payments_u48"),
("            s.status, s.cycle_day, s.credit_limit, s.open_to_buy = 1, r[64], x, s.open_to_buy + x\n",
 "            s.status, s.cycle_day, s.credit_limit, s.open_to_buy = 1, r[64], x, s.open_to_buy + x\n            s.stated_day = u(r, 8, 8) // DAY_NS - self.START_DAY + 2 if self.R >= 18 else 0                              # OPEN-027\n"),
("        rules, self.added, self.fresh_money,","        self.find(S, w.last_settle_ns)\n        rules, self.added, self.fresh_money,"),
("    def pay_in(self, a, led, x):\n","""    def find(self, S, before):                              # OPEN-005
        for a in range(self.A if self.R >= 18 else 0):
            s, led = self.auth(a), self.ledger(a)
            if s.status == 1 and led.opening_day == 0:
                day = min((S - 1) // DAY_NS, max(self.START_DAY + s.stated_day - 2, before // DAY_NS))
                led.opening_day = day - self.START_DAY + 2

    def open_on(self, a, d):                                # OPEN-033: on a closed day; below version 18 on every one of the step
        return self.auth(a).status == 1 and (self.R < 18 or d >= self.opened(a))

    def opened(self, a): return self.START_DAY + self.ledger(a).opening_day - 2

    def pay_in(self, a, led, x):
"""),
("        balance, purchases = SHUT, 0\n        if self.auth(a).status == 1:\n","        balance, purchases = SHUT, 0\n        if self.open_on(a, d):\n"),
("        if s.status != 1 or s.cycle_day != date(d).day or c >= self.C:\n            return\n","        if s.status != 1 or s.cycle_day != date(d).day or c >= self.C or self.R >= 18 and d <= self.opened(a):              # OPEN-011, -012\n            return\n"))
ed('joined_b.py',("(1 <= R <= 17 or R in","(1 <= R <= 18 or R in"),('(1 to 17, 20, 21)','(1 to 18, 20, 21)'),
("                self.s(h, 24, 4, x)\n        elif kind == 2:","                self.s(h, 24, 4, x)\n                if R >= 18:\n                    self.s(h, 46, 2, self.numbered(le(r, 8, 8)))\n        elif kind == 2:"),
("    def account(self, a):\n","""    def numbered(self, ns):
        \"\"\"The number of the day of a time: 1 for the one before the first.\"\"\"
        return ns // DAY - self.start + 2

    def account(self, a):
"""),
("        self.days(a, h, led)\n        self.s(h, 8, 8,","""        # version 18: an account that no step has met yet takes part from the middle one of three days: that on
        # which the window begins, that which its message states and the last of the window; when the step is over it is entered under it
        three = self.numbered(self.g(0, 8, 8)), self.g(h, 46, 2), self.numbered(self.S - 1)
        self.met = (self.g(led, 30, 2) or sorted(three)[1]) if R >= 18 else 0
        self.days(a, h, led)
        if R >= 18 and self.g(h, 0, 1) and not self.g(led, 30, 2):
            self.s(led, 30, 2, sorted(three)[1])
        self.s(h, 8, 8,"""),
("            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8:\n","            if c < self.C and self.g(h, 0, 2) == 1 | calendar(d).day << 8 and d - self.start > self.met - 2:\n"),
("            if not is_open:\n                self.write_day(a, q, SHUT, 0)","            if not is_open or q - self.start < self.met - 2:\n                self.write_day(a, q, SHUT, 0)"))
