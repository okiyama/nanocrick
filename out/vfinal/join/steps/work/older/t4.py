import sys; sys.dont_write_bytecode=True
sys.path.insert(0, 'gym/card-year/third-model/disputes')
import disputes_refunds as D
bad=D.cases()[1]
for b in bad: 
    if b[-1]!='is not in the text': print(b)
H=D.HALVES(1,0); R=(10,'refund',0,0,30_000)
T=[(1,'buy',0,100_000,1),(1,'buy',1,50_000)]
for v,p in ((11,12),(20,12)):
    o=D.told(sorted([*T,*H,R,(p,'part',0,30_000,1),(v,'found',0,1,60_000),(v,'found',1,1,40_000)],key=lambda e:e[0]),**D.HIGH)
    print(v,{k:o[20][k] for k in('credited','second','posted_balance')})
