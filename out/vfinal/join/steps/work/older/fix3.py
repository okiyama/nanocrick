import sys; sys.path.insert(0,'..')
from ed import *
p='proof/proof-design.md'
txt(p,"**17 streams of a refund beside a dispute**","**24 streams of a refund beside a dispute**")
txt(p,"RD9 with each of its two amounts; and RD2, RD5, RD6, RD7, RD10 and RD11 as they stand.","RD9 with each of its two amounts; RD12 and RD13 with each of their two days of a verdict; RD15 on the statement and in the running cycle; and RD2, RD5, RD6, RD7, RD10, RD11 and RD14 as they stand.")
txt(p,"| A refund after a credit takes nothing back | RD5 |\n","| A refund after a credit takes nothing back | RD5 |\n| A dispute credits a later part in the place of the one that came back | RD12 |\n| An amount that came back stays set aside for good | RD12 |\n| A refund takes the older money first, in dispute or not | RD14 |\n| A refund is asked whether it covers all disputes of its purchase together | RD15 |\n")
sub('PROOF-1795',"other than 17 streams","other than 24 streams")
txt(p,"M1 to M7, T1 to T14 and U1 are run from that version on (`NC-GYM-CARD-PROOF-1511`), W01 to W11 and M8 with version 20 (`NC-GYM-CARD-PROOF-2439`).","M1 to M7, T1 to T14, U1, X1, X2, X4 and X5 are run from that version on (`NC-GYM-CARD-PROOF-1511`), W01 to W11, M8 and X3 with version 20 (`NC-GYM-CARD-PROOF-2439`).")
sub('PROOF-1511',"Where the rules version 7, 8, 9 or 17 of an example M1 to M7, T1 to T14 or U1 of","Where the rules version 7, 8, 9, 13 or 17 of an example M1 to M7, T1 to T14, U1, X1, X2, X4 or X5 of")
sub('PROOF-2439',"W01 to W11 and M8 of","W01 to W11, M8 and X3 of")
txt('rules/disputes-design.md',"and a credit given after the last part can then bring back more than its charges, in the cardholder's favour.","and a credit given after the last part can then bring back more than its charges, in the cardholder's favour. A day is right in the same bounds (`DISP-163`).")
save()
