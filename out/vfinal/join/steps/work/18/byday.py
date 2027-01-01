"""After step 18: PAY-213 and PAY-219, the excepted case as a value and judged.  usage: byday.py CLONE"""
import sys
W=sys.argv[1]
def ed(f,*p):
    t=open(W+'/'+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(W+'/'+f,'w',encoding='utf-8').write(t)
ed('gym/card-year/third-model/joined/joined_payouts.py',
('def without(n=200, first=0, R=15, fee=0):\n','''class ByDay(joined_a.Model):
    """The account that PAY-219 compares with: where the credit of a dispute leaves a closed day of the running cycle with a balance below 0,
    LEDGER.interest_sum is formed from the closed days, each of them at least 0, and not by DISP-092."""
    changed = 0

    def set_right(self, a, d, before, summed, new=None):
        super().set_right(a, d, before, summed, new)
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        days = [(q, getattr(s, 'balance%d' % k), getattr(s, 'purchases%d' % k)) for q in range(self.first_day(a), summed + 1) for s, k in [self.figure(a, q)]]
        if not led.grace or not any(joined_a.SHUT < owed < 0 for _, owed, _ in days):
            return
        z, began = self.statement(a, v - 1), led.grace & 1
        total = sum(max(0, owed) if began or q > z.due_day else bought for q, owed, bought in days if owed != joined_a.SHUT)
        if not began:
            unpaid = max(0, self.known(a, v - 1, 'missing'))
            total += unpaid * (z.due_day + 1 - z.cut_day) - self.lent(a, v - 1, z.due_day, unpaid)
        self.changed += led.interest_sum != max(0, total)
        led.interest_sum = max(0, total)


def without(n=200, first=0, R=15, fee=0):
'''),
("without those payments (PAY-213), on model A.\"\"\"","without those payments (PAY-213), on model A. Where a dispute's\n    credit left days below 0 the value is that of PAY-219, and the line names the run and what it costs.\"\"\""),
("    seen, wrong = collections.Counter(), []\n    for seed in range(first, first + n):\n        par, recs = drawn(seed, R, fee)\n        a, b, then = joined_a.Model(**par), joined_a.Model(**par), []",
 "    seen, wrong, by_day = collections.Counter(), [], []\n    for seed in range(first, first + n):\n        par, recs = drawn(seed, R, fee)\n        a, b, c, then = joined_a.Model(**par), joined_a.Model(**par), ByDay(**par), []"),
("same, i = max((y.returned_day for y in gone.values()), default=0), True, 0","same, days, i = max((y.returned_day for y in gone.values()), default=0), True, True, 0"),
("            b.push(x)\n            if x[22] == 0xFC:\n                same &=","            b.push(x)\n            c.push(x)\n            if x[22] == 0xFC:\n                days &= int.from_bytes(x[8:16], 'little') // DAY_NS <= later or look(c) == then[i]\n                same &="),
("'a credit left days in credit' if in_credit(b) else 'wrong')\n        seen[kind] += 1\n","'by the days (PAY-219)' if in_credit(b) and c.changed and days else 'wrong')\n        seen[kind] += 1\n        by_day += [(seed, a.ledger(0).posted_balance - b.ledger(0).posted_balance)] if kind.startswith('by the days') else []\n"),
("len(wrong)), *wrong[:9], dict(seen))\n    return not wrong\n\n\ndef runs","len(wrong)), *wrong[:9], dict(seen))\n    print('by the days (PAY-219): %d of %d runs; (run, cents more at the end):' % (len(by_day), n), *by_day)\n    return not wrong\n\n\ndef runs"))
P='docs/intent/gym/card-year/rules/'
t=open(W+'/'+P+'payments-specs.md',encoding='utf-8').read()
a="; but for an account on which the credit of a dispute left a closed day of its cycle with a `balance(d)` below 0, where `payments-design.md` §19 has the difference."
assert t.count(a)==1
t=t.replace(a,", unless `PAY-219` applies.")
i=t.index('PAY-213** '); i=t.index('\n',i)+1
t=t[:i]+"- [ ] **NC-GYM-CARD-RULES-PAY-219** — Where the run parameter `R` is 15 or higher, when a step that takes payments back from a disputed account is applied on which the credit of a dispute had left a closed day of the then running cycle with a `balance(d)` below 0, and at every later step, `LEDGER.posted_balance` (`i64` at byte 0), `LEDGER.interest_sum` (`i64` at byte 40) and `LEDGER.grace` (`u8` at byte 57) of the account shall equal those which the account without the returned payments would have if that credit had set its `LEDGER.interest_sum` to the sum formed from the closed days of the cycle, each day's `balance(d)` taken as at least 0, in the place of `DISP-092`, a late fee that was charged at a return owed there as `PAY-213` says.\n"+t[i:]
open(W+'/'+P+'payments-specs.md','w',encoding='utf-8').write(t)
t=open(W+'/'+P+'payments-design.md',encoding='utf-8').read()
i=t.index('5. Whether a payment that comes back keeps a favour that a dispute has given.'); j=t.index('\n',i)
t=t[:i]+"""5. Whether the credit of a dispute may take something off days that it does not concern (open, for the owner). `DISP-092` takes `amount × days` off the sum of the running cycle and stops at 0 for the whole sum, so days that the credit leaves below 0 take something off the others. §8.1 forms the sum from the days, and each of them stops at 0 by itself. **As built, a payment that comes back ends that favour: from then on the sum is the one formed from the days (`PAY-219`).** 100,000 bought on 1 January at 36.5%, nothing paid until 80,000 come on 10 February; 60,000 claimed on 5 February and found wrong on the 20th. The sum is 0 from then on. If 1,000 more were paid on 11 February and come back on the 25th, it is 329,920 cent-days, 329 cents more than without them. Nobody is charged more than a sum formed from the days; the account loses what the stop for the whole cycle gave it. Of 200 drawn runs with disputes and returns one is of this kind, with 92 cents.

   *The other way out:* from version 15 on `DISP-092` reads the days. Then both accounts pay the 329 cents, and the return changes nothing. Of 104 drawn endings of a dispute 4 have another sum then, by up to 117,110 cent-days, each against the cardholder. Not taken: it would change version 11 against the cardholder to make one rule even."""+t[j:]
open(W+'/'+P+'payments-design.md','w',encoding='utf-8').write(t)

ed('gym/card-year/third-model/joined/joined_payouts.py',("""those payments (PAY-213).  Counted apart are runs in which a credit left days in credit
                                            (payments-design.md section 19) and, with a FEE, those whose late fees differ""","""those payments (PAY-213), or where the credit of a dispute left days below 0 those of
                                            PAY-219; the second line names these runs.  Counted apart, and not judged, are runs in which
                                            a take-back or a claim has another answer and, with a FEE, those whose late fees differ"""))
ed(P+'payments-design.md',("| `NC-GYM-CARD-RULES-PAY-195` to `NC-GYM-CARD-RULES-PAY-214` |","| `NC-GYM-CARD-RULES-PAY-195` to `NC-GYM-CARD-RULES-PAY-214`, `NC-GYM-CARD-RULES-PAY-219` |"))
print('byday done')
