import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
R,E='rules/rules-design.md','rules/entry-limits-design.md'
s=open(subs.D+R).read()
i=s.index('| 20 | version 12 and `entry-limits-design.md`'); print(s[i:s.index('\n',i)])
sub(R,('| 20 | version 12 and `entry-limits-design.md`','| 20 | version 17 and `entry-limits-design.md`'),
 ('Version 17 has six more, the limits of days 2, 3 and 4 (`stand-in-complete-design.md` §2).','Version 17 has six more, the limits of days 2, 3 and 4 (`stand-in-complete-design.md` §2), and version 20 five, four ceilings and the points of a cycle (`entry-limits-design.md` §2.1).'),
 ('In version 20 code 11 is a decline as well, and no stream produces 12 to 14.','In version 20 code 11 is a decline as well, and no stream produces 8, 13 or 14.'),
 ('| Limits by entry method | bit 7 of `APPROVAL.presentation` (`front-of-path-design.md` §11, `tokens-design.md` §12) |\n',''),
 ('- **Late answers.** Only a stream of version 17 has them,','- **Late answers.** Only a stream of version 17 or higher has them,'))
sub('rules/rules-specs.md',('A line in `stand-in-specs.md`, `front-of-path-specs.md` or `tokens-specs.md` that ends at `R` = 19 has a counterpart there; every other line that holds at version 12 holds at version 20 as well.','A line in `front-of-path-specs.md`, `tokens-specs.md` or `stand-in-complete-specs.md` that ends at `R` = 19 has a counterpart there; every other line that holds at version 17 holds at version 20 as well.'))
sub('rules/stand-in-specs.md',(', one that says "is 6 to 11" that for version 12 in `tokens-specs.md`, and one that says "is 6 to 19" that for version 20 in `entry-limits-specs.md`.',', and one that says "is 6 to 11" that for version 12 in `tokens-specs.md`.'))
sub('rules/stand-in-complete-specs.md',('and a line that cites such a line, or one that ended earlier and leads to it, means the counterpart where `R` is 17 or higher.','and a line that cites such a line, or one that ended earlier and leads to it, means the counterpart where `R` is 17 or higher. A line here that says "is 17 to 19" has its counterpart for version 20 in `entry-limits-specs.md`, and a line that cites it means that one where `R` is 20 or higher.'))
sub('card-year-design.md',('completes areas 9 and 10 and stands on version 12 (','completes areas 9 and 10 and stands on version 17 ('))
sub('decisions/entry-limits.md',('is rules version 20**, on top of version 12.','is rules version 20**, on top of version 17.'),
 ('*Proven*, *claimed* and *refused* are those of','*Proven* and *claimed* are those of'),
 ('| Nothing but credit and the request limit |','| Nothing but credit and the request limit |'),
 ('takes 46 times the limit in a year without reversals. One who charges more than was approved has no bound: 1,600 dollars in an hour on a card of 100, as at version 12.','takes 46 times the limit in a year without reversals. One who charges more than was approved has no bound: 1,600 dollars in an hour on a card of 100, as before this version.'),
 ("A thief who meets a silent issuer has stand-in's 500 dollars a day beside the points: up to 25,499.90 in a cycle,","A thief who meets a slow issuer has stand-in's 500 dollars a day beside the points: up to 25,499.90 in a cycle,"),
 ('it leaves a late request to stand-in,','it leaves a late request to stand-in and to the issuer\'s late answer,'))
