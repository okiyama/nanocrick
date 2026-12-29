# credit balances above $1 in the year set: balance per account from postings (export) and payments (ingress)
import struct,sys,collections,datetime
ing,exp,A,C,N=sys.argv[1],sys.argv[2],*map(int,sys.argv[3:6])
DAY=86400; START=21914*0+ (datetime.date(2028,1,1)-datetime.date(1970,1,1)).days
OPEN=(START-1)*DAY
e=open(exp,'rb').read(); n=1+A*(2+C+N); off=4096
print('slots',n,'header bytes',off)
ev=collections.defaultdict(list)
base=1+2*A+A*C
for a in range(A):
    for k in range(N):
        o=off+64*(base+a*N+k); posted,sett=struct.unpack_from('<II',e,o+56)
        if posted: ev[a].append((OPEN+sett,posted))
pay=0
d=open(ing,'rb').read()
for o in range(0,len(d)//128*128,128):
    cat,st=struct.unpack_from('<HB',d,o+20)
    if st==1 and cat==5:
        ts,=struct.unpack_from('<Q',d,o+8); dom,=struct.unpack_from('<I',d,o+16); v,=struct.unpack_from('<q',d,o+24)
        t=ts//10**9; t=(t//3600+1)*3600
        ev[dom-1-A].append((t,-v)); pay+=1
END=(datetime.date(2029,1,1)-datetime.date(1970,1,1)).days*DAY
bad=0; n1=0; longest=[]
for a in range(A):
    m=collections.defaultdict(int)
    for t,x in ev[a]: m[t]+=x
    b=0; s=None; any_=False
    for t in sorted(m):
        b+=m[t]
        if b<-100 and s is None: s=t; any_=True
        if b>=-100 and s is not None: longest.append((t-s,a,s,t)); s=None
    if s is not None: longest.append((END-s,a,s,END))
    n1+=any_
    led,=struct.unpack_from('<q',e,off+64*(1+A+a)); bad+= led!=b
longest.sort(reverse=True)
print('payments',pay,'accounts ever in credit above $1',n1,'ledger mismatches',bad)
for l,a,s,t in longest[:5]: print(a,round(l/DAY,2),datetime.datetime.fromtimestamp(s,datetime.timezone.utc),datetime.datetime.fromtimestamp(t,datetime.timezone.utc))
