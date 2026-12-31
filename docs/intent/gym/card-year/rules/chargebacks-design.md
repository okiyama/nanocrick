---
parent: rules
prefix: NC-GYM-CARD-RULES-CHARGEBACK
---

# rules — Chargebacks (rules version 23)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-parts-design.md` (rules version 7, reversal and clearing in parts), `interest-design.md` (rules version 8, interest) and `disputes-design.md` (rules version 11, disputes)
Specs: `chargebacks-specs.md` (`NC-GYM-CARD-RULES-CHARGEBACK`)
Examples: `chargebacks-examples.md`; `chargebacks-refunds-examples.md` and `chargebacks-acquirers-examples.md` for a chargeback beside a merchant refund and in the positions of the banks
Decision: `../decisions/chargebacks.md`

## 1. Context

An issuer that has credited a disputed purchase can take the money back from the merchant's bank. It can do the same, without any complaint, for a purchase that was not validly approved. The merchant's bank can take the money again. Version 23 has this exchange:

- An **order** of the issuer's dispute desk takes back a purchase, or a part of it. It names a dispute that was credited, or the want of an approval.
- The **answer** of the merchant's bank takes the money again, in whole or in part. Silence until the last day loses it.
- For a disputed purchase nothing changes for the cardholder, who has the credit already. For a purchase that the issuer contests by itself, the cardholder is credited when the merchant's side has given it up, and a due day in between does not ask for it.

Version 23 adds two record kinds, one slot kind, four run parameters, one field and one bit on APPROVAL, and fifteen invariants. It adds no response code and no byte of WORLD, AUTH, LEDGER, STATEMENT or DISPUTE. "Version 23" as a mark means every run with `R >= 23`, as `rules-design.md` §1 says for the other versions.

**Beside version 11.** A stream without an order and an answer gives the same egress and dead letters under both. The slots are equal but for what a posting writes on its approval (§4.4), and the table is longer by slots that are all zero (`CHARGEBACK-007`; RB50).

**A version for a whole run.** `slot_count` depends on the version. A program that is asked to apply another version to a stream whose manifest names 23, or version 23 to a stream whose manifest names another, refuses before it applies a record (`NC-GYM-CARD-RULES-SWITCH-037`, `CHARGEBACK-008`). No run changes into this version in mid-year. What an operator sees is in `../engine/engine-design.md` §14.

**What is not here.** The exchange ends with one answer, and the issuer always accepts it. What a network offers after that, pre-arbitration and arbitration, needs a ruling, and nobody in this world gives one (§14).

## 2. Terms

| Term | Meaning |
|---|---|
| merchant's side | the merchant and its bank, taken as one |
| order | a `CHARGEBACK` record: the instruction to take money back. The money moves when a settlement step applies it |
| answer | a `SECOND_PRESENTMENT` record: the merchant's bank takes money again |
| exchange | an applied order with its answer or its silence. It is *open*, then *ended* |
| purchase | one approval with all that was posted to it |
| ground | why an order may be sent: a dispute that was credited, or the want of an approval |
| contestable amount | what can be taken back for want of an approval (§5) |
| given up | of a purchase: what its ended exchanges took back and no answer took again |
| held | of a purchase: what is given up and what its open exchanges have taken |
| standing credit | of a purchase: what the issuer has credited for it, after disputes and here |
| left | of a purchase: what was posted less its standing credit. The cardholder still bears it |
| new, old | of what is left: posted in the running cycle, or before it. A credit gives back the old part first |

## 3. What Published Text Carries

The guide in which the network keeps its rules for chargebacks is open to members only and was not read. The network publishes the shape of an exchange in a short overview and in its rule manuals. §15 has the sources with their grades.

| What | Published | Here |
|---|---|---|
| Only an issuer starts an exchange; each message moves the money, first to the issuer and then back | yes (Overview 3.1, 5.1) | the same |
| An issuer may accept an answer and bear the loss | yes | it always does (HR-B8) |
| A time to send a chargeback and a time to answer | that each kind has its own; no figure for these kinds | 60 and 30 days (HR-B2, HR-B3) |
| Silence loses | of a later stage only | also here (HR-B7) |
| Protection of an approval for 7 days, or 30 for an estimate | yes | one term, `HOLD_DAYS`, until kinds of authorization bring the second |
| A late claim has to be accepted if the account is in good standing or the purchase can be honoured otherwise | yes, without a definition of either | §5.2 |
| A tip of up to 30% above the approval, for some kinds of purchase in the United States | yes | an excess up to 30% is let pass for all (HR-B4) |
| No further clearing after the final one | yes; not that it is a ground | a ground (§5.3) |
| The issuer answers for an approval that the network gave in its place | yes | no ground (§5.1) |
| What the cardholder is owed when the issuer contests without a complaint | no; Regulation Z does not speak of it | §9 |

**Regulation Z knows no chargeback.** The word occurs in none of 1026.12, 1026.13 and the interpretations. The cardholder's rights bind the issuer whatever the merchant's side does. The regulation decides what the issuer owes the cardholder, and the network's rules decide who bears it.

## 4. Parameters, Records and Bytes

### 4.1 Run parameters

| Name | Manifest line | Values | Default |
|---|---|---|---|
| `H`, places for chargebacks of an account | `chargebacks_per_account` | `0 ..= 65,535` | `D + 8` |
| `SEND_DAYS`, days to send an order | `chargeback_send_days` | `1 ..= 366` | 60 |
| `ANSWER_DAYS`, days to answer it | `chargeback_answer_days` | `1 ..= 50` | 30 |
| `TIP_PERCENT`, what is let pass above an approval | `chargeback_tip_percent` | `0 ..= 100` | 30 |

