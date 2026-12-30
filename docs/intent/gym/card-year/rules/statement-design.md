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

**This is rules version 22.** The documents and specs call the number `R_STATEMENT`; it is written here and nowhere else.

Up to version 8 a statement is one line of text that names what it leaves out, and a late fee, once charged, stays. This version is version 8 with three things more:

- **A page for each statement** with what 12 CFR 1026.7(b) asks for, as far as the card year has the facts (§3), among them the notices of what the minimum payment costs in time and money (§8).
- **A waiver.** The issuer gives back a late fee that it was entitled to charge.
- **A correction.** The issuer says that the payment for a statement was in time after all. The fee goes back, with every later fee that it caused and, if the issuer names an amount, interest.

It adds one record kind, one slot kind with a place for each statement, and two run parameters. It adds no response code, no reason code, no flag bit and no byte of an existing slot kind.

**Beside version 8.** Take a stream without a record of the new kind and run it at version 8 and at this version, all other parameters equal. Egress, every slot that version 8 has and the dead letters are the same, but for the reason of a dead letter addressed behind the table of version 8. The places hold the notices and what counted at each due test, and no money hangs on either.

**No change into it during a run.** The places change `slot_count` (example J61), and a table has one size for the life of a run. The start of a life that applies another version to such a stream, or this version to another stream, is refused.

## 2. Terms

| Term | Meaning |
|---|---|
| Place | The PAGE slot of one statement |
| Fee credit | A record by which the issuer gives back: a waiver or a correction |
| Missed statement | The statement whose minimum payment was not met. A late fee is named by it, not by the statement on which it stands |
| Pass | One walk over an account's places in ascending order, applying what is due (§6.1) |
| Judgement | The rule that says which late fees hold, read from the table alone (§7) |
| Required amount | What a statement asks for once everything wrong in it is taken out (§7.2) |
| Right balance | Its new balance, less the same |
| Counts as missed | Whether a later rule treats the statement's minimum as missed (§7.5) |
| Page | The text of one statement (§9) |

## 3. What It Takes from Regulation Z

Sections are those of 12 CFR Part 1026 (§15). "Slot" names where the figure stands; "text" means that the page works it out.

### 3.1 The contents of a statement, 1026.7(b)

| Paragraph | Asks for | Where it comes from | Since |
|---|---|---|---|
| (1) | previous balance, a credit marked as one | `STATEMENT.previous_balance`; the word "credit" | 1; the word here |
| (2) with 1026.8 | each purchase: amount and date | APPROVAL `posted`, `settled_s` | here, but for parts of a purchase that is listed on another page (§9) |
| | the seller's name and the place | **left out**: the world has a merchant's number and category and no name, and an invented one would look like a fact | — |
| (3) | each credit: amount and, where a delay can cost, the day | PAGE `waived`, `fees_back`, `interest_back` with their days | here |
| | each payment | **left out**: `STATEMENT.payments` holds their sum, and no slot holds a single payment | the sum since 2 |
| (4) | each rate, as Annual Percentage Rate | `AUTH.rate` | 8 |
| (5) | the balance on which interest was charged, and how it was determined | `STATEMENT.interest_sum`; two sentences | 8; the sentences here |
| (6)(i) | charges grouped, near the transactions | text | here |
| (6)(ii) | interest by type of transaction; total of period and year | D1 of `interest-design.md` §5; one type | the totals since 8 |
| (6)(iii) | each fee; total of period and year | `STATEMENT.late_fee` | 3; its day here |
| (7) | a summary of a change in terms, when a notice of one goes with the statement | nothing: no term changes | does not arise |
| (8) | the date by which to pay to avoid interest | `STATEMENT.due_day`, or the sentence that there is none | 8 |
| (9) | an address for notices of billing errors | **left out**: there is no mail and no office | — |
| (10) | closing date and new balance | `STATEMENT.closing_day`, `new_balance` | 1 |
| (11)(i) | due date; the greatest late fee; a penalty rate | `STATEMENT.due_day`; the greater fee parameter; there is no penalty rate | 1; 3 |
| (12)(i)(A) to (D), (F) | the warning; time and cost at the minimum payment; the payment, cost and saving at 36 months | PAGE `notice`, `months`, `months_cost`, `payment_36` | here |
| (12)(i)(E), (iv) | a telephone number for credit counselling | **left out**: it needs real, approved organizations | — |
| (12)(ii) | another warning when the minimum never repays the balance | PAGE `notice` 3, `payment_36` | here |
| (13) | due date, late fee, new balance, minimum and warning close together, the due date on the front of the first page | the order of lines on the page. **Left out**: "front" and type, since a text has neither | here |
| (14) | the last day to pay off a deferred-interest balance | nothing: no balance has deferred interest | does not arise |

