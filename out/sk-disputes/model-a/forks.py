"""The inputs of FORKS.md, run through the model."""
from scenario import *
O = ('2027-12-31 23:00', 'open', 0, 1000000, 1)
def go(title, ev, at, days=274, **k):
    r = Run(Params(DAYS=days, **k), [O] + ev); m = r.to(at); l = m.led(0)
    print(title); print('   disputes', [(q.state, q.credited, q.fee_credited, q.closed_cycle) for q in m.disputes(0) if q.state],
      'balance', l.posted_balance, 'past_due', l.past_due, 'fee', l.cycle_late_fee, 'G', [m.G(0, i) for i in range(l.cycles_closed)], 'req', [m.req(0, i) for i in range(l.cycles_closed)])
    return m
b = ('01-01 09:00', 'buy', 0, 0, 600000)
go('U2 late payment', [b, ('01-26 12:00', 'claim', 0, 0, 0, 600000), ('01-27 12:00', 'pay', 0, 2500), ('01-28 01:00', 'verdict', 0, 0, 1, 400000)], '01-29')
go('U2 without it', [b, ('01-26 12:00', 'claim', 0, 0, 0, 600000), ('01-28 01:00', 'verdict', 0, 0, 1, 400000)], '01-29')
go('U3 two fees, whole credit', [b, ('02-26 12:00', 'claim', 0, 0, 0, 600000), ('02-28 01:00', 'verdict', 0, 0, 1, 600000)], '02-29')
go('U3 the same claim, first fee only', [b, ('01-26 12:00', 'claim', 0, 0, 0, 600000), ('02-28 01:00', 'verdict', 0, 0, 1, 600000)], '02-29')
three = [('01-01 09:00', 'buy', 0, 0, 590000), ('01-01 10:00', 'buy', 0, 1, 8000), ('01-01 11:00', 'buy', 0, 2, 2000),
   ('01-26 12:00', 'claim', 0, 0, 0, 590000), ('01-26 13:00', 'claim', 0, 1, 1, 8000), ('01-28 01:00', 'verdict', 0, 0, 1, 590000)]
go('U4 fee credited twice over in req(1)', three, '02-10')
go('U4 pay 1500', three + [('02-10 01:00', 'pay', 0, 1500)], '02-25')
go('U5 denied before the due day', [b, ('01-10 12:00', 'claim', 0, 0, 0, 600000), ('01-12 01:00', 'verdict', 0, 0, 2, 1)], '01-25')
go('U6 payment after the ending', [b, ('01-26 12:00', 'claim', 0, 0, 0, 600000), ('01-28 01:00', 'verdict', 0, 0, 1, 400000), ('01-29 12:00', 'pay', 0, 2500)], '01-31')
