"""Seed 703099 of `joined_payouts.py without`, by hand amounts at 3,650: a claim that found interest running before the payment came is judged anew when the payment goes, and is then set aside.
Then the same with a condition added to PAY-201 in a copy of model A: a claim of a day before the payment was credited keeps what it found."""
from rh import *
import cured, joined_misread as jm, joined_payouts as jp, contextlib, io
CURE=cured.make(("if (other or turned) and DISPUTED","if (other or turned) and min(y.credited_day for y in back) <= r and DISPUTED"))
keep=joined_a.Model
def rows(w): return [opened(200000),buy('1 Jan 10:10',0,30000),pay('26 Jan 10:10',0,40000),buy('28 Jan 10:10',1,60000),claim('6 Feb 10:10',0,0,30000,1,0)]+([pay('25 Feb 10:10',1,100000)] if w else [])+[verdict('26 Feb 10:10',0,15000)]+([bounce('27 Feb 10:10',1,100000,'25 Feb 10:10')] if w else [])+[('6 Feb 12:00',),('26 Feb 12:00',),('27 Feb 12:00',),('1 Mar 23:30',),('2 Mar 12:00',),('2 Apr 12:00',)]
for what,w,m in (('with',1,keep),('without',0,keep),('with, and the condition',1,CURE)):
    joined_a.Model=m; print('=====',what); go(rows(w),end='stop',R=15,DAYS=100,F=1,D=2,N=4)
print('examples and cases with the condition:',jm.cases(lambda par:CURE(**par)))
class C2(CURE): pass
joined_a.Model=CURE
for f,n in ((703000,300),(700000,300)): jp.without(n,f,15)
