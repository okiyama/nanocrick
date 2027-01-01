---
parent: rules
prefix: NC-GYM-CARD-RULES-DISP
---

# rules — Disputes (rules version 11)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest-design.md` (rules version 8, interest), `refunds-design.md` (rules version 9, merchant refunds) and `front-of-path-design.md` (rules version 10, how a card was presented)
Specs: `disputes-specs.md` (`NC-GYM-CARD-RULES-DISP`)
Examples: `disputes-examples.md`, and `disputes-refunds-examples.md` for a dispute beside a merchant refund
Decision: `../decisions/disputes.md`

## 1. Context

A cardholder can say that a posting on the account is wrong. Version 11 is version 10 with the issuer's side of that:

- A **claim** names a posted part of an approval, or a payment that nobody credited. A **verdict** of the issuer finds for it, against it, or records that the cardholder has withdrawn it.
- While a dispute is open, the disputed amount stays in the balance, uses up open-to-buy and stands on statements. No due test asks for it, nor for the late fees and the interest that belong to it.
- An issuer that says nothing in time credits the whole amount.
- A credit brings back the amount and every late fee and all interest that it caused.

Version 11 adds two record kinds, one slot kind with a run parameter, and one bit of `STATEMENT.flags`. It takes no byte of APPROVAL, AUTH, LEDGER or STATEMENT, and four of REFUND (§13.1). "Version 11" as a mark means every run with `R >= 11`, as `rules-design.md` §1 says for the other versions.

**Only the issuer's side exists.** Nobody recovers a credit from the merchant or the merchant's bank, so the issuer bears it. Bytes 36 to 39 of the new slot are kept free for a version that does (§13).

**Beside version 10.** A stream without a claim and a verdict gives the same egress, dead letters and slots under both versions, except that the table of version 11 has further slots at its end, all zero (`DISP-007`; E61).

**A version for a whole run.** `slot_count` depends on the version, and a savepoint of one count cannot be resumed with another. So no run changes into version 11 or out of it: `SWITCH-037` refuses the attempt in both directions, and what an operator sees is in `../engine/engine-design.md` §15 (`DISP-008`).

## 2. Terms

| Term | Meaning |
|---|---|
| dispute | what a DISPUTE slot holds once a step has taken its claim in. It is *open*, *ended* or *refused* |
| disputed amount | the claimed amount, but at most what is left of the approval (§5.2) |
| part | one posting of an approval. A purchase that clears in parts has several, each with its own day and its own first statement |
| kept book | what the account would owe if the credited amounts had never been charged, worked out on its cut statements (§7) |
| kept fee, kept interest | the part of a late fee or of the interest of a statement that the kept book has |
| to count | said of a dispute and a statement: the disputed amount need not be paid for that statement (§6.1) |
| set aside | left out of the daily balances on which interest is charged (§8) |

A *credit* in this document is always one that ends a dispute. A payment is *credited* too, as `rules-specs.md` defines; where both meet, the text says "payment".

## 3. What It Takes from Regulation Z

| Paragraph of 12 CFR 1026 | What it says, in short | Where it is |
|---|---|---|
| 13(a)(1) | credit that was not extended to the cardholder or to somebody with authority | `reason` 1 |
| 13(a)(3) and its comments | property or services not accepted, or not delivered as agreed. Quality alone is no billing error | `reason` 3 |
| 13(a)(4) | a payment or other credit that was not credited | `reason` 4 |
| 13(b)(1); comment 13(b)(1)-2 | the notice comes at most 60 days after the first statement with the error; for a credit that is missing, after the statement on which it should have been | §5.3 |
| comment 13(b)-1 | a cardholder may withdraw a notice, and the creditor's duties end | verdict 3 |
| 13(c)(1) | an acknowledgement within 30 days | §5.4 |
| 13(c)(2); comments -1, -2 | an answer within two complete billing cycles, at most 90 days. The rest of the cycle of the receipt comes on top of the two. After that time there is no way back: the creditor has to credit | §5.4, §9 |
| 13(d)(1); comments 13(d)(1)-1 to -3 | the disputed part of a payment, and related charges, may be withheld. It costs neither a fee nor grace on the rest | §6, §8 |
| 13(d)(2) | no report as delinquent for what is withheld | §6.3 |
| 13(d)(4) | the amount may stay on statements and use up the limit, if the statement says that it need not be paid | §10, §11 |
| 13(e)(1) | a creditor that finds an error credits the amount "and related finance or other charges" | §7 |
| 13(f) | no error, or a smaller one: an explanation, and the credit of the part that was wrong | §9 |
| 13(g)(1), (2); comment 13(g)(2)-1 | what is still owed can be charged again, after the time to pay that the account would have had | §8.2 |
| 13(h) | a second notice of substantially the same error creates no new duty | §5.2 |
| 13(i) | an electronic transfer that also draws on credit falls partly under Regulation E | no debit side exists |
| 12(b); comments 12(b)(2)-1, 12(b)(3)-3 | at most $50 of unauthorized use, or nothing if the issuer so decides; free of the time limit of 13(b) | HR-D3, HR-D4 |
| 12(c) | claims and defences against the merchant that hold against the issuer, beside 1026.13 | not modelled, §14 |
| 52(b)(1)(ii); 52(b)(2)(i)(A) | the amounts of late fees, the six cycles in which a second miss costs more, and the cap at the minimum that was missed | §7.3 |
| 54(b)(1) | the limits on interest after grace is lost do not bind an adjustment after a dispute | §7.5 |
| comment 53-3 | a payment goes to undisputed amounts first | §8.3 |
| 7(b)(3), 7(b)(6); comment 7(b)(6)-5 | credits on a statement, and totals of fees and interest that need not be lowered by a refund | §11 |

**What 1026.13(a) also names and the card year does not have.** Each kind of error needs something that no record says:

| Kind | Why it is left out |
|---|---|
| (2), an amount that is not identified as the regulation asks | a statement shows a merchant by number. No text of a description exists that could be wrong |
| (5), an error of arithmetic by the creditor | every statement is computed by the rules under test. An error there is a defect of the program, and the invariants look for it |
| (6), a posting about which the cardholder asks for clarification or evidence | it moves no money by itself. A cardholder who also disputes the amount does so by kind 1 or 3 |
| (7), a statement that was not sent to the last known address | no account has an address |

## 4. Records and Bytes

### 4.1 The parameter `D`

`D` is the number of disputes for which an account has places in a run, refused ones included: `0 ..= 65,535`, 8 by default, `disputes_per_account` in the manifest. The DISPUTE slots stand after every slot of version 10, the REFUND slots among them, so no other slot moves:

`dispute(a, k) = 1 + A × (2 + C + N + F) + a × D + k`, and `slot_count = 1 + A × (2 + C + N + F + D)`.

**No claim is lost in silence.** Three things see to it:

- The manifest states `disputes_most_per_account`, the number of claims of the account that has most of them, and a run whose `D` is smaller is refused before its first record (`DISP-009`). The generator does not write such a stream.
- A record that all the same addresses a place beyond the last is a dead letter and is counted as one (`DISP-018`).
- A claim that is taken in and refused stays in its slot with a state that says why (§5.2).

### 4.2 Records

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 9 | `DISPUTE_CLAIM` | DISPUTE | the claimed amount |
| 10 | `DISPUTE_VERDICT` | DISPUTE | the amount found wrong; with verdicts 2 and 3 any valid amount, which decides nothing |

