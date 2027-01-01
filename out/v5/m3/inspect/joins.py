# Per file: lines one side added/removed against the merge base that the result does not carry.
import subprocess as s,sys
from collections import Counter
def g(*a): return s.run(["git",*a],capture_output=True,text=True,check=True).stdout
B,P1,P2,R=sys.argv[1:5]
def show(r,f):
    p=s.run(["git","show",f"{r}:{f}"],capture_output=True); return p.stdout if p.returncode==0 else None
L=lambda b:Counter((b or b'').decode('utf8','replace').split('\n'))
fs=sorted(set(g("diff","--name-only","--no-renames",B,P1).split())|set(g("diff","--name-only","--no-renames",B,P2).split())|set(g("diff","--name-only","--no-renames",B,R).split()))
n=Counter()
for f in fs:
    b,p,q,r=(show(x,f) for x in (B,P1,P2,R))
    if p==b: k="p2-only" if r==q else "P2-ONLY BUT DIFFERS"
    elif q==b: k="p1-only" if r==p else "P1-ONLY BUT DIFFERS"
    else: k="both"
    n[k]+=1
    if "DIFFERS" in k or k=="both":
        lb,lp,lq,lr=map(L,(b,p,q,r)); print("##",k,f)
        # multiset three-way expectation
        for l in set(lb)|set(lp)|set(lq)|set(lr):
            e=lb[l]+(lp[l]-lb[l])+(lq[l]-lb[l])
            if lp[l]-lb[l]==lq[l]-lb[l]: e=lp[l]
            if lr[l]!=e: print(f"   expect {e} got {lr[l]}: {l[:170]}")
print(dict(n))
