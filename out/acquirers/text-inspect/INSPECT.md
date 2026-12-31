# Rules version 19, acquirers: inspection of the design text

*This verdict is for `1b5f84ab`. The repaired text at `00c684b7` has a verdict of its own under "Second look" at the end.*

**DO NOT MERGE.** Code lanes should not start from this text as it stands. The money rules are right as far as I could test them: my own model agrees with every example, every vector and both models of the author. What stops it is a small number of requirement lines about the manifest, the stream checker and the invariant checker which say the opposite of each other for version 19. They are quick to repair.

Inspected: branch `cc/acq-text`, commits `c9e66137..1b5f84ab`, on 30 December 2026. Base: `cc/v9-text` at `c9e66137`. Paths below are inside `docs/intent/gym/card-year/` unless they start with `/`. Amounts are in cents. The examples use three acquirers; merchant 77 belongs to bank 3 and merchant 78 to bank 1.

"Bank" means the merchant's bank (acquirer). The "unassigned bank" is the slot that is owed what no request record explains.

## 1. Blocking findings

### B1. Three requirement lines forbid what version 19 needs (this lane's fault)

**Place.** `world/world-specs.md`, `NC-GYM-CARD-WORLD-506` and `NC-GYM-CARD-WORLD-521`; `world/world-design.md` §6, the list of what the manifest reader refuses, the item on the version 7 additions (line 578); `proof/proof-specs.md`, `NC-GYM-CARD-PROOF-1417`.

**What is wrong.**

- WORLD-506 says that a manifest whose version "is neither 7 nor 9" and which has a line of a part setting is refused. Every version 19 manifest has these lines: WORLD-507 (changed by this lane) refuses a version 19 manifest that lacks them. By the two lines together the reader refuses every manifest of version 19.
- WORLD-521 says that where the version "is neither 7 nor 9" the checker reports neither property W21 nor W22. World design §17.3 says that W15 to W24 hold for a version 19 stream, and WORLD-519 and WORLD-520 (both changed by this lane) report W21 and W22 there. The new mutation kinds 83 and 84 are listed as breaking W21.
- The item in §6 repeats the first fault in the design.
- PROOF-1417 says that from version 9 upward the invariant checker judges V13, the rule on bytes that must be zero, in the form of refunds design §8. In that form APPROVAL bytes 40 and 41 and REFUND byte 2 must be zero. The new PROOF-1465 gives V13 another form from 19 upward. A checker that follows PROOF-1417 reports a violation for every posted purchase. The rules leaf has the same pair and got it right: REFUND-065 now ends at 18.

**How I know.** By reading, then by a script that lists every line that excludes versions and does not name 19. None of the three is among the 163 lines that the lane reworded. The sister lines of the first two for version 9 (588 and 599) were changed. All three were right on the base. The author's `lines_check.py` cannot see this: it checks that the lines that were changed are listed, not that a line was forgotten.

**Smallest change.** "none of 7, 9 and 19" in the three world places. In PROOF-1417, "9 or higher" for V2, V3, V4, V20, V24 and V25, and "9 to 18" for V13.

### B2. Places that already leave out version 9, and now leave out 19 as well (the base's fault, to be extended here)

**Place and fault.**

- `world/world-design.md` §6, the item on the version 5 additions (line 577): refused when the version "is neither 5 nor 7". Version 9 and version 19 manifests have these lines (WORLD-425 and WORLD-426 say so).
- `world/world-specs.md`, `NC-GYM-CARD-WORLD-304`: `Rules::of` returns `Unknown` for "any number above 7". WORLD-558 returns a `V9` for 9, and the new WORLD-630 a `V19` for 19.
- `world/world-specs.md`, `NC-GYM-CARD-WORLD-100`: the manifest carries `slot_count` as `1 + accounts × (2 + statements + approvals)`. The line names no version, and the preamble says that such a line covers every version. WORLD-586 gives another number for 9 and the new WORLD-643 another for 19. `NC-GYM-CARD-WORLD-007` has the same formula for the refusal by `world::generate`. The rules leaf bounded its own line (`WIRE-030`, "8 or lower"); the world leaf did not.
- `proof/proof-specs.md`, `NC-GYM-CARD-PROOF-1242` ("5 or higher") and `NC-GYM-CARD-PROOF-1196` ("4 or higher"): `report statements` prints the line that it prints at the version before. PROOF-1380 adds the text `, refunds` to that line from version 9 upward. PROOF-1324 was ended at 8 for this reason; these two were not.
- The third paragraph of `engine/engine-specs.md` ("1, 2, 3, 4, 5 or 7", "all six") and the preamble of `world/world-specs.md` ("rules versions 2 to 5 and 7") define terms for a list of versions without 9 and 19.

