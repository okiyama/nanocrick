import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
V=re.compile(r'\b12,? (or|and|nor) 17\b(?!,? (?:and|or) 20)')
tot=0
for f in ('world/world-design.md','world/world-specs.md','engine/engine-design.md','engine/engine-specs.md','proof/proof-design.md','proof/proof-specs.md'):
    t=open(subs.D+f).read()
    t,a=re.subn(r'neither 12 nor 17\b','none of 12, 17 and 20',t)
    t,k=V.subn(lambda m:'12, 17 '+m[1]+' 20',t); tot+=k+a
    open(subs.D+f,'w').write(t)
print('lists',tot)
W,WS='world/world-design.md','world/world-specs.md'; L='WORLD-'
for i in ('1017','1001','1018','1019'): line(WS,L+i,'rules version is 12 or 20,','rules version is 12,')
line(WS,L+'1425','of another rules version than 17,','of another rules version than 17 and 20,')
for i in ('1426','1428'): line(WS,L+i,'arameters of rules version 17','arameters of rules version 17 or 20')
for i in (1433,1434,1435,1436,1437,1438,1439,1440,1441,1442,1452): line(WS,L+str(i),'Where the rules version is 17,','Where the rules version is 17 or 20,')
line(WS,L+'1454','whose `rules_version` is not 17 has','whose `rules_version` is neither 17 nor 20 has')
line(WS,L+'1455','whose `rules_version` is 17 lacks','whose `rules_version` is 17 or 20 lacks')
line(WS,L+'1456','manifest of rules version 17 has','manifest of rules version 17 or 20 has')
for i in range(1458,1466): line(WS,L+str(i),"manifest's rules version is 17,","manifest's rules version is 17 or 20,")
line(WS,L+'1465','names for 17 that','names for it that')
line(WS,L+'1466',"manifest's rules version is not 17,","manifest's rules version is neither 17 nor 20,")
line(WS,L+'1468','of a rules version other than 17 names','of a rules version other than 17 and 20 names')
for i in ('1469','1470'): line(WS,L+i,'base stream has rules version 17,','base stream has rules version 17 or 20,')
line(WS,L+'1471','of a rules version 17 base','of a rules version 17 or 20 base')
line(WS,L+'1472','rules version is 17 and the caller','rules version is 17 or 20 and the caller')
line(WS,L+'109','W37 where it is 17,','W37 where it is 17 or 20,')
print('bad',subs.bad)
