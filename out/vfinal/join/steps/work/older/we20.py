import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
D_,S_='engine/engine-design.md','engine/engine-specs.md'; I='ENGINE-'
l=lambda i,a,b: line(S_,I+i,a,b)
l('OPS-173','`R` is 10 or higher','`R` is 10 to 19')
for i in ('OPS-354','OPS-355','TICK-221','TICK-223','TICK-224'): l(i,'Where `R` is 17 or higher','Where `R` is 17 to 19')
l('SETTLE-266','are neither 6 nor 12 be noted','are none of 6, 11 and 12 be noted')
l('RUN-444','whose rules version 17 manifest','whose rules version 17 or 20 manifest')
l('OPS-421','at `R` = 12','at `R` = 17')
l('OPS-422','that it sets at `R` = 12','that it sets at `R` = 17')
l('OPS-423','slot as at `R` = 12,','slot as at `R` = 17,')
l('OPS-425','it logs at `R` = 12','it logs at `R` = 17')
l('OPS-427','it writes at `R` = 12','it writes at `R` = 17')
l('OPS-430','whose `op_scratch[0]` is not 1 and','whose `op_scratch[0]` is 2 and')
l('TICK-271','it leaves it at `R` = 12 for','it leaves it at `R` = 17 for')
l('RUN-491','return what they return for 12','return what they return for 17')
l('RUN-492','an unsigned one at 12, and every other byte at 20 as at 12','an unsigned one at 12 and 17, and every other byte at 20 as at 17')
l('RUN-493','accepts them with `R` = 12, `ENTRY','accepts them with `R` = 17, `ENTRY')
l('RUN-493','as at `R` = 12.','as at `R` = 17.')
t=open(subs.D+S_).read(); k=t.index('| Line | Its counterpart where `R` is 20 or higher |'); e=t.index('\n\n',k)
O='NC-GYM-CARD-ENGINE-'
rows=[('OPS-013','OPS-430'),('OPS-173','OPS-427'),('OPS-219','OPS-425'),('OPS-354','OPS-422'),('OPS-355','OPS-423'),('TICK-042','TICK-271'),('TICK-221','TICK-271'),('TICK-223','TICK-271'),('TICK-224','TICK-271')]
print(t[k-900:k])
t=t[:k]+'| Line | Its counterpart where `R` is 20 or higher |\n|---|---|\n| `%sOPS-013` | `%sOPS-430` |\n| `%sOPS-173` | `%sOPS-427` |\n| `%sOPS-219` | `%sOPS-425` |\n| `%sOPS-354` | `%sOPS-422` |\n| `%sOPS-355` | `%sOPS-423` |\n| `%sTICK-042`, `%sTICK-221`, `%sTICK-223`, `%sTICK-224` | `%sTICK-271` |'%((O,)*15)+t[e:]
open(subs.D+S_,'w').write(t)
sub(D_,('pub const RULES_VERSIONS: [u32; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17]; // 11 and 13 to 16 name no version','pub const RULES_VERSIONS: [u32; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, 20]; // 11, 13 to 16, 18 and 19 name no version'),
 ('pub const RULES_VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 10, 12, 20];','pub const RULES_VERSIONS: [u32; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, 20];'),
 ('A run of version 20 is as one of version 12, but for','A run of version 20 is as one of version 17, but for'),
 ('A run of version 20 has the operators of version 12, in the same order,','A run of version 20 has the operators of version 17, in the same order,'),
 ('For an `AUTH_DECIDE` whose `op_scratch[0]` is not 1 and whose request number','For an `AUTH_DECIDE` whose `op_scratch[0]` is 2 and whose request number'),
 ('| 2 to 6 | as at `R = 12` (§16.3) |','| 2 to 6 | as at `R = 17` (§21) |'),
 ('nothing else changes the byte at intake (`NC-GYM-CARD-ENGINE-OPS-423`).','nothing else changes the byte at intake (`NC-GYM-CARD-ENGINE-OPS-423`). A request with the note 7 is an answer in time like any other: it marks an open block of stand-in as one with the note 1 does.'),
 ('the order is virtual card good, open account, presentation, request limit, entry limit, controls of the virtual card, funds. On 7 it makes the first four of these tests as on 1,','the order is virtual card good, open account, request limit, entry limit, controls of the virtual card, funds. On 7 it makes the first three of these tests as on 1,'),
 ('`RecordKind::all(20)` is `RecordKind::all(12)`','`RecordKind::all(20)` is `RecordKind::all(17)`'),
 ('- **Parameters.** Those of version 12 and the five of','- **Parameters.** Those of version 17 and the five of'),
)
print('bad',subs.bad)