**Whose.** All are the base's. The repair of version 9 has not reached `cc/v9-text`, which still stands at `c9e66137`. When it comes it will say 9; this lane has to add 19 at the same places. WORLD-007, WORLD-100, PROOF-1196 and PROOF-1242 may not be on version 9's list of three places: whoever repairs it should be told.

**Smallest change.** Bound WORLD-007, WORLD-100, WORLD-304, PROOF-1196 and PROOF-1242, and name 9 and 19 in the other places.

Version 7's missing line on when the term of an approval starts is written on `cc/v7-text` (`de7851bc`) and is not under this branch. It arrives by a merge and needs nothing from this text.

## 2. Other findings

**N1. "No free byte on the approval that the issuer's operator may write" is not true on this tree.** Places: `rules/acquirers-design.md` §9, `engine/engine-design.md` §13.1, `decisions/acquirers.md` §7 ("none of those is free on APPROVAL"). The operator may write bytes 0 to 31 (`src/ops/issuer.rs:15`). Byte 1 of APPROVAL lies there and is reserved: rules design §12 lists it as free and the new line ENGINE-RUN-248 lists `1..2` as reserved at version 19. It is promised to two later areas, seven bits to one and one to the other. So the mark is not impossible. It is a choice about room. The decision lists "a byte on APPROVAL that the issuer's operator may write" as what would reopen the choice; by its own words that condition is met now. *Change:* "the one free byte there, byte 1, is planned for later areas", in the three places. The rest of claim 1 is right (section 4, place 1).

**N2. One invariant is missing and can be had for nothing.** See place 2 in section 4. Text §9 says that a table with a request approved through the wrong bank satisfies every invariant "with the ingress at hand as well". That is true of VQ1 to VQ8, and false of what a checker with the ingress could see. *Change:* add a ninth, or say that it was left out and that only the comparison with the oracle covers it.

**N3. The sentence on money owed to a bank that did not claim it does not tell the size.** See place 3. The smallest and the worst case are missing, and the worst runs the other way: a foreign charge of 1 cent makes the true charge of 10,000 disappear, and no dead letter tells of it. *Change:* one sentence and one example.

**N4. A request whose two halves name different merchants is not in the text.** The deciding half names merchant 77 through bank 3 and is approved; the recording half names 78 through bank 1; merchant 77 charges through bank 3. The posting goes to bank 1, 10,000. This follows from the rules (the record is what counts), and every invariant holds. The same kind of stream is in the suites already ("legs that differ"). *Change:* one row or example.

**N5. The planted images of proof design §19 (PROOF-1469) test one clause in four of the new invariants.** I took 23 clauses out of the author's checker, one at a time, and judged the planted images again. Five removals were noticed and 18 were not. Not covered: VQ1's bound and its "money without a bank"; both halves of VQ2 but the plain one; the refunds and the unassigned bank in VQ3; the refunds in VQ4; all of VQ5; three of the four clauses of VQ6; three of the four of VQ7, among them that a mark stays; in VQ8 the bank of an approval; bytes 1 and 3 of a refund in V13. A checker in Rust that forgets any of them passes the tests that this text asks for. *Change:* an image for each clause, at least for VQ5, VQ7's nets and VQ8's bank.

**N6. WORLD-625 forgets settings.** Making a version 19 parameter set from a version below 7 needs the settings of world design §2.4 to §2.7 too. The line gives defaults for §15.1 and §16.1 only. The design and PROOF-1432 have all of them. *Change:* name §2.4 to §2.7.

**N7. The nearest published rule is not cited.** Transaction Processing Rules, 9 June 2026, rule 2.20 "Correction of Errors": who is enriched by an error reimburses the one who bore the loss. The author's page lists it as read; no document names it. Design §12 says "No source covers a wrong bank". That is true of the exact case, but this rule speaks to the money in place 3, against leaving it where it is. *Change:* one row in §12 and one clause in the decision.

**N8. World design §1 still says "Six rules versions" and ends its list with version 7.** The base has it too. "Everything here holds for all unless it names a version" then does not reach 9 or 19. Likewise §15: the part settings are "drawn from in version 7 worlds only", the reader refuses them "at another version", and `to_bytes` writes them "at version 7 alone", while the lines cited there now say 7, 9 or 19. *Change:* the same words that §16 was given.

**N9. A bank's number read or stored as one byte passes everything.** The number has 16 bits. I planted a program that reads only the low byte: 38 examples, 30 streams, 100 vectors and all invariants stayed silent. The largest bank number that can be right in any vector is 200; the only wrong numbers above 255 are 256 and 65,535, whose low bytes 0 and 255 are wrong too. *Change:* one line in example RQ31 with number 259, whose low byte 3 is the right bank, and one example or vector with `Q` above 255 that posts something to a bank above 255. Likewise, a merchant number read as 16 bits is caught by the vectors and by no example.