| Record byte | `DISPUTE_CLAIM` | `DISPUTE_VERDICT` |
|---|---|---|
| 64 to 67 | `account_slot` | `account_slot` |
| 68 to 71 | `approval_slot`; 0 with `reason` 4 | 0 |
| 72 | `reason`: 1 `UNAUTHORIZED`, 3 `NOT_AS_AGREED`, 4 `NOT_CREDITED` | `verdict`: 1 `UPHELD`, 2 `DENIED`, 3 `WITHDRAWN` |
| 73 | `part`, 0 to 31; 0 with `reason` 4 | 0 |
| 74 | `shown_on`, the number of the first statement that shows the posting | 0 |
| 75 | 0 | 0 |
| 76 to 79 | `posted_day`, an epoch day | 0 |
| 80 to 127 | 0 | 0 |

**Why a claim says the day and the statement.** An approval slot has one bit for each part, the sum of all, and the second of the part taken last. It does not say on which day an earlier part was posted or how large it was. A cardholder has that on the statement. The claim carries it, and settlement checks what the table can say about it (§5.1). `reason` is numbered after the paragraphs of 1026.13(a). A withdrawal is a verdict, because it ends a dispute exactly once, like a finding.

A repeated record changes nothing. A second, different one for the same place is told by a bit and otherwise ignored, as the rules treat every other leg. A verdict may arrive before its claim.

### 4.3 The DISPUTE slot

| Bytes | Field | Written by |
|---|---|---|
| 0 | `legs`: bit 0 claim, bit 1 verdict, bit 2 another claim that differs, bit 3 another verdict that differs | intake |
| 1, 2, 3 | `reason`, `verdict`, `part` | intake |
| 4 to 7 | `approval_slot` | intake |
| 8 to 15 | `claim_amount`, `claim_s` | intake |
| 16 to 23 | `verdict_amount`, `verdict_s` | intake |
| 24 to 25 | `posted_on`, days since `START_DAY` | intake |
| 26 | `shown_on` | intake |
| 27 | `marks`: bit 0 `SET_ASIDE` | settlement |
| 28 to 31 | `disputed` | settlement |
| 32 to 33 | `turn`: 1 for the first dispute opened about its money, 2 for the second, and so on | settlement |
| 34 to 35 | `beside`: the `turn` of the dispute about the same money that was open when this one was opened, 0 without one | settlement |
| 36 to 39 | `refunded`: what refunds have used up of `disputed` while the dispute was open (§13.1), 0 without one | settlement |
| 40 to 47 | `interest_credited`, an `i64` | settlement |
| 48 | `state` | settlement |
| 49 | `closed_cycle`, the cycle in which the dispute ended | settlement |
| 50 to 51 | `credited_on`, the day of the credit, or of the withdrawal in state 6, days since `START_DAY` | settlement |
| 52 to 55 | `opened_on`, `resolve_on`, days since `START_DAY` | settlement |
| 56 to 63 | `fee_credited`, `credited` | settlement |

| `state` | Name | The cardholder gets |
|---|---|---|
| 0 | no claim taken in | |
| 1 | `OPEN` | |
| 2 | `CREDITED` | the disputed amount and its charges |
| 3 | `CREDITED_PART` | the amount of the verdict and its charges |
| 4 | `DENIED` | |
| 5 | `LAPSED` | the disputed amount and its charges |
| 6 | `WITHDRAWN` | |
| 7 | `REFUSED_NOT_OPEN`: the account is not open | |
| 8 | `REFUSED_NO_SUCH_POSTING` | |
| 9 | `REFUSED_DUPLICATE`: the same error was claimed before | |
| 10 | `REFUSED_LATE` | |
| 11 | `REFUSED_NOTHING_LEFT` | |

All days are 16 bits wide. A run has at most 3,660 days, and `resolve_on` at most 90 more.

Intake writes bytes 0 to 26 and settlement the rest, so an engine can split them between operators as it does with an APPROVAL slot. `fee_credited` cannot overflow: a run has at most 122 statements, and all of their late fees together are below 2^32 cents, since each is at most 65,535. `turn` cannot overflow either: it counts opened disputes, of which an account has at most `D`, so with the greatest `D` it reaches 65,535, the greatest `u16`, and `beside` is always below the `turn` beside it. The interest credited to an account is at most what was charged to it, which `INTEREST-018` bounds.

## 5. Taking a Claim In

### 5.1 Does the posting exist?

The table can say three things about the named posting, and a claim that fails one of them ends in state 8 (`DISP-048`):

- the bit of the part is set, and the approval has something posted;
- the statement is one that has been cut, or the one that the running cycle will give;
- the day lies between the cut of the statement before and the cut of the statement named, and not after the last day of the step.

It cannot say more. A claim that names 2 January for a posting of 1 January passes when both days lie on one statement. §12 says who can find it.

A claim can be made before a statement shows the posting. 1026.13 speaks of errors on a statement; whoever sees the purchase earlier loses nothing by saying so.

### 5.2 The same error, another error, the common bound

1026.13(h) spares a creditor only a second notice of the same error. So another part of a purchase can be disputed, and the same part for another reason:

- **The same error** is the same part of the same approval for the same reason. With `reason` 4 it is the same day and the same amount. A second claim of it ends in state 9, also when the first was denied. A claim that was withdrawn can be made again.
- **The common bound.** What is *left* of an approval is one figure: what was posted to it, less what has been credited for it, by whatever rule (`DISP-142`). In version 11 refunds and disputes credit a purchase (§13.1). A version that brings a credit from the merchant's bank adds its amounts to this figure and to no other line. The figure is read twice. A claim is about at most what is left less what the open disputes of the approval are about, and one that finds nothing ends in state 11 (`DISP-052`, `DISP-053`). An ending credits at most what is left at that moment (`DISP-143`). So no cent is credited twice, whatever claims arrive (E42).

Two payments of one day and one amount cannot be told apart by what a claim says. If neither was credited, the second claim is refused as the same error (E55).

**Money that is disputed more than once.** A part found not to be unauthorized can still have been delivered broken. A claim that was withdrawn can come back. And a part can be claimed in two pieces for two reasons at one time. Then several disputes are about the same money, and it must come off once wherever they meet. One figure says how much it is (`DISP-141`): **the most that these disputes stood for at one time.** A dispute stands for its whole amount from its opening until it ends, and for what it was credited from then on. A claim that is opened when an earlier one has ended *takes over* what that one was not credited (`DISP-138`). Claims that are open at once add up, because the later one was only let in for what the earlier one had left.

| Claims on a purchase of 160,000 | Stood for at the most |
|---|---|
| 100,000 denied; then 100,000 | 100,000 |
| 60,000 and 60,000 open at once, both ended; then 160,000 | 160,000, of which 120,000 by the first two |
| 60,000 and 60,000 open at once, both ended; then 60,000 | 120,000 |
| 100,000, of which 40,000 credited; then 60,000 | 100,000 |

The figure is asked for in two places, each time with other disputes:

- **On a statement**, with those it withheld for and those credited since (`DISP-071`, `DISP-139`). The later one need not count for the statement. A claim is denied after it was withheld from S0, and a second one, opened after the due day of S0, is upheld: S0 left the amount out for the first and leaves it out for the second now, once (E62, E45, E46, E88).
- **In a sum of daily balances**, for each day, with those that were set aside on it and those that are credited (`DISP-076`). What was set aside on a day was not in the sum, so a credit takes off only what it adds to that. Where the later claim is for more, the rest did bear interest, and comes off (E65, E69).

