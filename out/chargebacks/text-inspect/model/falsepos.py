"""The author's checker, VB10 to VB13 included, over right tables of my own streams: any violation is a false alarm (or the base's VI5)."""
import sys,collections; from gen import *
bad=collections.Counter(); n=0
for seed in [*range(2000,2020),*range(5003,5023)]:
    p,recs,C=build(seed); v=cc.judged(dic(p),recs); n+=1
    for x in v: bad[x]+=1
    if v: print(seed,v,flush=True)
print(n,'streams',dict(bad))