**N10. The author's prose check covers less than its name says.** Of 23 errors I planted in the pages, 20 were noticed by neither `acquirers_check.py examples` nor the comparisons of `acquirers_prose.py`: signs in the table of postings, the bound of `Q`, the slot of an acquirer, a response code and a CRC in requirement lines, the closed day in a requirement line, the banks named in the sentences under the examples. I found no such error in the pages, but nothing guards them at a later edit, and the merges will edit them.

**N11. A consequence is not put in words the decider can use.** The decision says "neither is closed". It does not say plainly: one shop can charge a purchase approved for another, the cardholder pays, and no savepoint ever shows it.

## 3. What I ran

My model is the version 9 inspector's model, extended from the documents before I opened the author's models. It is in `model/` with a README. Load on the machine was 35 to 60 throughout, so no times are given.

| Check | My result |
|---|---|
| My model on the 38 examples, every stated value, again with a restart at every barrier | 1,228 values, 0 differ |
| My model on the author's 100 vectors (76,664 records): table, egress, dead letters, every named slot | 0 differ |
| 300 own streams, right banks only, version 19 beside version 9 | 73,610 records, 25,917 barriers, 1,815 approvals posted, 1,596 refunds credited: 0 differ but for the allowed bytes |
| 300 own streams with wrong banks, foreign merchants and missing records, my model beside both models of the author, his invariants and mine | 72,086 records, 24,550 barriers, 1,421 dead letters, 198 requests with code 4, 196 approvals owed to the unassigned bank, 134 marked refunds: 0 differ, 0 violated |
| The author's `lines_check.py` and `sections_check.py` | 2,998 lines before, 3,172 after, 174 new, none lost, 214 references: as he says |
| The author's `examples`, `raised`, `dropped`, `planted`, `vectors` | the numbers of his page |
| `acquirers_world.py` | the numbers of his page: no dead letter, no broken W25, the scarcest situation 88 times, positions add up to 0 |
| `acquirers_world.py attacks` | kinds 80 to 89, 3 targets each: all act as world design §17.4 says, kind 83 with the changed rule included |
| `acquirers_world.py judged` | version 19 equals version 9 but for the allowed bytes, no invariant violated |
| `acquirers_prose.py` | everything right, 154 numbers raised by one, 0 not noticed |
| The author's 49 misreadings, each on 40 streams (he ran 10) | 49 of 49 show on a stream and break an example; 4 pass every invariant (place 7) |
| 30 errors of mine in the author's model A | 2 turned out to change nothing. Of the other 28, 20 broke an example, 6 were seen by streams and vectors only, 2 by nothing |
| 23 errors of mine in the pages | 3 noticed (an outcome at intake, the invariant of a planted image, the case of a mutant), 20 not (N10) |
| 23 clauses taken out of the author's invariants | 5 noticed by the planted images, 18 not (N5) |
| Rust: `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors` | at `1b5f84ab`: 826, 234 and 74 passed, 0 failed, 4 ignored (place 11) |

The two planted errors that nothing noticed: a bank's number read as one byte (N9), and an issuer computed from the account in blocks in place of `account mod issuers`. The second is hidden because every example and vector has 2 accounts and at least 2 issuers. The issuer rule is as old as version 1 and the generated set `acquirers` has 48 accounts, so the comparison with the oracle over that set should catch it; I did not run it.

The six that no example shows, though streams and vectors do: a merchant number of 16 bits; a refund booked only up to what the purchase has posted; a refund counted into the next day's net; a reversal from the wrong bank that takes effect only while nothing is cleared; a wrong-bank request approved once the account has a balance; a wrong-bank charge taken when the approval is unknown. The fifth passes every invariant of the text. An example for the second and the fifth would be worth its place.

## 4. The eleven hard places

**1. No operator can write the mark.** The masks in the code are: `card.edge` none, `card.network` bytes 32 to 39, `card.issuer` bytes 0 to 31. The mask of `card.limit`, 40 to 47, is so far only in the text. A mask is one constant for all kinds of slot. So byte 42 cannot be written by the issuer's operator; the limit's operator may write it but may not read the approved merchant, and it runs before the issuer, so nothing can be passed to it. The settlement step could write the byte and never sees the charge. That much of the claim holds. "No free byte" does not (N1). For the decider: the design states the consequence in rules terms ("only the input tells the two apart"); the plain sentence is missing (N11).

**2. No invariant notices a request approved through the wrong bank.** One exists, and it needs what VQ8 needs, the table and the input at a barrier: *where `response` or `decision_log` says that a request was approved, the first accepted `AUTH_DECIDE` with its number named the right issuer and the right bank.* I call it VQ9. It holds on all examples and on the 600 streams of section 3. I then changed my model in two ways and ran 40 streams each:

| Wrong program | Table differs on | The text's invariants | VQ9 |
|---|---|---|---|
| A request through the wrong bank is answered like any other | 19 of 40 | silent | all 19 |
| It is thrown away and its number stays free | 19 of 40 | one stream, by VL2 | 13 |

Without VQ9 only the comparison with the oracle finds the first. A kill cannot show it: the wrong answer is the same before and after a restart. A planted image shows it only if the checker has VQ9. What VQ9 still leaves open: a request through the wrong bank that is refused under another code.

**3. A bank can be owed money that another bank claimed.** Smallest stream: one approval of 10,000 for merchant 77, one charge that names 78 and comes through 78's bank.

| Stream | Account | Bank 1 shown / claimed | Bank 3 shown / claimed |
|---|---|---|---|
| Charge of 10,000 by 78 | 10,000 | 0 / 10,000 | 10,000 / 0 |
| 6,000 by 77, then 4,000 by 78 | 10,000 | 0 / 4,000 | 10,000 / 6,000 |
| 10,000 by 78, then 10,000 by 77 as the same part | 10,000 | 0 / 10,000 | 10,000 / 10,000 |
| **1 by 78, final, then 10,000 by 77 as the same part** | **1** | 0 / 1 | **1** / 10,000 |
| 10,000 by 78, then 10,000 by 77 as the next part | 20,000 | 0 / 10,000 | 20,000 / 10,000 |

The error is as large as the foreign charge, or as large as the true charge that it pushes out. In the fourth row the cardholder pays 1 cent, the shop's claim is gone and nothing in the dead letters says so. The text states that a repeated part is dropped, and gives only cases of equal or higher amounts. Closing this needs two things: the merchant or the bank of the charge stored on the approval at intake, which means byte 1 or another cut of the masks, and a rule on who is owed. The decision (§6) also considers ignoring such a charge and rejects it, because the claim would leave no trace and because the outcome would depend on whether the record of the request came first. It does not say whether the issuer's operator, which may read both merchants, could write a dead letter instead. Today only `card.edge` rejects; I did not test whether another operator may. The first objection would fall if it can, the second would stay.

**4. The two items for a specialist.** One account, one statement.

| | As the text has it | The other way |
|---|---|---|
| Charge of 10,000 from the wrong bank, never sent again | cardholder pays 0; shop not paid; the hold ends by its term | cardholder pays 10,000 at once |
| The same, sent again by the right bank within the term | pays 10,000 once; bank 3 owed | pays 10,000 once; the right claim is dropped as a repeat |
| Refund of 60,000 from the wrong bank, whole statement returned, never sent again | credited: owes 0 | refused: owes 60,000 for returned goods and a late fee of 2,500 |

Both choices follow the cardholder's money. What the published rules say is in section 6. The author's statement that no text covers a wrong bank stands after my own search of every text in `/home/julian/Projects/mc-docs/` and of the Transaction Processing Rules, with the addition of rule 2.20 (N7).

**5. Cardholders' money equals version 9's where every record uses the right bank.** Confirmed on 300 own streams, byte for byte on every slot of version 9 but APPROVAL 40 and 41 (row 3 of the table above).

**6. Orders with two banks on one approval.** I ran 21 on my model and on both models of the author: 42 comparisons, 0 differ, and the invariants hold in all. The table shows the ones that say something.

| Order | Account | Bank 1 | Bank 3 | Unassigned |
|---|---|---|---|---|
| Charge of 77 through bank 1 only | 0 | 0 | 0 | 0 |
| Then through bank 3 | 10,000 | 0 | 10,000 | 0 |
| Parts 6,000 and 4,000 by 77 and 78, either order | 10,000 | 0 | 10,000 | 0 |
| Reversal by bank 1, or by 78, of the open approval | 0 | 0 | 0 | 0 |
| Reversal by bank 1, then the charge | 10,000 | 0 | 10,000 | 0 |
| Purchase through 77, refund by 78 | 0 | −10,000 | 10,000 | 0 |
| Purchase through 77, refund of 77 through bank 1 | 0, marked | 0 | 0 | 0 |
| Reversal in full, then a refund through bank 3, nothing posted | −10,000 | 0 | −10,000 | 0 |
| Request through bank 0 or bank 4, then the charge through bank 3 | 10,000, code 4 | 0 | 10,000 | 0 |
| Request halves name 77 and 78, charge by 77 | 10,000 | 10,000 | 0 | 0 |
| No record of the request, charge by 77 | 10,000 | 0 | 0 | 10,000 |
| The same, then a refund by 77 | 0 | 0 | −10,000 | 10,000 |

Silent in the text: the row with two merchants in one request (N4), and the refund after a full reversal, which version 9 decides and no example of this area repeats. A merchant that changes its bank during the year does not exist here. The text says so (design §12.1, HR-Q1).

