import sys
U='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/gym/card-year/third-model/joined/'
sys.path.insert(0,U)
import joined_misread as m
for w in 'AB':
    text=open(U+'joined_%s.py'%w.lower()).read()
    for name,v,line,*ed in getattr(m,w):
        for old,new in ed:
            if text.count(old)!=1: print(w,name,v,line,text.count(old),repr(old)[:120])
