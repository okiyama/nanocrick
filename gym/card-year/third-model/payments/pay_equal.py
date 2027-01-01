"""The judge of the rule "a payment that comes back has repaid nothing" (VY9), beside the two models.

It plays a stream on a model of the version and, for each step that takes payments back, the same stream on version 8's model A
with those payments credited with 0, up to the next such step or to the end. Of version 8 nothing is changed but what the
comparison holds equal: late fees are added as they were charged, on the same day of the same step, and requests get the same
answers. After every step it compares, for each account, the balance, the running sum, the marks of grace and what stands on the
statements cut since. No code of a return is used here."""
import os
import sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'interest'))
import interest_a
from interest_a import u


class Without(interest_a.Model):
    """Version 8, told what each step credits, which fees it charges and what open-to-buy it leaves."""
    def __init__(self, credits, fees, room, **kw):
        super().__init__(R=8, **kw)
        self.credits, self.fees, self.room, self.i = credits, fees, room, -1

    def window(self, led):
        a = next(a for a in range(self.A) if self.ledger(a) is led)
        led.posted_balance += self.fees.get((self.i, a, None), 0)
        return self.credits.get((self.i, a), 0)

    def due_test(self, a, d):
        self.day(a, d)
        self.ledger(a).posted_balance += self.fees.get((self.i, a, d), 0)
        self.full_balance_test(a, d)

    def tick(self, S):
        effective = self.START_NS <= S <= self.END_NS and S > self.slot(0).last_settle_ns
        self.i += effective
        did = super().tick(S)
        if effective:
            for a in range(self.A):
                self.auth(a).open_to_buy = self.room[self.i][a]
        return did


def state(m, a):
    led = m.ledger(a)
    v = led.cycles_closed
    cut = ()
    if v:
        t = m.statement(a, v - 1)
        cut = t.new_balance, t.interest_sum, t.flags & 2
    return (v, led.posted_balance, led.interest_sum, led.grace), cut


def follow(m, recs):
    """Plays recs on m (a model A of the version). Of each effective step: the states, what it credited, returned and charged."""
    steps, credited, room = [], {}, []
    plain = []                                              # the records that are no payment and no return
    for r in recs:
        kind = u(r, 20, 2) if r[22] == 1 else 0
        effective = r[22] == 0xFC and not m.ended and m.host(r) == 0 and m.START_NS <= u(r, 8, 8) <= m.END_NS and u(r, 8, 8) > m.slot(0).last_settle_ns
        if kind not in (5, 20):
            plain.append(r)
        if effective:
            before = {(a, n): (y.state, y.fee_charged) for a in range(m.A) for n, y in m.places(a)}
            dues = [(m.ledger(a).cycles_closed, m.ledger(a).cycle_late_fee) for a in range(m.A)]
            m.fees_seen = []
        m.push(r)
        if effective:
            i, back, fees = len(steps), [], {}
            for a in range(m.A):
                for n, y in m.places(a):
                    was, fee = before[a, n]
                    if y.state and not was:
                        credited[a, n] = i, y.amount
                    if y.state == 2 and was != 2:
                        back.append((a, n))
                    if y.fee_charged != fee:
                        fees[i, a, None] = fees.get((i, a, None), 0) + y.fee_charged - fee
            for a, d, fee in m.fees_seen:
                fees[i, a, d] = fee
            steps.append(([state(m, a) for a in range(m.A)], back, fees, dues))
            room.append([m.auth(a).open_to_buy for a in range(m.A)])
    return steps, credited, room, plain


def compare(make, d, recs):
    """Every difference: (step, account, with the returned payments, without them), and how many states were compared."""
    m = make(d)
    watch(m)
    steps, credited, room, plain = follow(m, recs)
    fees = {k: x for _, _, f, _ in steps for k, x in f.items()}
    turns = [i for i, (_, back, _, _) in enumerate(steps) if back]
    gone, out, states = set(), [], 0
    par = {k: v for k, v in d.items() if k not in ('R', 'PLACES')}
    for i, until in zip(turns, turns[1:] + [len(steps)]):
        gone |= set(steps[i][1])
        credits = {}
        for (a, n), (at, x) in credited.items():
            if (a, n) not in gone:
                credits[at, a] = credits.get((at, a), 0) + x
        w = Without(credits, {k: x for k, x in fees.items() if k[0] < until}, room, **par)
        cut_at = [s[0] for s in steps[i][0]] if i else None
        for r in plain:
            did = w.push(r)
            if did == 'tick' and w.i >= i:
                for a in range(w.A):
                    (now, cut), (want, want_cut) = steps[w.i][0][a], state(w, a)
                    states += 1
                    old = steps[i - 1][0][a][0][0] if i else 0   # statements cut before the return stand as they were
                    if now != want or now[0] > old and cut != want_cut:
                        out.append((w.i, a, now, cut, want, want_cut))
            if w.i == until - 1 and did == 'tick':
                break
    return out, states, len(turns), len(gone), m


def watch(m):
    """Notes the late fees of due tests, as (account, day, amount)."""
    test = m.due_test
    m.fees_seen = []

    def due_test(a, d):
        led = m.ledger(a)
        was = led.cycle_late_fee
        test(a, d)
        if led.cycle_late_fee != was:
            m.fees_seen.append((a, d, led.cycle_late_fee - was))
    m.due_test = due_test
