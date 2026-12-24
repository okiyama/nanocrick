import datetime as dt
from model import *
best=(0,None);bc=(0,None)
E=lambda d:date(d)
for START in range(1,60001):
    a,b=date(START),date(START+3659)
    C=(b.year-a.year)*12+b.month-a.month+1
    if C>best[0]: best=(C,START,str(a),str(b))
    # closes of one account
    for cd in range(1,29):
        n=C-(1 if a.day>cd else 0)-(1 if b.day<cd else 0)
        if n>bc[0]: bc=(n,START,cd,str(a),str(b))
print('greatest C over DAYS=3660:',best); print('greatest closes of one account:',bc)
# next cycle day after the due day, every cycle day and month of 60 years; and statements that miss their test only when cut late
mn=99
for cd in range(1,29):
    for y in range(1970,2030):
        for mth in range(1,13):
            cl=ep(y,mth,cd)
            for late in range(1,40):
                cut=cl+late; e=cd+23 if cd<=5 else cd-5; u=cut+21
                while dom(u)!=e: u+=1
                nx=u+1
                while dom(nx)!=cd: nx+=1
                mn=min(mn,nx-u)
print('least days from a due day to the next cycle day:',mn)
print('sum of fees bound per year 12*65535 =',12*65535,'; posted upper extra =',best[0]*65535)
