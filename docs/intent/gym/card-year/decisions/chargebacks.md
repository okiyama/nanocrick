---
node: card-year
---

# Decision: Chargebacks

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

**One document is missing.** The network's rules for chargebacks stand in its Chargeback Guide, which was not opened. What is said here about the network comes from its Transaction Processing Rules, which mention chargebacks and refer to the guide for the procedure. No time frame of a chargeback and no condition of a reason code is taken from memory: where one is needed, the value is the card year's own and says so.

## 1. Context

A cardholder disputes a purchase, and the issuer gives the money back. In the disputes area that is the end: the issuer bears the loss. In practice the issuer then turns to the other side. It takes the money back from the merchant's bank through the network, and the merchant's bank may answer and take it again.

There is a second reason to do so, and it needs no cardholder. The card year posts every purchase that a merchant claims, also one that was declined, never requested, claimed above its approval or claimed after the hold had ended. It marks the approval and does nothing more (`../rules/rules-design.md` §6.3, `approval-life.md`). An issuer can contest such a purchase with the merchant's bank.

This area adds both. It is the first one with a party outside the issuer's books that can take money from them and give it back.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold*, *due test* and *current cycle* in `../rules/rules-design.md` §1.1, *barrier* in its §7. *New part* and *old part* of a credit, and *what is left of a statement*, are the words of the merchant refunds decision: the new part gives back purchases posted in the current cycle, the old part is the rest, and only the old part lowers what the last statement asks for. The rest are used here:

| Word | Meaning |
|---|---|
| Merchant's side | The merchant and its bank, the acquirer, taken as one. The card year does not tell them apart |
| Chargeback | A message of the issuer that takes back money it has paid the merchant's side for a purchase, or a part of it |
| Answer | The message with which the merchant's side takes that money again, in whole or in part. The network calls it a second presentment |
| Exchange | One chargeback with its answer or with the silence that follows it. It is *open* from the step that applies the chargeback until the answer or the last day for one |
| Issuer's credit | What the issuer gives the cardholder when a dispute is decided for the cardholder, or lapses |
| Dispute chargeback | One that recovers an issuer's credit. It names the dispute |
| Authorization chargeback | One for a purchase that was not validly approved. It names no dispute, and the cardholder has complained of nothing |
| Contestable amount | Of an approval: what an authorization chargeback may take back. §3, choice D |
| Item | What was posted for one approval, less the refunds that name it |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Chargeback Guide (Mastercard), current edition | **not opened.** Three scripted requests were refused (HTTP 403) | Nothing here. It would settle the time frames, the conditions of each reason code, whether an answer may be partial, and what follows an answer |
| Transaction Processing Rules (Mastercard), edition of 9 June 2026 | searched in full for "chargeback"; the rules named below read in their own text | Below |
| 12 CFR 1026.13 with its interpretations | opened and read | What the cardholder is owed, and until when a credit may be corrected. Below |
| 12 CFR 1026.12(b), (c) with their interpretations | opened and read | Unauthorized use costs the cardholder at most $50. For goods not as agreed, claims against the merchant may be raised against the issuer, up to the credit still outstanding for the purchase, after an attempt to settle with the merchant and, with exceptions, above $50 and near home |

The regulation's text is the eCFR issue of 2026-12-22 (`../card-year-design.md` §8). **The word chargeback occurs in neither section nor in the interpretations of the whole regulation,** and what they say of disputes and claims does not speak of what passes between the issuer and the merchant's bank. The cardholder's rights bind the issuer whatever the merchant's side does. That is where they end and the network's rules begin: the regulation decides what the issuer owes the cardholder, the network's rules decide who bears it.

What the manual says, in substance:

- **The procedure is elsewhere.** The guide has it. A chargeback must be made in good faith and after careful review of the rules and the facts (2.18.2).
- **The messages.** An appendix on unattended terminals names four in passing: first presentment (1240), chargeback (1442), second presentment (1240) and arbitration chargeback (1442) (Appendix D). Nothing read here says when each may be sent.
- **The protection period.** Reason code 4808 is the authorization-related chargeback. An approval protects the merchant from it for 30 calendar days when it was a preauthorization and for 7 when it was final or of undefined kind, counted from the date of approval. After that the approved amount "is deemed to be zero". Other chargeback rights are not affected (2.8). A further approval renews the period (2.9).
- **Late claims.** The merchant's bank must present within the same 30 or 7 days "to avoid an Expired Chargeback Protection Period chargeback" (3.15.1). For claims in parts the manual speaks of an authorization-related or a late presentment chargeback (2.10.1.1). Whether these are one right or two is for the guide.
- **A limit on the issuer.** It must accept a late claim "if the Cardholder's Account is in good standing or the Transaction can be otherwise honored and posted" (3.15.1). The manual does not define either condition.
- **Tips.** In the United States a tip may be added after the approval, up to 30% of the approved amount, for named kinds of purchase: card present with stripe, key entry or a chip with signature, and restaurants without the card. It may not when the approval was marked as final (3.3.1 with its United States text; the global text has 20%).
- **Stand-in.** The issuer is liable for every purchase that the network's stand-in service approved for it (2.2.2).
- **A spoken approval code** is no remedy against an authorization-related chargeback (3.3.1).