**What was open when.** Nobody can read from days and times which claims stood together. A step takes in all claims before any verdict (`DISP-042`), so a claim made on the day of a denial still finds that dispute open. One step can hold several days, one day several steps, and a record can name any time. So the slot says it: `turn` counts the disputes about the money in the order in which they were opened, and `beside` names the one that was open then (`DISP-057`, `DISP-153`). All others with a lower `turn` had ended.

**How claims can meet.** For one part two claims can be open at once and no more, one of each reason, since a second one for the same reason is refused while the first stands. For a payment it is one, and `beside` is 0. A claim that is followed by another for its reason was withdrawn. That leaves these ways, and each has an example:

| The claims | Example |
|---|---|
| one after another | E62, E63, E65, E67, E68, E69 |
| on one day, the second after the end of the first | E89 |
| one inside the time of the other | E80 |
| overlapping in part | E81 |
| both open across a due day | E78, E87 |
| one open across two due days, another beside it | E82 |
| one lapses while the other is open | E83 |
| one is withdrawn while the other is open, and made again | E84 |
| one is credited in part while the other is open | E86 |
| one, then two at once | E79 |
| one, then two at once, then one | E91 |
| one, then two of which the later is taken in by the step that ends the earlier, then one | E92 |
| one after another on one day, the second with an earlier time | E93 |
| two at once, then two at once | E85 |
| two at once, then one for less than both | E88 |

### 5.3 Sixty days

A claim of `reason` 3 or 4 is in time when the day of receipt is at most `cut_day + 60`, with the cut of the first statement that shows the part. `cut_day` is the day on which a statement is delivered (HR-15), and the regulation counts from the transmittal. Both ends of the count are days, so the 60th day belongs to the time in full. For the statement cut on 2 January the last day is 2 March 2028, over a leap day, and 3 March 2027 (E34, E60). Each part has its own 60 days (E41).

A claim of `reason` 1 is never late, because 1026.12(b) stands beside 1026.13 and knows no such limit (comment 12(b)(3)-3). That a claim after the 60 days also has the clock and the lapse of 1026.13 is a house rule.

### 5.4 The days of the issuer

- **Thirty days** to acknowledge. The step that opens a dispute is the acknowledgement; no record and no field shows it. In a stream with a TICK at every midnight it comes within a day. In one that lacks TICKs for more than 30 days it comes too late, and no check of the table can tell.
- **Two complete billing cycles, at most 90 days** to answer. The day of receipt lies in a cycle; the rest of that cycle is followed by two whole ones, and the last day is the cycle day that ends the second, or the 90th day after the receipt if that comes first. The day is stored as `resolve_on` when the dispute is opened. It is in time in full.

| Cycle day 1, received on | Its cycle ends | Two more | 90th day | `resolve_on` |
|---|---|---|---|---|
| 1 January 2028 | 1 January | 1 March | 31 March | 1 March, the 60th day |
| 2 January 2028 | 1 February | 1 April | 1 April | 1 April, both |
| 5 January 2028 | 1 February | 1 April | 4 April | 1 April |
| 2 July 2028 | 1 August | 1 October | 30 September | 30 September, the 90 days |
| 2 January 2027 | 1 February | 1 April | 2 April | 1 April, the 89th day |

### 5.5 Which day a record has

A record of a dispute takes effect at the next step, and its day is that of its own timestamp, moved into the days of that step where it lies outside. With a TICK at every midnight that is the day before the TICK. **With missing TICKs it stays the right day**: a verdict of the last day that a step finds two days later is in time, and one of the day after is not (E37, E38). A timestamp outside the window is a record out of place. It is moved to the nearest day of the window, so nobody gains time by a wrong timestamp beyond the length of the step.

Payments differ: every payment of a window counts as in time on each day that the step closes (`rules-design.md` §5.6). A payment may be early only in the account holder's favour. A verdict that was moved to the first day of a long window would favour the issuer, and one moved to the last would credit an amount that the issuer had denied in time.

## 6. What a Statement Asks For While Money Is in Dispute

### 6.1 Which disputes count

A dispute counts for a statement when the statement shows the disputed amount, the notice came by the statement's due day, and the dispute had not ended when the statement was cut (`DISP-070`). It goes on counting for that statement when it ends later. A cardholder who withholds an amount in good faith on the 10th is not late because of a denial on the 20th: the amount is asked for by the next statement, whose due day is at least 21 days after its cut. That is more than the 10 days of 1026.13(g)(3) and the same time to pay as for any other amount.

A claim after the due day comes too late for that statement. The amount was due, and the due test stands until a credit judges it again.

### 6.2 What comes off

Two tests are made at a due day, and both leave the same things out:

- the disputed amount;
- the late fee for an earlier statement that asked for the disputed amount before the notice, in full (HR-D9);
- of a later late fee, what lies above the first-time amount: only the withheld one may have made it a repeat (`DISP-082`);
- of the interest, what the disputed amount and the withheld charges put into the sum (`DISP-083`).

What a statement leaves out for one purchase, charges aside, is one named amount (`DISP-139`). Another rule that takes money for the same purchase off a due test reads that amount and nothing behind it.

What remains is the balance that is asked for. The minimum payment is worked out from it by the ordinary formula, not as a share of the printed minimum (`DISP-087`). The full-balance test compares payments with all of it (`DISP-086`). A bill of $300 with $2 in dispute keeps its grace by a payment of $298 and loses it by one of $297.99 (E24, E25); this is the example of comment 13(d)(1)-3.

A payment in dispute (`reason` 4) works on the other side: the statement asks for the same, and the claimed amount counts as paid while the dispute is open (`DISP-085`, E52). A claim of 60,000 against a statement of 50,000 leaves nothing to be paid.

### 6.3 No mark, no fee

A test that is met leaves no past-due mark and brings no late fee. So withholding never costs one, whatever the verdict turns out to be. The late fee of a test that fails is capped by the minimum that was asked for, not by the printed one (`DISP-100`).

A past-due mark that was set before a credit stays, also when the credit shows that the smaller minimum was met (HR-D12). It says that the test of its day failed. The mark can stand beside a balance of 0. Nothing in the card year reports a delinquency to anybody, which is what 1026.13(d)(2) forbids. **The mark must not reach a report before a rule corrects it**: a version that reports from it judges it again with the credit first.

## 7. What Comes Back with a Credit

1026.13(e)(1) asks for the disputed amount and the charges related to it. A charge is related when it would not have been made without the amount. That needs one rule and not one for each charge: **the kept book**, the statements of the account judged again as if the credited amounts had never been charged. A credit is what the account owes less what it owes in the kept book.

### 7.1 The recursion

A late fee stands in the next balance, raises the next minimum, bears interest, and makes the next fee a repeat. Interest does the same but the last. So one rule judges them all (`DISP-144`):

**The cut statements are judged again in ascending order, each once, from the first of which the credited amount changes what it asks for to the last. Each is judged by what it asks for without that amount, or with a payment that was not credited counted as paid, and without what has come back before it, against all payments up to the next cut, those made after its due day included. The late fee for missing it falls to what is still due for it, and grace that was lost comes back where the payments now suffice. Then the running cycle is set right, and with that the judging ends.**

