import sys; sys.path.insert(0,'..')
from ed import *
txt('rules/rules-specs.md','or "7 to 12" has a counterpart there; every other line that holds at version 7 holds at version 13 as well. No rules have a number from 8 to 12.','or "7 to 12" has a counterpart there; every other line that holds at version 12 holds at version 13 as well.')
for f in ('card-numbers','entry-limits'): txt(f'rules/{f}-design.md','numbers 13 to 16, 18 and 19','numbers 14 to 16, 18 and 19')
S='rules/stand-in-complete-design.md'
txt(S,'at versions 12 and 17, byte for byte,','at versions 13 and 17, byte for byte,')
txt(S,'100 versions 12 and 17,','100 versions 13 and 17,')
R='rules/rules-design.md'
txt(R,'| 13 | version 7 and `approval-kinds-design.md`','| 13 | version 12 and `approval-kinds-design.md`')
txt(R,'From 117 on `approval-kinds-design.md`: all of version 13,','From 131 on `approval-kinds-design.md`: all of version 13,')
E='engine/engine-design.md'
txt(E,'[u32; 15]','[u32; 16]',3)
txt(E,'// 13 to 16, 18 and 19 name no version','// 14 to 16, 18 and 19 name no version')
save()
