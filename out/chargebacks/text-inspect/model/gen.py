"""gen.py N FIRST: own streams of version 23, aimed at the hard places, through my model, the author's two and the sums."""
import sys, random, collections; from three import *; from money import Shadow; from cardrules.v23 import Purchase, contestable
def build(seed):
    r=random.Random(77_000_000+seed); y=r.choice((21184,21184,20819,21184+r.randrange(366))); days=r.choice((50,65,80,100,130)); cyc=r.choice((1,1,1,5,6,15,23,28,r.randint(1,28)))
    ad=r.choice((30,30,30,7,1,14,45,50)); sd=r.choice((60,60,20,5)); lim=r.choice((99999999,99999999,120000,60000)); rate=r.choice((0,2499,7300,7300))
    p=Params(A=1,START_DAY=y,DAYS=days,N=5,I=2,RUN_TAG=5,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,HOLD_DAYS=r.choice((7,7,3,10)),D=6,H=r.choice((8,8,12,2)),SEND_DAYS=sd,ANSWER_DAYS=ad,TIP_PERCENT=r.choice((30,30,0,100)))
    m=Model(23,p); recs=[]; C=collections.Counter()
    def put(b):
        o=m.apply(b); recs.append(b)
        if b[22]==1: C['dead' if isinstance(o,tuple) else 'data']+=1
        return o
    put(account_open(p,0,y*DAY_NS,lim,cyc,rate=rate)); skip=set()
    if r.random()<.5:
        for _ in range(r.choice((1,1,2,3))):
            g=r.randrange(1,days); skip|=set(range(g,g+r.choice((1,1,2,3,8,20,35))))
    plan=collections.defaultdict(list)                               # day -> [(sec, f)]
    at=lambda d,s:(((y+d)*86400)+s)*10**9
    for n in range(r.choice((1,1,2,3,4))):
        d=r.choice((0,0,0,1,r.randrange(min(40,days-5)))); x=r.choice((60000,40000,1000,100000,r.randint(2,90000))); k=r.choice(('ok','none','none','declined','tip','tip1','late','final','overtaken','reversed','unpaid')); t=43200+n
        req=lambda dd,amt,iss=None: plan[dd].extend([(t,lambda T,n=n: auth_decide(p,0,n,T,amt,issuer=iss)),(t,lambda T,n=n: auth_record(p,0,n,T,amt,issuer=iss))])
        prt=lambda dd,amt,i,more: plan[dd].append((t+1,lambda T,n=n: part(p,0,n,T,amt,i,more)))
        if k=='ok': req(d,x); prt(d,x,0,0)
        elif k=='none': 
            if r.random()<.4 and x>3: prt(d,x//3,0,1); prt(min(days-1,d+r.choice((1,9,25,33))),x-x//3,1,0)
            else: prt(d,x,0,0)
        elif k=='declined': req(d,x,2); prt(d,x,0,0)
        elif k in('tip','tip1'): z=x+x*p.TIP_PERCENT//100+(k=='tip1'); req(d,x); prt(d,z,0,0)
        elif k=='late': req(d,x); dd=d+p.HOLD_DAYS+r.choice((-1,0,1,2,3,15,25)); prt(min(days-1,max(d,dd)),x,0,0)
        elif k=='final': req(d,3*x); prt(d,x,0,0); prt(min(days-1,d+r.choice((0,1,5,20))),x,1,1)
        elif k=='overtaken': req(d,3*x); prt(d,x,1,0); prt(min(days-1,d+r.choice((0,1,5,20))),x,0,1); prt(min(days-1,d+r.choice((3,22))),max(1,x//2),2,1)
        elif k=='reversed': req(d,x); prt(d,x,0,r.choice((0,1))); plan[min(days-1,d+r.choice((0,1,4,12)))].append((t+2,lambda T,n=n,z=r.choice((1,x//2+1,x)): reversal(p,0,n,T,z)))
        else: req(d,x)
    pay=[0]; kc=[0]; kx=[0]; pos={}; ans=[]; verd=[]; v0=r.random(); often=r.choice((.05,.15,.4))
    again=seed>=5000; WHY=(1,1,1,1,3) if again else (1,1,3); VV=(3,3,3,3,1,2) if again else (1,1,1,2,2,3); WAIT=(0,1,3,10) if again else (0,1,3,10,25,40,70)
    if again: often=.4
    for d in range(days):
        ev=[(s,f(at(d,s))) for s,f in plan[d]]; l=m.ledger(0); v=l.cycles_closed; T=at(d,60000)
        # payments that aim at what a statement asks for
        if v:
            z=m.statement(0,v-1); near=z.due_day-(y+d)
            if near in (0,1,-1,5) and r.random()<.35:
                b=Book(m,0); op=sum(x.amount for x in b.xs if x.is_open and x.reason==2); q=r.choice((z.new_balance,z.new_balance-op,b.B(v-1,v)-op,z.minimum_due,b.B(v-1,v)))-l.cycle_payments+r.choice((0,0,0,1,-1))
                if 1<=q<=99999999: ev.append((50000,payment(p,0,pay[0],at(d,50000),q))); pay[0]+=1
        for n in range(p.N):
            q=m.approval(0,n); ap=p.approval(0,n)
            if not q.posted: continue
            pos.setdefault(ap,[])
            while sum(x for x,_,_ in pos[ap])<q.posted: pos[ap].append((q.posted-sum(x for x,_,_ in pos[ap]),y+d-1,v))      # posting day as a stream without gaps has it
            P=Purchase(m,0,ap)
            if r.random()<often*.4 and kc[0]<p.D+1 and kc[0]<p.D:
                parts=[i for i in range(32) if q.parts>>i&1]; i=r.choice(parts); amt=r.choice((P.left or 1,q.posted,max(1,q.posted//2),max(1,q.posted//3)))
                g0=[c for c in range(v+1) if (c==0 or True)]; day0=r.choice(pos[ap])[1]; g=next((c for c in range(v) if day0<=m.statement(0,c).cut_day-1),v)
                ev.append((55000+n,claim(p,0,kc[0],at(d,55000+n),min(amt,99999999),r.choice(WHY),n,i,g,max(y,day0)))); j=kc[0]; kc[0]+=1
                if r.random()<.75: verd.append((d+r.choice(WAIT),j,r.choice(VV),r.choice((amt,amt,max(1,amt//2)))))
                if r.random()<.3 and kx[0]<p.H: ev.append((56000+n,order(p,0,kx[0],at(d,56000+n),r.choice((amt,max(1,amt//2))),n,1,j))); kx[0]+=1
            con=contestable(m,q); room=min(con-sum(x.amount for x in P.xs if x.reason==2),q.posted-sum(x.amount for x in P.xs))
            if r.random()<(often if room>0 else .01) and kx[0]<p.H:
                x=r.choice((room,room,room,room+1,room//2,room//3)) if room>0 else 100
                if x>0: ev.append((57000+n,order(p,0,kx[0],at(d,57000+n),x,n,2))); kx[0]+=1
        for j in range(p.D):
            s=m.dispute(0,j)
            if s.credited and s.reason!=4 and r.random()<often and kx[0]<p.H:
                P=Purchase(m,0,s.approval_slot); room=min(s.credited-sum(x.amount for x in P.xs if x.reason==1 and x.dispute_slot==p.dispute(0,j)),P.standing-P.held)
                x=r.choice((room,room,room+1,room//2))
                if x>0: ev.append((58000+j,order(p,0,kx[0],at(d,58000+j),x,s.approval_slot-p.approval(0,0),1,j))); kx[0]+=1
        for dd,j,vv,amt in verd:
            if dd==d: ev.append((60000+j,verdict(p,0,j,at(d,60000+j),amt,vv)))
        for k in range(p.H):
            x=m.chargeback(0,k)
            if x.state==1 and k not in ans and r.random()<.8: ans.append(k); w=x.answer_by+r.choice((0,0,1,-1,-r.randrange(p.ANSWER_DAYS+1))); plan[max(d,w)].append((r.choice((0,86399,61000)),lambda T,k=k,z=r.choice((x.amount,x.amount,max(1,x.amount//2),max(1,x.amount//3),x.amount+1,1)),n=(x.approval_slot-p.approval(0,0) if r.random()<.95 else r.randrange(p.N)): answer(p,0,k,T,min(z,99999999),n)))
        ev+= [(s,f(at(d,s))) for s,f in plan[d][len([e for e in plan[d]]):]]
        for s,b in sorted(ev,key=lambda e:e[0]): put(b)
        if d+1 not in skip or d+1==days: put(tick((y+d+1)*DAY_NS)); put(checkpoint((y+d+1)*DAY_NS,d+1))
    for k in range(p.H):
        x=m.chargeback(0,k); C[f'state {x.state}']+=x.legs&1; C['credited']+=x.credited>0; C['new part']+=x.new_part>0; C['after test']+=x.marks>>3&1; C['late answer']+=x.marks&1; C['left out 2+']+=x.left_of1>0; C['left out 3']+=x.left_of2>0
        if x.credited and any(m.dispute(0,j).approval_slot==x.approval_slot and m.dispute(0,j).state in range(1,7) for j in range(p.D)): C['exchange credit beside a dispute']+=1
    for j in range(p.D):
        s=m.dispute(0,j); C['ended above verdict']+=s.credited>0 and s.state in(2,3) and (s.verdict!=1 or s.credited>s.verdict_amount); C['taken up']+=s.marks>>1&1; C['lapsed']+=s.state==5
        C['withdrawn with a credit']+=s.verdict==3 and s.state in(2,3)
        for o in range(j):
            t=m.dispute(0,o); C['same claim opened after a withdrawal with a credit']+=t.verdict==3 and t.state in(2,3) and s.state in range(1,7) and (s.reason,s.approval_slot,s.part)==(t.reason,t.approval_slot,t.part)
            C['refused: nothing left']+=s.state==11 and t.verdict==3 and t.state==2
    return p,recs,C
if __name__=='__main__':
    N,F=int(sys.argv[1]),int(sys.argv[2]); T=collections.Counter(); df=[]; bad=[]; checks=0
    for seed in range(F,F+N):
        p,recs,C=build(seed); T+=C; T['streams']+=1; s=Shadow(); s1=[]
        def each(m,r):
            if r[22]==0xFC: s.step(m,seed)
        z=run(dic(p),recs,each=each)
        if z: df.append((seed,z)); print('DIFF',seed,str(z)[:300],flush=True)
        m=Model(23,p)
        for r in recs:
            m.apply(r)
            if r[22]==0xFF: m=resume(m)
        e=Model(23,p)
        for r in recs: e.apply(r)
        if bytes(m.table)!=bytes(e.table): df.append((seed,'restart')); print('RESTART',seed)
        if s.bad: bad.append((seed,s.bad[0])); print('SUM',seed,s.bad[0],flush=True)
        checks+=s.n; T+=collections.Counter(s.stat)
        if (seed-F)%20==19: print(seed-F+1,"streams",checks,"checks",flush=True)
    print(dict(T)); print(len(df),'differences',len(bad),'streams with a broken sum;',checks,'checks')
