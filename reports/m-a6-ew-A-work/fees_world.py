# Model of the world `fees`, written from world-design.md and rules-design.md alone.
import datetime as D, sys
M=(1<<64)-1
def mix(z):
    z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M; z=((z^(z>>27))*0x94D049BB133111EB)&M; return z^(z>>31)
G=0x9E3779B97F4A7C15
def once(x): return mix((x+G)&M)
assert once(0)==0xE220A8397B1DCDAF
SEED=0x4341524459454152
R0=once(SEED)
class S:
    def __init__(s,*k):
        x=R0
        for v in k: x=once(x^v)
        s.x=x
    def below(s,n): s.x=(s.x+G)&M; return mix(s.x)%n
    def w(s,t):
        r=s.below(sum(t)); c=0
        for i,v in enumerate(t):
            c+=v
            if c>r: return i
E0=D.date(1970,1,1)
day=lambda y,m,d:(D.date(y,m,d)-E0).days
dom=lambda d:(E0+D.timedelta(d)).day
HW=[1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3]
CAT=[(30,500,20000),(22,800,12000),(12,1500,9000),(12,500,25000),(10,200,1000),(8,500,6000),(4,2000,150000),(2,8000,120000)]
LAG=[55,30,10,3,2]; MS=86400000
MER=[]
for m in range(500):
    s=S(4,m); c=s.w([x[0] for x in CAT]); MER.append((c,900*s.below(96)))
def attempts(a,sd,ed,rate,burst):
    out=[]; end=(ed+1)*MS
    def amount(k,j,m):
        b=S(6,a,k,j); mm=b.below(500); m=mm if m is None else m
        _,lo,hi=CAT[MER[m][0]]; w=hi-lo+1; x=b.below(w); y=b.below(w); return m,lo+min(x,y)
    for k in range(sd,ed+1):
        for j in range(24):
            s=S(5,a,k,j)
            if s.below(24000)<rate:
                h=s.w(HW); t=k*MS+h*3600000+s.below(3600000); m,x=amount(k,j,None)
                out.append((t,k,j,m,x))
        if burst:
            s=S(7,a,k)
            if s.below(1000)<burst:
                n=2+s.below(19); h=s.w(HW); t=k*MS+h*3600000+s.below(3600000); m=s.below(500)
                for i in range(n):
                    if i: t+=1000*(1+s.below(90))
                    if t<end: _,x=amount(k,24+i,m); out.append((t,k,24+i,m,x))
    return sorted(out)
if sys.argv[1:]==['slice']:
    n=sum(len(attempts(a,day(2028,1,1),day(2028,1,31),[300,1200,4000][S(3,a).w([60,30,10])],5)) for a in range(1000))
    print('slice requests',n,'manifest says 30131'); sys.exit()
