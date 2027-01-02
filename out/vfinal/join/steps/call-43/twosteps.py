"""Call 43, a case of my own about the condition of PAY-201: two payments that come back in two steps.  The first was credited before the
claim and met the test; the second was credited after the claim, late, and covers what a credit of the dispute left of the statement
(PAY-197), so that the first return does not turn the test.  The second return turns it, and the claim is older than that payment.
Played: both returns; both in one step; none of the two payments at all (the account to compare with); and the same on a copy of
model A without the condition (the rule before call 43)."""
from rh import *
import cured
base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000)]
P1, P2 = pay('20 Jan 10:10', 0, 30000), pay('27 Jan 10:10', 1, 15000)
mid = [claim('26 Jan 10:10', 0, 0, 30000, 1, 0), ('26 Jan 11:00',), verdict('28 Jan 10:10', 0, 15000), ('28 Jan 11:00',)]
B1, B2 = bounce('29 Jan 10:10', 0, 30000, '20 Jan 10:10'), bounce('30 Jan 10:10', 1, 15000, '27 Jan 10:10')
B2same = bounce('29 Jan 10:20', 1, 15000, '27 Jan 10:10')
tail = [('29 Jan 11:00',), ('30 Jan 11:00',), ('2 Feb 12:00',), ('25 Feb 12:00',), ('2 Mar 12:00',), ('2 Apr 12:00',)]
P = dict(R=15, F=1, D=1, DAYS=100, end='stop')
OLD = cured.make(('if (other or turned) and since <= r and DISPUTED', 'if (other or turned) and DISPUTED'))
for name, make in (('as the text has it', None), ('without the condition (model A alone; B is the built one)', OLD)):
    print('########', name)
    print('== the two payments come back in two steps'); go(base + [P1, P2] + mid + [B1, B2] + tail, make=make, **P)
    print('== both in one step'); go(base + [P1, P2] + mid + [B1, B2same] + tail, make=make, **P)
print('######## the account to which neither payment came'); go(base + mid + tail, **P)
