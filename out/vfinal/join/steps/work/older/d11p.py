import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
f='card-year-design.md'
txt(f,"| Card or wallet | simplified (versions 10, 11, 12 and 21) |","| Card or wallet | simplified (versions 10, 12 and 21) |")
txt(f,"Five choices strain the project design","Six choices strain the project design")
txt(f,"| The attack suite has a long tier that runs","| From rules version 11 on a credit after a dispute gives back the fees and the interest that an amount caused, worked out from the sums that the slots keep and not from the records | *Bounded memory*, from its other side: what a slot does not keep cannot be judged again exactly. A cycle keeps one sum of its payments and one of its daily balances, an approval what its last cycle posted | Where the table does not say enough, the difference goes to the cardholder. The cases are listed (`rules/disputes-design.md` §7.4 and §13.1), each with its example or the reason why no invariant judges it, and a comparison with a year without the purchase bounds the first of them. |\n| The attack suite has a long tier that runs")
txt(f,"are for the interest of area 6 (`rules/interest-design.md` §13).","are for the interest of area 6 (`rules/interest-design.md` §13), 1026.7, 1026.12, 1026.13 and 1026.52 to 1026.54 also for the disputes of area 8 (`rules/disputes-design.md` §15).")
f='rules/tokens-design.md'
txt(f,"Stands on: `front-of-path-design.md` (rules version 10),","Stands on: `disputes-design.md` (rules version 11), `front-of-path-design.md` (rules version 10),")
txt(f,"gives the same results at versions 10 and 12.","gives the same results at versions 11 and 12.")
txt(f,"Beside those of version 10. \"The ingress\"","Beside those of version 11. \"The ingress\"")
txt(f,"takes the parameters of version 10. A run with `R = 11`, which this tree does not have, is refused, and so is 13.","takes the parameters of version 11.")
txt(f,"004 versions 10 and 12 |","004 versions 11 and 12 |")
f='rules/entry-limits-design.md'
txt(f,"No version has the number 11, 13 to 16, 18 or 19, and","No version has one of the numbers 13 to 16, 18 and 19, and")
f='rules/card-numbers-design.md'
txt(f,"No version has the number 11, 13 to 16, 18 or 19, and","No version has one of the numbers 13 to 16, 18 and 19, and")
f='decisions/disputes.md'
txt(f,"The version stands on version 8 and holds for a whole run.","The version stands on version 10 and holds for a whole run.")
txt(f,"Both due tests of version 8 read","Both due tests read")
f='proof/proof-design.md'
txt(f,"What this document says of a version-10 stream or image holds for one of version 12 as well","What this document says of a version-11 stream or image holds for one of version 12 as well")
txt(f,"Those of the versions from 6 to 10 are accepted as well.","Those of the versions from 6 to 11 are accepted as well.")
txt(f," The number 11 is refused like any other unknown one.","")
txt(f,"- A statement line is that of version 10.\n","- A statement line is that of version 11.\n",1)
txt(f,"**Versions 10, 11 and 12.** A stream without a number and without a `CREDENTIAL` gives the same at both versions","**Versions 11 and 12.** A stream without a number and without a `CREDENTIAL` gives the same at both versions")
txt(f,"and compares with the runs at version 10 (`NC-GYM-CARD-PROOF-1836`). Kind 13 can give a leg of `hostile-presented` the category code 12, which names no kind at version 10.","and compares with the runs at version 11 (`NC-GYM-CARD-PROOF-1836`). Kind 13 can give a leg of `hostile-presented` the category code 12, which names no kind at version 11.")
txt(f,"the credential cases and the comparison of versions 10 and 12 (§22.3)","the credential cases and the comparison of versions 11 and 12 (§22.3)")
txt('proof/proof-specs.md','`NC-GYM-CARD-PROOF-1722` ends at version 11, and its counterpart is `NC-GYM-CARD-PROOF-1847`.','`NC-GYM-CARD-PROOF-1722` ends at version 10; its counterparts are `NC-GYM-CARD-PROOF-1786` and, from version 12 on, `NC-GYM-CARD-PROOF-1847`.')
# world leftovers
f='world/world-design.md'
sub('WORLD-1460',"END_OF_STREAM","the claims, the verdicts and END_OF_STREAM") if 0 else None
save()
