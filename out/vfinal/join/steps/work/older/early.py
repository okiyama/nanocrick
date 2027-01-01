import sys; sys.path.insert(0,'.')
import numbers_world as w
p=w.resolved; h=w.tw.holdings(p)
for c in (21,22,23,41,42,43,44,50):
    print(c,len(h),sum(w.Draw(p['seed'],c,a,k).chance(p['early']) for a,k in h), sum(w.Draw(p['seed'],c,a,k).chance(300) for a in range(1000) for k in (1,2,3)))
print(p['seed'],p['accounts'], sorted(h)[:5])
