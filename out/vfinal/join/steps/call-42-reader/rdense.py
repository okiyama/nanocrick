"""Reader's own draw: one purchase in 1-3 parts, 1-3 claims, 2-4 refunds, one or more taken back. Truth = model A on the same records without
the refunds that were taken back (and their take-backs). Usage: JOINED=... rdense.py FIRST N [show SEED]"""
from rh import *
import random, collections
H=HOUR
def draw(seed):
    r=random.Random(seed); S=0; rows=[]   # (hour offset, text, fn, refund or None)
    parts=r.choice((1,1,2,2,3)); xs=[r.choice((50,100,150,200))*1000 for _ in range(parts)]
    base=r.choice((1,2)); days=sorted(r.sample(range(1,9),parts-1)); at=[24*(base-1)+10]+[24*(base-1+d)+r.choice((3,9,11,15)) for d in days]
    ask=sum(xs); rows.append((10,'ask',lambda k:k.ask(0,0,ask),None))
    rows[0]=(at[0]-1,)+rows[0][1:]
    for i,(h,x) in enumerate(zip(at,xs)):
        rows.append((h,'part %d %d'%(i,x),(lambda i,x:lambda k:k.clear(0,0,x,i,int(i<parts-1)))(i,x),None))
    hour=lambda lo:lo+r.choice((1,2,3,5,7,20,24,26,30,48,60))
    nd=r.choice((1,1,2,2,3)); pd=r.randrange(parts)
    cl=[]
    for j in range(nd):
        p=r.randrange(parts); h=hour(at[p]); x=r.choice((50,100,150,200))*1000
        reason=(3,1,3)[j] if j<2 else 3
        cl.append(h); rows.append((h,'claim %d %d part %d reason %d'%(j,x,p,reason),(lambda j,x,p,re:lambda k:k.claim(0,j,0,x,at[p]//24+1,0,p,re))(j,x,p,reason),None))
        if r.random()<.85:
            v=hour(h); y=r.choice((x,x,x,x//2)); w=r.choice((1,1,1,1,2,3))
            rows.append((v,'verdict %d %d %d'%(j,y,w),(lambda j,y,w:lambda k:k.verdict(0,j,y,w))(j,y,w),None))
    nr=r.choice((2,2,3,3,4)); nums=list(range(nr)); r.shuffle(nums)
    for j in nums:
        h=hour(at[0]+r.choice((0,10,24,48))); x=r.choice((10,50,100,150,200))*1000
        rows.append((h,'refund %d %d'%(j,x),(lambda j,x:lambda k:k.refund(0,j,0,x))(j,x),j))
        if r.random()<.5:
            b=h+r.choice((1,2,5,12,20,24)); rows.append((b,'back %d'%j,(lambda j,x:lambda k:k.take_back(0,j,x,2))(j,x),j))
    return rows
def run(rows,make,R=14,sparse=0,**more):
    p={**c.RUN,'R':R,'DAYS':45,'F':4,'D':3,'N':1,**more}; k=c.Records(p); m=make(**p)
    evs=[(k.g.OPEN_NS+1,0,k.open(0,9_000_000,1,0))]
    ts=set()
    for h,_,f,_ in rows:
        x=f(k)
        for q in (x if isinstance(x,list) else [x]): evs.append((k.g.START_NS+h*H+600*10**9,0,q))
        ts.add(k.g.START_NS+(h+1)*H if not sparse else k.g.START_NS+(h//24+1)*24*H)
    for d in range(0,44): ts.add(k.g.START_NS+d*24*H)
    for t in ts: evs.append((t,1,tick(t)))
    for i,(t,s,x) in enumerate(sorted(evs,key=lambda e:(e[0],e[1]))): m.push(x if s else seal(x[:8]+t.to_bytes(8,'little')+x[16:]))
    return m
def judge(rows,**kw):
    a=run(rows,joined_a.Model,**kw); gone=[i for i,q in enumerate(a.refunds(0)) if q.state==2]
    if not gone: return 'nothing taken back',0,a,a
    b=run([x for x in rows if x[3] not in gone],joined_a.Model,**kw)
    if [d.disputed for d in a.disputes(0)]!=[d.disputed for d in b.disputes(0)] : return 'another claim',0,a,b
    if [q.state for i,q in enumerate(a.refunds(0)) if i not in gone]!=[q.state for i,q in enumerate(b.refunds(0)) if i not in gone]: return 'another take-back',0,a,b
    x=a.ledger(0).posted_balance-b.ledger(0).posted_balance
    return ('wrong' if x else 'same'),x,a,b
def tell(rows):
    for h,w,_,_ in sorted(rows,key=lambda r:r[0]): print('   day %d %02d:10 %s'%(h//24+1,h%24,w))
def small(rows,**kw):
    """drop records while the run stays wrong"""
    done=False
    while not done:
        done=True
        for i in range(len(rows)):
            if rows[i][1]=='ask': continue
            t=rows[:i]+rows[i+1:]
            try: w=judge(t,**kw)
            except Exception: continue
            if w[0]=='wrong': rows,done=t,False; break
    return rows
if __name__=='__main__':
    if sys.argv[1]=='show':
        rows=small(draw(int(sys.argv[2]))); tell(rows); w,x,a,b=judge(rows); print(w,x)
        for n,m in (('with',a),('without',b)):
            print(n,'bal',m.ledger(0).posted_balance,[(d.state,d.disputed,d.credited,d.refunded) for d in m.disputes(0)],[(q.state,q.refund_amount,q.debit,q.stays,q.posted_then) for q in m.refunds(0)])
        sys.exit()
    first,n=map(int,sys.argv[1:3]); sp=int(sys.argv[3]) if len(sys.argv)>3 else 0; seen=collections.Counter(); wrong=[]; ab=[]
    for s in range(first,first+n):
        rows=draw(s); w,x,a,_=judge(rows,sparse=sp); seen[w]+=1
        if w=='wrong': wrong.append((s,x))
        if bytes(run(rows,joined_b.Model,sparse=sp).t)!=bytes(a.t): ab.append(s)
    print('seeds',first,first+n-1,'sparse',sp,dict(seen)); print('A/B differ',ab); print('wrong',wrong)
