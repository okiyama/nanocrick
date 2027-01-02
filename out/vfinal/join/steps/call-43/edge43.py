"""Call 43: what would notice the plant N6 of plants43.py (the payment credited last says from when claims are judged again), which no
example and no drawn run notices: the case of twosteps.py with both payments coming back in one step.  python3 edge43.py"""
from rh import *
import cured
N6 = cured.make(('min(y.credited_cycle for y in back), min(y.credited_day for y in back)', 'min(y.credited_cycle for y in back), max(y.credited_day for y in back)'))
rows = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000), pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000),
        claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',), verdict('28 Jan 10:10', 0, 15000), ('28 Jan 11:00',),
        bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('29 Jan 10:20', 1, 15000, '27 Jan 10:10'), ('29 Jan 11:00',), ('2 Apr 12:00',)]
for name, make in (('as built', None), ('with the plant in model A (model B beside it is the built one)', N6)):
    print('==', name)
    go(rows, make=make, R=15, F=1, D=1, DAYS=100, end='stop')
