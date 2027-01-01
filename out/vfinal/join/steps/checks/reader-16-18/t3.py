from h import *
import joined_payouts as jp
def byday(rows,**par):
    p=dict(par); return go(rows,make=jp.ByDay,**p)
def three(name,x,paid,ret,amt,looks,**par):
    w=x+[pay(paid,7,amt),bounce(ret,7,amt,paid)]; L=[(l,) for l in looks]
    print('######',name); print('-- as it is'); go(w+L,R=15,**par); print('-- without, DISP-092'); go(x+L,R=15,**par)
    print('-- without, by the days'); byday(x+L,R=15,**par)
x=[opened(),buy('1 Jan 10:10',0,100_000),claim('5 Feb 10:10',0,0,60_000,1,0),pay('10 Feb 10:10',0,80_000),verdict('20 Feb 10:10',0,60_000)]
three('credit in cycle 2, payment of cycle 3 returned',x,'5 Mar 10:10','10 Mar 10:10',1000,['10 Mar 12:00'],DAYS=80)
