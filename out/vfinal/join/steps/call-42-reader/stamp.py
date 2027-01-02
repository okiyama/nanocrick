"""H5: CD22 with one record's timestamp changed and its place in the stream kept (DISP-148): the refund of 02:10 carries 05:15, or 02:10."""
from rh import *
def play(stamp):
    p={**c.RUN,'R':14,'F':2,'D':1,'DAYS':31}; k=c.Records(p); ms=[joined_a.Model(**p),joined_b.Model(**p)]
    evs=[(T('31 Dec 23:00'),None,k.open(0,2_000_000,15,3650))]
    for w,f,s in ((('1 Jan 10:10',lambda k:k.ask(0,0,300000),None)),('5 Jan 01:10',lambda k:k.clear(0,0,100000,0,1),None),('5 Jan 02:10',lambda k:k.refund(0,0,0,100000),stamp),
        ('5 Jan 03:10',lambda k:k.clear(0,0,200000,1,0),None),('5 Jan 05:10',lambda k:k.claim(0,0,0,100000,5,0),None),('5 Jan 07:10',lambda k:k.refund(0,1,0,200000),None),
        ('6 Jan 07:10',lambda k:k.take_back(0,1,200000,2),None),('7 Jan 10:10',lambda k:k.verdict(0,0,100000,1),None)):
        x=f(k)
        for r in (x if isinstance(x,list) else [x]): evs.append((T(w),s,r))
    t=k.g.START_NS
    while t<T('8 Jan 00:00'): evs.append((t,'tick',None)); t+=HOUR
    for t,s,r in sorted(evs,key=lambda e:e[0]):
        if s=='tick': r=tick(t)
        else: r=seal(r[:8]+T(s or t).to_bytes(8,'little')+r[16:])
        for m in ms: m.push(r)
    for n,m in zip('AB',ms): print(stamp,n,'balance',joined_a.Model.ledger(ms[0],0).posted_balance if n=='A' else int.from_bytes(m.t[64*(1+p['A']):64*(1+p['A'])+8],'little',signed=True),'dead',len(m.dlq))
    d=ms[0].disputes(0)[0]; print('   dispute',d.disputed,d.credited,d.refunded,'same tables',bytes(ms[0].t)==bytes(ms[1].t))
play('5 Jan 02:10'); play('5 Jan 05:15'); play('4 Jan 02:10')
