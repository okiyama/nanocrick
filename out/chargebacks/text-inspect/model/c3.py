from cases import *
p=P0(HOLD_DAYS=40,SEND_DAYS=10)
for rday in (None,8):
    ev=[(0,43200,auth_decide(p,0,0,at(0),100000)),(0,43201,auth_record(p,0,0,at(0,43201),100000)),(0,43300,part(p,0,0,at(0,43300),60000,0,1))]
    if rday: ev.append((rday,1,reversal(p,0,0,at(rday,1),70000)))
    ev.append((15,1,order(p,0,0,at(15,1),30000,0,2)))
    m,z=go('reversal on day %s, order on day 15, SEND_DAYS 10'%rday,p,ev,20); q=m.approval(0,0); print('  approval',{f:getattr(q,f) for f in('state','posted','request_amount','reversed_amount','settled_s','flags')})
ev=[(0,43200,auth_decide(p,0,0,at(0),100000)),(0,43201,auth_record(p,0,0,at(0,43201),100000)),(0,43300,part(p,0,0,at(0,43300),60000,0,0)),(8,1,reversal(p,0,0,at(8,1),70000)),(15,1,order(p,0,0,at(15,1),30000,0,2))]
m,z=go('cleared, then reversal day 8',p,ev,20); q=m.approval(0,0); print('  approval',{f:getattr(q,f) for f in('state','posted','request_amount','reversed_amount','settled_s','flags')})
