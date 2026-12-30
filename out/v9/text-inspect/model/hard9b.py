import hard9 as h
from hard9 import *
# order of refund and payment in one step; steps around the due day; missing TICKs; six statements in credit
def show(name, ev, **k):
    m = run('text', ev, **k); r = [(m.refund(0, j).new_part, m.refund(0, j).marks, m.refund(0, j).credited_cycle) for j in range(8) if m.refund(0, j).state]
    print(f'{name:58}', [(st(m, c)['bal'], st(m, c)['min'], st(m, c)['missed'], st(m, c)['fee']) for c in range(m.ledger(0).cycles_closed)], 'refunds', r)
B = ('buy', 1.4, 0, 60000)
show('refund then payment in one window', [B, ('ref', 10.41, 0, 58000, 0), ('pay', 10.42, 0, 2000)])
show('payment then refund in one window', [B, ('pay', 10.41, 0, 2000), ('ref', 10.42, 0, 58000, 0)])
show('refund in the last window of the due day', [B, ('ref', 24.99, 0, 60000, 0)])
show('refund at 00:00 after the due day', [B, ('ref', 25.0, 0, 60000, 0)])
show('refund on due day, TICK of 25 Jan missing (gap 23 to 27)', [B, ('ref', 24.4, 0, 60000, 0)], skip={24.5, 25, 25.5, 26, 26.5})
show('refund on 25 Jan, same gap (judged together)', [B, ('ref', 25.4, 0, 60000, 0)], skip={24.5, 25, 25.5, 26, 26.5})
show('payment on 25 Jan, same gap', [B, ('pay', 25.4, 0, 2500)], skip={24.5, 25, 25.5, 26, 26.5})
show('refund on 26 Jan, no gap', [B, ('ref', 26.4, 0, 60000, 0)])
show('two refunds in one step 0,1', [B, ('buy', 3.4, 1, 20000), ('ref', 10.4, 0, 30000, 0), ('ref', 10.4, 1, 28000, 0)])
show('two refunds, reversed arrival', [B, ('buy', 3.4, 1, 20000), ('ref', 10.4, 1, 30000, 0), ('ref', 10.4, 0, 28000, 0)])
O = [('buy', 1.4, 0, 12000, 0, 1), ('buy', 3.4, 0, 18000, 1, 0)]
show('H8 first parcel back', O + [('ref', 10.4, 0, 12000, 0)]); show('H9 second parcel back', O + [('ref', 10.4, 0, 18000, 0)])
show('order in two halves 150+150', O + [('ref', 10.4, 0, 15000, 0), ('ref', 11.4, 1, 15000, 0)])
show('order 100 then 200', O + [('ref', 10.4, 0, 10000, 0), ('ref', 11.4, 1, 20000, 0)])
show('order 301.00, one euro over', O + [('ref', 10.4, 0, 30100, 0)])
E1 = [('buy', 1.4, 0, 12000, 0, 1), ('buy', 1.4, 1, 60000), ('buy', 33.4, 0, 18000, 1, 0), ('pay', 10.4, 0, 72000)]
show('E paid long ago; new parcel 180 back in the next cycle', [('buy', 1.4, 0, 12000, 0, 1), ('pay', 10.4, 0, 12000), ('buy', 20.4, 1, 60000), ('buy', 35.4, 0, 18000, 1, 0), ('ref', 40.4, 0, 18000, 0)], days=100)
show('credit of 3,000.00 over six statements', [B, ('ref', 10.4, 0, 60000, 0), ('ref', 10.4, 1, 99999, None)], days=215)
show('credit, then a purchase that uses part of it', [B, ('ref', 10.4, 0, 60000, 0), ('ref', 10.4, 1, 99999, None), ('buy', 70.4, 2, 50000), ('buy', 100.4, 3, 70000)], days=215)
show('credit statement, then a purchase and its refund', [B, ('ref', 10.4, 0, 90000, 0), ('buy', 40.4, 2, 50000), ('ref', 45.4, 1, 50000, 2)], days=130)
