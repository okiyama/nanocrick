#!/usr/bin/env python3
"""Wrong programs that put money on the wrong one of two balances and keep every sum.  movers.py DIR [RANDOM_STREAMS]
Each is judged at every barrier by my judge and by the author's: from the table alone, and with the ingress."""
import sys, collections, struct, re
sys.dont_write_bytecode = True
from cardrules import *
from cardrules import va
from cardrules.records import *
import stated_rv as st, random_rv as rnd, theirs
DIR = sys.argv[1]; N = int(sys.argv[2]) if len(sys.argv) > 2 else 12
class Base(Model):
    what = ''
    def running(m, a): o = m.offer(a); return o if o.state == 1 else None
    def std(m, a): return m.ledger(a).posted_balance - m.offer(a).offer_balance
    def closing_next(m, a, day): return dom(day) == m.auth(a).cycle_day
class ToStandard(Base):
    "at the first payment of a cycle one cent more goes to the standard part"; d = -1
    def _two(m, a, l, o, t, S):
        first = l.cycle_payments == 0 and l.payments_window; Model._two(m, a, l, o, t, S)
        if first and o.state == 1 and (o.offer_balance > 0 if m.d < 0 else m.std(a) > 0): m.shift(a, o)
    def shift(m, a, o): o.offer_balance += -m.d
class ToOffer(ToStandard):
    "at the first payment of a cycle one cent more goes to the offer part"; d = 1
class OneBarrier(Base):
    "one cent of a payment goes to the wrong balance and is put back by the next step"; back_at_cut = False
    def _two(m, a, l, o, t, S):
        w = m.__dict__.setdefault('moved', {})
        day = (S - 1) // DAY_NS
        if w.get(a) and (not m.back_at_cut or m.closing_next(a, day)): o.offer_balance += w.pop(a)
        first = l.payments_window; Model._two(m, a, l, o, t, S)
        if first and not w.get(a) and o.state == 1 and m.std(a) > 0 and not (m.back_at_cut and m.closing_next(a, day)): o.offer_balance += 1; w[a] = -1
class BackBeforeStatement(OneBarrier):
    "the same, put back in the step that cuts the statement"; back_at_cut = True
class WithinStep(Base):
    "one cent is on the wrong balance only while the step adds the day's balances"
    def _addition(m, a, d, S):
        o = m.running(a); on = o and m.std(a) > 0 and o.offer_balance > 0
        if on: o.offer_balance += 1
        Model._addition(m, a, d, S)
        if on: o.offer_balance -= 1
class StatementOnly(Base):
    "the statement shows one cent on the wrong part, the running balance is right"
    def _interest(m, a, s, l, t, c, d):
        r = Model._interest(m, a, s, l, t, c, d); w = m.offer_statement(a, c); o = m.offer(a)
        if w.status and w.offer_balance > 0 and o.state == 1: w.offer_balance -= 1; w.offer_paid += 1
        return r
class RunningOnly(Base):
    "the statement is right, the running balance gets one cent on the wrong part at the cut"
    def _interest(m, a, s, l, t, c, d):
        r = Model._interest(m, a, s, l, t, c, d); o = m.running(a)
        if o and o.offer_balance > 0: o.offer_balance -= 1
        return r
class AtCut(Base):
    "statement and running balance both get one cent on the wrong part at the cut"
    def _interest(m, a, s, l, t, c, d):
        r = Model._interest(m, a, s, l, t, c, d); w = m.offer_statement(a, c); o = m.offer(a)
        if w.status and w.offer_balance > 0 and o.state == 1: w.offer_balance -= 1; w.offer_paid += 1; o.offer_balance -= 1
        return r
class Surplus(Base):
    "one cent of what a payment has above the statement goes to the wrong new debit"
    def _two(m, a, l, o, t, S):
        parts = m.parts_of(a); P0 = l.cycle_payments; P1 = P0 + l.payments_window; Model._two(m, a, l, o, t, S)
        if o.state == 1 and P1 > max(P0, parts[0] + parts[1]) and o.offer_balance > 0 and l.cycle_purchases > o.offer_purchases: o.offer_balance -= 1
class CreditToOffer(Base):
    "a credit is used by the offer's new debit first outside the last two cycles"
    def _two(m, a, l, o, t, S):
        ds, do = m.fresh; k = max(0, -(l.posted_balance - ds - do - o.offer_balance)); Model._two(m, a, l, o, t, S)
        if o.state == 1 and not t and ds and do and k: g = min(k, do) - max(0, k - ds); o.offer_balance -= max(0, min(g, o.offer_balance))
class Purchase(Base):
    "one cent of a purchase of the offer is kept as a standard debit"
    def _two(m, a, l, o, t, S):
        do = m.fresh[1]
        if do > 1: m.fresh = [m.fresh[0] + 1, do - 1]
        Model._two(m, a, l, o, t, S)
class LateFee(Base):
    "a late fee joins the offer balance"
    def _due_test(m, a, d):
        l = m.ledger(a); b = l.posted_balance; Model._due_test(m, a, d); o = m.running(a)
        if o and o.offer_balance > 0: o.offer_balance += l.posted_balance - b
