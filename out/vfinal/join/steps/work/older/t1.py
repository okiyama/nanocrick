import sys; sys.path.insert(0, sys.argv[1]+'/gym/card-year/third-model/disputes'); sys.dont_write_bytecode=True
import disputes_refunds as D
def run(ev):
    out={}
    def look(m,day):
        l=m.ledger(0); out[day]=(l.posted_balance,l.interest_sum,l.grace,[ (d.state,d.credited,d.fee_credited,d.interest_credited) for d in m.disputes(0)])
    m=D.play(ev,look=look,**D.HIGH); return m,out
B=[(1,'buy',0,100_000,1),(1,'buy',1,50_000)]
for v in (None,8,12):
    ev=[*B,(3,'claim',0,0,100_000,1,0,0),(5,'refund',0,0,100_000),(10,'part',0,100_000,1)]
    if v: ev.append((v,'found',0,1,100_000))
    m,o=run(sorted(ev,key=lambda e:e[0]))
    print(v,[ (d,o[d]) for d in (8,9,10,12,23,24,25,31,32,33,34,40,60,61,62) if d in o])