sub(E,('Stands on: `tokens-design.md` (rules version 12), `front-of-path-design.md`','Stands on: `stand-in-complete-design.md` (rules version 17), `tokens-design.md` (rules version 12), `front-of-path-design.md`'),
 ('`stand-in-design.md` (rules version 6), `mid-year-rule-design.md`','`approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md`'),
 ('*proven*, *claimed*, *refused* those of `front-of-path-design.md` §1, *token*,','*proven* and *claimed* those of `front-of-path-design.md` §1, *block* and *late yes* those of `stand-in-complete-design.md` §2, *token*,'),
 ('| refused for its presentation | not looked at | none |\n',''),
 ('| late, answered by the network | no | none |','| late, answered by the network, also when the issuer\'s late yes follows | no | none |'),
 ("One card network requires US credit programmes to let it stand in with limits not below its own defaults (§12).","One card network requires US credit programmes to let it stand in with limits not below its own defaults (§12). The issuer's late yes (`stand-in-complete-design.md` §3) changes nothing here: the network has lent the amount already, and the late answer only tells the issuer's books of it. It uses no point and is not held to a ceiling."),
 ('and is declined with code 15 when the window passes it.','and is declined with code 15 when the window passes it. No block of stand-in opens, is counted in or is marked by it, and an issuer\'s late answer to it finds no entry in the log and changes nothing.'),
 ('**Why it is dropped and not refused.**','**A leg that fails the check of its evidence value does not get this far.** It is a dead letter before the network (`front-of-path-design.md` §5.1), raises no number, and counts here like a request that was lost.\n\n**Why it is dropped and not refused.**'),
 ("What stand-in lends: 50,000 a day with its example limits. In the longest cycle of 31 days that is 1,550,000, together 2,549,990 cents, 25,499.90 dollars |","What stand-in lends: 50,000 a day with its example limits. In the longest cycle of 31 days that is 1,550,000, together 2,549,990 cents, 25,499.90 dollars. It takes an answer in time on each day, which ends the block at midnight; an issuer silent throughout lends 75,000 in each block of four days (`stand-in-complete-design.md` §9) |"),
 ('| 5 | the presentation is refused | 8 | issuer |\n| 6 | the request limit is used up | 5 | issuer |\n| 7 | **the entry test fails** | 11 | network |\n| 8 | a virtual card at','| 5 | the request limit is used up | 5 | issuer |\n| 6 | **the entry test fails** | 11 | network |\n| 7 | a virtual card at'),
 ('| 9 | the amount is above the credit available | 2 | issuer |\n| 10 | otherwise | 1 | issuer |','| 8 | the amount is above the credit available | 2 | issuer |\n| 9 | otherwise | 1 | issuer |'),
 ('its outcome is used behind five of the issuer\'s tests.','its outcome is used behind four of the issuer\'s tests.'),
 ('It leaves no hold and no egress, and it uses nothing of a virtual card (E32).','It leaves no hold and no egress, and it uses nothing of a virtual card (E32). It is an answer of the issuer in time, although the network makes the test: with a number that is not passed it marks an open block of stand-in, as an answer 1 or 2 does (`stand-in-complete-design.md` §5.2).'),
 ('**A confirmation moves nothing.** The hold that it creates is what the decision took.','**A confirmation moves nothing.** The hold that it creates is what the decision took. An approval that the issuer\'s late yes confirms is no exception.'),
 ('**Every other change of the use of a marked approval moves the amount left by the opposite**, as one sum','**Every other change of the use of a marked approval moves the amount left by the opposite**, whether a part, the rest that a final part frees, a reversal or the end of the hold makes it, as one sum'),
 ('- It is a figure without reversals. With them','- It is a figure without reversals. With them'),
 ('| 6, stand-in | A late request','| 7, parts and reversals | Nothing. A part and a reversal change the use of an approval, and §5.2 rule 2 covers them: the sum is taken over all parts of a step. A purchase that is reversed before it is confirmed gives back what the reversal names. Rule 3 never meets a reversed approval, because only an open one is reversed |\n| 8, interest | Nothing. A decline is not charged |\n| 9, refunds | Nothing. An issuer\'s credit is no change of use: a virtual card gets nothing back for a refund, because the purchase happened |\n| 6, stand-in | A late request'),
 ('| 10, presentation | Its result,','| 17, stand-in over days | §2.3, §2.4 and §4: a late yes uses no points, a request out of reach is not in a block, and a request with 11 marks one |\n| 10, presentation | Its result,'),
 ('**When versions 12 and 20 agree.**','**When versions 17 and 20 agree.**'),
 ('in which every request in time is proven or refused, whatever','in which every request in time is proven, whatever'),
 ('Beside those of version 12. "The ingress"','Beside those of version 17. "The ingress"'),
 ('Nothing is added to `tokens-design.md` §10. A request that gets 11 has neither a clearing nor an advice,','Nothing is added to `stand-in-complete-design.md` §15. A request that gets 11 has neither a clearing nor an advice nor a late answer,'),
 ('takes the parameters of version 12 and the five of §2.1. The versions 7 to 9, 11 and 13 to 19 are not in this tree and are refused.','takes the parameters of version 17 and the five of §2.1. No version has the number 11, 13 to 16, 18 or 19, and a manifest that names one is refused.'),
 ('- Back to 12, an amount left below 0','- Back to 17, an amount left below 0'),
 ('| Whom the reach binds','| Whom the reach binds') if False else ('| **Whom the reach binds** | Every request that is not proven | Claimed requests alone | One with a wrong chip value needs no key either |\n',''),
 ('| Refunds, disputes and chargebacks | An issuer\'s credit is no change of use. A virtual card gets nothing back for one, because the purchase happened |','| Disputes and chargebacks | An issuer\'s credit is no change of use. A virtual card gets nothing back for one, as for a refund |'),
 ('| Stand-in | AUTH byte `39` is not free for other uses |\n',''),
 ('| Interest | Nothing. No byte of the issuer is taken |\n',''),
)
t=open(subs.D+E).read()
i=t.index('| Reversal and clearing in parts | §5.2 rule 2'); e=t.index('\n',i); t=t[:i]+t[e+1:]
# order of the versions in section 7
k=t.index('| 6, stand-in | A late request'); e=t.index('\n',k); six=t[k:e+1]; t=t[:k]+t[e+1:]
k=t.index('| 7, parts and reversals |'); t=t[:k]+six+t[k:]
k=t.index('| 17, stand-in over days |'); e=t.index('\n',k); x=t[k:e+1]; t=t[:k]+t[e+1:]
k=t.index('| 12, virtual card | A purchase'); e=t.index('\n',k); t=t[:e+1]+x+t[e+1:]
open(subs.D+E,'w').write(t)
W='rules/entry-limits-waiting-examples.md'
t=open(subs.D+W).read()
a=t.index('# entry limits — Worked'); b=t.index('They need no new rule.')
t='''# entry limits — Worked Examples That Wait for a Model of Reversals, Parts and Limits Together

Rules: `entry-limits-design.md` §5, `approval-parts-design.md`. These examples stand on reversal and clearing in parts (rules version 7) and on what version 20 gives back. Each is to be played on models that have both, and then becomes an example of `entry-limits-examples.md`. Until then no requirement line cites one, and none is a case of a suite.

'''+t[b:]
t=t.replace('It is one program and not two, and it is not the model of either version.','It is one program and not two, and it is not the model of either version.')
t=t.replace('What version 7 says of the hold is taken as it stands there:','What version 7 says of the hold is taken as it stands:')
t=t.replace('## What the merge has to settle','## What the two leave open')
open(subs.D+W,'w').write(t)
sub(E,('those that need reversals and clearing in parts: `entry-limits-waiting-examples.md`','those with reversals and clearing in parts, which wait for a model of both: `entry-limits-waiting-examples.md`'))
print('bad',subs.bad)
