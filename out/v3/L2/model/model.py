"""Model of rules version 2/3 for whole tables of a few accounts, written from rules-design.md."""
import datetime as dt
DAY=86400*10**9; HOUR=3600*10**9; EPOCH=dt.date(1970,1,1); MAX=99_999_999
def day(y,m,d): return (dt.date(y,m,d)-EPOCH).days
def date(d): return EPOCH+dt.timedelta(days=d)
def ns(s):  # 2028-01-24T23:59:59Z
    s=s.rstrip('Z'); fmt='%Y-%m-%dT%H:%M:%S' if s.count(':')==2 else '%Y-%m-%dT%H:%M'
    t=dt.datetime.strptime(s,fmt); return int((t-dt.datetime(1970,1,1)).total_seconds())*10**9
class Acc:
    def __init__(s):
        s.open=0; s.cd=0; s.limit=0; s.otb=0
        s.bal=s.hold=s.cpur=s.cn=s.cc=0; s.win=0; s.nxt=0; s.cpay=0; s.pd=0; s.clf=0
        s.seen=set(); s.owed=0; s.stm=[]; s.holdq=[]; s.clear=[]; s.late=[]; s.lost=[]; s.rep=[]
class Model:
    def __init__(s,start,days,first=3000,repeat=4100,R=3,A=2):
        s.start,s.days,s.first,s.repeat,s.R=start,days,first,repeat,R
        s.last=0; s.acc=[Acc() for _ in range(A)]
        a,b=date(start),date(start+days-1); s.C=(b.year-a.year)*12+b.month-a.month+1
    def owed_def(s,x):          # the definition by history: bit k <=> number next-2-k exists and never arrived
        return sum(1<<k for k in range(5) if x.nxt-2-k>=0 and x.nxt-2-k not in x.seen)
    def pay(s,a,num,amt):
        x=s.acc[a]; assert 0<=num<=65534 and 1<=amt<=MAX
        h=x.nxt-1
        if num>h:
            old=x.nxt; o=x.owed; x.win+=amt; x.nxt=num+1; x.seen.add(num)
            if s.R>=3:          # the transition in words: left out now, or owed before and still in reach
                new=0
                for k in range(5):
                    n=num-1-k
                    if n<0: continue
                    if n>=old or (n<old-1 and o>>(old-2-n)&1): new|=1<<k
                x.owed=new
            r='taken'
        elif s.R>=3 and 1<=h-num<=5 and num not in x.seen:
            k=x.nxt-2-num; assert x.owed>>k&1
            x.win+=amt; x.owed&=~(1<<k); x.seen.add(num); x.late.append(num); r='late'
        elif num not in x.seen: x.lost.append(num); r='lost'
        else: x.rep.append(num); r='repeat'
        if s.R>=3: assert x.owed==s.owed_def(x),(x.owed,s.owed_def(x))
        else: assert x.owed==0
        assert 0<=x.win<2**43
        return r
    def tick(s,S):
        if not (s.start*DAY<=S<=(s.start+s.days)*DAY and S>s.last): return
        p=s.last or s.start*DAY
        for x in s.acc:
            for amt in x.holdq: x.hold+=amt
            x.holdq=[]
            for amt in x.clear: x.hold-=amt; x.bal+=amt; x.cpur+=amt; x.cn+=1
            x.clear=[]
            x.bal-=x.win; x.cpay+=x.win; x.win=0
        for d in range(p//DAY,S//DAY):
            for x in s.acc:
                if x.cc>=1:
                    z=x.stm[-1]
                    if z['due_day']==d and x.cpay<z['minimum_due']:
                        x.pd=1
                        if s.R>=3:
                            v=x.cc; amt=s.repeat if any(x.stm[j]['late_fee'] for j in range(max(0,v-6),v)) else s.first
                            x.clf=min(amt,z['minimum_due']); x.bal+=x.clf
            for x in s.acc:
                if x.open and x.cd==date(d).day and x.cc<s.C:
                    b=x.bal; f=x.clf if s.R>=3 else 0
                    m=0 if b<=0 else min(b,MAX,max(2500,b//100+f))
                    e=x.cd+23 if x.cd<=5 else x.cd-5; u=S//DAY+21
                    while date(u).day!=e: u+=1
                    x.stm.append(dict(previous_balance=x.stm[-1]['new_balance'] if x.stm else 0,purchases=x.cpur,
                      purchase_count=x.cn,new_balance=b,closing_day=d,cut_day=S//DAY,due_day=u,cycle_index=x.cc,status=1,
                      payments=x.cpay,minimum_due=m,flags=x.pd,late_fee=f))
                    x.cpur=x.cn=0; x.cc+=1; x.cpay=0; x.pd=0; x.clf=0
        for x in s.acc: x.otb=x.limit-x.bal-x.hold
        s.last=S
    def ledger(s,a):
        x=s.acc[a]
        return dict(payments_window=x.win,payments_owed=x.owed,payment_next=x.nxt,cycle_payments=x.cpay,posted_balance=x.bal,
            past_due=x.pd,cycle_late_fee=x.clf,cycles_closed=x.cc,open_to_buy=x.otb,cycle_purchases=x.cpur,cycle_purchase_count=x.cn)
    def ytd(s,a,c):
        st=s.acc[a].stm; y=date(st[c]['closing_day']).year
        return sum(t['late_fee'] for t in st[:c+1] if date(t['closing_day']).year==y)
    def text(s,a,c):
        t=s.acc[a].stm[c]
        return (f"statement account {a} cycle {c} closed {date(t['closing_day'])} due {date(t['due_day'])} previous {t['previous_balance']} "
          f"purchases {t['purchases']} in {t['purchase_count']} postings, new balance {t['new_balance']}, payments {t['payments']}, minimum due {t['minimum_due']}"
          f", late fee {t['late_fee']}, fees this year {s.ytd(a,c)}, late fee up to {max(s.first,s.repeat)}"+(" PAST_DUE" if t['flags'] else ""))
def run(start,days,events,first=3000,repeat=4100,R=3,skip=lambda t:False,watch=lambda *a:None,limit=1_000_000,cd=1,stop=None):
    """events: list of (time ns, kind, ...). An event at the instant of a TICK stands after that TICK and its CHECKPOINT;
    kind 'pay_before' stands directly before the TICK of the same instant, 'pay_mid' between the TICK and its CHECKPOINT."""
    m=Model(start,days,first,repeat,R); q=[]
    for i,e in enumerate(events): q.append((e[0],{'before':0,'mid':2}.get(e[-1],4),i,e))
    t=start*DAY
    while t<=(start+days)*DAY:
        if not skip(t):
            q.append((t,1,0,('tick',)))
            if t%DAY==0: q.append((t,3,0,('cp',)))
        t+=HOUR
    q.sort(key=lambda z:z[:3])
    for t,rk,i,e in q:
        if e[0]=='tick': m.tick(t); watch(m,t,'tick',None)
        elif e[0]=='cp': watch(m,t,'cp',None)
        else:
            k,a=e[1],e[2]; x=m.acc[a]
            if k=='open': x.open=1; x.cd=e[4]; x.limit=e[3]; x.otb+=e[3]
            elif k=='auth': assert e[3]<=x.otb; x.holdq.append(e[3])
            elif k=='clear': x.clear.append(e[3])
            elif k=='pay': r=m.pay(a,e[3],e[4]); watch(m,t,'pay',(e[3],e[4],r))
    return m
