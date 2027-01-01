import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
import subs; from subs import sub,line
R='rules/'; G='NC-GYM-CARD-'
# 1
line(R+'entry-limits-specs.md','RULES-ENTRY-003','Where the run parameter `R` is 20 or higher,','Where the run parameter `R` is 20,')
sub(R+'card-numbers-specs.md',('| `TOKEN-045` | `NUMBER-028` |','| `TOKEN-045` | `NUMBER-028` |\n| `ENTRY-003` | `NUMBER-003`, `NUMBER-004` |'),
# 11
('Every other line that holds at version 20 holds at version 21 as well, with the words above.','Every other line that holds at version 20 holds at version 21 as well, with the words above. Where such a line cites a line of this table, as `TOKEN-019` cites `TOKEN-013` and `TOKEN-080` cites `TOKEN-009`, it means the counterpart at version 21.'))
# 2
W='world/world-specs.md'
line(W,'WORLD-1436','for each late request whose `answer_ms` is not 4,294,967,295 and','for each late request whose `answer_ms` is not 4,294,967,295, which at rules version 21 finds its account in the oracle, and')
line(W,'WORLD-1442','equal to the number of late requests whose `answer_ms` is not 4,294,967,295.','equal to the number of late requests whose `answer_ms` is not 4,294,967,295 and which, at rules version 21, find their account.')
# 3
sub(W,('| `NC-GYM-CARD-WORLD-999`, for what `requests_numbered` counts | `NC-GYM-CARD-WORLD-1793` |','| `NC-GYM-CARD-WORLD-999`, for what `requests_numbered` counts | `NC-GYM-CARD-WORLD-1793` |\n| `NC-GYM-CARD-WORLD-885`, for what `requests_forged` and `requests_forged_claimed` count | `NC-GYM-CARD-WORLD-1793` |\n| `NC-GYM-CARD-WORLD-1680` | `NC-GYM-CARD-WORLD-1784` |'))
# 4
sub(R+'tokens-design.md',
('He needs no key for it, since he can type the number.','He needs no key for it, since he can type the number. From version 21 on this holds of numbers that were issued: a request with one that nobody has finds no account and costs none anything (`card-numbers-design.md` §5.3).'),
("since every use of it that only claims gets 9. From version 21 on a claim with one that nobody has gets no answer, so the 9 tells him that the token was issued (`card-numbers-design.md` §5.3). The other numbers may be claimed, and there the code tells him:",
 "since every use of it that only claims gets 9. The other numbers may be claimed, and there the code tells him:"),
('| He claims with | Never issued, or ended | Good |','| He claims with | Ended, or up to version 20 never issued | Good |'),
('So one cent, typed in, shows whether a virtual card is good,','**From version 21 on a number that was never issued gets no answer, whatever its class** (`card-numbers-design.md` §5.3). So an answer, whichever code it has, tells him that the number was issued, also the 9 for a device wallet token and the 7 for a virtual card whose issuer is late. He can use the wallet token no more than before.\n\nSo one cent, typed in, shows whether a virtual card is good,'),
('Each try takes a place under the request limit from the cardholder,','Each try that finds an account takes a place under the request limit from the cardholder,'))
sub(R+'card-numbers-design.md',
('| bound, ended or used in the wrong place | is answered with 9 |','| bound, ended or used in the wrong place | is answered with 9; a virtual card whose issuer is late with 7, good or not (`TOKEN-040`) |'),
('**A token that was never issued** is answered with 9 at the versions 12 to 20, and counted. At version 21 it is one of the numbers that nobody has. 9 now means: ended, or in the wrong place. So a sender without the key learns more by claiming than before: for a device wallet token that was issued he gets 9, and for one that nobody has he gets silence. He sees that the token exists. He still cannot use it.',
 '**A token or a virtual card that was never issued** is answered at the versions 12 to 20 with 9, a virtual card whose issuer is late with 7, and counted. At version 21 it is one of the numbers that nobody has. 9 now means: ended, or in the wrong place. So a sender without the key learns more by claiming than before: for a device wallet token that was issued he gets 9, and for one that nobody has he gets silence. He sees that the token exists. He still cannot use it. It is the same with every other number: any answer shows that it was issued, for a virtual card also the 7 of a late issuer. What the code shows beyond that is as in `tokens-design.md` §5.3.'))
