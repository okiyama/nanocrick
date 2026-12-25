"""Which wrong implementations do the worked examples catch? And V27, V28, V30 on random well-formed streams."""
import re,random,model
from model import *
src=open('/home/claude/nc/out/sk-interest/evidence/model.py').read()
M={
'paid part charged':("(z['new_balance']-s.pay)*(d+1-z['cut_day'])","z['new_balance']*(d+1-z['cut_day'])"),
'due day not counted':("*(d+1-z['cut_day'])","*(d-z['cut_day'])"),
'due day counted twice':("*(d+1-z['cut_day'])","*(d+2-z['cut_day'])"),
'counted from closing day+1':("(d+1-z['cut_day'])","(d-z['closing_day'])"),
'divisor 366':("3_650_000","3_660_000"),
'rounded half up':("q*s.rate//3_650_000","(q*s.rate+1_825_000)//3_650_000"),
'365 first':("q*s.rate//3_650_000","(q//365)*s.rate//10000"),
'rate/365 first':("q*s.rate//3_650_000","q*(s.rate*1000//365)//10_000_000"),
'average first (31)':("I=q*","q31=q//31*31;I=q31*"),
'grace bit one cycle late':("if s.grace else s.pur","if s.grace&1 else s.pur"),
'charged start forgotten':("s.grace>>=1","s.grace=0"),
'regained at once':("s.grace|=2","s.grace|=2\n                        else: s.grace=0"),
'lump also when charged':("if not s.grace&1: s.sum","s.sum"),
'<= in full test':("full=s.pay<z","full=s.pay<=z"),
'full test on minimum':("full=s.pay<z['new_balance']","full=s.pay<z['minimum_due']"),
'credit balance earns':("s.sum+=max(0,(s.bal if s.grace else s.pur)-off)","s.sum+=(s.bal if s.grace else s.pur)-off"),
'purchases excluded':("(s.bal if s.grace else s.pur)-off","(s.bal-s.pur if s.grace else 0)-off"),
'free cycle ignores purchases':("if s.grace else s.pur","if s.grace else 0"),
'free sum shown':("q=s.sum if s.grace else 0","q=s.sum"),
'no posting-day rule':("off=0 if S==(d+1)*DAY else P","off=0"),
'draft rule (last day)':("off=0 if S==(d+1)*DAY else P","off=0 if d==hi-1 else P"),
'posting always off':("off=0 if S==(d+1)*DAY else P","off=P"),
'test before addition':None,
'interest not in minimum':("s.fee+I))","s.fee))"),
'minimum before interest':("b//100+s.fee+I","(b-I)//100+s.fee+I"),
'fee bears no interest':("(s.bal if s.grace","(s.bal-s.fee if s.grace"),
'simple interest':("s.bal+=I; b=s.bal","s.intr=getattr(s,'intr',0)+I; s.bal+=I; b=s.bal"),
'sum not reset':("s.fee=s.sum=0","s.fee=0"),
'unread first cycle':("q=s.sum if s.grace else 0","q=s.sum if (s.grace or s.cc==0) else 0"),
}
def load(a,b):
    t=src.split("if __name__")[0]
    if a: assert a in t,a; t=t.replace(a,b)
    ns={'__name__':'m'}; exec(t,ns); return ns
import ex
good=load(None,None)
def outs(R):
    r={}
    for k,x in ex.facts.items():
        y=R(x.sd,x.days,x.cyc,x.rate,x.events,first=x.first,repeat=x.repeat,opened=x.opened,limit=x.limit,ticks=x.ticks)
        r[k]=y.st
    return r
g=outs(good['Run'])
for n,p in M.items():
    if not p or n=='simple interest': continue
    try: o=outs(load(*p)['Run']); bad=[k for k in g if g[k]!=o[k]]
    except Exception as e: bad=['EXC '+repr(e)]
    print(f"{n:32} {len(bad):2}  {' '.join(bad[:6])}")
# V26-V28, V30
cnt=[0,0]
for seed in range(3000):
    q=random.Random(seed); sd=q.randrange(21000,21700); n=q.randrange(60,220); per=q.choice([H*6,H*12,DAY])
    ev=[(q.randrange(sd*DAY,(sd+n)*DAY),'c',q.randrange(1,10**q.randrange(2,7))) for _ in range(q.randrange(1,9))]
    cyc=q.randrange(1,29); rate=q.randrange(10001)
    for k in range(5):
        r=Run(sd,n,cyc,rate,ev,first=3000,repeat=4100,period=per)
        if not r.st: break
        z=q.choice(r.st)
        if z['new_balance']>0:
            w=(z['cut_day']+q.randrange(27))*DAY+q.randrange(DAY)
            if w<(sd+n)*DAY: ev.append((w,'p',max(1,z['new_balance']+q.choice([0,0,-1,500,-z['new_balance']//3]))))
    r=Run(sd,n,cyc,rate,ev,first=3000,repeat=4100,period=per)
    pur=[];pay=[]
    for S,P,K,lo,hi,_ in r.steps:
        dd_=hi-1 if hi>lo else S//DAY
        if P: pur.append((dd_,S,P))
        if K: pay.append((dd_,S,K))
    for c in range(len(r.st)-1):
        z,y=r.st[c],r.st[c+1]
        lo,hi=z['closing_day']+1,y['closing_day']
        pu=lambda d:sum(x for a,_,x in pur if lo<=a<=d); pa=lambda d:sum(x for a,_,x in pay if lo<=a<=d)
        G=lambda d:max(0,z['new_balance']+pu(d)-pa(d)+(y['late_fee'] if d>z['due_day'] else 0))
        if z['flags']&2: w=sum(G(d) for d in range(lo,hi+1))
        elif y['flags']&2:
            w=(z['due_day']-z['closing_day'])*(z['new_balance']-pa(z['due_day']))+sum(pu(d) for d in range(lo,z['due_day']+1))+sum(G(d) for d in range(z['due_day']+1,hi+1))
        else: w=0
        assert w==y['interest_sum'],(seed,c,w,y); cnt[0]+=1; cnt[1]+=w>0
        t=z['due_day']<y['closing_day']; f=bool(y['flags']&2)
        assert (not f or (t and z['new_balance']>0)) and (f or not(t and y['payments']<z['new_balance']))
print('V26-V28, V30 on',cnt)
