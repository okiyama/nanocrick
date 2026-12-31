"""Checks refunds-interest-examples.md: model A of version 9 with interest laid over it, as refunds-design.md section 11 asks.
This layer keeps its sums outside the table and is no model of version 9 as a whole: it has one rate, one account, nothing of
stand-in and no invariants."""
import os
import sys
import refunds_a as A
import refunds_examples as ex

FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../../../docs/intent/gym/card-year/rules/refunds-interest-examples.md')
RATE = 3_650
WRONG = {}                                                  # name -> True: a need of section 11 that is left out


class Model(A.Model):
    def __init__(self, **kw):
        super().__init__(**kw)
        self.sum, self.charged, self.failed, self.cut, self.fresh = 0, False, False, {}, []

    def tick(self, S):
        self.S, self.fresh, self.given = S, [], None
        return super().tick(S)

    def post_parts(self, s, led, now):
        self.fresh.append((s, s.clearing_amount - s.posted))
        super().post_parts(s, led, now)

    def kept(self, s, x, now):
        """Of the amount x that this step posted to s, what the refunds of the cycle have not given back. now: the refunds of the
        cycle that is open when the step begins, also on the days after a close in it."""
        back = sum(r.new_part for r in now if r.approval_slot and self.slot(r.approval_slot) is s)
        return x - max(0, back - (s.last_cycle_posted - x))

    def due_test(self, a, d):
        if a or not self.auth(a).status:
            return super().due_test(a, d)
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        now = [r for r in self.credited(a) if r.credited_cycle == v]
        if self.given is None:
            self.given = now
        u = 0 if self.S == (d + 1) * A.DAY_NS else sum(x if WRONG.get('fresh money') else self.kept(s, x, self.given) for s, x in self.fresh)
        new = 0 if WRONG.get('new parts') else sum(r.new_part for r in now)
        self.sum += max(0, led.posted_balance - u if self.charged else led.cycle_purchases - new - u)
        z = self.statement(a, v - 1) if 1 <= v <= self.C else None
        super().due_test(a, d)
        if z and z.due_day == d:
            left = max(0, z.new_balance - (0 if WRONG.get('left') else sum(r.refund_amount - r.new_part for r in now)))
            if led.cycle_payments < left:
                if not self.failed:
                    self.sum += (left - led.cycle_payments) * (z.due_day + 1 - z.cut_day)
                self.charged = self.fail = True

    def cycle_close(self, a, d, cut):
        led, v = self.ledger(a), self.ledger(a).cycles_closed
        if a:
            return super().cycle_close(a, d, cut)
        fee, q = led.cycle_late_fee, self.sum if self.charged else 0
        i = q * RATE // 3_650_000
        led.posted_balance += i
        super().cycle_close(a, d, cut)
        if led.cycles_closed == v:                          # no close on this day
            led.posted_balance -= i
            return
        z, b = self.statement(a, v), led.posted_balance
        z.minimum_due = 0 if b <= 0 else min(b, max(2_500, b // 100 + fee + i))
        fail = getattr(self, 'fail', False)
        self.cut[v] = (q, i, int(fail))
        self.sum, self.charged, self.failed, self.fail = 0, fail, fail, False


def example(sec):
    sec = sec.replace('with interest', '')
    par, evs, _ = ex.records(sec)
    m, err, count = Model(**{**par, 'LATE_FEE_FIRST': 0, 'LATE_FEE_REPEAT': 0}), [], 0
    for r, *_ in evs:
        m.push(r)
    rows = next(t for t in ex.tables(sec) if t[0][0] == 'Statement')[1:]
    assert len(rows) == m.C
    for c, row in enumerate(rows):
        z = m.statement(0, c)
        back = sum(r.refund_amount for r in m.credited(0) if r.credited_cycle == c)
        got = z.purchases, z.payments, back, m.cut[c][0], m.cut[c][1], z.new_balance, z.minimum_due, m.cut[c][2]
        want = tuple(map(ex.num, row[1:]))
        assert row[0] == f'S{c}' and len(want) == 8
        count += 8
        if got != want:
            err.append((c, 'model', got, 'example', want))
    return count, err


if __name__ == '__main__':
    secs = open(FILE, encoding='utf-8').read().split('\n## ')[1:]
    res = [(s.split(':')[0], *example(s)) for s in secs]
    for n, _, err in res:
        if err:
            print(n, err)
    ok = not any(e for *_, e in res) and sum(c for _, c, _ in res) == 208
    print(len(res), 'examples,', sum(c for _, c, _ in res), 'values,', sum(bool(e) for *_, e in res), 'wrong')
    for w in 'left', 'new parts', 'fresh money':
        WRONG[w] = True
        hit = [s.split(':')[0] for s in secs if example(s)[1]]
        WRONG.clear()
        print('left out:', w, '-> shown by', *hit)
        ok &= bool(hit)
    sys.exit(not ok)
