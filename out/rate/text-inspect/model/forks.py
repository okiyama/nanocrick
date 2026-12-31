#!/usr/bin/env python3
"""The forks that decide money, on accounts of my own, with my model.  Rate 24.00%, late fees 3,000 and 4,100, cycle day 1, due day the 24th."""
import sys, re; sys.dont_write_bytecode = True
from cardrules import *
from cardrules.records import *
from cardrules.model import iso
import stated_rv as st
class NoCliff(Model):
    "accrued interest left out of the next minimum"
    def _interest(m, a, s, l, t, c, d):
        i = Model._interest(m, a, s, l, t, c, d); t.closing_day = d; o = m.offer_statement(a, c); m.i3 = m.interest_of(a, c, 2) if o.status else 0; return i - m.i3
class HighFirst(Model):
    "the minimum goes to the higher rate first"
    def divide(m, P, S, O, mi, turned): return Model.divide(m, P, S, O, 0, turned)
class Whole(Model):
    "purchases keep grace only when the whole statement is paid"
    def _full_test(m, a, l, z, v, d):
        SS, O, mi = m.parts_of(a); 
        if SS and l.cycle_payments < SS + O and m.offer(a).state == 1:
            got = m.divide(l.cycle_payments, SS, O, mi, m._last_two(a, d)); days = z.due_day + 1 - z.cut_day; un = SS - got[0]
            if not l.grace & 1: l.interest_sum += un * days
            l.grace |= 2; o = m.offer(a)
            if o.offer_kind == 1 and O > got[1]:
                if not o.grace & 1: o.offer_interest_sum += (O - got[1]) * days
                o.grace |= 2
        else: Model._full_test(m, a, l, z, v, d)
class DayOf(Model):
    "divided by the balances of the day of crediting"
    def _two(m, a, l, o, turned, S):
        ds, do = m.fresh; std = l.posted_balance - o.offer_balance - do; ofr = o.offer_balance + do; k = l.payments_window; P0 = l.cycle_payments; mi = m.parts_of(a)[2]
        ml = max(0, mi - P0); g = min(k, ml); x = min(g, ofr); ofr -= x; std -= g - x; e = k - g
        for w in ('OS' if turned else 'SO'):
            if w == 'O': y = min(e, ofr); ofr -= y
            else: y = min(e, max(0, std)); std -= y
            e -= y
        std -= e
        sv = m.fresh; Model._two(m, a, l, o, turned, S)
        if o.state == 1 and ofr >= 0: o.offer_balance = ofr
def run(cls, text):
    p, recs = st.setup(text, ''); m = cls(RV, p)
    for r in recs: assert not isinstance(m.apply(r), tuple)
    return m
def line(m, c0=1, c1=99):
    out = []; tot = fee = 0
    for c in range(m.ledger(0).cycles_closed):
        t, w = m.statement(0, c), m.offer_statement(0, c); i = [m.interest_of(0, c, k) for k in (0, 1, 2)]; tot += sum(i); fee += t.late_fee
        out.append(f"{iso(t.closing_day)[5:]}: std {t.new_balance - w.offer_balance}, offer {w.offer_balance}, interest {i}, fee {t.late_fee}, min {t.minimum_due}, {'NO_GRACE' if t.flags & 2 else ''}{' PAST_DUE' if t.flags & 1 else ''}")
    return tot, fee, out
def show(title, text, classes, full=False):
    print('\n##', title); print(text)
    for c in classes:
        tot, fee, out = line(run(c, text)); print(f"  {(c.__doc__ if c is not Model else 'the text')[:70]:72} interest {tot:6}  late fees {fee}")
        if full: [print('      ', x) for x in out]
Model.__doc__ = 'the text'
offer = 'Offer: {}, least 10,000, window 1, further 6, at 1 Jan 09:00.'
mth = ['Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep']
pays = lambda xs, day=20: ', '.join(f'{x:,} at {day} {mo} 12:00' for x, mo in zip(xs, mth) if x)
R = 'Run: rate 2,400, `DAYS = 275` (`C = 10`), `N = 12`, late fees 3,000 and 4,100. '
if __name__ == '__main__':
    show('1. a sofa: 45,000 deferred, 3,000 a month, never a purchase beside it', R + offer.format('deferred') + ' Purchases: 45,000 at 10 Jan 12:00. Payments: ' + pays([3000] * 8) + '.', (Model, NoCliff), True)
    show('2. the same with 6,400 a month: one cent too little on the last day', R + offer.format('deferred') + ' Purchases: 45,000 at 10 Jan 12:00. Payments: ' + pays([6400] * 6 + [6599, 2500]) + '.', (Model, NoCliff), True)
    buy = '; '.join(f'20,000 at 5 {m} 12:00' for m in ['Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug'])
    show('3. 100,000 promotional at 0, purchases of 20,000 a month in full with the minimum on top', R + offer.format('promotional at 0') + ' Purchases: 100,000 at 10 Jan 12:00; ' + buy.replace('20,000', '9,999') + '. Payments: ' + pays([2500] + [12499] * 7) + '.', (Model, Whole, HighFirst), True)
    show('4. the same, paying only the 9,999 of the purchases (it looks enough)', R + offer.format('promotional at 0') + ' Purchases: 100,000 at 10 Jan 12:00; ' + buy.replace('20,000', '9,999') + '. Payments: ' + pays([2500] + [9999] * 7) + '.', (Model, Whole, HighFirst))
    show('5. deferred 60,000; an offer purchase that posts in the last two cycles', R + offer.format('deferred') + ' Purchases: 60,000 at 10 Jan 12:00; 15,000 at 20 Jan 12:00, cleared 14 Jul 12:00; 20,000 at 5 Jun 12:00. Payments: ' + pays([5000] * 5 + [50000, 2500]) + '.', (Model, DayOf), True)
