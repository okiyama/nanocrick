from cases import *
A=60000
# 2: late fee and interest. cycle day 1; posting in January, S0 cut 1 Feb, due 1 Mar(ish) ; nothing paid. rate 2499
p=P0()
def base(claimed,verd):
    ev=[(0,43200,part(p,0,0,at(0),A,0,0)),(32,43200,order(p,0,0,at(32),A,0,2))]     # chargeback on 2 Feb, silence until 4 Mar
    if claimed: ev+=[(60,1,claim(p,0,0,at(60,1),A,1,0,0,0,Y)),(80,1,verdict(p,0,0,at(80,1),A,verd))]
    return ev
for c,v in((0,0),(1,2),(1,3)): go('unpaid statement; own chargeback won in silence; claim=%s verdict=%s'%(c,v),p,base(c,v),110,rate=2499)
def later(claimed):
    ev=[(0,43200,part(p,0,0,at(0),A,0,0)),(70,43200,order(p,0,0,at(70),A,0,2))]
    return ev
p=P0(SEND_DAYS=90)
go('fees first (order day 70), no claim',p,later(0),110,rate=2499)
ev=later(1)+[(75,1,claim(p,0,0,at(75,1),A,3,0,0,1,Y))]
for v in(2,3): 
    go('fees first, claim reason 1 on day 40, denied after the silence, v=%d'%v,p,later(1)+[(40,1,claim(p,0,0,at(40,1),A,1,0,0,0,Y)),(105,1,verdict(p,0,0,at(105,1),A,v))],110,rate=2499)
