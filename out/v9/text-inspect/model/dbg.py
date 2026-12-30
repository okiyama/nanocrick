from random_v9 import *
for s in range(8):
    p,recs,tags=make(s); m,_,_,_=play(9,p,recs)
    for a in range(p.A):
        l=m.ledger(a); print(s,'D',p.DAYS,'C',m.C,'closed',l.cycles_closed,'status',m.auth(a).status,'cd',m.auth(a).cycle_day,[(m.statement(a,j).new_balance,m.statement(a,j).minimum_due,m.statement(a,j).due_day-m.statement(a,j).closing_day,m.statement(a,j).flags) for j in range(l.cycles_closed)], 'nreq',sum(m.approval(a,n).legs>0 for n in range(p.N)))
