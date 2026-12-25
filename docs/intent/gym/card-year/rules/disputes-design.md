Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — Disputes (rules version 4)

Parent: `rules-design.md`
Decision draft: `../decisions/disputes.md`
Specs: `disputes-specs.md` (`NC-GYM-CARD-RULES-DISP`). Worked examples: `disputes-examples.md`

## 1. What it is

Rules version 4 is version 3 and the disputes of this document. A cardholder objects to a posted purchase; the issuer finds for or against it, or lets its time run out; the account is credited accordingly. Meanwhile the cardholder need not pay the disputed amount, and no past-due mark and no late fee may come from withholding it. The rules follow 12 CFR 1026.13 and the protection of 1026.12(b).

Only the issuer's side exists. Nobody recovers a credit from an acquirer or a merchant, so the issuer bears it. The word chargeback names nothing here.

Terms are those of `rules-design.md` §1.1. A *claim* is the leg that carries the billing-error notice, a *verdict* the leg that carries the issuer's finding. The *item* is the posted approval that is disputed. The *disputed amount* is the claimed amount, at most what the item posted. A dispute *lapses* when its last day closes without a verdict in time.

The number 4 is the next after the late fee. Interest is planned under the same number (`rules-design.md` §12); whichever lands second takes the next one, and the record kinds 6 and 7 go by the same rule.

## 2. Parameter, ids and records

`D` is the number of disputes an account can bring in the run, refused ones included: `0 ..= 65,535`, 8 by default. The DISPUTE slots stand after the approvals, so no other slot moves. With `D = 0` nothing can be disputed.

| `category_code` | Kind | Addressed to | `primary_value` | Payload |
|---|---|---|---|---|
| 6 | `DISPUTE_CLAIM` | DISPUTE | claimed amount | `account_slot`, `approval_slot`, `reason` |
| 7 | `DISPUTE_VERDICT` | DISPUTE | amount found in error | `account_slot`, `verdict` |

`reason` 1 is credit the cardholder did not authorize (1026.13(a)(1)), 3 is property or services not accepted or not delivered as agreed ((a)(3)). A denied verdict has no amount, and since 0 is rejected it carries any valid one. A claim that names another account's approval is a dead letter.

## 3. Bytes

| Off | Type | Field of DISPUTE | By |
|---|---|---|---|
| 0 | u8 | `legs`: bit 0 claim, bit 1 verdict | I |
| 1 | u8 | `reason` | I |
| 2 | u8 | `verdict`: 1 `UPHELD`, 2 `DENIED` | I |
| 4 | u32 | `approval_slot` | I |
| 8, 12 | u32 | `claim_amount`, `claim_s` | I |
| 16, 20 | u32 | `verdict_amount`, `verdict_s` | I |
| 24 | u32 | `fee_credited`: late fees credited with the item | S |
| 48 | u8 | `state` | S |
| 49 | u8 | `closed_cycle`: the cycle in which it ended | S |
| 52, 56 | u32 | `opened_day`, `resolve_by` | S |
| 60 | u32 | `credited`: part of the disputed amount credited | S |

Bytes 3, 28 to 47, 50 and 51 are reserved. Bytes 32 to 39 lie in the network zone and are held for the network's side.

| `state` | Name | Money |
|---|---|---|
| 0 | no claim taken in | — |
| 1 | `OPEN` | — |
| 2 | `CREDITED` | the disputed amount |
| 3 | `CREDITED_PART` | the amount of the verdict |
| 4 | `DENIED` | — |
| 5 | `LAPSED` | the disputed amount |
| 6 | `REFUSED_NOT_OPEN`: the account is not open | — |
| 7 | `REFUSED_NOT_POSTED`: the item has not posted | — |
| 8 | `REFUSED_DUPLICATE`: another dispute of this item was opened | — |
| 9 | `REFUSED_LATE`: reason 3, more than 60 days after the statement | — |

Two claims on other slots: `APPROVAL.posted_cycle` (byte 51) holds the index of the first statement that contains the item, and bit 1 of `STATEMENT.flags` is `IN_DISPUTE`.

## 4. What a settlement step does

The order of a step with disputes in it:

1. For each account: window close, approvals, payments (as in version 3), then its claims, then its verdicts, each in ascending slot number.
2. For each closed day in ascending order: the due test with its late fee, then the disputes that lapse on this day, then the cycle close.
3. Open-to-buy, from the balance that results.

**Opening.** A claim is refused with the first of the codes 6, 7, 8 and 9 that applies; otherwise the dispute is open. Opening moves no money. The step also acknowledges the notice electronically, which keeps the 30 days of 1026.13(c)(1) by construction.

**Days.** A claim counts as received on the first day of its window, a verdict on the last; in a stream with a TICK at every midnight the two are the same day. The 60 days run from `cut_day` of the first statement that contains the item. `resolve_by` is the end of the second complete cycle after receipt, at most 90 days after it; the day of receipt belongs to the cycle it falls in, also when it is the closing day. All last days are inclusive. A claim of unauthorized use is never late, since comment 12(b)(3)-3 keeps that protection apart from the time limit of 1026.13.

