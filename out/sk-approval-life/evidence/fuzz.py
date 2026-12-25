import random, itertools, copy
from model import *
H=3600*10**9
def inv(m,clean,prev):
    T=m.HOLD*86400; D=((m.w['last'] or m.STARTN)//DAY)*DAY; sD=m.sec(D)
    for a in range(m.A):
        l,u=m.le[a],m.au[a]; aps=m.ap[a]
        assert l['holds']==sum(p['hold'] for p in aps)
        st=[z for z in m.st[a] if z]
        assert l['bal']==sum(p['posted'] for p in aps)-l['cpay']+l['clf']+sum(z['fee']-z['pay'] for z in st)
        if clean: assert u['otb']==u['limit']-l['bal']-l['holds']
        for n,p in enumerate(aps):
            s,f=p['state'],p['flags']; stands=max(0,p['req']-p['rev'])
            assert (p['hold']!=0)==(s==1)
            if s==1:
                assert p['legs']&1 and p['resp']==1 and f==0
                if m.R<5: assert p['hold']==p['req'] and p['posted']==0
                else:
                    assert p['hold']+p['posted']<=p['req']
                    if clean: assert p['hold']==p['req']-p['rev']-p['posted'] and not p['legs']&4
                assert sD-p['set_s']<T
            if m.R<5: assert p['posted'] in(0,p['clr'])
            else: assert p['posted']<=p['clr']
            if clean: assert p['posted']==p['clr'] if m.R>=5 else (p['posted']!=0)==bool(p['legs']&2)
            if s==0: assert p['posted']==0 and f==0
            if s==2: assert p['posted']
            if s==3: assert p['legs']&1 and p['resp'] not in(0,1) and (p['posted']!=0)==bool(f&1) and f in(0,1)
            if s==4: 
                assert p['legs']&1 and p['resp']==1 and not f&1
                if m.R==4: assert (p['posted']!=0)==bool(f&4)
            if s==5: assert m.R>=5 and p['legs']&17==17 and p['resp']==1 and not f&1 and (p['posted']!=0)==bool(f&4)
            if f&2: assert s in(2,4,5) and p['resp']==1 and not f&1 and p['posted']>stands
            if clean and s in(2,4,5) and not f&1: assert bool(f&2)==(p['posted']>stands)
            if f&4: assert p['posted'] and s in ((4,) if m.R==4 else (2,4,5))
            if m.R>=5:
                c=bin(p['parts']).count('1'); L=p['legs']
                assert c<=p['clr']<=c*MAXA and bool(L&2)==(c>0)
                assert not L&4 or L&2; assert not L&8 or (L&4 and c>=2); assert bool(L&16)==(p['rev']>0)
            if prev:
                q=prev.ap[a][n]
                ok={0:{0,1,2,3,4,5},1:{1,2,4,5},2:{2},3:{3},4:{4},5:{5}}
                assert s in ok[q['state']] and q['flags']&~f==0
                assert p['posted']>=q['posted'] and p['rev']>=q['rev'] and p['parts']&q['parts']==q['parts']
                if q['state']==1: assert p['hold']<=q['hold']
                if q['state']==1 and s==1: assert p['set_s']==q['set_s']
                if q['state']==1 and s==4: assert p['set_s']-q['set_s']>=T
random.seed(5); hits={}
for it in range(6000):
    R=random.choice([4,5]); m=M(R=R,DAYS=31,HOLD=random.choice([1,2,7])); 
    m.open(m.OPEN,0,random.choice([50000,5000]),28); m.open(m.OPEN,1,60000,5)
    t=m.STARTN; m.tick(t); prev=None; clean=True
    while t<m.END:
        for _ in range(random.choice([0,0,1,3])):
            a,n=random.randrange(2),random.randrange(4); x=random.choice([100,1000,2500,5000,30000]); k=random.randrange(6); clean=False
            if k==0: m.request(t,a,n,x)
            elif k==1: m.record(t,a,n,x)
            elif k==2: m.decide(t,a,n,x)
            elif k==3: m.clearing(t,a,n,x,*( (random.randrange(4),random.randrange(2)) if R>4 else ()))
            elif k==4 and R>4: m.reversal(t,a,n,x)
        if random.random()<.3: inv(m,clean,prev); prev=copy.deepcopy(m)
        t+=random.choice([1,1,5,13,24,24,70])*H
        t=min(t,m.END); m.tick(t); clean=True; inv(m,True,prev)
        if random.random()<.3: prev=copy.deepcopy(m)
    for r in m.ap:
        for p in r: hits[(R,p['state'],p['flags'])]=hits.get((R,p['state'],p['flags']),0)+1
print(sorted(hits.items()))
# order independence: request, 2 parts, reversal; legs once or twice; TICK anywhere
res={}
for final in [(1,0),(0,0)]:
  ev=['D','A','P0','P1','R']
  out=set(); cnt=0
  for perm in itertools.permutations(ev):
    for mask in range(32):
      for dup in (None,)+tuple(ev):
        m=M(R=5); m.open(m.OPEN,0,50000,28); t=m.STARTN; m.tick(t); seq=list(perm)+([dup] if dup else [])
        for i,e in enumerate(seq):
            if e=='D': m.decide(t,0,0,30000)
            if e=='A': m.record(t,0,0,30000)
            if e=='P0': m.clearing(t,0,0,12000,0,final[0])
            if e=='P1': m.clearing(t,0,0,10000,1,final[1])
            if e=='R': m.reversal(t,0,0,8000)
            if mask>>min(i,4)&1: t+=H; m.tick(t)
        t+=H; m.tick(t); p=m.ap[0][0]; cnt+=1
        out.add((p['posted'],p['rev'],p['hold'],p['clr'],p['parts'],p['legs']))
  print(final,cnt,out)
# R5 without v5 features == R4 except parts, legs bit 2 ; R4==R3 when nothing expires
for it in range(1500):
    seed=random.random(); T=[]
    for R in (4,5):
        rnd=random.Random(seed); m=M(R=R,HOLD=2); m.open(m.OPEN,0,50000,1); t=m.STARTN; m.tick(t)
        while t<m.END:
            for _ in range(rnd.choice([0,1,3])):
                n=rnd.randrange(4); x=rnd.choice([100,5000,30000]); k=rnd.randrange(3)
                if k==0: m.request(t,0,n,x)
                elif k==1: m.record(t,0,n,x)
                else: m.clearing(t,0,n,x)
            t=min(m.END,t+rnd.choice([1,5,24,60])*H); m.tick(t)
        for r in m.ap:
            for p in r: p['parts']=0; p['legs']&=3
        T.append((m.w,m.au,m.le,m.st,m.ap,m.eg))
    assert T[0]==T[1]
print('eq ok')
