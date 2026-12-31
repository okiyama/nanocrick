---
parent: rules
prefix: NC-GYM-CARD-RULES-PAGE
---

# rules — A Complete Statement, and Giving Back a Late Fee

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4), `mid-year-rule-design.md` (rules version 5), `approval-parts-design.md` (rules version 7), `interest-design.md` (rules version 8)
Specs: `statement-specs.md` (`NC-GYM-CARD-RULES-PAGE`)
Examples: `statement-examples.md`
Decision: `../decisions/statement-completeness.md`

## 1. Context

**This is rules version 22.**

Up to version 8 a statement is one line of text that names what it leaves out, and a late fee, once charged, stays. This version is version 8 with three things more:

- **A page for each statement** with what 12 CFR 1026.7(b) asks for, as far as the card year has the facts (§3), among them the notices of what the minimum payment costs in time and money (§8).
- **A waiver.** The issuer gives back a late fee that it was entitled to charge.
- **A correction.** The issuer says that a payment should have counted from an earlier day. The account is put where it would be: the fee goes back, with every later fee and all interest that the delay caused, and grace that was lost through it.

It adds one record kind, one slot kind with a place for each statement, and two run parameters. It adds no response code, no reason code, no flag bit and no byte of an existing slot kind.

**Beside version 8.** Take a stream without a record of the new kind and run it at version 8 and at this version, all other parameters equal. Egress, every slot that version 8 has and the dead letters are the same, but for the reason of a dead letter addressed behind the table of version 8. The places hold the notices, what counted at each due test and two sums for each cycle, and no money hangs on them until a correction comes.

**No change into it during a run.** The places change `slot_count` (example J61), and a table has one size for the life of a run. The start of a life that applies another version to such a stream, or this version to another stream, is refused.

## 2. Terms

| Term | Meaning |
|---|---|
| Place | The PAGE slot of one statement |
| Fee credit | A record by which the issuer gives back: a waiver or a correction |
| Missed statement | The statement whose minimum payment was not met. A late fee is named by it, not by the statement on which it stands |
| Day in the book | The first day whose balance has an amount in it. A payment has that of the first day of the step that takes it in |
| Pass | One look at an account's places, applying what is due (§6.1) |
| Right book | What the account's statements, fees and interest would be with every corrected payment on its right day. It is read from the table (§7) |
| Judgement | The working out of the right book |
| Required amount | What a statement asks for by the right book (§7.2) |
| Right balance | Its new balance by the right book |
| Fee that holds | The late fee for missing a statement by the right book |
| Counts as missed | Whether a later rule treats the statement's minimum as missed (§7.5) |
| Page | The text of one statement (§9) |

## 3. What It Takes from Regulation Z

Sections are those of 12 CFR Part 1026 (§15). "Slot" names where the figure stands; "text" means that the page works it out.

### 3.1 The contents of a statement, 1026.7(b)

| Paragraph | Asks for | Where it comes from | Since |
|---|---|---|---|
| (1) | previous balance, a credit marked as one | `STATEMENT.previous_balance`; the word "credit" | 1; the word here |
| (2) with 1026.8 | each purchase: amount and date of the transaction | APPROVAL `posted`, `request_s` | here, but for parts of a purchase that is listed on another page (§9) |
| | the seller's name and the place | **left out**: the world has a merchant's number and category and no name, and an invented one would look like a fact | — |
| (3) | each credit: amount and, where a delay can cost, the day | PAGE `waived`, `fees_back`, `interest_back` with their days | here |
| | each payment | **left out**: `STATEMENT.payments` holds their sum, and no slot holds a single payment | the sum since 2 |
| (4) | each rate, as Annual Percentage Rate, and with several of them the type of transaction each applies to | `AUTH.rate`. There is one rate and one type, purchases | 8 |
| (5) | the balance on which interest was charged, and how it was determined | `STATEMENT.interest_sum`; two sentences | 8; the sentences here |
| (6)(i) | charges grouped, near the transactions | text | here |
| (6)(ii) | interest by type of transaction; total of period and year | D1 of `interest-design.md` §5; one type | the totals since 8 |
| (6)(iii) | each fee; total of period and year | `STATEMENT.late_fee` | 3; its day here |
| (7) | a summary of a change in terms, when a notice of one goes with the statement | nothing: no term changes | does not arise |
| (8) | the date by which to pay to avoid interest | `STATEMENT.due_day`, or the sentence that there is none | 8 |
| (9) | an address for notices of billing errors | **left out**: there is no mail and no office | — |
| (10) | closing date and new balance | `STATEMENT.closing_day`, `new_balance` | 1 |
| (11)(i) | due date; the greatest late fee; a penalty rate | `STATEMENT.due_day`; the greater fee parameter; there is no penalty rate | 1; 3 |
| (12)(i)(A) to (D), (F) | the warning; time and cost at the minimum payment; the payment, cost and saving at 36 months | PAGE `months`, `months_cost`, `payment_36` | here |
| (12)(i)(E), (iv) | a telephone number for credit counselling | **left out**: it needs real, approved organizations | — |
| (12)(ii) | another warning, and a sentence on paying more, when the minimum never repays the balance | PAGE `payment_36` (§8) | here |
| (12)(v)(B) | no notice is needed after two cycles in a row that were paid in full | not used: the notice is shown | here |
| (13) | due date, late fee, new balance, minimum and warning close together, the due date on the front of the first page | the order of lines on the page. **Left out**: "front" and type, since a text has neither | here |
| (14) | the last day to pay off a deferred-interest balance | nothing: no balance has deferred interest | does not arise |

