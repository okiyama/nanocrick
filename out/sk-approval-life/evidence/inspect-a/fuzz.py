import random, sys, copy
from model import M, DAY
def snap(m): return [(a.state,a.settled) for a in m.ap]
def check(m,clean,prev,viol,tag):
    R=m.R; hd=m.hd*DAY
    def v(name,cond):
        if not cond: viol.setdefault(name,tag)
    v('INV-001', m.ch==sum(a.hold for a in m.ap))
    v('INV-002', m.pb==sum(a.posted for a in m.ap))
    p=m.last or m.start; D=(p//DAY)*DAY
    for i,a in enumerate(m.ap):
        stands=max(0,a.req-a.rev)
        if a.state==1: v('LIFE-100', (D-m.open)-a.settled<hd)
        for ps in prev:
            s0,t0=ps[i]
            if s0==1 and a.state==4: v('LIFE-101', a.settled-t0>=hd)
            ok = s0==a.state or s0==0 or (s0==1 and a.state in ((2,4,5) if R==5 else (2,4)))
            v('LIFE-102', ok)
        if a.state in (4,5): v('LIFE-104', a.legs&1 and a.resp==1 and a.hold==0 and not a.flags&1)
        v('INV-010', a.state!=3 or (a.legs&1 and a.resp not in (0,1) and ((a.posted!=0)==bool(a.flags&1))))
        v('LIFE-033', a.state in ((0,1,2,3,4,5) if R==5 else (0,1,2,3,4)))
        if R==4:
            v('LIFE-103', bool(a.flags&4)==(a.state==4 and a.posted!=0))
            if a.flags&2: v('LIFE-105', a.state in (2,4) and a.resp==1 and a.posted>a.req and not a.flags&1)
            v('INV-008', (a.hold!=0)==(a.state==1) and (a.state!=1 or (a.legs&1 and a.resp==1 and a.hold==a.req)))
            v('INV-009', a.posted in (0,a.ca) and (a.state!=2 or a.posted) and (a.state not in (0,1) or a.posted==0))
            v('LIFE-032', a.parts==0 and a.rev==0)
            if clean: v('INV-016', (a.posted!=0)==bool(a.legs&2) and not (a.state==0 and a.legs&1 and a.resp))
        else:
            v('LIFE-106', (a.hold!=0)==(a.state==1) and (a.state!=1 or (a.legs&1 and a.resp==1 and a.flags==0 and a.hold+a.posted<=a.req)))
            v('LIFE-108', a.posted<=a.ca and (a.state!=0 or a.posted==0) and (a.state!=2 or a.posted!=0))
            c=bin(a.parts).count('1')
            v('LIFE-110', c<=a.ca<=c*99999999 and bool(a.legs&2)==(c>0) and (not a.legs&4 or a.legs&2) and (not a.legs&8 or (a.legs&4 and c>=2)) and bool(a.legs&16)==(a.rev!=0))
            if a.flags&2: v('LIFE-111', a.state in (2,4,5) and a.resp==1 and not a.flags&1 and a.posted>stands)
            if a.flags&4: v('LIFE-113', a.state in (2,4,5) and a.posted!=0)
            if a.state==5: v('LIFE-114', a.rev>=a.req and a.flags==(6 if a.posted else 0))
            if clean:
                if a.state==1: v('LIFE-107', not a.legs&4 and a.hold==a.req-a.rev-a.posted)
                v('LIFE-109', a.posted==a.ca and not (a.state==0 and a.legs&1 and a.resp))
                if a.state in (2,4,5) and not a.flags&1 and a.posted>stands: v('LIFE-112', a.flags&2)
    if clean: v('INV-014', m.otb==m.limit-m.pb-m.ch)
def gen(rng,days,parts=True,revs=True,odd_ticks=True):
    start=21184*DAY; ev=[]
    t=start-3600
    ev.append(('O',t))
    S=start
    while S<=start+days*DAY:
        if rng.random()<0.93: ev.append(('T',S))
        k=rng.choice([0,0,0,1,1,2,3])
        for _ in range(k):
            n=rng.randrange(4); x=rng.choice([1,5000,12000,20000,30000,30000,45000]); r=rng.random()
            tt=S+rng.randrange(1,3000)
            if r<0.25: ev.append(('D',tt,n,x)); 
            elif r<0.5: ev.append(('A',tt,n,rng.choice([x,30000])))
            elif r<0.85 or not revs:
                if parts: ev.append(('C',tt,n,x,rng.randrange(3),rng.randrange(2)))
                else: ev.append(('C',tt,n,x,0,0))
            else: ev.append(('V',tt,n,x))
        S+= rng.choice([3600,3600,3600,7200,1800,86400,5*3600, 3*86400+1234]) if odd_ticks else 3600
    return ev
def run(R,ev,days,hd,viol=None,tag=None,trace=None):
    m=M(R,21184,days,4,hd); prev=[]; clean=True
    for e in ev:
        k=e[0]
        if k=='O': m.account_open(50000,28); clean=False
        elif k=='T':
            if m.tick(e[1]): clean=True
        elif k=='D': m.decide(e[2],e[3]); clean=False
        elif k=='A': m.record(e[2],e[3],e[1]); clean=False
        elif k=='C': m.clearing(e[2],e[3],e[1],e[4],e[5]); clean=False
        elif k=='V': m.reversal(e[2],e[3],e[1]); clean=False
        if viol is not None:
            check(m,clean,prev[-6:],viol,tag); prev.append(snap(m))
        if trace is not None: trace.append((e,[(a.state,a.flags,a.hold,a.posted,a.settled,a.legs,a.ca,a.parts,a.rev,a.req,a.resp) for a in m.ap]))
    return m
if __name__=='__main__':
    rng=random.Random(20261225); viol={}
    for i in range(6000):
        days=rng.choice([6,12]); hd=rng.choice([1,1,2,3,7]); R=rng.choice([4,5])
        ev=gen(rng,days,parts=(R==5),revs=(R==5))
        run(R,ev,days,hd,viol,(i,R,days,hd))
    print('invariant violations:',viol)
    # LIFE-009: R4 == R5 without parts/reversals; LIFE-008: R3 == R4 when nothing expires
    d9=d8=n8=0
    for i in range(3000):
        days=rng.choice([6,12]); hd=rng.choice([1,2,3,7,30])
        ev=gen(rng,days,parts=False,revs=False)
        a=run(4,ev,days,hd); b=run(5,ev,days,hd); c=run(3,ev,days,hd)
        f=lambda m,l=255:[(x.state,x.resp,x.flags,x.hold,x.posted,x.settled,x.legs&l,x.ca,x.cs,x.req) for x in m.ap]+[m.pb,m.ch,m.cp,m.cpc,m.otb,m.egress,m.recon]
        if f(a,251)!=f(b,251): d9+=1
        if all(x.state!=4 for x in a.ap):   # weaker than "after any TICK" but states are final
            n8+=1
            if f(a)!=f(c): d8+=1
    print('LIFE-009 differences',d9,'of 3000; LIFE-008 differences',d8,'of',n8)
