"""A draw in which the last part is posted after the take-backs: two claims, two or three refunds with shuffled numbers, verdicts before or after that part. rlate.py FIRST N: how many are wrong, a step an hour
and a step a day; of the wrong ones, how many stay wrong when the refunds of one day go by their stamp."""
from rdense import *
import cured
STAMP=cured.make(cured.BY_NUMBER)       # call 43: the copy that goes by the numbers, as before
def late(seed):
    r=random.Random(seed); A=r.choice((100,200,300))*1000; rows=[(9,'ask',lambda k:k.ask(0,0,A+200000),None),(10,'part',lambda k:k.clear(0,0,A,0,1),None)]
    hour=lambda a,b:24*r.randrange(a,b)+r.choice((1,3,5,7,9,11,13,15,17))
    for j in (0,1):
        x=r.choice((50,100,150,200))*1000; h=hour(1,4); v=max(h+2,hour(2,9)); re=(3,1)[j]
        rows.append((h,'claim %d %d'%(j,x),(lambda j,x,re:lambda k:k.claim(0,j,0,x,1,0,0,re))(j,x,re),None))
        rows.append((v,'verdict %d %d'%(j,x),(lambda j,x:lambda k:k.verdict(0,j,x,1))(j,x),None))
    nums=list(range(r.choice((2,3)))); r.shuffle(nums); g=r.choice(nums)
    for j in nums:
        h=hour(1,5); x=r.choice((10,50,100,150,200))*1000
        rows.append((h,'refund %d %d'%(j,x),(lambda j,x:lambda k:k.refund(0,j,0,x))(j,x),j))
        if j==g: rows.append((h+r.choice((3,12,24)),'back %d'%j,(lambda j,x:lambda k:k.take_back(0,j,x,2))(j,x),j))
    rows.append((24*r.choice((5,6,7))+2,'last part',lambda k:k.clear(0,0,200000,1,0),None)); return rows
if __name__=='__main__' and sys.argv[1]=='old':
    first,n=map(int,sys.argv[2:4]); keep=joined_a.Model; got=[]
    for s in range(first,first+n):
        rows=late(s); joined_a.Model=STAMP; o=judge(rows)[:2]; joined_a.Model=keep; q=judge(rows)[:2]
        if o!=q: got.append((s,'by number',o,'by stamp',q))
    print('seeds',first,first+n-1,'differ between the two orders:',got); sys.exit()
if __name__=='__main__':
    first,n=map(int,sys.argv[1:3])
    for sp in (0,1):
        seen=collections.Counter(); w=[]; still=0
        for s in range(first,first+n):
            rows=late(s); q=judge(rows,sparse=sp); seen[q[0]]+=1
            if bytes(run(rows,joined_b.Model,sparse=sp).t)!=bytes(q[2].t): seen['A and B differ']+=1
            if q[0]=='wrong':
                w.append((s,q[1])); keep=joined_a.Model; joined_a.Model=STAMP
                still+=judge(rows,sparse=sp)[0]=='wrong'; joined_a.Model=keep
        print('one step a day' if sp else 'a step after each record',dict(seen),'wrong by number too',still,'for the cardholder',sum(x<0 for _,x in w),'against him',sum(x>0 for _,x in w),'largest',max((abs(x) for _,x in w),default=0),w[:14],flush=True)
        for s,_ in w[:3]: print('  seed',s); tell(small(late(s),sparse=sp))