What the regulation says that bears on the exchange:

- The issuer decides a claim within two complete billing cycles and at most 90 days (1026.13(c)(2)).
- After that it may not reverse a credit for the claimed error, even if evidence shows that there was none (comment 13(c)(2)-2). There is one exception: when the merchant has credited the cardholder too, the issuer may take its own credit back, as long as what remains covers the error and the timing costs the cardholder nothing.
- Within the time limits a provisional correction is allowed (comment 13(c)-1).

## 2. Criteria

In the project's order; the first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier rules versions keep every byte.** Chargebacks are one more rules version. Every byte, bit and record kind they claim is reserved, zero or rejected below it.
- **K1, no money disappears.** For every contested cent it can be said who has it: the cardholder was spared it, and the merchant's side or the issuer bore it.
- **K2, an outcome can be checked from the table.**
- **K3, an attack that can fail lands with it.**
- **K4, the thinnest complete slice first.** Complete means: chargeback, answer, silence, and what each does to the cardholder.
- **K5, state bounded by the run parameters.**
- **K6, room.** A record reaches one slot, an operator writes only bytes it owns, and few bytes are free.

The second column is what no record and no step writes on the tree, though most of it is held for a named area (`../rules/rules-design.md` §12). The third follows the plans and drafts of the areas before this one. Those drafts are not settled, and those for credit balances, a second rate, completed stand-in, limits by entry method and the full statement had not been written when this was.

| | Unused at rules version 5 | Unused after the earlier areas, as far as their drafts say |
|---|---|---|
| Record kinds | 7 and up | about 13 and up |
| Response codes | 6 to 14 | 11 to 14; none is needed here |
| WORLD bytes | `32..64`, held for clearing and settlement positions | the same, unless acquirers take them |
| APPROVAL bytes | `1`, `24..48`, `51` | `36..40`, **which the draft on kinds of authorization also asks for**, and `40..48`, held for a rule added to a running year |
| APPROVAL `flags` | bits 3 to 7 | bits 4 to 7, if kinds of authorization take bit 3 |
| LEDGER bytes | `28..32`, `40..48`, `57`, `60..64` | `28..32`, `60..64` |
| STATEMENT bytes | `56..64` | none |
| DISPUTE bytes | the slot does not exist | `32..40`, held for the network's side |

## 3. The Choices

The choices have letters. The numbered questions of §6 are for Julian and the specialist.

### Choice A. Who is the second party?

The card year keeps one issuer's books. A chargeback moves money between this issuer and somebody.

**A1. Nobody in the table.** The merchant's side exists only as the sender of messages in the input. The table has the exchanges and no account for the other side.

**A2. The same, with one position against the network.** WORLD gets a sum: what the issuer owes the network for purchases, less what the network owes it for refunds and chargebacks.

**A3. A slot for each merchant's bank,** with a position of its own. The positions of all banks and the issuer's add up to zero.

| | A1 | A2 | A3 |
|---|---|---|---|
| Bytes | none | 8 on WORLD, written by summation at settlement | a slot kind, a parameter, and the bank's number on every purchase and refund |
| What it can show | what each exchange did | the same, and that all accounts together agree with one total | the same, and which bank bears what |
| Attack | an exchange lost or doubled | the same; a purchase added to the account and not to the position | the same; money credited to the wrong bank |
| A second opinion on the money | the input: every message is there | the input, and the sum | the input, and the sums |
| Engine | as it is | as it is | as it is |

The position is not an independent witness. The same program writes it in the same step as the balances, and one commit saves both. It catches a money movement that is booked on one side only, which is what double entry is for. The independent witness is the input file together with the oracle.

**Recommended: A2.** `../card-year-design.md` §6 asks for positions as soon as a second party appears. The area on the front of the path may already have brought acquirers. If it has, their slots take the chargebacks and answers of their merchants as well, and A2 is the issuer's line in that sum.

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

**How many places.** `K` is a run parameter. The proposed default is `D + 8`, one for each dispute place and eight more, so 16 with the disputes area's default of 8. The generator refuses a `K` below what it draws. **Beyond the last place** a chargeback is a dead letter: nothing is taken back, and the issuer bears the loss. The cardholder is not harmed. A real issuer has no such ceiling.

**Recommended: B3.**

### Choice C. Who raises a chargeback, and what does it name?

**C1. The settlement step does.** When it credits a dispute, or posts a purchase without a valid approval, it opens the exchange itself.

**C2. A message in the input.** The issuer's dispute desk sends it, as the verdict on a claim comes from that desk. The books learn of the chargeback when the message arrives.

**C3. The pipeline writes the message** when it credits, and the message leaves with the output.

| | C1 | C2 | C3 |
|---|---|---|---|
| Records | one kind, the answer | two kinds, chargeback and answer | one kind in, one kind out |
| Between credit and chargeback | nothing can happen | a gap, in which either can be lost, repeated, late or overtaken | the gap that every issuer has |
| A forgotten chargeback | impossible | visible: a credit that nobody recovers | visible |
| Attack | few: an answer to nothing | all of §5 | the strongest: a kill between the credit and the message must neither lose nor double it |
| Engine | as it is | as it is | **a change.** Only approved requests and dead letters leave the pipeline today; that an operator can write a new record is an open request to the engine (`../engine/engine-design.md` §8) |

