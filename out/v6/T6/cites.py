"""cites.py WORKTREE: lines still [x] that name no version above 5 themselves, but defer to a section ("the table of §11.4") whose text the merge changed"""
import sys,os,re
from specs3 import *
W=sys.argv[1]; fs=[f for f in git('ls-tree','-r','--name-only',V5,'--',D).split() if f.endswith('-design.md')]
def secs(s):
    out,cur={},None
    for l in s.split('\n'):
        m=re.match(r'#{2,3} (\d+(?:\.\d+)?)\.? ',l)
        if m: cur=m[1]; out[cur]=[]
        elif cur: out[cur].append(l)
    return out
old={f.split('/')[-1]:secs(git('show',f'{V5}:{f}')) for f in fs}; new={f.split('/')[-1]:secs(open(f'{W}/{f}').read()) for f in fs}
n=0
for f in tree(V5):
    for l in open(f'{W}/{f}').read().split('\n'):
        m=L.match(l)
        if not m or m[1]!='x': continue
        for d,s in re.findall(r'`(?:\.\./\w+/)?([\w-]+-design\.md)` §(\d+(?:\.\d+)?)',m[3]):
            if d in old and s in old[d] and old[d][s]!=new[d].get(s):
                add=[x for x in new[d][s] if x not in old[d][s]]; rem=[x for x in old[d][s] if x not in new[d][s]]
                if add: n+=1; print(m[2][len(P):],d,'§'+s,'added',len(add),'gone',len(rem)); break
print(n)