A manifest of version 23 always states all four, and one of a lower version has none of them. The manifest also states `chargebacks_most_per_account`, the number of orders of the account that has most, and a run with fewer places than that is refused before its first record (`CHARGEBACK-009`). An order that all the same goes beyond the last place is a dead letter: nothing is taken back, and the issuer bears the loss.

**Why at most 50 days to answer.** What a due test leaves out for an open exchange has to be kept (§9.2), and the slot has three places for it. Due days of an account are at least 28 days apart. An exchange that is open for 50 days or fewer meets at most two of them, and its credit can fall into the cycle of a third (RB20). With missing TICKs the step that applies an order also closes the days before it, and their due tests find the exchange open. That adds no fourth: `answer_by` is counted from the last of these days, and a step tests one statement of an account for each of its due days, of which the exchange then has fewer ahead of it.

The table: `chargeback(a, k) = X0 + a × H + k` and `slot_count = X0 + A × H`, with `X0` the number of slots of the versions below. On version 11 that is `X0 = 1 + A × (2 + C + N + D)`. With the parameters of the examples the table grows from 43 slots to 75.

### 4.2 Records

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 18 | `CHARGEBACK` | CHARGEBACK | the amount to take back |
| 19 | `SECOND_PRESENTMENT` | CHARGEBACK, the slot of the order it answers | the amount taken again |

| Record byte | `CHARGEBACK` | `SECOND_PRESENTMENT` |
|---|---|---|
| 64 to 67 | `account_slot` | `account_slot` |
| 68 to 71 | `approval_slot` | `approval_slot`, the purchase that the answer names |
| 72 to 75 | `dispute_slot`; 0 with `reason` 2 | 0 |
| 76 | `reason`: 1 `FOR_DISPUTE`, 2 `WANT_OF_APPROVAL` | 0 |
| 77 to 127 | 0 | 0 |

- **The order is a message, not an act of the books.** The issuer's desk sends it, as it sends a verdict, and settlement checks it. So an order can be lost, late or repeated, and a credit that nobody recovers stays visible. The card year does not show that an issuer sends one for every credit.
- **The answer names a purchase** so that a misdirected one cannot end the exchange of another.
- **No part is named.** The table keeps the sum of an approval's parts, so a part number could not be checked.
- Intake checks the addresses and the ranges, and nothing that depends on a slot (RB47).

### 4.3 The CHARGEBACK slot

| Bytes | Field | Written by |
|---|---|---|
| 0 | `legs`: bit 0 order, bit 1 answer | intake |
| 1 | `reason` | intake |
| 2 to 3 | reserved | — |
| 4 to 15 | `approval_slot`, `dispute_slot`, `amount` | intake |
| 16 to 23 | `answer_amount`, `answer_approval_slot` | intake |
| 24 to 31 | `sent_s`, `answer_s`: for the reader, they decide nothing | intake |
| 32 to 43 | `left_out`, three amounts that due tests left out (§9.2) | settlement |
| 44 to 46 | `left_of`, for each the number of its statement plus 1 | settlement |
| 47, 51 | reserved | — |
| 48 | `state` | settlement |
| 49 | `marks`: bit 0 `ANSWER_LATE`, bit 1 `ANSWER_ABOVE`, bit 2 `ANSWER_ELSEWHERE`, bit 3 `AFTER_TEST` | settlement |
| 50 | `ended_cycle` | settlement |
| 52 to 55 | `answer_by`, `ended_day`, days since `START_DAY` | settlement |
| 56 to 63 | `credited` to the cardholder, and its `new_part` | settlement |

| `state` | Name | Who has the money of the order |
|---|---|---|
| 0 | none applied; with bit 0 of `legs` the order waits | |
| 1 | `OPEN` | the issuer, for the time being |
| 2 | `UNANSWERED` | the cardholder |
| 3 | `ANSWERED` | the merchant's side |
| 4 | `ANSWERED_PART` | divided as the answer says |
| 5 | `REFUSED_NO_RIGHT` | as if it had not been sent |
| 6 | `REFUSED_LATE` | the same |
| 7 | `REFUSED_TOO_MUCH` | the same |

Intake writes bytes 0 to 31 and settlement the rest. A repeated order or answer changes nothing, whatever it says (RB48). An answer may arrive before its order.

### 4.4 The APPROVAL slot

| Bytes | Field | Written |
|---|---|---|
| 32 to 35, 51 | `last_cycle_posted`, `last_cycle`: what was posted in the cycle named there | by every step that posts; they are the fields of merchant refunds |
| 36 to 39 | `not_covered`: what was posted late and not honoured, or after a complete final part | by the step that posts it |
| 50, bit 6 | `FINAL_COMPLETE`: the final part is there, and no number below the highest is missing | by the step that posts |

A step writes these bytes, `state` and what stands behind it, and no other byte of the slot (`CHARGEBACK-125`). `FINAL_COMPLETE` is on every purchase that was cleared in the ordinary way, so a `flags` of 64 is the rule and not a fault. Bits 3 to 5 and 7 stay zero (`CHARGEBACK-121`).

None of the three can be worked out later. `posted` is a sum, and the state of the account on the day of the posting is gone.

## 5. Want of an Approval

The card year posts every purchase that a merchant claims, also one that was declined or never requested. An order with `reason` 2 can take back the *contestable amount*. There are four grounds, each with an exception:

| Ground | Exception |
|---|---|
| no approval | the network approved in the issuer's place and has reported it, or the record of the approval came later |
| more than was approved | up to 30%, which can be a tip |
| late, after the term of the approval | the account could honour it |
| after the final part | the final part can have overtaken this one |

Without an approval everything posted is contestable. Otherwise it is the greater of the excess and `not_covered` (`CHARGEBACK-047`; Manual 3.3.1 for the 30%, and that it is let pass for every kind of purchase is HR-B4). Late and too much is one amount and not two (RB28).

