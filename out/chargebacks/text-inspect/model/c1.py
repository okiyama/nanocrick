from cases import *
p=P0(); A=60000
# 1: posted without approval, cycle day 1; claim, issuer's own chargeback, silence/part answer while claim open, withdrawn
for v,nm in((3,'withdrawn'),(2,'denied')):
    ev=[(0,43200,part(p,0,0,at(0),A,0,0)),(3,1,order(p,0,0,at(3,1),A,0,2)),
        (5,1,claim(p,0,0,at(5,1),A,1,0,0,0,Y)),(10,1,answer(p,0,0,at(10,1),25000,0)),
        (20,1,verdict(p,0,0,at(20,1),A,v)),(25,1,claim(p,0,1,at(25,1),25000,1,0,0,0,Y))]
    go('claim %s after 35,000 given up; 25,000 claimed again'%nm,p,ev,40)
ev=[(0,43200,part(p,0,0,at(0),A,0,0)),(5,1,claim(p,0,0,at(5,1),A,1,0,0,0,Y)),(20,1,verdict(p,0,0,at(20,1),A,3)),(25,1,claim(p,0,1,at(25,1),25000,1,0,0,0,Y))]
go('withdrawn, nothing given up',p,ev,40)