C2 has one weakness that must be said. The message is in the input file before the run starts, so a restart can lose it only by losing its place in the file, which the engine is already tested for. **C2 shows that the books agree with a chargeback that was sent. It does not show that the issuer sends one for every credit.** Only C3 would.

**What it names.** The account; the approval; a reason, dispute or authorization; the dispute's slot when that is the reason; and the amount. It does not name one part of a purchase that was cleared in parts. The table keeps the sum of the parts and not each one, so a part number could not be checked.

**Recommended: C2,** with C3 named as the better form once the engine can write records.

### Choice D. Which purchases may be contested for want of an approval?

**D1. None.** As today: posted in full, marked, and nothing more. Only disputes lead to chargebacks.

**D2. Every marked amount.** All that was posted without an approval, all above it, all after the hold ended.

**D3. Every marked amount, with three exceptions** that the manual gives reason for. A late claim that the account could honour is not contested. An excess that may be a tip is not contested. A purchase that the network approved for the issuer is not contested.

**D4. Not posted in the first place.** The books send the claim back at the door, and the account never owes it.

| | D1 | D2 | D3 | D4 |
|---|---|---|---|---|
| Bytes | none | 4 on APPROVAL | 4 on APPROVAL | a state for purchases sent back, and an outgoing message |
| Follows 3.15.1, late claims | yes | no | as far as the house definition fits | no |
| Follows 2.2.2, stand-in | yes | no | yes | no |
| Attack | — | wrong amount | the edges of each exception | a purchase neither posted nor sent back |
| Earlier rules | stay | stay | stay | the rule that every claim is posted falls, in every area |

**The three exceptions as rules**

- *Could honour.* The step that posts a late part looks at the account as the step found it. The account can honour the part when it is not past due, **or** when the part fits into its open-to-buy. Only when both fail is the part contestable. The manual's "in good standing" is thereby read as "has not missed its last minimum", which is the card year's own reading.
- *May be a tip.* The card year does not know which purchase had a tip. An excess of at most 30% of the approved amount is therefore let pass, and of a larger one the whole excess is contestable. "Approved" is what the approval still stands at, after reversals.
- *Approved by the network.* What counts is what the table knows when the chargeback is applied. If a stand-in approval has been reported by then, or the missing record of an ordinary approval has come, the purchase counts as approved, whatever mark it got at posting.

**Worked cases,** in cents. The last column is the contestable amount.

| Case | Approved | Posted | Account when posted | D1 | D2 | D3 |
|---|---|---|---|---|---|---|
| **N1** Declined, claimed all the same | 0 | 50,000 | any | 0 | 50,000 | 50,000 |
| **N2** Claimed 30% above | 10,000 | 13,000 | any | 0 | **3,000** | 0 |
| **N3** One cent more | 10,000 | 13,001 | any | 0 | 3,001 | 3,001 |
| **N4** Claimed after the hold ended | 30,000 | 30,000 | not past due, 5,000 free | 0 | **30,000** | 0 |
| **N5** The same | 30,000 | 30,000 | past due, 30,000 free | 0 | **30,000** | 0 |
| **N6** The same | 30,000 | 30,000 | past due, 29,999 free | 0 | 30,000 | 30,000 |
| **N7** 12,000 in time, 18,000 late | 30,000 | 30,000 | past due, nothing free | 0 | 18,000 | 18,000 |
| **N8** Late and too much | 30,000 | 40,000 | not past due | 0 | **40,000** | 10,000 |
| **N9** Stand-in approval, reported when the chargeback is applied | 20,000 | 20,000 | any | 0 | **20,000** | 0 |
| **N10** The same, report lost | 20,000 | 20,000 | any | 0 | 20,000 | 20,000 |

N8 shows how the reasons combine: the contestable amount is the greater of the late parts not honoured and the excess, because an excess that came late is one amount and not two. In N10 the issuer is wrong and cannot know it. The merchant's side answers, and that is the way the mistake is put right.

**The term.** The card year's late means "after the hold ended", and until kinds of authorization exist every hold lasts 7 days from the settlement step that confirmed it. The manual counts from the approval, and 30 days for a preauthorization. A hotel's claim on the tenth day is late here and protected there. This area therefore needs the terms of that area.

**What it has to know.** The excess can be computed. Whether and how much came late and could not be honoured cannot: `posted` is a sum, and the state of the account at that moment is gone. Four bytes on APPROVAL would keep it, `late_not_honoured`. **The only free place, `36..40`, is asked for by kinds of authorization too.** If it is not to be had, a weaker form needs no byte: a late claim is contestable only when the purchase was posted in a single part, and the account is judged when the chargeback is applied. N7 would then give 0, and a cardholder who has paid in the meantime would change the answer in N6.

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

E2 is lawful as far as the text read here goes, if the credit was announced as provisional. We believe that issuers commonly do this; no source for that was read. It costs a second debit, a letter, time to pay, and a second end of the dispute. In the card year the credit follows from a verdict: the issuer has looked at the claim and found an error. An answer from the merchant would have to change that finding, and somebody would have to look again.