**Where it begins.** With the first statement that shows the amount; for a payment that was not credited, with the one before that. The payment is missing from the balance of the next statement, but it was the due test of the one before that found too little paid. 50,000 are bought on 1 January and paid on 20 January, and the payment is lost. S0 brings a late fee and S1 interest. The payment would have stood on S1, so the claim names S1; the credit is judged from S0 on, and both charges come back (E90).

For one statement that is four steps:

1. **What it asks for.** Its balance, less the credited amounts on it and the refunds that came off it, less what has come back of the earlier fees and the earlier interest (`DISP-084`).
2. **The fee for missing it.** The minimum of this balance is compared with the payments of its cycle. If it is met, the fee goes. If not, the least of the fee charged, the new minimum and the amount for a first or a repeated miss is kept (`DISP-089`).
3. **Grace.** The same with the whole balance (`DISP-077`).
4. **The interest of the next cycle.** What the removed amounts had put into its sum is taken out, and the interest is worked out from the new sum (`DISP-078`, `DISP-080`).

**Where it ends.** After the last cut statement the late fee charged in the running cycle has been judged as the fee for missing that statement, the marks of grace follow the kept book, and the sum of the days so far loses what the removed amounts put in (`DISP-091`, `DISP-092`). From there on the rules of interest go on as if the credit had always been there, so nothing is left to settle later. A payment credited later in the same cycle is the one exception: it can still meet a smaller minimum, and the step that credits it judges again (`DISP-093`, E12).

**Another correction uses the same rule.** Disputes are the only thing in version 11 that corrects a cut statement. A version that brings a second one, a missing statement or a payment that was never entered, puts its amount and the cycle of its credit in the places that `DISP-145` names, and the rule stays as it is. A payment that stood in a balance from a wrong day on is not such a case: the balance has it already, and it would count twice.

**A test is judged again only where the credit lowers what it asked for.** Where the minimum stays the same, the fee would have been charged all the same, and stays (E10). This holds against a payment that came after the due day too: it can undo a fee only together with a credit.

**What the recursion never does** (`DISP-095`, `DISP-068`):

- it raises no fee and no interest, and charges none that was not charged;
- it changes no byte of a cut statement; the credit shows on the next one;
- it clears no past-due mark;
- it does not touch the totals of payments and purchases of the running cycle;
- it does not reopen another dispute: an ended dispute keeps its credit, and what it gave is no longer there to be given again.

### 7.2 Several credits

Each ending is complete before the next begins, and each gives what the kept book has lost by it. The sum over an account's disputes is therefore always the charges made less the charges kept, whatever the order (`DISP-127`, `DISP-128`). How the sum is divided among disputes that share a fee does depend on the order: E13 and E14 have the same three records and the same total.

A value of the kept book is always taken at a level, "with the credits up to this cycle". The statement that asked for a payment in March is judged with the credits of its time, and judged again with those of April. Without levels, a credit of April would be measured against an amount that a credit of March had already lowered.

### 7.3 Late fees

- **Payments of the whole cycle count**, those after the due day included, up to the cut of the next statement (HR-D8). The table keeps one total for a cycle, and a payment that came late is money that the account holder did pay. It is in the cardholder's favour and touches only statements that a credit has lowered.
- **A fee that has come back in full does not make a later one a repeat** (HR-D10). Comment 52(b)(1)(ii)-1.i would let an issuer count it.
- **The cap follows.** 1026.52(b)(2)(i)(A) caps a late fee at the minimum that was missed. The kept fee is capped by the smaller minimum (E8).

Example E3 shows three fees of an account that never paid: 2,500, 3,525 and 4,100 come back with 100,000, and nothing is owed. In E4 the account had 600,000 of other purchases on the same statement. Every fee would have been charged without the disputed amount as well, and none comes back.

### 7.4 The interest on one amount, without a tolerance

Interest is worked out from one sum of the daily balances of a cycle. A sum can be taken apart exactly: an amount that stood in it on `n` days put in `amount × n` cent-days. The days are known, because the claim names the posting day and the slot the day of the credit. So the interest that comes back is no estimate and no share. It is a difference of two results of one formula, each truncated once:

`interest(sum) − interest(sum − amount × days)`.

Three worked cases, at 73%, where 500 cent-days cost a cent:

| Case | The sum charged | What comes out | The sum kept | Credited |
|---|---|---|---|---|
| E20: 100,000 in dispute, the other 50,000 paid in time | `100,000 × 31 = 3,100,000`, 6,200 | grace comes back, so all of it | 0 | 6,200 |
| E21: the same, but only 40,000 of the 50,000 paid | `110,000 × 31 = 3,410,000`, 6,820 | `100,000 × 31` | `10,000 × 31 = 310,000`, 620 | 6,200 |
| E26: 100,000 alone, a late fee of 2,500 | `100,000 × 23 + 102,500 × 8 = 3,120,000`, 6,240 | `100,000 × 31 + 2,500 × 8` | 0 | 6,240 |

Because each result is truncated by itself, the credit can be a cent more or less than the interest on the amount alone: 1,000 cent-days cost 2 cents and 999 cost 1. No remainder is kept, and none is needed, since both results are what `INTEREST-041` gives for their sum.

**Where it is not what a year without the purchase would have cost.** The kept book rests on what the table holds: one sum for a cycle, one total of its payments. Six things follow. Each is in the cardholder's favour:

1. **Days in credit.** Without the purchase the account would have been in credit on some days. A daily balance below 0 counts as 0 in a real cycle; in a sum, the negative day takes something off the others.
2. **Payments after the due day** count when a statement is judged again (§7.3).
3. **A cycle that began charged and need not have.** When grace at its start comes back and is lost at its due day all the same, the days before each payment are not in the table. Every payment of the cycle is taken as made on the due day (`DISP-079`).
4. **A running cycle that turns free before its due day** begins again with a sum of 0. If grace is lost on the due day after all, the days of purchases made in between are not charged.
5. **What a statement did not ask for while a claim was open** may have let a test pass or made a late fee smaller. If the dispute is then credited, the smaller fee stays, and nothing is charged for a test that would have failed without the purchase.
6. **A fee that would have been higher** stays as it was charged. This can happen only where the amount for a repeat is below the one for a first miss.

**The bound.** Where the amount for a repeat is not below the one for a first miss, the account never owes more than in a year without the purchase. With a smaller amount for a repeat it can: a small fee that only the year without the purchase has makes a later miss a repeat there, and cheaper. The account never owes less by more than the late fees and the interest that such a year would have charged from the statement that shows the purchase on: purchases and payments are the same in both, and no kept charge is below 0. All of this holds for claims that together name no more than the part they are about (`DISP-112`), and for one claim as for several, one after another or at once. Where a part of a purchase is credited, the year to compare with is the one in which only the rest was bought; the account can owe less than that by the interest on the rest for as long as it was set aside. On the streams of the models no other reason was found (`gym/card-year/third-model/disputes/disputes_check.py twins`, which leaves every claim on the purchase in the stream).

