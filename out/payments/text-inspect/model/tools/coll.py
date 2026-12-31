from lines import *
from collections import defaultdict
base,_=lines('c73a4fde')
v7,_=lines(A); v8,_=lines(B); v6,d6=lines('cc/v6-text')
n7={k for k in v7 if k not in base}; n8={k for k in v8 if k not in v7}; n6={k for k in v6 if k not in base}
def rng(s):
    g=defaultdict(list)
    for k in s: p,n=k[12:].rsplit('-',1); g[p].append(int(n))
    o=[]
    for p in sorted(g):
        v=sorted(g[p]); r=[]; 
        for x in v:
            if r and r[-1][1]==x-1: r[-1][1]=x
            else: r.append([x,x])
        o.append(p+': '+', '.join(f'{a:03d}-{b:03d}' if a!=b else f'{a:03d}' for a,b in r)+f' ({len(v)})')
    return '\n  '.join(o)
print('v6 new',len(n6),d6,'\n ',rng(n6)); print('v7 new',len(n7),'\n ',rng(n7)); print('v8 new',len(n8),'\n ',rng(n8))
print('6&8\n ',rng(n6&n8)); print('6&7\n ',rng(n6&n7))
c6={k for k in base if k in v6 and base[k]!=v6[k]}; c8={k for k in v7 if k in v8 and v7[k]!=v8[k]}; c7={k for k in base if base[k]!=v7.get(k)}
print('changed by 6',len(c6),'by 7',len(c7),'by 8',len(c8),'6&8',len(c6&c8),'6&7',len(c6&c7),'6&(7|8)',len(c6&(c7|c8)))
print('changed by 6 and 8 excluding pure lists',[k[12:] for k in sorted(c6&c8)])