**The past-due mark** differs in M2 and M4 only. Under E1 nothing can be missed. Under E2 the 60,000 come back as a new charge, the next statement asks for 2,500, and if that is not paid there is a mark and a late fee of 2,500.

**Recommended: E1.** It is the smaller rule, it cannot break the regulation, and every loss of the issuer can be read from the table.

### Choice F. The issuer contests a purchase of which the cardholder has not complained. What does the cardholder owe?

In a dispute the cardholder is credited first and the money recovered after. Here the recovery comes first. The purchase stands on the account.

**F1. Nothing changes.** The cardholder goes on owing the purchase.

**F2. Credited at once,** when the chargeback is applied, and charged again if the merchant's side answers.

**F3. Credited at the end,** with what the merchant's side has not taken again. Until then the purchase is owed like any other.

**F4. As F3, and nothing is asked for it meanwhile.** While the exchange is open, the due test and the test for grace leave the contested amount out, as they leave out a disputed one.

**Worked cases,** in cents. The statement is cut on day 30 and due on day 54. The minimum is the greater of 2,500 and 1%, never more than the balance; the first late fee is 3,000 and at most the required minimum. The contested purchase is 60,000 and stands on the statement. "Fee" is the late fee of day 54, "grace" whether purchases stay free of interest, "owes" what is owed at the end before any interest.

| Case | Paid by day 54 | F1: fee, grace, owes | F2 | F3 | F4 |
|---|---|---|---|---|---|
| **T1** Statement 60,000. Contested on day 12, no answer by day 42 | 0 | **2,500**, lost, **62,500** | 0, kept, 0 | 0, kept, 0 | 0, kept, 0 |
| **T2** Statement 60,000. Contested on day 28, no answer by day 58 | 0 | **2,500**, lost, **62,500** | 0, kept, 0 | **2,500, lost, 2,500** | 0, kept, 0 |
| **T3** As T2, but answered in full on day 40 | 0 | 2,500, lost, 62,500 | 0, kept, 60,000 | 2,500, lost, 62,500 | 0, kept, 60,000 |
| **T4** Statement 100,000. Contested on day 28, no answer by day 58 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, **lost**, 0 | 0, kept, 0 |
| **T5** As T4, contested on day 24, no answer by day 54 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, kept, 0 | 0, kept, 0 |
| **T6** As T4, contested on day 25, no answer by day 55 | 40,000 | 0, lost, **60,000** | 0, kept, 0 | 0, **lost**, 0 | 0, kept, 0 |
| **T7** Statement 61,000. Contested on day 28, no answer by day 58 | 0 | 2,500, lost, 63,500 | 1,000, lost, 2,000 | 2,500, lost, 3,500 | 1,000, lost, 2,000 |

Under F2 the statement itself is smaller by 60,000 in every row, because the credit comes before the cut. Under the others it shows the purchase.

**What the cases show**

- F1 has the issuer paid twice, by the merchant's side and by the cardholder. It is out.
- F3 lets the merchant's silence decide about a fee. T5 and T6 differ by one day on which nobody did anything, and in one of them the cardholder loses the grace period.
- F2 and F4 leave the cardholder in the same place in every row. F2 moves money twice in T3, and in between shows credit that is not there and that the cardholder can spend.
- The case against F4 is T3: the purchase was rightly owed, and the cardholder pays nothing for it for one statement without a fee. The next statement asks.

**Recommended: F4.** The credit is no payment. Its old and new parts follow the rule for merchant refunds. It is what the merchant's side has not taken again, and **at most what is left of the item** after refunds, issuer's credits and earlier credits of this kind, so no cent is credited twice. Interest charged on the purchase before the credit stays, as with a refund. The regulation asks for related charges back when a billing error is corrected (1026.13(e)(1)), and nobody has claimed one here.

### Choice G. How long does each side have?

No source that was read gives a time frame. Two are needed.

| | Counted from | Proposed | Beyond it |
|---|---|---|---|
| `SEND_DAYS`, to send a chargeback | the day of the issuer's credit; for want of approval, the day of the last posting to the approval | **60 days, the card year's own number** | the chargeback is refused and the issuer bears the loss |
| `ANSWER_DAYS`, to answer it | the day the chargeback is applied | **30 days, the card year's own number** | the exchange has ended; the answer has no effect |

**These are not the network's time frames.** They are chosen so that a run of a year holds many cases on each side of both limits, and so that an answer can come on the other side of a statement and of a due day. Both are run parameters. When the guide has been read, its numbers replace the defaults, and no rule changes unless the guide counts from other events.

**G1. Counted in days, last day included.** A message counts on the day in which its window ends, as a payment does. The last day is stored in the exchange as a day.

**G2. Counted in seconds from the message.** No timestamp of a leg decides anything in the card year, and this would be the first.

| Case | Under G1 |
|---|---|
| Credited on day 100, chargeback in the last window of day 160 | in time; the last day for an answer is day 190 |
| The same, in the first window of day 161 | refused; the issuer bears the loss |
| Applied on day 160, answer in the last window of day 190 | counts |
| The same, in the first window of day 191 | no effect. The step at the end of day 190 had closed the exchange |
| TICKs are missing, and one step closes days 189 to 192 with the answer in its window | counts. A step takes its messages before it closes days, as it does for payments |