**7. The misreadings on 40 streams.** I ran all 49 at the head: each shows on at least one stream and breaks at least one example. Four pass every invariant on the streams judged (the first 20 that show them):

| Misreading | Shows on | Caught by examples |
|---|---|---|
| A request through the wrong bank is answered as any other | 20 of 40 | RQ3, RQ4, RQ31, RQ36 |
| A request through the wrong bank leaves its number free | 20 of 40 | RQ3, RQ4, RQ31, RQ36 |
| A charge from the wrong bank vanishes without a dead letter | 20 of 40 | RQ6, RQ7, RQ11, RQ30, RQ31 |
| The bytes behind the bank's number are not read | 1 of 40 | RQ34 |

The first two are what VQ9 would notice (place 2). The third leaves the right table; only the comparison of the outputs can see it. The rarest are the fourth, on 1 stream of 40, and two others on 4 each: a wrong-bank charge that releases the hold, and a wrong-bank refund booked to its sender.

**8. The 163 reworded lines.** I compared them by script and read each one that is not a plain list. 121 only gain 19 in a list. 15 turn "or higher" into "to 18". 27 are bounds, exceptions "where `R` is 19 or higher" and lists of kinds. `REFUND-012` replaces the end of a range by a formula that gives the same number at versions 9 to 18. None changes what a version with code has to do. Each line that now ends at 18 has a counterpart at 19. The fault is in lines that were *not* reworded (B1).

**9. Mid-year.** The text and the year-change text (`14d2f2ed`) agree: no run changes into or out of 19. By the year-change text's first condition, the same number of slots, the change into 19 is *impossible*, not merely *not offered*. The acquirers text gives that reason and does not use either word. One word would help: the refusal is about `--apply-rules`; a later change from 19 to a higher version with an equal table is not ruled out by it.

**10. Written side by side.** Disputes need nothing from here ("move no position"). Chargebacks need the bank of every posted purchase, writable `position` and `day_net`, the banks' day as the last item of a step, an unassigned bank that can be booked, and refunds booked to their own merchant's bank. All five are in the text (design §11), and the pair file on `cc/cb-text` describes them the same way. Collisions are in section 8.

**11. Rust.** The run started on 31 December at 11:45:47, after the laptop had woken at 11:15:08, and ended at 11:49:40 with exit code 0. The kernel log shows no suspension in between. Library: 826 passed, 0 failed, 2 ignored. `proof-core`: 234 passed, 0 failed. `proof-errors`: 74 passed, 0 failed, 2 ignored. The load was 12 at the start. More targets are not needed, since no Rust file differs from the base.

## 5. Where the text was silent or double

Double: B1, B2, N8. Silent: the two halves of a request that name different merchants (N4); the size of a lost true charge (N3); a refund after a full reversal. My model needed no guess for any example.

**Two models written two ways.** True for what is new. Model A books each posting as it happens; model B adds the positions up again from the table. Both stand on the author's version 9 models and are by one author; the world's `judged` check uses A's bookkeeping for both sides. My own model is the independent one and agrees.

**The other conditions.** No card network is named in a specs file. Nothing allotted to another area is claimed; byte 42 is given back. The decision document reads cold, without narration. The changes to shared files are listed and I found none that is not needed. New lines are one sentence with one "shall" each, all marked open.

## 6. Outside sources

| Source | What the text makes of it | My reading |
|---|---|---|
| Transaction Processing Rules, 9 June 2026: 1.2, 2.11.2, 2.13.1, 3.15, 3.15.1 | acquirer obtains authorizations; a reversal is matched without the bank; time limits | confirmed |
| Same, 2.1 | the acquirer passes the answer on | the rule says it in so many words only for refund authorizations; for others it is implied |
| Same, 2.13.2 | the issuer posts a refund within a day | confirmed, and the strongest basis for crediting the refund |
| Same, 2.18.1 | rejected clearing is corrected and sent again | confirmed, "as appropriate": a duty to look, not a promise that it comes |
| Same, 2.20 | not cited | see N7 |
| Mastercard Rules, 1 December 2026: 5.4.1, 5.13, 8.1 to 8.3 | net settlement, the merchant is paid by its acquirer | confirmed |
| 12 CFR 1026.12(e)(2) | credit within 3 business days, no exception for a wrong bank | confirmed from the eCFR text |
| Settlement Manual, clearing specifications, Chargeback Guide | named as not opened | I did not open them either |

## 7. The forks