The page says at its end what is left off. No text claims that 1026.7(b) is met as a whole, or likeness to the samples of Appendix G: (6), (12)(iii) and (13) ask for it, and the samples G-18(A) to (D) are pictures that were not read.

### 3.2 Giving back

| The regulation | How this version meets it |
|---|---|
| An issuer that credited a payment late, and so caused a charge, credits "the charges imposed" in the next billing cycle (1026.10(c)) | A correction gives back the fee, the later fees and the interest that the delay caused (§6.2), from the day of the step that takes it in. When the issuer sends it is outside the rules |
| A payment received within 21 days of the statement is not late for any purpose (1026.5(b)(2)(ii)(A)(2), comment 5(b)(2)(ii)-2) | By the right book the payment is in time for every rule (§7.5). The mark `PAST_DUE` on a statement that was cut before stays. This is a departure as far as that word goes |
| A late fee is at most the minimum payment that was due immediately before it (1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1) | The required amount, not the printed one, is the cap (§7.2) |
| A higher fee needs an earlier violation of the same type in the six cycles before; a fee that was waived still counts as imposed (comment 52(b)(1)(ii)-1.i) | A waived fee counts towards the repeat amount. One that does not hold by the right book does not: there was no violation |
| One fee for one event (1026.52(b)(2)(ii)) | Unchanged. The judgement takes fees away and never adds one |
| The totals of fees and interest for the year may, and need not, be lowered by what is given back (comment 7(b)(6)-5) | They are not lowered. What goes back is a credit |

## 4. Records and Bytes

**`FEE_CREDIT`**, `category_code` 22, addressed to a place. The issuer sends it.

| Off | Type | Field | Accepted values |
|---|---|---|---|
| 16 | u32 | `domain_id` | a PAGE slot; it names the missed statement |
| 24 | i64 | `primary_value` | for a correction the amount of the payment, 1 to 99,999,999; 0 for a waiver |
| 32 | i64 | `secondary_value` | 0 |
| 64 | u32 | `account_slot` | the AUTH slot of the place's account |
| 68 | u8 | `reason` | 1 a waiver, 2 a correction |
| 72 | u32 | `right_day` | for a correction the day in the book that the payment should have had; 0 for a waiver |
| 76 | u32 | `entered_day` | for a correction the day in the book that it has; 0 for a waiver |
| 69 to 71, 80 to 127 | | | 0 |

For a correction `START_DAY <= right_day < entered_day < START_DAY + DAYS` holds. A record that breaks one of these is dead-lettered with reason 11 and `dlq_op_index` 0 (J58). One that is addressed behind the table has reason 8, like any other.

**The id plan.** The places stand behind the approvals, so no id of version 8 moves: `page(a, j) = 1 + 2A + A × C + A × N + a × C + j`, and `slot_count = 1 + A × (2 + 2C + N)`.

**PAGE** has 64 bytes for `statement(a, j)`, and all are used. "By": I at intake, S at settlement.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u32 | `asked` | I | bits 0 to 30: the amount of the correction, 0 while none was received; bit 31: a waiver was received |
| 4 | u16 | `right_day` | I | the first day that the correction names |
| 6 | u16 | `entered_day` | I | the second |
| 8 | u16 | `waived` | S | what the waiver gave back |
| 10 | u16 | `waived_day` | S | the day from which `waived` counts |
| 12 | u16 | `corrected_day` | S | the day from which the correction counts, with `fees_back` and `interest_back` |
| 14 | u16 | `months` | S | bits 0 to 14: months to repay at the minimum, 1,201 for more than 1,200; bit 15: the fee for missing the statement has gone back whole and stays back (§7.3) |
| 16 | u32 | `fees_back` | S | the late fees that the correction gave back |
| 20 | u32 | `interest_back` | S | the interest that it gave back |
| 24 | i64 | `counted` | S | the payments that the due test of the statement found |
| 32 | i64 | `day_sum` | S | of the cycle after the statement: the sum of daily balances from which the right interest follows (§6.4) |
| 40 | i64 | `late_sum` | S | of the same cycle: the sum that it has when grace is lost at the statement's due day, without the unpaid rest |
| 48 | i64 | `months_cost` | S | what is paid in those months |
| 56 | i64 | `payment_36` | S | the payment that repays in 36 months |

A day fits in 16 bits, because `START_DAY` is at most 60,000 and a range has at most 3,660 days.

- **What a later judgement cannot find elsewhere** is in the place. Once a cycle is cut, no other slot tells the payments that came by the due day from those after it, and none holds a balance of a single day. The amount and both days stay, because every later judgement needs them again.
- **The sums are those of the cycle after the statement,** the one that the payment falls in. The last statement of the year has them too, for the running cycle.
- **The three figures of the notice** can be computed again from the statement and the rate. They are stored so that what the page prints is under the digest like every other figure. Which notice a page has follows from them (§8).

**Run parameters.** `LATE_FEE_FIRST_MAX` and `LATE_FEE_REPEAT_MAX`, manifest lines `late_fee_first_max` and `late_fee_repeat_max`, 0 to 65,535, by default 3,000 and 4,100. A run whose fee amounts are above them is refused before anything is written (J60). This is a guard of the house against a slip and not a legal limit: whoever sets the fee sets the ceiling. It is a ceiling on the amounts of a fee, not on the number of waivers or corrections, which have none.

## 5. Intake

The edge checks what §4 lists. The issuer sets bit 31 of `asked` for a waiver, and for a correction the amount and the two days. Nothing else changes, no egress is written, and no decision of the window sees the record.

