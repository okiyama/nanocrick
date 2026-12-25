"""Model of R 1..5 written from the rule text (approval life), for examples and fuzzing."""
import datetime, copy
DAY=86400*10**9; MAXA=99_999_999
def dom(d): return (datetime.date(1970,1,1)+datetime.timedelta(d)).day
class M:
    def __init__(s,R=4,A=2,START=21184,DAYS=31,N=4,I=4,HOLD=7,F1=3000,F2=4100):
        s.R,s.A,s.START,s.DAYS,s.N,s.I,s.HOLD,s.F1,s.F2=R,A,START,DAYS,N,I,HOLD,F1,F2
        s.C=len({(lambda x:(x.year,x.month))(datetime.date(1970,1,1)+datetime.timedelta(START+i)) for i in range(DAYS)})
        s.OPEN=(START-1)*DAY; s.STARTN=START*DAY; s.END=(START+DAYS)*DAY
        s.w=dict(last=0,win=0,days=0,ign=0,rec=0)
        s.au=[dict(status=0,cd=0,base=0,next=0,otb=0,log={},limit=0,hw=0) for _ in range(A)]
        s.le=[dict(bal=0,holds=0,cp=0,cc=0,cpc=0,pw=0,pn=0,cpay=0,pd=0,clf=0) for _ in range(A)]
        s.st=[[None]*s.C for _ in range(A)]
        s.ap=[[dict(legs=0,req=0,req_s=0,clr=0,clr_s=0,parts=0,rev=0,state=0,resp=0,flags=0,hold=0,posted=0,set_s=0) for _ in range(N)] for _ in range(A)]
        s.eg=[]
    def sec(s,t): return (t-s.OPEN)//10**9
    # intake. returns 'dead','emit','drop'
    def open(s,t,a,limit,cd):
        u=s.au[a]
        if u['status']==0: u.update(status=1,cd=cd,limit=limit,otb=u['otb']+limit)
        return 'drop'
    def decide(s,t,a,n,x,issuer=None):
        u=s.au[a]; i=n-u['base']
        if i<0: return 'drop'
        if i>=16: u['next']=max(u['next'],n+1); return 'drop'
        if u['log'].get(i): return 'drop'
        if issuer is not None and issuer!=1+a%s.I: c=4
        elif u['status']!=1: c=3
        elif x>u['otb']-u['hw']: c=2
        else: c=1
        u['log'][i]=c; u['next']=max(u['next'],n+1)
        if c==1: u['hw']+=x; s.eg.append((a,n)); return 'emit'
        return 'drop'
    def record(s,t,a,n,x):
        p=s.ap[a][n]
        if not p['legs']&1: p['legs']|=1; p['req']=x; p['req_s']=s.sec(t)
        return 'drop'
    def request(s,t,a,n,x):
        r=s.decide(t,a,n,x); s.record(t,a,n,x); return r
    def clearing(s,t,a,n,x,part=0,more=0):
        if s.R<5 and (part or more): return 'dead'
        if part>31 or more>1 or not 1<=x<=MAXA: return 'dead'
        p=s.ap[a][n]
        if s.R<5:
            if not p['legs']&2: p['legs']|=2; p['clr']=x; p['clr_s']=s.sec(t)
            return 'drop'
        if p['parts']>>part&1: return 'drop'
        p['parts']|=1<<part; p['clr']+=x; p['clr_s']=s.sec(t); p['legs']|=2
        if more==0: p['legs']|= 8 if p['legs']&4 else 4
        return 'drop'
    def reversal(s,t,a,n,x):
        if s.R<5 or not 1<=x<=MAXA: return 'dead'
        p=s.ap[a][n]; p['legs']|=16; p['rev']=max(p['rev'],x); return 'drop'
    def payment(s,t,a,x,num):
        l=s.le[a]
        if num>=l['pn']: l['pw']+=x; l['pn']=num+1
        return 'drop'
    def tick(s,S):
        w=s.w
        if not (s.STARTN<=S<=s.END and S>w['last']): w['ign']+=1; return
        p0=w['last'] or s.STARTN; closed=range(p0//DAY,S//DAY)
        for a in range(s.A):
            u,l=s.au[a],s.le[a]
            for n in range(u['base'],u['next']): s.ap[a][n]['resp']=u['log'].get(n-u['base'],0) or 15
            T=sum(s.ap[a][u['base']+i]['req'] for i,c in u['log'].items() if c==1 and u['base']+i<s.N and s.ap[a][u['base']+i]['legs']&1)
            w['rec']+= T!=u['hw']
            u.update(log={},hw=0,base=u['next'])
            for p in s.ap[a]: s.approval(p,l,S,len(closed)>0)
            l['bal']-=l['pw']; l['cpay']+=l['pw']; l['pw']=0
        for d in closed:
            for a in range(s.A):
                l=s.le[a]; v=l['cc']
                if v:
                    z=s.st[a][v-1]
                    if z['due']==d and l['cpay']<z['min']:
                        l['pd']=1
                        amt=s.F2 if any(s.st[a][j]['fee'] for j in range(max(0,v-6),v)) else s.F1
                        f=min(amt,z['min']) if s.R>=3 else 0
                        l['clf']=f; l['bal']+=f
            for a in range(s.A):
                l,u=s.le[a],s.au[a]
                if u['status'] and u['cd']==dom(d) and l['cc']<s.C:
                    c=l['cc']; b=l['bal']; f=l['clf']
                    mn=0 if b<=0 else min(b,MAXA,max(2500,b//100+f))
                    e=u['cd']+23 if u['cd']<=5 else u['cd']-5; cut=S//DAY; due=cut+21
                    while dom(due)!=e: due+=1
                    s.st[a][c]=dict(prev=s.st[a][c-1]['new'] if c else 0,pur=l['cp'],new=b,closing=d,cut=cut,due=due,count=l['cpc'],pay=l['cpay'],fee=f,min=mn,flags=l['pd'])
                    l.update(cp=0,cpc=0,cc=c+1,cpay=0,pd=0,clf=0)
        for a in range(s.A): s.au[a]['otb']=s.au[a]['limit']-s.le[a]['bal']-s.le[a]['holds']
        w['days']+=len(closed); w['last']=S; w['win']+=1
    def approval(s,p,l,S,closes):
        now=s.sec(S); T=s.HOLD*86400
        def post(k): p['posted']+=k; l['bal']+=k; l['cp']+=k; l['cpc']+=1; p['set_s']=now
        if p['state']==0 and p['legs']&1 and p['resp']:
            p['set_s']=now
            if p['resp']==1: p['state']=1; p['hold']=p['req']; l['holds']+=p['hold']
            else: p['state']=3
        if s.R<5:
            if p['legs']&2 and p['posted']==0:
                k=p['clr']; st=p['state']; post(k)
                if st==1: l['holds']-=p['hold']; p['hold']=0; p['state']=2; p['flags']=2 if k>p['req'] else 0
                elif st==0: p['state']=2; p['flags']=1
                elif st==3: p['flags']=1
                elif st==4: p['flags']=4|(2 if k>p['req'] else 0)
        else:
            k=p['clr']-p['posted']; st=p['state']
            if k>0:
                keep=p['set_s']; post(k)
                if st==1: p['set_s']=keep   # a posting that leaves the approval open does not move the term
                if st==0: p['state']=2; p['flags']|=1
                elif st==3: p['flags']|=1
                elif st in(2,4,5): p['flags']|=4
            stands=max(0,p['req']-p['rev'])
            if p['state']==1:
                h=0 if p['legs']&4 else max(0,stands-p['posted'])
                l['holds']-=p['hold']-h; p['hold']=h
                if h==0: p['state']=2 if p['posted'] else 5; p['set_s']=now
            if p['state'] in(2,4,5) and not p['flags']&1 and p['posted']>stands: p['flags']|=2
        if s.R>=4 and closes and p['state']==1 and now-p['set_s']>=T:
            l['holds']-=p['hold']; p['hold']=0; p['state']=4; p['set_s']=now
