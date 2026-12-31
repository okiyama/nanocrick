"""The twelve pair examples over version 8's own model A (cc/v8-text at 0b46ff5a) composed with version 9's model A; refunds enter version 8's rules only where refunds-design 11 says."""
import sys, os
sys.dont_write_bytecode = True
W9, W8 = sys.argv[1], sys.argv[2]
sys.path[:0] = [W9 + '/gym/card-year/third-model/refunds', W8 + '/gym/card-year/third-model/interest', W9 + '/gym/card-year/third-model/approval-parts']
import refunds_a as R, refunds_examples as ex, interest_a as I
DAY = R.DAY_NS
class Pair(I.Model, R.Model):
    need = {'left', 'new', 'raise', 'once'}
    def __init__(self, R=9, **kw): super(I.Model, self).__init__(R=9, **kw)       # version 9's constructor; version 8's rules run at R >= 8
    def tick(self, S): self.S, self.fresh = S, {}; self.before = {h: self.slot(h).posted for h in range(self.P0, self.P0 + self.A * self.N)}; return R.Model.tick(self, S)
    def push(self, rec): return R.Model.push(self, rec)
    def now(self, a): return [r for r in self.credited(a) if r.credited_cycle == self.ledger(a).cycles_closed]
    def day(self, a, d):
        led = self.ledger(a)
        if self.auth(a).status != 1: return
        late = 0 if self.S == (d + 1) * DAY else self.fresh_left(a)
        new = sum(r.new_part for r in self.now(a)) if 'new' in self.need else 0
        led.interest_sum += max(0, (led.posted_balance if led.grace else led.cycle_purchases - new) - late)
    def fresh_left(self, a):
        """What this step posted and no refund of the step has taken back: posting by posting, earlier postings of the cycle given back first."""
        if 'once' not in self.need: return self.fresh.get(id(self.ledger(a)), 0)
        t = 0
        for h, before in self.before.items():
            q = self.slot(h)
            if (h - self.P0) // self.N != a or q.posted == before: continue
            fresh = q.posted - before; earlier = q.last_cycle_posted - fresh; back = sum(r.new_part for r in self.now(a) if r.approval_slot == h)
            t += fresh if back <= earlier else fresh - (back - earlier)
        return t
    def due_test(self, a, d): self.day(a, d); R.Model.due_test(self, a, d); self.full_balance_test(a, d)
    def full_balance_test(self, a, d):
        led = self.ledger(a); v = led.cycles_closed
        if not 1 <= v <= self.C: return
        z = self.statement(a, v - 1); old = sum(r.refund_amount - r.new_part for r in self.now(a)) if 'left' in self.need else 0
        left = max(0, z.new_balance - old) if 'cap' not in self.need else z.new_balance - old
        if z.due_day != d or (z.new_balance <= led.cycle_payments if False else left <= led.cycle_payments): return
        if not led.grace & I.FROM_START: led.interest_sum += (left - led.cycle_payments) * (z.due_day + 1 - z.cut_day)
        led.grace |= I.NOT_IN_FULL
FILE = W9 + '/docs/intent/gym/card-year/rules/refunds-interest-examples.md'
def work(sec, need=None):
    sec = sec.replace('with interest', ''); par, evs, _ = ex.records(sec)
    m = Pair(**{k: v for k, v in {**par, 'LATE_FEE_FIRST': 0, 'LATE_FEE_REPEAT': 0}.items() if k != 'R'})
    if need is not None: m.need = need
    for r, *_ in evs:
        m.push(r)
        if m.auth(0).status and not m.auth(0).rate: m.auth(0).rate = 3650
    bad = []; n = 0
    for c, row in enumerate(next(t for t in ex.tables(sec) if t[0][0] == 'Statement')[1:]):
        z = m.statement(0, c); back = sum(r.refund_amount for r in m.credited(0) if r.credited_cycle == c)
        got = (z.purchases, z.payments, back, z.interest_sum, I.interest(z.interest_sum, 3650), z.new_balance, z.minimum_due, z.flags >> 1 & 1); want = tuple(map(ex.num, row[1:])); n += 8
        if got != want: bad.append((c, got, want))
    return n, bad
if __name__ == '__main__':
    for sec in open(FILE, encoding='utf-8').read().split('\n## ')[1:]:
        n, bad = work(sec); miss = [w for w in ('left', 'new', 'once') if work(sec, Pair.need - {w})[1]]
        print(sec.split(':')[0], n, 'values', 'differs ' + str(bad) if bad else 'equal', '; shows a program without:', miss)
