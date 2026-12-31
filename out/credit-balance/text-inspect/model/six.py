import sys; sys.dont_write_bytecode=True
from cardrules import *
import calendar
lo,hi=999,0; late=0
closes={}
def nextclose(d,cd):
    while dom(d)!=cd: d+=1
    return d
for d in range(epoch_day(2028,1,1),epoch_day(2032,1,1)):
    y,m,k=civil(d)
    for cd in range(1,29):
        e=d
        e=nextclose(e,cd)
        for _ in range(5): e=nextclose(e+1,cd)
        n=e-d+1; lo=min(lo,n); hi=max(hi,n)
        y2,m2=(y,m+6) if m<=6 else (y+1,m-6); same=epoch_day(y2,m2,1)+min(k,calendar.monthrange(y2,m2)[1])-1
        late+= e>same
print(lo,hi,'later than the same day six months on:',late)
