"""Five owed bits in the top of a u48 (rules-design 5.6 as proposed) against the plain set definition."""
import random
TOP=43; MASK=(1<<TOP)-1
def step(w,nxt,m,x):
    owed,s=w>>TOP,w&MASK
    if m>=nxt:
        d=m+1-nxt
        # numbers skipped by the jump are nxt..m-1; bit k is m-1-k
        new=0
        for k in range(5):
            n=m-1-k
            if n<0: continue
            if n>=nxt: new|=1<<k
            elif n==nxt-1: pass
            else:
                j=nxt-2-n
                if j<5 and owed>>j&1: new|=1<<k
        # closed form
        cf=(((owed<<1)|0) if d==1 else ((owed<<1)<<(d-1))|((1<<(d-1))-1) if d<=5 else 31)&31
        if m<5: cf&=(1<<m)-1 if m<5 else 31
        assert cf==new,(owed,nxt,m,bin(cf),bin(new))
        return (new<<TOP)|(s+x),m+1,True
    k=nxt-2-m
    if 0<=k<5 and owed>>k&1: return ((owed&~(1<<k))<<TOP)|(s+x),nxt,True
    return w,nxt,False
r=random.Random(1); lost=0; late=0; n=0
for t in range(20000):
    w=nxt=0; seen=set(); hi=-1
    for _ in range(40):
        m=r.choice([max(0,hi+r.randint(-9,9)),r.randint(0,12),hi+1]); x=r.randint(1,99_999_999); n+=1
        want = m not in seen and (m>hi or hi-m<=5)
        w,nxt,got=step(w,nxt,m,x); assert got==want,(m,hi,seen,got,want)
        if got: seen.add(m); late+=m<hi
        elif m not in seen: lost+=1
        hi=max(hi,m); assert nxt==hi+1
        if r.random()<.2: w&=~MASK      # a settlement step
    assert (w>>TOP)==sum(1<<k for k in range(5) if hi-1-k>=0 and hi-1-k not in seen)
# in order leaves 0
w=nxt=0
for m in range(65535):
    w,nxt,g=step(w,nxt,m,99_999_999); assert g and w>>TOP==0
print('ok',n,'late credited',late,'lost',lost,'greatest sum',w,'2^43',1<<43,'2^43-1-sum',(1<<43)-1-w)