- **The first record of each reason decides.** A second one is accepted and changes nothing, whatever amount and days it names (J34). A correction can therefore not be amended.
- **A record can come at any time**: before its statement is cut, before the due day, before the day on which its payment enters, for an account that is not open. It waits in its place. If its time never comes, it stays there and gives back nothing (J27, J28).
- **Nothing compares the amount with a payment.** No slot holds a single payment, so the engine takes the record at its word (J73). A checker that reads the ingress can compare (§11).

## 6. Settlement

### 6.1 The passes

A step does for each account what version 8 does: window close, approvals, payments. Then follows a *pass* with the day `p / DAY_NS`, the first day the step can still change. After each closed day `d`, with its additions, tests and closes, follows a pass with the day `d + 1`. The open-to-buy comes last.

A pass first applies all corrections of the account that are due, together, and then goes through the places for waivers. What it gives back counts from the day of the pass: that day's balance is lower by it, and no day before (J49).

So a record that comes after its due day counts from the day of its window, and one that waited counts from the day on which its condition was met. Neither depends on the number of TICKs between (J45, J46).

A credit lowers `posted_balance`. It is no payment: it meets no minimum by itself. It is no purchase taken back. The fee stays in `cycle_late_fee` and on the statement on which it stands, and a cut statement is never changed.

### 6.2 A correction

It applies when the due day of its statement lies before the day of the pass and its `entered_day` is that day or an earlier one (J9). It does not wait for a fee: a payment that came in time for the minimum and late for the whole balance costs interest and no fee (J7).

1. The judgement is made as the account stood, and again with the payments of the corrections that are due on their right days (§7).
2. The fees that held before and hold no longer, without those that were waived, are `fees_back`, and the difference of the right interest of all cut statements is `interest_back`. Both go to the place with the lowest number among those that are corrected now, and both are taken off the balance.
3. The running cycle is set right: `LEDGER.interest_sum` and `LEDGER.grace` become those of the right book. So do the sums in the places.
4. The places are corrected from this day.

**A payment that comes after the correction** can still meet what a statement should have asked for (§7.1). So a step that credits a payment to an account with a place that was corrected in the running cycle makes the judgement again, before and after the payment, and adds what goes back to the lowest such place. No record asks for it (J66).

### 6.3 A waiver

It applies when a fee above 0 was charged for missing its statement, and gives back what of that fee still holds. That is the whole fee, unless a correction has given back part of it or all (J32, J35). Until there is a fee it waits, to the end of the run if none comes (J28).

A waiver gives back the fee and nothing else. The fee was right, so what followed from it was right: the interest it bore (J49), the next minimum that contained it, and a later fee for missing that minimum (J25).

### 6.4 The interest that goes back

Interest is worked out from a sum of daily balances, so the amount and the two days of the payment are enough to say what the sum should have been. For that the place collects two sums while the cycle after its statement runs, day by day like `LEDGER.interest_sum`:

| | Days up to the due day | Days after it |
|---|---|---|
| `day_sum` | the new purchases | the new purchases |
| `late_sum` | the new purchases | the whole balance |

At the close `day_sum` takes the sum that was billed. A correction then finds for each cycle one of three cases:

| The cycle by the right book | Its sum | Example |
|---|---|---|
| began without grace | what it was, less what was too much on each of its days | J57, S3 |
| lost grace at its due day | at most what it was: `late_sum`, less what was too much on the days after the due day, with the unpaid rest of the right balance for every day from the cut up to the due day | J5, J57 |
| kept grace | 0; for the running cycle the `day_sum` collected so far | J1, J8, J77 |

*Too much on a day* is what the old book had in its balance and the right book has not: the payment between its two days, a fee that no longer holds from the day on which it was charged up to its waiver, and interest that is no longer right from the day after its closing day. No sum falls below 0. A second correction starts from the sums as the first has left them (J76).

*Worked (J1).* The payment of 100,000 has the 26 February in the book and should have the 24th. S1 is then paid in full, the cycle after it keeps grace, and its sum falls from 3,715,000 to 0: 2,442 go back beside the fee of 2,500. March began on 2 March with a balance that held all this; by the right book it is free, and nothing is billed for it.

| Case | Given back | More left than without the mistake |
|---|---|---|
| J1: payment two days late, corrected on 5 March | 4,942 | 0 |
| J3: a payment that entered after the next cut | 5,271 | 0 |
| J4: corrected a cycle later | 5,736 | 0, but not in the next billing cycle |
| J5: corrected after a second fee | 9,042 | 0; the 968 of March are right |
| J39: corrected after the next due day | 8,174 | 0 |

An account that carries its balance gets only the part that the delay cost: in J57 that is 243 of interest.

### 6.5 The tests and the close

The due test compares the payments that count for the statement (§7.1) with its **required amount** at that moment, which is the printed minimum unless something has been given back. It writes the payments of the cycle as they are into `counted`. A miss sets the mark and charges the lesser of the amount that applies and the required amount. The test of the full balance uses the **right balance** in the same way: who pays what is really left of a statement keeps grace (J38, J41). A payment that a correction has moved to an earlier statement does not count here once more (J23).

At a close the minimum takes the late fee of the cycle less what was given back of *that* fee. A credit for an earlier fee lowers the new balance alone.

## 7. The Right Book

### 7.1 The rule

One rule says which late fees, which interest and which grace of an account are right. It reads the table, not the stream, and it is made whenever a correction is applied, at each due test and at each close.