class OfferInterest(Base):
    "the offer's interest joins the standard balance"
    def _interest(m, a, s, l, t, c, d):
        o = m.running(a); q = o.offer_interest_sum if o and o.grace else 0; r = Model._interest(m, a, s, l, t, c, d); i2 = q * m.offer(a).rate // 3650000; w = m.offer_statement(a, c)
        if o and m.offer(a).state == 1 and i2 and w.status and w.offer_balance >= i2: w.offer_balance -= i2; w.offer_paid += i2; m.offer(a).offer_balance -= i2
        return r
class LastDay(Base):
    "the last cent of a deferred offer is moved to the standard balance before the end is asked"
    def _interest(m, a, s, l, t, c, d):
        o = m.running(a)
        if o and o.offer_kind == 2 and d == o.end_day and o.offer_balance == 1: o.offer_balance = 0
        return Model._interest(m, a, s, l, t, c, d)
class Swap(Base):
    "in a cycle without a payment one cent changes sides on the day before the cut"
    def _two(m, a, l, o, t, S):
        Model._two(m, a, l, o, t, S)
        if o.state == 1 and not l.cycle_payments and m.closing_next(a, (S - 1) // DAY_NS) and o.offer_balance > 0: o.offer_balance -= 1
class TurnEarly(Base):
    "one cent of the excess follows the turned order one cycle too early"
    def _two(m, a, l, o, t, S):
        S0, O0, mi = m.parts_of(a); P0 = l.cycle_payments; P1 = P0 + l.payments_window; Model._two(m, a, l, o, t, S)
        if o.state == 1 and o.offer_kind == 2 and not t and P0 <= mi < P1 <= S0 and o.offer_balance > 0 and m._last_two(a, m._closing_after(a, (S - 1) // DAY_NS, 1) + 1): o.offer_balance -= 1
W = [c for c in list(globals().values()) if isinstance(c, type) and issubclass(c, Base) and c is not Base]
rc = theirs.load(DIR); inv = rc.inv
def judged(cls, p, recs, right):
    m = cls(RV, p); mine_t, mine_i, his_t, his_i = set(), set(), set(), set(); j = va.Judge(m); ck = Checker(); a = rc.new_a(theirs.names(p, 16) | {'OFFERS': 1}); h = inv.History(a); old = []; differs = False; k = 0; nob = True
    for r in recs:
        o = m.apply(r); j.record(m, r, o); h.feed(r, a.push(r))
        if r[22] == TICK:
            j.tick(m, struct.unpack_from('<Q', r, 8)[0]); differs |= bytes(m.table) != right[k]; k += 1
        elif o == 'checkpoint':
            nob &= bytes(m.table) == right[k - 1]
            for x in ck.check(m) | va.one_table(m): mine_t.add(x[0] if isinstance(x, tuple) else str(x).split()[0])
            for x in j.r.judge(m) | j.r.bits(m): mine_i.add(x[0])
            keep = {q: bytes(s.b) for q, s in a.slots.items()}; t = bytes(m.table); eg = a.egress; a.egress = list(m.egress)
            for q in range(a.slot_count): a.slot(q).b[:] = t[64 * q:64 * q + 64]
            his_t |= {v.split()[0] for v in inv.check(a, old[-2:], None)}; his_i |= {v.split()[0] for v in inv.check(a, [], h)}; old.append(inv.snap(a)); a.egress = eg
            for q, s in a.slots.items(): s.b[:] = keep.get(q, bytes(64))
            if differs and mine_t and mine_i and his_t and his_i: break
    return differs, mine_t, mine_i, his_t, his_i
if __name__ == '__main__':
    text = open(st.FILE).read(); runs = []
    for name, _, body in st.examples(text):
        if int(name[1:]) <= 29: p, recs = st.setup(re.search(r'^Run: (.*)$', body, re.M)[1], body); runs.append((name, p, recs))
    for s in range(N): p, recs, _ = rnd.make(70000 + s); runs.append((f'random {s}', p, recs))
    good = []
    for n, p, recs in runs:
        m = Model(RV, p); at = []
        for r in recs:
            m.apply(r)
            if r[22] == TICK: at.append(bytes(m.table))
        good.append(at)
    for cls in W:
        c = collections.Counter(); names = [set(), set(), set(), set()]; missed = []; t_only = []
        for (n, p, recs), right in zip(runs, good):
            d, *four = judged(cls, p, recs, right)
            if not d: continue
            c['differs'] += 1
            for i, x in enumerate(four): names[i] |= x; c[i] += bool(x)
            if not four[1] or not four[3]: missed.append(n)
            if not four[0] or not four[2]: t_only.append(n)
        print(f"{cls.__name__:20} {cls.__doc__}\n    shows on {c['differs']} of {len(runs)} | my judge: table alone {c[0]} {sorted(names[0])}, with ingress {c[1]} {sorted(names[1])} | the author's: table alone {c[2]} {sorted(names[2])}, with ingress {c[3]} {sorted(names[3])}\n    not seen with the ingress: {missed or 'none'}; not seen by a table alone: {t_only or 'none'}", flush=True)
