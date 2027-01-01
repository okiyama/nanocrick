import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
sub('PROOF-1830',"T38 at rules version 11 and","T38 at rules version 10 and")
f='rules/rules-design.md'
txt(f,"| 11 | version 8 and `disputes-design.md`:","| 11 | version 10 and `disputes-design.md`:")
txt(f,"that of version 11, in which credits are taken from it, in `disputes-design.md` §7.","that of version 9 in `refunds-design.md` §3, and that of version 11, in which credits are taken from it as well, in `disputes-design.md` §7.")
txt(f,"| DISPUTE (version 11) | `dispute(a, k) = 1 + A × (2 + C + N) + a × D + k` |","| DISPUTE (version 11) | `dispute(a, k) = 1 + A × (2 + C + N + F) + a × D + k` |")
txt(f,"In version 9 `A × F` REFUND slots follow (`refunds-design.md` §3).","In version 9 `A × F` REFUND slots stand after the approvals (`refunds-design.md` §3), and in version 11 the DISPUTE slots after these.")
txt(f,"on DISPUTE two numbers that settlement writes (version 11, `32..36`) version 9 |","from version 9 on; on DISPUTE two numbers that settlement writes (version 11, `32..36`) |")
txt(f,"| Chargebacks | REFUND `28..32` |","| Chargebacks | DISPUTE `36..40`; REFUND `28..32` holds what a refund gave back of a dispute's credit (`disputes-design.md` §13.1), and that area adds its own credits to it |")
txt(f,"bits 2 to 7 of `grace` and of `flags` on a statement |","bits 2 to 7 of `grace`, and bits 3 to 7 of `flags` on a statement |")
txt(f,"disputes HR-D1 to HR-D14 in","disputes HR-D1 to HR-D15 in")
f='rules/rules-specs.md'
txt(f,"A line here, or in the file of version 5, 7 or 8, that says \"where `R` is 10 or lower\" or that ends at 10 has a counterpart there for 11 and higher; every other line that holds at version 8 holds at version 11 as well. No rules have the numbers 9 and 10 yet.","A line here, or in the file of version 5, 7, 8, 9 or 10, that says \"where `R` is 10 or lower\" or that ends at 10 has a counterpart there for 11 and higher; every other line that holds at version 10 holds at version 11 as well.")
txt(f,"`refunds-specs.md` or `front-of-path-specs.md` that ends at `R` = 11 has a counterpart there; every other line that holds at version 10 holds at version 12 as well.","`refunds-specs.md`, `front-of-path-specs.md` or `disputes-specs.md` that ends at `R` = 11 has a counterpart there; every other line that holds at version 11 holds at version 12 as well.")
txt(f,"A line here, in `stand-in-specs.md` or in `refunds-specs.md` that says \"where `R` is 9 or lower\" or \"is 9\", or gives a range that ends with 9, has a counterpart there for 10 and higher;","A line here, in `stand-in-specs.md` or in `refunds-specs.md` that says \"where `R` is 9 or lower\" or \"is 9\", or gives a range that ends with 9, has a counterpart there from 10 on;")
f='rules/refunds-specs.md'
txt(f,"## Lines that end at version 8\n","## Lines that end at version 8\n\nWhere a counterpart named here ends at version 10 itself, its own counterpart for version 11 and higher is in `disputes-specs.md`.\n")
f='rules/refunds-design.md'
txt(f,"Bytes 1 to 3, 20 to 47, 51 and 60 to 63 are free. A credited slot never changes again.","Bytes 1 to 3, 20 to 47, 51 and 60 to 63 are free in versions 9 and 10. From version 11 on bytes 28 to 31 are `debit` (u32, written by settlement), what the refund gives back of the credits of ended disputes (`disputes-design.md` §13.1). A credited slot never changes again.")
txt(f,"Bytes `28..32` of the REFUND slot are held for that area (`rules-design.md` §12).","Bytes `28..32` of the REFUND slot, `debit` from version 11 on, are the place where that area adds what a refund gives back of its credits.")
txt(f,"**Disputes** need these:","**Disputes** (version 11) join a refund of a disputed purchase with what they do themselves. The rules are in `disputes-design.md` §13.1 and stand on these:")
txt(f,"When a disputed amount and a refund concern one purchase, the refund goes first, and only the rest of the disputed amount comes off as well.","When a disputed amount and a refund concern one purchase, the refund goes first, and no more comes off beside it than what the statement still charges for the purchase (`DISP-139`, `DISP-162`). Of 150,000 with a purchase of 100,000, of which 40,000 were returned and 30,000 are in dispute, 80,000 are asked for and not 110,000 (RD3).")
f='rules/disputes-design.md'
txt(f,"and `interest-design.md` (rules version 8, interest)\n","`interest-design.md` (rules version 8, interest), `refunds-design.md` (rules version 9, merchant refunds) and `front-of-path-design.md` (rules version 10, how a card was presented)\n")
txt(f,"Stands on: `approval-parts-design.md` (rules version 7, reversal and clearing in parts) `interest","Stands on: `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest")
txt(f,"Version 11 is version 8 with the issuer's side of that:","Version 11 is version 10 with the issuer's side of that:")
txt(f,"It takes no byte of APPROVAL, AUTH, LEDGER or STATEMENT.","It takes no byte of APPROVAL, AUTH, LEDGER or STATEMENT, and four of REFUND (§13.1).")
txt(f,"**Beside version 8.** A stream","**Beside version 10.** A stream")
txt(f,"The DISPUTE slots stand after every slot of version 8, so no other slot moves:\n\n`dispute(a, k) = 1 + A × (2 + C + N) + a × D + k`, and `slot_count = 1 + A × (2 + C + N + D)`.\n\nA later version that has several slot kinds at the end of the table says in which order they stand. These two formulas change then, and no other line.","The DISPUTE slots stand after every slot of version 10, the REFUND slots among them, so no other slot moves:\n\n`dispute(a, k) = 1 + A × (2 + C + N + F) + a × D + k`, and `slot_count = 1 + A × (2 + C + N + F + D)`.")
txt(f,"In version 11 only disputes credit a purchase. A version that brings a refund, or a credit from the merchant's side, adds its amounts to this figure and to no other line.","In version 11 refunds and disputes credit a purchase (§13.1). A version that brings a credit from the merchant's bank adds its amounts to this figure and to no other line.")
txt(f,"From there on version 8's rules go on","From there on the rules of interest go on")
txt(f,"1. **What it asks for.** Its balance, less the credited amounts on it, less","1. **What it asks for.** Its balance, less the credited amounts on it and the refunds that came off it, less")
txt(f,"No remainder is kept, as in version 8, and none is needed, since both results are what version 8 gives for their sum.","No remainder is kept, and none is needed, since both results are what `INTEREST-024` gives for their sum.")
txt(f,"This departs from version 8, which charges","This departs from what an undisputed balance gets, which `interest-design.md` charges")
txt(f,"A program that shows a statement as text says two things more than version 8 asks:","A program that shows a statement as text says two things more than version 10 asks:")
txt(f,"V1 to V30, VL1 to VL5, VP1 to VP8 and VI1 to VI6 hold in version 11, these of them in another form:","V1 to V30, VL1 to VL5, VS1 to VS6, VP1 to VP8, VI1 to VI6, VR1 to VR8 and VF1 to VF4 hold in version 11, these of them in another form:")
txt(f,"| V2, V3, V4 | the credits are taken off the balance |","| V2, V3, V4 | the credits of disputes are taken off the balance, and what a refund gave back of one is added (`DISP-113`) |")
txt(f,"| V13 | bytes 36 to 39 of a DISPUTE slot are 0; bit 2 of `flags` has a meaning |","| V13 | bytes 36 to 39 of a DISPUTE slot are 0; bit 2 of `flags` and bytes 28 to 31 of a REFUND slot have a meaning |")
txt(f,"| V20, V24, V25 | the mark and the fee are those of the smaller minimum |","| V20, V24, V25 | the mark and the fee are those of the smaller minimum, after refunds and disputes |\n| VR1 | a `debit` stands only on a credited refund that names an approval, is no more than the refund less its new part, and all that name one approval are together no more than its disputes credited (`DISP-164`) |")
txt(f,"| Interest | §7.4, §8 |","| Interest | §7.4, §8 |\n| Merchant refunds | §13.1. A refund that nobody posted is claimed with `reason` 4 |\n| Presentation | None. A claim names a purchase, however its card was presented; the forged and the proven one can both be disputed |")
import re
p=D+f; t=T[p]
a=t.index("**What later areas need.** Nothing of it is written here.\n"); b=t.index("- **The network's side** recovers")
new='''### 13.1 A Refund of a Disputed Purchase

A refund is the merchant's money, a credit after a dispute the issuer's. Both can concern one purchase, and the same money must come off once. Six rules join them; T1 to T6 are their names in `disputes-refunds-examples.md`.

1. **One figure (T1).** What is left of an approval is what was posted, less what its refunds take off, less what its ended disputes credited (`DISP-142`, `REFUND-083`). A claim is about at most that, less its open disputes. A claim after a refund in full ends in state 11 (RD4).
2. **The refund first (T2).** The old part of a refund comes off what a statement asks for. For the disputes about the same purchase no more comes off beside it than what the statement still charges for the purchase (`DISP-139`, `DISP-161`, `DISP-162`). Of 150,000 with a purchase of 100,000 in dispute that came back in full, 50,000 stay due, and not nothing (RD1). Where both have room, both come off: a refund may be for another fault than the dispute, and what is in dispute need not be paid (RD3).
3. **The credit (T3).** A dispute that ends credits at most what the first figure leaves at that moment (`DISP-143`), down to 0.
4. **The charges (T4).** The kept book leaves out the whole amount that was *found wrong*, also the part that the merchant returned meanwhile (`DISP-160`): 1026.13(e)(1) asks for the charges on the disputed amount, whoever returned it. No byte is needed for it, since the state, `disputed` and `verdict_amount` say it. So a dispute can credit 0 and still give back a late fee and interest (RD6, RD10).
5. **A purchase of the running cycle (T5).** The sum of a cycle that is free of interest so far takes a new purchase off once, for the refund first and for the dispute only as far as something remains (`DISP-163`, `DISP-165`; RD7).
6. **A refund after the credit (T6)** counts in full, as every refund does. The step that credits it takes back what refunds and credits together are above the posting, at most the credits that still stand, and writes that amount into `REFUND.debit` (`DISP-155` to `DISP-159`; RD5, RD9). It is the first figure read in the other order: otherwise the cardholder's money would depend on which came first. The DISPUTE slot does not change, and fees and interest that came back stay with the cardholder. Comment 13(c)(2)-2 lets a creditor take its credit back when the merchant has credited the same error; that the step does it by itself is HR-D15.

A step credits the payments first, then the refunds in ascending number, then takes in the claims and then the verdicts (`DISP-042`). A refund and a verdict of one step give the same balance in either order. Which of `credited` and `debit` holds the amount depends on it.

What a refund does to a due test that was already made stays as `refunds-design.md` §7.4 has it, also when a later credit judges the statement again: a refund that came after the test (`AFTER_TEST`) is not put in its place (`DISP-161`).

An unnamed refund meets no dispute. It comes off a statement as before, and nothing of it is a `debit`.

### 13.2 What Later Areas Need

Nothing of it is written here.

'''
T[p]=t[:a]+new+t[b:]
txt(f,"with the term for that side's own credits at 0 until it exists (`DISP-142`)","where that side's own credits become a further term (`DISP-142`)")
txt(f,"| HR-D14 | A withdrawal | ends the claim; the same error can be claimed again |","| HR-D14 | A withdrawal | ends the claim; the same error can be claimed again |\n| HR-D15 | A refund after a credit | the step that credits the refund takes back what is above the posting, without an order of the issuer |")
txt(f,"| **A refund after a credit for a part** (needed when refunds exist, §13) |","| **A refund after a credit for a part** |")
txt(f,"| **Two equal payments of one day** |","| **Who takes the surplus back** | The step that credits the refund (HR-D15) | An order of the issuer, as a record; a report, and no change of the balance | An order needs a record kind, and the money would stand on the account until it came. With a report alone the account keeps the same money twice |\n| **Where the surplus is kept** | `REFUND.debit`, on the refund that caused it | The DISPUTE slot, with a smaller `credited` | A dispute that has ended does not change (DV8), and several disputes can stand behind one refund |\n| **Two equal payments of one day** |")
txt(f,"| §12 | 106, 111 to 137, 151 to 152 |","| §12 | 106, 111 to 137, 151 to 152, 164 |\n| §13.1 | 142 to 143, 155 to 163, 165 |")
i=T[p].index("Lines of the other rules files that end at version 10, or name 11 as well"); j=T[p].index("\n",i)
T[p]=T[p][:i]+"Lines of the other rules files that end at version 10 because of version 11: `WIRE-017`, `SETTLE-073`, `STMT-046`, `INTEREST-036`, `-054`, `-055`, `-069`, `-073` and `-076`, `REFUND-002`, `-008`, `-017`, `-020`, `-024`, `-034`, `-039`, `-046` to `-048`, `-050`, `-052`, `-054`, `-056`, `-059`, `-062` to `-067`, `-084`, `-085`, `-088`, `-089`, `-094` and `-095`, and `FRONT-001`, `-043` and `-051`. The lines of this file stand in their place. Where a line of version 9 or 10 stands in the place of an older one, that older line ended before."+T[p][j:]
i=T[p].index("2. How a credit is taken back when the merchant"); T[p]=T[p][:i].rstrip()+"\n"
save()