# 5
P='proof/proof-specs.md'; Q='proof/proof-design.md'
line(P,'PROOF-1349','that is judged by a higher one,','that is judged by one of the rules versions 6 to 19,')
sub(Q,('and one of them that is not 0 violates V13 alone (`NC-GYM-CARD-PROOF-1349`, `NC-GYM-CARD-PROOF-1350`).','and one of them that is not 0 violates V13 alone (`NC-GYM-CARD-PROOF-1349`, `NC-GYM-CARD-PROOF-1350`). Byte 39 stays reserved up to version 19; from version 20 on it holds the points used (§30.4).'),
# 12
('and only version 20 the ten of the entry limits (§30.1);','and only versions 20 and 21 the ten of the entry limits (§30.1);'),
('or those of the entry limits, which it knows for version 20.','or those of the entry limits, which it knows for versions 20 and 21.'),
# 8
("| — | A cardholder is served whatever others try | **False**. Sixteen requests in a row that find no account, or are refused for their value, put his next one without a proof out of reach (`../rules/card-numbers-design.md` §5.3) |",
 "| — | A cardholder is served after any number of failed requests of his own | **False**. Sixteen in a row that find no account, or are refused for their value, put his next one without a proof out of reach (`../rules/card-numbers-design.md` §5.3). What a stranger can do is in §30.7: his tries make such a gap only where the stream gives them the cardholder's request numbers |"),
# 7
('made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-1835`).','made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-1835`). The file in the tree was made before the versions were joined, by programs without versions 7 to 9. Its tables are not true of this text, and it is made again with a model of all versions up to 12 before a test uses it.'),
('made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-2415`).','made by two further programs, are given to the pipeline and to the oracle (`NC-GYM-CARD-PROOF-2415`). The file in the tree was made before the versions were joined, by programs without versions 7 to 9 and 17. Its tables are not true of this text, and it is made again with a model of all versions up to 20 before a test uses it.'),
('and used again in the interval after that (`NC-GYM-CARD-PROOF-2482`) |','and used again in the interval after that (`NC-GYM-CARD-PROOF-2482`). The file in the tree was made before the versions were joined, by programs without versions 7 to 9, 17 and 20. Its tables are not true of this text, and it is made again with a model of all versions up to 21 before a test uses it (`NC-GYM-CARD-PROOF-2497`) |'),
# 20-6
('`../rules/entry-limits-waiting-examples.md` has no case yet.','\n\n**Reversals and parts.** The examples W01 to W11 of `../rules/entry-limits-waiting-examples.md` are cases of `attack oracle` as well, run and judged as entry cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2439`). Version 20 is not built without them: a program that gives a virtual card too much back after a reversal passes all 44, and the card can then be spent twice. *Open:* their streams have to be worked out from the tables with a model that has versions 7 and 20 together.'),
("**Not attacked**: no named set has a virtual card beside one of the two. `../rules/entry-limits-waiting-examples.md` has the cases that wait |","**Not attacked by a named set**: none has a virtual card beside one of the two. The cases W01 to W11 are what there is (`NC-GYM-CARD-PROOF-2439`) |"))
for i,v in (('1835','12'),('2415','20'),('2497','21')):
    line(P,'PROOF-'+i,'vectors.json` to the pipeline','vectors.json`, made by models of all rules versions up to %s, to the pipeline'%v)
