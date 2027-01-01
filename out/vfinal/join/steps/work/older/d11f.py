import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
f='world/world-design.md'
sub('WORLD-1805',"mutation kinds 65 to 94, 164","mutation kinds 65 to 94, 106 to 115, 164")
txt('world/world-specs.md',"the mutation kinds 65 to 94, 164 to 173 and 188 to 193, for","the mutation kinds 65 to 94, 106 to 115, 164 to 173 and 188 to 193, for")
txt(f,"**The kinds 65 to 94, 164 to 173 and 188 to 193 at this version**","**The kinds 65 to 94, 106 to 115, 164 to 173 and 188 to 193 at this version**")
save()