*The cut statements are taken in ascending order, each once, from the first to the last, and the one whose payment entered late is among them. Each is judged by what it asks for without what is wrong in it, against the payments that count for it, that payment on its right day included. The late fee for missing it falls to what is still due for it, and grace that was lost comes back where the payments suffice. Then the running cycle is set right, and with that the judging ends.*

**Which payments count for a statement**

- The payments that its due test found, with every corrected payment on its right day: added where the right day lies between the statement's closing and due day, and taken off where the entered day does.
- A statement that **asked for too much** is met as well when all payments up to the next cut reach what it should have asked for. The cardholder was asked for a wrong amount; a payment that came after the due day is not held against him (J40, J66). This holds for the later statements alone. The one whose payment entered late asked for the right amount, and it is met by the amount and the right day that the record names, not by other payments that came after its due day (J74). Nor does it hold where the minimum is the same with and without what was wrong (J75).

**Where it ends.** Each statement depends on earlier ones only, so one walk is enough and nothing is repeated until it settles. After the last cut statement the running cycle has its marks and its sum, and version 8's rules go on as if the payment had come on its day.

*Worked (J17).* S1's payment of 4,000 entered two days late. S2, S3 and S4 were missed, with a fee of 4,100 each. After a correction for S1 on 26 May:

| Statement | Printed minimum | Required | Counted | Judged | Fee that holds |
|---|---|---|---|---|---|
| S2 | 6,990 | 3,960 | 3,960 | met | 0 |
| S3 | 8,091 | 3,920 | 3,921 | met | 0 |
| S4 | 8,093 | 3,881 | 3,800 | missed | 3,000, a first fee |

Given back are `3,000 + 4,100 + 4,100 + 1,100 = 12,300`, and the account has the 387,319 it would have without the mistake.

### 7.2 The required amount

It is the ordinary formula of the minimum payment on the right balance `b`: 0 when `b` is 0 or less, else the least of `b`, `MAX_AMOUNT` and the greater of 2,500 and `b / 100 + f + i`, truncated. `f` is the statement's fee as far as it holds and was not waived; `i` its right interest (J56).

- **The right balance** adds up the purchases, the payments, the fees that hold and the right interest of all statements up to this one. A corrected payment is taken off already where its right day is not after the closing day.
- **What a correction finds wrong is wrong from the start.** The judgement takes it out of every later statement, whenever the correction came. So the day of a correction does not decide about the fees: J11 and J12 end alike.
- **Paying the printed minimum is always enough.** The required amount is never above it. Nothing tells the cardholder before the next page that less is required.

### 7.3 What it never does

- **It charges nothing.** No fee, no interest and no loss of grace is ever more by the right book than it was: a fee that holds is at most what was charged (J65). Where a payment that was moved away had helped to pass a later test, the statement counts as missed and no fee follows (J71).
- **It takes nothing back.** A fee that has gone back whole does not hold again when a second correction moves another payment away (J72). Bit 15 of `months` says so.
- **It changes no byte of a cut statement.** The mark `PAST_DUE` stays, and so do the fee and the interest printed there.

**A waiver is not a correction.**

| | Waiver | Correction |
|---|---|---|
| The missed statement | stays missed | is judged with the payment on its right day |
| Later fees | stay | are judged again |
| The minimum of a statement that contains the fee | without the fee only for due days on or after the waiver (J69) | without the fee always |
| A fee in the next six cycles | the repeat amount | the first amount, if no other fee holds |
| Interest and grace | stay | are set right |

J25 and J12, J29 and J30 set the two side by side.

### 7.4 How exact it is

**The account ends where it would be without the mistake, to the cent, as long as no balance is below 0 on any day; otherwise the cardholder owes less than without the mistake. He never owes more, but for the ceiling of `interest_back`.**

- **Below 0.** Version 8 counts a day in credit as 0, so a sum of such days does not say what they would have been with a moved payment. The cardholder then owes less, or the same (J37).
- **Kindness.** Two rules above leave the cardholder better off than without the mistake, also where no balance was below 0: a late payment counts for a statement that asked for too much, and nothing is charged afterwards (J71, J72).
- **A record that does not tell the truth.** An amount that no payment had is worked with as if one had had it (J73). The error is the issuer's, and so is the loss. A forged record is no worse than a forged waiver: it can give back what was charged and no more.
- **The ceiling.** A place gives back at most 4,294,967,295 cents of interest (`PAGE-034`). What a delay cost beyond these 42.9 million dollars stays with the cardholder.
- **A result below 0** does not arise. Every fee, every sum and every loss of grace is at most what it was before, so no part of what goes back is negative.

### 7.5 Counts as missed

A rule that asks whether an account missed a payment asks this, and not the mark `PAST_DUE`: *the statement was tested, and by the right book its minimum was not met.* The mark says how the test ended on its day and stays. With fee amounts of 0 a miss costs nothing and is one all the same, so the question is not asked of the fee.

A corrected statement can count as missed, when the payment is on its right day and still too small or still late. No rule of this version asks the question. The repeat amount goes by the fees that hold; the page shows the mark and, once, from which day a payment counts after all.

### 7.6 One judgement with disputes

An amount that a dispute finds wrong changes later minimums, fees, interest and grace exactly as a wrong late fee does. One rule serves both, the one of §7.1: *in ascending order, each statement once, from the first that the mistake touches, without what is wrong in it, against all payments up to the next cut; the fee falls to what is still due; grace comes back; then the running cycle; there it ends.* A step that credits a payment afterwards judges again. An account has one required amount for a statement, not one for each area.

What a correction has and a dispute has not:

| | A correction | A dispute |
|---|---|---|
| What is wrong | the day of a payment | an amount on a statement |
| The first statement that the mistake touches | the one whose payment entered late. It asked for the right amount and is judged by the payments that count by its due day | the one that shows the amount; for a payment that was never credited, the one that the payment was for. All payments up to the next cut count |
| A payment | leaves the cycle in which it entered | stays where it is |

The area that lands later states the rule once, gives it both sources of what is wrong, and gives back each fee and each cent of interest once.

## 8. The Notices of the Minimum Payment

The regulation asks how long repayment takes at the minimum payment, what it costs, and which payment repays in 36 months. Appendix M1 says how to estimate. The card year's formula of the minimum and its rate are known exactly, so the estimate is an exact computation in whole cents.

**One month** of a balance `S` at the rate `r`, in hundredths of a percent a year:

1. interest `i = (2 × S × r + 120,000) / 240,000`, truncated: a twelfth of the annual rate, to the nearest cent, half a cent up;
2. payment: the least of `S + i`, `MAX_AMOUNT` and the greater of 2,500 and `(S + i) / 100 + i`, truncated;
3. what is left is the `S` of the next month.

`months` counts them until nothing is left, and `months_cost` adds the payments. The payment for 36 months is the smallest number of cents that leaves nothing after 36 such months (J52 to J54). A place holds the figures that its page shows and 0 for the others, so the notice follows from them:

| Notice | `months` | `payment_36` | When | The page shows |
|---|---|---|---|---|
| none | 0 | 0 | the minimum pays the whole balance, or nothing is owed | nothing |
| 1 | 1 to 1,200 | above 0 | 42 months or more, and the 36-month payment is not below the minimum due | warning, time, cost; payment, its cost and the saving at 36 months |
| 2 | 1 to 1,200 | 0 | less than 42 months, or that payment is below the minimum due | warning, time, cost |
| 3 | 0 | above 0 | the first payment does not exceed the interest | that the minimum never repays the balance, and that paying more costs less; the payment for 36 months and its cost |
| 4 | 1,201 | 0 | more than 1,200 months | warning; that it takes more than 100 years |

The time is printed in months below 24 and otherwise in years, six months or more counting as a further year. So 41 months are "3 years", which is why the part on 36 months begins at 42 (J55).

**The method against Appendix M1**

| Part | Whose |
|---|---|
| The account's own formula for the minimum, its own rate, beginning with the statement's new balance | required, (b)(1) to (3) |
| Only minimum payments are made; nothing is added; the rate stays; no grace; the account is not past due | permitted, (b)(4)(i) to (iv), (x) |
| The last payment repays the rest; equal months of a twelfth of a year; the payment on the last day of the month | permitted, (v), (vii), (viii) |
| Interest of a month rounded to the cent; amounts shown to the cent | permitted, (xi), and an option of the clause |
| Half a cent up; 1% truncated; the printed minimum is not used as the first payment; the payment for 36 months is the least that repays, not the nearest cent | house rules (HR-W8, HR-W9, HR-W17) |

**What the estimate leaves out against what the card year computes.** The card year charges a sum of daily balances over 28 to 31 days and 365, truncates, and gives grace; the estimate has equal months, rounds and has no grace. The printed minimum can hold a late fee and interest of a past cycle; the estimate begins with 1% and the month's interest. On the page of S2 in J1, whose minimum of 5,491 holds a fee, that gives 30 months. M1 tolerates a difference of two months, or the same printed year; no comparison with a real run at minimum payments was made, because a run holds no such months.

**Notice 3 and 4** need a balance above a thousand million cents, since only there can `MAX_AMOUNT` cut the minimum below 1% and interest (at a rate of 100%; at 0% from ten thousand million on). Where it does not cut, the balance falls by about 1% a month and at most 1,155 months are needed. Notice 4 is a departure: the clause asks for a figure.

## 9. The Page

At this version `report statements` prints a page for each statement, at every earlier one the line it always printed. The page is a function of an exported table and the manifest. No slot and no digest depends on it.

The page of S2 in J1, whose payment was credited two days late:

```
STATEMENT OF ACCOUNT 1, CYCLE 2, 2028-02-02 TO 2028-03-01
Payment due date                2028-03-24
Minimum payment due             $54.91
Late fee                        up to $41.00 if the minimum is not received by then
New balance                     $549.42
Minimum Payment Warning: If you make only the minimum payment each period, you will
pay more in interest and it will take you longer to pay off your balance.
  Paying only the minimum: about 3 years, $730.96 in total.
  This rests on the new balance above, on nothing being added to it, and on only
  minimum payments being made.
Annual Percentage Rate          24.00%
Paying the new balance by the due date does not avoid interest on it: interest is
charged for each day of the next cycle at whose end it is unpaid.
The minimum payment due 2028-02-24 was not received by that day.

Previous balance                $1,000.00
PURCHASES
  2028-02-05  merchant 7  category 5411                        $500.00
PAYMENTS AND CREDITS
  Payments received in this period                          -$1,000.00
FEES
  2028-02-25  late fee                                          $25.00
  Total fees for this period    $25.00
INTEREST CHARGED
  Interest Charge on purchases  $24.42
  Total interest for this period $24.42
2028 TO DATE   Total fees $25.00   Total interest $24.42
Balance Subject to Interest Rate  $37,150.00, the sum of the daily balances
  Each day's balance is what was owed at its end, new purchases included. The part of
  the previous balance that was paid by the due date is left out.
LEFT OFF THIS STATEMENT: sellers' names and places, an address for billing errors,
a telephone number for credit counselling, the dates of single payments
```

The lines add up: `100,000 + 50,000 − 100,000 + 2,500 + 2,442 = 54,942`. On the page of S3 the correction shows:

```
PAYMENTS AND CREDITS
  Payments received in this period                            -$500.00
  2028-03-05  late fees given back, payment due 2028-02-24     -$25.00
  2028-03-05  interest given back, payment due 2028-02-24      -$24.42
$1,000.00 of the payments count from 2028-02-24, for the payment due 2028-02-24.
```

- **Prescribed words** are those of the warnings and the headings that the clause names; the rest is a proposal.
- **A credit stands on the page of the cycle in which its day lies,** also when the statement was cut later (J68), and on that page alone when its day is a closing day (J70). What a later payment adds to a correction (J66) stands under the day of the correction. One applied after the last cut of the run is on no page (J48).
- **A purchase has the day on which it was made,** that of `request_s`, as 1026.8(a)(1) asks for a purchase in person. `settled_s`, the second of the posting, decides on which page it stands. For orders by mail, telephone or internet the posting date is allowed (comment 8(a)-3.iii); the world does not say which purchases those are.
- **What a correction adds to a page** is one line with the amount and the day from which it counts, also when no money goes back (J22).
- **Purchases in parts.** An approval keeps the sum of its parts and the second of its last change. The page lists it once, whole, where that second lies, and a line *other parts* with the difference to `STATEMENT.purchases`, positive or negative, on each page that a part of it touches (J51). The same line takes up a purchase that a step after midnight posted in the cycle it cut, since the day of the cut alone does not tell it from one posted later that day.
- **The figures can be compared.** For each statement two programs write one list: credits with their days, purchases with day and amount, the rest line, time, cost, 36-month payment and saving, and the totals. The wording is held to worked pages.

## 10. Invariants

V1 to V30, VL1 to VL5, VP1 to VP8 and VI1 to VI6 hold, these in another form. *Late correction* means one that was applied after the day in question; what a test had to find on its day can then no longer be read from the table exactly.

| Id | In this version |
|---|---|
| V2, V3, V4 | what places gave back is subtracted, on a statement by the days of its cycle |
| V19 | the minimum is that of the fee that held at the close; after a late correction it lies between those with the fee that holds now and with the fee as charged |
| V20, V24, V25 | mark and fee are what the right book asks for at the test, from `counted`. After a late correction only the marks and fees without a test are judged |
| VI2 | `NO_GRACE` of a cut statement by the right balance and the payments that count, as V20; `LEDGER.grace` always by the right book |
| VI3 | a missed minimum goes with lost grace, but not where a payment after the due day gave grace back |
| VI5 | the sums in the places and of the running cycle are those of a count from the ingress, day by day, with each corrected payment on its right day; at most those where a balance was below 0 |
| VI6 | bit 1 of `grace` can fall within a cycle in which a correction was applied |

Eleven are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VM1 | one table | every barrier | One judgement: all fees given back are all fees charged less those that hold; a waived fee holds at 0 here. Bit 15 of `months` is set exactly where a fee was charged and none holds |
| VM2 | one table | every barrier | All interest given back is all interest billed less the right interest of the cut statements |
| VM3 | one table | every barrier | A place is consistent: amount and days together, nothing given back without its record and its day, no day before its condition |
| VM4 | one table | clean | Nothing waits whose condition is met |
| VM5 | one table | every barrier | A waiver was applied only to a fee that was charged, and gave back at most that fee |
| VM6 | one table | every barrier | `counted` is 0 before the test and at most the payments of the cycle after it |
| VM7 | one table and the ingress | every barrier | Records, days and `counted` of every place equal a count from the ingress |
| VM8 | one table | every barrier | The notice of each cut statement follows from its balance, minimum and rate |
| VM9 | two tables | every pair of barriers | What was received or given back stays as it is; `fees_back` and `interest_back` can rise while the cycle of their correction runs; the sums of a cut cycle never rise |
| VM10 | one table | every barrier | A place whose statement is not cut holds a record at most |
| VM11 | one table | every barrier | The sums fit the statements: `day_sum` is the sum that was billed, or less after a correction, and 0 for a cycle that kept grace; with grace lost at the due day it is `late_sum` and the unpaid rest |

**A restart.** A place holds everything a waiting record and a later judgement need. A run that stops between the mistake and its correction goes on from the table like one that never stopped (J10, J18). A program that keeps the records, the sums, or what counted at a test beside the table passes every comparison without a restart.

## 11. What No Check Can See

- **That a payment was credited late.** Nothing in the stream says so. The correction puts the issuer's word in the place of a stamp that nobody could check; a stamp still moves no money.
- **From the table, that such a payment stands in the stream.** With the ingress it can be seen whether the account has a payment of that amount on `entered_day`; no invariant asks it, because the rules take the record at its word (J73).
- **Late crediting that the issuer does not admit.** 1026.10(c) binds it all the same.
- **Who wrote the record.** Records have a checksum and no signature. A forged stream can give back every fee and all interest. The loss is bounded by what was charged.
- **Why a fee was waived.**
- **What the page says in words**, and which figures it leaves out. No invariant reads a page.
- **From one table alone**: a payment that `counted` misses when the outcome of the test is the same, a day of the record that changes nothing, and a sum that is wrong after a correction. With the ingress VM7 finds the first two and VI5 the third.

**Wrong programs that satisfy every invariant.** Each was run as a wrong copy of a model, over random streams and over the examples. An example shows it, and so does the comparison with a right program, on every slot, on the figures of the pages and on whether a run starts. The invariants, with the ingress, say nothing. For the four that keep something beside the table this holds as long as the process is not stopped:

| Wrong program | Shown by |
|---|---|
| The first day may lie before the range | J58 |
| The corrected statement counts as met whatever the amount | J74 |
| A payment after the due day counts for the corrected statement itself | J74 |
| A payment after the due day counts although no less is asked for | J75 |
| The waiver goes before the correction | J33 |
| The credit stands in the place of the last statement | J21 |
| The records are kept beside the table | J1, J10, J23 |
| What counted at a test is kept beside the table | J2, J6, J8 |
| The sums are kept beside the table | J10, J18, J41 |
| The sum after the due day is kept beside the table | J57 |
| A time in years is rounded down | J1, J52, J55 |
| A time is printed in years from 12 months on | J52, J55 |
| A saving below 0 is shown | J50, J68, J70 |
| A purchase has the day on which it was posted | J51 |
| A credit stands on the page by the cut day | J68 |
| A credit of a closing day stands on two pages | J70 |
| An open approval is listed as a purchase | J78 |
| A statement counts as missed when it was marked | J1, J3, J4 |
| A corrected statement never counts as missed | J74 |
| A fee above its ceiling starts | J60 |

## 12. Well-Formed Streams

A stream of this version is well formed when it has the properties of version 8 and every fee credit names a statement that is cut before the end of the range, comes after that statement's due day and is the only one of its reason for it; a waiver names a statement whose fee was charged and not yet given back; a correction names the amount and both days of a payment of the account that stands in the stream after that due day.

## 13. How the Area Meets the Others

**The versions under it**

| Version | Meeting point | Example |
|---|---|---|
| 2, payments | A credit is no payment. What a payment counts for is fixed by its place in the stream, until a correction names another day | J23 |
| 3, late fee | The cap is the required amount; a repeat goes by the fees that hold | J19, J29, J30 |
| 3, a payment credited out of turn | It counts from its own record. A fee charged before it stays unless the issuer corrects it | J44 |
| 4, expiry | Untouched: a credit changes no hold. More open-to-buy can approve a request, whose hold ends as always | J43 |
| 5, request limit | A fee credit is no request and uses no place; the close gives places back as before. A change of version from 4 to 5 inside a run knows no fee credits | J61 |
| 7, parts and reversal | A purchase in parts is listed once. A reversal is no credit on the page: it returns no money | J51 |
| 8, interest | §6.4, §7.4. A cycle that was charged because a wrong fee went unpaid is free again | J38, J39 |

**What areas that are not under it need.** Nothing of it is written here.

- **Payments kept one by one.** The page can then list each payment with its day, and a returned one. A returned payment is one more amount that moves: it leaves its day and gets none. *A fee that has gone back does not hold again when the payment comes back* (§7.3): otherwise the order of the two records would decide. `counted` has to be what the test of the statement found, also after a return remakes that test.
- **Disputes.** One judgement (§7.6). A disputed amount and the notice about it are lines of the page. A credited amount is too much on each day (§6.4) from the one on which it was posted, so a dispute has to say which day that is, and both sums of a place have to know which of their purchases are disputed.
- **Chargebacks.** Where a network's rule asks for an account in good standing, the question is *counts as missed* (§7.5) and not the mark.
- **Merchant refunds and refunds of a credit balance** are further credits on the page. Old parts of a refund come off the right balance in the same place as here. A fee credit after payment is one more way into credit (J37).
- **A second rate.** Interest of a statement is then that of two balances, each with sums of its own in the place, and a moved payment has to be split between them as it was when it was credited. 1026.7(b)(14) becomes due with deferred interest. The estimate has two balances in a month and needs the cycles an offer has left; for deferred interest M1 (b)(2) asks for a second attempt. Two such estimates have to be worked by hand before a model.

## 14. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-W1 | Who can give a fee back | the issuer, by a record; no automatic waiver |
| HR-W2 | Size of a waiver | the whole fee as far as it holds |
| HR-W3 | Number of records | one of each reason for a statement; the first decides |
| HR-W4 | Interest of a correction | worked out from the amount and the two days that the issuer names |
| HR-W5 | What a correction judges again | all later fees, interest and grace; no cut statement and no mark |
| HR-W6 | Repeat amount | a waived fee counts, one that does not hold by the right book does not |
| HR-W7 | Required amount | the ordinary formula without what is wrong or has gone back; it is also the cap of the next fee |
| HR-W8 | Month of an estimate | a twelfth of the annual rate, to the nearest cent, half a cent up |
| HR-W9 | First payment of an estimate | 1% of the balance with the month's interest, plus that interest, not the printed minimum |
| HR-W10 | Estimates that end | at 1,200 months; beyond, a sentence without a figure |
| HR-W11 | A negative saving | is shown as 0. It arises at a rate of 0, where 36 equal payments are rounded up |
| HR-W12 | Totals of the year | keep fees and interest that were given back |
| HR-W13 | Ceiling of the fee amounts | two run parameters, 3,000 and 4,100 by default |
| HR-W14 | Interest on a waived fee | stays |
| HR-W15 | A payment after the due day | counts for a statement that asked for too much, up to the next cut; not for the corrected statement itself |
| HR-W16 | After a correction | nothing is charged later that was not charged on its day |
| HR-W17 | Payment for 36 months | the least number of cents that repays |

## 15. Sources

The regulation was opened at the eCFR's versioner service in the issue of 2026-12-22; the hashes are in `../card-year-design.md` §8.2.

