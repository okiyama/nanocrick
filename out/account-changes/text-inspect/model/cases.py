# Hard places 1 to 5 on my model: bounds, refused changes in cents, a lowered limit, the payout.
import sys; sys.dont_write_bytecode=True
T='/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw'; sys.path.insert(0,T+'/model')
from cardrules import *; from cardrules.records import *; import cardrules.model as MM
H=3600*10**9; MIN=60*10**9
def world(R=24,A=2,DAYS=31,N=4,Q=8,hold=7,bound=2,cyc=28,limit=100000):
    p=Params(A,21184,DAYS,N,4,77,3000,4100,hold,Q); M=type('M',(Model,),{'BOUND':bound}); m=M(R,p); t0=p.START_DAY*DAY_NS
    m.apply(account_open(p,0,t0-12*H,limit,cyc)); m.apply(tick(t0)); m.t=t0; return p,m
def step(m,*recs,h=1):
    # recs are functions of a time inside the window
    for i,f in enumerate(recs): 
        o=m.apply(f(m.t+10*MIN+i)); 
        if o!='accepted': print('   outcome',o)
    m.t+=h*H; m.apply(tick(m.t))
def ask(m,p,n,x):
    e=len(m.egress); m.apply(auth_decide(p,0,n,m.t+20*MIN+n,x,merchant=7,mcc=5411)); m.apply(auth_record(p,0,n,m.t+20*MIN+n,x,merchant=7,mcc=5411)); return 'approved' if len(m.egress)>e else 'declined'
st=lambda m,js: {j:m.change(0,j).state for j in js}
lim=lambda m: m.auth(0).credit_limit
print('--- bound: one record, change number g alone, cut to 50,000, then a purchase of 80,000')
for b in (1,2,3):
    for g in (0,1,2,3,4):
        p,m=world(bound=b); step(m,lambda t:change(p,0,g,t,50000)); print('bound',b,'number',g,'limit',lim(m),'purchase of 80,000',ask(m,p,0,80000),end=' ; ')
    print()
print('--- places: number k with Q places, after 0..k-1 were taken')
for Q in (7,8,9):
    p,m=world(Q=Q)
    for k in range(9):
        try: r=change(p,0,k,m.t+10*MIN,90000-k*5000,acct=1,dom=1+p.A*(2+p.C+p.N)+k)
        except TypeError: r=change(p,0,k,m.t+10*MIN,90000-k*5000)
        o=m.apply(r); m.t+=H; m.apply(tick(m.t))
        if o!='accepted': print('Q',Q,'number',k,o,end=' ')
    print('Q',Q,'limit at the end',lim(m))
print('--- refused, then the missing numbers arrive: text and the other reading')
def refused(first,rest,again=False,rejudge=False):
    p,m=world(); step(m,lambda t:change(p,0,3,t,first)); a=lim(m),st(m,[3])
    for j,v in enumerate(rest): step(m,lambda t:change(p,0,j,t,v))
    if again: step(m,lambda t:change(p,0,3,t,first))
    if rejudge:
        c=m.change(0,3); c.state=0; c.day=0
        step(m)
    return a,lim(m),st(m,range(4)),ask(m,p,0,60000)
print('cut 3=50,000, then 0,1,2 = 90,80,70 thousand: text',refused(50000,(90000,80000,70000)),'| sent again',refused(50000,(90000,80000,70000),True),'| judged again',refused(50000,(90000,80000,70000),False,True))
print('raise 3=150,000, then 0,1,2 = 90,80,70: text',refused(150000,(90000,80000,70000)),'| judged again',refused(150000,(90000,80000,70000),False,True))
print('--- payout after a cut')
def pay_formula(credit,otb,holds,held_before,old,limit): return max(0,min(credit,otb+min(holds,held_before,old-limit)))
# paid 50,000 in advance; hold H1 60,000 at the cut 100,000 -> 50,000; H1 is reversed; H2 100,000 is approved on 50,000 limit + 50,000 credit; a payout is asked
p,m=world(N=8); step(m,lambda t:payment(p,0,0,t,50000)); print('open to buy in credit',m.auth(0).open_to_buy)
print('H1',ask(m,p,0,60000)); step(m); step(m,lambda t:change(p,0,0,t,50000)); c=m.change(0,0); L=m.ledger(0)
print('after the cut: otb',m.auth(0).open_to_buy,'holds',L.confirmed_holds,'held_before',c.held_before)
step(m,lambda t:reversal(p,0,0,t,60000,merchant=7,mcc=5411)); print('H1 reversed: otb',m.auth(0).open_to_buy); print('H2 100,000',ask(m,p,1,100000)); step(m)
otb=m.auth(0).open_to_buy; print('otb',otb,'holds',m.ledger(0).confirmed_holds,'credit',-m.ledger(0).posted_balance,'formula of design 12 pays',pay_formula(-m.ledger(0).posted_balance,otb,m.ledger(0).confirmed_holds,c.held_before,c.old_value,lim(m)),'; by open to buy alone',max(0,min(50000,otb)))
print('--- a limit lowered below debt; cut; late fee; minimum')
p,m=world(DAYS=60,cyc=5); 
print(ask(m,p,0,60000)); step(m,lambda t:clearing(p,0,0,t,60000,merchant=7,mcc=5411)); step(m,lambda t:change(p,0,0,t,0)); print('limit 0: otb',m.auth(0).open_to_buy,ask(m,p,1,1))
while m.t<(21184+45)*DAY_NS: step(m)
s=m.statement(0,0); print('first statement',s.new_balance,'minimum',s.minimum_due,'| second',m.statement(0,1).new_balance,'late fee',m.statement(0,1).late_fee,'minimum',m.statement(0,1).minimum_due)
print('--- one step closes a cycle and lowers the request limit; count above the limit')
p,m=world(N=16); step(m,lambda t:change(p,0,0,t,7,kind=2)); print([ask(m,p,n,100) for n in range(5)]); step(m,lambda t:change(p,0,1,t,3,kind=2)); a=m.auth(0); print('limit',a.request_limit,'count',a.cycle_requests,ask(m,p,5,100),'count',m.auth(0).cycle_requests,'next',m.auth(0).limit_next)
