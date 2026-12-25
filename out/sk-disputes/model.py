import datetime as dt
E0=dt.date(1970,1,1)
def ed(y,m,d): return (dt.date(y,m,d)-E0).days
def dat(n): return E0+dt.timedelta(n)
H=3600; DAY=86400; MAX=99999999
def M(b,f): return 0 if b<=0 else min(b,MAX,max(2500,b//100+f))
def resolve(r,cd):
    e=r
    while dat(e).day!=cd: e+=1
    x=dat(e); y,m=(x.year,x.month+2) if x.month<=10 else (x.year+1,x.month-10)
    return min(ed(y,m,cd),r+90)
class A:
  "one account, one run"
  def __init__(s,start,days,cd,D,N=8,F1=3000,F2=4100,opened=True):
    s.start,s.days,s.cd,s.D,s.N,s.F1,s.F2,s.open=start,days,cd,D,N,F1,F2,opened
    s.C=len({(dat(d).year,dat(d).month) for d in range(start,start+days)})
    s.p=0; s.bal=0; s.cp=0; s.cpc=0; s.pay=0; s.cf=0; s.pd=0; s.pw=0; s.v=0
    s.st=[]; s.ap={}; s.clr={}; s.d=[dict(claim=None,verdict=None,state=0,closed_cycle=0,opened_day=0,resolve_by=0,credited=0,fee=0) for _ in range(D)]
  # intake
  def clearing(s,n,x): s.clr.setdefault(n,x)
  def payment(s,x): s.pw+=x
  def claim(s,k,n,amt,reason):
    if s.d[k]['claim'] is None: s.d[k]['claim']=(n,amt,reason)
  def verdict(s,k,v,amt):
    if s.d[k]['verdict'] is None: s.d[k]['verdict']=(v,amt)
  # derived
  def disp(s,q): return min(q['claim'][1],s.ap[q['claim'][0]][0])
  def opened(s): return [q for q in s.d if 1<=q['state']<=5]
  def pc(s,q): return s.ap[q['claim'][0]][1]
  def counted(s,c):
    z=s.st[c]
    return [q for q in s.opened() if s.pc(q)<=c and q['opened_day']<=z['due'] and (q['state']==1 or q['closed_cycle']>c)]
  def touches(s,q,i): return s.pc(q)<=i and s.st[i]['due']<q['opened_day']
  def fee_of(s,i): return s.st[i+1]['fee'] if i+1<len(s.st) else s.cf
  def pay_of(s,i): return s.st[i+1]['pay'] if i+1<len(s.st) else s.pay
  def req(s,c,extra=0):
    z=s.st[c]; K=s.counted(c); X=sum(s.disp(q) for q in K)
    W=sum(s.st[j]['fee'] for j in range(1,c+1) if any(s.touches(q,j-1) for q in K))
    f=0 if c>=1 and any(s.touches(q,c-1) for q in K) else z['fee']
    return M(z['new']-X-W-extra,f)
  def T(s):
    t=0
    for i in range(len(s.st)):
      F=s.fee_of(i); Y=sum(q['credited'] for q in s.opened() if s.touches(q,i))
      if Y>0:
        r=s.req(i,Y); t+=F-(0 if s.pay_of(i)>=r else min(F,r))
    return t
  def end(s,q,state,x):
    q['state']=state; q['closed_cycle']=s.v; q['credited']=x
    if x>0:
      q['fee']=s.T()-sum(o['fee'] for o in s.d if o is not q)
      assert q['fee']>=0
      s.bal-=x+q['fee']
  def tick(s,S):
    p=s.p or s.start*DAY
    for n in sorted(s.clr):
      if n not in s.ap:
        x=s.clr[n]; s.ap[n]=(x,s.v); s.bal+=x; s.cp+=x; s.cpc+=1
    s.bal-=s.pw; s.pay+=s.pw; s.pw=0
    r=p//DAY; last=(S-1)//DAY
    for q in s.d:
      if q['claim'] and q['state']==0:
        n,amt,rs=q['claim']
        if not s.open: q['state']=6
        elif n not in s.ap: q['state']=7
        elif any(o is not q and o['claim'] and o['claim'][0]==n for o in s.opened()): q['state']=8
        elif rs==3 and s.ap[n][1]<s.v and r>s.st[s.ap[n][1]]['cut']+60: q['state']=9
        else: q['state']=1; q['opened_day']=r; q['resolve_by']=resolve(r,s.cd)
    for q in s.d:
      if q['state']==1 and q['verdict'] and last<=q['resolve_by']:
        v,a=q['verdict']; g=s.disp(q)
        if v==2: s.end(q,4,0)
        else: s.end(q,2 if a>=g else 3,min(a,g))
    for d in range(p//DAY,S//DAY):
      if s.v and s.st[s.v-1]['due']==d:
        rq=s.req(s.v-1); s.lastreq=rq
        if s.pay<rq:
          s.pd=1; amt=s.F2 if any(s.st[j]['fee'] for j in range(max(0,s.v-6),s.v)) else s.F1
          s.cf=min(amt,rq); s.bal+=s.cf
      for q in s.d:
        if q['state']==1 and q['resolve_by']==d: s.end(q,5,s.disp(q))
      if s.open and dat(d).day==s.cd and s.v<s.C:
        e=s.cd+23 if s.cd<=5 else s.cd-5; u=S//DAY+21
        while dat(u).day!=e: u+=1
        s.st.append(dict(prev=s.st[-1]['new'] if s.st else 0,pur=s.cp,pay=s.pay,fee=s.cf,new=s.bal,min=M(s.bal,s.cf),
          closing=d,cut=S//DAY,due=u,flags=s.pd+2*any(q['state']==1 for q in s.d)))
        s.v+=1; s.cp=s.cpc=s.pay=s.cf=s.pd=0
    s.p=S
    if S%DAY==0: s.check()
  def check(s):
    P=sum(x for x,_ in s.ap.values()); cr=lambda t:sum(q['credited']+q['fee'] for q in s.d if t(q))
    assert s.bal==P-s.pay+s.cf-sum(z['pay']-z['fee'] for z in s.st)-cr(lambda q:1)
    for c,z in enumerate(s.st):
      assert z['new']==z['prev']+z['pur']-z['pay']+z['fee']-cr(lambda q:q['closed_cycle']==c)
      if z['flags']&1: assert z['fee']==min(s.F2 if any(s.st[j]['fee'] for j in range(max(0,c-6),c)) else s.F1,s.req(c-1))
      else: assert z['fee']==0
      assert bool(z['flags']&2)==any(q['opened_day']<z['cut'] and (q['state']==1 or q['closed_cycle']>c) for q in s.opened()),(c,z)
      if c+1<len(s.st) and z['due']<s.st[c+1]['closing']:
        w=s.st[c+1]; 
        if w['pay']<s.req(c): assert w['flags']&1
        if w['flags']&1: assert s.req(c)>0
    assert s.bal==(s.st[-1]['new'] if s.st else 0)+s.cp-s.pay+s.cf-cr(lambda q:q['closed_cycle']==s.v)
    assert sum(q['fee'] for q in s.d)<=s.T()
    for q in s.d:
      if q['state']==1: assert q['resolve_by']>=s.p//DAY
      if 1<=q['state']<=5: assert q['credited']<=s.disp(q) and q['resolve_by']==resolve(q['opened_day'],s.cd)
def run(a,ev,skip=lambda t:False,until=None,snaps=()):
  """ev: (time,fn,args). ticks hourly start..end; leg stands after ticks <= its time. returns snapshots"""
  ev=sorted(ev,key=lambda e:e[0]); i=0; out={}
  for S in range(a.start*DAY,(a.start+a.days)*DAY+1,H):
    if skip(S): continue
    while i<len(ev) and ev[i][0]<S: getattr(a,ev[i][1])(*ev[i][2]); i+=1
    a.tick(S)
    if S in snaps:
      import copy; out[S]=copy.deepcopy(a)
    if until and S>=until: break
  return out
def t(y,m,d,h=12,mi=0,s=0): return ed(y,m,d)*DAY+h*H+mi*60+s
def show(a):
  print(' bal',a.bal,'v',a.v,'pd',a.pd,'cf',a.cf,'pay',a.pay,'cp',a.cp)
  for c,z in enumerate(a.st): print('  S%d'%c,{k:(str(dat(v)) if k in('closing','cut','due') else v) for k,v in z.items()},'req',a.req(c))
  for k,q in enumerate(a.d):
    if q['claim'] or q['verdict']: print('  D%d'%k,q,dat(q['opened_day']),dat(q['resolve_by']))