**Order within a closed day.** The exchanges whose last day it is end first; then the day's interest, the due tests with their fees, and the cycle closes. A credit on the due day is therefore in time for that day's test, as a payment is.

The last posting is not always the right start. A part that is posted later moves the clock of an earlier one, in the issuer's favour. The approval has no room for a day of its own for each part.

**What happens in silence.** If no answer comes, the merchant's side has accepted. That is the only reading that lets an exchange end, and it is the card year's own rule.

**Recommended: G1,** with 60 and 30 as stand-ins for the guide's numbers.

### Choice H. What if the messages do not fit?

| Case | Options | Recommended |
|---|---|---|
| The same chargeback again | no effect; add | **no effect**, whatever its amount. The slot is taken |
| The same answer again | no effect; add | **no effect** |
| An answer before its chargeback | keep; drop | **keep.** The exchange ends in the step that applies the chargeback. The result is the same as in the right order |
| An answer to a chargeback that never comes, or that was refused | keep without effect; dead letter | **keep without effect.** Intake cannot tell a late chargeback from a lost one |
| An answer above the chargeback | refuse; count as the whole; pay in full | **count as the whole**, marked. The merchant's side cannot take again more than was taken from it |
| A partial answer | count for its amount; count as the whole; refuse | **count for its amount.** The rest is accepted, and the exchange ends |
| A dispute chargeback while the dispute is still open | wait; refuse | **wait** until the dispute ends, then apply or refuse. Every dispute ends within 90 days, so nothing waits for ever |
| It names a dispute that was denied or refused, or that does not exist, or that concerns another purchase | refuse | **refuse**, no right |
| An authorization chargeback for a purchase that is not posted, or has nothing contestable | refuse; wait | **refuse**, no right. The issuer cannot contest what it has not been charged |
| The amount is larger than what may be taken back | refuse in whole; lower it and mark | **refuse in whole.** The merchant's side believes the amount in the message. If the books took another, the two would disagree without either knowing. A corrected one can follow in another slot |
| Two chargebacks for one purchase | add up to the limit; one only | **up to the limit.** All chargebacks of a purchase together are at most what was posted less its refunds, and those of one dispute at most what the dispute credited for the purchase |
| Money that the merchant's side has taken again | may be contested again; may not | **may not.** It still counts toward the limits |
| A refund of the same purchase came before the chargeback | lower the limit; ignore | **lower the limit.** The money is back already |
| A refund comes after the chargeback | credit; hold | **credit**, as every refund. The merchant's side has then paid twice. While the exchange is open its remedy is an answer; after the end it has none here. How much of the contested amount the cardholder still gets follows from choice F |
| It names another account's slots | dead letter | **dead letter**, as for every leg whose slots disagree |
| Its number is beyond the last place | dead letter | **dead letter**; nothing is taken back |
| The run ends with the exchange open | leave open; close | **leave it open** |

A refused chargeback moves no money and counts toward no limit. An amount already credited in a dispute and then contested for want of approval as well is recovered once and credited once, by the limits above.

### Choice I. What does a statement show?

**I1. Nothing of the exchange.** Chargeback and answer pass between issuer and merchant's side. The statement shows only the credit of choice F, listed from the slot with its amount and day, as refunds are.

**I2. A mark on the statement** that a part of the balance is being contested.

I2 would tell the cardholder that less is required than the printed minimum. It needs a bit of STATEMENT `flags`. The mark of the disputes area does not fit, because it says that the *cardholder* has claimed an error.

**Recommended: I1.** The gap is stated: under F4 the cardholder is not told that nothing is asked for the contested amount, and may pay it. Nothing is lost by that; a credit that then exceeds what is owed leaves the account in credit.

### Choice J. One version or two?

**J1. One version** with both kinds of chargeback.

**J2. Two versions:** dispute chargebacks first, authorization chargebacks after them.

The two share the slot, both records, both clocks and every rule for misfits. They differ in what limits the amount and in what the cardholder gets. The first kind changes nothing for the cardholder (choice E). The second has the harder half of the rules: choices D and F, the four bytes on APPROVAL, and a change to the due test.

**Recommended: J1.** If the text grows too large, or the four bytes are not to be had, the line for a cut is here.

**No change into it during a run.** New slots change `slot_count`, so a run follows this version from its first record or not at all. The change in mid-year that `mid-year-rule.md` allows does not exist for it.

## 4. Recommended First Slice

One rules version, made of A2, B3, C2, D3, E1, F4, G1, the recommended outcomes of choice H, I1 and J1. It stands on disputes, merchant refunds, clearing in parts, stand-in and interest, and on kinds of authorization for the term of a hold.

**What it needs, and what was found free for it.** Nothing here is taken; numbers and places are for the design text.

| Need | Found free |
|---|---|
| A rules version, planned as 19 | the next one |
| Two record kinds, `CHARGEBACK` and `SECOND_PRESENTMENT` | about 13 and up |
| A slot kind, CHARGEBACK, and `K` places per account | — |
| Run parameters `K`, `SEND_DAYS`, `ANSWER_DAYS`, `TIP_PERCENT` (30) | — |
| 8 bytes on WORLD, written at settlement | `32..64`, held for positions |
| 4 bytes on APPROVAL, written at settlement | `36..40`, **asked for twice**; without them the weaker form of choice D |
| The day on which a dispute was credited, on DISPUTE | bytes `50..52` there, which that area's text names for it |
| Response codes, `legs` bits, bits of `flags`; bytes of AUTH, LEDGER and STATEMENT; an operator | none needed |

