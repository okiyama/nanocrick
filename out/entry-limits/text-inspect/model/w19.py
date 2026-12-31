import sys,collections
sys.path.insert(0,sys.argv[1]); import entry_world as e
from entry_a import u
DAY=86400*10**9
def w19(recs,hold):
    ticks=[(i,u(r,8,8)) for i,r in enumerate(recs) if r[22]==0xFC]; first={}; bad=[]; n=0
    import bisect
    ix=[t[0] for t in ticks]
    for i,r in enumerate(recs):
        if r[22]!=1: continue
        k=u(r,20,2)
        if k==2: first.setdefault(u(r,68,4),i)
        if k==4:
            n+=1; q=u(r,68,4); j=bisect.bisect(ix,first[q])
            if j>=len(ticks): continue
            B=ticks[j][1]; end=None
            for (z,S) in ticks[j:]:
                if S%DAY==0 and S>=B+hold*DAY: end=(z,S); break
            if end and i>end[0]: bad.append(q)
    return n,len(bad)
for h in (2,3,5,7):
    p={**e.limited,'hold':h}; recs,par,n=e.generate(p)
    print('hold',h,'records',len(recs),'clearings, breaking W19',w19(recs,h),flush=True)
    f=e.floor(p)
    for k,v in f.items():
        if k not in('ingress sha256',): print('   ',k,v,flush=True)