| Case | Approved | Posted | Account when posted | Contestable | Example |
|---|---|---|---|---|---|
| declined, claimed all the same | 0 | 50,000 | any | 50,000 | RB21 |
| 30% above | 10,000 | 13,000 | any | 0 | RB21 |
| one cent more | 10,000 | 13,001 | any | 3,001 | RB21 |
| late | 18,000 | 18,000 | past due, 17,999 free | 18,000 | RB23 |
| late | 18,000 | 18,000 | past due, 18,000 free | 0 | RB24 |
| late | 18,000 | 18,000 | in good standing, 17,500 free | 0 | RB26 |
| 2,000 in time, 18,000 late | 20,000 | 20,000 | past due, 17,999 free | 18,000 | RB27 |
| late and too much | 30,000 | 40,000 | in good standing | 10,000 | RB28 |
| final part 0, then part 1 of 10,000 | 30,000 | 22,000 | any | 10,000 | RB29 |
| final part 1, then part 0 of 10,000 | 30,000 | 22,000 | any | 0 | RB29 |

### 5.1 No approval

What counts is what the table knows when the order is judged. A reported approval of the network sets bit 2 of `legs`, and the issuer answers for it (`CHARGEBACK-048`; Manual 2.2.2). The record of an ordinary approval may come after the posting. The mark `NO_APPROVAL` stays on the slot in both cases, so it is no sign of a right (HR-B15). If the report itself was lost, the issuer is wrong and cannot know it; the merchant's bank answers, and that puts it right (RB22). A report that came without the record of the request does not say for how much the approval was, so no excess is found on it.

### 5.2 Late

**The term, and not the hold, decides** (`CHARGEBACK-042`; Manual 2.8, 3.15.1). A hold also ends when the final part is posted or the parts have used it up, and the approval goes on protecting the merchant. A posting is late when the approval has expired, or has ended otherwise and `HOLD_DAYS` have passed since the last step that changed it, which is a house reading in the merchant's favour (RB30, RB31). That step is never before the approval. So no protected claim is taken for late, and a late one can escape when another part was posted in between.

**The account could honour it** when it is in good standing *or* the amount fits into its open-to-buy, both as the step found them. Only when both fail is the amount contestable (`CHARGEBACK-044`; Manual 3.15.1). Two late amounts of one step are each held against the same open-to-buy, although only one of them may fit; that favours the merchant.

**In good standing** has one reading: the last due test before the step was not missed (`CHARGEBACK-043`; Manual 3.15.1 names the condition, HR-B5 defines it). Until the next cut the ledger has that mark, and after it the statement has it. A program that reads the ledger alone takes an account for clean in the weeks between the cut and the due day (RB23, RB25).

**A large purchase after a credit balance was paid out.** An account with a limit of 100,000 has paid in 5,000,000 and is approved for a purchase of 5,000,000. The hold runs out, the credit balance is paid back to the cardholder, and then the purchase is claimed. It is posted, 4,900,000 over the limit. The account has missed no payment, so it is in good standing, and an order to contest the claim finds no right: the published rule has the issuer accept it. The cardholder bought for 5,000,000 and owes them. Had the account been past due, the whole 5,000,000 could be contested, since they do not fit into 100,000. What stays open is that the issuer paid out money while a purchase was on its way. That is for the rules of credit balances to prevent.

### 5.3 After the final part

The parts of a purchase are numbered in the order of sending (Manual 2.10.1.1; `CHARGEBACK-045`). When the final part is there and no lower number is missing, nothing was on its way, and `FINAL_COMPLETE` is set. What a later step posts was sent later, and is contestable whatever the account looks like (`CHARGEBACK-045`; Manual 2.10.1.1 forbids a further clearing, and that it is a ground is HR-B6). While a number is missing, the part that fills it is let pass (RB29).

## 6. Orders

An order waits while its dispute is open. The step that ends the dispute judges it, and so does a day on which the dispute lapses (RB18). Every other order is judged by the step that takes it in. The first finding decides:

| Finding | For a dispute | For want of approval |
|---|---|---|
| no right, state 5 | the dispute credited nothing, or is about another purchase | nothing is contestable, or nothing is posted yet |
| late, state 6 | more than `SEND_DAYS` after the day of the credit | the same after the last posting or change of the approval (both HR-B2) |
| too much, state 7 | above any of three limits | above either of two |

**The limits** (`CHARGEBACK-058`, `CHARGEBACK-059`):

- *All exchanges of a purchase* together take at most what was posted. What an answer has taken again counts here, so it is closed to every further order, whatever its ground (RB34).
- *For a dispute:* at most what it credited, less what was taken back for it before; and at most what the issuer is out of pocket, the standing credit less what is held (RB36).
- *For want of approval:* at most the contestable amount, less what was taken back on this ground before.

An order that asks for too much is refused as a whole and not cut down (HR-B14). The desk either gets what it ordered or sends another order. A refused order moves nothing, counts in no limit, and uses up its place. An order for a purchase that has not been posted is refused and does not wait, because the claim may never come.

When an order is applied, `amount` moves from the merchant's bank to the issuer (§10) and `answer_by` is set. Nothing else in the table changes.

## 7. Answers, Silence and Days

- **An answer** ends the exchange (`CHARGEBACK-062`; Overview 5.1; that the issuer accepts it is HR-B8). It takes its amount again, at most that of the order. What it leaves is given up (RB6; HR-B9).
- **Silence** ends it with the day `answer_by`, and the whole amount is given up (`CHARGEBACK-067`, RB1; Overview 5.2 says it of a later stage, HR-B7 says it here).
- **An answer after the end** gets a mark and moves nothing. One that names another purchase gets a mark and decides nothing; since a place holds one answer, the right one after it is lost (RB33).

