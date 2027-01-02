from cure import *
import re
class Rec:                                                   # names the events of a drawn run
    def __init__(s,k): s.k=k; s.log=[]
    def __getattr__(s,n):
        f=getattr(s.k,n)
        if not callable(f) or n in('rec',): return f
        def g_(*a,**kw):
            s.log.append((n,a)); return f(*a,**kw)
        return g_
def names(rows):
    out=[]; k=c.Records({**c.RUN,'R':14,'DAYS':31,'F':3,'D':3,'N':1})
    for t,f,z in sorted(rows,key=lambda x:x[0]):
        w=Rec(k); f(w); d=(t-ns('1 Jan 00:00'))/DAY+1; out.append('%.2f %s%s%s'%(d,w.log[0][0],w.log[0][1],'' if z is None else ' r%d'%z))
    return out
if __name__=="__main__": two,multi=int(sys.argv[1]),int(sys.argv[2])
for seed in map(int,sys.argv[3:]) if __name__=="__main__" else ():
    rows=draw(random.Random(seed),two,multi); a=run(Posted,rows); n=run(Now,rows)
    gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]
    b=run(Now,[x for x in rows if x[2] not in gone])
    print('=====',seed,'cure',a.ledger(0).posted_balance,'now',n.ledger(0).posted_balance,'without',b.ledger(0).posted_balance)
    print('   '+'\n   '.join(names(rows)))
    for nme,m in (('cure',a),('without',b)):
        print('  ',nme,[(d.state,d.disputed,'cred',d.credited,'refd',d.refunded,'on',d.opened_on+1,d.credited_on+1) for d in m.disputes(0)],[(q.state,q.refund_amount,'deb',q.debit,'stays',q.stays,q.credited_day-m.START_DAY+1) for q in m.refunds(0) if q.legs])
