"""Independent model of rules version 3 from rules-design.md only (accounts, holds, payments, statements, late fee)."""
import datetime as dt
E0=dt.date(1970,1,1); DAY=86400
def date(d): return E0+dt.timedelta(days=d)
def ep(y,m,d): return (dt.date(y,m,d)-E0).days
def dom(d): return date(d).day
def ts(s):  # '2028-01-24T18:30[:00]Z' -> seconds
    s=s.rstrip('Z'); f='%Y-%m-%dT%H:%M:%S' if s.count(':')==2 else '%Y-%m-%dT%H:%M'
    return int((dt.datetime.strptime(s,f)-dt.datetime(1970,1,1)).total_seconds())
MAX=99_999_999
class Acc:
    def __init__(s,N,C):
        s.status=0;s.cd=0;s.limit=0;s.otb=0;s.hw=0
        s.posted=0;s.ch=0;s.cp=0;s.cc=0;s.cpc=0;s.pw=0;s.pn=0;s.cpay=0;s.pd=0;s.clf=0
        s.st=[None]*C
        s.log={}  # n->code of this window
        s.ap={}   # n->dict
class Model:
    def __init__(s,A,START,DAYS,N,I,R,FIRST=None,REPEAT=None,variant=None):
        s.A,s.START,s.DAYS,s.N,s.I,s.R=A,START,DAYS,N,I,R
        s.F,s.P=FIRST,REPEAT; s.v=variant or {}
        s.C=len({(date(d).year,date(d).month) for d in range(START,START+DAYS)})
        s.a=[Acc(N,s.C) for _ in range(A)]; s.last=0
    def open(s,a,limit,cd):
        x=s.a[a]
        if x.status==0: x.status=1;x.cd=cd;x.limit=limit;x.otb+=limit
    def auth(s,a,n,amt):
        x=s.a[a]
        if x.status==1 and amt<=x.otb-x.hw: x.log[n]=1;x.hw+=amt
        else: x.log[n]=2 if x.status else 3
        x.ap[n]=dict(req=amt,state=0,resp=0,hold=0,clr=None,posted=0)
    def clear(s,a,n,amt): s.a[a].ap[n]['clr']=amt
    def pay(s,a,num,amt):
        x=s.a[a]
        if num>=x.pn: x.pw+=amt;x.pn=num+1
    def minimum(s,b,f):
        if b<=0: return 0
        return min(b,MAX,max(2500,b//100+f))
    def tick(s,S):
        START_S=s.START*DAY; END_S=(s.START+s.DAYS)*DAY
        if not(START_S<=S<=END_S and S>s.last): return
        ev=[]
        for x in s.a:
            for n,c in x.log.items(): x.ap[n]['resp']=c
            x.log={};x.hw=0
            for n in sorted(x.ap):
                p=x.ap[n]
                if p['state']==0 and p['resp']:
                    if p['resp']==1: p['state']=1;p['hold']=p['req'];x.ch+=p['hold']
                    else: p['state']=3
                if p['clr'] and not p['posted']:
                    if p['state']==1: x.ch-=p['hold'];p['hold']=0
                    p['state']=3 if p['state']==3 else 2
                    p['posted']=p['clr'];x.posted+=p['clr'];x.cp+=p['clr'];x.cpc+=1
            if s.R>=2 and not s.v.get('credit_after'):
                x.posted-=x.pw;x.cpay+=x.pw;x.pw=0
        p=s.last or START_S
        days=range(p//DAY,S//DAY)
        plan=[(d,'tc') for d in days]
        if s.v.get('tests_first'): plan=[(d,'t') for d in days]+[(d,'c') for d in days]
        for d,what in plan:
            for ai,x in enumerate(s.a):
                if 't' in what and s.R>=2 and x.cc>=1:
                    v=x.cc; z=x.st[v-1]
                    if z['due_day']==d and x.cpay<z['minimum_due']:
                        x.pd=1
                        if s.R>=3:
                            lo=max(0,v-6)
                            rep=any(x.st[j]['late_fee'] for j in range(lo,v))
                            if 'repeat' in s.v: rep=s.v['repeat'](s,ai,x,v)
                            amt=s.P if rep else s.F
                            x.clf=min(amt,z['minimum_due']); x.posted+=x.clf
                            ev.append((ai,d,x.clf))
            for x in s.a:
                if 'c' in what and x.status==1 and x.cd==dom(d) and x.cc<s.C:
                    c=x.cc; cut=S//DAY; e=x.cd+23 if x.cd<=5 else x.cd-5
                    u=cut+21
                    while dom(u)!=e: u+=1
                    f=x.clf if s.R>=3 else 0
                    x.st[c]=dict(previous_balance=x.st[c-1]['new_balance'] if c else 0,purchases=x.cp,purchase_count=x.cpc,
                        new_balance=x.posted,closing_day=d,cut_day=cut,due_day=u,cycle_index=c,status=1,
                        payments=x.cpay,minimum_due=s.minimum(x.posted,f) if s.R>=2 else 0,flags=x.pd,late_fee=f)
                    x.cp=x.cpc=0;x.cc=c+1;x.cpay=0;x.pd=0
                    if not s.v.get('noreset'): x.clf=0
                    else: x._r=1
        for x in s.a:
            if getattr(x,'_r',0): x.clf=0;x._r=0
        for x in s.a: x.otb=x.limit-x.posted-x.ch
        s.last=S
        return ev
    def ytd(s,a,c,key='closing_day'):
        st=s.a[a].st; y=date(st[c][key]).year
        return sum(st[j]['late_fee'] for j in range(c+1) if date(st[j][key]).year==y)
    def ledger(s,a):
        x=s.a[a]; return dict(posted_balance=x.posted,confirmed_holds=x.ch,cycle_purchases=x.cp,cycle_purchase_count=x.cpc,cycles_closed=x.cc,payments_window=x.pw,payment_next=x.pn,cycle_payments=x.cpay,past_due=x.pd,cycle_late_fee=x.clf)
    def check_inv(s):
        for x in s.a:
            sts=x.st[:x.cc]
            assert x.posted==sum(p['posted'] for p in x.ap.values())-sum(t['payments'] for t in sts)+sum(t['late_fee'] for t in sts)-x.cpay+x.clf
            L=sts[-1]['new_balance'] if sts else 0
            assert x.posted==L+x.cp-x.cpay+x.clf
            for c,t in enumerate(sts):
                pb=sts[c-1]['new_balance'] if c else 0
                assert t['new_balance']==pb+t['purchases']-t['payments']+t['late_fee']
                if s.R>=3:
                    if c==0 or not t['flags']: assert t['late_fee']==0
                    else:
                        rep=any(sts[j]['late_fee'] for j in range(max(0,c-6),c)); assert t['late_fee']==min(s.P if rep else s.F,sts[c-1]['minimum_due'])
def run(DAYS,purchase,pays=(),START=21184,cd=1,gap=None,F=3000,P=4100,R=3,upto=None,variant=None,snap=None,acct=0,extra=None,limit=1_000_000):
    m=Model(2,START,DAYS,4,4,R,F,P,variant)
    ev=[(START*DAY-3600,0,'open',(acct,limit,cd))]
    if purchase:
        ev+=[(START*DAY+9*3600+1800,0,'auth',(acct,0,purchase)),(START*DAY+15*3600+900,0,'clear',(acct,0,purchase))]
    for i,(t,amt) in enumerate(pays): ev.append((t,0,'pay',(acct,i,amt)))
    if extra: ev+=extra
    T=[START*DAY+3600*k for k in range(DAYS*24+1)]
    if gap: T=[t for t in T if not(gap[0]<t<gap[1])]
    ev+=[(t,-1,'tick',(t,)) for t in T]
    ev.sort(key=lambda e:(e[0],e[1]))
    out={}
    for t,_,k,a in ev:
        if upto is not None and t>upto: break
        getattr(m,k)(*a)
        if k=='tick':
            if not variant: m.check_inv()
            if snap is not None and t in snap:
                import copy; out[t]=copy.deepcopy(m)
    return (m,out) if snap is not None else m
