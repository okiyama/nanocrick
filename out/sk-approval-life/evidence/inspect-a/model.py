# Inspector's own model, written from approval-life-specs.md and rules-specs.md only.
import datetime, re, sys
DAY=86400
class Ap:
    def __init__(s):
        s.legs=0; s.req=0; s.ca=0; s.cs=0; s.parts=0; s.rev=0
        s.state=0; s.resp=0; s.flags=0; s.hold=0; s.posted=0; s.settled=0
class M:
    def __init__(s,R,start_day=21184,days=31,N=4,hold_days=7,limit=50000,cycle_day=28):
        s.R=R; s.start=start_day*DAY; s.end=(start_day+days)*DAY; s.open=s.start-DAY
        s.N=N; s.hd=hold_days
        s.status=0; s.limit=0; s.otb=0; s.wb=0; s.wn=0; s.log={}; s.hw=0; s.cycle_day=0
        s.pb=0; s.ch=0; s.cp=0; s.cpc=0
        s.ap=[Ap() for _ in range(N)]
        s.last=0; s.recon=0; s.stmts=[]; s.egress=[]; s.dlq=0
    def account_open(s,limit,cycle_day):
        if s.status==0: s.status=1; s.limit=limit; s.otb+=limit; s.cycle_day=cycle_day
    def decide(s,n,x):
        if n<s.wb: return 'old'
        i=n-s.wb
        if i>=16: s.wn=max(s.wn,n+1); return 'far'
        if s.log.get(i,0): return 'dup'
        code = 3 if s.status==0 else (1 if x<=s.otb-s.hw else 2)
        s.log[i]=code; s.wn=max(s.wn,n+1)
        if code==1: s.hw+=x; s.egress.append(n)
        return code
    def record(s,n,x,t):
        a=s.ap[n]
        if not a.legs&1: a.legs|=1; a.req=x
    def clearing(s,n,x,t,part=0,more=0):
        a=s.ap[n]
        if s.R>=5:
            if part>31 or more>1: s.dlq+=1; return 'dlq'
            if a.parts>>part&1: return
            a.parts|=1<<part; a.ca+=x; a.cs=t-s.open; a.legs|=2
            if more==0:
                if a.legs&4: a.legs|=8
                else: a.legs|=4
        else:
            if part or more: s.dlq+=1; return 'dlq'
            if a.legs&2: return
            a.legs|=2; a.ca=x; a.cs=t-s.open
    def reversal(s,n,x,t):
        if s.R<5: s.dlq+=1; return 'dlq'
        a=s.ap[n]; a.rev=max(a.rev,x); a.legs|=16
    def tick(s,S):
        if not (s.start<=S<=s.end and S>s.last): return False
        p=s.last or s.start; closes=S//DAY>p//DAY; now=S-s.open; R=s.R
        # window close
        exp=0
        for i in range(16):
            n=s.wb+i
            if n<s.N and s.log.get(i,0)==1 and s.ap[n].legs&1: exp+=s.ap[n].req
        if exp!=s.hw: s.recon+=1
        for n in range(s.wb,min(s.wn,s.N)):
            i=n-s.wb
            s.ap[n].resp = (s.log.get(i,0) or 15) if i<=15 else 15
        s.log={}; s.hw=0; s.wb=s.wn
        for a in s.ap:
            # confirm
            if a.state==0 and a.legs&1 and a.resp!=0:
                if a.resp==1: a.state=1; a.hold=a.req; s.ch+=a.req
                else: a.state=3
                a.settled=now
            if R<=4:
                if a.legs&2 and a.posted==0 and (a.state!=4 or R==4):
                    st=a.state
                    a.posted=a.ca; s.pb+=a.ca; s.cp+=a.ca; s.cpc+=1; a.settled=now
                    if st==1:
                        s.ch-=a.hold; a.hold=0; a.state=2
                        a.flags = 2 if a.ca>a.req else 0
                    elif st==0: a.state=2; a.flags=1
                    elif st==3: a.flags=1
                    elif st==4: a.flags = 4 if a.ca<=a.req else 6
            else:
                d=a.ca-a.posted
                if d>0:
                    st=a.state
                    a.posted+=d; s.pb+=d; s.cp+=d; s.cpc+=1
                    if st!=1: a.settled=now
                    if st==0: a.state=2
                    if st in (0,3): a.flags|=1
                    if st in (2,4,5): a.flags|=4
                stands=max(0,a.req-a.rev)
                if a.state==1:
                    rest = 0 if a.legs&4 else max(0,stands-a.posted)
                    s.ch-=a.hold-rest; a.hold=rest
                    if rest==0:
                        a.state = 2 if a.posted else 5
                        a.settled=now
                if a.state in (2,4,5) and not a.flags&1 and a.posted>stands: a.flags|=2
            if R>=4 and closes and a.state==1 and now-a.settled>=s.hd*DAY:
                a.state=4; s.ch-=a.hold; a.hold=0; a.settled=now
        # closed days: cycle closes
        for d in range(p//DAY,S//DAY):
            if s.status and datetime.date.fromordinal(719163+d).day==s.cycle_day:
                s.stmts.append(dict(day=d,purchases=s.cp,count=s.cpc,new_balance=s.pb))
                s.cp=0; s.cpc=0
        s.otb=s.limit-s.pb-s.ch
        s.last=S
        return True