**What the second reason costs.** At 24.99%, 100,000 and 50,000 are bought on 1 January, and nothing is paid until 30 January, six days after the due day, when the 50,000 come. S1 charges `150,000 × 23 + 152,500 × 5 + 102,500 × 3 = 4,520,000` cent-days, 3,094 cents. Then the 100,000 is claimed, and the claim is upheld. The 50,000 meet what S0 asks for now, so all 3,094 come back, and only the late fee of 2,500 stays. Without the disputed purchase the same late payment would have cost `50,000 × 23 + 52,500 × 5 + 2,500 × 3 = 1,420,000` cent-days, 972 cents, beside the same fee. So somebody who pays late gains from having had a dispute. To count only payments up to the due day would end that. It needs a second total on each statement, for which there is no room.

1026.54(b)(1) leaves an issuer free in an adjustment after a dispute, so none of the six breaks a limit on interest.

### 7.5 The running cycle

| Mark of grace before and after the credit | What happens to the sum so far |
|---|---|
| charged, still charged | the credited amount, fees and interest leave it with their days (`DISP-092`) |
| charged, then free | it is 0, and the cycle goes on with new purchases only |
| free, still free | a purchase of this very cycle leaves it with its days (E32); it is dropped at the close, but it has to be right in case grace is lost |
| free, then charged | cannot happen: a credit never takes grace away |

The credit counts from the days that the step closes. In a step after a missing TICK it counts on all of them, as a payment does.

## 8. Interest While a Dispute Is Open

### 8.1 Who is charged

Whether the disputed amount bears interest while the claim is open depends on the state of the account on the day of the notice:

- **The account had grace.** The amount is *set aside*: no daily balance contains it from the day of the notice on. This holds also when grace is lost later because the undisputed rest was not paid. Without the dispute the cardholder could have paid everything and would owe no interest on it.
- **The account had none.** The amount was already bearing interest and goes on doing so. 1026.13(d)(1) lets the cardholder withhold these charges but does not stop them, and a credit gives them back.

### 8.2 After a denial

Comment 13(g)(2)-1 gives the account time to pay without interest if it had that time when the notice was sent. The next statement asks for the denied amount, so the amount stays set aside until that statement's due day has passed (`DISP-096`). If the account pays the statement in full, no interest was charged on it at any time (E22). If not, the days after the due day are charged and the days before it are not (E23). This departs from what an undisputed balance gets, which `interest-design.md` charges the unpaid part from the cut when grace is lost, and it does so for this amount alone.

For an account without grace at the notice nothing changes (E27). The same rule holds for the rest of an amount of which a part was found wrong (E28).

A withdrawal ends the setting aside at once, on the day of its own timestamp, which the slot keeps as `verdict_s` (`DISP-140`). So a step that closes several days at once charges the days from the withdrawal on and not those before it, and a later credit for the same money finds the same days. The claim still counts for a statement that was open when it was made (§6.1), so nobody is late because of a withdrawal (E29, E30).

### 8.3 Payments go to the undisputed part first

The account has one balance and one rate, so no payment is marked with what it repays. Two rules have the effect of comment 53-3: a due test compares payments with the undisputed rest alone, and the daily balance is what is owed less what is set aside, so a payment lowers the part that bears interest until nothing is left of it. Only then does it lower the disputed part. A payment above the undisputed rest is no withdrawal of the claim.

## 9. Endings

- **In time** is decided by the day of the verdict (§5.5). A verdict in time ends the dispute at the step that takes it in, before that step closes any day.
- **For the cardholder.** The credit is the amount of the verdict, at most the disputed amount, and at most what is left of the purchase at that moment (`DISP-143`). The state says what the issuer found, also when less than that is left to credit.
- **Against, or withdrawn.** Nothing is credited. A later version can give such an ending a credit, or an upheld one more than its verdict, at most the disputed amount and what is left (`DISP-061`, `DISP-062`).
- **Silence.** When `resolve_on` closes on an open dispute, the disputed amount is credited, as far as it is left, after the due tests of that day. Comment 13(c)(2)-2 makes a creditor credit that did not comply in time, and takes away the way back. A verdict that comes later is kept in the slot and changes nothing (E36).
- **An ending is final.** Only two fields of an ended dispute can still change, the two credited charges, when a payment of the same cycle meets a smaller minimum (`DISP-069`).

A credit can leave the account in credit, when the amount had been paid already (E33). It stays there like any other credit balance (`rules-design.md`).

`credited_on` of a credit is the day of a lapse, and otherwise the last day of the step. It is the first day whose balance is without the amount in a stream with a TICK at every midnight. The interest that comes back needs it only through the running sum; a later version that joins a credit with days of its own reads it.

A withdrawal has no credit, and the same field keeps its day: that of the verdict, inside the step that takes it in (`DISP-154`). The amount was out of the balance on every closed day before that. The second in the record does not say so: a record can come weeks after the day that it names (E94).

## 10. The Close of a Cycle

- `new_balance`, `purchases` and `late_fee` of a statement contain what is in dispute, as 1026.13(d)(4) allows.
- `minimum_due` is printed for the whole balance, less nothing for the disputed part. Bit 2 of `flags`, `IN_DISPUTE`, says that part of it need not be paid (`DISP-105`). Only the late fee in it is that of the kept book: a fee that has come back is not asked for (`DISP-104`).
- The credits of a cycle are in `new_balance` and in no other field.

The bit is set when a dispute of the account is open at the close. A dispute that is opened between the close and the due day counts for the statement without a bit on it.

## 11. The Statement as Text

A program that shows a statement as text says two things more than version 10 asks:

- with `IN_DISPUTE`, that amounts are in dispute and that they and the charges related to them need not be paid meanwhile (1026.13(d)(4), `DISP-107`);
- the credits of the period: the amount by which the balance is lower than its parts say (`DISP-108`). 1026.7(b)(3) also asks for the date of each credit; the DISPUTE slots have it for as long as they are at hand.

The totals for the year to date stay as charged, as comment 7(b)(6)-5 allows (`DISP-109`). No text claims more of 1026.13 than §3 lists (`DISP-110`).

## 12. Invariants

V1 to V30, VL1 to VL5, VS1 to VS6, VP1 to VP8, VI1 to VI6, VR1 to VR8 and VF1 to VF4 hold in version 11, these of them in another form:

| Id | In version 11 |
|---|---|
| V2, V3, V4 | the credits of disputes are taken off the balance, and what a refund gave back of one is added (`DISP-113`) |
| V13 | bit 2 of `flags` and bytes 28 to 31 of a REFUND slot have a meaning |
| V19 | the fee in the minimum is the kept fee |
| V20, V24, V25 | the mark and the fee are those of the smaller minimum, after refunds and disputes |
| VR1 | a `debit` stands only on a credited refund that names an approval, is no more than the refund less its new part, and all that name one approval are together no more than its disputes credited (`DISP-164`) |
| VI2, VI3 | grace follows the kept book; a past-due mark without a mark of grace stands only in a cycle with a credit |
| VI5 | the recount leaves out what is set aside, and takes a credit off from the next cycle on; in the cycle of a credit it is an upper bound |
| VI6 | grace may come back within a cycle when a dispute is credited in it |