It gives back DISPUTE `32..40`. It asks for **no change to the engine**. Settlement's list of addressed slots (`../engine/engine-design.md` §4.1) must hold this kind too.

**Records.** Both are addressed to a CHARGEBACK slot and have an amount of `1 ..= MAX_AMOUNT`. `CHARGEBACK` carries `account_slot`, `approval_slot`, `reason` (1 dispute, 2 authorization) and `dispute_slot`, which is 0 for reason 2. `SECOND_PRESENTMENT` carries `account_slot` and the amount taken again. As card messages they would be a 1442 with its reason code and a second 1240.

**Slot.** The offsets are a proposal.

| Off | Field | Written |
|---|---|---|
| 0 | `legs`: bit 0 chargeback, bit 1 answer | at intake |
| 1 | `reason` | at intake |
| 4, 8, 12 | `approval_slot`, `dispute_slot`, `amount` | at intake |
| 16 | `answer_amount` | at intake |
| 20, 24 | `sent_s`, `answer_s`: for the reader; they decide nothing | at intake |
| 48 | `state` | at settlement |
| 49 | `marks`: the answer came too late; the answer was above the chargeback | at settlement |
| 50 | `ended_cycle`: the statement on which its credit stands | at settlement |
| 52 | `answer_by`, the last day for an answer, in two bytes (days since 1970, which fit until 2149) | at settlement |
| 54 | `ended_day`, in two bytes | at settlement |
| 56 | `credited`: what the cardholder was given; 0 for a dispute chargeback | at settlement |
| 60 | `new_part` of the contested amount, for the due test and the credit | at settlement, once |

Bytes `2..4`, `28..40` and `51` stay free, and an arbitration step could stand there later. `40..48` is left to a rule added to a running year, as on every slot.

| `state` | Meaning | Who has the contested money at the end |
|---|---|---|
| 0 | nothing applied yet; bit 0 of `legs` says whether a chargeback waits for its dispute | — |
| 1 | open | — |
| 2 | ended without an answer | the issuer, who has given it to the cardholder or gives it now |
| 3 | answered in whole | the merchant's side |
| 4 | answered in part | divided as the answer says |
| 5 | refused: no right | as if it had not been sent |
| 6 | refused: too late | the same |
| 7 | refused: too much | the same |

**Settlement.** For each account: window close, approvals, payments, refunds, claims and verdicts, then chargebacks in ascending number, each with its answer if one is there. A posting also adds to `late_not_honoured` when choice D says so. Then the closed days in the order of choice G, and open-to-buy last. The position rises with what is posted and with what an answer takes again, and falls with refunds and with chargebacks applied.

**Generator.** Draws under concern numbers of their own. All rates are the card year's own; none has a source.

- Of 1,000 purchases, 2 are claimed without a valid approval: one after a decline, one after its hold has ended.
- Of the issuer's credits and of the contestable purchases, eight in ten are charged back. The rest are left, as issuers leave small amounts.
- A chargeback comes 0 to 70 days after its cause, so some are too late.
- Four in ten are answered, one in four of these in part, 0 to 35 days after the chargeback.

The generator runs the reference model beside its draws, so it knows what was credited and posted. Misfits come from edited streams.

**Invariants that are added or change**

- *Who bore it.* For each purchase: the issuer's credits plus the credits of this area equal what was recovered from the merchant's side plus what the issuer bore. The issuer's part can be computed for each account and for the run, and it is negative only where a refund came after the chargeback.
- *The position.* At a clean barrier it equals the sum over all accounts of what was posted, less refunds, less chargebacks applied, plus what answers took again.
- *Limits.* The chargebacks applied for one purchase are at most what was posted; those of one dispute at most what it credited for the purchase; those for want of approval at most the contestable amount.
- *Credited once.* Refunds, issuer's credits and credits of this area together exceed what was posted for a purchase only by what the refunds area and a later refund allow.
- *Clocks.* No exchange is open at a barrier behind the step that closed its `answer_by`. None that ended without an answer ended before that day. An ended or refused one never changes again, but for the mark of a late answer.
- *Balance and statement.* The credits of this area join the refunds and the issuer's credits in the sums of an account, a cycle and a statement.
- *Due test and grace.* What a statement still requires is lower by the open contested amounts that stand on it.
- *With the input.* Each accepted chargeback and each answer is in the table once, with the amount of its first record.

**What is given up**

