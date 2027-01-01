from h import *
def pair(name,x,paid,ret,amt,looks,**par):
    for w in (0,1):
        print('==',name,'with a returned payment' if w else 'without it')
        y=x+([pay(paid,2,amt),bounce(ret,2,amt,paid)] if w else [])
        go(y+[(l,) for l in looks],R=15,**par)
x=[opened(),buy('1 Jan 10:10',0,100_000),pay('20 Jan 10:10',0,80_000),buy('5 Jan 10:10',1,50_000),claim('26 Jan 10:10',0,0,60_000,1,0),verdict('28 Jan 10:10',0,60_000)]
pair('free again after the verdict',x,'27 Jan 10:10','30 Jan 10:10',1000,['28 Jan 12:00','30 Jan 12:00','2 Feb 12:00'])
