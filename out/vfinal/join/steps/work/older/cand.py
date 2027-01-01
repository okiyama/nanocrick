import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from reqs import *
H=lines('cc/line'); V=lines('cc/line-in-v12-text'); F=lines('cc/line-in-fop-text')
print('ended by v12 at 11; the line has:')
for k in V:
    if k in F and V[k]!=F[k] and bound(V[k])[1]==11 and bound(F[k])[1]!=11: print(k,bound(H[k]) , '' if bound(H[k])[1] is None else 'DOUBLY')
