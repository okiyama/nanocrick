"""lines marked on v5 and not reworded by the line, that speak of versions in some way the 'or higher' pattern does not see"""
import re
from specs3 import *
ts,(b,o,t)=load()
HI=re.compile(r'(?:`R`|[Vv]ersion|`R`\)|`rules_version`|version of \w+|parameters) (?:\w+ ){0,6}?\d(?:, \d)* (?:or|and) higher')
n=0
for i in o:
    if o[i][0]!='x' or (i in t and i in b and t[i][1]!=b[i][1]): continue
    x=o[i][1]
    if re.search(r'or higher|and higher',x) and not HI.search(x): print('ODD',i[len(P):],x[:300])
    if HI.search(x): n+=1; continue
    if re.search(r'every `?R`?\b|(?:every|each|any|all|whatever the|other) (?:rules )?versions?\b|\bnewest version|(?:version|`R`)[^.;]{0,30}\b(?:[6-9]|1\d|2[01])\b|versions? (?:above|beyond|later)|`RULES_VERSIONS`|later version',x): print('??',i[len(P):],x[:700])
print('HI',n)
