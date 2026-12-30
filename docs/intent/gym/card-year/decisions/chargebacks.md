---
node: card-year
---

# Decision: Chargebacks

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

**One document is not public.** The network's rules for chargebacks in detail stand in its Chargeback Guide, which it offers to its members only. The network publishes the shape of an exchange, in a short overview and in its two rule manuals, and this draft rests on those. It is complete without the guide: a time frame or a condition that nothing published states is the card year's own, says so, and stays that way.

## 1. Context

A cardholder disputes a purchase, and the issuer gives the money back. In the disputes area that is the end: the issuer bears the loss. In practice the issuer then turns to the other side. It takes the money back from the merchant's bank through the network, and the merchant's bank may answer and take it again.

There is a second reason to do so, and it needs no cardholder. The card year posts every purchase that a merchant claims, also one that was declined, never requested, claimed above its approval or claimed after the hold had ended. It marks the approval and does nothing more (`../rules/rules-design.md` §6.3, `approval-life.md`). An issuer can contest such a purchase with the merchant's bank.

This area adds both. It is the first one with a party outside the issuer's books that can take money from them and give it back.

The card year has several issuers, four by default, and each account belongs to one. "The issuer" is always that of the account.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. *New part* and *old part* of a credit, and *what is left of a statement*, are the words of the merchant refunds decision: the new part gives back purchases posted in the current cycle, the old part is the rest, and only the old part lowers what the last statement asks for. The rest are used here:

| Word | Meaning |
|---|---|
| Merchant's side | The merchant and its bank, the acquirer, taken as one. The card year keeps books for the bank and none for the merchant |
| Chargeback | Money that the issuer takes back from the merchant's side for a purchase, or a part of it. The record of that name is the *instruction* of the issuer's dispute desk. The chargeback goes out to the network when the books apply it, and not before |
| Answer | The message with which the merchant's side takes that money again, in whole or in part. The network calls it a second presentment |
| Exchange | One chargeback with its answer or with the silence that follows it. It is *open* from the step that applies the chargeback until the answer or the last day for one |
| Issuer's credit | What the issuer gives the cardholder when a dispute is decided for the cardholder, or lapses |
| Dispute chargeback | One that recovers an issuer's credit. It names the dispute |
| Authorization chargeback | One for a purchase that was not validly approved. It names no dispute, and the cardholder has complained of nothing |
| Contestable amount | Of an approval: what an authorization chargeback may take back. §3, choice D |
| Standing credit | What the issuer has credited for one purchase, in disputes and through this area, less what it has taken back of that after a refund |
| Left of a purchase | What was posted for it, less its refunds and its standing credit, never below 0: what the cardholder still bears of it. §3, choice G |
| Held | What the issuer has taken back from the merchant's side for a purchase and has not lost again to an answer |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Chargeback Guide (Mastercard) | **not opened, not public** | Nothing here. According to the overview it has the reason codes and the details of each step |
| Chargebacks Made Simple Guide (Mastercard), July 2025, 16 pages, *the overview* here | read as text, in full. It says that it does not replace the guide and that the rules hold where they differ | The steps of an exchange, who may take each, and which way the money moves. Below |
| Mastercard Rules, edition of 1 December 2026, *the network's Rules* here | searched in full for "chargeback"; every passage read as text | When an issuer must charge back a disputed purchase (6.2.3). The other passages concern wallets, installments, agents, regions and monitoring |
| Security Rules and Procedures (Mastercard), Merchant Edition, 4 August 2026 | searched for "chargeback"; the passages cited read as text | One time frame, for a kind that is not modelled (8.4.7) |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026, *the manual* here | searched in full for "chargeback"; the rules named below read in their own text | Below |
| 12 CFR 1026.13 with its interpretations | opened and read | What the cardholder is owed, and until when a credit may be reversed. Below |
| 12 CFR 1026.12(b), (c) with their interpretations | opened and read | Unauthorized use costs the cardholder at most $50. For goods not as agreed, claims against the merchant may be raised against the issuer, up to the credit still outstanding for the purchase, after an attempt to settle with the merchant and, with exceptions, above $50 and near home |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). **The word chargeback occurs in neither section nor in the interpretations of the whole regulation,** and what they say of disputes and claims does not speak of what passes between the issuer and the merchant's bank. The cardholder's rights bind the issuer whatever the merchant's side does. That is where they end and the network's rules begin: the regulation decides what the issuer owes the cardholder, the network's rules decide who bears it.

What the manual says, in substance:

- **The procedure is elsewhere.** The guide has it. A chargeback must be made in good faith and after careful review of the rules and the facts (2.18.2).
- **The messages.** An appendix on unattended terminals names four in passing: first presentment (1240), chargeback (1442), second presentment (1240) and arbitration chargeback (1442) (Appendix D). The manual does not say when each may be sent.
- **The protection period.** Reason code 4808 is the authorization-related chargeback. An approval protects the merchant from it for 30 calendar days "from the authorization approval date" when it was a preauthorization, and for 7 when it was final or of undefined kind. After that the approved amount "is deemed to be zero". Refunds have five days, and purchases on certain installment plans have no limit. Other chargeback rights are not affected (2.8). A further preauthorization renews the period (2.9).
- **Late claims.** The merchant's bank must present a purchase no later than 30 days after the *latest* approval of a preauthorization, or 7 days after any other, "in order to avoid an Expired Chargeback Protection Period chargeback" (3.15.1). For claims in parts the manual speaks of an authorization-related or a late presentment chargeback (2.10.1.1). The overview lists the expired protection period as a kind of its own among the authorization-related chargebacks, beside the required authorization that was not obtained, and has no kind called late presentment (4).
- **A part after the final part.** A part marked as final says that the approval is closed, and "no subsequent clearing messages may be submitted" (2.10.1.1).
- **A limit on the issuer.** It must accept a claim beyond the time frame "if the Cardholder's Account is in good standing or the Transaction can be otherwise honored and posted" (3.15.1). The manual does not define either condition.
- **Errors.** A bank that has been "unjustly enriched because of an error" must reimburse the bank that bore the loss (2.20).
- **Tips.** In the United States a tip may be added after the approval, up to 30% of the approved amount, for named kinds of purchase: card present with stripe, key entry or a chip with signature, and restaurants without the card. It may not when the approval was marked as final. A larger tip needs a further approval "for the amount in excess of the authorized amount", so for all of the tip and not only for what lies above 30% (3.3.1 with its United States text; the global text has 20%).
- **Stand-in.** The issuer is liable for every purchase that the network's stand-in service approved for it (2.2.2).
- **A spoken approval code** is no remedy against an authorization-related chargeback (3.3.1).

What the overview and the network's Rules say, in substance:

- **Only an issuer can start** a chargeback (overview, 3.1).
- **Money moves with each message.** With the chargeback the network credits the issuer and debits the acquirer, and with the second presentment it does the reverse (overview, 5.1).
- **The acquirer accepts and bears the loss, or sends the purchase back** with its reasons. The issuer then accepts that and bears the loss, or takes the case further (overview, 5.1): pre-arbitration where it is required, arbitration, a ruling by the network with fees, and an appeal within 45 days (5.2 to 5.6).
- **Silence** is described for pre-arbitration alone: when the acquirer does nothing for 30 calendar days, it bears the loss (overview, 5.2). What silence after a first chargeback means is not said.
- **Each kind of chargeback has its own conditions and its own time frame**, from a least to a greatest number of days (overview, 4.1). The numbers are not given. One published example, for a merchant that the network has declared questionable, is 120 days from the announcement and not from the purchase (Security Rules and Procedures, 8.4.7).
- **When an issuer must charge back.** Within 60 calendar days of the cardholder's notice, if it has not otherwise resolved the dispute and a right is available. It need not when it has reimbursed the cardholder by a statement credit (Mastercard Rules, 6.2.3).
- **A cardholder credited twice**, by the issuer through the chargeback and by the merchant's refund of the same purchase, is no ground for a compliance case, the network's other procedure (overview, 6.1). How it is put right is not said.

What the regulation says that bears on the exchange:

- The issuer decides a claim within two complete billing cycles and at most 90 days (1026.13(c)(2)).
- After that it may not reverse a credit for the claimed error, even if evidence shows that there was none (comment 13(c)(2)-2). There is one exception: when the merchant has credited the cardholder too, the issuer may take its own credit back, as long as what remains covers the error and the timing costs the cardholder nothing.
- Within the time limits a provisional correction is allowed (comment 13(c)-1).
- An issuer may also correct an error as the cardholder claims it, without any investigation, and that creates no presumption that there was one (comment 13(c)-2). So a credit need not be right to be allowed, and nothing obliges the issuer to take one back.
- If the issuer finds that the cardholder owes the amount after all, it has to explain why (1026.13(f)), say when payment is due, and give the usual time to pay without new charges (1026.13(g)(1), (2)). It may report the amount as late only after that time and not before 10 days ((g)(3)).

## 2. Criteria

In the project's order; the first two are gates.

