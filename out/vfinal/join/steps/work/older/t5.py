import sys,random
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join'); sys.path.insert(0,'.')
from t4 import run,M
A=M.A
_,h=run([(1,'buy',0,100_000),(1,'buy',1,50_000),(5,'claim',0,0,100_000,1,0),(10,'refund',0,0,100_000)],rate=7300,late=(2500,3500),days=100)
for d in (89,90,91,92): print('RD10',d,h[d]['bal'],h[d]['ds'],h[d]['sum'],h[d]['st'][-1])
multi='multi' in sys.argv
def chk(m):
    out=[]
    l=m.ledger(0); v=l.cycles_closed; b=m.Book(m,0); k=min(v,m.C)
    ds=[d for d in m.disputes(0) if 2<=d.state<=6]
    for t in range(k+1):
        f=sum(d.fee_credited for d in ds if d.closed_cycle<=t); w=sum(b.fee(i)-b.K(i,t) for i in range(min(t,k)))
        if f!=w: out.append(('DV4',t,f,w))
        f=sum(d.interest_credited for d in ds if d.closed_cycle<=t); w=sum(b.J(i,i)-b.J(i,t) for i in range(min(t,k)))
        if f!=w: out.append(('DV5',t,f,w))
    if bool(l.grace&1)!=b.mark(v-1,v) if v>1 and v<=m.C else 0: out.append('VI2')
    if l.posted_balance<-10**9: out.append('neg')
    return out
bad={}; n=0; tw=0
orig=M.Model.tick
for seed in range(int(sys.argv[1])):
    r=random.Random(seed); ev=[]; k=c=0
    for n_ in range(r.randint(1,3)):
        x=r.choice((3,10,50,60))*1000*r.randint(1,3); d0=r.choice((1,1,5,20,28,40)); parts=[(d0,x)]
        if multi and r.random()<.6:
            parts=[(d0,x//2),(d0+r.choice((10,33,40)),x-x//2)]
            ev.append((d0,'buy',n_,x//2,1)) ; ev.append((parts[1][0],'part',n_,x-x//2,1))
        else: ev.append((d0,'buy',n_,x))
        for p,(d,y) in enumerate(parts):
            if r.random()<.7:
                q=d+r.randint(1,45); sh=0 if d<=1 else 1 if d<=32 else 2 if d<=60 else 3
                ev.append((q,'claim',c,n_,r.choice((y,y,y//2)),d,sh,3,p))
                if r.random()<.8: ev.append((q+r.randint(0,60),'found',c,r.choice((1,1,1,2,3)),r.choice((y,y,y//3))))
                c+=1
        for _ in range(r.choice((0,1,1,2))):
            if k<8: ev.append((d0+r.randint(1,70),'refund',k,n_,r.choice((x,x//2,x//3,x+500)))); k+=1
    for _ in range(r.randint(0,4)): ev.append((r.randint(3,95),'pay',r.choice((2500,10000,40000,100000))))
    ev=[e for e in ev if e[0]<100]
    found=[]
    def tick(self,S):
        t=orig(self,S)
        if not found: found.extend(chk(self)[:2] and [((S-self.START_NS)//A.DAY_NS,chk(self)[:2])])
        return t
    M.Model.tick=tick
    try: m,h=run(ev,rate=7300,late=(2500,3500),days=100)
    except Exception as e: found=[repr(e)]
    M.Model.tick=orig; n+=1
    if found: bad[seed]=(found[0],ev)
print(n,'runs',len(bad),'bad')
for s in sorted(bad,key=lambda s:len(bad[s][1]))[:4]: print(s,bad[s][0]); print('  ',sorted(bad[s][1]))
