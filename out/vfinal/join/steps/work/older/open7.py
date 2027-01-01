import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from reqs import *
H=lines('cc/line'); V=lines('cc/line-in-v12-text'); F=lines('cc/line-in-fop-text')
# WORLD/PROOF/ENGINE lines of 7-10 that name one version or end at 10 or below: what must get 12 or a counterpart
for k in H:
    if k in V and k in F and H[k]==F[k]: continue
    if k.startswith('RULES'): continue
    b=bound(H[k])
    if k not in V and (re.search(r'\b(7|8|9),? (or|and) ',H[k]) or b[0]==b[1]): print(k,b,H[k][:420])
