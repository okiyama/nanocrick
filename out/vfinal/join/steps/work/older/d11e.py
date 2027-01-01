import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
f='world/world-design.md'
sub('WORLD-988',"`merchants = 8`,","`disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `merchants = 8`,")
sub('WORLD-992',"behind every other record but a `LATE_ANSWER` with","behind every other record but a `LATE_ANSWER`, a `DISPUTE_CLAIM` and a `DISPUTE_VERDICT` with")
txt(f,"It is `presented` (§18.2) with `rules_version = 12`, `merchants = 8`,","It is `presented` (§18.2) with `rules_version = 12`, the settings of §19.1 at their defaults but for `disputes_per_account = 0`, `dispute_permille = 0` and `missing_payment_permille = 0`, `merchants = 8`,")
txt(f,"`refunds_per_account = 0`, `refund_permille = 0`, `authentication_failed_permille = 0`,","`refunds_per_account = 0`, `refund_permille = 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`,")
txt(f,"before the first record of the version 10 stream that has a later timestamp","before the first record of the version 11 stream that has a later timestamp")
txt(f,"from 10 on those of the presentation (§18.7), from 12 on","from 10 on those of the presentation (§18.7), from 11 on those of the disputes (§19.6), from 12 on")
base="PartParams, InterestParams, RefundParams, FrontParams"
p=D+f
T[p]=T[p].replace(base+", CredentialParams",base+", DisputeParams, CredentialParams")
txt(f,"RefundParams, FrontParams),\n    V12(","RefundParams, FrontParams),\n    V11(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams),\n    V12(")
txt(f,"`V2` to `V10`, `V12`, `V17`","`V2` to `V12`, `V17`")
txt(f,"see §17.6, §18.7, §20.7, §25.1, §28.7 and §29.7)","see §17.6, §18.7, §19.6, §20.7, §25.1, §28.7 and §29.7)")
txt(f,"the first 105 those of 10, the first 114 those of 12, the first 124 those of 17, the first 130 those of 20. Those of §15.5, §16.5, §17.5, §18.6, §20.6,","the first 105 those of 10, the first 115 those of 11, the first 124 those of 12, the first 134 those of 17, the first 140 those of 20. Those of §15.5, §16.5, §17.5, §18.6, §19.5, §20.6,")
txt(f,"The numbers 106 to 115, 125 to 163 and 174 to 187 name no kind.","The numbers 125 to 163 and 174 to 187 name no kind.")
txt(f,"[&str; 139]","[&str; 149]")
txt(f,"the first 105 for 10, the first 114 for 12, the first 124 for 17, the first 130 for 20, all for 21","the first 105 for 10, the first 115 for 11, the first 124 for 12, the first 134 for 17, the first 140 for 20, all for 21")
txt(f,"Version 21 has the 130 kinds of version 20 and nine more","Version 21 has the 140 kinds of version 20 and nine more")
save()
