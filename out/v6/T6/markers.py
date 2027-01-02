"""markers.py WORKTREE open|x: sets the lines of reopened.txt to [ ] or to [x], nothing else"""
import sys,os
from specs3 import *
m=' ' if sys.argv[2]=='open' else 'x'; old='x' if m==' ' else ' '
R={P+l.split('\t')[0] for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'reopened.txt'))}; n=0
for f in tree(V5):
    p=f'{sys.argv[1]}/{f}'; out=[]
    for l in open(p).read().split('\n'):
        g=L.match(l)
        if g and g[2] in R and g[1]==old: l=f'- [{m}]'+l[5:]; n+=1
        out.append(l)
    open(p,'w').write('\n'.join(out))
print(n,'of',len(R))