1. **A charge that names another shop leaves no trace on the approval.** Acceptable for now, on the true ground: the last free byte is promised elsewhere. Objection to expect: a real issuer sees the shop's name on the charge and the cardholder disputes it. Without a stored trace the later dispute area cannot tell this case.
2. **The approved shop's bank is owed.** Right for a model in which only the approval says who was meant. Objection to expect: in practice the bank that presented the charge is paid and errors are put right between the banks afterwards. A specialist should see row 4 of place 3.
3. **A charge from the wrong bank is refused.** I agree. It is the cheaper one to reverse and never charges the cardholder by mistake. Objection to expect: the network would normally reject such a message before the issuer sees it, so this is the network's edit, played by the card year.
4. **A refund from the wrong bank is credited and marked.** I agree. Objection to expect: an issuer credits what the network delivers; it has no list of which bank serves which shop.
5. **A request through the wrong bank uses up one of the month's requests.** Consistent with a wrong issuer today. Objection to expect: a cardholder loses a request by someone else's mistake. The amount at stake is one declined purchase.
6. **A charge without a request record is owed to nobody by name, for good.** Acceptable. Objection to expect: the charge itself names the shop, so the creditor is known in reality.
7. **A net belongs to the day of the step that booked it.** This is how a cut-off works. No objection expected.
8. **Three banks, equal shares.** Invented and said to be so.

## 8. What will collide at the merges

- **Numbers.** Engine, world and proof lines were counted on this base. The same ids are taken on `cc/v11-text` (50), `cc/cb-text` (98), `cc/openings-text` (2: ENGINE-TICK-048 and 049) and `cc/v13-text` (1: ENGINE-OPS-095). Mutation kinds 80 to 89 and property W25 are taken on several branches. The facet `ACQUIRER`, the invariants VQ and the house rules HR-Q collide with nobody.
- **Bytes.** No other `cc/*-text` branch uses payload bytes 36 and 37 or REFUND byte 2. `cc/v13-text` has a layout row that calls byte 36 zero and an example that dead-letters a value there (`approval-kinds-examples.md`, line 1287): both change at the merge.
- **Text.** Trial merges stop in 91 to 125 places a branch (openings 91, v13 109, v11 124, chargebacks 125), mostly in the world leaf, `rules-design.md` and `proof-design.md`.
- **Statements.** `cc/v11-text` still calls acquirers absent in `card-year-design.md`.
- **Meaning.** Chargebacks add a term to VQ3 and VQ4. Each version between 9 and 19 has to go into the lists that say "7, 9 or 19", and B1 shows how easily one is missed: a script that looks for lines which exclude versions should be part of each merge.

## 9. For the builders, beyond the author's list

Rust places that read or list versions, slot kinds or the end of the table: `src/wire/record.rs:33,49`; `src/wire/plan.rs:210`; `src/wire/layout.rs:527,625,659`; `src/wire/consts.rs`; `src/run/inputs.rs`; `src/proof/check.rs:169,265,276,314,588,650,878`; `src/proof/digest.rs:133,332`; `src/proof/kills.rs:304`; `src/proof/rundir.rs:79`; `src/proof/barriers.rs:914`; `src/proof/report_cmd.rs:108`; `src/proof/cli.rs:35`; `src/world/request.rs:63`; `oracle/src/plan.rs:47` to `105`; `oracle/src/settle.rs:561` to `567`; `oracle/src/record.rs:189`. Two tests read a design document, as the author says: `tests/proof-errors.rs:164` and `tests/proof-core/versions.rs:606`.

## 10. What I did not verify

- The unchanged lines of the four leaves were not all read in full, as the brief asks. Read in full, but for the ends of the longest: those of the refunds page. Read in their first 200 to 560 characters: the lines on bytes of the parts page, the engine lines that name a version from 7 on, the proof lines from 1311 to 1429, the world lines from 405 to 515, and the proof and engine-run lines that say "or higher". The rest was searched by script for versions, table size and reserved bytes. B1 and B2 came from this. A contradiction in a line that names no version could remain.
- `docs/lid/workflow.md` and the inspection of version 7 were not read, and the disputes text (`cc/v11-text`) only where it touches this area.
- The pairs with versions 6, 8 and 10 to 18 cannot be run on this tree.
- The Settlement Manual, the clearing specifications and the Chargeback Guide were not opened.
- No pipeline or oracle exists for version 19; all agreement is between Python models.
- Of the Rust tests only the three targets of place 11 were run.

I changed nothing outside my scratch directory and this folder, with one exception: a trial `git merge-tree --write-tree` in `/home/julian/Projects/nanocrick` wrote unreferenced objects into its object store. No ref, index or worktree changed.

## Second look

**MERGE, with four things to do before the join.** Both blocking findings are closed. The code lanes may start from `cc/acq-text` at `00c684b7`. I found no wrong amount, byte or outcome in the text of version 19 itself.

Before the join:

1. Repair `RULES-SETTLE-051` to `054`, which are false at version 19 as they are worded (point 1).
2. Read the rest of the lines that name no version. The four lines above are among them.
3. Name bits 6 and 7 of `legs` where the text says that an approval has no room for a mark (point 2).
4. Decide what the lines that say "19" alone mean at versions 20 and 21, which already stand on `cc/line` (point 7).

Inspected on 31 December 2026: `1b5f84ab..00c684b7`, that is `ca2070f9` and `00c684b7`.

### 1. B1 and B2

**Closed.** I read each changed line. `WORLD-506`, `WORLD-521`, world design §6 and `PROOF-1417` no longer contradict version 19. `WORLD-007`, `WORLD-100`, `WORLD-304`, `PROOF-1196` and `PROOF-1242` are bounded. The two further lines that the author found, `WORLD-287` and `ENGINE-TICK-031`, are right now. His script reports nothing left to read in its other four classes.

**The sample.** The script gives 1,741 entries that name no version and are not marked as read: 1,705 requirement lines (247 of the rules, 210 of the engine, 249 of the world, 999 of the proof) and 36 paragraphs of the leaves. I drew 15 lines from each of the four leaves with a fixed seed (19). The list is `model/tools/sample60.txt`.

None of the 60 is false at version 19. **One of them led me to four that are.** `RULES-STMT-034` is one of seven lines that state the worked example of rules design §10.1. They name the issuer of each request, because the answer depends on it, and say nothing of the bank, on which the answer depends too since version 19. I ran the example at version 19 with the two requests sent through the right bank, through bank 1 and through no bank (`model/old19.py`):

| Line | States | Right bank | Bank 1, or none |
|---|---|---|---|
| `SETTLE-051` | approval 7 is open with a hold of 30,000 and answer 1 | the same | declined, answer 4, hold 0 |
| `SETTLE-052` | `decision_log` `0x21`, `holds_window` 30,000 | the same | `0x44`, 0 |
| `SETTLE-053` | `confirmed_holds` 30,000, `open_to_buy` 20,000 | the same | 0, 50,000 |
| `SETTLE-054` | approval 7 is cleared, answer 1, `flags` 0 | the same | declined, answer 4, `flags` 1 |

`SETTLE-055`, `STMT-033` and `STMT-034` hold either way. All records are accepted in every column, as the lines require. A program that writes the old records, with 0 for the bank, gets the last column. The repair is a few words: where `R` is 19 or higher, every record comes from the right bank.

These four are in the unread part, so the rest has to be read before the join. I did not read it. The 247 lines of the rules and those of the engine on operators and settlement are the ones where such a fault can sit; most lines of the proof are about commands and files.

### 2. N1, the missing mark

**The fork is honest now, with one gap in its proof.** Rules design §9, engine design §13.1 and choice 7 of the decision say that a mark is possible and that room is the reason. They state the price: another cut of the bytes that an operator may write, or another layout of a byte that version 10 or 20 fills. The plain sentence that one shop can charge what was approved for another stands in the design and in the decision.

The gap: all three say that every bit which the issuer's operator may write on an approval is in use or held, and speak only of byte 1. Bits 6 and 7 of `legs` (byte 0) are also zero in version 19 (`ACQUIRER-022`), and no table of this branch says who holds them. Rules design §12, which the engine design cites, does not list them. They are in fact taken: the text of version 13 uses both, for estimates and for extending requests. A reader of this branch finds two free bits and has reason to doubt the argument. One clause in each of the three places closes it.

### 3. VQ9 and RQ39 to RQ45

**The seven examples** agree with my model in every value, table and outcome. I worked them from the text; no value of my model was changed for them.

**VQ9** was already in my model from the first look, in the same sense. It is true of right programs. I tested the case that could have broken it: the first request with a number lies beyond the 16 entries of the log, comes through the wrong bank and gets no answer, and the right bank asks later. The number is below the window from the next step on, so it is never approved, and VQ9 holds (`model/vq9far.py`, both models of the author as well).

**It closes the weak spot for an approval that should not have been given, when the checker has the ingress.** On 40 streams of mine it finds "answered as any other" on 19 of the 19 that differ. "Leaves the number free" it finds on 13 of 19. In the author's own run it is 13 and 11 of 20.

What it still misses:

- A wrong-bank request that would have been declined anyway and is refused with another code.
- A wrong-bank request that leaves its number free, when nobody asks again with that number or the later one is declined.
- A request whose two halves name different merchants, each through that merchant's own bank (RQ41, stated in design §9).
- **Without the ingress, all of it.** A check of one savepoint never sees that an approval came through the wrong bank. Design §9 says so.

One small silence: `ACQUIRER-058` does not say what holds for an approval with answer 1 and no accepted `AUTH_DECIDE` at all. My checker and the author's both report it. The line should say so.

### 4. The eight forks

