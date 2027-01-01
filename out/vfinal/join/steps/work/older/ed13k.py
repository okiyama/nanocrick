import sys; sys.path.insert(0,'..')
from ed import *
sub('LIFE-191','`R` is 13 or higher','`R` is 13 to 16'); sub('LIFE-197','`R` is 13 or higher','`R` is 13 to 16')
txt('rules/stand-in-complete-specs.md','| `LIFE-112`, for a purchase of one approval | `STANDIN-169` |\n','')
txt('engine/engine-specs.md','| `NC-GYM-CARD-ENGINE-OPS-241` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |','| `NC-GYM-CARD-ENGINE-OPS-241`, `NC-GYM-CARD-ENGINE-OPS-245` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |')
save()
