import sys; sys.path.insert(0,'..')
from ed import *; from ed import T
R='rules/'
S=R+'stand-in-complete-specs.md'
for a,b,c in (('LIFE-008','LIFE-152','STANDIN-116'),('TOKEN-062','LIFE-162','STANDIN-138'),('LIFE-101','LIFE-191','STANDIN-166'),('LIFE-105','LIFE-197','STANDIN-179')): txt(S,f'| `{a}` | `{c}` |',f'| `{b}` | `{c}` |')
txt(S,'| `LIFE-113`, `TOKEN-077` | `STANDIN-170` |','| `LIFE-210` | `STANDIN-170` |')
txt(S,'| `LIFE-112` | `STANDIN-169` |','| `LIFE-112`, for a purchase of one approval | `STANDIN-169` |')
txt(R+'tokens-specs.md','One that says "is 12 to 16" has its counterpart in `stand-in-complete-specs.md`,','`TOKEN-062` and `TOKEN-077` end at 12 and have their counterparts in `approval-kinds-specs.md`, and a line that cites one of them means that one where `R` is 13 or higher. One that says "is 12 to 16" has its counterpart in `stand-in-complete-specs.md`,')
txt(R+'front-of-path-specs.md','has its counterpart for version 12 in `tokens-specs.md`, and one that says "is 10 to 19"','has its counterpart for version 12 in `tokens-specs.md`, one that says "is 10 to 12" that for version 13 in `approval-kinds-specs.md`, and one that says "is 10 to 19"')
txt(R+'refunds-specs.md','A line that says "is 9 or 10" has its counterpart for 11 and higher in','`REFUND-023` says "is 9 to 12"; its counterpart for 13 and higher is `LIFE-149`. A line that says "is 9 or 10" has its counterpart for 11 and higher in')
K=R+'approval-kinds-specs.md'
txt(K,'A line of an earlier version that ends at 12 has its counterpart here also where a line of a later version cites it.','A line there that ends at 12 has its counterpart here (the table at the end), and a line that cites such a line, or one that ended earlier and leads to it, means the counterpart where `R` is 13 or higher. A line here that says "is 13 to 16" has its counterpart for version 17 in `stand-in-complete-specs.md`, and a line that cites it means that one where `R` is 17 or higher.')
rows='''LIFE-008|LIFE-152
LIFE-029|LIFE-193
LIFE-032|LIFE-195
LIFE-033|LIFE-196
LIFE-057|LIFE-151
LIFE-072, for the order of the rules|LIFE-163
LIFE-073|LIFE-164
LIFE-082|LIFE-176, LIFE-177
LIFE-087|LIFE-181
LIFE-091|LIFE-183, LIFE-215, LIFE-216
LIFE-092|LIFE-184
LIFE-094|LIFE-188
LIFE-095|LIFE-189
LIFE-101|LIFE-191
LIFE-102|LIFE-192
LIFE-103|LIFE-194
LIFE-105|LIFE-197
LIFE-109|LIFE-198
LIFE-112|LIFE-209
REFUND-023|LIFE-149
FRONT-005|LIFE-139
FRONT-010|LIFE-143
TOKEN-062|LIFE-162
LIFE-113, TOKEN-077|LIFE-210'''
import re
q=lambda s: re.sub(r'([A-Z]+-\d+)',r'`\1`',s)
T[D+K]=T[D+K].rstrip('\n')+'\n\n## Lines of other files that end at version 12\n\n| Line | Its counterpart where `R` is 13 or higher |\n|---|---|\n'+''.join('| %s | %s |\n'%tuple(map(q,r.split('|'))) for r in rows.split('\n'))
save()
