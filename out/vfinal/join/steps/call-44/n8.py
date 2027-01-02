"""Call 44: the plant N8 (an open claim is judged again whenever it was opened) on the records of PB27, with the second claim of X cents."""
import sys
from rh import *
import ret44
N8 = ret44.variant(('if (other or turned) and since <= r and DISPUTED <= e.state', 'if (other or turned) and (since <= r or e.state == DISPUTED) and DISPUTED <= e.state'))
for x in map(int, sys.argv[1:] or ['10000']):
    rows = [opened(200000), buy('1 Jan 10:10', 0, 30000), pay('26 Jan 10:10', 0, 40000), buy('28 Jan 10:10', 1, 60000), claim('6 Feb 10:10', 0, 0, 30000, 1, 0),
            ('6 Feb 10:20', lambda k: k.claim(0, 1, 1, x, 28, 1)), ('6 Feb 11:00',), pay('25 Feb 10:10', 1, 100000), verdict('26 Feb 10:10', 0, 15000), ('26 Feb 11:00',),
            bounce('27 Feb 10:10', 1, 100000, '25 Feb 10:10'), ('27 Feb 11:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
    for name, make in (('as built', None), ('the plant in model A (B beside it is the built one)', N8)):
        print('####', x, name)
        go(rows, make=make, R=15, D=2, DAYS=100, end='stop')
