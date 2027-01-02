"""Call 44: the built cases of the search for a case in which the wider reading of PAY-201 is wrong (HAND.md, second section).
JOINED set; PYTHONPATH has the folder call-43 (rh.py).  python3 wrong44.py [CASE]
Each case: W (model A as built, with model B beside it: 'same' means equal tables), N (a copy of model A with the condition of call 43;
the model B beside it is the built one, so 'DIFFER' there shows where the two readings part), and the account without the payments."""
import sys
from rh import *
import ret44
base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000)]
tail = [('29 Jan 11:00',), ('30 Jan 11:00',), ('31 Jan 11:00',), ('2 Feb 12:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
P = dict(R=15, F=1, D=1, DAYS=100, end='stop')
won = [verdict('28 Jan 10:10', 0, 15000), ('28 Jan 11:00',)]
CASES = {
    'S1': (dict(quiet=('24 Jan 23:00', '25 Jan 11:00')),
           [claim('25 Jan 10:10', 0, 0, 30000, 1, 0), ('25 Jan 11:30',)] + won,
           [pay('20 Jan 10:10', 0, 30000), bounce('22 Jan 10:10', 0, 30000, '20 Jan 10:10'), pay('27 Jan 10:10', 1, 15000), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')]),
    'S1b': ({}, [claim('25 Jan 10:10', 0, 0, 30000, 1, 0), ('25 Jan 11:30',)] + won,
            [pay('20 Jan 10:10', 0, 30000), bounce('22 Jan 10:10', 0, 30000, '20 Jan 10:10'), pay('27 Jan 10:10', 1, 15000), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')]),
    'S3': ({}, [claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',)] + won,
           [pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000), bounce('29 Jan 10:10', 1, 15000, '27 Jan 10:10'), bounce('30 Jan 10:10', 0, 30000, '20 Jan 10:10')]),
    'S4': ({}, [claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',), verdict('28 Jan 10:10', 0, 30000, 2), ('28 Jan 11:00',)],
           [pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000), bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')]),
    'S5': ({}, [claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',)] + won,
           [pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 10000), pay('27 Jan 10:20', 2, 5000), bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'),
            bounce('30 Jan 10:10', 1, 10000, '27 Jan 10:10'), bounce('31 Jan 10:10', 2, 5000, '27 Jan 10:20')]),
}
for name in sys.argv[1:] or CASES:
    more, mid, pays = CASES[name]
    for what, make, rows in (('W, as built', None, base + mid + pays + tail), ('N, the condition of call 43 (model A alone)', ret44.N, base + mid + pays + tail),
                             ('without the payments', None, base + mid + tail)):
        print('########', name, what)
        go(rows, make=make, **P, **more)
