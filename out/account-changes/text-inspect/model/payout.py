# The payout need of design section 12 on the decision's own rejected case, with a hold that stood at the cut.
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/insp24.D0Rw/cases.py').read().split("print('--- bound")[0])
p,m=world(N=8); print('H1 60,000',ask(m,p,0,60000)); step(m); step(m,lambda t:change(p,0,0,t,10000)); c=m.change(0,0)
step(m,lambda t:reversal(p,0,0,t,60000,merchant=7,mcc=5411)); step(m,lambda t:payment(p,0,0,t,50000)); print('otb',m.auth(0).open_to_buy); print('new purchase of 60,000',ask(m,p,1,60000)); step(m)
A=m.auth(0); L=m.ledger(0); a=min(L.confirmed_holds,c.held_before,c.old_value-A.credit_limit); pay=max(0,min(-L.posted_balance,A.open_to_buy+a))
print('limit',A.credit_limit,'credit',-L.posted_balance,'holds',L.confirmed_holds,'otb',A.open_to_buy,'held_before',c.held_before,'allowance',a,'paid',pay,'owed once charged',L.posted_balance+pay+L.confirmed_holds)
