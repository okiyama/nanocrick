"""A purchase and its refund in one late step that also cuts a statement, in a charged cycle: what need 7 of refunds-design 11 gives when the new parts are looked up by the running cycle, and when by the cycle of the posting."""
import sys; sys.path.insert(0,'.')
import pair89 as P
SEC='''RI13: x

Run: `R = 9` with interest. `DAYS = 91`. No TICK after 1 Feb 12:00 and before 4 Feb 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 11, 60,000 | approved, emitted |
%s
| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
'''
two='| 3 Feb 12:20 | purchase: slot 12, 20,000 | approved, emitted |\n| 3 Feb 15:20 | `REFUND`: slot 19, 20,000 for slot 12 | dropped |\n'
class Q(P.Pair):
    def now(self, a): return [r for r in self.credited(a) if r.credited_cycle == self.ledger(a).cycles_closed]
    def fresh_left(self, a):
        t = 0
        for h, before in self.before.items():
            q = self.slot(h)
            if (h - self.P0) // self.N != a or q.posted == before: continue
            f = q.posted - before; back = sum(r.new_part for r in self.credited(a) if r.approval_slot == h and r.credited_cycle == q.last_cycle); t += f - max(0, back - (q.last_cycle_posted - f))
        return t
pair=P.Pair
for nm,cls,sec in (('without purchase and refund',pair,SEC%''),('by the running cycle (as refunds_interest.py)',pair,SEC%two),('by the cycle of the posting',Q,SEC%two)):
    P.Pair=cls; print(nm); [print('   S%d'%c,g) for c,g,w in P.work(sec)[1]]
