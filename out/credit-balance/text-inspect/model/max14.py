"""The figure with a merchant that reverses each hold at once, N = 1,024, one approval in each hourly step."""
import sys; sys.dont_write_bytecode=True
from hard14 import *
N=1024
for how in ('nothing','payout'):
    p=P(N=N,F=2,DAYS=75,PC=0); m=Model(14,p); S0=p.START_DAY*DAY_NS; m.apply(account_open(p,0,S0-H,L,1)); m.apply(payment(p,0,0,S0-H//2,C)); n=0; tot=0; asked=None
    for i in range(75*24+1):
        T=S0+i*H; t=T-H
        if n<N and i>0 and m.room(0)>0:
            x=m.room(0); m.apply(auth_decide(p,0,n,t,x)); m.apply(auth_record(p,0,n,t,x)); m.apply(reversal(p,0,n,t+1,x)); tot+=x; n+=1
        elif n==N and asked is None: asked=i; how=='payout' and m.apply(ask(p,0,t))
        elif asked and i==asked+8*24:
            for k in range(N): m.apply(part(p,0,k,t,m.approval(0,k).request_amount))
        m.apply(tick(T))
    fees=sum(m.statement(0,j).late_fee for j in range(m.C))+m.ledger(0).cycle_late_fee
    print(how,'approvals',n,'charged',tot,'cash',sum(m.pay(0,y).amount for y in range(1,p.Y)),'owed without fees',m.ledger(0).posted_balance-fees,flush=True)
