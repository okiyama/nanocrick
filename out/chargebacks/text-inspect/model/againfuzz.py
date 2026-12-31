"""Point 2: random streams in which a claim is withdrawn with a part credit and made again. againfuzz.py N"""
import random,sys,collections; from cases import *; from money import Shadow
T=collections.Counter()
for seed in range(int(sys.argv[1])):
    r=random.Random(9_000+seed); p=P0(DAYS=75,ANSWER_DAYS=r.choice((30,14,7))); A=60000; rate=r.choice((0,2499)); cyc=r.choice((1,1,5,15))
    o0=r.choice((60000,30000,20000)); c=r.randrange(2,12); a=c+r.randrange(1,9); w=a+r.randrange(1,16); g=w+r.randrange(0,20); e=g+r.randrange(1,20); g2=e+r.randrange(1,8)
    ev=[(0,43200,part(p,0,0,at(0),A,0,0)),(0,43201,part(p,0,1,at(0,43201),40000,0,0)),(1,43200,order(p,0,0,at(1),o0,0,2)),(c,43200,claim(p,0,0,at(c),r.choice((A,A,45000)),1,0,0,0,Y)),(a,50000,answer(p,0,0,at(a,50000),r.choice((1,o0//3,o0//2)),0)),
        (w,51000,verdict(p,0,0,at(w,51000),A,3)),(g,52000,claim(p,0,1,at(g,52000),r.choice((A,25000,5000)),1,0,0,0,Y)),(e,53000,verdict(p,0,1,at(e,53000),r.choice((A,10000)),r.choice((1,2,3,3)))),(g2,54000,claim(p,0,2,at(g2,54000),A,1,0,0,0,Y))]
    if o0<A: x=w+r.randrange(0,12); ev+=[(x,44000,order(p,0,1,at(x,44000),r.choice((30000,A-o0,10000)),0,2)),(x+3,44000,answer(p,0,1,at(x+3,44000),r.choice((1,5000)),0))]
    for k in range(r.choice((0,1,2))): d=r.randrange(5,70); ev.append((d,40000+k,payment(p,0,k,at(d,40000+k),r.choice((2500,10000,40000,45000,80000)))))
    ev=[x for x in ev if x[0]<74]; skip=set(range(z:=r.randrange(3,60),z+r.choice((2,5)))) if r.random()<.4 else set()
    recs=[account_open(p,0,Y*DAY_NS,99999999,cyc,rate=rate)]
    for d in range(75):
        recs+=[b for dd,_,b in sorted(ev,key=lambda e:e[:2]) if dd==d]
        if d+1 not in skip: recs+=[tick((Y+d+1)*DAY_NS),checkpoint((Y+d+1)*DAY_NS,d+1)]
    s=Shadow(); z=run(dic(p),recs,each=lambda m,q:s.step(m,seed) if q[22]==0xFC else None); m=Model(23,p)
    for q in recs: m.apply(q)
    D=[m.dispute(0,k) for k in range(3)]; P=Purchase(m,0,p.approval(0,0))
    T['streams']+=1; T['differ']+=z is not None; T['sums broken']+=len(s.bad); T['checks']+=s.n
    T['above posted']+=P.standing+P.in_dispute>A; T['given up and not credited or in dispute']+=P.given>P.standing+P.in_dispute
    T['withdrawn with a part credit, made again and opened']+=D[0].verdict==3 and D[0].state==3 and D[1].state in range(1,7)
    if D[0].verdict==3 and D[0].state==3: T['the second then: state %d verdict %d'%(D[1].state,D[1].verdict)]+=1
    if z or s.bad: print(seed,z,s.bad[:1])
print(dict(T))