The page says at its end what is left off. No text claims that 1026.7(b) is met as a whole, or likeness to the samples of Appendix G: (6), (12)(iii) and (13) ask for it, and the samples G-18(A) to (D) are pictures that were not read.

### 3.2 Giving back

| The regulation | How this version meets it |
|---|---|
| An issuer that credited a payment late, and so caused a charge, credits "the charges imposed" in the next billing cycle (1026.10(c)) | A correction gives back the fee and the later fees it caused, on the day after the step takes it in. When the issuer sends it is outside the rules. Interest goes back in the amount that the issuer names (§6.4) |
| A payment received within 21 days of the statement is not late for any purpose (1026.5(b)(2)(ii)(A)(2), comment 5(b)(2)(ii)-2) | A corrected statement does not count as missed for any rule (§7.5). The mark `PAST_DUE` on a statement that was cut before stays. This is a departure as far as that word goes |
| A late fee is at most the minimum payment that was due immediately before it (1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1) | The required amount, not the printed one, is the cap (§7.2) |
| A higher fee needs an earlier violation of the same type in the six cycles before; a fee that was waived still counts as imposed (comment 52(b)(1)(ii)-1.i) | A waived fee counts towards the repeat amount. A corrected one does not: there was no violation |
| One fee for one event (1026.52(b)(2)(ii)) | Unchanged. The judgement takes fees away and never adds one |
| The totals of fees and interest for the year may, and need not, be lowered by what is given back (comment 7(b)(6)-5) | They are not lowered. What goes back is a credit |

## 4. Records and Bytes

**`FEE_CREDIT`**, `category_code` 22, addressed to a place. The issuer sends it.

| Off | Type | Field | Accepted values |
|---|---|---|---|
| 16 | u32 | `domain_id` | a PAGE slot; it names the missed statement |
| 24 | i64 | `primary_value` | the interest a correction asks for, 0 to 99,999,999; 0 for a waiver |
| 32 | i64 | `secondary_value` | 0 |
| 64 | u32 | `account_slot` | the AUTH slot of the place's account |
| 68 | u8 | `reason` | 1 a waiver, 2 a correction |
| 69 to 127 | | | 0 |

A record that breaks one of these is dead-lettered with reason 11 and `dlq_op_index` 0 (J58). One that is addressed behind the table has reason 8, like any other.

**The id plan.** The places stand behind the approvals, so no id of version 8 moves: `page(a, j) = 1 + 2A + A × C + A × N + a × C + j`, and `slot_count = 1 + A × (2 + 2C + N)`.

**PAGE** has 64 bytes for `statement(a, j)`. "By": I at intake, S at settlement.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 0 | u8 | `asked` | I | bit 0: a waiver was received; bit 1: a correction |
| 1 | u8 | reserved | | |
| 2 | u16 | `waived` | S | what the waiver gave back |
| 4 | u32 | `interest_asked` | I | the interest that the correction asks for |
| 8 | u32 | `interest_back` | S | the interest it gave back |
| 12 | u32 | `fees_back` | S | the late fees it gave back |
| 16 | u32 | `waived_day` | S | the day from which `waived` counts |
| 20 | u32 | `corrected_day` | S | the day from which the statement counts as corrected, and `fees_back` counts |
| 24 | u32 | `interest_day` | S | the day from which `interest_back` counts |
| 28 | u8 | `notice` | S | which notice the page has (§8) |
| 29 | u8 | reserved | | |
| 30 | u16 | `months` | S | months to repay at the minimum |
| 32 | i64 | `counted` | S | the payments that the due test of the statement found |
| 40 | i64 | `months_cost` | S | what is paid in those months |
| 48 | i64 | `payment_36` | S | the payment that repays in 36 months |
| 56 | 8 bytes | reserved | | |

