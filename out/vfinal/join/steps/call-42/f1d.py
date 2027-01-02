from f1 import *
print('#### plain: the payment of 2,000 in time, comes back on 5 Feb')
pl=[opened(100000),buy('1 Jan 10:10',0,2000),buy('10 Jan 10:10',1,10000),pay('20 Jan 10:10',0,2000),bounce('5 Feb 10:10',0,2000,'20 Jan 10:10'),('5 Feb 12:00',)]
for amt in (12292,12291,14292):
    go(pl+[pay('20 Feb 10:10',1,amt),('25 Feb 12:00',),('3 Mar 12:00',)],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,DAYS=70,end='stop')