**One rule for the days of both messages,** that of payments (HR-B16): a message is in time for a last day when the step that closes that day takes it in, or an earlier step. What a step does happens on the last day that it closes.

| Case | Outcome | Example |
|---|---|---|
| credited on 4 January, order in the last window of 4 March | in time: day `3 + 60 = 63` | RB13 |
| the same in the first window of 5 March | late; the issuer bears the loss | RB13 |
| applied on 5 January, answer in the last window of 4 February | counts | RB2 |
| the same in the first window of 5 February | the exchange has ended | RB3 |
| one step closes 4 to 6 March and finds an order of 6 March | in time for 4 March; the answer has until 5 April | RB15 |
| one step closes 4 to 6 February and finds an answer of 6 February | counts | RB16 |
| the same step without an answer | the exchange ends on 4 February, and the other days are without the amount | RB17 |

A step after missing TICKs favours whoever sent the message. A claim and a verdict go by the day of their own timestamp instead (`disputes-design.md` §5.5): there the late reading would cost the cardholder a right that the regulation gives. Here two banks bear it.

**The last posting is not always the right start.** A part that is posted later moves the day of an earlier one, in the issuer's favour. The approval has no room for a day of its own for each part.

## 8. One Purchase, Several Ways Back

A purchase can be disputed, contested, answered and refunded, in any order. Every rule reads one figure, what is *left* of it: posted, less the standing credit (`CHARGEBACK-040`), and with merchant refunds on the tree also less those. Three rules keep the sums right:

1. **An exchange that ends** credits what the merchant's side has given up and nobody has been credited, at most what is left and not in an open dispute (`CHARGEBACK-069`).
2. **A dispute that ends**, with whatever verdict, credits at least what has been given up for its purchase and credited to nobody, up to its disputed amount (`CHARGEBACK-075`, HR-B17).
3. **An order** takes at most what §6 allows.

**Money that is in an open dispute is credited by the dispute.** If the merchant's silence credited it first, the open dispute would go on withholding the same amount beside the credit, on every due day and on every day of interest. And the cardholder who complained would lose the late fees and the interest that 1026.13(e)(1) gives back with the purchase, because the merchant was silent before the issuer had decided.

**A denied claim can end with a credit** for the same reason: the issuer finds no error, but the merchant's side has given the money up, and it is not the issuer's (RB38). The slot keeps the verdict beside the credit.

**Its fee and its interest come back with it,** also after a denied or a withdrawn claim, as with every credit of a dispute. So a claim that failed decides about more than one that was never made. A purchase of 60,000 at 24.99%, of which nothing is paid, is contested and won in silence: without a claim 13,207 of fees and interest stay on the account, and with a claim that is denied, or made and withdrawn, nothing stays (§18).

**A claim that was withdrawn bars nothing, whatever it credited.** The cardholder can make the same claim again, for the same part and the same reason, and it is opened for what is left (`CHARGEBACK-128`; RB57). What was credited is not claimed twice, because the new claim is cut at what is left (`CHARGEBACK-074`). So a program looks at the `verdict` and not at the state: a withdrawal that found money given up ends in state 2 or 3 and not in 6. The withdrawn claim holds nothing back after its end either, not even the part that it did not credit: in state 2 or 3 it is taken as one in state 6 is (`CHARGEBACK-129`).

The table has every order that was worked out. The statement is 100,000: a purchase of 60,000, and 40,000 that nobody questions. Nothing is paid, and all happens between the cut and the due day. *Balance* is what the account owes, *asked* what the due test would ask for in full (a denied amount is still left out of the test after its notice, `disputes-design.md` §6), *bank* what the issuer owes the merchant's bank for the purchase, *issuer* what the issuer has lost on it so far. All in thousands. The orderings with a refund wait for merchant refunds.

| Ordering | Event | Balance | Asked | Bank | Issuer |
|---|---|---|---|---|---|
| **O1** | claim of 60 | 100 | 40 | 60 | 0 |
|  | upheld | 40 | 40 | 60 | 60 |
|  | order for the dispute, 60 | 40 | 40 | 0 | 0 |
|  | silence | 40 | 40 | 0 | 0 |
| **O2** | as O1 to the order, answer 60 | 40 | 40 | 60 | 60 |
| **O3** | as O1 to the order, refund 60, debit 60 | 40 | 40 | −60 | −60 |
|  | answer 60 | 40 | 40 | 0 | 0 |
| **O4** | as O3 to the refund, silence; 60 go back | 40 | 40 | 0 | 0 |
| **O5** | as O1 to the credit, refund 60, debit 60 | 40 | 40 | 0 | 0 |
|  | order for the dispute: refused | 40 | 40 | 0 | 0 |
| **O6** | order for want of approval, 60 | 100 | 40 | 0 | −60 |
|  | claim of 60 | 100 | 40 | 0 | −60 |
|  | silence: nothing is credited, all is in dispute | 100 | 40 | 0 | −60 |
|  | upheld | 40 | 40 | 0 | 0 |
| **O6b** | as O6 to the silence, denied: 60 credited | 40 | 40 | 0 | 0 |
| **O7** | as O6 to the claim, upheld | 40 | 40 | 0 | 0 |
|  | silence | 40 | 40 | 0 | 0 |
| **O8** | as O7 to the verdict, answer 60 | 40 | 40 | 60 | 60 |
| **O9** | want of approval 60, claim 30, upheld | 70 | 40 | 0 | −30 |
|  | answer 30 | 70 | 70 | 30 | 0 |
| **O10** | want of approval 60, claim 40, upheld | 60 | 40 | 0 | −20 |
|  | answer 25 | 60 | 60 | 25 | 5 |
| **O11** | want of approval 60, refund 20 | 80 | 40 | −20 | −60 |
|  | silence: 40 credited, 20 go back | 40 | 40 | 0 | 0 |
| **O12** | want of approval 60, silence | 40 | 40 | 0 | 0 |
|  | refund 60, debit 60, 60 go back | 40 | 40 | 0 | 0 |
| **O13** | refund 20 | 80 | 80 | 40 | 0 |
|  | claim of 60, 40 in dispute | 80 | 40 | 40 | 0 |
|  | upheld for 60: 40 credited | 40 | 40 | 40 | 40 |
|  | order for the dispute, 40 | 40 | 40 | 0 | 0 |
|  | silence | 40 | 40 | 0 | 0 |
| **O14** | claim of 60, refund 60 | 40 | 40 | 0 | 0 |
|  | upheld: nothing is left | 40 | 40 | 0 | 0 |
| **O15** | want of approval 60, claim 60, refund 20 | 80 | 40 | −20 | −60 |
|  | upheld: 40 are left | 40 | 40 | −20 | −20 |
|  | silence: 20 go back | 40 | 40 | 0 | 0 |
| **O16** | claim of 60, denied | 100 | 40 | 60 | 0 |
|  | order for want of approval, 60 | 100 | 40 | 0 | −60 |
|  | silence: 60 credited | 40 | 40 | 0 | 0 |
| **O17** | want of approval 60, claim 60, denied | 100 | 40 | 0 | −60 |
|  | answer 25: 35 credited | 65 | 40 | 25 | 0 |
| **O18** | want of approval 60, claim 20 | 100 | 40 | 0 | −60 |
|  | silence: 40 credited | 60 | 40 | 0 | −20 |
|  | denied: 20 credited | 40 | 40 | 0 | 0 |
| **O19** | want of approval 60, claim 60 | 100 | 40 | 0 | −60 |
|  | answer 25: 35 given up, nothing credited | 100 | 40 | 25 | −35 |
|  | denied: 35 credited | 65 | 40 | 25 | 0 |

