import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
s='proof/proof-specs.md'; d='proof/proof-design.md'; P='NC-GYM-CARD-PROOF-'
sub(d,
("`--rules-version 1|2|3|4|5|6|7|8|9|10` chooses","`--rules-version 1|2|3|4|5|6|7|8|9|10|12` chooses"),
("only version 9 and higher the seven of refunds (§19.1), and only version 10 the ten of the presentation (§20.1); a flag","only version 9 and higher the seven of refunds (§19.1), only version 10 and higher the ten of the presentation (§20.1), and only version 12 the seven of the credentials (§22.1); a flag"),
("of `--rules-version 9` with those of refunds (§19.1), and of `--rules-version 10` with those of the presentation (§20.1). The version is","of `--rules-version 9` with those of refunds (§19.1), of `--rules-version 10` with those of the presentation (§20.1), and of `--rules-version 12` with those of the credentials (§22.1). The version is"),
("no year changes to or from one of them (§17.1, §18.1, §19.1, §20.1).","no year changes to or from one of them (§17.1, §18.1, §19.1, §20.1, §22.1)."),
("those of refunds, which it knows from version 9 on, or those of the presentation, which it knows from version 10 on. A manifest","those of refunds, which it knows from version 9 on, those of the presentation, which it knows from version 10 on, or those of the credentials, which it knows for version 12. A manifest"),
("the four of versions 5 to 10 on one or on four.","the four of versions 5 to 10 and 12 on one or on four."),
("ignored TICKs among them, and one of each version from 5 to 10,","ignored TICKs among them, one of each version from 5 to 10 and one of version 12,"),
("§11.4 counts over thirteen streams","§11.4 counts over fourteen streams"),
("while it charges a late fee | **Not attacked** at versions 3 and 4: the streams of §11.4 have the rules versions 1, 2 and 5 to 10.","while it charges a late fee | **Not attacked** at versions 3 and 4: the streams of §11.4 have the rules versions 1, 2, 5 to 10 and 12."),
("while it looks for holds at their end | **Not attacked** at version 4: the streams of §11.4 have the rules versions 1, 2 and 5 to 10.","while it looks for holds at their end | **Not attacked** at version 4: the streams of §11.4 have the rules versions 1, 2, 5 to 10 and 12."),
("`refunds` at rules version 9: another 4 (§19.7), and `presented` at rules version 10: another 4 (§20.7).","`refunds` at rules version 9: another 4 (§19.7), `presented` at rules version 10: another 4 (§20.7), and `credentialed` at rules version 12: another 4 (§22.6)."),
("`parts`, `interest`, `refunds`, `presented` | required | required |","`parts`, `interest`, `refunds`, `presented`, `credentialed` | required | required |"),
("from `--online-permille` to `--forged-claim-permille`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1682`).","from `--online-permille` to `--forged-claim-permille`, which are usage errors at every version below 10 (`NC-GYM-CARD-PROOF-1682`)."),
# §22
("which are usage errors at every other version (`NC-GYM-CARD-PROOF-1812`).","which are usage errors at every other version (`NC-GYM-CARD-PROOF-1812`). Those of the versions from 6 to 10 are accepted as well. The set `year` needs `--approvals-per-account 1024` beside it, as at version 7 (`NC-GYM-CARD-PROOF-1454`). The number 11 is refused like any other unknown one."),
("`credentialed` with every mutation kind of version 12 (`mutation_kinds(12)`) applied once (`NC-GYM-CARD-PROOF-1820`)","`credentialed` with the mutation kinds 1 to 64, 95 to 105 and 116 to 124 of `../world/world-design.md` applied once each (`NC-GYM-CARD-PROOF-1820`). The kinds 65 to 94 are left out for the reason that §20.5 gives for `hostile-presented`"),
("and compares with the runs at version 10 (`NC-GYM-CARD-PROOF-1836`).","and compares with the runs at version 10 (`NC-GYM-CARD-PROOF-1836`). Kind 13 can give a leg of `hostile-presented` the category code 12, which names no kind at version 10. At version 12 such a record is a `CREDENTIAL` without a number, so it is a dead letter with the same reason at both."),
("- **Records.** One of each kind 1 to 7; the issue","- **Records.** One of each kind 1 to 8 and 11; the issue"),
("The second line calls the operator without `card.edge` in front, since a mask is a promise about every record.","The second line calls the operator without `card.edge` in front, since a mask is a promise about every record. Its run has `F = 1`, so that there is a REFUND slot as well."),
("| — | A year that changes into version 12 or out of it |","| — | A number beside a clearing in parts, a reversal, interest or a refund | **Not attacked**. `credentialed` has none of the four, and the credential cases have none. The rules join them nowhere: each of the four leaves AUTH `48..64` alone, and no rule of theirs reads a number |\n| — | Version 12 under the mutation kinds 65 to 94, those of versions 7 to 9 | **Not attacked**, as at version 10 (§20.5) |\n| — | A year that changes into version 12 or out of it |"),
)
sub(s,("its *cases* are the 52 of `proof-design.md` §11.4","its *cases* are the 56 of `proof-design.md` §11.4"))
line(s,'PROOF-1454','`--rules-version 8`, `--rules-version 9` or `--rules-version 10` is given','`--rules-version 8`, `--rules-version 9`, `--rules-version 10` or `--rules-version 12` is given')
line(s,'PROOF-1813','§2.4 to §2.8 and §18.1 that the set lacks','§2.4 to §2.8, §15.1, §16.1, §17.1 and §18.1 that the set lacks')
line(s,'PROOF-1820','that names every mutation kind the world leaf offers for rules version 12 with the count 1','that names each of the mutation kinds 1 to 64, 95 to 105 and 116 to 124 of `world-design.md` §8.3, §18.6 and §20.6 with the count 1')
line(s,'PROOF-1839','LEDGER, STATEMENT and APPROVAL slot','LEDGER, STATEMENT, APPROVAL and REFUND slot')
line(s,'PROOF-1840','on each of the four kinds of slot that are not AUTH','on each of the five kinds of slot that are not AUTH')
print('bad',bad)
