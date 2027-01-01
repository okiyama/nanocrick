import sys; sys.path.insert(0,'..')
from ed import *
txt('decisions/authorization-kinds.md','and no invariant could compare the sum of the requests with what was approved (C3)','and the invariant that sets the sum of the requests equal to what was approved (VK10) could only give bounds for it (C3)')
txt('decisions/authorization-kinds.md','a stream without a mark has the outcome that it has in version 7.','a stream without a mark has the outcome that it has in version 12.')
txt('decisions/authorization-kinds.md','are rules version 13**, which stands on version 7,','are rules version 13**, which stands on version 12,')
txt('rules/approval-kinds-design.md','and VK10 could not be required |','and VK10 could be required only as bounds |')
txt('rules/front-of-path-design.md','| `mcc` | none on the answer. The approval records the category that arrives |','| `mcc` | none on the answer. The approval records the category that arrives |\n| `kind`, `first` (version 13) | the value stays correct. An estimate can be made a final request and the other way round, and an extending request can name another one (`approval-kinds-design.md` §13) |')
save()