**Endings.** A verdict in time ends the dispute. When `resolve_by` closes on an open dispute, the whole disputed amount is credited (comment 13(c)(2)-2), and a verdict that comes later is recorded without effect. Nothing about an ended or refused dispute changes again.

**Liability for unauthorized use.** 1026.12(b)(1)(ii) limits it to the lesser of $50 and what was obtained before notice. The house imposes none, as comment 12(b)(2)-1 allows, so the limit binds nowhere. An amount that a verdict on reason 1 leaves uncredited is one the issuer finds to be authorized.

## 5. What need not be paid

A statement keeps `minimum_due` as computed from its whole balance, and `IN_DISPUTE` says that part of it is not required (1026.13(d)(4)). The due test asks for less: the minimum that the same formula gives without the disputed amounts. It leaves out

- each dispute of an item on the statement that was opened by the due day and had not ended when the statement was cut, also when it has ended since: a denial after the cut takes effect from the next statement on, which is due at least 21 days after its cut and so later than the 10 days of 1026.13(g)(3);
- each late fee on this statement or an earlier one that was charged for missing a minimum that contained the item before the dispute was opened. 1026.13(d)(1) covers "related finance or other charges".

The late fee of a failed test is capped by this reduced minimum. A dispute that is denied after the cut still counts for that statement, so withholding never brings a fee, not even after a denial (comments 13(d)(1)-3 and 13(g)(1)-1).

## 6. The late fee is credited with the item

1026.13(e)(1) requires the creditor to credit "any disputed amount and related finance or other charges", and comment 13(c)(2)-2 says the same of a creditor that did not comply in time. The only such charge here is the late fee, and only one charged before the dispute was opened: from then on the due test leaves the item out.

For each such fee the rules ask what the due test would have charged had the credited amount not been on the statement: nothing when the payments reach the smaller minimum, else at most that minimum. The difference is credited with the item, in `fee_credited`. Several disputes can bear on one fee, so each ending credits the total that is due by then less what the account's other disputes have credited.

- The table holds the payments of a cycle as one sum, so a payment between the due day and the next cycle close counts as if it had been in time. That can only favour the cardholder.
- For the same reason the total can grow between two endings, and the later ending then credits the difference even if its own item had no part in the fee.
- The fee stays on its statement as charged. It still makes a later fee a repeat, and it stays in the year-to-date total, which comment 7(b)(6)-5 permits.

## 7. Where a credit is shown

A credit lowers `posted_balance` at once and is not a payment: it meets no minimum. No field of STATEMENT or LEDGER sums it. The credits of a statement are the `credited` and `fee_credited` of the account's disputes whose `closed_cycle` is its index, which gives the amount of each credit as 1026.7(b)(3) asks. The date of crediting, which the same paragraph asks for, is in no slot: for a lapse it is `resolve_by`, for a verdict the table knows only the cycle. The sums of a STATEMENT slot therefore close only together with the DISPUTE slots (DV2). A credit can leave a negative balance, which is carried as after an overpayment.

## 8. Provisional answers

| Question of the draft | Option taken | What changes here with the other answer |
|---|---|---|
| 1. May the first slice leave the network out? | Yes | New record kinds, bytes 32 to 39 of DISPUTE, positions between issuer and acquirer. The rules here stay |
| 2. Disputes before interest and fees? | Before interest. The late fee is already version 3, so §6 cannot wait | With interest first, `req` and §6 also cover interest, and the version number moves |
| 3. Does silence credit in full? | Yes | `DISP-045` and state 5 change; a lapse would need another ending |
| 4. How much of a minimum may be withheld? | The account owes the minimum of the balance without the item | `DISP-056` becomes `max(0, minimum_due − X − W)`; the examples G18, G21, G22 and G25 to G29 change |
| 5. Dispute before a statement shows the item? | Yes | `DISP-036` becomes a refusal with a code of its own |
| 6. May disputes take APPROVAL byte 51? | Yes | The byte moves into the DISPUTE slot, and then only a disputed item says which statement showed it first; DV10 goes |
| 7. Unauthorized use at any time? | Yes | `DISP-035` goes, and `DISP-034` holds for both reasons |
| 8. One dispute per purchase? | Yes | Code 8 applies only while the other dispute is open or has the same reason; the disputed amounts of one item need a common bound |

## 9. How it meets the other areas

None of these is designed here, and nothing above relies on them.

- **Interest and other fees.** A credit then includes the interest on the item (1026.13(e)(1)); withholding may not cost the grace period of undisputed amounts (comment 13(d)(1)-3); a denied item gets a grace period if the account had one (comment 13(g)(2)-1); payments spare the disputed amount (comment 53-3). Bytes 28 to 31 of DISPUTE are free beside `fee_credited`. The two areas share the word `flags` on STATEMENT; bits 0 and 1 are taken.
- **Life of an approval.** With clearing in parts one approval can post in several cycles, which one byte cannot say; a dispute then has to name the presentment. A reversal or an expiry of an unposted approval does not meet a dispute.
- **Refunds.** None exist. A merchant's refund for an item already credited (comment 13(c)(2)-2) needs a rule when they do.
- **Stand-in.** An approval given by stand-in is an item like any other once posted.
- **A rule added to a running year.** Slack bytes 40 to 47 of DISPUTE are left alone. A version 3 table cannot be resumed as version 4, because `slot_count` differs.
- **Clearing positions.** Every credit is the issuer's loss until an acquirer exists.

