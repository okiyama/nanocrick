import itertools, random
from model import M, DAY
from fuzz import run, check
start=21184*DAY
# LIFE-099: request (D,A), two parts, a reversal: all orders, each once or twice, TICKs between, incl. a gap across the expiry
legs=[('D',0,30000),('A',0,30000),('C',0,12000,0,1),('C',0,18000,1,0),('V',0,10000)]
res=set(); n=0
rng=random.Random(7)
for perm in itertools.permutations(range(5)):
    for dup in range(6):                      # which leg is repeated (5 = none)
        seq=[legs[i] for i in perm]
        if dup<5: seq.insert(rng.randrange(len(seq)+1),legs[dup])
        for mask in range(1<<len(seq)):       # a TICK after position i?
            if rng.random()>0.12: continue
            for gapday in (0,9):              # all inside one day, or spread so the term (1 day) runs out between legs
                ev=[('O',start-3600)]; t=start
                ev.append(('T',t))
                for i,l in enumerate(seq):
                    t+=600; ev.append((l[0],t)+l[1:])
                    if mask>>i&1:
                        t=((t//3600)+1)*3600 + (gapday*DAY//len(seq) if gapday else 0); ev.append(('T',t))
                t=((t//3600)+2)*3600; ev.append(('T',t))
                viol={}
                m=run(5,ev,30,1,viol,'perm'); a=m.ap[0]; n+=1
                assert not viol,(viol,ev)
                res.add((a.posted,a.ca,a.parts,a.rev))
print('LIFE-099 streams',n,'distinct (posted, clearing_amount, parts, reversed_amount):',res)
# LIFE-118: regular streams -> flags 0
bad=0; tot=0; ended=0
for it in range(4000):
    R=rng.choice([4,5]); hd=rng.choice([1,2]); days=10
    ev=[('O',start-3600)]; m=M(R,21184,days,4,hd); m.account_open(50000,28)
    S=start; plan={}
    viol=0
    while S<=start+days*DAY:
        m.tick(S)
        for a in m.ap: viol|=a.flags
        for n_ in range(4):
            a=m.ap[n_]; r=rng.random()
            if n_ not in plan and r<0.02 and n_==m.wn:
                x=rng.choice([5000,12000]); code=m.decide(n_,x)
                if code==1: m.record(n_,x,S+1); plan[n_]=dict(req=x,cleared=0,rev=0,part=0)
                else: plan[n_]=None
            elif plan.get(n_) and a.state in (0,1) and r<0.05:
                p=plan[n_]
                if R==5 and rng.random()<0.3:
                    nr=rng.randrange(1,p['req']+1)
                    if p['req']-max(nr,p['rev'])>=p['cleared']: p['rev']=max(nr,p['rev']); m.reversal(n_,nr,S+2)
                else:
                    room=p['req']-p['rev']-p['cleared']
                    if room>0 and p['part']<32:
                        x=rng.randrange(1,room+1); more=rng.randrange(2) if R==5 else 0
                        if R==4 and p['part']>0: continue
                        m.clearing(n_,x,S+3,p['part'] if R==5 else 0,more); p['cleared']+=x; p['part']+=1
                        if more==0: plan[n_]['done']=True
            
        S+=rng.choice([3600,7200,6*3600])
    tot+=1; bad+= viol!=0; ended+=sum(a.state in (2,4,5) for a in m.ap)
print('LIFE-118 regular streams',tot,'with a flag set',bad,'approvals ended',ended)