**The bank can win although the merchant has refunded.** 60,000 are posted, 30,000 are credited after a dispute and charged back, the merchant refunds 30,000 and the bank answers with 30,000. Nothing is above 60,000, so there is no debit: the cardholder has all 60,000 back and the issuer bears 30,000. That is right when refund and dispute were about two halves of the purchase, and wrong when they were about the same one. The table has the amounts and not what they were for, so it cannot tell.

The 40 that nobody questions are asked for in every row. The issuer has lost only what an answer took (O2, O8), or what it credited and could not get back in full (O10).

## 9. The Cardholder

### 9.1 After a dispute nothing changes

An order for a dispute, its answer and its silence change no byte of AUTH, LEDGER, STATEMENT and DISPUTE, except where a purchase is also contested for want of approval. RB1, RB2 and RB3 have the same statement and the same ledger, whether the merchant's side was silent or won. The dispute has given back the purchase, its late fees and its interest; the exchange recovers the purchase alone, because the fees were the issuer's own charges.

**When the merchant's side wins, the cardholder keeps the credit** (`CHARGEBACK-076`). After two billing cycles and at most 90 days an issuer may not take it back (comment 13(c)(2)-2). Before that a correction is allowed (comment 13(c)-1), and nothing obliges the issuer to make one (HR-B11).

### 9.2 Contested without a complaint

The cardholder goes on owing the purchase while the exchange is open, and it bears interest like any other (`CHARGEBACK-083`). When the exchange ends, what was given up is credited (HR-B12). The credit is no payment and returns neither a late fee nor interest (`CHARGEBACK-072`, HR-B13). It is no correction of what a cut statement asked for either: no earlier statement is judged again for it, as after the credit of a dispute, and what a due test left out is kept on the exchange instead.

**A due day in between does not ask for it.** The minimum and the full-balance test leave out what is contested, as far as it stood on the statement (`CHARGEBACK-078`):

| Statement | Paid | Contested, open on the due day | Without the rule | With it | Example |
|---|---|---|---|---|---|
| 60,000 | 0 | 60,000 | late fee 2,500, grace lost | no fee, grace kept | RB4 |
| 100,000 | 40,000 | 60,000 | grace lost | grace kept | RB7 |
| 100,000 | 39,999 | 60,000 | grace lost | grace lost, by one cent | RB8 |
| 61,000 | 0 | 60,000 | late fee 2,500 | late fee 1,000 | RB9 |
| 60,000 | 0 | 0, answered before the day | late fee 2,500 | late fee 2,500 | RB5 |

Without it a day of the merchant's silence would decide about grace: RB11 and RB12 differ by one day and end alike.

**Beside a dispute** the same money comes off once: the greater of what is claimed and what is contested, at most the old of the purchase (RB37, RB39). Disputes say what they take off a statement on behalf of one purchase, `D(p, i, t)`, and only the difference is taken off here.

**It is stored, because a later credit looks back.** A dispute credit judges earlier statements again, long after the exchange that was open on their due day has ended. So the due test writes what it left out, with the number of the statement, on the slot of the exchange: what is open, and what has been credited since the cut (`CHARGEBACK-077`). When a later dispute credit takes the same money off the old statement, the stored amount gives way (`CHARGEBACK-079`; RB46).

**Old and new.** A credit gives back what was posted before the running cycle first. Only that part lowers what the last statement asks for. The rest gives back a purchase of the running cycle and leaves the sum of its free days (RB43, RB44).

**A late fee that this purchase alone has caused stays,** when the order comes after the due day (RB10). The regulation asks for related charges after a cardholder's notice (1026.13(e)(1); `CHARGEBACK-072`), and here there was none. So this cardholder is worse off than one who complains. An issuer's desk can return the fee and the interest with the record that the rules of complete statements bring (§13).

**The cardholder is not told** that less is asked for. The statement shows the credit when it comes, with its day, and nothing of the exchange (`CHARGEBACK-087`). Whoever pays the contested amount loses nothing: the credit then leaves the account in credit.

