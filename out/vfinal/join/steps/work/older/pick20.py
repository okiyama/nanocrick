import sys,time
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join/line20/gym/card-year/third-model/entry-limits')
import entry_world as w
keys=('the points alone, a thief','the points alone, another','approved after the close, on an account whose points had refused one','the network approves above the ceiling','the network approves with the points used up','proven and approved above every ceiling','proven and approved where the points refused one before, in one cycle','approved by a virtual card only because something came back',*('points used, and then code %d'%k for k in (2,5,9,10)),*('the ceiling alone, mode %d'%k for k in (3,4,5,6)))
def show(name,d):
    t=time.time(); fl=w.floor({**w.limited,**d}); e={s:v for (s,_),v in fl['marked approvals at the end, state and flags'].items()}
    v=[fl.get(k,0) for k in keys]+[e.get(2,0),e.get(4,0)]
    print(name,'ALL' if all(v) else '',v,round(time.time()-t,1),flush=True)
for v in (820,780,750,700,650,600): show('use=%d'%v,dict(use=v))
for u in (800,750,700,650):
    for k,v in (('misuse',200),('points',10),('points',12),('keyed_top',5000)): show('use=%d %s=%d'%(u,k,v),{'use':u,k:v})