Eleven are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| DV1 | one table | every barrier | each DISPUTE slot is one that the rules can leave: fields, states and legs fit together |
| DV2 | one table | every barrier | the days fit: `resolve_on` follows from `opened_on`, no open dispute is past it, a lapse has its day, the posting lies on its statement, the claim was in time |
| DV3 | one table | every barrier | no approval has more in dispute or credited than was posted; no error stands twice; the disputes about one money are numbered from 1 on, and one that was opened beside another has another reason |
| DV4 | one table | every barrier | the late fees credited up to any cycle are the fees charged less those that the kept book keeps |
| DV5 | one table | every barrier | the same for interest |
| DV6 | one table | every barrier | `IN_DISPUTE` stands where a dispute was open at the close |
| DV7 | one table and the ingress before the barrier | every barrier | a slot holds what its records say, and its days and its ending follow from them |
| DV8 | two tables | every pair of barriers | an ended dispute does not change, but for §9, and no claim or verdict disappears |
| DV9 | one table | clean barriers | nothing waits: no claim that is not taken in, no open dispute with a verdict |
| DV10 | the table one step earlier, and the ingress | every barrier with one effective TICK since the one before | an amount is set aside exactly when the account had grace before the step that opened its dispute |
| DV11 | the table one step earlier, and the ingress | as DV10 | a claim was opened or refused as the claim, the statements and the earlier disputes say, with their `turn` and `beside`. Whether the account was open and the part there is read from the records before the TICK |

DV10 and DV11 look at a decision with the table on which it was made. One table alone does not show it any more: `grace` moves on, and a dispute that has ended no longer says what it was when a claim met it. The later table can also show too much: an account is opened, or a part arrives, after the TICK that refused a claim for want of it and before the CHECKPOINT (E95, E96). The earlier table shows too little: an account opened after it and before the TICK is open for the claim. So DV11 takes both from the ingress, which it has, and a claim that is refused in either way is right or wrong without a gap.

DV4 and DV5 repeat the arithmetic of §7 on the table alone and need no history. A checker that shares this arithmetic with the program under test would share its faults, so it has to be written apart from it. The two models of `gym/card-year/third-model/disputes/` were written in two ways; their invariants use the arithmetic of the first. Two programs that follow one wrong line agree, and so do these invariants. What does not follow the lines is a comparison of accounts, and `disputes_check.py` makes two. `twins` sets an account beside one that never bought what was credited in the end, or bought only the rest (§7.4). `idle` takes a claim out of its stream that kept nothing out of a balance and ended without a credit: up to the first due day it counts for, no slot but its own may change, `IN_DISPUTE` aside. Both run over claims that meet in every way that §5.2 lists, the same number of streams for each: a fault in the figure of §5.2 shows only where two claims were open at once or a third came after them.

**A restart.** All that a dispute carries is in its slot, and the kept book is worked out from the slots each time. Nothing beside the table is needed (`DISP-106`, E56).

### 12.1 What No Check Can See

- **Whether there was an error.** The verdict says so.
- **Whether the claim names the right day, statement and amount.** One table has the part's bit, the total of the approval and the second of its last part. For an approval of one part that is enough: the claimed amount can be compared with `posted` and the day with `clearing_s`. No rule refuses such a claim and no invariant reports it, since nothing goes wrong but the days of the interest that comes back. For an approval of several parts the table cannot say. A claim above the amount of its part is bounded by what is left of the approval when it is taken in, but what is *held* has no such bound of its own. Parts of 60,000 and 40,000 stand beside a purchase of 50,000. A claim of 100,000 on the first part is denied, and one of 40,000 on the second is opened, both before the due day of S0. Then 140,000 are held of 100,000 that were posted, and S0 asks for 10,000 and not for 50,000. Two claims for two errors of one part, open at once, can hold more than the part: of 60,000 each on the first part they hold 100,000, and S0 asks for 50,000 and not for 90,000. With the ingress at hand all of it can be found; `DISP-112` asks it of a well-formed stream.
- **Whether the acknowledgement came in 30 days** (§5.4).
- **Whether a timestamp is true.** A verdict that is late and carries the second of the day before is in time.
- **That the issuer's liability of $0 for unauthorized use was applied.** No limit is computed that could be wrong (HR-D3).
- **Which cents a payment repaid** (§8.3).
- **A sum that is too low in the cycle of a credit.** The recount of VI5 knows the daily balances of the kept book only from the next cycle on. Within the cycle DV4, DV5 and the marks are exact and the running sum is bounded from above. The comparison with a second program finds it at once, and so does E21.

These wrong programs leave tables that satisfy every invariant, on every stream on which that was checked (at most six for each):

| Wrong program | Shown by |
|---|---|
| The running sum keeps the days of the credited amount | E1, E2, E3 |
| The days that come back leave out the unpaid part | E72 |
| What a payment brings back goes to the last credited dispute | E73 |

Each of them is shown by an example. A comparison with a program that was written independently shows them all on streams; the invariants do not replace it.

## 13. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, due day, late fee | Both due tests ask for less while money is in dispute (§6); a payment after a credit judges again (§7.1) |
| Life of an approval | Only posted parts can be disputed. An open approval can go on, and a later part is a posting of its own |
| Reversal and clearing in parts | A claim names a part. A reversal lowers a hold and posts nothing, so it changes nothing about a dispute |
| Request limit | None. A credit raises open-to-buy at the end of the step |
| Interest | §7.4, §8 |
| Merchant refunds | §13.1. A refund that nobody posted is claimed with `reason` 4 |
| Presentation | None. A claim names a purchase, however its card was presented; the forged and the proven one can both be disputed |
| A change of version inside a run | None to or from version 11 (§1) |

### 13.1 A Refund of a Disputed Purchase

A refund is the merchant's money, a credit after a dispute the issuer's. Both can concern one purchase, and the same money must come off once. Ten rules join them, T1 to T10 in `disputes-refunds-examples.md`. The first seven have a paragraph each here; T8 stands in the fifth, T9 in the first and T10 in the last.

1. **One figure (T1).** What is left of an approval is what was posted, less what its refunds take off, less what its ended disputes credited (`DISP-142`, `REFUND-083`). A claim is about at most that, less what its open disputes can still credit. A claim after a refund in full ends in state 11 (RD4).
2. **The refund first (T2).** The old part of a refund comes off what a statement asks for. For the disputes about the same purchase no more comes off beside it than what the statement still charges for the purchase (`DISP-139`, `DISP-161`, `DISP-162`). Of 150,000 with a purchase of 100,000 in dispute that came back in full, 50,000 stay due, and not nothing (RD1). Where both have room, both come off: a refund may be for another fault than the dispute, and what is in dispute need not be paid (RD3).
3. **The credit (T3).** A dispute that ends credits at most what the first figure leaves at that moment (`DISP-143`), down to 0, and at most what the refunds have left of its own amount (T7).
4. **The charges (T4).** The kept book leaves out the whole amount that was *found wrong*, also the part that the merchant returned meanwhile (`DISP-160`): 1026.13(e)(1) asks for the charges on the disputed amount, whoever returned it. No byte is needed for it, since the state, `disputed` and `verdict_amount` say it. So a dispute can credit 0 and still give back a late fee and interest (RD6, RD10).
5. **A purchase of the running cycle (T5).** The sum of a cycle that is free of interest so far takes a new purchase off once, for the refund first and for the dispute only as far as something remains (`DISP-163`, `DISP-165`; RD7). Of a purchase with money on a statement and in the running cycle a refund takes first what nobody disputes, the older money before the newer, and then what is in dispute (RD14). Otherwise new money that the balance no longer has would go on bearing interest.
6. **A refund after the credit (T6)** counts in full, as every refund does. The step that credits it takes back what refunds and credits together are above the posting, at most the credits that still stand, and writes that amount into `REFUND.debit` (`DISP-155` to `DISP-159`; RD5, RD9). It is the first figure read in the other order: otherwise the cardholder's money would depend on which came first. The DISPUTE slot does not change, and fees and interest that came back stay with the cardholder. Comment 13(c)(2)-2 lets a creditor take its credit back when the merchant has credited the same error; that the step does it by itself is HR-D15.
7. **The refund that came first (T7).** A refund that leaves less of the purchase than an open dispute is about has returned a part of what is in dispute. The step that credits it writes that part into `refunded` (`DISP-167`), and the dispute can credit no more than the rest (`DISP-143`), also when a later part has been posted meanwhile. So the day of the verdict does not matter: of 100,000 disputed and refunded, and a later part of 100,000 that nobody disputes, the later part stays owed whether the verdict comes before or after it (RD12). From the refund on, what was returned is no longer set aside either (`DISP-168`): the later part is asked for and bears interest as every purchase does. The days before the refund, and the statements that it came too late for, keep the whole amount (T4). Of two refunds each counts from its own day: `refunded` is one figure, so a day takes off it what the refunds that had not come yet take off (T10, RD17).