# 6
line(P,'PROOF-1454','`--rules-version 12` or `--rules-version 17` is given','`--rules-version 12`, `--rules-version 17`, `--rules-version 20` or `--rules-version 21` is given')
s=open(subs.D+P).read(); k=s.index('- [ ] **NC-GYM-CARD-PROOF-2414**')
s=s[:k]+"- [ ] **NC-GYM-CARD-PROOF-2439** — When `card-year attack oracle` runs, it shall also run each of the examples W01 to W11 of `../rules/entry-limits-waiting-examples.md` at rules version 20, as one stream with the CHECKPOINTs that NC-GYM-CARD-PROOF-2410 gives an entry case, require of it what NC-GYM-CARD-PROOF-2411 and NC-GYM-CARD-PROOF-2412 require of an entry case, and fail if it did not run every one of them.\n"+s[k:]
open(subs.D+P,'w').write(s)
sub(R+'entry-limits-waiting-examples.md',('Until then no requirement line cites one, and none is a case of a suite.','They are cases of the suite `oracle` (`NC-GYM-CARD-PROOF-2439`), and version 20 is not built before they run there; their streams wait for such a model.'))
# 9
sub(R+'stand-in-complete-specs.md',('and `STANDIN-158` to `STANDIN-178`, which bind the invariant checker.','and `STANDIN-158` to `STANDIN-179`, which bind the invariant checker.'))
# 13
sub(R+'entry-limits-design.md',('With fifteen lost nobody notices anything.','With fifteen lost at the start of a window nobody notices anything. Where requests of the account were answered since the last step, the one behind the gap is within reach but beyond the sixteen places of the log, and gets no answer until the next step.'),
# 20-2
('the late answer only tells the issuer\'s books of it. It uses no point and is not held to a ceiling.','the late answer only tells the issuer\'s books of it. It uses no point and is not held to a ceiling. The price: with a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle (§3.1), and the same purchase is refused when the issuer is quick and approved when it is slow. *Open*, `../decisions/entry-limits.md`, element 3.'))
sub('decisions/entry-limits.md',("### 4. When does a virtual card get an amount back?","**What the first option costs.** With a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle, and the same purchase is refused when the issuer is quick and approved when it is slow.\n\n**Open: does the issuer's late yes use points?** The selection says no. The other reading is that late approvals count towards the points once the issuer knows of them, and it is what a specialist would more likely expect. It needs the entry method on the late answer, or a byte of the network, and says what happens when the points are used up before the late answer comes. Nothing in the first option decides it: that the limits do not bind the network says nothing of what a later yes of the issuer uses.\n\n### 4. When does a virtual card get an amount back?"))
# WORLD-1805
D='world/world-design.md'
sub(D,('**The kinds 65 to 94, 164 to 173 and 188 to 193 at this version** (`NC-GYM-CARD-WORLD-1805`). ','**The kinds 65 to 94, 164 to 173 and 188 to 193 at this version** (`NC-GYM-CARD-WORLD-1805`). *These readings were added when the versions were joined. No text of a single version has them and no model has played them; the author of version 21 has to confirm them, and each kind is played once before a test rests on one.* '))
s=open(subs.D+D).read()
import re
for a in ('Of its 433 targets in `limited`, 14 are',): assert s.count(a)==1
sub(D,('Of its 433 targets in `limited`, 14 are','Of its 433 targets in `limited`, counted as in §28.2, 14 are'))
m=[l for l in s.split('\n') if l.startswith('No issuer has limits that low')][0]; print(m[-400:])
m=[l for l in s.split('\n') if l.startswith('It is `credentialed` (§20.2) with `rules_version = 21`')][0]; print(m[-500:])
# register, section 9, 11
C='card-year-design.md'
o='| 2 | Mastercard Switch Rules | 16 December 2025 |'
sub(C,(o,"| 2 | Mastercard Rules | 1 December 2026 | the publisher's rules page; PDF, SHA-256 begins `34a1fc09281a74ca` | read as text for rule 6.1.4 | area 9, who keeps the numbers and checks a token's value |\n| 2 | Security Rules and Procedures, Merchant Edition (Mastercard) | 4 August 2026 | the publisher's rules page; PDF, SHA-256 begins `ebfd7a202b9008b2` | read as text in part, and searched | the limits by entry method; nothing is taken from it |\n| 2 | Fact sheet on smallest and largest transaction amounts (Mastercard) | February 2015 | the publisher's rules page; PDF, SHA-256 begins `fa05c16b035bdf25` | read as text, whole | the limits by entry method; nothing is taken from it |\n"+o),
('Three choices strain the project design (`docs/high-level-design.md`). Each is taken knowingly.','Five choices strain the project design (`docs/high-level-design.md`). Each is taken knowingly.'),
('| The attack suite has a long tier','| A request number names a place in a table whose size is fixed before the run, and the window of an account only moves forward | The same tenet, from its other side: what is bounded can be used up. No tenet promises an application that it stays reachable, but the purpose of §1, an error that costs money, asks for it | From version 20 on a request without a proof leaps over fifteen numbers at most, so one request no longer ends an account. A stranger who knows the bare number still can, with one request of a cent for every sixteen numbers that are left, and a hundred of them use up the points of a cycle. Then the cardholder gets no answer, in the first case by chip and phone either, for the rest of the run. Accepted and stated (`rules/entry-limits-design.md` §3.1, `decisions/entry-limits.md`): the rules have no way to put numbers back. |\n| From rules version 21 on a list of card numbers stands beside the slot table, in memory and in a file `numbers.bin` | *State indexed by entity*: until then everything that a run knows is in the slots, and one image is all that a restart needs. And *Bounded memory*: the file grows during the run | The list cannot be a slot, since the number is what leads to the account. It takes the way that the engine has for a slab: entries are only appended, they are synced before the barrier they belong to, the image holds the length that counts, and a restart cuts the file there. It has at most four entries for each account. The image and the file belong together; one without the other is refused or finds no account (`rules/card-numbers-design.md` §6, `engine/engine-design.md` §25). |\n| The attack suite has a long tier'),
('3. Whether clearing positions need more than the WORLD slot when there are several acquirers.',"3. Whether clearing positions need more than the WORLD slot when there are several acquirers.\n4. Whether an approval that the issuer confirms late uses points of the entry limits (`decisions/entry-limits.md`, element 3). Version 20 says no."))
print('bad',subs.bad)