- **What follows an answer.** Arbitration, and whatever may come before it, does not exist. The manual names an arbitration chargeback, so the network's exchange is longer than this one. The issuer always gives in. It can be added: the slot has room, and one more state and a third record kind would carry it.
- Compliance cases, and reports of fraud to the network. Neither moves money here.
- The evidence that both sides attach.
- **All reason codes but the two kinds.** Among those not modelled are the network's own for fraud, for goods, for refunds that never came, for installments and for small online purchases. They could be added as values of `reason`, each with its limit.
- The programmes that count a merchant's chargebacks and charge its bank for too many.
- Fees and interchange on the exchange. The card year has no fees beyond the late fee.
- Claims under 1026.12(c), as in the disputes area.
- Different time frames for different reasons, until the guide is read.
- A debit when a refund comes after the credit of choice F. The cardholder keeps both, at the cost of the merchant's side.
- A warning when the issuer forgets a chargeback. It can be read from the table and is not marked.

### What the neighbours need

- **From disputes.** The day of the issuer's credit. The credit for the purchase kept apart from related fees and interest, since only the first is recoverable. One rule for how much of a purchase cleared in parts stands on a given statement, because the due test needs it there and here. A claim on a purchase that an authorization chargeback has already credited covers only what is left of the item. And the debit with which the issuer takes its own credit back once the merchant has refunded the same purchase (comment 13(c)(2)-2): without it, a refund after a dispute chargeback leaves the cardholder ahead by that amount. A refund that comes after an authorization chargeback has ended leaves the cardholder ahead in the same way, and that credit is no billing-error credit, so the same debit does not cover it.
- **From merchant refunds.** That the refunds of an approval can be summed when a chargeback is applied; `last_cycle` and `last_cycle_posted`, for the new part; and that a refund after a chargeback is credited like any other.
- **From clearing in parts.** That each posting after the end is known to the step that posts it. An excess that arises because a reversal crossed a part is contestable like any other, and the merchant answers.
- **From stand-in.** That a reported approval can be recognised after the purchase was posted. Today the mark `NO_APPROVAL` stays when the report comes later, so the mark alone must not be read as a right.
- **From kinds of authorization.** The term of each kind, and the place of its `added_amount`, which is the place asked for here.
- **From interest.** That open contested amounts are left out of the test for grace, and that a credit lowers the day's balance from its own day on.
- **From acquirers, if they have landed.** That an acquirer's position takes chargebacks and answers.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Two books | killed after a commit with the cardholder credited and no chargeback yet; after one with the chargeback received and not applied; after one with it applied and not answered; after one with the answer received and not taken |
| Clock | a chargeback on the last day and on the next; an answer on the last day and on the next; both limits across a month end, a cycle close and 29 February; a late step that closes the last day with the answer in its window |
| Order | answer before chargeback, in the same window, a window apart; chargeback before the verdict; the dispute lapses while a chargeback waits |
| Repeat | each message in the same window, in a later one, in a later cycle, after the end; the same slot with another amount |
| Amount | exactly the limit and one cent more; two that end on the limit; an answer of one cent, of one cent less than the whole, of the whole, and above it |
| Right | cases N1 to N10; the report of a stand-in approval one window before the chargeback and one after it |
| Refund | of the same purchase before the chargeback, between chargeback and answer, and after the end |
| Both kinds | a purchase disputed, credited, and contested for want of approval too, in both orders |
| Due day | cases T1 to T7; the exchange ends in the step that closes the due day |
| Table | the last place of an account and the one behind it, for the last account too |

**What it is worth for the proof.** It brings the first state that waits for weeks and then moves money because *nothing* arrived. A program that forgets an open exchange at a restart is not found by any later message; only the missing credit shows it, up to 30 days on. And it brings the first pair of messages from two senders about the same money, in which an error by one cent or one day shifts a loss from one party to another while every balance still looks plausible.

**How it could pass while the feature is wrong**

1. **No image holds a waiting message.** In a well-formed stream every CHECKPOINT follows a TICK whose step has just applied everything. *Prevention:* streams with a CHECKPOINT inside a day, kills aimed there, and floors that require compared barriers in each of the four states of the first row.
2. **The limits are never near.** If amounts are always right, a program without limits passes. *Prevention:* edited streams one cent above each limit, and a floor for each refusal.
3. **Nobody misses the credit.** If accounts pay everything, F3 and F4 give the same fees. *Prevention:* a floor that requires due tests on which F2, F3 and F4 disagree, and the same for grace.
4. **The sums agree with a wrong rule.** One program writes the exchange, the balance and the position. *Prevention:* the oracle, and the cases of choices D, E, F and G with the values worked by hand.

Planted defects to be caught: an exchange that restarts its 30 days after a restart; an open one that is never closed when no leg touches its slot again; an answer on the last day counted as late; a dispute chargeback that also credits the cardholder; one that recovers the late fee; a chargeback of money that was taken again before; a position that misses partial answers; a contested amount left out of the due test after its exchange has ended with an answer and a new statement was cut; a stand-in approval contested after it was reported.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, one invented issuer and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases, credits payments, and at midnight closes days and cuts statements. Every purchase that a merchant claims is posted in full, and marked if it was not validly approved. A statement asks for a minimum payment, and missing it costs a late fee of at most that minimum. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions and an old version never changes. "Reversing later" therefore always means a new version, and what is named below is its extra cost.

The network's Chargeback Guide has not been read. Questions 4 to 7 and 12 to 17 should be asked again with the guide open.

1. **Is it enough to keep one total between the issuer and the network, and no account for each merchant's bank?** Recommended: yes.
   *Rests on:* one issuer's books need no more to show that no money is missing. *Reversing later:* moderate. Purchases, refunds and chargebacks would each have to name a bank.