## 10. The Banks

What the issuer owes the merchant's bank for a purchase is

`posted − amount of open exchanges − min(given up, standing credit + min(in open disputes, left))`,

and with merchant refunds less those as well (`CHARGEBACK-114`). Each step that changes this figure moves the position of the issuer and, by as much the other way, that of the bank of the purchase (`CHARGEBACK-115`):

| Event | Issuer | Bank of the purchase |
|---|---|---|
| an order of `x` is applied | `+x` | `−x` |
| an answer takes `y` | `−y` | `+y` |
| silence | 0 | 0 |
| an ending, or a refund after a credit, leaves the issuer with more than it may keep | `−surplus` | `+surplus` |

- **The issuer keeps no more than it has credited.** What it holds beyond the standing credit goes back in the step that ends the last exchange, or in the step of a later refund. The published rule is a general one, on a bank that is enriched by an error (`CHARGEBACK-114`; Manual 2.20); that this is such a case is a house reading (HR-B10). While an exchange or a dispute is open nothing goes back.
- **The unassigned bank.** A purchase that nobody requested has no known merchant, and its money stands under the bank with the number `Q + 1`. An order for want of approval, the usual one for such a purchase, takes it from there.
- **The net of a day** is closed after the exchanges of that day have ended.
- **The sum still adds up.** The position of each bank is the sum over its purchases of the figure above, and all positions add up to 0 (`CHARGEBACK-116`).

These rules wait for acquirers. `chargebacks-acquirers-examples.md` has the cases.

## 11. The Step

For each account, in this order (`CHARGEBACK-049`, `CHARGEBACK-135` to `CHARGEBACK-137`):

1. window close, approvals, payments, claims, verdicts, as in version 11. A posting also writes the fields of §4.4;
2. its CHARGEBACK slots in ascending number: a waiting order is judged, then its answer is read.

Then for each closed day and each account:

1. the open exchanges whose last day it is end;
2. the day's interest, the due tests and the disputes that lapse;
3. waiting orders whose dispute has lapsed are judged;
4. the cycle close.

An exchange that ends on the due day is thus in time for that day's test, as a payment is.

**Looking only at slots with new records is not enough.** An order that waits becomes due through a verdict on another slot, or through a lapse without any record, and an open exchange ends on a day on which nothing came. A program that visits only the slots that records have addressed would miss both, and find them after a restart. So every step visits all orders that wait and all open exchanges (`CHARGEBACK-051`; RB18, RB19).

All that an exchange carries is in its slot. A run that goes on from a barrier needs nothing else (`CHARGEBACK-086`).

## 12. Invariants

The invariants of version 11 hold, these in another form:

| Id | In version 23 |
|---|---|
| V2, V3, V4 | the credits of exchanges are taken off the balance |
| V13, VP2 | the new fields of APPROVAL are not reserved, and `FINAL_COMPLETE` may stand beside every other flag |
| V20, V24, V25, VI2, VI3 | what the due tests left out is taken off |
| VI5 | the credits are left out of the recount, which is a bound in the cycle of a credit |
| DV3 | a withdrawn claim does not stand in the way of the same one, whatever it credited |
| DV1 | a dispute can have a credit above its verdict, as far as the merchant's side gave the money up |

Fifteen are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VB1 | one table | every barrier | each CHARGEBACK slot is one that the rules can leave |
| VB2 | one table | every barrier | the days fit: none is open past its last day, and none ended in silence on another |
| VB3 | one table | every barrier | the exchanges of a purchase take at most what was posted, those for a dispute at most what it credited |
| VB4 | one table | every barrier | no money is credited twice, and none that was given up is credited to nobody and in no dispute |
| VB5 | one table | every barrier | a due test left out at most one amount for a purchase, of a statement whose due day is closed |
| VB6 | one table | every barrier | the fields of a posting fit the approval, and the postings of a cycle add up |
| VB7 | one table and the ingress before the barrier | every barrier | a slot holds what its records say, and its last day follows from the step that applied it |
| VB8 | two tables | every pair of barriers | an ended exchange does not change, but for a mark and an empty place for a due test |
| VB9 | one table | clean barriers | nothing waits but an order for an open dispute |
| VB10 | two tables with one step between them | every such pair | an order was judged as the later table says |
| VB11 | the same | the same | `not_covered` rose by what was posted late and not honoured, or after the final part, and by nothing else |
| VB12 | the same | when the step closed one day, a due day | the due test left out what the later table says |
| VB13 | the same | when the step closed no cycle | the new part of a credit and `AFTER_TEST` are right |
| VB14 | the same | every such pair | a claim was judged as the table before its step says: an open exchange does not bar it, nor does a withdrawn claim |
| VB15 | the same | the same | a dispute was opened for all that is left, whether or not an exchange is open |

VB10 to VB15 work the step out again from the tables on its two sides. VB10, VB12 and VB13 pass over a purchase for which more than one thing ended in the step, because the later table does not say in which state the first of them found it. VB14 and VB15 pass over no purchase: claims are judged before any dispute or exchange ends, so the table before the step, with what the step posted, is what they met. Only an account or a part that was missing before the step can have come after the claim was refused.

### 12.1 What No Check Can See

- **Whether an order had a ground when it was applied,** if more than one step lies between the tables. The report of an approval may have come since, and a posting or a reversal may have changed the excess. The oracle judges it.
- **Whether an account was in good standing on the day of a posting,** and what was free then, in the same case. `not_covered` says only how it was judged.
- **That a due test should have left something out and did not,** when the step closed more than that day, as far as the later tests agree with it. The marks and the fee are checked against what the slot says was left out.
- **That the issuer forgot an order.** A credit without an exchange is allowed.
- **Whether an answer was right.** Every answer in time wins.
- **Why a time ran out.** A lost message and one never sent look alike.
- **The sum of interest in the cycle of a credit,** as in version 11.

