import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
W,WS='world/world-design.md','world/world-specs.md'; L='WORLD-'
sub(W,('| W37 | In a version 17 stream','| W37 | In a stream of version 17 or higher'),
 ('W31, of version 12 streams only, in §20.5, and W37, of version 17 streams only, in §25.5','W31, of streams of version 12 and higher only, in §20.5, and W37, of streams of version 17 and higher only, in §25.5'),
 ('13 at version 12, 18 at version 17)','13 at version 12, 18 at versions 17 and 20)'),
 ('pub const MUTATION_KINDS: [&str; 124];','pub const MUTATION_KINDS: [&str; 130];'),
 ('The five run parameters of version 20 stand directly behind the six (§28.4). The lines','A version 20 manifest has its five run parameters between `standin_day_count` and the six (§28.4). The lines'),
 ('FrontParams, CredentialParams, DayParams),','FrontParams, CredentialParams, DayParams),\n    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams, DayParams, EntryParams),'),
 ('    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams, EntryParams) }','    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams, DayParams, EntryParams) }'),
 ("A clearing has the amount of its request (W14) and stands before the end of the term (W19). So a virtual card gets something back only when a hold ends, and is never charged more than the approval took. The numbers of an account follow each other (W10), so no request is out of reach. All of this comes from mutation: lower charges from kind 192, higher ones from kind 32,",
  "The clearings and the reversal of a request are together at most its amount (W23, W24) and stand before the end of the term (W19). So a virtual card is never charged more than the approval took. In a stream without parts and reversals, as `limited` is, it gets something back only when a hold ends. The numbers of an account follow each other (W10), so no request is out of reach unless sixteen before it were lost on the way to the issuer. The rest comes from mutation: lower charges from kind 192, higher ones from kind 32,"),
 ('`v = below(amount − 1)` | W14 |','`v = below(amount − 1)` | none |'),
 ('and a request is a target only when that is not 0.','and a request is a target only when that is not 0. One with a reversal or with more than one clearing is no target of the kinds 188 and 189, whose edit would break W23.'),
)
for i in (1452,): line(WS,L+str(i),'before the lines of versions 7 to 12 that have the same place','before the lines of versions 7 to 12 that have the same place and behind those of version 20')
sub(WS,('A line above that says "where the rules version is 6", 10 or 12, or the same of a manifest, a base or a stream, and holds for 12, holds for 20 as well.','A line above that says "where the rules version is 17 or higher", or the same of another version from 2 on, holds for 20 as well, and so does one that lists 20. A line above that speaks of version 12 or 17 alone, or whose list ends at one of them, does not. Where it is about a matter that version 20 has too, one of the lines below speaks for 20, and for a line of version 12 the one that the table of version 17 names.'))
line(WS,L+'1671','give them the default settings of §2.4 to §2.8, §18.1 and §20.1 there where they have none,','give them the default settings of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §20.1 and §25.1 there, `refunds_per_account` by the formula of §17.1, where they have none,')
line(WS,L+'1673','with 1, 2, 3, 4, 5, 6, 10 or 12 on','with 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12 or 17 on')
line(WS,L+'1673','settings of §2.4 to §2.8, §18.1 and §20.1 that','settings of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §20.1 and §25.1 that')
line(WS,L+'1676','that its `V12` for 12 has','that its `V17` for 17 has')
line(WS,L+'1677','except for rules version 20,','except for rules version 20, the default day settings of `world-design.md` §25.1,')
line(WS,L+'1678','number 23,','number 41,')
line(WS,L+'1683','set_rules_version(12)','set_rules_version(17)')
line(WS,L+'1699','the kinds 1 to 124 that it returns for rules version 12 and after them','the kinds that it returns for rules version 17 and after them')
line(WS,L+'1703','unless the kind is 85','unless the kind is 188')
line(WS,L+'164','18 at version 17)','18 at versions 17 and 20)')
line(WS,L+'1481' if False else L+'1686','directly after the line `standin_day_count`,','directly after the line `standin_day_count` and before the lines that version 17 puts there,')
# 005 list of sections
line(WS,L+'005','§20.1 or §28.1','§20.1, §25.1 or §28.1')
print('bad',subs.bad)
