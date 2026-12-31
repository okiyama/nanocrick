"""The lock-outs of the first look, with wrong values and with claims (typed, 100,001 against a credit of 100,000)."""
from cases import *
claim=lambda p,a,n,t,x,**k: present(p,auth_decide(p,a,n,t,x,**k),4,0)
f={'forged':bad,'claimed':claim}
def ev(p,a,n): return 7+n+20*a
for name,g in f.items():
    x=100 if name=='forged' else 100001
    print('==',name,x)
    p=P(); r=[op(p)]+[g(p,0,n,T,x) for n in range(16)]+[good(p,0,16,T,100)]
    m,o=go(p,r); print('A sixteen in a window, then genuine 16:',set(o[1:17]),show(m),'egress',len(m.egress))
    m,o=go(p,r+[tick(T+H//2,1),good(p,0,17,T+H//2,100)]); print('  after the step: responses',[m.approval(0,n).response for n in range(17)],'17 in log',show(m)['log'][:2],'egress',len(m.egress),'dead',len(m.dead))
    # genuine takes the number that comes next for the cardholder who does not know of the stranger: 0
    m,o=go(p,[op(p)]+[g(p,0,n,T,x) for n in range(16)]+[good(p,0,0,T,100)]); print('  the cardholder with number 0 instead:',show(m)['log'][:2],'egress',len(m.egress))
    r=[op(p),g(p,0,19,T,x),tick(T+H//2,1)]+[good(p,0,n,T+H//2,100) for n in range(19)]; m,o=go(p,r); print('B one with the last number 19, a step, genuine 0..18: approved',len(m.egress),show(m)); 
    m,o=go(p,r+[tick(T+H//2+H//2,2)]); print('  responses',[m.approval(0,n).response for n in range(20)])
    r=[op(p),g(p,0,5,T,x),tick(T+H//2,1)]+[good(p,0,n,T+H//2,100) for n in range(8)]; m,o=go(p,r); print('B2 one with number 5, a step, genuine 0..7: approved',len(m.egress))
    r=[op(p),g(p,0,5,T,x,answer=NEVER)]+[good(p,0,n,T,100,answer=NEVER) for n in range(8)]; m,o=go(p,r); print('C late 5, genuine late 0..7:',show(m)['log'][:8],'sum',show(m)['sum'])
    r=[op(p),limit_set(p,0,T,5),g(p,0,5,T,x)]+[good(p,0,n,T,100) for n in range(8)]; m,o=go(p,r); print('D request limit 5, one with number 5, genuine 0..7:',show(m)['log'][:8])
    r=[op(p),limit_set(p,0,T,2)]+[g(p,0,n,T,x) for n in range(2)]+[good(p,0,2,T,100)]; m,o=go(p,r); print('E request limit 2, two, then genuine:',show(m)['log'][:3],'cycle_requests',show(m)['cr'])
    lx=100 if name=='forged' else 20000
    r=[op(p)]+[g(p,0,n,T,lx,answer=NEVER) for n in range(5)]+[good(p,0,5,T,100,answer=NEVER)]; m,o=go(p,r); print('F five late of',lx,', genuine late 100:',show(m)['log'][:6],'sum',show(m)['sum'],'count',show(m)['cnt'])
