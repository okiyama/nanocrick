import sys; sys.path.insert(0,sys.argv[1])
from cases import *
from cardrules.records import *
p=P(); leg=lambda f,n,t,x: present(p,f(p,0,n,t,x),1,1)
def hurt(b): b=bytearray(b); b[90]^=4; seal(b); return bytes(b)
r=[op(p),hurt(leg(auth_decide,0,T,5000)),hurt(leg(auth_record,0,T,5000)),leg(auth_decide,1,T+60*10**9,100),leg(auth_record,1,T+60*10**9,100),clearing(p,0,0,T+H//4,5000),tick(T+H//2,1)]
m,o=go(p,r); q=m.approval(0,0); print(o,'| approval 0: legs',q.legs,'state',q.state,'response',q.response,'presentation',q.presentation,'amount',q.request_amount,'posted',q.posted,'flags',q.flags,'| egress',len(m.egress),'dead',len(m.dead))
# the high number, for every number k: how many of 0..19 are answered after one typed request of 100,001 with number k and a settlement step
claim=lambda n,**k: present(p,auth_decide(p,0,n,T,100001,**k),4,0)
if sys.argv[1].endswith('my2'):
    for k in (0,1,5,10,15,16,19):
        ok=0
        for n in range(20):
            if n==k: continue
            m,_=go(p,[op(p),claim(k),tick(T+H//2,1),good(p,0,n,T+H//2,100)]); ok+=len(m.egress)
        print('one claim with number',k,': of the other 19 numbers',ok,'can still be approved after the step')
    m,o=go(p,[op(p),limit_set(p,0,T,20),claim(19),good(p,0,0,T,100),good(p,0,1,T,100,answer=NEVER)]); print('claim 19, request limit 20, same window: 0 in time and 1 late:',show(m)['log'][:2])
    m,o=go(p,[op(p),claim(19),good(p,0,0,T,100),good(p,0,1,T,100,answer=NEVER)]); print('claim 19, no limit, same window: 0 in time and 1 late:',show(m)['log'][:2])
    m,o=go(p,[op(p),claim(19,answer=NEVER),good(p,0,0,T,100),good(p,0,1,T,100,answer=NEVER)]); print('late claim 19: same:',show(m)['log'][:2],show(m)['sum'])