`counted` is what makes a second judgement possible: once a cycle is cut, no other slot tells the payments that came by the due day from those after it. The four figures of the notice can be computed again from the statement and the rate. They are stored so that what the page prints is under the digest like every other figure.

**Run parameters.** `LATE_FEE_FIRST_MAX` and `LATE_FEE_REPEAT_MAX`, manifest lines `late_fee_first_max` and `late_fee_repeat_max`, 0 to 65,535, by default 3,000 and 4,100. A run whose fee amounts are above them is refused before anything is written (J60). This is a guard of the house against a slip and not a legal limit: whoever sets the fee sets the ceiling. It is a ceiling on the amounts of a fee, not on the number of waivers or corrections, which have none.

## 5. Intake

The edge checks what §4 lists. The issuer sets the bit of the reason if it is clear and, for a correction, `interest_asked`. Nothing else changes, no egress is written, and no decision of the window sees the record.

- **The first record of each reason decides.** A second one is accepted and changes nothing, whatever interest it names (J34). A correction can therefore not be amended; interest that was forgotten can go back through a later statement (J40).
- **A record can come at any time**: before its statement is cut, before the due day, for an account that is not open. It waits in its place. If its time never comes, it stays there and gives back nothing (J27, J28).

## 6. Settlement

### 6.1 The passes

A step does for each account what version 8 does: window close, approvals, payments. Then follows a *pass* with the day `p / DAY_NS`, the first day the step can still change. After each closed day `d`, with its additions, tests and closes, follows a pass with the day `d + 1`. The open-to-buy comes last.

A pass goes through the places of the cut statements in ascending order. At each place it looks at the correction first and at the waiver after it. What it gives back counts from the day of the pass: that day's balance is lower by it, and no day before (J49).

So a record that comes after its due day counts from the day of its window, and one that waited counts from the day after that on which its condition was met. Neither depends on the number of TICKs between (J45, J46).

A credit lowers `posted_balance` and nothing else on LEDGER. It is no payment: it meets no minimum by itself. It is no purchase taken back: a free cycle keeps its sum. The fee stays in `cycle_late_fee` and on the statement on which it stands, and a cut statement is never changed.

### 6.2 A correction

It applies when the due day of its statement lies before the day of the pass. It does not wait for a fee: a payment that came in time for the minimum and late for the whole balance costs interest and no fee (J7).

1. If it asks for interest and the next statement is cut, the interest is decided, once and for good (§6.4).
2. The statement counts as corrected from this day.
3. The judgement is made (§7). All fees charged, less all fees that hold, less what went back before, is credited and added to `fees_back` of this place.

If the next statement is not cut, the interest waits for it and is decided by the first pass behind the cut (J8).

### 6.3 A waiver

It applies when a fee above 0 was charged for missing its statement, and gives back what of that fee still holds. That is the whole fee, unless a correction has given back part of it or all (J32, J35). Until there is a fee it waits, to the end of the run if none comes (J28).

A waiver gives back the fee and nothing else. The fee was right, so what followed from it was right: the interest it bore (J49), the next minimum that contained it, and a later fee for missing that minimum (J25).

### 6.4 How much interest goes back

The amount is the issuer's word. The rules do not work it out, and they bound it:

**For every statement `k`, all interest given back by the places of `k` and later statements is at most the interest billed on the statements after `k`.**

What the bound cuts off is not credited; `interest_back` is then below `interest_asked`, and further interest does not revive the rest (J9). The bound looks at every `k` up to the statement and not only at its own: otherwise two corrections with ranges that overlap could return one cent twice. Subtracting everything given back so far would be wrong the other way (J57).