A step credits the payments first, then the refunds in ascending number, then takes in the claims and then the verdicts (`DISP-042`). A refund and a verdict of one step give the same balance in either order. Which of `credited` and `debit` holds the amount depends on it.

What a refund does to a due test that was already made stays as `refunds-design.md` §7.4 has it, also when a later credit judges the statement again: a refund that came after the test (`AFTER_TEST`) is not put in its place (`DISP-161`).

**What the table cannot say.** What a statement still charges for a purchase is known from the table as long as at most one later cycle has posted to it: `last_cycle_posted` is that cycle's amount (`refunds-design.md` §5.2). For a purchase that clears in parts over three cycles or more the figure for an older statement is too high by the parts of the cycles between, and a credit given after the last part can then bring back more than its charges, in the cardholder's favour. A day is right in the same bounds (`DISP-163`). The invariants that read the kept book are not judged for such an account (`DISP-166`).

One further effect stays, in the cardholder's favour too. T7 looks at each dispute by itself. With 60,000 and 40,000 of one part of 100,000 in two open disputes, a refund of 30,000 lowers neither, since each is still covered by the 70,000 that are left. Both upheld before a later part, they credit 60,000 and 10,000. After a later part of 30,000 or more they credit 60,000 and 40,000, and set as much aside, also for the days of the same cycle before that part, since `posted` has no days (`DISP-163`).

An unnamed refund meets no dispute. It comes off a statement as before, and nothing of it is a `debit`.

### 13.2 What Later Areas Need

Nothing of it is written here.

- **The network's side** recovers a credit from the merchant's bank. A credit is given back by nothing in this version. What a rule book for that side needs from this one:

  | Need | In version 11 |
  |---|---|
  | An ending credits at most what is left of the purchase at that moment, by verdict and by lapse | Given (`DISP-143`), where that side's own credits become a further term (`DISP-142`). An exchange with the merchant's bank counts by what it has credited, not by what it asks for |
  | A claim is taken whether or not the purchase is being recovered | Given. With nothing left the claim is refused with state 11 |
  | The credit for the purchase stands apart from its charges, and its day is stored | Given: `credited`, `fee_credited`, `interest_credited`, and `credited_on` |
  | No later rule lowers a credit; the credit of charges stays | Given. An ended dispute changes in one way only: its credit of charges may grow (§9) |
  | What an open dispute takes off a due test can be read for each purchase | Given: `DISP-139` with only the disputes about the purchase, at the level of the test and at every later one. It is worked out, no field has it |

  Bits 1 to 7 of `marks` are free for it, and no whole byte: the day of a credit is in `credited_on`.
- **A statement that is corrected** could count as met after a credit. The past-due mark is where it would show (§6.3).
- **A second rate** needs the rate of the disputed amount in the kept book and the order of comment 53-3 written out: undisputed amounts first, then by rate.
- **Returned payments** (rules version 15). A dispute that ends after the return is judged without the payment (`PAY-188`, `PAY-189`). A payment that comes back after a credit was in the total that judged the statements again. The cycle total it is taken from has to be the one it was in, and the kept book has to be worked out anew; what that changes is open (`payments-design.md` §19).

## 14. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-D1 | Places for disputes of an account in a run | `D`, 8 by default |
| HR-D2 | Kinds of error | 1, 3 and 4 of 1026.13(a) |
| HR-D3 | The cardholder's share of unauthorized use | 0. 1026.12(b)(1)(ii) allows up to $50 |
| HR-D4 | Time to claim unauthorized use | none; with the clock and the lapse of 1026.13 |
| HR-D5 | Acknowledgement | by the step that opens the dispute |
| HR-D6 | The day of a claim or a verdict | that of its timestamp, inside the days of its step |
| HR-D7 | Silence | the whole disputed amount and its charges |
| HR-D8 | Payments when a statement is judged again | all of the cycle |
| HR-D9 | An earlier late fee related to a disputed amount | withheld in full; a later one down to the first-time amount |
| HR-D10 | A fee that came back in full | counts for no repeat |
| HR-D11 | Interest on a disputed amount | none from the notice on if the account had grace then, and after a denial until the due day of the next statement |
| HR-D12 | Past-due mark after a credit | stays |
| HR-D13 | The same payment not credited | the same day and amount |
| HR-D14 | A withdrawal | ends the claim; the same error can be claimed again |
| HR-D15 | A refund after a credit | the step that credits the refund takes back what is above the posting, without an order of the issuer |

**Claims and defences against the merchant (1026.12(c)) are left out for good.** A cardholder may hold against the issuer what holds against the merchant, if the purchase was above $50, was made in the home state or within 100 miles, and the cardholder first tried to settle with the merchant. No account has a place, no merchant has one, and no record tells of a conversation between them. A stream could only assert the outcome, and that is what a claim of `reason` 3 with its verdict already does.

## 15. Sources

Regulation Z was opened at the eCFR's versioner service in the issue of 2026-12-22; the hashes of the files are in `../card-year-design.md` §8.2.

| Used for | Source | Grade |
|---|---|---|
| Kinds of error, notice, clocks, withholding, credit, denial, repeated notice | 1026.13(a) to (i) and its comments | opened and verified |
| Unauthorized use; claims and defences against a merchant | 1026.12(b), (c) and their comments | opened and verified |
| Late fees judged again | 1026.52(b)(1)(ii), (2)(i)(A); comment 52(b)(1)(ii)-1 | opened and verified |
| Order of payments in a dispute | comment 53-3 | opened and verified |
| Interest after an adjustment | 1026.54(a), (b)(1) | opened and verified |
| Credits and totals on a statement | 1026.7(b)(3), (6); comment 7(b)(6)-5 | opened and verified |

### 15.1 Where the card year departs from the source

| The regulation | What the card year does | Rule |
|---|---|---|
| 13(a)(2), (5), (6), (7) | not modelled (§3) | HR-D2 |
| 13(b): a notice in writing, with a name and a reason | a record | `DISP-012` |
| 13(b)(1): within 60 days of the transmittal, for every kind | unauthorized use has no limit | HR-D4 |
| 13(c)(1): a written acknowledgement | the step that opens the dispute | HR-D5 |
| 13(d)(3): no acceleration, no closing because of a dispute | no account is closed at all | — |
| 13(e)(2), 13(f)(1): a notice of the correction, an explanation, copies of evidence | none; the state of the slot is the answer | — |
| 13(g)(1): a written notice of what is owed and when | the next statement | §6.1 |
| 13(g)(4): a report as delinquent has to say that the amount is disputed | nothing is reported | HR-D12 |
| 13(h): substantially the same error | the same part and reason, exactly | `DISP-049` |
| 12(b)(1)(ii): a cardholder can be liable up to $50 | never | HR-D3 |
| 12(c) | left out (§14) | — |
| 7(b)(3): the date of a credit on the statement | in the DISPUTE slot | `DISP-108` |

