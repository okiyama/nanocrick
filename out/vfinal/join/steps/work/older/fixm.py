import sys
T='gym/card-year/third-model/'
import os; os.chdir(sys.argv[1])
def ed(f, pairs):
    p=T+f; s=open(p,encoding='utf-8').read()
    for a,b in pairs:
        n=s.count(a)
        if n!=1: print('ERR',f,n,repr(a[:90])); continue
        s=s.replace(a,b)
    open(p,'w',encoding='utf-8').write(s)
ed('disputes/disputes_refunds.py', [
("DISP-155 to DISP-165. It checks","DISP-155 to DISP-168. It checks"),
("F['REFUND'] = dict(legs","F['DISPUTE'].update(refunded=(36, 4, 0))\nF['REFUND'] = dict(legs"),
("def left_out(whole, credits, charged, rule='T2'):\n    \"\"\"H of DISP-141 with what was found wrong, and for each purchase not above what is still charged for it (DISP-139).\"\"\"",
 "def left_out(whole, credits, charged, rule='T2', lives=lambda d, x: x):\n    \"\"\"H of DISP-141 with what was found wrong, and for each purchase not above what is still charged for it (DISP-139);\n    lives(d, x): x of dispute d without what a refund has returned of it there (DISP-168).\"\"\""),
("        rest = {id(d): d.disputed - found(d) for d in w}\n        x = max(sum(found(d) + ","        won = {id(d): lives(d, found(d)) for d in some}\n        rest = {id(d): lives(d, d.disputed) - won[id(d)] for d in w}\n        x = max(sum(won[id(d)] + "),
("    def fresh_left(self,","""    def lives(self, i=None, day=None):                      # DISP-168, for statement i or a day, or for either
        def rest(d, x):
            there = d.refunded and any(self.m.START_DAY + d.opened_on <= r.credited_day
                                       and (day is not None and r.credited_day <= day or i is not None and (r.credited_cycle <= i or r.credited_cycle == i + 1 and not r.marks & AFTER_TEST))
                                       for r in self.named(d.approval_slot))
            return min(x, d.disputed - d.refunded) if there and 'T7' not in WRONG else x
        return rest

    def back(self, j, from_start, day):                     # the statement that a day of the sum of cycle j is charged for (DISP-075)
        return j - 1 if j and not from_start and day <= self.st[j - 1].due_day else None

    def fresh_left(self,"""),
("        if j and not from_start and day <= self.st[j - 1].due_day:\n            return self.charged(j - 1, app) + self.fresh_left(j, app, day)\n        return max(0, self.m.slot(app).posted - sum(",
 "        if self.back(j, from_start, day) is not None:\n            return self.charged(j - 1, app) + self.fresh_left(j, app, day)\n        q = self.m.slot(app)\n        return max(0, q.posted - (q.last_cycle_posted if q.last_cycle > j else 0) - sum("),
("[d for d in self.credits(t) if mine(d) and d.closed_cycle > i], charged).values())","[d for d in self.credits(t) if mine(d) and d.closed_cycle > i], charged,\n                            lives=self.lives(i)).values())"),
("lambda app: self.on_day(j, from_start, app, q, bool(only))).values())","lambda app: self.on_day(j, from_start, app, q, bool(only)),\n                                    lives=self.lives(None if only else self.back(j, from_start, q), q)).values())"),
("""                earlier = max(0, q.posted - now - sum(old_part(o) if o.credited_cycle == v else net(o) for o in before) - back[False])
                r.new_part = max(0, min(now - sum(o.new_part for o in before if o.credited_cycle == v) - back[True], net(r) - earlier))
""","""                old = max(0, q.posted - now - sum(old_part(o) if o.credited_cycle == v else net(o) for o in before) - back[False])
                new = max(0, now - sum(o.new_part for o in before if o.credited_cycle == v) - back[True])
                idle = {w: 0 if 'T8' in WRONG else sum(d.disputed - d.refunded for d in self.disputes(a) if d.approval_slot == app and d.state == OPENED and (d.shown_on == v) == w) for w in (False, True)}
                old_idle, new_idle = min(old, idle[False]), min(new, idle[True])     # DISP-165: what nobody disputes goes first
                free = new - new_idle
                r.new_part = min(free, max(0, net(r) - (old - old_idle))) + min(new_idle, max(0, net(r) - old - free))
"""),
("            r.state, r.credited_cycle, r.credited_day = 1, v, self.last_day\n","""            r.state, r.credited_cycle, r.credited_day = 1, v, self.last_day
            for d in self.disputes(a):                      # DISP-167
                if app and d.state == OPENED and d.approval_slot == app and 'T7' not in WRONG:
                    d.refunded = max(d.refunded, d.disputed - self.left(a, app))
"""),
("            x = min(x, self.left(a, d.approval_slot))\n","            x = min(x, self.left(a, d.approval_slot), d.disputed - d.refunded)\n"),
("    def aside(self, a, d, wanted, charged=None):","    def aside(self, a, d, wanted, charged=None, lives=None):"),
("lambda app: charged(app))\n        for app in r:","lambda app: charged(app), lives=lives or book.lives(None, d))\n        for app in r:"),
("lambda app: book.on_day(v, False, app, d, True), 'T5').values())","lambda app: book.on_day(v, False, app, d, True), 'T5', book.lives(None, d)).values())"),
("lambda e: e.shown_on <= i or e.reason == NOT_CREDITED, lambda app: book.charged(i, app)) \\","lambda e: e.shown_on <= i or e.reason == NOT_CREDITED, lambda app: book.charged(i, app), book.lives(i)) \\"),
])
ed('joined/joined_a.py', [
("""                e = q.posted - in_cycle - (T - taken - T_new) - sum(y for y, new in won if not new)
                r.new_part = max(0, min(in_cycle - T_new - sum(y for y, new in won if new), x - r.debit - max(0, e)))
""","""                off = x - r.debit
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
"""),
("        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS\n","""        r.state, r.credited_cycle, r.credited_day = 1, c, (self.S - 1) // DAY_NS
        if self.R >= 11 and r.approval_slot:                # DISP-167
            left = self.left(a, r.approval_slot)
            for d in self.disputes(a):
                if d.approval_slot == r.approval_slot and d.state == DISPUTED and d.disputed - left > d.refunded:
                    d.refunded = d.disputed - left
"""),
("- sum(e.disputed for e in others if e.state == DISPUTED and e.approval_slot == d.approval_slot)","- sum(e.disputed - e.refunded for e in others if e.state == DISPUTED and e.approval_slot == d.approval_slot)"),
("x = min(wrong, self.left(a, d.approval_slot)) if d.reason != NOT_CREDITED else wrong ","x = min(wrong, self.left(a, d.approval_slot), d.disputed - d.refunded) if d.reason != NOT_CREDITED else wrong "),
("    def set_aside(self, a, d, ds, most, below):","    def set_aside(self, a, d, ds, most, below, i=None):"),
("lambda app: most(book, app))\n","lambda app: most(book, app),\n                                        lives=book.lives(i, d if i is None else None))\n"),
])
ed('disputes/disputes_b.py', [("the 4 bytes from 36 on belong to nobody here","`refunded` stays 0 without refunds"),("disputed nth along net interest state","disputed nth along refunded interest state")])
ed('joined/joined_b.py', [
("def reached(whole, won, most):\n","def reached(whole, won, most, rest_of=lambda c: MAX):\n"),
("most(approval): the cap of a purchase that a refund names, or None.\"\"\"","most(approval): the cap of a purchase that a refund names, or None;\n    rest_of(case): the most that a refund has left of it, DISP-168.\"\"\""),
("        x = reach(*([c._replace(credited=found(c)) for c in cs] for cs in (w, rest)))\n","        x = reach(*([c._replace(credited=min(found(c), rest_of(c)), disputed=min(c.disputed, rest_of(c))) for c in cs] for cs in (w, rest)))\n"),
("    def charged(self, i, item):                             # DISP-162","""    def rest_of(self, c, i=None, d=-1):
        \"\"\"What a refund has left of a case, where such a refund has come off statement i or off the balance of day d.\"\"\"
        if c.refunded and any(b.item == c.item and b.day >= self.s0 + c.opened and (b.day <= d or i is not None and b.cycle + (b.mark & 4 > 0) <= i + 1 and (b.cycle <= i or not b.mark & 4))
                              for b in self.backs):
            return c.disputed - c.refunded
        return MAX

    def charged(self, i, item):                             # DISP-162"""),
("        return max(0, g(item, 56, 4) - sum(b.net for b in mine if b.day <= d))\n","        return max(0, self.posted(item, j) - sum(b.net for b in mine if b.day <= d))\n"),
("            key = sight, tuple(caps.values())\n","            z_of = j - 1 if j and not from_start and not self.alone and d <= self.st[j - 1].due else None\n            rests = {c: self.rest_of(c, z_of, d) for c in self.cs}\n            key = sight, tuple(caps.values()), tuple(rests.values())\n"),
("if there and id(c) in pair[1]], caps.get).values())","if there and id(c) in pair[1]], caps.get, rests.get).values())"),
("out = lambda mine: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], most).values())","out = lambda mine: sum(reached([c for c in now if mine(c)], [c for c in since if mine(c)], most, lambda c: self.rest_of(c, i)).values())"),
("- sum(e.disputed for e in others if e.item == c.item and e.state == 1)","- sum(e.disputed - e.refunded for e in others if e.item == c.item and e.state == 1)"),
("x = wrong if c.reason == 4 else min(wrong, self.remainder(a, c.item))","x = wrong if c.reason == 4 else min(wrong, self.remainder(a, c.item), c.disputed - c.refunded)"),
("    def idle(self, book, d, cs, most, beside=True):","    def idle(self, book, d, cs, most, beside=True, i=None):"),
("[c for c in cs if c.state in (2, 3, 5)], most)\n        for c in cs if beside","[c for c in cs if c.state in (2, 3, 5)], most, lambda c: book.rest_of(c, i, d if i is None else -1))\n        for c in cs if beside"),
("self.idle(book, d, there, lambda item: book.charged(c, item))","self.idle(book, d, there, lambda item: book.charged(c, item), i=c)"),
("            new = max(0, min(young, x - max(0, old)))\n","""            held = [[c.disputed - c.refunded for c in self.cases(a).values() if c.item == q and c.state == 1 and (c.g == self.g(led, 24, 2)) == k] for k in (False, True)]
            old, young = max(0, old), max(0, young)
            calm = max(0, old - sum(held[0]))               # old money that nobody disputes; then the new, then what is in dispute
            bold = max(0, young - sum(held[1]))
            new = min(young, max(0, min(x - calm, bold)) + max(0, x - old - bold))
"""),
("        self.s(z, 52, 8, (self.S - 1) // DAY | new << 32)\n","""        self.s(z, 52, 8, (self.S - 1) // DAY | new << 32)
        for k, c in (self.cases(a) if q and self.R >= 11 else {}).items():                 # DISP-167
            if c.item == q and c.state == 1:
                self.put(k, refunded=max(c.refunded, c.disputed - self.remainder(a, q)))
"""),
])
