from trial import *
first,N=map(int,sys.argv[1:3]); res=collections.Counter(); ex=[]
for seed in range(first,first+N):
    for two,multi in ((0,0),(0,1),(1,0),(1,1)):
        a=run(draw(random.Random(seed),two,multi))
        for q in a.refunds(0):
            if q.state==2:
                off=q.refund_amount-q.debit; k='above' if q.stays>off else 'below' if q.stays<-q.debit else 'neg' if q.stays<0 else 'pos' if q.stays else '0'
                res[k]+=1
                if k in('above','below'): ex.append((seed,two,multi,q.stays,off,q.debit))
        for d in a.disputes(0):
            if d.refunded>d.disputed-d.credited: res['refunded above']+=1; ex.append((seed,two,multi,'D'))
print(dict(res),ex[:10])
