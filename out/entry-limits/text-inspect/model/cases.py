import struct, itertools, sys
import stated_v6 as v6
from cardrules import *
from cardrules import front
from cardrules.records import *
T=v6.when('1 Jan 09:30'); H=3600*10**9; NEVER=2**32-1
P=lambda **k: Params(**{**v6.BASE,**k})
def go(p,recs,R=10,mk=None):
    m=(mk or Model)(R,p); o=[m.apply(r) for r in recs]; return m,o
def op(p,a=0,lim=100000): return account_open(p,a,v6.when('31 Dec 23:00'),lim,15)
good=lambda p,a,n,t,x,**k: present(p,auth_decide(p,a,n,t,x,**k),1,1)
def bad(p,a,n,t,x,**k):
    b=bytearray(good(p,a,n,t,x,**k)); b[88]^=1; seal(b); return bytes(b)
def show(m,a=0):
    s=m.auth(a); return dict(log=[s.decision_log>>4*i&15 for i in range(16)],wb=s.window_base,wn=s.window_next,nn=s.network_next,cr=s.cycle_requests,ln=s.limit_next,sum=s.standin_sum,cnt=s.standin_count,hold=s.holds_window)
if __name__=='__main__':
    print('params',v6.BASE)
    # L1 lock-out by request limit
    p=P(); r=[op(p),limit_set(p,0,T,2),bad(p,0,0,T,100),bad(p,0,1,T,100),good(p,0,2,T,100)]; print('L1 limit 2, two forged, one genuine',show(go(p,r)[0]))
    r=[op(p)]+[bad(p,0,n,T,100) for n in range(16)]+[good(p,0,16,T,100),tick(T+H//2,1),good(p,0,17,T+H//2,100)]
    m,o=go(p,r[:-2]); print('L2 no limit, 16 forged in one window then genuine 16',show(m),'egress',len(m.egress)); m,o=go(p,r); print('   after the tick',[m.approval(0,n).response for n in range(18)],show(m)['log'],len(m.egress))
    r=[op(p),bad(p,0,19,T,100),tick(T+H//2,1)]+[good(p,0,n,T+H//2,100) for n in range(3)]; m,o=go(p,r); print('L3 forged with the last number (N-1), then a settlement, genuine 0..2',o,[m.approval(0,n).response for n in range(20)],show(m),'egress',len(m.egress))
    r=[op(p),bad(p,0,5,T,100,answer=NEVER)]+[good(p,0,n,T,100,answer=NEVER) for n in range(3)]; print('L4 forged late 5, genuine late 0..2',show(go(p,r)[0]))
    r=[op(p),limit_set(p,0,T,5),bad(p,0,5,T,100)]+[good(p,0,n,T,100) for n in range(3)]; print('L5 limit 5, forged 5 in time, genuine 0..2 in time',show(go(p,r)[0]))
    r=[op(p),limit_set(p,0,T,2)]+[good(p,0,n,T,100001) for n in range(2)]+[present(p,auth_decide(p,0,2,T,100),1,1)]; print('L6 limit 2, two typed over credit',show(go(p,r)[0]))
    # order table
    print('order of refusals: 1=approved 2=funds 3=not open 4=route 5=limit 7=network 8=presentation 11=dead letter')
    names=('malformed','route','not open','forged','limit','funds','late','overlimit-network')
    for late in (0,1):
      for c in itertools.product((0,1),repeat=6):
        mal,route,notopen,forged,limit,funds=c
        p=P(); r=[] if notopen else [op(p)]
        if limit: r+=[limit_set(p,0,T,1),good(p,0,0,T,100)]
        x=100001 if funds else 100
        b=bytearray((bad if forged else good)(p,0,1,T,x,issuer=3 if route else None,answer=NEVER if late else 0))
        if mal: b[86]=1; seal(b)
        m=Model(10,p); [m.apply(q) for q in r]; s0=show(m); d0=len(m.dead); e0=len(m.egress); m.apply(bytes(b)); s=show(m)
        code='dead 11' if len(m.dead)>d0 else s['log'][1]
        print('late' if late else 'time',[n for n,v in zip(names,c) if v],'->',code,{k:(s0[k],s[k]) for k in s if k not in('log',) and s0[k]!=s[k]},'emitted' if len(m.egress)>e0 else '')
