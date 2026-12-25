"""Two account-level models of rules version 4. A follows the requirement lines (running sum).
B counts item by item from posting and credit days, as fractions. Scratch only."""
from fractions import Fraction
import datetime as D
H=3600; DAY=86400; EP=D.date(1970,1,1)
def dom(d): return (EP+D.timedelta(d)).day
def day(y,m,dd): return (D.date(y,m,dd)-EP).days
def ds(d): return (EP+D.timedelta(d)).isoformat()
def ts(y,m,d,h=0,mi=0,s=0): return day(y,m,d)*DAY+h*H+mi*60+s
MAX=99_999_999
def months(sd,n): return len({((EP+D.timedelta(x)).year,(EP+D.timedelta(x)).month) for x in range(sd,sd+n)})
class Run:
    def __init__(s,sd,days,cyc,rate,events,gaps=(),first=0,repeat=0,opened=None,limit=1_000_000,period=H,ticks=None):
        s.sd,s.days,s.cyc,s.rate,s.first,s.repeat=sd,days,cyc,rate,first,repeat
        s.C=months(sd,days); s.limit=limit
        s.opened=(sd*DAY-H) if opened is None else opened
        s.events=sorted(events,key=lambda e:e[0])          # (ts,'c'|'p',amount)
        s.ticks=ticks or [t for t in range(sd*DAY,(sd+days)*DAY+1,period) if not any(a<t<b for a,b in gaps)]
        s.bal=s.pur=s.cnt=s.pay=s.pd=s.fee=s.sum=s.grace=s.cc=0; s.st=[]; s.log={}; s.steps=[]
        s.go()
    def go(s):
        last=0;i=0;opn=False
        for S in s.ticks:
            P=K=n=0
            if not opn and s.opened<S or (not opn and s.opened==S and False): opn=True
            while i<len(s.events) and s.events[i][0]<S:
                _,k,x=s.events[i]; i+=1
                if k=='c': P+=x;n+=1
                else: K+=x
            s.bal+=P-K; s.pur+=P; s.cnt+=n; s.pay+=K
            lo=(last or s.sd*DAY)//DAY; hi=S//DAY
            s.steps.append((S,P,K,lo,hi,opn))
            for d in range(lo,hi):
                if opn:
                    off=0 if S==(d+1)*DAY else P
                    s.sum+=max(0,(s.bal if s.grace else s.pur)-off)
                if 1<=s.cc<=s.C:
                    z=s.st[s.cc-1]
                    if z['due_day']==d:
                        full=s.pay<z['new_balance']; miss=s.pay<z['minimum_due']
                        if miss:
                            s.pd=1; v=s.cc
                            am=s.repeat if any(s.st[j]['late_fee'] for j in range(max(0,v-6),v)) else s.first
                            s.fee=min(am,z['minimum_due']); s.bal+=s.fee
                        if full:
                            if not s.grace&1: s.sum+=(z['new_balance']-s.pay)*(d+1-z['cut_day'])
                            s.grace|=2
                if opn and dom(d)==s.cyc and s.cc<s.C: s.close(d,hi)
            last=S; s.log[S]=dict(posted_balance=s.bal,cycle_purchases=s.pur,cycle_payments=s.pay,past_due=s.pd,cycle_late_fee=s.fee,interest_sum=s.sum,grace=s.grace,cycles_closed=s.cc,otb=(s.limit if opn else 0)-s.bal)
    def close(s,d,cut):
        q=s.sum if s.grace else 0
        I=q*s.rate//3_650_000
        s.bal+=I; b=s.bal
        mn=0 if b<=0 else min(b,MAX,max(2500,b//100+s.fee+I))
        e=s.cyc+23 if s.cyc<=5 else s.cyc-5
        u=cut+21
        while dom(u)!=e:u+=1
        s.st.append(dict(previous_balance=s.st[-1]['new_balance'] if s.st else 0,purchases=s.pur,payments=s.pay,late_fee=s.fee,interest=I,interest_sum=q,new_balance=b,minimum_due=mn,flags=s.pd|(s.grace&2),closing_day=d,cut_day=cut,due_day=u,purchase_count=s.cnt))
        s.cc+=1; s.pur=s.cnt=s.pay=s.pd=s.fee=s.sum=0; s.grace>>=1
def check(r):
    """B: statement sums and interest from items."""
    pur=[];pay=[]
    for S,P,K,lo,hi,opn in r.steps:
        pd=hi-1 if S%DAY==0 and hi>r.sd else hi
        if P: pur.append((S,pd,P))
        if K: pay.append((S,lo if hi>lo else hi,K))
    extra=[];lostprev=False;prevclose=None;prev=None;carry=False
    for c,z in enumerate(r.st):
        lost=False
        start=(prev['closing_day']+1) if prev else None
        tested=prev is not None and prev['due_day']<=z['closing_day'] and prev['due_day']>=start
        cutS=None
        total=Fraction(0)
        if prev:
            bal=lambda d:max(0,sum(x for _,q,x in pur if q<=d)-sum(x for _,q,x in pay if q<=d)+sum(x for q,x in extra if q<=d))
            due=prev['due_day']
            # payments after the cut of prev, credited by the close of the due day
            stepcut=min(S for S,_,_,lo,hi,_ in r.steps if hi==prev['cut_day'] and lo<=prev['closing_day']<hi)
            got=sum(x for S,q,x in pay if S>stepcut and q<=due)
            lost=tested and got<prev['new_balance']
            fee=z['late_fee']
            if fee: extra.append((due+1,fee))
            rng=range(start,z['closing_day']+1)
            if carry: total=sum(Fraction(bal(d)) for d in rng)
            elif lost:
                for d in rng:
                    if d<prev['cut_day']: continue
                    if d<=due: total+=prev['new_balance']-got+sum(x for S,q,x in pur if S>stepcut and q<=d)
                    else: total+=bal(d)
        I=total*r.rate/10000/365; fl=I.numerator//I.denominator
        assert total==z['interest_sum'],(c,total,z); assert fl==z['interest'],(c,I,z)
        assert bool(z['flags']&2)==bool(lost)
        extra.append((z['closing_day']+1,fl)); carry=bool(lost); prev=z
if __name__=='__main__':
    import random,collections
    st=collections.Counter()
    for seed in range(4000):
        g=random.Random(seed); sd=g.randrange(21184-200,21184+500); n=g.randrange(40,200)
        per=g.choice([H*6,H*12,DAY]); allt=list(range(sd*DAY,(sd+n)*DAY+1,per))
        mode=g.random()
        t=[x for x in allt if mode<.4 or g.random()<g.choice([.9,.5,.1])] or allt
        if mode>.7: t=sorted(set(x if g.random()<.7 else min(x+3600*g.randrange(6),allt[-1]) for x in t))
        ev=[]
        for _ in range(g.randrange(1,9)): ev.append((g.randrange(sd*DAY,(sd+n)*DAY),'c',g.randrange(1,10**g.randrange(2,8))))
        cyc=g.randrange(1,29); rate=g.choice([0,1,1999,2499,3650,10000,g.randrange(10001)])
        fees=g.choice([(0,0),(3000,4100)])
        for k in range(g.randrange(0,6)): # payments aimed at the balance
            r=Run(sd,n,cyc,rate,ev,first=fees[0],repeat=fees[1],ticks=t)
            if not r.st: break
            z=g.choice(r.st); nb=z['new_balance']
            if nb>0:
                a=max(1,nb+g.choice([0,0,-1,1,-nb//2,5000])); d=z['cut_day']+g.randrange(0,28)
                w=d*DAY+g.randrange(DAY)
                if g.random()<.4: w=(z['due_day']+g.randrange(2))*DAY+g.randrange(DAY)
                if w<(sd+n)*DAY: ev.append((w,'p',a))
        r=Run(sd,n,cyc,rate,ev,first=fees[0],repeat=fees[1],ticks=t); check(r)
        for i,z in enumerate(r.st):
            st['statements']+=1; st['charged']+=z['interest_sum']>0; st['lost']+=bool(z['flags']&2)
            if i: st['regained']+=bool(r.st[i-1]['flags']&2) and not z['flags']&2
            if z['cut_day']>z['closing_day']+1: st['late cut']+=1
            assert z['new_balance']==z['previous_balance']+z['purchases']-z['payments']+z['late_fee']+z['interest']
            assert not(z['flags']&1) or z['flags']&2
    print(dict(st))
