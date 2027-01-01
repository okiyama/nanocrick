import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
OR='11, 12, 17, 20 or 21'; AND='11, 12, 17, 20 and 21'
for i in (637,638,639,640,641,642): sub('WORLD-%d'%i,"is 7, 8 or 11","is 7 or 8")
sub('WORLD-674',"is 7, 8 or 11","is 7 or 8"); sub('WORLD-727',"is 8 or 11","is 8")
sub('WORLD-164',"12 at versions 9 and 10","12 at versions 9, 10 and 11")
sub('WORLD-815',"version 9 or 10","version 9, 10 or 11")
sub('WORLD-798',"is 9, 10, 11, 12, 17, 20 or 21","is 9 or 10")
# version 11's own lines
sub('WORLD-942',"of another rules version than 11,","of another rules version than "+AND+", an unknown one included,")
sub('WORLD-943',"the default settings of `world-design.md` §2.4 to §2.7, §15.1, §16.1 and §19.1 where they have none","the default settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1 and §19.1, `refunds_per_account` by the formula of §17.1, where they have none")
sub('WORLD-944',"its `V8` for 8 has","its `V10` for 10 has")
sub('WORLD-945',"parameters of rules version 11 have","parameters of rules version "+OR+" have")
for i in (947,948,949,950,955,956): sub('WORLD-%d'%i,"rules version is 11,","rules version is "+OR+",")
sub('WORLD-947',"and write the `DISPUTE_CLAIM`, as","and write the `DISPUTE_CLAIM`, of at most what the refunds of the purchase written with an earlier time and its earlier claims leave of what is posted for it and none where that is 0, as")
sub('WORLD-951',"rules version is 11,","rules version is "+OR+",","approvals_per_account + disputes_per_account)`","approvals_per_account + refunds_per_account + disputes_per_account)`")
sub('WORLD-953',"set_rules_version(8)","set_rules_version(10)")
sub('WORLD-955',"directly after the line `full_cent_permille`","directly after the line `forged_claim_permille`")
sub('WORLD-956',"directly after the line `records_reversal`, and the line `disputes_most_per_account` directly after the line `approvals_split`","in this order, directly after the line `records_refund`, and the line `disputes_most_per_account` directly after the line `requests_forged_claimed`")
sub('WORLD-957',"whose `rules_version` is not 11 has","whose `rules_version` is none of "+AND+" has","one whose `rules_version` is 11 lacks","one whose `rules_version` is "+OR+" lacks")
sub('WORLD-958',"a manifest of rules version 11 has","a manifest of rules version "+OR+" has")
sub('WORLD-959',"rules version is 11,","rules version is "+OR+",")
sub('WORLD-960',"rules version is 11,","rules version is "+OR+",")
sub('WORLD-961',"rules version is not 11,","rules version is none of "+AND+",")
sub('WORLD-962',"the kinds 1 to 83 that it returns for rules version 8","the kinds 1 to 105 that it returns for rules version 10")
after('WORLD-965',
 'WORLD-966',"Where the manifest's rules version is 11, `world::check`, and `world::manifest_for_edited` where the caller chooses file counts, shall count a data record with `category_code` 9 as `records_dispute_claim`, one with 10 as `records_dispute_verdict`, and every other record as at rules version 10.",
 'WORLD-967',"Where the manifest's rules version is 11, `world::check` shall report property W3 for a data record of another kind than 9 and 10 exactly when it would at rules version 10.",
 'WORLD-968',"Where the manifest's rules version is 11, if a message of a stream is neither one that keeps property W9 at rules version 10 nor exactly one `DISPUTE_CLAIM` or one `DISPUTE_VERDICT`, then `world::check` shall report property W9.",
 'WORLD-969',"Where the manifest's rules version is "+OR+", `world::generate` shall write, and `world::check` judge property W15 by, the `DISPUTE_CLAIM` records behind every other rank of `world-design.md` §5.1 but the END_OF_STREAM, and the `DISPUTE_VERDICT` records behind these, each in ascending `domain_id`.",
 'WORLD-970',"Where the manifest's rules version is 11, `world::check` shall judge the properties W11, W13, W20, W21 and W23 to W28 as at rules version 10, and pass over the records of the kinds 9 and 10 for them.",
 'WORLD-971',"Where the rules version is "+OR+", `world::generate` shall give the `nc-gym-card-oracle` model the `disputes_per_account` of its parameters.",
 'WORLD-972',"`Manifest::to_bytes` shall write the seven lines of `NC-GYM-CARD-WORLD-955` and `NC-GYM-CARD-WORLD-956` when the rules version is "+OR+", and none of them when it is any other number, whatever the counts of the value hold.",
 'WORLD-973',"`world::mutate` and `world::manifest_for_edited` shall carry the dispute settings and `disputes_most_per_account` of a rules version "+OR+" base unchanged into the manifest they write.",
 'WORLD-974',"`WorldParams::lines` shall return at rules version 11 the lines from `seed` to `verdict_weights`, as the manifest of these parameters holds them, each with its LF.",
 'WORLD-975',"Where the base stream has rules version "+OR+", `world::mutate` shall count claims and verdicts among the messages, and their legs among the data records, from which the kinds described as choosing any message or a data record draw their targets.")
# versions 12 to 21 on 11
A="§15.1, §16.1, §17.1, §18.1"
sub('WORLD-981',"§15.1, §16.1, §17.1 and §18.1 there","§15.1, §16.1, §17.1, §18.1 and §19.1 there")
sub('WORLD-983',"8, 9 or 10 on","8, 9, 10 or 11 on","§15.1, §16.1, §17.1 and §18.1 that","§15.1, §16.1, §17.1, §18.1 and §19.1 that")
sub('WORLD-987',"its `V10` for 10 has","its `V11` for 11 has")
sub('WORLD-995',"set_rules_version(10)","set_rules_version(11)")
sub('WORLD-998',"directly after the line `forged_claim_permille`","directly after the line `verdict_weights`")
sub('WORLD-999',"directly after the line `records_refund`","directly after the line `records_dispute_verdict`","directly after the line `requests_forged_claimed`","directly after the line `disputes_most_per_account`")
sub('WORLD-1001',"it would at rules version 10","it would at rules version 11")
sub('WORLD-1017',"as at rules version 10","as at rules version 11")
sub('WORLD-1018',"W9 at rules version 10","W9 at rules version 11")
sub('WORLD-1019',"behind every other rank of `world-design.md` §5.1 but the END_OF_STREAM","behind every other rank of `world-design.md` §5.1 but those of claims and verdicts and the END_OF_STREAM")
sub('WORLD-1024',"as at rules version 10","as at rules version 11")
sub('WORLD-1011',"the kinds 1 to 105 that it returns for rules version 10","the kinds 1 to 115 that it returns for rules version 11")
sub('WORLD-1422',"§18.1 and §20.1,","§18.1, §19.1 and §20.1,"); sub('WORLD-1424',"§18.1 and §20.1 that","§18.1, §19.1 and §20.1 that")
sub('WORLD-1671',"§18.1, §20.1","§18.1, §19.1, §20.1"); sub('WORLD-1673',"§18.1, §20.1","§18.1, §19.1, §20.1"); sub('WORLD-1771',"§18.1, §20.1","§18.1, §19.1, §20.1")
save()
