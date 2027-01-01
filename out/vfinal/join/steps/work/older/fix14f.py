import sys; sys.path.insert(0,'..')
from ed import *
W='world/world-design.md'
w=lambda i,*a: sub('WORLD-%d'%i,*a)
LIST='14, 17, 20 or 21'
# headings of the lines
for n in range(1141,1224):
    i='WORLD-%d'%n; p,m=line(i); s=m[0]
    s2=s.replace("Where the rules version is 14,","Where the rules version is 14 or higher,").replace("Where the rules version is 14 or higher and `refund","Where the rules version is 14 or higher and `refund")
    if n not in (1180,1181,1182,1183):
        s2=s2.replace("Where the manifest's rules version is 14,","Where the manifest's rules version is %s,"%LIST).replace("Where the base stream has rules version 14,","Where the base stream has rules version %s,"%LIST)
    T[p]=T[p].replace(s,s2)
w(1141,"`rules_version = 14`,","`rules_version = 14`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virtual_card_permille = 0`, `number_misuse_permille = 0`, `estimate_permille = 0`, the other settings of `world-design.md` §18.1, §19.1, §20.1 and §21.1 at their defaults,")
w(1142,"give them the default settings of `world-design.md` §2.4 to §2.7, §15.1 and §17.1 where","give them the default settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1 and §21.1, `refunds_per_account` by the formula of §17.1, where")
w(1144,"with 1, 2, 3, 4, 5, 7 or 9 on","with a number from 1 to 13 on","`world-design.md` §2.4 to §2.7, §15.1 and §17.1 that","`world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1 and §21.1 that")
w(1145,"its `V9` for 9 has","its `V13` for 13 has")
w(1146,"of another rules version than 14, an","of another rules version than 14, 17, 20 and 21, an")
w(1147,"of rules version 14 have","of rules version 14, 17, 20 or 21 have")
w(1148,"of rules version 14 in","of rules version 14, 17, 20 or 21 in")
w(1156,"`WorldParams::set_rules_version(9)`","`WorldParams::set_rules_version(13)`")
w(1157,"one has rules version 9 and","one has rules version 13 and","amount and request number of every purchase attempt,","and amount of every purchase attempt and, where `estimate_permille` is 0, its request number,")
w(1173,"directly after them the lines","directly after them, before those of `WORLD-884`, the lines")
w(1174,"directly after the line `records_refund`,","directly after the line `records_refund` and before those of `WORLD-956`,")
w(1219,"directly after the line `refunds_beyond_range`,","directly after the line `refunds_beyond_range` and before those of `WORLD-885`,")
for i in (1175,1220): w(i,"N + F + Y)","N + F + D + Y)")
w(951,"Where the rules version is 11, 12, 13, 14, 17, 20 or 21, the card","Where the rules version is 11, 12 or 13, the card")
w(1176,"is not 14 has","is none of 14, 17, 20 and 21 has")
w(1177,"is 14 lacks","is %s lacks"%LIST); w(1178,"of rules version 14 has","of rules version %s has"%LIST)
w(1179,"when the rules version is 14,","when the rules version is %s,"%LIST)
AS=" as at rules version 13"
whole('WORLD-1180',"Where the manifest's rules version is 14, `world::check` shall report property W3 for a `PAYOUT_REQUEST` or a `REFUND_TAKE_BACK` exactly when it has a status other than `0x01`, a layout other than `0xA0`, a non-zero `secondary_value` or a non-zero payload byte that `../rules/credit-balance-design.md` §4 lists as zero, and for every other data record exactly when it would at rules version 13.")
whole('WORLD-1181',"Where the manifest's rules version is 14, if a message of a stream is neither one that keeps property W9 at rules version 13 nor exactly one `PAYOUT_REQUEST` nor exactly one `REFUND_TAKE_BACK`, then `world::check` shall report property W9.")
w(1182,"judge property W15 as `WORLD-806` says for rules version 9, with","judge property W15 as at rules version 13, with","after `REFUND` and before END_OF_STREAM.","directly after `REFUND` in the order.")
w(1183,"count the records of a stream as `WORLD-807` says for rules version 9,","count the records of a stream as at rules version 13,")
w(1185," says for rules version 9,"," says,")
w(1188,"is not 14,","is none of 14, 17, 20 and 21,")
w(1189,"for rules version 9 and","for rules version 13 and")
w(1192,"Where the base stream has rules version 14, 17, 20 or 21,","Where the base stream has rules version 14,")
w(1193,"kinds 1 to 94,","kinds 1 to 135,","one has rules version 9 and","one has rules version 13 and")
w(1194,"of a rules version 14 base","of a rules version %s base"%LIST)
w(1213,"is 14, 17, 20 or 21 and the caller","is 14 and the caller") if '14, 17, 20 or 21 and the caller' in line('WORLD-1213')[1][0] else None
w(1213,"when that is 1 to 6, 8, 11, 14 or 15,","when that is 1 to 12, 14 or 15,")
w(1214,"`f = 1 + A × (2 + C + N + F)`","`f = 1 + A × (2 + C + N + F + D)`")
w(1215,"whose `category_code` is none of 1 to 6, 8, 11, 14 and 15.","whose `category_code` names no kind at that rules version.")
w(1217,"shall return the part, the refund and the payout settings of a `V14`.","shall return the part, the refund and the payout settings of a `V14` and of the value for every higher rules version.")
w(1218,"shall return the lines from `seed` to `refund_take_back_permille` as the manifest of `WORLD-1173` holds them.","shall return the lines of the payout settings among the lines from `seed` to `number_misuse_permille`, at the place that `WORLD-1173` gives them.")
w(1221," as `WORLD-808` says for rules version 9."," as `WORLD-808` says for rules versions 9 and 10.")
# 17 and higher stand on 14
w(1431,"one has rules version 13 and","one has rules version 14 and")
w(1452,"the lines of a version 13 manifest","the lines of a version 14 manifest")
for i in (1458,1459,1460,1461,1467,1472): w(i,"rules version 13","rules version 14")
save()
