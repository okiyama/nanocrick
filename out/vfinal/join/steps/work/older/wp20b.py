import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
P='proof/proof-design.md'
sub(P,('`--rules-version 1|2|3|4|5|6|7|8|9|10|12` chooses','`--rules-version 1|2|3|4|5|6|7|8|9|10|12|17|20` chooses'),
 ('and only version 12 the seven of the credentials (§22.1); a flag','only version 12 and higher the seven of the credentials (§22.1), only version 17 and higher the eight of the days of stand-in (§27.1), and only version 20 the ten of the entry limits (§30.1); a flag'),
 ('of `--rules-version 10` with those of the presentation (§20.1), and of `--rules-version 12` with those of the credentials (§22.1).','of `--rules-version 10` with those of the presentation (§20.1), of `--rules-version 12` with those of the credentials (§22.1), of `--rules-version 17` with those of the days of stand-in (§27.1), and of `--rules-version 20` with those of the entry limits (§30.1).'),
 ('or those of the credentials, which it knows for version 12.','those of the credentials, which it knows from version 12 on, those of the days of stand-in, which it knows from version 17 on, or those of the entry limits, which it knows for version 20.'))
print('bad',subs.bad)