## 10. House rules

| Id | Rule | Value |
|---|---|---|
| HR-D1 | Disputes per account in a run | `D`, 8 by default |
| HR-D2 | Kinds of error | 1 and 3 of 1026.13(a) |
| HR-D3 | Disputes per item | one that was opened; the lower slot first within a step |
| HR-D4 | Day of receipt | first day of the window for a claim, last for a verdict |
| HR-D5 | Acknowledgement | electronic, by the step that opens the dispute |
| HR-D6 | Dispute of an item not yet on a statement | accepted |
| HR-D7 | Liability for unauthorized use | none |
| HR-D8 | Minimum while in dispute | the version 3 formula on the balance without what may be withheld |
| HR-D9 | Payments that count when a fee is judged again | all of the cycle |
| HR-D10 | A credited late fee | still counts toward the repeat amount and the year-to-date total |
| HR-D11 | Past-due mark after a credit | stays |

## 11. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Related late fee** | Credited, and withheld while the dispute is open | Leaving it for the area of interest | 1026.13(d)(1) and (e)(1) name related charges, and version 3 has one |
| **How much of the fee is related** | What the due test would not have charged without the credited amount | The whole fee whenever the item was on the statement; the fee only when the test would have passed | The first cancels a fee that undisputed debt would have brought. The second keeps a fee above the minimum it should have been capped by |
| **Payments when a fee is judged again** | The cycle's sum | A field for the payments at the test | The only free bytes on STATEMENT are held for interest |
| **Cap of a fee charged during a dispute** | The reduced minimum | `minimum_due` | The cardholder was required to pay only the reduced one (1026.52(b)(2)(i)(A)) |
| **What a verdict names** | Account and DISPUTE slot | Also the approval | A verdict that disagreed with its claim would need one more outcome and four more bytes |
| **A verdict on reason 1 below the disputed amount** | Credited in part | Always in full | The finding may be that part was authorized. This is the different error of 1026.13(f) |
| **Fields of a refused claim** | Only `state` | Day of receipt as well | A refused claim has no clock |
| **A verdict before its claim** | Kept, applied when the claim is taken in | Dropped | Intake cannot tell order from loss, as with a clearing before its request |
| **Lapse before the cycle close** | On the statement that closes that day | On the next | Most last days are closing days, and the credit is due by then |
| **Specs in files of their own** | A facet `DISP`, and a table of the version 3 lines that change | Editing `rules-specs.md` | Version 3 stays as inspected, and the area can be dropped whole |

## 12. Not modelled

The network's side and any recovery; kinds 2, 4, 5, 6 and 7 of 1026.13(a); claims and defences under 1026.12(c), which also need an attempt to settle with the merchant and have limits of place and amount; withdrawal of a claim; further notices after a denial (1026.13(g)(4)); the letters themselves, which are states in the table; the address for billing-error notices (1026.7(b)(9)).

## 13. Sources

Read at the eCFR in the issue of 2026-12-22. The SHA-256 of 1026.12, 1026.13 and Supplement I equal those of `../card-year-design.md` §8.2.

| Used for | Source |
|---|---|
| Kinds of error | 12 CFR 1026.13(a)(1), (a)(3) |
| 60 days from the first statement | 1026.13(b)(1) |
| Acknowledgement; two complete cycles, at most 90 days | 1026.13(c)(1), (c)(2); comment 13(c)(2)-1 |
| No reversal after the time; credit on failure, with related charges | comment 13(c)(2)-2 |
| Disputed amount as the consumer states it | comment 13(d)-1 |
| Withholding, no delinquency, no restriction, what may still be shown | 1026.13(d)(1) to (d)(4) |
| Undisputed amounts bear no charge for withholding | comments 13(d)(1)-3, 13(g)(1)-1 |
| Credit with related charges; a different error; an explanation | 1026.13(e)(1), (f)(1), (f)(3); comment 13(f)-1.i |
| Time to pay after a denial | 1026.13(g)(3) |
| One error asserted again | 1026.13(h) |
| Unauthorized use | 1026.12(b)(1)(ii); comments 12(b)(2)-1, 12(b)(3)-3 |
| Late fee capped by the required minimum | 1026.52(b)(2)(i)(A) and comment 52(b)(2)(i)-1 |
| Credits on a statement; totals of fees after a credit | 1026.7(b)(3); comment 7(b)(6)-5 |

## 14. Open questions

1. Whether a late fee that was credited in full should still make the next one a repeat.
2. Whether the past-due mark of a statement should be lifted when the credit shows that its smaller minimum was met.
3. Whether the payments at a failed due test deserve a field, so that a later payment no longer counts in §6.
