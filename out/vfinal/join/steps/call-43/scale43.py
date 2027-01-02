"""Call 43, what the named limits grow with, played on both models:
 - CD26 and CD27 with every amount times 20 (credit-balance-design.md section 17, item 11), with and without the refund that goes
 - the fee charged again on a cut statement (payments-design.md section 19, item 6, first row) with 500,000 bought on 2 March, and with 0"""
from rh import *
for f in (1, 20):
    for w in (1, 0):
        print('== CD26 times', f, 'with' if w else 'without the refund that goes')
        rows = [opened(90_000_000, 15, 0), ask('1 Jan 10:10', 0, 300000 * f), part('1 Jan 10:20', 0, 200000 * f, 0, 1), claim('2 Jan 10:10', 0, 0, 150000 * f, 1, 0), claim('2 Jan 10:20', 1, 0, 50000 * f, 1, 0, reason=1),
                refund('3 Jan 10:10', 0, 0, 100000 * f), verdict('5 Jan 12:10', 0, 150000 * f), verdict('5 Jan 12:20', 1, 50000 * f), part('6 Jan 09:10', 0, 100000 * f, 1, 0), ('7 Jan 00:00',)]
        if w:
            rows += [refund('5 Jan 10:10', 1, 0, 200000 * f), back('6 Jan 10:10', 1, 200000 * f)]
        go(rows, end='stop', R=14, F=2, D=2, DAYS=31)
        print('== CD27 times', f, 'with' if w else 'without the refund that goes')
        rows = [opened(90_000_000, 15, 0), ask('1 Jan 10:10', 0, 300000 * f), part('1 Jan 10:20', 0, 200000 * f, 0, 1), claim('3 Jan 10:10', 0, 0, 50000 * f, 1, 0), claim('1 Feb 10:10', 1, 0, 150000 * f, 1, 0, reason=1),
                refund('15 Mar 15:10', 1, 0, 50000 * f), part('19 Mar 10:10', 0, 100000 * f, 1, 0), verdict('20 Mar 10:10', 1, 150000 * f), ('21 Mar 00:00',)]
        if w:
            rows += [refund('15 Mar 14:10', 0, 0, 100000 * f), back('18 Mar 13:10', 0, 100000 * f)]
        go(rows, quiet=('15 Mar 12:30', '18 Mar 11:30'), end='stop', R=14, F=2, D=2, DAYS=100)
base = [opened(1_000_000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 10000), pay('25 Jan 10:10', 0, 2000), claim('26 Jan 10:10', 0, 0, 28000, 1, 0), verdict('27 Jan 10:10', 0, 28000)]
for more in (0, 500000):
    for paid in (12292, 14292):
        print('== the fee charged again; paid on 20 February', paid, '; bought on 2 March', more)
        go(base + [bounce('5 Feb 10:10', 0, 2000, '25 Jan 10:10'), ('5 Feb 12:00',), pay('20 Feb 10:10', 1, paid), ('25 Feb 12:00',), ('2 Mar 09:00',)] + ([buy('2 Mar 10:10', 2, more)] if more else []) + [('1 Apr 12:00',), ('2 Apr 12:00',)],
           R=15, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, DAYS=100, F=1, D=2, end='stop')
# the same, and what the statement of 1 March asks for is paid in full on 10 March: as built the 500,000 of 2 March bear interest all the same
for paid, owed in ((12292, 2273), (14292, 251)):
    print('== the fee charged again; paid on 20 February', paid, '; 500,000 bought on 2 March; the statement of 1 March paid in full on 10 March,', owed)
    go(base + [bounce('5 Feb 10:10', 0, 2000, '25 Jan 10:10'), pay('20 Feb 10:10', 1, paid), ('2 Mar 09:00',), buy('2 Mar 10:10', 2, 500000), pay('10 Mar 10:10', 2, owed), ('25 Mar 12:00',), ('1 Apr 12:00',), ('2 Apr 12:00',)],
       R=15, LATE_FEE_FIRST=3000, LATE_FEE_REPEAT=4100, DAYS=100, F=1, D=2, end='stop')
