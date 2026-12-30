"""Every opening day against every cycle day, expected value from python's own calendar and the regulation (statement at least 21 days before a due date that is the same number each month).
Not from the author's model. Compared: my model run on real streams, one account per cycle day, TICK at each midnight or every 12 hours."""
import sys, datetime as dt, collections
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0]+'/model'); sys.dont_write_bytecode=True
from cardrules import *; from cardrules.records import *
E0=dt.date(1970,1,1); ed=lambda d:(d-E0).days
def due_no(c): return c+23 if c<=5 else c-5
def expected(o,c):
    d=o+dt.timedelta(1)
    while d.day!=c: d+=dt.timedelta(1)
    cut=d+dt.timedelta(1); u=cut+dt.timedelta(21)
    while u.day!=due_no(c): u+=dt.timedelta(1)
    return d,cut,u
def table(start,days,extra=70):
    ln=collections.Counter(); gap=collections.Counter(); n=0
    for k in range(-1,days):
        o=start+dt.timedelta(k)
        for c in range(1,29):
            d,cut,u=expected(o,c); ln[(d-o).days]+=1; gap[(u-cut).days]+=1; n+=1
            assert (u-cut).days>=21
    return n,dict(sorted(ln.items())),dict(sorted(gap.items()))
def run(start,days,total,hours):
    """real streams: for each opening day k, 28 accounts, cycle days 1..28, a purchase in the opening window; compare first statement"""
    bad=0;n=0;none=0
    for k in range(-1,days):
        p=Params(28,ed(start),total,1,1,7,3000,4100,7); o=start+dt.timedelta(k); t0=p.START_DAY*DAY_NS
        m=Model(18,p); H=3600*10**9; topen=ed(o)*DAY_NS+13*H; m_ticks=[t0+i*hours*H for i in range(total*24//hours+1)]; done=False
        hi=ed(o)+33
        for t in m_ticks:
            if not done and t>topen:
                for a in range(28):
                    assert m.apply(account_open(p,a,topen,50000,a+1))=='accepted'
                done=True
            if t//DAY_NS>hi: break
            if t<topen-2*DAY_NS and t%(20*DAY_NS): continue      # skip quiet ticks before the opening (days are closed later, nobody is open)
            m.apply(tick(t))
        last=m.world.last_settle_ns//DAY_NS
        for a in range(28):
            d,cut,u=expected(o,a+1); n+=1; l=m.ledger(a); s=m.statement(a,0)
            assert l.opening_day==ed(o)-p.START_DAY+2
            if ed(d)<last:
                if (s.closing_day,s.cut_day,s.due_day)!=(ed(d),ed(cut),ed(u)): bad+=1
            else: none+=1; bad+= l.cycles_closed!=0
    return n,bad,none
if __name__=='__main__':
    for y in (2028,2027,2026):
        s=dt.date(y,1,1); D=(dt.date(y+1,1,1)-s).days; print(y,*table(s,D),flush=True)
    print('runs 2028, all 367 opening days, range of 400 days, tick each 24 h',run(dt.date(2028,1,1),366,400,24),flush=True)
    print('range starting 15 Jan 2028, 60 opening days with 29 Feb, tick each 6 h',run(dt.date(2028,1,15),60,100,6),flush=True)
