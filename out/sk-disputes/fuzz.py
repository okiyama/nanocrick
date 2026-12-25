import random,sys; sys.path.insert(0,'.')
from model import *
import collections; cnt=collections.Counter()
for seed in range(int(sys.argv[1]),int(sys.argv[2])):
  R=random.Random(seed); cd=R.randint(1,28); start=ed(2028,1,1)+R.randint(0,200); a=A(start,R.randint(60,270),cd,6,opened=R.random()>.05)
  ev=[]; hi=(a.start+a.days)*DAY
  T0=start*DAY; rt=lambda:R.randrange(T0,hi)
  for n in range(6): ev.append((R.randrange(T0,T0+60*DAY),'clearing',(n,R.choice([1500,30000,60000,600000]))))
  for _ in range(R.randint(0,8)): ev.append((rt(),'payment',(R.choice([2500,3000,6000,100000]),)))
  for k in range(6):
    if R.random()<.9: ev.append((rt(),'claim',(k,R.randrange(6),R.choice([1000,30000,700000]),R.choice([1,3]))))
    if R.random()<.7: ev.append((rt(),'verdict',(k,R.choice([1,2]),R.choice([500,30000,700000]))))
  gap=R.randrange(0,a.days); L=R.choice([0,0,3,40]); 
  run(a,ev,skip=lambda S:start+gap<S//DAY<start+gap+L)
  for q in a.d: cnt[q['state']]+=1; cnt['fee']+=q['fee']>0
print(cnt)
# deadlines table
for cdd,r in [(15,(2028,1,10)),(15,(2028,1,15)),(15,(2028,1,16)),(15,(2028,3,16)),(1,(2028,10,2)),(15,(2027,1,16))]: print(cdd,r,dat(resolve(ed(*r),cdd)))
