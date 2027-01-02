from f1 import *
print('#### fee of the return and the next statement')
for amt in (12291,12292,14291,14292):
    print('== disputed, paid',amt); go(base+[bounce('5 Feb 10:10',0,2000,B),('5 Feb 12:00',),pay('20 Feb 10:10',1,amt),('25 Feb 12:00',),('3 Mar 12:00',)],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,DAYS=70,end='stop')