These wrong programs leave tables that satisfy every invariant, on the examples and on every stream on which that was checked (at most six for each):

| Wrong program | Shown by |
|---|---|
| What a claim made after the due day took is not added again | RB65 |
| An answer at the end of the range is taken | RB47 |

Each is shown by an example, and by a comparison with a program that was written independently. The first shows only where one step closes the due day and later days, which VB12 passes over. The two wrong programs about stand-in approvals (RB22) were judged on no table, because no record of this version can set the bit.

## 13. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, due day, late fee | Both due tests ask for less while an exchange for want of approval is open. No payment is changed |
| Life of an approval | Only what is posted can be taken back. An approval can go on, and what is posted later is contestable by itself |
| Reversal and clearing in parts | A reversal after the posting can create an excess (RB32). For an approval that is cleared it starts no new time to send an order. One that ends a standing hold is a change of the approval, and the time runs from it |
| Request limit | None |
| Interest | §9.2 |
| Disputes | §8, §9.1 |
| A change of version inside a run | None (§1) |

**What this area takes from disputes,** and how far version 11 gives it:

| Need | In version 11 |
|---|---|
| A dispute that ends credits at most what is left at that moment | Not given: the bound is applied when the claim is taken in. Without refunds nothing can lower what is left in between, since an exchange leaves the money of an open dispute alone (§8). With refunds it is needed (`CHARGEBACK-113`) |
| The credit for the purchase stands apart from its charges, with its day | Given: `credited`, `credited_on` |
| Nothing lowers that credit later | Given. A debit after a refund stands with the refund |
| What an open dispute takes off a due test can be read for each purchase | Given in part. The slots have it, and no field or line has the sum; `D(p, i, t)` in `chargebacks-specs.md` is its name |

Version 23 uses no reserved byte of the DISPUTE slot. Those that are free there stay free for another use.

**What waits for other areas.** The lines are the last section of `chargebacks-specs.md`.

- **Merchant refunds** (version 9). A refund is credited in full. If refunds and standing credit are then more than was posted, the same step takes the surplus off the standing credit, as a `debit` in bytes 28 to 31 of the REFUND slot (`CHARGEBACK-110` to `CHARGEBACK-113`). A refund lowers a statement by its amount less its debit.
- **Stand-in** (version 6). Bit 2 of `legs` for a reported approval, also when the report comes after the posting. No record of this version can set the bit. That a real report sets it is open until both areas stand on one tree; RB22 shows only what a set bit does.
- **Kinds of authorization** (version 13). Three kinds of claim would be taken for late and are not: one within the term of an extension whose record came late, one whose approval the network reported late, and one within `ESTIMATE_LIFE_DAYS` of an estimate (`CHARGEBACK-118`, `CHARGEBACK-119`).
- **Credit balances** (version 14). A refund and its debit are booked before a payout. A refund with a debit, or one for a purchase with an ended exchange, is not taken back (`CHARGEBACK-117`).
- **Acquirers** (version 19). §10. The bank of every posted purchase stands in `APPROVAL.acquirer`. Of the PARTY slot this area moves `position` and `day_net`, in the steps that §10 names, and no other field.
- **Payments completed.** A payment can come back unpaid after the due day that counted it. Good standing on the day of a posting, and what a due test left out, were then judged on money that never came. Both stay as they were judged: `not_covered` is a finding of its day, and the due test is made again by the rules of that area, with the stored amount left out again.
- **Account changes.** When the closing day or the due day of an account moves, two due days can lie closer than 28 days while an exchange is open, and the three places need not suffice (§4.1). That area has to keep due days 28 days apart, move no day while an exchange is open, or bring a fourth place.
- **Complete statements** (version 22). An account whose statement was tested and does not count as missed is in good standing, whatever the mark says (`CHARGEBACK-120`). The record with which an issuer returns a late fee needs one more reason, a contested purchase that was credited, with interest that can reach back to the first statement that shows the purchase.

**What a later area could add.** One round more after an answer has room in the slot: bytes 2, 3, 47 and 51, and more states.

## 14. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-B1 | Places for chargebacks of an account | `H`, `D + 8` by default |
| HR-B2 | Days to send an order | 60 from the credit, or from the last change of the approval. An invented figure |
| HR-B3 | Days to answer it | 30 from the day it is applied. An invented figure |
| HR-B4 | An excess that can be a tip | up to 30% of what is approved, for every kind of purchase; above that all of it is contestable |
| HR-B5 | In good standing | the last due test was not missed |
| HR-B6 | A part after a complete final part | contestable in full |
| HR-B7 | Silence | gives the money up |
| HR-B8 | An answer | ends the exchange; the issuer accepts it |
| HR-B9 | A part taken again | gives the rest up |
| HR-B10 | What the issuer holds above its credits | goes back to the merchant's bank |
| HR-B11 | A credit after a dispute, when the merchant's side wins | stays; the issuer bears the loss |
| HR-B12 | A purchase contested without a complaint | credited when the exchange ends, not asked for on a due day before, bears interest |
| HR-B13 | Charges on such a purchase | stay |
| HR-B14 | An order for too much | refused as a whole |
| HR-B15 | A late approval of the network or a late record | no ground |
| HR-B16 | The day of a message | that of the step, as for payments |
| HR-B17 | A disputed amount that the merchant's side gave up | credited by the dispute, whatever the verdict |

**Left out for good.** Pre-arbitration, arbitration and the network's ruling with its fees: a ruling needs somebody who decides, and a stream could only assert the outcome. Compliance cases and reports of fraud move no money here. All reason codes but the two grounds, the evidence of both sides, programmes that count a merchant's chargebacks, and fees between the banks have nothing in the card year to stand on.

## 15. Sources

