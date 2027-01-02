"""Call 45, part B: the smallest case I could make of the kind of seeds 4412815, 4413449 and 4432599.
JOINED set; through light.sh; run from this folder.      python3 small_case.py

A claim finds interest running, because its cycle began charged.  A credit given later in that cycle gives the statement before
its grace back, so the cycle no longer begins charged.  A payment that stood on the claim's day and had met the test of the
claim's cycle comes back after the due day: the test turns, PAY-201 judges again every claim of the cycle, and the claim, whose
day lies BEFORE the due day, is set aside because the cycle (with the credit) does not begin charged.  The claim itself found
interest running, with the payment and without it.

R = 15, cycle day 1, rate 3,650 (1,000 cent-days are 1 cent), no late fee, D = 2, a TICK every hour:
   1 Jan 10:10  30,000 bought (request 0): statement 0, due 24 January, not paid
  10 Jan 10:10  20,000 bought (request 1): statement 1
  30 Jan 10:10  claim 0: the 30,000 of request 0
   2 Feb 10:10  60,000 paid (payment 0)
   3 Feb 10:10  claim 1: the 20,000 of request 1          <- February began charged: SET_ASIDE 0
   5 Feb 10:10  claim 0 found wrong in full               <- statement 0 asks for nothing: February no longer begins charged
  26 Feb 10:10  payment 0 comes back                       <- the test of 24 February fails now
Played on R4.G.F (models A and B), on X.G.F, on W (as built), on the copy N of variant.py, and without the payment."""
import os
import sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.dirname(HERE)]
import hc45
from hc45 import opened, buy, claim, verdict, pay, bounce, go, m45
import variant

made = m45.make_a
m45.make_a = lambda a='W', g='', f=False: variant.make_n() if a == 'N' else made(a, g, f)

base = [opened(200000), buy('1 Jan 10:10', 0, 30000), buy('10 Jan 10:10', 1, 20000),
        claim('30 Jan 10:10', 0, 0, 30000, 1, 0), claim('3 Feb 10:10', 1, 1, 20000, 10, 1), ('3 Feb 11:30',),
        verdict('5 Feb 10:10', 0, 30000), ('5 Feb 11:30',), ('25 Feb 11:30',), ('26 Feb 11:30',), ('2 Mar 12:00',), ('24 Mar 12:00',), ('25 Mar 12:00',), ('2 Apr 12:00',)]
gone = [pay('2 Feb 10:10', 0, 60000), bounce('26 Feb 10:10', 0, 60000, '2 Feb 10:10')]

if __name__ == '__main__':
    print('without the payment (built model A and B):')
    go(base, a='W', D=2)
    for name, kw in (('R4.G.F', dict(a='R4', g='G', f=True)), ('X.G.F (model A alone)', dict(a='X', b='-', g='G', f=True)), ('W, as built', dict(a='W')),
                     ('N (variant.py; model A alone)', dict(a='N', b='-'))):
        print('with the payment,', name + ':')
        go(base + gone, D=2, **kw)
