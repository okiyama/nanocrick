import re,sys
from specs3 import *
ts,(b,o,t)=load()
U=re.compile(r'or higher|or above|and higher|or more recent|[Ff]rom (?:rules )?version \d+ on|or later version|every rules version|each rules version|any rules version|every version|(?:not|other than) (?:\d|version)|at least \d+ (?:,|when)|highest',re.I)
n={0:0,1:0}
for i in o:
    if o[i][0]!='x': continue
    txt=o[i][1] if i not in t or o[i][1]!=b.get(i,(0,o[i][1]))[1] else t[i][1]
    if U.search(txt):
        rw=i in t and i in b and t[i][1]!=b[i][1]; n[rw]+=1
        if not rw or len(sys.argv)>1: print(i[len(P):],'|','R' if rw else '-','|',txt)
print(n)