| Source | Used for | Grade |
|---|---|---|
| The network's overview of the dispute cycle, July 2025, 16 pages | the steps of an exchange, who takes them, which way the money moves | read in full, as text |
| The network's manual for processing transactions, edition of 9 June 2026 | 2.2.2, 2.8, 2.9, 2.10.1.1, 2.18.2, 2.20, 3.3.1, 3.15.1 | searched in full; these rules read as text |
| The network's general rules, edition of 1 December 2026 | 6.2.3, when an issuer has to charge back | searched in full; read in part |
| The network's security rules for merchants, 4 August 2026 | 8.4.7, one published time frame, of a kind that is not modelled | searched; read in part |
| The network's guide to chargebacks | nothing | not public, not opened |
| 12 CFR 1026.12, 1026.13 and their comments, eCFR issue of 2026-12-22 | the cardholder's side | opened and verified |

### 15.1 Where the card year departs from a source

| The source | What the card year does | Rule |
|---|---|---|
| General rules 6.2.3: a disputed purchase is charged back within 60 days of the cardholder's notice, if the matter is not resolved otherwise and a right exists | decides the claim first and orders after it. A claim that is undecided for more than 60 days breaks this rule | HR-B2, §6 |
| Overview 4.1: each kind has a least and a greatest number of days | one greatest number, no least | HR-B2 |
| Overview 5.2 to 5.6: pre-arbitration, arbitration, appeal | none | HR-B8 |
| Manual 2.8: 30 days of protection for an estimate, counted from the approval | `HOLD_DAYS`, counted from the last change of the approval | §5.2 |
| Manual 3.3.1: a tip for named kinds of purchase, and not after a final approval | for every purchase | HR-B4 |
| Manual 3.15.1 has two conditions and defines neither | §5.2 defines both | HR-B5 |
| Manual 2.20: the bank that bears the loss asks for it | the books return it unasked | HR-B10 |
| Overview 6.1: a cardholder who is credited twice is no case for compliance; how it is put right is not said | the issuer takes its own credit back, once merchant refunds are on the tree. Comment 13(c)(2)-2 allows that after the time limit on two conditions: the credits that remain cover the whole error, and no charge comes from the time between the two. Both hold, since the debit is at most the surplus and falls into the step of the refund | `CHARGEBACK-110` |

## 16. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/chargebacks.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Who credits money that is in dispute** | The dispute, when it ends | The exchange, when it ends | §8. An open dispute would withhold the credited amount a second time, and its slot has no field for what came back meanwhile |
| **What a due test left out** | Stored on the exchange | Worked out again when a dispute credit looks back | The table no longer says what was open on a past due day, or how much of the purchase had been posted by then |
| **Places for it** | Three, with at most 50 days to answer | A place for each due day; a slot kind of its own | An exchange that can stay open for a year would meet twelve due days. No use for such a time is known |
| **How the two areas share a statement** | One figure of disputes for each purchase, `D(p, i, t)` | The terms from which disputes form it | The terms are theirs to change |
| **When `FINAL_COMPLETE` is set** | By any step that posts, once no number is missing | Only by the step that posts the final part | A part that was overtaken fills the gap later, and what comes after that was sent later |
| **Days of a message** | As for payments | By its timestamp, as for a claim | §7 |
| **The new part of a credit** | Stored | Worked out later | After the cut a new purchase is an old one, and the amount posted in the cycle is gone |
| **An answer for another purchase** | Kept, marked, without effect | A dead letter | Intake does not read what the place holds, since the order may come later |
| **Files** | A design, a specs and three examples files of its own | Sections in those of disputes | The version reads as one piece, and two files wait for other areas |

## 17. Requirement Lines

The lines are in `chargebacks-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-CHARGEBACK-…`.

| Section | Lines |
|---|---|
| §1 | 004, 006 to 008, 132 to 134 |
| §4.1 | 001 to 005, 009 to 011, 131 |
| §4.2 | 012 to 026 |
| §4.3 | 027 to 030, 034 to 037 |
| §4.4 | 031, 032, 042 to 046, 121 to 125, 139 |
| §5 | 042 to 048 |
| §6 | 053 to 061 |
| §7 | 062 to 068, 073 |
| §8 | 038 to 041, 069, 074, 075, 128 to 130 |
| §9 | 033, 070 to 072, 076 to 085, 087, 126, 127 |
| §10 | 114 to 116 |
| §11 | 049 to 052, 086, 135 to 137 |
| §12 | 089 to 109, 140 to 147 |
| §13 | 110 to 113, 117 to 120, 138 |
| §15 | 088 |

Lines of the other rules files that end at version 22 because of version 23: `LIFE-008`, `LIFE-054`, `LIFE-079`, `LIFE-105`, `LIFE-112`, `SETTLE-049`, `DISP-011`, `DISP-027`, `DISP-036`, `DISP-042`, `DISP-045`, `DISP-046`, `DISP-049`, `DISP-052`, `DISP-061`, `DISP-062`, `DISP-079`, `DISP-084`, `DISP-096`, `DISP-097`, `DISP-098`, `DISP-102`, `DISP-108`, `DISP-113`, `DISP-114`, `DISP-115`, `DISP-116`, `DISP-118`, `DISP-119`, `DISP-120`, `DISP-121`, `DISP-122`, `DISP-124`, `DISP-126`, `DISP-133`, `DISP-134` and `INTEREST-068`. The lines of this file stand in their place.

## 18. Open Questions

1. Whether issuers credit a purchase that they contested without a complaint, and when. No published text says so.
2. Whether a second ground may reopen money that an answer has taken again.
3. Whether a claim that was denied or withdrawn should bring back the late fee and the interest of the purchase when the merchant's side has let the money go, while an account without a claim keeps them (§8).
4. Whether the time to send an order should differ by ground and have a least number of days.
