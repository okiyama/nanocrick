import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
s='world/world-specs.md'; d='world/world-design.md'
line(s,'WORLD-835','is 9, 10 or 12 and','is 9 or 10 and')
sub(d,("**Ten rules versions.**","**Eleven rules versions.**"),
("in which a merchant can send money back, and version 10, in which a request says how the card was presented and can be forged (`rules-design.md` §1).","in which a merchant can send money back, version 10, in which a request says how the card was presented and can be forged, and version 12, in which it can carry a token or a virtual card number (`rules-design.md` §1). No version has the number 11."),
("the set `refunds` a version 9 world and the set `presented` a version 10 world.","the set `refunds` a version 9 world, the set `presented` a version 10 world and the set `credentialed` a version 12 world."),
('and "version 3" to "version 9" likewise;','and "version 3" to "version 10" likewise;'),
("    V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams),\n","    V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams),\n    V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams),\n"),
("pub enum Rules { /* V1 to V10, Unknown */ V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams) }\n",""),
("### 20.7 Interface\n\n","### 20.7 Interface\n\n`Rules::V12`, `MUTATION_KINDS` and `mutation_kinds` are in §11. Beside them version 12 adds:\n\n"),
)
print(bad)
