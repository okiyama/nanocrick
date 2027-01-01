import sys; sys.dont_write_bytecode=True
sys.path.insert(0, sys.argv[1]+'/gym/card-year/third-model/disputes')
import disputes_refunds as D
def show(name, ev, days, run=D.HIGH, f=None):
    o=D.told(sorted(ev,key=lambda e:e[0]), **run)
    for d in days: print(name, d, {k:v for k,v in o[d].items() if not f or k in f})
F1=[(1,'buy',0,100_000,1),(1,'buy',1,500_000),(26,'claim',0,0,100_000,1,0,0),(30,'refund',0,0,100_000)]
P=[(41,'part',0,100_000,1)]
show('1a',[*F1,(36,'found',0,1,100_000),*P],(36,41))
show('1b',[*F1,(42,'found',0,1,100_000),*P],(41,42))
T=[(1,'buy',0,100_000,1),(1,'buy',1,50_000),(3,'claim',0,0,100_000,1,0,0),(5,'refund',0,0,100_000),(10,'part',0,100_000,1)]
for v in (8,12): show('2 v%d'%v,[*T,(v,'found',0,1,100_000)],(8,9,10,12,31,32,33))
S=[(1,'buy',0,100_000,1),(5,'part',0,50_000,1),(10,'claim',0,0,100_000,1,0,0),(15,'refund',0,0,120_000)]
show('5',[*S,(20,'found',0,1,100_000)],(4,5,10,14,15,16,20,21,24,25))
show('5 nochk',[*S],(15,16,24,25))
Q=[(1,'buy',0,100_000),(1,'buy',1,50_000),(5,'claim',0,0,60_000,1,0),(6,'claim',1,0,40_000,1,0)]
