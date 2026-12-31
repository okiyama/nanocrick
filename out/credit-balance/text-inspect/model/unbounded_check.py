"""Older [x] lines without an upper bound of the version, held against the model at versions 9 and 14."""
import sys; sys.dont_write_bytecode=True
from hard14 import *
H=3600*10**9
def fields(s): return s
print('STMT-015: a cycle close leaves LEDGER.posted_balance unchanged')
r=Run(P(DAYS=100,PC=2,PD=5)); r.at(3,1,0,payment,0,70000); prev=None
while r.i<len(r.T):
    b=r.bal; c=r.m.ledger(0).cycles_closed; pay=r.cash; r.to(r.T[r.i])
    if r.m.ledger(0).cycles_closed!=c: print('  close of cycle',c,'balance before the step',b,'after',r.bal,'paid out in it',r.cash-pay)
print('  invariants',sorted(r.bad))
def one(R,shift):
    p=P(DAYS=20); m=Model(R,p); S=p.START_DAY*DAY_NS; m.apply(account_open(p,0,S-H,100000,1)); m.apply(tick(S))
    m.apply(refund(p,0,0,S+H+(shift=='refund')*10**9,5000))
    if R==14:
        m.apply(take(p,0,0,S+2*H+(shift=='take')*10**9,5000)); m.apply(ask(p,0,S+2*H+(shift=='ask')*10**9))
    m.apply(tick(S+6*H)); return m
print('WIRE-017: only the timestamp of one record differs; bytes of the table that differ')
for R,w in ((9,'refund'),(14,'refund'),(14,'take'),(14,'ask')):
    a,b=one(R,None),one(R,w); ta,tb=bytes(a.table),bytes(b.table)
    d=[i for i in range(len(ta)) if ta[i]!=tb[i]]; print('  version',R,w,'slot and byte',[(i//64,i%64) for i in d])
print('WIRE-020: the primary_value of an accepted PAYOUT_REQUEST is 1; the slot it addresses after it')
p=P(DAYS=20); m=Model(14,p); S=p.START_DAY*DAY_NS; m.apply(account_open(p,0,S-H,100000,1)); m.apply(tick(S)); print('  ',m.apply(ask(p,0,S+H))); y=1+p.A*(2+m.C+p.N+p.F); print('  ',bytes(m.table[64*y:64*y+64]).hex())
print('WORLD-100: slots by the line and by the rules, A=1:',1+(2+m.C+p.N),len(m.table)//64)