**What stays with the cardholder.** Interest of the running cycle is billed after the correction and is not in its amount.

| Case | Given back | Left with the cardholder |
|---|---|---|
| J1: payment two days late, corrected on 5 March with its interest | 4,942 | 733, the interest of March |
| J3: the same, the fee alone | 2,500 | 3,205 |
| J4: the same, corrected a cycle later with all interest | 5,736 | 0, but not in the next billing cycle |
| J5: corrected after a second fee | 9,042 | 1,078, where 968 would have been right: 110 |
| J39: corrected after the next due day | 8,174 | 888, because the next cycle began charged |

In J1 March was charged from its first day because of the mistake; without it that cycle is free. Of J5's 1,078 the cardholder owes 968 in any case. A second correction, for a later statement, can return what stayed (J40).

### 6.5 The tests and the close

The due test compares the payments of the cycle with the **required amount** of the statement at that moment, which is the printed minimum unless something has been given back. It writes the payments it found into `counted`. A miss sets the mark and charges the lesser of the amount that applies and the required amount. The test of the full balance uses the **right balance** in the same way: who pays what is really left of a statement keeps grace (J38, J41).

At a close the minimum takes the late fee of the cycle less what was given back of *that* fee. A credit for an earlier fee lowers the new balance alone.

## 7. The Judgement

### 7.1 The rule

One rule says which late fees of an account hold. It reads the table, not the stream, and it is made whenever a correction is applied, at each due test and at each close.

*Take the tested statements in ascending order. A statement that is corrected was met. For any other, form the required amount without what is wrong in earlier fees and without interest that was given back. If the payments that counted at its test reach that amount, it was met and its fee is 0. If not, its fee is the one the rules charge for that amount: the first or the repeat amount, by the fees that hold on the six statements before, never above the required amount and never above what was charged.*

**Where it ends.** It ends with the last tested statement. Each statement is judged once in a pass and depends on earlier ones only, so one walk is enough and nothing is repeated until it settles.

What the judgement does not do: it charges nothing, also where a smaller first fee was followed by one that the rules would now make larger; and it does not change a cut statement.

*Worked (J17).* S1's payment of 4,000 entered two days late. S2, S3 and S4 were missed, with a fee of 4,100 each. After a correction for S1 on 26 May:

| Statement | Printed minimum | Required | Counted | Judged | Fee that holds |
|---|---|---|---|---|---|
| S2 | 6,990 | 3,960 | 3,960 | met | 0 |
| S3 | 8,091 | 3,920 | 3,921 | met | 0 |
| S4 | 8,093 | 3,881 | 3,800 | missed | 3,000, a first fee |

Given back are `3,000 + 4,100 + 4,100 + 1,100 = 12,300`, and the account has the 387,319 it would have without the mistake.

### 7.2 The required amount

It is the ordinary formula of the minimum payment on what is left: 0 for a right balance `b` of 0 or less, else the least of `b`, `MAX_AMOUNT` and the greater of 2,500 and `b / 100 + f + i`, truncated. `b` is the new balance less everything in it that was wrong or has gone back; `f` is the statement's fee as far as it holds; `i` its interest less what was returned of it (J56).

- **Which statement interest is returned to.** A place fills the interest of the statement after its own first, then the next one.
- **What a correction finds wrong is wrong from the start.** The judgement takes it out of every later statement, whenever the correction came. So the day of a correction does not decide about the fees: J11 and J12 end alike.
- **Paying the printed minimum is always enough.** The required amount is never above it. Nothing tells the cardholder before the next page that less is required.

### 7.3 A waiver is not a correction

| | Waiver | Correction |
|---|---|---|
| The missed statement | stays missed | counts as met |
| Later fees | stay | are judged again |
| The minimum of a statement that contains the fee | without the fee only for due days on or after the waiver | without the fee always |
| A fee in the next six cycles | the repeat amount | the first amount, if no other fee holds |
| Interest | none | in the amount named, within the bound |

J25 and J12, J29 and J30 set the two side by side.

### 7.4 What is not judged again