## 16. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/disputes.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **How charges come back** | The kept book: all cut statements judged again, in order | A rule for fees and another for interest; the fee of the first statement only; a share by the size of the amount | A fee bears interest and interest raises a minimum, so two rules would need each other. A share gives back too little to an account that would have owed nothing |
| **Where the recursion ends** | At the last cut statement, then the running cycle is set right | At the statement that shows the posting; when a statement comes out unchanged | The second leaves later charges standing; the third stops too early, since a fee can be equal while a later one is not |
| **When a test is judged again** | Only when the credit lowers what it asked for | Always | Otherwise any credit would forgive the late payments of the whole year |
| **Payments of the cycle** | All, also after the due day | Those up to the due day | The table has one total. A second one would need four bytes of STATEMENT, which has none. The price is in §7.4 |
| **Removing an amount from a sum** | `amount × days`, clipped at 0 for the whole sum | A daily recount from the ingress; no correction of days | Settlement has no ingress. The clip costs the issuer days on which the account would have been in credit |
| **Days of the claim's posting** | Named by the claim, checked against the statement | Stored for each part | A purchase has up to 32 parts, and an APPROVAL slot has no room for their days |
| **What a statement asks for** | Worked out at the due day from the slots | A field on STATEMENT, written at the close | A claim between the close and the due day changes it, and STATEMENT is full |
| **Printed minimum** | For the whole balance, with a bit | The smaller one | Comment 13(d)(4) allows it with the words beside it, and a claim after the close cannot change a printed amount |
| **A dispute that ends between the cut and the due day** | Counts for the statement to its due day | Ends at once | The amount would be due within days, which 13(g)(2) forbids |
| **The day of a verdict** | That of its timestamp | The last day of the window; the first | The last turns an answer in time into a lapse when TICKs are missing, and the first takes a late answer as one in time |
| **A lapse and the due test of one day** | The due test first | The lapse first | The day is the issuer's until its end |
| **Interest on an amount set aside when the rest is not paid** | None | From the notice on; from the posting | Comment 13(d)(1)-3 gives grace on the disputed part whatever is done with it, and the cardholder could not have avoided the interest by paying an amount that need not be paid |
| **After a denial** | Free to the due day of the next statement, charged after it | Charged from the cut, as a balance that loses grace | 13(g)(2) gives the whole time to pay. Charging from the cut would take it back from those who miss it |
| **After a withdrawal** | Charged from the next day on | As after a denial | A withdrawal is an act of the cardholder, and the time of 13(g) belongs to an amount that the creditor finds owed |
| **Money disputed twice** | One figure for all disputes about the money: the most that they stood for at one time | The later dispute settled against each earlier one in turn; the largest of them; the second claim refused; the first dispute rewritten | Settled in pairs, two claims that were open at once are taken for one another's copies, and an amount that was set aside comes back a second time (E78). The regulation asks for the second claim. An ended dispute keeps its amounts, so that what it withheld can still be worked out. A whole day left out of a sum, and not the amount, would keep interest on what the later claim has more |
| **Which claims stood together** | Two numbers in the slot, written when a claim is opened | The days of the slots; the times of the records; one mark for "another was open", and the other one found by its days | Two endings and a claim can fall in one step, and a record can name any time. With the days an amount that was set aside comes back a second time (E92, E93). The four bytes would otherwise be free |
| **Division of a shared fee** | By the order of the endings | In proportion | The sum is what the account is owed. A proportion needs a rounding rule and moves when a third dispute ends |
| **Later payment that meets a smaller minimum** | Added to the credited dispute with the lowest number | A credit of its own, without a dispute | Every credit then stands in a DISPUTE slot, and DV4 can add them up |
| **A refund after a credit for a part** | The credit is taken back only as far as refunds and credits together are above the posting | The lesser of refund and credit is taken back | 60,000 posted, 30,000 credited, then a refund of 40,000: the first takes 10,000 back, the second 30,000. For the second speaks that the merchant may have paid for the same error (comment 13(c)(2)-2). But no record says so, and with a refund of 30,000 the cardholder would have 60,000 if it came before the dispute ended and 30,000 if it came after |
| **Who takes the surplus back** | The step that credits the refund (HR-D15) | An order of the issuer, as a record; a report, and no change of the balance | An order needs a record kind, and the money would stand on the account until it came. With a report alone the account keeps the same money twice |
| **Where the surplus is kept** | `REFUND.debit`, on the refund that caused it | The DISPUTE slot, with a smaller `credited` | A dispute that has ended does not change (DV8), and several disputes can stand behind one refund |
| **Two equal payments of one day** | The second claim refused as the same error | An ordinal in the claim and in the slot, for which two bytes are free | It is rare, and nothing that a cardholder has on paper gives an ordinal. The money of the second payment stays missing. An area that next changes the claim record should add it |
| **Files** | A design, a specs and two examples files of its own | Sections in those of version 3 | The version reads as one piece |

## 17. Requirement Lines

The lines are in `disputes-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-DISP-…`.

| Section | Lines |
|---|---|
| §1 | 004, 006 to 008, 146 |
| §4.1 | 001 to 005, 009, 010 to 011 |
| §4.2 | 012 to 030, 038 to 041, 147 to 148 |
| §4.3 | 031 to 037, 046, 149 |
| §5.1 | 047, 048 |
| §5.2 | 049, 052 to 053, 057, 059, 138, 142, 153 |
| §5.3 | 050 to 051 |
| §5.4 | 054 to 055 |
| §5.5 | 054, 060 |
| §6 | 058, 070 to 072, 082 to 087, 099 to 101, 103, 139 |
| §7 | 073 to 081, 088 to 095, 141, 144 to 145 |
| §8 | 056, 096 to 098, 102, 140 |
| §9 | 042 to 045, 060 to 069, 143, 154 |
| §10 | 104 to 105, 150 |
| §11 | 107 to 110 |
| §12 | 106, 111 to 137, 151 to 152, 164 |
| §13.1 | 142 to 143, 155 to 163, 165 to 168 |

Lines of the other rules files that end at version 10 because of version 11: `WIRE-017`, `SETTLE-073`, `STMT-046`, `INTEREST-036`, `-054`, `-055`, `-069`, `-073` and `-076`, `REFUND-002`, `-008`, `-017`, `-020`, `-024`, `-034`, `-039`, `-046` to `-048`, `-050`, `-052`, `-054`, `-056`, `-059`, `-062` to `-067`, `-084`, `-085`, `-088`, `-089`, `-094` and `-095`, and `FRONT-001`, `-043` and `-051`. The lines of this file stand in their place. Where a line of version 9 or 10 stands in the place of an older one, that older line ended before.

## 18. Open Questions

1. Whether a past-due mark should go when a credit shows that the smaller minimum was met. It has to be settled before anything reports from the mark (§6.3).
