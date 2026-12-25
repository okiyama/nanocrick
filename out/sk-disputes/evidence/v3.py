import sys; sys.path.insert(0,sys.argv[1])
import compare,streams,model_a,model_b
n=0
for seed in range(150):
    st=streams.make(seed); st['records']=[r for r in st['records'] if r[0] not in('claim','verdict')]
    a,_=compare.run(st); q=dict(st['params'],R=3); q.pop('D'); p=model_a.Params(**q); b=model_a.Model(p); c=model_b.Model(**q)
    for raw in compare.encode(p,st['records']): b.push(raw); c.push(raw)
    x,y=bytearray(a.image()),b.image(); assert y==bytes(c.t); assert not any(x[len(y):])
    for i in range(p.P0,p.D0): x[64*i+51]=0
    assert bytes(x[:len(y)])==y and a.egress==b.egress and a.dlq==b.dlq,seed; n+=1
print(n,'streams without dispute legs: R = 3 and R = 4 equal but for posted_cycle')