- **Payments.** `counted` is what counted when the test was made. The late payment is not moved to the day on which it should have counted. When it entered after the next cut (J23), it counts for the statement after, and the balance between is higher by it.
- **Grace.** A full-balance test that was made stands. If the cardholder leaves a wrong fee unpaid and the correction comes after that due day, the following cycle is charged from its first day although nothing right was owed (J39: 888). If it comes on or before the due day, grace is kept (J38: 0). The interest can go back by its amount; the grace itself cannot, because a sum of daily balances holds no single day.
- **A statement that is corrected** when its payment later comes back. §13 says what the area that brings returned payments needs.

### 7.5 Counts as missed

A rule that asks whether an account missed a payment asks this, and not the mark `PAST_DUE`: *the statement was tested, is not corrected, and `counted` is below its required amount.* The mark says how the test ended on its day and stays. With fee amounts of 0 a miss costs nothing and is one all the same, so the question is not asked of the fee.

No rule of this version asks it. The repeat amount goes by the fees that hold; the page shows the mark and, once, that a payment was in time after all.

### 7.6 One judgement with disputes

An amount that a dispute finds wrong changes later minimums and fees exactly as a wrong late fee does. One rule serves both, in these words: *the cut statements are taken in ascending order; each asks again for what is left when everything wrong in it is taken out; if the payments that count reach that, its fee falls; if not, the least of the fee charged, the new minimum and the first or repeat amount holds; nothing is ever charged; the walk ends at the last statement.* An account has one required amount for a statement, not one for each area.

Three things have to be settled where the two areas meet, because the words leave them open:

| Open | Here | What a dispute can do otherwise |
|---|---|---|
| Which payments count | those that the due test found, `counted` | all payments of the cycle, which the next statement has as a sum. A payment after the due day then meets a reduced minimum. In J13 that would take back 3,000 more if the missing cent had come a day late |
| Which credits a test knows | what a correction finds wrong is wrong from the start; what only went back counts from its day | the credits of the time of each statement |
| Grace and the running cycle | are not judged again (§7.4) | the disputed amount has known days, so it can be taken out of a sum of daily balances. A payment that entered late cannot, without two more sums (§16) |

The area that lands later states the rule once, gives it both sources of what is wrong, and gives back each fee once: all fees charged less all that hold, less what either area gave back before.

## 8. The Notices of the Minimum Payment

The regulation asks how long repayment takes at the minimum payment, what it costs, and which payment repays in 36 months. Appendix M1 says how to estimate. The card year's formula of the minimum and its rate are known exactly, so the estimate is an exact computation in whole cents.

**One month** of a balance `S` at the rate `r`, in hundredths of a percent a year:

1. interest `i = (2 × S × r + 120,000) / 240,000`, truncated: a twelfth of the annual rate, to the nearest cent, half a cent up;
2. payment: the least of `S + i`, `MAX_AMOUNT` and the greater of 2,500 and `(S + i) / 100 + i`, truncated;
3. what is left is the `S` of the next month.

`months` counts them until nothing is left, and `months_cost` adds the payments. The payment for 36 months is the smallest number of cents that leaves nothing after 36 such months (J52 to J54).

| `notice` | When | The page shows |
|---|---|---|
| 0 | the minimum pays the whole balance, or nothing is owed | nothing |
| 1 | 42 months or more, and the 36-month payment is not below the minimum due | warning, time, cost; payment, its cost and the saving at 36 months |
| 2 | less than 42 months, or that payment is below the minimum due | warning, time, cost |
| 3 | the first payment does not exceed the interest | that the minimum never repays the balance; the payment for 36 months and its cost |
| 4 | more than 1,200 months | warning; that it takes more than 100 years |

The time is printed in months below 24 and otherwise in years, six months or more counting as a further year. So 41 months are "3 years", which is why the part on 36 months begins at 42 (J55).

**The method against Appendix M1**