- **Gate 1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **Gate 2, earlier rules versions keep every byte.** Chargebacks are one more rules version. Every byte, bit and record kind they claim is reserved, zero or rejected below it.
- **K1, no money disappears, and none is given twice.** For every contested cent it can be said who bears it: the cardholder, the merchant's side or the issuer. Exactly one of them does.
- **K2, an outcome can be checked from the table.**
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: chargeback, answer, silence, and what each does to the cardholder.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

The second column is what no record and no step writes on the tree, though most of it is held for a named area (`../rules/rules-design.md` §12). The third follows the plans and drafts of the areas before this one, which are not settled.

| | Unused at rules version 5 | Unused after the earlier areas, as far as their drafts say |
|---|---|---|
| Record kinds | 7 and up | 18 and 19, and from 23 up |
| Response codes | 6 to 14 | 14; none is needed here |
| APPROVAL bytes | `1`, `24..48`, `51` | `36..40`, `42..44`, `44..48` |
| APPROVAL `flags` | bits 3 to 7 | bits 4 to 7 |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32`, `60..64` |
| STATEMENT bytes | `56..64` | none |
| DISPUTE bytes | the slot does not exist | `32..40`, held for the network's side |
| REFUND bytes | the slot does not exist | `28..48`, when taking back a refund has what its draft asks for |
| Bank slots (PARTY) | the slot does not exist | a position for each bank, with a daily net |

## 3. The Choices

The choices have letters; K is left out, because it names the criteria. The numbered questions of §6 are for Julian and the specialist.

### Choice A. Who is the second party?

A chargeback moves money between the issuer of the account and the bank of the merchant.

**A1. Nobody in the table.** The merchant's side exists only as the sender of messages in the input. The table has the exchanges and no account for the other side.

**A2. One total for each issuer.** What this issuer owes the network for purchases, less what the network owes it for refunds and chargebacks.

**A3. A position for every bank, issuer and acquirer,** on the bank slots that the area on acquirers brings. A chargeback of 10,000 moves the issuer's position up by 10,000 and that of the acquirer of the purchase down by as much. An answer moves both back. The network books it in the same way (overview, 5.1).

| | A1 | A2 | A3 |
|---|---|---|---|
| Bytes | none | 8 for each issuer | none of its own; the bank slots are there |
| What it can show | what each exchange did | that all accounts of an issuer agree with one total | the same, and which bank bears what |
| Attack | an exchange lost or doubled | the same; a purchase added to the account and not to the total | the same; money moved to the wrong bank |
| Depends on | nothing | nothing | the area on acquirers landing first |
| Engine | as it is | as it is | as it is |

A position is not an independent witness. The same program writes it in the same step as the balances, and one commit saves both. It catches a money movement that is booked on one side only, which is what double entry is for. That all positions add up to zero is the weaker check; the stronger is that each equals the sum over its own purchases. The independent witness is the input file together with the oracle.

**Recommended: A3.** Acquirers are planned to land before this area. A2 is the fallback if they do not, and then it has to stand for each issuer apart: one total for the run would add up the debts of several banks.

### Choice B. Where does an exchange live?

**B1. In the dispute's slot,** in bytes `32..40` that are held for it.

**B2. On the approval.**

**B3. In a slot of its own.** Each account has a block of `K` CHARGEBACK slots, numbered as disputes and refunds are.

| | B1 | B2 | B3 |
|---|---|---|---|
| Room | 8 bytes; an amount, an answer, a deadline and a state need 11 or more | no room | a new slot kind |
| An authorization chargeback | has no dispute to stand in | possible | possible |
| Two exchanges for one purchase | no | no | yes: one for the cardholder's dispute and one for want of approval, or two parts |
| A repeated message | recognised by the slot | recognised only if the amounts are equal | recognised by the slot |
| Bytes outside | none | — | releases DISPUTE `32..40` |
| Table | as it is | as it is | grows by less than 2% in a year with 1,024 approvals per account and `K = 16` |
| Change in mid-year | possible in principle | possible in principle | not possible, `slot_count` changes |

**How many places.** `K` is a run parameter. The proposed default is `D + 8`, one for each dispute place and eight more, so 16 with the disputes area's default of 8. The generator refuses a `K` below what it draws. **Beyond the last place** a chargeback is a dead letter: nothing is taken back, and the issuer bears the loss. The cardholder is not harmed. A real issuer has no such ceiling. Neither can a single purchase of more than 16 × 999,999.99 dollars be recovered in full; no ordinary stream has one.

**Recommended: B3.**

### Choice C. Who raises a chargeback, and what does it name?

**C1. The settlement step does.** When it credits a dispute, or posts a purchase without a valid approval, it opens the exchange itself.

**C2. An instruction in the input.** The issuer's dispute desk sends it, as the verdict on a claim comes from that desk. The books check it, and the chargeback goes out when they apply it. One that is refused, or waits, has not gone out, so the merchant's side knows nothing of it.

**C3. The pipeline writes the message** when it credits, and the message leaves with the output.

| | C1 | C2 | C3 |
|---|---|---|---|
| Records | one kind, the answer | two kinds, chargeback and answer | one kind in, one kind out |
| Between credit and chargeback | nothing can happen | a gap, in which either can be lost, repeated, late or overtaken | the gap that every issuer has |
| A forgotten chargeback | impossible | visible: a credit that nobody recovers | visible |
| Attack | few: an answer to nothing | all of §5 | the strongest: a kill between the credit and the message must neither lose nor double it |
| Engine | as it is | as it is | **a change.** Only approved requests and dead letters leave the pipeline today; that an operator can write a new record is an open request to the engine (`../engine/engine-design.md` §8) |

C2 has one weakness that must be said, and is a simplification for its sake. The message is in the input file before the run starts, so a restart can lose it only by losing its place in the file, which the engine is already tested for. **C2 shows that the books agree with a chargeback that was sent. It does not show that the issuer sends one for every credit.** Only C3 would.

**What it names.** The account; the approval; a reason, dispute or authorization; the dispute's slot when that is the reason; and the amount. It does not name one part of a purchase that was cleared in parts. The table keeps the sum of the parts and not each one, so a part number could not be checked.

**Before or after the issuer has decided a dispute?** An issuer can contest first and use the merchant's answer as evidence for its own finding; 1026.13(f) asks for a reasonable investigation. A merchant that proves its case then leads to a denied claim, and not to a loss of the issuer as in choice E. Or the issuer decides first and recovers after. The first needs an answer within the time for the claim, and a second kind of ending for a dispute. In the second the two clocks run one after the other. *Recommended: after.* It is the smaller rule, and it keeps the cardholder's right independent of the merchant's side. It costs two things. No answer can ever help the issuer to a finding. And rule 6.2.3 of the network's Rules is broken when a claim is still undecided 60 days after the notice, since the regulation gives up to 90: the issuer should have charged back by then. Its cardholder loses nothing, being credited by day 90 at the latest. After the credit the chargeback is a right of the issuer and no longer a duty, so one that is never sent breaks no rule.

**Recommended: C2,** with C3 named as the better form once the engine can write records. C1 is the fallback if the text grows too large: what is new for the proof, a wait that moves money because nothing came, survives in it.

### Choice D. Which purchases may be contested for want of an approval?

There are four grounds: a purchase without an approval, an amount above it, a claim after its term, and a part after the final part.

**D1. None.** As today: posted in full, marked, and nothing more. Only disputes lead to chargebacks.

**D2. Every marked amount.** All that was posted without an approval, all above it, all after the hold ended.

**D3. The four grounds, with an exception to each** that the manual gives reason for.

**D4. Not posted in the first place.** The books send the claim back at the door, and the account never owes it.

| | D1 | D2 | D3 | D4 |
|---|---|---|---|---|
| Bytes | none | 4 on APPROVAL | 4 on APPROVAL and one bit of its `flags` | a state for purchases sent back, and an outgoing message |
| Follows 3.15.1, late claims | yes | no | as far as the house definition fits | no |
| Follows 2.8, the protected days | yes | no | yes | no |
| Follows 2.2.2, stand-in | yes | no | yes | no |
| Attack | — | wrong amount | the edges of each exception | a purchase neither posted nor sent back |
| Earlier rules | stay | stay | stay | the rule that every claim is posted falls, in every area |

**The grounds and their exceptions as rules**

- *No approval.* The purchase was declined, or no request for it is known. Exception: **the network approved it, or the approval came late.** What counts is what the table knows when the chargeback is applied: the report of a stand-in approval has arrived (bit 2 of `legs`), or the missing record of an ordinary approval. The answer code alone does not say it, because the code of a stand-in approval stands there before any report.
- *Above the approval.* More was posted than the approval still stands at after reversals. Exception: **it may be a tip.** The card year does not know which purchase had one. An excess of at most 30% of what the approval stands at is let pass, and of a larger one the whole excess is contestable. The jump is the manual's: a larger tip needs an approval for all of it. The test compares `excess × 100` with `approved × 30`, so nothing is rounded.
- *Late.* The term of the approval had run out when the part was posted, **not merely that its hold was gone.** A hold also ends when the final part is taken or when the parts have used it up, and rule 2.8 goes on protecting such an approval. Late is therefore: the approval has expired; or it has ended in another way, and a full term has passed since the last step that changed it. That step is never earlier than the approval, so no protected part is ever taken for late. A late one can escape when an earlier part was posted in between; the error is in the merchant's favour. Exception: **the account could honour it.** The step that posts the part looks at the account as the step found it. It can honour the part when it is in good standing **or** when the part fits into its open-to-buy. Only when both fail is the part contestable.
- *After the final part.* The merchant had closed the approval. That this is a ground is our reading of rule 2.10.1.1; the overview's list of kinds does not name it. Exception: **the final part may have overtaken this one** on the way. The parts of an approval are numbered in the order they are sent. When the step that posts the final part finds all numbers from 0 up to the highest without a gap, nothing was on its way, and it sets a bit on the approval. Any part that a later step posts was sent after the final one and is contestable in full, whatever the account looks like: 3.15.1 speaks of late claims only. Without the bit the part is let pass here, and can still be late or above the approval.

**Good standing has one reading.** The account did not miss the minimum of its last statement whose due day has passed. When the last statement cut has had its due test, the mark on the ledger says so. Before that, the mark of the test before stands on that statement (`PAST_DUE`). An account without a tested statement is in good standing. A payment that comes after the due day does not lift the mark, so an account that has paid everything a day late is still not in good standing until its next test. This is the card year's own reading; the manual has none.

**The contestable amount** is all that was posted when there is no approval. Otherwise it is the greater of two: the excess, when it is too large for a tip; and the late parts not honoured together with the parts after a complete final one. An amount that is late *and* too much is one amount and not two.

**Worked cases,** in cents. The last column is the contestable amount. "Past due" is short for not in good standing.

| Case | Approved | Posted | Account when posted | D1 | D2 | D3 |
|---|---|---|---|---|---|---|
| **N1** Declined, claimed all the same | 0 | 50,000 | any | 0 | 50,000 | 50,000 |
| **N2** Claimed 30% above | 10,000 | 13,000 | any | 0 | **3,000** | 0 |
| **N3** One cent more | 10,000 | 13,001 | any | 0 | 3,001 | 3,001 |
| **N4** Claimed after the term | 30,000 | 30,000 | not past due, 5,000 free | 0 | **30,000** | 0 |
| **N5** The same | 30,000 | 30,000 | past due, 30,000 free | 0 | **30,000** | 0 |
| **N6** The same | 30,000 | 30,000 | past due, 29,999 free | 0 | 30,000 | 30,000 |
| **N7** 12,000 in time, 18,000 after the term | 30,000 | 30,000 | past due, nothing free | 0 | 18,000 | 18,000 |
| **N8** Late and too much | 30,000 | 40,000 | not past due | 0 | **40,000** | 10,000 |
| **N9** Stand-in approval, reported when the chargeback is applied | 20,000 | 20,000 | any | 0 | **20,000** | 0 |
| **N10** The same, report lost | 20,000 | 20,000 | any | 0 | 20,000 | 20,000 |
| **N11** Final part 0 of 12,000 on day 2, part 1 of 10,000 on day 3 | 30,000 | 22,000 | any | 0 | 10,000 | 10,000 |
| **N12** Final part 1 of 12,000 on day 2, part 0 of 10,000 on day 3 | 30,000 | 22,000 | any | 0 | **10,000** | 0 |
| **N13** As N12, part 0 on day 12 | 30,000 | 22,000 | past due, nothing free | 0 | 10,000 | 10,000 |
| **N14** The minimum was missed, the next statement is cut and its due day has not come. 18,000 after the term | 30,000 | 30,000 | nothing free, the ledger's mark is clear again | 0 | 18,000 | 18,000 |

In N10 the issuer is wrong and cannot know it. The merchant's side answers, and that is the way the mistake is put right. N14 is the case that decides how good standing is read: the ledger alone would call the account clean. Two late parts in one step are both held against the account as the step found it, so two of 30,000 each pass with 30,000 free, although only one could be paid. That is lenient and stated.

**The term** is that of the approval's kind, 30 days for an estimate and 7 for a final amount, as the area on kinds of authorization brings it, renewed by every extension. It runs from the step that confirmed the approval, at most an hour after it, and a hold ends only with a whole day, so no protected day is cut short.

**What it has to know.** The excess can be computed when the chargeback is applied. How much came late and could not be honoured, and how much came after a complete final part, cannot: `posted` is a sum, and the state of the account at that moment is gone. Four bytes on APPROVAL keep it, `not_covered`, and one bit of `flags` keeps that the final part was complete. A form without these bytes, which judges the account when the chargeback arrives, is no option: N4 would become contestable when the account misses a minimum later, and rule 3.15.1 obliged the issuer to accept that claim. If the bytes are not to be had, late claims and parts after the final one have to be left out instead.

**Recommended: D3.**

### Choice E. The issuer has credited the cardholder, and the merchant's side answers. Who pays?

**E1. The credit stays.** The issuer bears what the merchant's side took again.

**E2. The credit is taken back when the law still allows it,** that is when the answer comes by the last day for deciding the claim (`resolve_by`).

**E3. The credit is always taken back.**

**Worked cases.** A purchase of 60,000, credited in full. In the last three columns: what the cardholder owes for it / what the issuer has lost / what the merchant's side keeps.

| Case | E1 | E2 | E3 |
|---|---|---|---|
| **M1** No answer | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| **M2** Answered in full on the last day for the claim | 0 / 60,000 / 60,000 | **60,000 / 0 / 60,000** | 60,000 / 0 / 60,000 |
| **M3** Answered in full one day later | 0 / 60,000 / 60,000 | 0 / 60,000 / 60,000 | **60,000 / 0 / 60,000, forbidden** |
| **M4** Answered for 25,000, in time | 0 / 25,000 / 25,000 | 25,000 / 0 / 25,000 | 25,000 / 0 / 25,000 |
| **M5** The issuer missed its time and had to credit; the answer comes later | 0 / 60,000 / 60,000 | 0 / 60,000 / 60,000 | **60,000 / 0 / 60,000, forbidden** |
| **M6** A late fee of 2,500 was credited with the purchase; no answer | 0 / 2,500 / 0 | 0 / 2,500 / 0 | 0 / 2,500 / 0 |

E3 is out: comment 13(c)(2)-2 forbids it in M3 and M5. M6 holds under every option: the fee was the issuer's own charge, and the merchant's side never had it. The chargeback covers the purchase alone.

E1 needs no finding that the cardholder was right. Comment 13(c)-2 lets an issuer correct an error as claimed without investigating it, and no clause obliges it to take a credit back.

E2 is lawful as far as the text read here goes, if the credit was announced as provisional (comment 13(c)-1). We believe that issuers commonly do this; no source for that was read. The issuer then has to explain why there was no error (1026.13(f)) and to give the usual time to pay before any charge ((g)(2)). So the amount has to come back as a new charge. Put back on the old statement on day 50, with a due day of 54, it would cost a late fee after four days, which (g)(2) does not allow. E2 costs a second debit, a letter, and a dispute that ends twice. Once credit balances are paid out, the money may already have left the account.

*What E2 would bring the proof:* an edge of one day worth the whole purchase (M2 against M3), and a debit that follows a credit across a cut and a restart. Under E1 a balance moves at most once in an exchange, and only down. Movements in the other direction come with other areas: a refund taken back, a payment returned, and the debit of choice G.

**The past-due mark** differs in M2 and M4 only. Under E1 nothing can be missed. Under E2 the 60,000 come back as a new charge, the next statement asks for 2,500, and if that is not paid there is a mark and a late fee of 2,500.

**Recommended: E1.** It is the smaller rule, it cannot break the regulation, and every loss of the issuer can be read from the table.

### Choice F. The issuer contests a purchase of which the cardholder has not complained. What does the cardholder owe?

In a dispute the cardholder is credited first and the money recovered after. Here the recovery comes first. The purchase stands on the account.

**F1. Nothing changes.** The cardholder goes on owing the purchase.

**F2. Credited at once,** when the chargeback is applied, and charged again if the merchant's side answers.

**F3. Credited at the end,** with what the merchant's side has finally given up, less what the cardholder has been credited already. Until then the purchase is owed like any other.

**F4. As F3, and nothing is asked for it meanwhile.** The due test and the test for grace leave out an amount whose exchange is open when the test is made, and no other.

**Worked cases,** in cents. The statement is cut on day 30 and due on day 54. The minimum is the greater of 2,500 and 1%, never more than the balance; the first late fee is 3,000 and at most the required minimum. The contested purchase is 60,000 and stands on the statement. An exchange has 30 days for an answer, a house number (choice H). "Fee" is the late fee of day 54, "grace" whether purchases stay free of interest, "owes" what is owed at the end before any interest.

| Case | Paid by day 54 | F1: fee, grace, owes | F2 | F3 | F4 |
|---|---|---|---|---|---|
| **T1** Statement 60,000. Contested on day 12, no answer by day 42 | 0 | **2,500**, lost, **62,500** | 0, kept, 0 | 0, kept, 0 | 0, kept, 0 |
| **T2** Statement 60,000. Contested on day 28, no answer by day 58 | 0 | **2,500**, lost, **62,500** | 0, kept, 0 | **2,500, lost, 2,500** | 0, kept, 0 |
| **T3** As T2, but answered in full on day 40 | 0 | 2,500, lost, 62,500 | **0, kept, 60,000** | 2,500, lost, 62,500 | 2,500, lost, 62,500 |
| **T4** Statement 100,000. Contested on day 28, no answer by day 58 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, **lost**, 0 | 0, kept, 0 |
| **T5** As T4, contested on day 24, no answer by day 54 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, kept, 0 | 0, kept, 0 |
| **T6** As T4, contested on day 25, no answer by day 55 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, **lost**, 0 | 0, kept, 0 |
| **T7** Statement 61,000. Contested on day 28, no answer by day 58 | 0 | 2,500, lost, 63,500 | 1,000, lost, 2,000 | 2,500, lost, 3,500 | 1,000, lost, 2,000 |
| **T8** Statement 60,000. Contested only on day 56, no answer by day 86 | 0 | 2,500, lost, **62,500** | 2,500, lost, 2,500 | 2,500, lost, 2,500 | 2,500, lost, 2,500 |

Under F2 the statement itself is smaller by 60,000 in every row but T8, because the credit comes before the cut. Under the others it shows the purchase.

**What the cases show**

- F1 has the issuer paid twice, by the merchant's side and by the cardholder. It is out.
- F3 lets the merchant's silence decide about a fee. T5 and T6 differ by one day on which nobody did anything, and in one of them the cardholder loses the grace period.
- F2 and F4 leave the cardholder in the same place in every row but T3. There F2 has moved money twice, and has shown credit in between that is not there and that the cardholder can spend. Under F4 the purchase was rightly owed on the due day, and the fee is that of any missed minimum.
- An amount whose exchange has ended with an answer before the due day counts again at once. A disputed amount does not, under the rules for disputes: that cardholder was told that payment may be withheld. This one is told nothing (choice J) and holds a statement that asks for the minimum.

**Recommended: F4.** The credit is no payment. Its old and new parts are worked out in the step that credits, by the rule for merchant refunds. How much it is, and what comes off a statement when a purchase is contested, disputed and refunded at once, is choice G.

**A late fee that this purchase alone has caused.** In T8 nobody can be blamed by the rules: nothing was open on the due day. The merchant's side has given the purchase up, and the cardholder still owes 2,500, has the mark, and has lost grace. It can also happen while an exchange is open, when the account pays interest. A purchase of 60,000 is posted on day 31, and nothing else is owed. The statement of day 60 shows it with 1,232 of interest (30 days at 24.99%). On day 84 the test leaves out the purchase and not its interest, so 1,232 are required and, if they are not paid, 1,232 are charged as a fee. After the credit on day 86 the cardholder still owes 2,464.

The regulation does not ask for these charges back. 1026.13(e)(1) returns "related finance or other charges" when a billing error is corrected, and comment 13(c)(2)-2 when the issuer misses its duties after a notice; here no notice was given. So this cardholder is worse off than one who complains, and once the purchase is credited nothing is left of it to complain about.

Three ways: the charges stay for good; the step that credits works out what they would have been without the purchase, as the disputes area does for a disputed one; or the issuer's desk gives them back with a message of its own. *Recommended: the third.* The area on complete statements has a record with which the issuer returns a missed statement's fee together with an amount of interest that it has worked out. It needs one more reason, *contested purchase credited*, with wider bounds (§4, what the neighbours need). The rules of this area move no fee and no interest by themselves, and what the desk does not return stays. A recount in the crediting step would repeat the hardest rule of disputes for a case in which the law asks for nothing.

### Choice G. One purchase, several ways back: how is nothing given twice?

One purchase can be refunded by the merchant, disputed by the cardholder, and contested by the issuer, in any order and overlapping.

**G1. Each area limits itself.** A refund is credited in full. A dispute credits what it finds. This area credits what is left when its exchange ends.

**G2. One figure that all of them read.** What is *left* of the purchase: posted, less refunded, less the standing credit.

**G3. One at a time.** While one of the three runs, the others are refused. A cardholder's claim cannot be refused because the issuer is contesting the purchase (1026.13(c)), nor a refund because of a dispute (1026.12(e)(2)). G3 is out.

What G1 does with a purchase of 60,000:

| Case | Under G1 | Right |
|---|---|---|
| Contested; disputed for 60,000; no answer; then the dispute is decided for the cardholder | 60,000 + 60,000 credited | 60,000 |
| Contested and disputed on one due day, on a statement of 100,000 | 0 is asked for | 40,000 |
| Dispute credit of 60,000, then a refund of 60,000 | the cardholder is ahead by 60,000, and the issuer has lost it | nobody is ahead, nobody has lost |
| Dispute credit of 30,000; all 60,000 contested; answered for 30,000 | 60,000 credited, the issuer has lost 30,000 | 30,000, and no loss |

**G2 in six rules**

1. **A refund is credited in full, always.** If refunds and standing credit together are then more than was posted, the same step takes the surplus off the standing credit, as a debit that belongs to this refund. The refund lowers the balance, and the debit raises it again. For a dispute credit that is what comment 13(c)(2)-2 allows once the merchant's credit has posted. What remains still covers the purchase, and since both move in one step the timing costs the cardholder nothing. The due test and the test for grace count the refund less its debit, so the same money does not come off a statement twice either.
2. **A dispute ends with at most what is left** at the moment it ends, whether by a verdict or by lapse.
3. **An authorization chargeback** is at most the contestable amount less what was contested on that ground before. **A dispute chargeback** is at most what its dispute credited for the purchase less what was charged back for it before, and at most what the issuer is out of pocket: the standing credit less what it holds. **All chargebacks of a purchase together** are at most what was posted less its refunds. Money that the merchant's side has taken again counts in all of these, except in what the issuer holds.
4. **When an exchange ends, the cardholder is credited** what the merchant's side has finally given up for the purchase, in all its ended exchanges, less the standing credit, never below 0 and at most what is left. After a dispute credit this is normally 0.
5. **When an exchange ends, the issuer keeps from the merchant's side no more than the standing credit.** Anything above is owed back to the acquirer, and the positions move back by as much in that step. A refund that comes after the end does the same. Rule 2.20 is the reason: the bank that is "unjustly enriched because of an error" reimburses the other. That a merchant who both refunds and loses a chargeback has paid by error is our reading. The overview names this very case and says only which procedure is not open for it (6.1). The books do what the rule demands without waiting for anybody to ask. While the exchange is open nothing goes back, because an answer may still take the money.
6. **At a due test there comes off a statement,** for each purchase, first the old part of its refunds less their debits and of its credits, and then the old part of the *greater* of the open disputed and the open contested amount, at most what is left of the purchase. The old part counts whichever statement the purchase stood on, also one long paid, as for a refund.

It follows that at the end the cardholder, the issuer and the merchant's side together have borne exactly what was posted less the refunds, and that **the issuer never bears more than the merchant's side has won by its answers, plus credits that nobody tried to recover.**

**Orderings worked by hand.** The statement is 100,000: the purchase of 60,000, and 40,000 that nobody questions. Nothing is paid, and everything happens after the cut and before the next. "Balance" is what the account owes. "Asked" is what is left of the statement, as if the due test came next; the minimum is 2,500 wherever it is not smaller. "Network" is what the issuer owes the other banks for this purchase, negative when they owe it. "Issuer" is what the issuer has lost on it so far, negative while it holds more than it has given.

| Ordering | Step | Balance | Asked | Network | Issuer |
|---|---|---|---|---|---|
| all | before | 100,000 | 100,000 | 60,000 | 0 |
| **O1** dispute, chargeback, silence | claim of 60,000 | 100,000 | 40,000 | 60,000 | 0 |
| | credit 60,000 | 40,000 | 40,000 | 60,000 | 60,000 |
| | chargeback 60,000 | 40,000 | 40,000 | 0 | 0 |
| | silence | 40,000 | 40,000 | 0 | 0 |
| **O2** as O1, answered in full | answer 60,000 | 40,000 | 40,000 | 60,000 | **60,000** |
| **O3** as O1 up to the chargeback, then a refund, then the answer | refund 60,000, debit 60,000 | 40,000 | 40,000 | −60,000 | −60,000 |
| | answer 60,000 | 40,000 | 40,000 | 0 | 0 |
| **O4** as O3, no answer | silence, 60,000 given back | 40,000 | 40,000 | 0 | 0 |
| **O5** as O1 up to the credit, then a refund, then the chargeback | refund 60,000, debit 60,000 | 40,000 | 40,000 | 0 | 0 |
| | chargeback refused | 40,000 | 40,000 | 0 | 0 |
| **O6** contested, disputed, silence, dispute ends | authorization chargeback 60,000 | 100,000 | 40,000 | 0 | −60,000 |
| | claim of 60,000 | 100,000 | 40,000 | 0 | −60,000 |
| | silence, credit 60,000 | 40,000 | 40,000 | 0 | 0 |
| | dispute ends, credit 0 | 40,000 | 40,000 | 0 | 0 |
| **O7** as O6, but the dispute ends first | dispute credit 60,000 | 40,000 | 40,000 | 0 | 0 |
| | silence, credit 0 | 40,000 | 40,000 | 0 | 0 |
| **O8** as O7, answered in full | answer 60,000 | 40,000 | 40,000 | 60,000 | **60,000** |
| **O9** contested in full, dispute credit 30,000, answer 30,000 | dispute credit 30,000 | 70,000 | 40,000 | 0 | −30,000 |
| | answer 30,000, credit 0 | 70,000 | 70,000 | 30,000 | 0 |
| **O10** contested in full, dispute credit 40,000, answer 25,000 | dispute credit 40,000 | 60,000 | 40,000 | 0 | −20,000 |
| | answer 25,000, credit 0 | 60,000 | 60,000 | 25,000 | **5,000** |
| **O11** contested, refund 20,000, silence | refund 20,000 | 80,000 | 40,000 | −20,000 | −60,000 |
| | silence: credit 40,000, 20,000 given back | 40,000 | 40,000 | 0 | 0 |
| **O12** contested, silence, then a refund | silence, credit 60,000 | 40,000 | 40,000 | 0 | 0 |
| | refund 60,000, debit 60,000, 60,000 given back | 40,000 | 40,000 | 0 | 0 |
| **O13** refund 20,000, dispute, chargeback, silence | refund 20,000 | 80,000 | 80,000 | 40,000 | 0 |
| | claim of 60,000 | 80,000 | 40,000 | 40,000 | 0 |
| | dispute ends, credit 40,000 | 40,000 | 40,000 | 40,000 | 40,000 |
| | chargeback of 60,000 refused, one of 40,000 applied | 40,000 | 40,000 | 0 | 0 |
| | silence | 40,000 | 40,000 | 0 | 0 |
| **O14** disputed, refunded, dispute ends | claim of 60,000 | 100,000 | 40,000 | 60,000 | 0 |
| | refund 60,000 | 40,000 | 40,000 | 0 | 0 |
| | dispute ends, credit 0 | 40,000 | 40,000 | 0 | 0 |
| **O15** all three open at once | authorization chargeback, claim, refund 20,000 | 80,000 | 40,000 | −20,000 | −60,000 |
| | dispute ends, credit 40,000 | 40,000 | 40,000 | −20,000 | −20,000 |
| | silence: credit 0, 20,000 given back | 40,000 | 40,000 | 0 | 0 |

The 40,000 that nobody questions are asked for in every row. In O10 the merchant's side has won 25,000; the cardholder still bears 20,000 of the purchase, and the issuer the other 5,000. In O2 and O8 the loss is choice E.

**What it costs.** No byte here. The debit of rule 1 needs four bytes on the slot of the refund that causes it. There it has the refund's day and cycle, and a statement can show the two lines together.

**What it cannot see.** A refund that names no purchase matches nothing: the cardholder keeps it and the credit, as the refunds area accepts. And a refund is taken to give back the same money that was credited. If a dispute credit was for 30,000 of the 60,000 and the merchant refunds 30,000, nothing is debited, because the two may be for different faults.

**Recommended: G2.** Without it this version should not be built.

### Choice H. How long does each side have?

Nothing published gives a time frame for the two kinds of chargeback modelled here, or for an answer. Two are needed.

| | Counted from | Proposed | Beyond it |
|---|---|---|---|
| `SEND_DAYS`, to send a chargeback | the day of the issuer's credit; for want of approval, the day of the last posting to the approval | **60 days, the card year's own number** | the chargeback is refused and the issuer bears the loss |
| `ANSWER_DAYS`, to answer it | the day the chargeback is applied | **30 days, the card year's own number** | the exchange has ended; the answer has no effect |

**These are not the network's time frames,** and the agreement with two published numbers is no source for them. The 60 days of rule 6.2.3 run from the cardholder's notice and are a duty, not a limit on the right. The 30 days of the overview are the silence in pre-arbitration, a later step. Ours are chosen so that a run of a year holds many cases on each side of both limits, and so that an answer can come on the other side of a statement and of a due day. Both are run parameters. Two things that the overview says of real time frames are missing here: they differ by kind of chargeback, and they have a least number of days, while here a chargeback can go out on the day of its cause.

**H1. Counted in days, last day included.** The last day is stored in the exchange as a day.

**H2. Counted in seconds from the message.** No timestamp of a leg decides anything in the card year, and this would be the first.

**The day of a message is stated once, for both messages and with or without missing TICKs:**

- *In time:* a chargeback or an answer is in time for a last day when it is taken by the step that closes that day, or by an earlier step. That is the rule for payments (`../rules/rules-design.md` §6.5).
- *The start of a clock:* what a step does happens on the last day that this step closes, or on the running day when it closes none. The 30 days for an answer count from that day of the step that applies the chargeback, and the 60 days from that day of the step that credited or posted. A dispute that lapses credits on its own last day.

| Case | Under H1 |
|---|---|
| Credited on day 100, chargeback in the last window of day 160 | in time. Day 160 is its day, and the last day for an answer is day 190 |
| The same, in the first window of day 161 | refused; the issuer bears the loss |
| Applied on day 160, answer in the last window of day 190 | counts |
| The same, in the first window of day 191 | no effect. The step at the end of day 190 had closed the exchange |
| TICKs are missing, and one step closes days 189 to 192 with the answer in its window | counts. The step that closes day 190 has taken it |
| TICKs are missing, and one step closes days 159 to 162 with the chargeback in its window | in time for day 160. Its day is 162, and the last day for an answer is 192 |

A late step thus favours whoever sent the message, on both sides.

**Order within a closed day.** The exchanges whose last day it is end first; then the day's interest, the due tests with their fees, the disputes that lapse, and the cycle closes. A credit on the due day is therefore in time for that day's test, as a payment is. When an exchange and a dispute of one purchase end on one day, the exchange credits and the dispute finds nothing left.

**Ranges.** `SEND_DAYS` and `ANSWER_DAYS` are 1 to 366, `TIP_PERCENT` 0 to 100, `K` 0 to 65,535. A day fits into two bytes then, also at the end of the latest run that the rules allow.

The last posting is not always the right start. A part that is posted later moves the clock of an earlier one, in the issuer's favour. The approval has no room for a day of its own for each part. A reversal that creates an excess afterwards starts no new clock.

**What happens in silence.** If no answer comes, the merchant's side has accepted. It is the card year's own rule. The overview says the same of silence in pre-arbitration and leaves it open here.

**Recommended: H1,** with 60 and 30 as house numbers.

### Choice I. What if the messages do not fit?

| Case | Options | Recommended |
|---|---|---|
| The same chargeback again | no effect; add | **no effect**, whatever its amount. The slot is taken |
| The same answer again | no effect; add | **no effect** |
| An answer before its chargeback | keep; drop | **keep.** The exchange ends in the step that applies the chargeback. The result is the same as in the right order |
| An answer to a chargeback that never comes, or that was refused | keep without effect; dead letter | **keep without effect.** Intake cannot tell a late chargeback from a lost one |
| An answer that names another purchase than the chargeback in its place | count; no effect | **no effect**, marked. The answer names the approval so that a misdirected one cannot end somebody else's exchange. The place holds one answer, so a right one that follows is lost, and the exchange ends in silence |
| An answer above the chargeback | refuse; count as the whole; pay in full | **count as the whole**, marked. The merchant's side cannot take again more than was taken from it |
| A partial answer | count for its amount; count as the whole; refuse | **count for its amount.** The rest is accepted, and the exchange ends |
| A dispute chargeback while the dispute is still open | wait; refuse | **wait** until the dispute ends, then apply or refuse. Every dispute ends within 90 days, so nothing waits for ever |
| It names a dispute that was denied or refused, or that does not exist, or that concerns another purchase | refuse | **refuse**, no right |
| An authorization chargeback for a purchase that has nothing contestable | refuse; wait | **refuse**, no right |
| One that comes a window before its purchase is posted | wait; refuse | **refuse**, no right. The issuer cannot contest what it has not been charged. Unlike a dispute, which always ends, the claim may never come, and the instruction would wait for ever. The refusal uses up a place |
| The amount is larger than what may be taken back | refuse in whole; lower it and mark | **refuse in whole.** The books send out what the desk ordered or nothing. Another amount would leave the desk with a file that disagrees with the books. A corrected instruction can follow in another place |
| Two chargebacks for one purchase | add up to the limits; one only | **up to the limits** of choice G, rule 3 |
| Money that the merchant's side has taken again | may be contested again; may not | **may not.** It still counts toward the limits |
| A refund of the same purchase came before the chargeback | lower the limit; ignore | **lower the limit.** The debit of choice G has already taken the issuer's credit back, so there is nothing to recover |
| A refund comes after the chargeback | credit; hold | **credit**, with its debit. If the exchange is open the merchant's side can still answer; if it is over the issuer owes back what it now holds too much |
| It names another account's slots | dead letter | **dead letter**, as for every leg whose slots disagree |
| Its number is beyond the last place | dead letter | **dead letter**; nothing is taken back |
| The run ends with the exchange open | leave open; close | **leave it open** |

A refused chargeback moves no money and counts toward no limit.

**A hostile sender.** Sixteen worthless instructions use up an account's places, and a real one is then a dead letter at the issuer's cost. Full answers to everything take every recovery from the issuer, because one answer ends an exchange. Both follow from the rules and cannot be told from honest messages.

### Choice J. What does a statement show?

**J1. Nothing of the exchange.** Chargeback and answer pass between issuer and merchant's side. The statement shows only the credit of choice F, listed from the slot with its amount and day, as refunds are, and a debit of choice G beside the refund that caused it.

**J2. A mark on the statement** that a part of the balance is being contested.

J2 would tell the cardholder that less is required than the printed minimum. It needs a bit of STATEMENT `flags`. The mark of the disputes area does not fit, because it says that the *cardholder* has claimed an error.

**Recommended: J1.** The gap is stated: under F4 the cardholder is not told that nothing is asked for the contested amount, and may pay it. Nothing is lost by that; a credit that then exceeds what is owed leaves the account in credit.

### Choice L. One version or two?

**L1. One version** with both kinds of chargeback.

**L2. Two versions:** dispute chargebacks first, authorization chargebacks after them.

The two share the slot, both records, both clocks and every rule for misfits. They differ in what limits the amount and in what the cardholder gets. The first kind changes nothing for the cardholder (choice E). The second has the harder half of the rules: choices D and F, the four bytes and the bit on APPROVAL, and a change to the due test. Choice G is needed by both.

**Recommended: L1.** If the text grows too large, or the four bytes are not to be had, the line for a cut is here.

**No change into it during a run.** New slots change `slot_count`, so a run follows this version from its first record or not at all. The change in mid-year that `mid-year-rule.md` allows does not exist for it.

## 4. Recommended First Slice

One rules version, made of A3, B3, C2, D3, E1, F4, G2, H1, the recommended outcomes of choice I, J1 and L1. It stands on disputes, merchant refunds, clearing in parts, stand-in, interest, kinds of authorization, acquirers, and the fee credit of complete statements.

**What it needs, and what was found free for it.** Nothing here is taken; numbers and places are for the design text.

| Need | Found free |
|---|---|
| A rules version | the next one |
| Two record kinds, `CHARGEBACK` and `SECOND_PRESENTMENT` | 18 and 19 |
| A slot kind, CHARGEBACK, and `K` places per account | — |
| Run parameters `K`, `SEND_DAYS`, `ANSWER_DAYS`, `TIP_PERCENT` (30) | — |
| 4 bytes on APPROVAL, `not_covered`, written at settlement | `36..40` |
| 1 bit of APPROVAL `flags`, set when the final part was complete | bits 4 to 7 |
| 4 bytes on REFUND, the debit that came with it, written at settlement | `28..32` |
| The day on which a dispute was credited, on DISPUTE | bytes `50..52` there, that area's own field |
| One more reason for the fee credit | that area's record |
| Response codes, `legs` bits; bytes of WORLD, AUTH, LEDGER and STATEMENT; an operator | none needed |

It gives back DISPUTE `32..40`. It asks for **no change to the engine**. Settlement finds its work by the slots that legs have addressed (`../engine/engine-design.md` §4.1), and here that is not enough. A chargeback that waits becomes due through a verdict on *another* slot, or through a lapse with no message at all; an open one ends on a day on which nothing came. So a step has to look at all chargebacks of an account whose dispute has ended, and at all open ones on each day that closes, as it does for holds that expire. A run that is restarted scans the whole table and would find them; one that is never stopped would not, and the two would differ.

**Records.** Both are addressed to a CHARGEBACK slot and have an amount of `1 ..= MAX_AMOUNT`. `CHARGEBACK` carries `account_slot`, `approval_slot`, `reason` (1 dispute, 2 authorization) and `dispute_slot`, which is 0 for reason 2. `SECOND_PRESENTMENT` carries `account_slot`, `approval_slot` and the amount taken again. As card messages they would be a 1442 with its reason code and a second 1240.

**Slot.** The offsets are a proposal.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0 chargeback, bit 1 answer | at intake |
| 1 | `reason` | at intake |
| 4, 8, 12 | `approval_slot`, `dispute_slot`, `amount` | at intake |
| 16 | `answer_amount` | at intake |
| 20 | `answer_approval_slot`: the purchase that the answer names | at intake |
| 24, 28 | `sent_s`, `answer_s`: for the reader; they decide nothing | at intake |
| 48 | `state` | at settlement |
| 49 | `marks`: the answer came too late; it was above the chargeback; it named another purchase | at settlement |
| 50 | `ended_cycle`: the statement on which its credit stands | at settlement |
| 52 | `answer_by`, the last day for an answer, in two bytes (days since 1970, which fit until 2149) | at settlement |
| 54 | `ended_day`, in two bytes | at settlement |
| 56 | `credited`: what the cardholder was given when the exchange ended | at settlement, once |
| 60 | `new_part` of that credit | at settlement, once |

Bytes `2..4`, `32..48` and `51` stay free, and an arbitration step could stand there later. The new part of an amount that is still open is not stored, because a cut in between makes a new purchase old. The due test works it out from `last_cycle` and `last_cycle_posted` of the approval.

| `state` | Meaning | Who has the contested money at the end |
|---|---|---|
| 0 | nothing applied yet; bit 0 of `legs` says whether a chargeback waits for its dispute | — |
| 1 | open | — |
| 2 | ended without an answer | the cardholder, as a credit; what no credit stands against goes back to the merchant's side |
| 3 | answered in whole | the merchant's side |
| 4 | answered in part | divided as the answer says |
| 5 | refused: no right | as if it had not been sent |
| 6 | refused: too late | the same |
| 7 | refused: too much | the same |

**Settlement.** For each account: window close, approvals, payments, refunds each with its debit, claims and verdicts, then chargebacks in ascending number, each with its answer if one is there. A posting also adds to `not_covered`, and sets the bit for a complete final part, when choice D says so. Then the closed days in the order of choice H, and open-to-buy last.

**Positions.** For one purchase, the issuer owes the other banks what was posted, less its refunds, less what it holds in open exchanges, less the lesser of what it holds from ended ones and the standing credit. Whatever a step changes in that figure goes to the issuer's position and, reversed, to that of the purchase's acquirer. Exchanges end while a day is being closed, so the daily net of a bank has to be taken after them.

**Generator.** Draws under concern numbers of their own. All rates are the card year's own; none has a source.

- Of 1,000 purchases, 4 have a ground for an authorization chargeback: one is claimed after a decline, one 31% to 60% above its approval, one after its term, one in a part that follows a complete final part. For the late one the generator takes, while there is any, an account that has missed its minimum and has no room; otherwise the exception for good standing would hide nearly all of them.
- One purchase in 1,000 is claimed 1% to 30% above its approval, and must be let pass.
- Of the issuer's credits and of the contestable purchases, eight in ten are charged back. The rest are left, which the network's Rules allow once the cardholder has been reimbursed (6.2.3).
- A chargeback comes 0 to 70 days after its cause, so some are too late.
- Four in ten are answered, one in four of these in part, 0 to 35 days after the chargeback.
- One in ten contested purchases is also refunded, and one in ten also disputed, before or after the exchange ends.
- When a purchase is credited that had caused a late fee alone, the desk returns the fee and the interest with a fee credit in eight cases of ten.

The generator runs the reference model beside its draws, so it knows what was credited and posted. Misfits come from edited streams.

**Invariants that are added or change**

- *Who bears it.* For each purchase, what is left of it, what the issuer has lost and what the merchant's side gave up add up to what was posted less its refunds. When none of its exchanges is open, the issuer's part is not negative, and it is at most what answers took again plus the credits that no chargeback was sent for. While one is open the issuer's part can be negative, by at most the open amount. What refunds give beyond the purchase stays with the cardholder and is in none of the three.
- *Credited once.* Refunds, less their debits, and credits of both kinds together exceed what was posted for a purchase only by what its refunds alone exceed it.
- *The positions.* Each bank's position equals the sum over its purchases of the figure above, at every clean barrier. All of them add up to 0.
- *Limits.* All chargebacks applied for one purchase are at most what was posted, and those of one dispute at most what it credited. That an authorization chargeback was within the contestable amount holds in the step that applied it and cannot be read from a later table: a report of a stand-in approval may have come since. The oracle judges it.
- *Clocks.* No exchange is open at a barrier behind the step that closed its `answer_by`. None that ended without an answer ended before that day. An ended or refused one never changes again, but for the mark of a late answer.
- *Balance and statement.* The credits of this area and the debits of refunds join the refunds and the issuer's credits in the sums of an account, a cycle and a statement.
- *Due test and grace.* What a statement still requires follows rule 6 of choice G. Only an exchange that was open when the test was made counts.
- *With the input.* Each accepted chargeback and each answer is in the table once, with the amount of its first record.

**What is given up**

- **What follows an answer.** Pre-arbitration, arbitration, the network's ruling with its fees, and the appeal do not exist. The network lets an issuer accept the answer and bear the loss, and here it always does, so any answer in time wins, good or bad. Pre-arbitration could be added with a published time frame, 30 days of silence: the slot has room, and a few states and two more record kinds would carry the case and its response. A ruling would need an outcome that nobody in this world decides.
- Compliance cases, and reports of fraud to the network. Neither moves money here.
- The evidence that both sides attach.
- **All reason codes but the two kinds.** Among those not modelled are the network's own for fraud, for goods, for refunds that never came, for installments and for small online purchases. They could be added as values of `reason`, each with its limit.
- The programmes that count a merchant's chargebacks and charge its bank for too many.
- Fees and interchange on the exchange. The card year has no fees beyond the late fee.
- Claims under 1026.12(c), as in the disputes area.
- Different time frames for different kinds of chargeback, and a least number of days.
- The duty to charge back an undecided claim within 60 days (choice C).
- A late fee and interest that a contested purchase has caused, when the issuer's desk does not return them.
- An answer that helps the issuer to a finding in a dispute (choice C).
- A warning when the issuer forgets a chargeback. It can be read from the table and is not marked.

### What the neighbours need

- **From disputes.** Choice G holds only if that area does the following, and its cases have to be worked again when its text is written.
  - A dispute credits at most what is left of the purchase *at the moment it ends*, after refunds and after the credits of this area, by a verdict and by lapse alike.
  - A claim is taken whether or not the purchase is being contested. With nothing left it may be refused or end with 0; the money is the same.
  - The credit for the purchase stands apart from related fees and interest, and only the first counts in choice G. The day of the credit is stored.
  - Nothing but the debit of choice G ever lowers a dispute credit, and that debit stands with the refund, not with the dispute. The credit of related charges stays when the debit comes.
  - The amount that an open dispute takes off a due test can be read for each purchase, so that the greater of two amounts can be taken. How the minimum is computed from the reduced balance is that area's rule and is used here unchanged.
- **From merchant refunds.** The refunds of an approval can be summed. The debit of choice G is a condition of this version, not a wish: a refund needs four bytes for it, and its old and new parts are those of the refund less the debit. `last_cycle` and `last_cycle_posted`, for the new part.
- **From credit balances.** A refund and its debit are booked before any payout is worked out, or the 60,000 of O5 leave as cash. The issuer does not agree to take back a refund that carries a debit, or one of a purchase whose exchange has ended since: the cardholder's credit has been adjusted to it.
- **From complete statements.** The record that returns a late fee gets a reason for a contested purchase that was credited. It names the purchase's chargeback, carries the interest that the desk has worked out, and the fee it returns does not make the next one a repeat. Two things differ from a correction. Its interest may reach back to the first statement that shows the purchase, because that is where the interest on it begins; a correction is bounded by the statements after the missed one. And it may come without any missed statement, for an account that paid its minimum and only bore the interest.
- **From clearing in parts.** Part numbers that rise in the order of sending. The step that posts a final part can see from `parts` whether a lower number is missing. An excess that arises because a reversal crossed a part is contestable like any other, and the merchant answers.
- **From stand-in.** That a reported approval can be recognised after the purchase was posted. Today the mark `NO_APPROVAL` stays when the report comes later, so the mark alone must not be read as a right. Bit 2 of `legs` says that the report has come.
- **From kinds of authorization.** The term of each kind, readable from the approval after it has ended, and that an extension renews it.
- **From interest.** That rule 6 of choice G is used in the test for grace too, and that a credit lowers the day's balance from its own day on.
- **From acquirers.** A slot for each bank, issuers and acquirers, with a position and a daily net. The acquirer of every posted purchase, also of one that was never requested. Positions that a chargeback, an answer and a return may move, and a daily net that is closed after the exchanges of that day have ended.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Two books | killed after a commit with the cardholder credited and no chargeback yet; after one with the chargeback received and not applied; after one with it applied and not answered; after one with the answer received and not taken |
| Clock | a chargeback on the last day and on the next; an answer on the last day and on the next; both limits across a month end, a cycle close and 29 February; a late step that closes the last day with the answer in its window, and one with the chargeback |
| Order | answer before chargeback, in the same window, a window apart; chargeback before the verdict; the dispute lapses while a chargeback waits |
| Repeat | each message in the same window, in a later one, in a later cycle, after the end; the same slot with another amount |
| Amount | exactly the limit and one cent more; two that end on the limit; an answer of one cent, of one cent less than the whole, of the whole, and above it |
| Right | cases N1 to N14; the report of a stand-in approval one window before the chargeback and one after it |
| One purchase, several ways back | orderings O1 to O15; an exchange and a dispute of one purchase that end on one day; a refund of one cent less than what is left, of exactly that, and of one cent more |
| Wrong address | an answer that names another purchase, before and after its chargeback |
| Due day | cases T1 to T8; the exchange ends in the step that closes the due day, by silence and by an answer; a contested purchase that was new when contested and old when credited |
| Table | the last place of an account and the one behind it, for the last account too |

**What it is worth for the proof.** It brings the first state that waits for weeks and then moves money because *nothing* arrived. A program that forgets an open exchange at a restart is not found by any later message; only the missing credit shows it, up to 30 days on. And it brings the first pair of messages from two senders about the same money, in which an error by one cent or one day shifts a loss from one party to another while every balance still looks plausible.

**How it could pass while the feature is wrong**

1. **No image holds a waiting message.** In a well-formed stream every CHECKPOINT follows a TICK whose step has just applied everything. *Prevention:* streams with a CHECKPOINT inside a day, kills aimed there, and floors that require compared barriers in each of the four states of the first row.
2. **The limits are never near.** If amounts are always right, a program without limits passes. *Prevention:* edited streams one cent above each limit, and a floor for each refusal. The exception for good standing needs a floor of its own, for late claims that were *not* honoured.
3. **Nobody misses the credit.** If accounts pay everything, F3 and F4 give the same fees. *Prevention:* a floor that requires due tests on which F2, F3 and F4 disagree, and the same for grace.
4. **The sums agree with a wrong rule.** One program writes the exchange, the balance and the position. *Prevention:* the oracle, and the cases of choices D to H with the values worked by hand.
5. **The ways back never meet.** If no purchase is refunded, disputed and contested, G1 and G2 agree. *Prevention:* floors for a debit after a refund, for a return to an acquirer, and for a dispute that ends with less than it found.

Planted defects to be caught: an exchange that restarts its 30 days after a restart; an open one that is never closed when no leg touches its slot again; an answer on the last day counted as late; a dispute chargeback that also credits the cardholder; one that recovers the late fee; a chargeback of money that was taken again before; a position that misses partial answers; a contested amount left out of the due test after its exchange has ended with an answer; a stand-in approval contested after it was reported, or let pass before, because its answer code was read in place of the report; a chargeback that waits and is not found when its dispute lapses, unless the run was restarted; a refund whose debit is forgotten after a restart; the two open amounts of a purchase added up; good standing read from the ledger alone; a part taken for late because the final part had ended the hold.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, several invented banks and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. Every purchase that a merchant claims is posted in full, and marked if it was not validly approved. A statement asks for a minimum payment, and missing it costs a late fee of at most that minimum. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

The network's Chargeback Guide is not public. Each question therefore ends with what the published texts carry: *settled*, they say it; *in part*; *open*, it is a rule of the network that they do not state, so the answer stays the card year's own; or *none*, the question is not about the network's rules. A specialist with access to the guide can check the open ones.

1. **Does every bank, issuer and acquirer, have a position that a chargeback moves on one side and the other?** Recommended: yes.
   *Rests on:* the network's own bookings, and the area on acquirers, which brings these positions. *Reversing later:* cheap here, since the slots are that area's. *Published:* settled. With a chargeback the network credits the issuer and debits the acquirer, and with an answer the reverse (overview, 5.1).
2. **Does each account get a fixed number of places for chargebacks (16), although one beyond the last would be rejected, at the issuer's cost?** Recommended: yes.
   *Rests on:* a repeated message has to be recognised. The number follows from the number of disputes allowed. *Reversing later:* the number is a setting; the record's own place is expensive to give up. *Published:* none.
3. **Does the order to charge back arrive as a message from the issuer's dispute desk, which the books check and send on, instead of being raised by the books themselves?** Recommended: yes.
   *Rests on:* only then can it be lost, late or repeated, which is what the simulation tests. The price is that a forgotten chargeback is not prevented, only visible. *Reversing later:* cheap for raising it in the books; writing it as an outgoing message needs a change to the engine. *Published:* none.
4. **Is a purchase claimed after its approval had lapsed still charged to the cardholder in full first, and contested with the merchant after that?** Recommended: yes.
   *Rests on:* rule 3.15.1, which tells the issuer to accept such claims under its conditions. *Reversing later:* expensive. Every area since the first version relies on it. *Published:* settled for the duty to accept.
5. **Is a purchase that was declined, or never requested, treated the same way: charged first, contested after?** Recommended: yes.
   *Rests on:* a house rule. An issuer could refuse to post it. *Reversing later:* expensive, as question 4. *Published:* open, for whether an issuer may send such a claim back at the door.
6. **Is a claim that came after the approval had lapsed contested only if the account had missed its last minimum payment and the amount did not fit into its available credit either?** Recommended: yes.
   *Rests on:* rule 3.15.1, "in good standing or … otherwise honored and posted". What the two conditions mean to an issuer is our reading, and "good standing" may well mean more than one missed minimum. *Reversing later:* cheap in the layout, costly in results. *Published:* in part. The overview lists the expired protection period as a kind of chargeback; whether its conditions mention the account is open.
7. **Is a claim of up to 30% above the approved amount left alone, because it may contain a tip, and a larger one contested for the whole excess?** Recommended: yes.
   *Rests on:* the United States text of rule 3.3.1, which allows the 30% for some kinds of purchase only. The card year cannot tell which kind it has. With the others the cardholder pays the excess unless he complains. *Reversing later:* cheap. The percentage is a setting. *Published:* in part. The 30% is published; whether the whole excess may be charged back or only what lies above 30% is open.
8. **Does the issuer never contest a purchase that the network's stand-in service approved, once it knows of that approval?** Recommended: yes.
   *Rests on:* rule 2.2.2, the issuer is liable. *Reversing later:* cheap. *Published:* settled for the liability.
9. **Is a further claim contested when the merchant had already marked an earlier one as the last, unless the two may have crossed on the way?** Recommended: yes.
   *Rests on:* rule 2.10.1.1, no further message may follow the final one. Rule 2.8 protects an approved purchase for its 7 or 30 days, so one that was only overtaken is let pass. *Reversing later:* cheap in the layout, costly in results. *Published:* in part. That no message may follow is published; that this is a ground is not, and the overview's list of kinds does not name it.
10. **When the issuer contests a purchase of which the cardholder has not complained, does the cardholder get the money only when the merchant has let the time pass or has taken back less than all of it?** Recommended: yes.
    *Rests on:* a house rule. Crediting at once would show credit that may vanish again. Whether issuers credit such a purchase at all, and when, is the first thing to ask a specialist. *Reversing later:* moderate. A second debit and new results. *Published:* open, for whether the kind of chargeback asks anything about the cardholder's account or a complaint.
11. **On a due day on which such an exchange is still open, is the contested amount left out of what the statement requires, for the late fee and for the grace period?** Recommended: yes.
    *Rests on:* a house rule, after the pattern of 1026.13(d)(1) for amounts the cardholder disputes, which does not cover this case. Cases T5 and T6 are the reason: otherwise one day of the merchant's silence costs a grace period. The cardholder is not told that less is required. *Reversing later:* cheap in the layout, costly in results. *Published:* none. But with a longer time to answer, one exchange would regularly span two due days, and the rule would give twice as much.
12. **When such a purchase is credited, does the interest charged on it before stay, unless the issuer returns it with a message of its own?** Recommended: yes.
    *Rests on:* 1026.13(e)(1) and comment 13(c)(2)-2 return related charges after a cardholder's notice, and there was none. *Reversing later:* expensive; the rules would have to recount closed days. *Published:* none.
13. **Does a late fee that this purchase alone has caused stay in the same way, unless the issuer returns it?** Recommended: yes.
    *Rests on:* the same. **This cardholder is worse off than one who complains**, who gets the fee back by law. Nothing is left of the purchase to complain about after the credit. *Reversing later:* expensive, as question 12. *Published:* none.
14. **When the cardholder was credited in a dispute and the merchant then wins, does the cardholder keep the credit, so that the issuer bears the loss?** Recommended: yes.
    *Rests on:* comment 13(c)-2, which lets an issuer credit a claim without any investigation, and comment 13(c)(2)-2, which forbids taking a credit back after two billing cycles and at most 90 days. **Before that day the issuer could take it back**, if the credit was provisional: it would explain why (1026.13(f)) and give the usual time to pay ((g)(2)). We believe many issuers do so. For the simulation that alternative would bring one more thing to test, a single day that decides who bears the whole purchase. *Reversing later:* moderate. A second debit, a notice, and a dispute that can end twice; harder once credit balances have been paid out. *Published:* none. Who then bears the loss is settled: an issuer that accepts an answer does (overview, 5.1).
15. **Does the issuer decide the cardholder's claim first and charge back after, instead of waiting for the merchant's answer to decide it?** Recommended: yes.
    *Rests on:* a house rule. **It departs from rule 6.2.3 of the network's Rules** for a claim that takes longer than 60 days to decide. An issuer that contests first can use the answer in its own investigation (1026.13(f)), and a merchant that is right then leads to a denied claim and not to a loss. *Reversing later:* expensive. The two clocks would run side by side. *Published:* in part, and against this answer in one case: a claim still undecided 60 days after the notice must be charged back by then (Mastercard Rules, 6.2.3).
16. **Is the time to send a chargeback 60 days, as a house number?** Recommended: yes, as a setting with no claim to be the network's.
    *Rests on:* nothing but the needs of the test. *Reversing later:* cheap for the number; moderate for a number that differs by kind, counts from another event, or has a least number of days. *Published:* open. Published is that each kind has its own, with a least and a greatest number of days (overview, 4.1).
17. **Is the time to answer it 30 days, as a house number?** Recommended: yes, in the same way.
    *Rests on* and *reversing later:* as question 16. *Published:* open.
18. **Does the merchant's side lose the money when it does not answer in time?** Recommended: yes.
    *Rests on:* a house rule; the exchange has to end. *Reversing later:* expensive. Every ending depends on it. *Published:* in part. It is said of silence in pre-arbitration (overview, 5.2) and not of silence after a first chargeback.
19. **Does the exchange end with one answer, so that the issuer always gives in, whatever the answer says?** Recommended: yes for this version.
    *Rests on:* the overview, which gives the issuer the choice, and the order of work. **The network's exchange can go on** to pre-arbitration and arbitration. *Reversing later:* moderate. There is room in the slot for one more round. *Published:* settled that the issuer may accept an answer (overview, 5.1). That it always does is the simplification.
20. **May the merchant's side take back only a part?** Recommended: yes.
    *Rests on:* a house rule. *Reversing later:* cheap. *Published:* open.
21. **Has it then accepted the rest?** Recommended: yes.
    *Rests on:* a house rule; one answer ends the exchange. *Reversing later:* moderate. A second answer needs a place. *Published:* open.
22. **Is a chargeback for more than may be taken back refused as a whole, and not lowered to the right amount?** Recommended: yes.
    *Rests on:* a house rule: what goes out is what the issuer's desk ordered, or nothing. It can send a corrected order while there is time. *Reversing later:* cheap in the layout, costly in results. *Published:* open, for whether the network refuses or corrects.
23. **Is money that the merchant's side has taken again closed to any further chargeback, whatever the reason given?** Recommended: yes.
    *Rests on:* a house rule. The network may allow a second one for another reason. *Reversing later:* cheap. *Published:* open.
24. **When the merchant refunds a purchase that the issuer has already credited, does the issuer take its own credit back in the same moment, by as much as the two together exceed the purchase?** Recommended: yes.
    *Rests on:* comment 13(c)(2)-2, which allows it once the merchant's credit has posted. That a refund of the same purchase corrects the same error is our reading. For a credit without a complaint no clause was found that forbids it. *Reversing later:* expensive. Every rule about one purchase rests on it. *Published:* none.
25. **When the merchant's side has both refunded a purchase and lost the chargeback, does the issuer owe back what it holds above its own credits?** Recommended: yes.
    *Rests on:* rule 2.20, on a bank enriched because of an error. That this is such an error is our reading. Otherwise the issuer keeps money that belongs to nobody on its side. In practice the merchant's bank may have to ask for it. *Reversing later:* cheap. *Published:* in part. Rule 2.20 is general; for this very case the overview says only that a compliance case is not the way (6.1).
26. **Is an order to contest a purchase refused when it comes before the purchase has been charged, instead of being kept until then?** Recommended: yes.
    *Rests on:* a house rule. The charge may never come. *Reversing later:* cheap. *Published:* none.
27. **Do both kinds of chargeback land in one version?** Recommended: yes.
    *Rests on:* they share the record, the clocks, the place and the rules for one purchase. *Reversing later:* does not arise. The cut can be made while the text is written. *Published:* none.
