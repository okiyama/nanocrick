# §9.3 and HR-W1 as written, ISO 8583 side; python3 -I roundtrip.py
import datetime as d
def write(n,ts,approval,account,issuer):
    s,ns=divmod(ts,10**9); t=d.datetime.fromtimestamp(s,d.timezone.utc)
    return dict(de7=t.strftime('%m%d%H%M%S'),de11='%06d'%(n%10**6),de62='%020d%04d%09d'%(n,t.year,ns),de37='%012d'%approval,account=account)
def read(m,I):
    n=int(m['de62'][:20]); assert m['de11']=='%06d'%(n%10**6)
    t=d.datetime.strptime(m['de62'][20:24]+m['de7'],'%Y%m%d%H%M%S').replace(tzinfo=d.timezone.utc)
    return n,int(t.timestamp())*10**9+int(m['de62'][24:]),int(m['de37']),m['account'],1+m['account']%I
day=lambda *a:int(d.datetime(*a,tzinfo=d.timezone.utc).timestamp())*10**9
for r in [(999999,day(2028,2,29,23,59,59)+999999999,13504,41,2),(1000000,day(2028,2,29),13504,41,2),(1000007,day(2028,3,1),4294967294,0,1),(2**64-1,day(2144,1,1),1,0,1),(8,day(2028,1,1,9),13504,41,3)]:
    print(r,read(write(*r),4)==r)