SD,ED=day(2028,6,1),day(2029,5,31); FIRST,REP=2000,2900
PC=['full','minimum','part','short','late','stop','over']; PW=[4,4,1,1,1,2,1]
LEAD=[30,15,10,8,6,5,4,4,3,3,2,2,2]+[1]*9
def run(a,back=6,first=FIRST,rep=REP,skip=()):
    cd=1+S(2,a).below(28); rate=[50,200][S(3,a).w([1,1])]
    p=S(10,a); beh=PC[p.w(PW)]; stop=p.below(3)
    at=attempts(a,SD,ED,rate,0); ev={}
    for t,k,j,m,x in at:
        s=S(8,a,k,j)
        ct=t+1000*(1+s.below(600)) if s.below(1000)<20 else None
        if ct is None: ct=(t//MS+1+s.w(LAG))*MS+MER[m][1]*1000
        ev.setdefault(ct//MS+1,[0,0])[0]+=x      # posted by the TICK that ends day ct//MS
    bal=cp=pd=clf=0; st=[]
    e=cd+23 if cd<=5 else cd-5
    for T in range(SD+1,ED+2):
        q=ev.get(T,[0,0]); bal+=q[0]-q[1]; cp+=q[1]; d=T-1
        if st and st[-1]['due']==d and cp<st[-1]['min']:
            pd=1; v=len(st)
            amt=rep if any(z['fee'] for z in st[max(0,v-back):v]) else first
            clf=min(amt,st[-1]['min']); bal+=clf
        if dom(d)==cd:
            due=T+21
            while dom(due)!=e: due+=1
            mn=0 if bal<=0 else min(bal,99999999,max(2500,bal//100+clf))
            st.append(dict(close=d,due=due,bal=bal,min=mn,fee=clf,pay=cp,pd=pd)); cp=pd=clf=0
            if bal>0 and beh not in skip:
                s=S(11,a,d); x={'full':bal,'late':bal,'minimum':mn,'short':mn-1,'stop':bal if len(st)-1<stop else 0}.get(beh)
                if beh=='part': x=1+s.below(bal)
                if beh=='over': x=bal+1+s.below(20000)
                if x>0:
                    dd=due+1+s.below(10) if beh=='late' else due-s.w(LEAD)
                    if s.below(1000)<250:
                        n=d+1
                        while dom(n)!=cd: n+=1
                        t=[(due+1)*MS-1,(due+1)*MS,(n+1)*MS-1,(n+1)*MS][s.below(4)]
                    else: h=s.w(HW); t=dd*MS+h*3600000+s.below(3600000)
                    if t<(ED+1)*MS: ev.setdefault(t//MS+1,[0,0])[1]+=x
    return beh,len(at),st
def floor(res):
    F={}
    def hit(k,a,c): F.setdefault(k,[]).append((a,c))
    for a,(b,n,st) in enumerate(res):
        for c in range(1,len(st)):
            f=st[c]['fee']; pm=st[c-1]['min']; six=[z['fee'] for z in st[max(0,c-6):c]]
            if f==2000 and not any(six) and pm>2000: hit('first full',a,c)
            if 0<f<2000 and f==pm and not any(six): hit('first capped',a,c)
            if f==2900 and any(six) and pm>2900: hit('repeat full',a,c)
            if 2001<=f<=2899 and f==pm and any(six): hit('repeat capped',a,c)
            if c>=6 and f>2000 and st[c-6]['fee'] and not any(six[1:]): hit('six apart',a,c)
            if c>=7 and f==2000 and st[c-7]['fee'] and not any(six) and pm>2000: hit('seven apart',a,c)
            if f and st[c]['pay']==pm-1: hit('one cent short',a,c)
            if pm and not f and st[c]['pay']==pm: hit('MET exactly (no line)',a,c)
            if pm and f and st[c]['pay']>=pm: hit('paid in full but late (no line)',a,c)
        y=[(E0+D.timedelta(z['close'])).year for z in st if z['fee']]
        if 2028 in y and 2029 in y: hit('two years',a,0)
    return F
if __name__=='__main__':
    res=[run(a) for a in range(48)]
    print('max requests of an account',max(r[1] for r in res),'greatest minimum',max(z['min'] for r in res for z in r[2]),'greatest balance',max(z['bal'] for r in res for z in r[2]))
    from collections import Counter; print(Counter(r[0] for r in res))
    F=floor(res)
    for k in ['first full','first capped','repeat full','repeat capped','six apart','seven apart','one cent short','two years','MET exactly (no line)','paid in full but late (no line)']: print(k,len(F.get(k,[])),F.get(k,[])[:8])
    for g in PC:
        X=floor([run(a,skip=(g,)) for a in range(48)])
        miss=[k for k in ['first full','first capped','repeat full','repeat capped','six apart','seven apart','one cent short','two years','MET exactly (no line)'] if k not in X]
        print('no payments from',g,'-> situations gone:',miss)
    for back in (5,7):
        print('look back',back,'accounts whose statements differ',sum(run(a,back)[2]!=res[a][2] for a in range(48)))
