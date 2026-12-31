"""Second look, point 7: a chargeback on a part with two claims, neither withdrawn. A: both open at once. B: the second after the first was denied. pair.py"""
from again import show; from cases import *
def evs(p,day): return [(0,43200,part(p,0,0,at(0),60000,0,0)),(0,43201,part(p,0,1,at(0,43201),40000,0,0)),(2,43200,claim(p,0,0,at(2),20000,1,0,0,0,Y)),
    (day,43200,claim(p,0,1,at(day),15000,3,0,0,0,Y)),(4,43200,order(p,0,0,at(4),60000,0,2)),(7,43200,verdict(p,0,0,at(7),20000,2)),(11,43200,answer(p,0,0,at(11),40000,0)),
    (19,43200,payment(p,0,0,at(19),45000)),(27,43200,verdict(p,0,1,at(27),15000,1)),(40,43200,payment(p,0,1,at(40),20000))]
if __name__=='__main__':
    p=P0(DAYS=60)
    for n,d in(('A: claim 1 on 4 Jan',3),('B: claim 1 on 9 Jan',8)):
        m=show(n,p,evs(p,d),60); x=m.chargeback(0,0); print('  left out',x.left_out0,x.left_of0,x.left_out1,x.left_of1)
