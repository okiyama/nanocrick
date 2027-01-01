import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
P='proof/proof-design.md'; Q='proof/proof-specs.md'; X='rules/card-numbers-examples.md'; C='card-year-design.md'; K='decisions/card-numbers.md'
sub(P,('What this document says of a version-12 stream or image holds for one of version 21 as well, with what this section adds.','What this document says of a version-20 stream or image holds for one of version 21 as well, on resolved records, with what this section adds.'),
('- `run` prints after the line `credentials` one line `numbers`','- `run` prints after the line `entry` one line `numbers`'),
('| `hostile-resolved` | `resolved` with every mutation kind of version 21 applied once','| `hostile-resolved` | `resolved` with each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 applied once'),
('with one of the nine kinds that version 12 does not have, applied','with one of the nine kinds that only version 21 has, applied'),
('the comparison of versions 12 and 21 (§31.3)','the comparison of versions 20 and 21 (§31.3)'),
('**Versions 12 and 21.** For `resolved`','**Versions 20 and 21.** For `resolved`'),
('with a function of its own, runs it at version 12, and requires equal tables','with a function of its own, runs it at version 20, and requires equal tables'),
('Everything that was shown for version 12 is held against','Everything that was shown for version 20 is held against'),
('behind the resolver a year is what version 12 makes of its twin','behind the resolver a year is what version 20 makes of its twin'),
('| A clearing, a payment or an advice under a wrong account is noticed |','| A clearing, a payment, an advice or a late answer under a wrong account is noticed |'),
('| — | Trying numbers is limited | **False**. No counter belongs to a number |','| — | Trying numbers is limited | **False**. No counter belongs to a number |\n| — | A cardholder is served whatever others try | **False**. Sixteen requests in a row that find no account, or are refused for their value, put his next one without a proof out of reach (`../rules/card-numbers-design.md` §5.3) |'),
('The oracle accepts `R = 21` with the parameters of version 12','The oracle accepts `R = 21` with the parameters of version 20'))
L='PROOF-'
line(Q,L+'2392','a rules version other than 20,','a rules version other than 20 and 21,')
line(Q,L+'2473','after the line `credentials` one line `numbers`','after the line `entry` one line `numbers`')
line(Q,L+'2480','names every mutation kind the world leaf offers for rules version 21 with','names each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 of the world leaf with')
line(Q,L+'2498','run it at rules version 12,','run it at rules version 20,')
line(Q,L+'2524','as it does at `R = 12`','as it does at `R = 20`')
sub(Q,('A line above that says "where the rules version is 12 or higher" holds at 21 as well, on resolved records,','A line above that says "where the rules version is 20 or higher", or the same of a lower version, holds at 21 as well, on resolved records,'))
sub(X,('- The parameters are those of `tokens-examples.md` with `R = 21`:','- The parameters are those of `entry-limits-examples.md` with `R = 21` and without limits by entry method:'),
('`STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`. AUTH has','`STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`; `STANDIN_DAY2_SUM` to `STANDIN_DAY4_SUM` are 75,000 and `STANDIN_DAY2_COUNT` to `STANDIN_DAY4_COUNT` 8; and `ENTRY_MAX_SWIPED`, `ENTRY_MAX_KEYED`, `ENTRY_MAX_ON_FILE`, `ENTRY_MAX_ONLINE` and `ENTRY_POINTS` are 0. AUTH has'),
('| `R = 20` | refused |','| `R = 19` | refused |'))
sub(K,('Up to rules version 12 the card year never does.','Up to rules version 20 the card year never does.'),
('The payment outcomes are those of version 12, request by request.','The payment outcomes are those of version 20, request by request.'),
('check digit, as in version 12 |','check digit, as in the versions 12 to 20 |'),
('is rules version 21**, on top of version 12.','is rules version 21**, on top of version 20.'))
sub(C,('Rules version 21 stands on version 12 and','Rules version 21 stands on version 20 and'))
print('bad',subs.bad)