**I accept all eight, and my view is stated fairly in each.** To fork 1 belongs the clause on bits 6 and 7. The page `decisions/acquirers.md` itself shows both views for four of the eight; the page for the specialist should be made from the fork section of `FOR-INSPECTOR.md`, which has all.

For a specialist:

- **Refused charge:** when a shop's charge arrives through a bank that is not the shop's, does the issuer refuse it until the right bank sends it, or post it and settle the matter between the banks?
- **Credited refund:** when a refund arrives through the wrong bank, does the cardholder get the money at once, with a mark for the banks to sort out, or only when the right bank sends it?

### 5. My model at the new head

| What | Result |
|---|---|
| 45 examples, run through and with a restart at every barrier | 2,804 values (I also check that banks left out of a table are 0): 0 differ |
| `vectors.json`, 100 vectors, some with 700 banks | 84,841 records: 0 differ |
| 150 new streams of mine beside both models of the author, his invariants and mine | 35,897 records: 0 differ, 0 violated |
| The 21 orders of two banks on one purchase | 42 comparisons: 0 differ |
| The author's `examples`, `planted`, `clauses` | as he says: 45 of 45; 41 clauses taken out, 0 not noticed |
| Nine of his 54 misreadings, 40 streams each: the five new ones, two on requests and two of the silent ones | all nine show on a stream and break an example |

The other 45 misreadings I did not repeat at this head. The three that pass every invariant are caught by these examples:

| Misreading | Examples | Source |
|---|---|---|
| A wrong-bank charge vanishes without a dead letter | RQ6, RQ7, RQ11, RQ30, RQ31 | run at this head |
| A bank's number is read as one byte | RQ31, RQ42 | run at this head |
| The bytes behind the bank's number are not read | RQ34 | my first run, at `1b5f84ab` |

**Rust.** No new run. No file outside the documents and the author's Python folder changed. The two passages that Rust tests read, proof design §6.6 and the lines of `world-specs.md` that name scale `release`, are the same byte for byte. The run at `1b5f84ab` counts: 826, 234 and 74 passed, 0 failed.

### 6. Edge audit

I took 30 of the 177 new lines at random with a fixed seed: 12 of the rules, 5 of the engine, 7 of the world, 6 of the proof (`model/tools/newlines.py` prints them). I read each with only the lines and sections it names.

**No real fork in the 30.** I found no two faithful builds that differ in a value, a byte or an outcome.

One line leaves a printed name open: `ACQUIRER-057` has the checker name for VQ7 "the slot whose bytes differ". Bytes differ between any two barriers; meant is the slot whose change is wrong.

Lines that state more than one behaviour:

- `ACQUIRER-051`: a named bank stays; the mark of a refund stays; the nets explain the change of a position. Three tests, and I would split it.
- `ACQUIRER-054`: which invariants are evaluated, and which are named as skipped.
- `ACQUIRER-057`: what is named for each of nine invariants.
- `PROOF-1435`: another version on a run of version 19, and 19 on a run of another version.
- `PROOF-1448`: a refused number of banks, and a refused table size.
- `PROOF-1475`: counts are printed, and no kill is counted elsewhere.

All but the first follow the form of earlier lines and can stay.

### 7. For the join

I read the three lines on `cc/line` at `30b58cd5`. **All three are still wrong there.**

- `WORLD-007` and `WORLD-100` give the length of the table without refund slots and name no version. `WORLD-798` on the same line gives it with refund slots at 9, 10, 12, 17, 20 and 21, so `WORLD-100` and `WORLD-798` contradict each other.
- `ENGINE-TICK-031` says "4 or higher" for the step of version 4 alone. `ENGINE-TICK-039`, `071` and `091` state other steps for 6 and 7, for 8, and for 9 to 11. The author's bound "4 to 6" is right on this branch, which has no version 6. **On `cc/line` it must be 4 or 5,** since `TICK-039` begins at 6.

**One more thing for the join, not on the author's list.** 38 of the 177 new lines speak of version 19 alone. On `cc/line` versions 20 and 21 exist, and each version contains the ones before it. Joined as they stand, `WORLD-645` forbids the manifest line `acquirers` at 20 and 21, `WORLD-648` forbids the checker to report W25 there, `WORLD-647` does not ask for it, and `ENGINE-RUN-244` leaves a number of 0 banks unrefused. Each of the 38 has to be read for 20 and 21. The author's list says only that 19 must enter the older lists.

### What I did not verify in the second look

- The 1,681 other entries that name no version.
- 147 of the 177 new lines were not audited alone; I read them in the first look or in the difference between the two heads.
- The author's `raised`, `dropped`, `compare`, `beside`, `acquirers_world.py` and `acquirers_prose.py` at the new head. I ran them at `1b5f84ab`.
- No pipeline or oracle exists for version 19.

I changed nothing outside my scratch directory and this folder.
