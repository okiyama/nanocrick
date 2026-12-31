"""Take-backs in unusual orders, and the mark after a payout of one cent."""
import sys; sys.dont_write_bytecode=True
from hard14 import *
def show(t,r,k=0): q=r.m.refund(0,k); l=r.m.ledger(0); print(f'{t}: refund state {q.state} marks {q.marks}; owed {l.posted_balance}, cash {r.cash}, fees {sum(r.m.statement(0,j).late_fee for j in range(r.m.C))}, violated {sorted(r.bad)}')
r=Run(P()); r.at(2,1,0,refund,0,30000,0); r.at(1+1,2,0,lambda p,a,t:auth_decide(p,a,0,t,1)) if 0 else None
# 50,000 owed less 49,999: a payout of one cent, then the honest duplicate
r=Run(P(PD=0)); r.buy(1,7,0,49999); r.at(5,10,0,refund,0,50000,0); r.at(5,11,0,ask); r.at(6,10,0,take,0,50000); r.end(); show('a payout of 1 cent, then the take-back of 50,000 in time',r)
r=Run(P()); r.buy(1,7,0,40000,False); r.at(2,10,0,reversal,0,40000); r.at(3,10,0,refund,0,40000,r.p.approval(0,0)); r.at(4,10,0,take,0,40000); r.end(); show('purchase reversed before it was charged, refunded, taken back',r)
r=Run(P()); r.buy(1,7,0,40000); r.at(2,10,0,refund,0,40000,r.p.approval(0,0)); r.at(3,10,0,reversal,0,40000); r.at(3,10,5,take,0,40000); r.end(); show('purchase charged, refunded, reversed late, refund taken back',r)
r=Run(P()); r.buy(1,7,0,40000); r.at(5,10,0,take,0,40000); r.at(8,10,0,refund,0,40000,r.p.approval(0,0)); r.end(); show('take-back three days before its refund',r)
r=Run(P()); r.buy(1,7,0,40000); r.at(5,10,0,refund,0,40000,r.p.approval(0,0)); r.at(6,10,0,take,0,40000); r.at(6,16,0,take,0,40000); r.end(); show('taken back twice',r)
r=Run(P()); r.buy(1,7,0,40000); r.at(5,10,0,refund,0,40000,r.p.approval(0,0)); r.at(6,10,0,take,0,20000); r.end(); show('half of it taken back',r)