2. **Does each account get a fixed number of places for chargebacks (16), although one beyond the last would be rejected, at the issuer's cost?** Recommended: yes.
   *Rests on:* a repeated message has to be recognised. The number follows from the number of disputes allowed. *Reversing later:* the number is a setting; the record's own place is expensive to give up.
3. **Does the chargeback arrive as a message in the input, as if the issuer's dispute desk had sent it, instead of being raised by the books themselves?** Recommended: yes.
   *Rests on:* only then can it be lost, late or repeated, which is what the simulation tests. The price is that a forgotten chargeback is not prevented, only visible. *Reversing later:* cheap for raising it in the books; writing it as an outgoing message needs a change to the engine.
4. **Is a purchase without a valid approval still charged to the cardholder in full first, and contested with the merchant after that?** Recommended: yes.
   *Rests on:* for late claims, rule 3.15.1, which tells the issuer to accept them under its conditions. For declined purchases a house rule. An issuer could refuse to post. *Reversing later:* expensive. Every area since the first version relies on it.
5. **Is a claim that came after the approval had lapsed contested only if the account had missed its last minimum payment and the amount did not fit into its available credit either?** Recommended: yes.
   *Rests on:* rule 3.15.1, "in good standing or … otherwise honored and posted". What the two conditions mean to an issuer is our reading. *Reversing later:* cheap in the layout, costly in results.
6. **Is a claim of up to 30% above the approved amount left alone, because it may contain a tip?** Recommended: yes.
   *Rests on:* the United States text of rule 3.3.1, which allows it for some kinds of purchase only. The card year cannot tell which kind it has, so it is too lenient with the others. *Reversing later:* cheap. The percentage is a setting; a rule by kind of purchase needs the data of the area on the front of the path.
7. **Does the issuer never contest a purchase that the network's stand-in service approved, once it knows of that approval?** Recommended: yes.
   *Rests on:* rule 2.2.2, the issuer is liable. *Reversing later:* cheap.
8. **When the issuer contests a purchase of which the cardholder has not complained, does the cardholder get the money only when the merchant has let the time pass or has taken back less than all of it?** Recommended: yes.
   *Rests on:* a house rule. Crediting at once would show credit that may vanish again. Whether issuers credit such a purchase at all, and when, is the first thing to ask a specialist. *Reversing later:* moderate. A second debit and new results.
9. **Until then, is the contested amount left out of what the last statement requires, for the late fee and for the grace period?** Recommended: yes.
   *Rests on:* a house rule, after the pattern of 1026.13(d)(1) for amounts the cardholder disputes, which does not cover this case. Cases T5 and T6 are the reason: otherwise one day of the merchant's silence costs a grace period. The price is T3. *Reversing later:* cheap in the layout, costly in results.
10. **Does interest that was charged on such a purchase before the credit stay charged?** Recommended: yes.
    *Rests on:* 1026.13(e)(1) returns related charges for a billing error, and none was claimed. An issuer might give it back. *Reversing later:* expensive; it needs a recount of closed days.
11. **When the cardholder was credited in a dispute and the merchant then wins, does the cardholder keep the credit, so that the issuer bears the loss?** Recommended: yes.
    *Rests on:* comment 13(c)(2)-2, which forbids taking it back after two billing cycles and at most 90 days. **Before that day it would be allowed**, if the credit was provisional, and we believe many issuers do so. *Reversing later:* moderate. A second debit, a notice, and a dispute that can end twice.
12. **May the time to send a chargeback be 60 days until the guide has been read?** Recommended: yes, as a setting with no claim to be the network's.
    *Rests on:* nothing but the needs of the test. *Reversing later:* cheap while only the number changes; moderate if the guide counts from another event.
13. **May the time to answer be 30 days until then?** Recommended: yes, in the same way.
    *Rests on* and *reversing later:* as question 12.
14. **Does the merchant's side lose the money when it does not answer in time?** Recommended: yes.
    *Rests on:* a house rule; the exchange has to end. *Reversing later:* expensive. Every ending depends on it.
15. **Does the exchange end with one answer, so that the issuer always gives in?** Recommended: yes for this version.
    *Rests on:* the order of work. **The network's exchange goes on**: the manual names an arbitration chargeback. *Reversing later:* moderate. There is room in the slot for one more round.
16. **May the merchant's side take back only a part, and has it then accepted the rest?** Recommended: yes.
    *Rests on:* a house rule. Whether the network allows it was not read. *Reversing later:* cheap.
17. **Is a chargeback for more than may be taken back refused as a whole, and not lowered to the right amount?** Recommended: yes.
    *Rests on:* a house rule: both sides must believe the same amount. The issuer can send a corrected one while there is time. *Reversing later:* cheap in the layout, costly in results.
18. **Is money that the merchant's side has taken again closed to any further chargeback, whatever the reason given?** Recommended: yes.
    *Rests on:* a house rule. The network may allow a second one for another reason. *Reversing later:* cheap.
19. **Do both kinds of chargeback land in one version?** Recommended: yes.
    *Rests on:* they share the record, the clocks and the place. *Reversing later:* does not arise. The cut can be made while the text is written.