| Used for | Source | Grade |
|---|---|---|
| Contents of a statement | 1026.7(b)(1) to (14) with their comments; 1026.8(a) to (c); comments 8(a)-3, -4 | opened and verified |
| Notices of the minimum payment | 1026.7(b)(12); comments 7(b)(12)-1 and on (i)(F); Appendix M1 | opened and verified |
| An example of a repayment estimate | Appendix M2 | opened and verified; its figures are not reproduced, since its minimum payment has another formula |
| Forms | Appendix G, its text | opened and verified; the samples G-18(A) to (D) are pictures and **not read** |
| Late crediting | 1026.10(a), (c), (d) and comments on (a) | opened and verified |
| Timely payment, and inaccuracy through a later event | 1026.5(b)(2), (e); comment 5(b)(2)(ii)-2, 5(e)-1 | opened and verified |
| Late fees | 1026.52(b); comments 52(b)(1)(ii)-1, 52(b)(2)(i)-1, 52(b)(2)(ii)-1 | opened and verified |
| Totals of the year | comment 7(b)(6)-3, -5 | opened and verified |

How often issuers waive a fee, or on what grounds, was not searched for.

### 15.1 Where the card year departs from the source

| The regulation | What the card year does |
|---|---|
| 1026.7(b)(2) with 1026.8(a)(1)(ii): sellers and places | Merchant number and category |
| 1026.7(b)(3): each payment | Their sum |
| 1026.7(b)(9): an address for billing errors | Left out |
| 1026.7(b)(12)(i)(E), (iv): a counselling number | Left out |
| 1026.7(b)(12): a time for every balance that is repaid at all | None above 1,200 months |
| 1026.7(b)(6), (12)(iii), (13): form | Order of lines only; no likeness is claimed |
| 1026.9(a), no content of a statement: billing rights | No text |
| 1026.10(c): the credit in the next billing cycle | When the issuer sends the correction. The rules set no term for it (J4) |
| 1026.10(c), where the issuer does not admit the delay | Nothing happens |
| Comment 5(b)(2)(ii)-2: not late for any purpose | The mark on a cut statement stays; no rule reads it |

## 16. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/statement-completeness.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where a fee credit lives** | A slot for each statement | A flag of the statement; bytes on LEDGER | A cut statement does not change, and a page needs the day of each credit. LEDGER would hold the last one only |
| **What a second judgement knows of payments** | `counted`, stored at the test, and the payments of the whole cycle for a statement that asked for too much | `counted` alone; the whole cycle always | The first holds a payment against a cardholder who was asked for a wrong amount, and gives two readings with disputes. The second would let the late payment itself meet its statement without a correction |
| **When a correction applies** | At its due day, fee or not | When there is a fee | A lost grace period costs interest without a fee (J7) |
| **Interest of a correction** | Worked out by the rules, from the amount and the two days of the payment | An amount that the issuer states, at most what was billed after the statement | The stated amount rests on a word that nobody can check, leaves the interest of the running cycle with the cardholder, and returns interest that an account with a balance owed anyway |
| **What the place gives up for the two sums** | Every byte is used; days have 16 bits, the amount shares a word with a mark, and the notice follows from its figures | `months_cost` and `payment_36` worked out when the page is written | A wrong figure of the notice would then be found by comparing pages alone, and by no invariant |
| **Several corrections in one pass** | Together, from one old book to one new one | One after the other | The order of two records would decide which place holds what (J21) |
| **What a later payment gives back** | Is added to the place that was corrected last | Stays with the issuer; a day of its own | The first would leave a fee that the rule does not hold. A place has room for one day, and both are credits for one mistake |
| **An amount that no payment had** | The record is worked with | Refused; given back nothing | No slot holds a single payment, so the engine cannot tell (§5) |
| **Judging the later fees** | By the rules, from the table | A record of the issuer for each fee | One mistake, one record. A forgotten record would leave a fee that nothing justifies |
| **Grace that the mistake cost** | Given back | Stays lost | 1026.10(c) asks for the charges imposed, and the interest of the running cycle is one (J39) |
| **A fee that has gone back** | Stays back | Can hold again after a second correction | A cardholder who was told that a fee went back would be charged for it a second time (J72) |
| **A mark on a cut statement** | Stays | Cleared | A cut statement never changes; V18 |
| **Date of a purchase** | The day of the request | The day of the posting; both | Comment 8(a)-3.i asks for the day of the purchase. The posting date is allowed only for some orders, and two dates have to be named each |
| **Notices** | Stored in the place | Computed when the page is written | Under the digest a wrong figure is found by every comparison |
| **The first payment of an estimate** | By the formula | The printed minimum | It can hold a late fee and a past cycle's interest, which M1's assumptions leave out |
| **Files** | Three files of its own | Sections in those of versions 3 and 8 | The version reads as one piece |

## 17. Requirement Lines

The lines are in `statement-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-PAGE-…`.

| Section | Lines |
|---|---|
| §1 | 001, 002, 003, 077 |
| §4 | 004 to 023, 130, 131 |
| §5 | 024 to 027, 078, 080 |
| §6.1 | 028 to 030, 045 to 049, 079, 081, 082 |
| §6.2 | 032, 035 to 040, 134, 135 |
| §6.3 | 041 to 044 |
| §6.4 | 033, 034, 132, 133 |
| §6.5 | 050 to 053, 056 to 058, 060 to 062 |
| §7 | 036 to 039, 051 to 055, 059, 136, 140 |
| §7.5 | 074 to 076 |
| §8 | 063 to 073 |
| §9 | 083 to 108 |
| §10 | 031, 109 to 129, 137 to 139 |

## 18. Open Questions

1. Whether a word to the cardholder that less is required has a place before the next page.
2. Whether finding a mistake of one's own is a later event in the sense of 1026.5(e).
