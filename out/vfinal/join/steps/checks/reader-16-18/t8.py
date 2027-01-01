from h import *
def pair(name,x,ps,looks,**par):
    for w in (1,0):
        print('==',name,'with' if w else 'without')
        y=x+([z for p in ps for z in p] if w else [])
        go(y+[(l,) for l in looks],R=15,LATE_FEE_FIRST=3000,LATE_FEE_REPEAT=4100,**par)
P=lambda n,a,paid,ret:[pay(paid,n,a),bounce(ret,n,a,paid)]
x=[opened(),buy('1 Jan 10:10',0,30_000),claim('3 Jan 10:10',0,0,28_000,1,0)]
pair('open dispute, fee at the return',x,[P(0,2000,'20 Jan 10:10','28 Jan 10:10')],['28 Jan 12:00','2 Feb 12:00'])
pair('.. and won',x+[verdict('30 Jan 10:10',0,28_000)],[P(0,2000,'20 Jan 10:10','28 Jan 10:10')],['30 Jan 12:00','2 Feb 12:00'])
y=[opened(),buy('1 Jan 10:10',0,30_000),claim('26 Jan 10:10',0,0,28_000,1,0),verdict('27 Jan 10:10',0,28_000)]
pair('fee given back, return after the next cut',y,[P(0,2000,'25 Jan 10:10','5 Feb 10:10')],['27 Jan 12:00','5 Feb 12:00','2 Mar 12:00'])
pair('two payments come back on two days',y,[P(0,1000,'25 Jan 10:10','28 Jan 10:10'),P(1,1000,'25 Jan 11:10','30 Jan 10:10')],['27 Jan 12:00','28 Jan 12:00','30 Jan 12:00'])