| Part | Whose |
|---|---|
| The account's own formula for the minimum, its own rate, beginning with the statement's new balance | required, (b)(1) to (3) |
| Only minimum payments are made; nothing is added; the rate stays; no grace; the account is not past due | permitted, (b)(4)(i) to (iv), (x) |
| The last payment repays the rest; equal months of a twelfth of a year; the payment on the last day of the month | permitted, (v), (vii), (viii) |
| Interest of a month rounded to the cent; amounts shown to the cent | permitted, (xi), and an option of the clause |
| Half a cent up; 1% truncated; the printed minimum is not used as the first payment | house rules (HR-M17, HR-M18) |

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
The payment due 2028-02-24 counts as received in time.
```

- **Prescribed words** are those of the warnings and the headings that the clause names; the rest is a proposal.
- **A credit stands on the page of the cycle in which its day lies,** also when the statement was cut later (J68). One applied after the last cut of the run is on no page (J48).
- **Purchases in parts.** An approval keeps the sum of its parts and the second of its last change. The page lists it once, whole, where that second lies, and a line *other parts* with the difference to `STATEMENT.purchases`, positive or negative, on each page that a part of it touches (J51). The same line takes up a purchase that a step after midnight posted in the cycle it cut, since the day of the cut alone does not tell it from one posted later that day.
- **The figures can be compared.** For each statement two programs write one list: credits with their days, purchases with day and amount, the rest line, time, cost, 36-month payment and saving, and the totals. The wording is held to worked pages.

## 10. Invariants

V1 to V30, VL1 to VL5, VP1 to VP8 and VI1 to VI6 hold, these in another form:

| Id | In this version |
|---|---|
| V2, V3, V4 | what places gave back is subtracted, on a statement by the days of its cycle |
| V19 | the fee term of the minimum is the cycle's fee as far as it had not been given back at the close |
| V20, V24, V25 | mark and fee are what the test had to find with the credits of its day. `counted` makes V20 exact at every later barrier |
| VI2 | `NO_GRACE` and bit 1 of `grace` by the right balance and `counted`, exact as well |
| VI5 | credits lower the balance from their day on |

Ten are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VM1 | one table | every barrier | One judgement: all fees given back are all fees charged less those that hold; a waived fee holds at 0 here |
| VM2 | one table | every barrier | For every `k` the interest given back by places from `k` on is at most the interest billed after `k` |
| VM3 | one table | every barrier | A place is consistent: nothing given back without its record and its day, no more interest than asked for, no day before its condition |
| VM4 | one table | clean | Nothing waits whose condition is met |
| VM5 | one table | every barrier | A waiver was applied only to a fee that was charged, and gave back at most that fee |
| VM6 | one table | every barrier | `counted` is 0 before the test and at most the payments of the cycle after it |
| VM7 | one table and the ingress | every barrier | Records, days, interest and `counted` of every place equal a count from the ingress |
| VM8 | one table | every barrier | The notice of each cut statement follows from its balance, minimum and rate |
| VM9 | two tables | every pair of barriers | What was received or given back stays as it is |
| VM10 | one table | every barrier | Reserved bytes are 0, and a place whose statement is not cut holds a record at most |

**A restart.** A place holds everything a waiting record needs. A run that stops between the mistake and its correction, or between the correction and the cut its interest waits for, goes on from the table like one that never stopped (J18). A program that keeps received records, or what counted at a test, beside the table passes every comparison without a restart.

## 11. What No Check Can See

- **That a payment was credited late.** Nothing in the stream says so. The correction puts the issuer's word in the place of a stamp that nobody could check; a stamp still moves no money.
- **That the interest named is right.** Inside the bound the amount is unchecked. It can be too small, or return interest that was rightly charged.
- **Late crediting that the issuer does not admit.** 1026.10(c) binds it all the same.
- **Who wrote the record.** Records have a checksum and no signature. A forged stream can waive every fee and return all interest. The loss is bounded by what was charged.
- **Why a fee was waived.**
- **What the page says in words**, and which figures it leaves out. No invariant reads a page.
- **From one table alone**: interest given back below the amount asked for although the bound allowed more, and a payment that `counted` misses when the outcome of the test is the same. With the ingress VM7 finds both.

**Wrong programs that satisfy every invariant.** Each was run as a wrong copy of a model, over random streams and over the examples. An example shows it, and so does the comparison with a right program, on every slot, on the figures of the pages and on whether a run starts. The invariants, with the ingress, say nothing. For the two that keep something beside the table this holds as long as the process is not stopped:

| Wrong program | Shown by |
|---|---|
| The waiver goes before the correction | J33 |
| The places are gone through from the last to the first | J21 |
| The records are kept beside the table | J10 |
| What counted at a test is kept beside the table | J1, J2, J3 |
| A time in years is rounded down | J1, J52, J55 |
| A time is printed in years from 12 months on | J52, J55 |
| A saving below 0 is shown | J50 |
| A credit stands on the page by the cut day | J68 |
| A corrected statement counts as missed | J1, J3, J4 |
| A statement counts as missed when it was marked | J1, J3, J4 |
| A fee above its ceiling starts | J60 |

## 12. Well-Formed Streams

A stream of this version is well formed when it has the properties of version 8 and every fee credit names a statement that is cut before the end of the range, comes after that statement's due day and is the only one of its reason for it; a waiver names a statement whose fee was charged and not yet given back; a correction names one whose payment stands in the stream after the due day, and asks for no more interest than the bound allows.

## 13. How the Area Meets the Others

**The versions under it**

| Version | Meeting point | Example |
|---|---|---|
| 2, payments | A credit is no payment. What a payment counts for is fixed by its place in the stream | J23 |
| 3, late fee | The cap is the required amount; a repeat goes by the fees that hold | J19, J29, J30 |
| 3, a payment credited out of turn | It counts from its own record. A fee charged before it stays unless the issuer corrects it | J44 |
| 4, expiry | Untouched: a credit changes no hold. More open-to-buy can approve a request, whose hold ends as always | J43 |
| 5, request limit | A fee credit is no request and uses no place; the close gives places back as before. A change of version from 4 to 5 inside a run knows no fee credits | J61 |
| 7, parts and reversal | A purchase in parts is listed once. A reversal is no credit on the page: it returns no money | J51 |
| 8, interest | §6.4, §7.4. A cycle that was charged because a wrong fee went unpaid stays charged | J38, J39 |

**What areas that are not under it need.** Nothing of it is written here.

- **Payments kept one by one.** The page can then list each payment with its day, and a returned one. *A statement that is corrected is not tested again when its payment comes back*: otherwise the order of the two records would decide. The issuer gives up at most one fee. `counted` has to be what the test of the statement found, also after a return remakes that test.
- **Disputes.** One judgement (§7.6). A disputed amount and the notice about it are lines of the page. Interest that a dispute gives back enters the sums of §6.4 at the statement before the one that *first billed* it, so a dispute has to say which statement that is.
- **Chargebacks.** Where a network's rule asks for an account in good standing, the question is *counts as missed* (§7.5) and not the mark.
- **Merchant refunds and refunds of a credit balance** are further credits on the page. Old parts of a refund come off the right balance in the same place as here, and the bound at 0 is applied once, at the end. A fee credit after payment is one more way into credit (J37).
- **A second rate.** Interest of a statement is then the sum of two balances, and returned interest is taken from one of them first. 1026.7(b)(14) becomes due with deferred interest. The estimate has two balances in a month and needs the cycles an offer has left; for deferred interest M1 (b)(2) asks for a second attempt. Two such estimates have to be worked by hand before a model.

## 14. House Rules

HR-M1 to HR-M9 belong to `mid-year-rule-design.md`.

| Id | Rule | Value |
|---|---|---|
| HR-M10 | Who can give a fee back | the issuer, by a record; no automatic waiver |
| HR-M11 | Size of a waiver | the whole fee as far as it holds |
| HR-M12 | Number of records | one of each reason for a statement; the first decides |
| HR-M13 | Interest of a correction | the issuer's amount, within the bound of §6.4, decided once |
| HR-M14 | What a correction judges again | all later fees; no payment, no grace, no cut statement |
| HR-M15 | Repeat amount | a waived fee counts, a corrected one does not |
| HR-M16 | Required amount | the ordinary formula without what is wrong or has gone back; it is also the cap of the next fee |
| HR-M17 | Month of an estimate | a twelfth of the annual rate, to the nearest cent, half a cent up |
| HR-M18 | First payment of an estimate | 1% of the balance with the month's interest, plus that interest, not the printed minimum |
| HR-M19 | Estimates that end | at 1,200 months; beyond, a sentence without a figure |
| HR-M20 | A negative saving | is shown as 0. It arises at a rate of 0, where 36 equal payments are rounded up |
| HR-M21 | Totals of the year | keep fees and interest that were given back |
| HR-M22 | Ceiling of the fee amounts | two run parameters, 3,000 and 4,100 by default |
| HR-M23 | Interest on a waived fee | stays |

## 15. Sources

The regulation was opened at the eCFR's versioner service in the issue of 2026-12-22; the hashes are in `../card-year-design.md` §8.2.

| Used for | Source | Grade |
|---|---|---|
| Contents of a statement | 1026.7(b)(1) to (14) with their comments; 1026.8(a) to (c) | opened and verified |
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
| 1026.10(c): finance charges credited in the next billing cycle | The amount the issuer names. Interest of the running cycle is billed after it (§6.4) |
| 1026.10(c), where the issuer does not admit the delay | Nothing happens |
| Comment 5(b)(2)(ii)-2: not late for any purpose | The mark on a cut statement stays; no rule reads it |

## 16. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/statement-completeness.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where a fee credit lives** | A slot for each statement | A flag of the statement; bytes on LEDGER | A cut statement does not change, and a page needs the day of each credit. LEDGER would hold the last one only |
| **What a second judgement knows of payments** | `counted`, stored at the test | The payments of the cycle, on the next statement | A payment after the due day would meet a requirement that it missed |
| **When a correction applies** | At its due day, fee or not | When there is a fee | A lost grace period costs interest without a fee (J7) |
| **Interest of a correction** | A stated amount within a bound | Worked out by the rules | The table holds one sum for a cycle and no single day. Working it out needs two more sums for each running cycle and a record that names the payment and its two days |
| **Range of the bound** | For every `k` up to the statement | The place's own range, with or without all that was given back | The first returns money twice, the second refuses what is due (J57) |
| **Order in a pass** | Ascending places, correction before waiver | As the records came | Two records of one window give one result in either order (J21, J33) |
| **Judging the later fees** | By the rules, from the table | A record of the issuer for each fee | One mistake, one record. A forgotten record would leave a fee that nothing justifies |
| **Grace that a wrong fee cost** | Stays lost | Given back | The charged sum of the next cycle cannot be taken apart (§7.4) |
| **A mark on a cut statement** | Stays | Cleared | A cut statement never changes; V18 |
| **Notices** | Stored in the place | Computed when the page is written | Under the digest a wrong figure is found by every comparison |
| **The first payment of an estimate** | By the formula | The printed minimum | It can hold a late fee and a past cycle's interest, which M1's assumptions leave out |
| **Files** | Three files of its own | Sections in those of versions 3 and 8 | The version reads as one piece |

## 17. Requirement Lines

The lines are in `statement-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-PAGE-…`.

| Section | Lines |
|---|---|
| §1 | 001, 002, 003, 077 |
| §4 | 004 to 023 |
| §5 | 024 to 027, 078, 080 |
| §6.1 | 028 to 030, 045 to 049, 079, 081, 082 |
| §6.2 | 032, 033, 036 to 040 |
| §6.3 | 041 to 044 |
| §6.4 | 034, 035 |
| §6.5 | 050 to 053, 056 to 058, 060 to 062 |
| §7 | 036 to 039, 051 to 055, 059 |
| §7.5 | 074 to 076 |
| §8 | 063 to 073 |
| §9 | 083 to 108 |
| §10 | 031, 109 to 129 |

## 18. Open Questions

1. Whether a word to the cardholder that less is required has a place before the next page.
2. Whether finding a mistake of one's own is a later event in the sense of 1026.5(e).
