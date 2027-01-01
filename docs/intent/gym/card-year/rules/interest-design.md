---
parent: rules
prefix: NC-GYM-CARD-RULES-INTEREST
---

# rules — Interest (rules version 8)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4, the expiry of an approval), `mid-year-rule-design.md` (rules version 5, the request limit), `stand-in-design.md` (rules version 6, the network answers for a late issuer), `approval-parts-design.md` (rules version 7, reversal and clearing in parts)
Specs: `interest-specs.md` (`NC-GYM-CARD-RULES-INTEREST`)
Examples: `interest-examples.md`
Decision: `../decisions/interest.md`

## 1. Context

Up to version 7 a card balance costs nothing but late fees. Version 8 is version 7 with interest:

- An account has one balance and one annual rate, fixed when it is opened.
- Interest is charged once per billing cycle, at the close, on the sum of the balances at the end of each day of the cycle. New purchases are in that balance from the day on which they are posted.
- An account that pays its statements in full pays none. It loses this grace at the due day of a statement that is not paid in full, and has it again from the cycle after one whose statement is paid in full.

Version 8 adds two payload bytes on an opening, one field on AUTH, two on LEDGER, one on STATEMENT and one bit of `STATEMENT.flags`. It adds no record kind, no run parameter, no response code, no reason code and no slot. "Version 8" as a mark means every run with `R >= 8`, as `rules-design.md` §1 says for the other versions.

**Beside version 7.** Take a stream in which every opening has a rate of 0, and run it with `R = 7` and with `R = 8`, all other parameters equal. The two runs have the same egress and dead letters. Their tables differ in the bytes that version 8 claims and nowhere else: the sums and the marks of grace are kept at a rate of 0 too (example E44).

**A version for a whole run.** A manifest names 8 for the whole of a run, and no run changes into it. A program that is asked to apply another version to a stream whose manifest names 8, or version 8 to a stream whose manifest names another, refuses. The table of an earlier version cannot say what a first charged cycle needs: it has no rate, because an opening with one is dead-lettered there; it has no sum of the days that have passed; and it has no mark that says whether the last statement was paid in full. The one change inside a run that these rules define stays that from 4 to 5 (`mid-year-rule-design.md` §9). A year with two manifests changes from 4 to 5 or from 5 to 6 (`year-change-design.md`), and neither to 8 nor from it.

## 2. Terms

| Term | Meaning |
|---|---|
| Rate | `AUTH.rate`: hundredths of a percent a year. 2,499 is 24.99% |
| Cent-day | One cent owed for one day; the unit of `interest_sum` |
| Charged, free | Of the current cycle of an account: *charged* while `LEDGER.grace` is not 0, *free* while it is 0. Of a cycle whose statement is cut: charged when that statement or the one before it carries `NO_GRACE` |
| Full-balance test | The check, on a statement's due day, that the whole `new_balance` has been credited (§6.3) |
| Added amount | Of an approval in a step: what the post rule adds to its `posted`, the `d` of `approval-parts-design.md` §7. It is one part, several that came in one window, or nothing |
| Fresh | Of a step and an account: the sum of the added amounts over the account's approvals |
| Posting day | Of an added amount: the day in which the window of its step ends, `(S − 1) / DAY_NS`. A window that ends at 00:00 UTC ends the day before (HR-26) |

A step at time `S` *closes* the days `d` with `p / DAY_NS <= d < S / DAY_NS`, where `p` is the step before (`rules-design.md` §6.1).

## 3. What It Takes from Regulation Z

The sections are those of 12 CFR Part 1026 (§13).

| The regulation | How version 8 meets it |
|---|---|
| A payment that satisfies the terms of a grace period and arrives within 21 days of the statement costs no interest (1026.5(b)(2)(ii)(B)(1)) | Grace ends with `due_day`, which is at least `cut_day + 21` (`rules-design.md` §6.4) |
| When grace is lost, no interest on days in cycles before the most recent one (1026.54(a)(1)(i)) | The sum starts at 0 at each close, and a cycle that ends free drops its sum |
| When grace is lost, no interest on the part of the balance repaid before grace ended (1026.54(a)(1)(ii)) | For the days up to the due day only the unpaid part is added, `new_balance − cycle_payments` (§6.3) |
| No balance from the days of two cycles (comment 54(a)(1)-4) | One cycle, one sum |
| A payment is credited as of the day of receipt (1026.10(a)) | It lowers the balance of the day on which its window ends (`rules-design.md` §6.5) |
| A periodic rate is the annual rate divided by the periods in a year (1026.14(b)) | The sum of the daily balances times the rate, divided by 365 days |
| No rate rises outside the exceptions (1026.55(a), (b)) | No record changes a rate |
| The statement shows the rate, the balance to which it was applied, the interest of the period and of the calendar year to date, and the date by which grace ends (1026.7(b)(4), (5), (6)(ii), (8)) | §7, but for the explanation of the balance |

The regulation prescribes no method of computing interest, and it does not require a grace period (comment 54(a)(1)-1). The method is a house rule inside these limits.

**1026.53 is not exercised.** It orders the part of a payment above the minimum by annual percentage rate. Purchases, late fees and unpaid interest of an account all bear the one rate, so there is nothing to order, and a payment lowers one balance. No requirement line states an order of rates, no run of version 8 can show that 1026.53 is kept or broken, and nothing may claim that it is met. The minimum part of a payment is outside the section in any case (comment 53-1).

## 4. Records and Bytes

The payload of an `ACCOUNT_OPEN` carries the rate in payload bytes 2 to 3 (record bytes 66 to 67, `u16`). Payload byte 1 and bytes 4 to 63 stay zero. A rate above 10,000 is dead-lettered with reason 11 and `dlq_op_index = 0`, also when the account is open already. A repeated opening that is accepted changes nothing, whatever rate it names.

| Slot | Off | Type | Field | By | Meaning |
|---|---|---|---|---|---|
| AUTH | 6 | u16 | `rate` | I | the rate, 0 to 10,000; written by the opening and by nothing else |
| LEDGER | 40 | i64 | `interest_sum` | S | cent-days of the current cycle |
| LEDGER | 57 | u8 | `grace` | S | bit 0 `CHARGED_FROM_START`: the current cycle has been charged from its first day. Bit 1 `NOT_PAID_IN_FULL`: the last statement failed its full-balance test |
| STATEMENT | 41 | u8 | `flags` | S | bit 1 `NO_GRACE`: the statement before this one failed its full-balance test. Bit 0 stays `PAST_DUE` |
| STATEMENT | 56 | i64 | `interest_sum` | S | the cent-days that were charged; 0 for a free cycle |

STATEMENT holds the sum and not the interest. The interest follows from the sum and the rate, and also from the other money fields of the statement, so a table in which the two disagree is wrong. The interest alone would not give back the balance that 1026.7(b)(5) asks for.

LEDGER keeps bytes 28 to 31 and 60 to 63 free, `grace` its bits 2 to 7 and `STATEMENT.flags` its bits 2 to 7. STATEMENT has no free byte left. APPROVAL is untouched: at `R = 8` its bytes 32 to 47 and 51 stay reserved and zero. Version 9 uses 32 to 35 and 51 (`refunds-design.md` §5.2).

## 5. Arithmetic

All values are integers. A product is formed in full before its division.

| # | Division | When | What is dropped |
|---|---|---|---|
| D1 | `interest = interest_sum × rate / 3,650,000` | once per cycle close, after the last day of the cycle is in the sum | the part of a cent below 1. Nothing is carried to the next cycle |
| D2 | `new_balance / 100` in the minimum payment | once per cycle close, after the interest is in `new_balance` | the part of a cent, before the late fee and the interest are added |

There is no other division of money:

- no daily interest is computed, so nothing is dropped per day;
- no daily rate and no average is formed: neither `rate / 365` nor `interest_sum / 365` appears, and the sum is not divided by the days of the cycle;
- the days up to the due day of the cycle in which grace is lost enter by a multiplication (§6.3).

So `interest_sum` is exact: it equals a sum of whole cents over whole days, and a recount has no tolerance. The interest is the exact fraction `interest_sum × rate / 3,650,000` rounded down, less than one cent below it. In a calendar year at most 12 cycles of an account close, so less than 12 cents are dropped.

`3,650,000` is 365 days times 10,000 hundredths of a percent. It is the same in a leap year: a variance in a rate that comes only from 29 February may be disregarded (comment 14(a)-6). Every operand of D1 is 0 or more, so truncation is rounding down, and no cardholder is charged more than the exact amount.

**Widths.** Principal and late fees stay below `32 × 2,047 × 99,999,999 + 65,535 × 65,535`, which is 6.6 × 10^12 cents. A cycle has at most 31 days, so interest at the highest rate multiplies a balance by at most `1 + 31/365` in a cycle, and by less than 25,000 over the 3,660 days a run can have. A posted balance therefore stays below `2^58`, and a sum, at most 31 such balances, below `2^63`: both fit an `i64`. The product of D1 can need 77 bits. It may be formed in 128, or avoided: with `interest_sum = a × 3,650,000 + b` the interest is `a × rate + b × rate / 3,650,000`, the same value within 64 bits.

## 6. Settlement

### 6.1 Order

The first part of the step is that of version 7: window closes, the five rules for each approval, the credit of payments. For every closed day `d` in ascending order there follow:

1. **the day's addition** to the `interest_sum` of every account (§6.2);
2. the **due tests**: that of the minimum payment with its late fee (`rules-design.md` §6.5, §6.6), and that of the full balance (§6.3);
3. the **cycle closes**, each with its interest (§6.4).

So a late fee that is charged at the end of day `d` is first owed on day `d + 1`, and so is the interest that a close posts on day `d`. The two due tests of one day do not influence each other: neither the late fee nor the mark is an operand of the full-balance test.

### 6.2 The day's addition

Let `u` be 0 when `S = (d + 1) × DAY_NS`, and what is fresh for the account in this step otherwise.

| Account at the start of day `d` | Added to `interest_sum` |
|---|---|
| `AUTH.status = 0` | 0 |
| open, cycle charged | the greater of 0 and `posted_balance − u` |
| open, cycle free | the greater of 0 and `cycle_purchases − u` |

"At the start" is after the tests and closes of the days before `d` in the same step.

- **`u` keeps an amount from being owed before its posting day.** An ordinary step stands at 00:00 UTC, closes one day and has `u = 0`: what it posts was posted on the day it closes. When a TICK is missing and the step stands after midnight, what it posts is owed on none of the days it closes (examples E29, E50).
- **`u` is what the step added, not what an approval holds.** An approval that was posted to before has only its further part in `u`. The first part, posted by an earlier step, is owed on the closed days (E58, E59). No slot keeps the added amount: the step takes it from the post rule while it runs.
- **An approval in parts costs what each part costs from its own posting day** (E54). When a cycle closes between two parts, each is in the sum of its own cycle, as it is in the `purchases` of its own statement (E55).
- **The life of the approval has no say.** A part that is posted after the hold has expired, after the final part or without an approval costs what any other does (E56, E35). A reversal returns no money and changes no sum, also when it names more than is left to claim (E57). A hold is no balance and costs nothing (E61). A request above the limit posts nothing (E62). It is the same for an approval that the network gave: its clearing is owed from the day on which it is posted, also when that is before its advice, and an advice that comes later changes no sum.
- **Payments** that the step credits count on every day it closes, in the cardholder's favour. A payment credited out of turn counts from the step that credits it, and one that is lost does not count (E63 to E65).
- **An account opened in a window whose step closes several days** is open on all of them, as it is for the cycle close (E49): the table does not say on which day the account was opened. A version that stores that day, `D`, counts an account as open on a closed day `d` when `d >= D`.
- **A day in credit adds 0.** A credit balance earns nothing (E12).
- **In a free cycle the sum holds the new purchases only.** They are charged if grace is lost, and dropped if it is kept.

### 6.3 Grace

The grace of a statement ends with its `due_day`. The full-balance test is made when the test of the minimum is made: for the last statement `z` of an account, when the closed day `d` is `z.due_day`. It *fails* when `cycle_payments < z.new_balance`. A balance of 0 or less cannot fail it.

When it fails:

1. if bit 0 of `grace` is 0, `(z.new_balance − cycle_payments) × (z.due_day + 1 − z.cut_day)` is added to `interest_sum`: the unpaid part of the old balance, for each day from the cut to the due day;
2. bit 1 of `grace` is set, so the cycle is charged from the next day on.

If bit 0 is 1 the days of the cycle are in the sum already, and only bit 1 is set. When the test passes nothing is written: a cycle that began charged stays charged to its close.

**Interest after payment in full.** So an account without grace that pays its statement in full and in time still has interest on the next one. In E24 a balance of 33,450 is paid to the cent four days before its due day, and the next statement has 602 cents for the days before the payment. A new purchase of that cycle would bear interest from its posting day to the close. Comment 54(a)(1)-2.ii.A describes such an account: without grace for want of an earlier payment in full, paid in full on the due day, and on the next statement interest on the old balance until the payment and on a new purchase until the end of the cycle. The limits of 1026.54(a) are for charges that follow from losing grace, and this account had none to lose (comment 54(a)(1)-1.i.B). The statement says so in advance (§7). A later area relies on this rule: when a payment comes back and an earlier statement turns out unpaid, the next statement bears interest although it was itself paid in time.

| Cycle of statement `c` | When | Pays interest on |
|---|---|---|
| free throughout | statements `c − 1` and `c − 2` passed or were not tested | nothing |
| grace lost at the due day | `c − 1` failed, `c − 2` did not | the unpaid part of `c − 1` from its cut; each new purchase from its posting day; from the day after the due day the whole balance |
| charged from its start | `c − 2` failed | the whole balance on every day |

So one missed balance costs grace, and the cycle after one whose statement was paid in full is free again (E10).

- The amount that keeps grace is the whole `new_balance`, with late fee and interest in it. One cent short loses it (E4), and so does the interest (E11) or the late fee (E69) alone. An example of the regulation has an account on the same condition, the balance at the end of a cycle paid in full by the next due day (comment 5(b)(2)(ii)-3.iii).
- The minimum in time keeps the account from being past due. It does not keep grace (E5).
- A payment after the due day does not take the mark away, also when it completes the balance (E53).
- An ordinary cut falls on the first day of the cycle. After a late cut the days between the closing day and the cut are free, unless the cycle began charged (E33).
- A statement that is never tested, because its due day comes after the next close, has not failed (E32, E37).
- The first cycle is free, however long it is (E36). There is no statement to fail.

### 6.4 The close

For the cycle that closes on day `d`, with `c = cycles_closed`:

1. `q` is `interest_sum` when `grace` is not 0, and 0 when it is.
2. `i = q × AUTH.rate / 3,650,000` (D1).
3. `posted_balance` rises by `i`.
4. The statement is written as `rules-design.md` §6.4 says, with `new_balance` the posted balance after step 3, `interest_sum = q`, `NO_GRACE` = bit 1 of `grace`, and the minimum payment of §6.5.
5. `LEDGER.interest_sum` becomes 0, in a free cycle too. Bit 0 of `grace` takes the value of bit 1, and bit 1 becomes 0.

Interest is no purchase: `purchases` and `purchase_count` do not contain it. It uses up open-to-buy, which the step computes afterwards (E43). It uses no place of a request limit, and the close gives the places back as before.

**Interest on interest and on fees.** Interest and late fees are part of the balance. When the next cycle is charged they bear interest themselves from the day after they were added (E13, E22). The regulation does not prohibit this and says that other law may (comment 14(a)-4). An account whose cycles are all free is never charged a late fee either: who misses the minimum misses the balance.

A sum gathered after an account's last close of the range stays on LEDGER and is on no statement (E34).

### 6.5 The minimum payment

For a balance `b`, a late fee `f` and interest `i` of one statement the minimum is 0 when `b <= 0`, and otherwise the least of `b`, `MAX_AMOUNT` and the greater of 2,500 cents and `b / 100 + f + i` (D2).

Without `i`, a balance of 200,000 at 24% would cost 3,945 in a cycle of 30 days and ask for 2,500, and an account that pays every minimum would owe more each month.

**It raises the cap of the late fee.** A late fee is at most the minimum payment that was missed (1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1). In example E25 a statement of 33,450 has a minimum of `334 + 2,500 + 950 = 3,784`, and the fee for missing it is 3,784. The same purchases at a rate of 0 give `325 + 2,500 = 2,825` (E66). Within E25, leaving the interest out of the minimum would give `334 + 2,500 = 2,834`.

## 7. The Statement as Text

A program that shows a cut statement adds these to what `rules-design.md` §6 and the lines of the versions before ask:

| Shown | From | Regulation Z |
|---|---|---|
| Annual Percentage Rate, two decimals | `AUTH.rate` | 1026.7(b)(4)(i) |
| Balance Subject to Interest Rate: the sum of the daily balances on which interest is charged, in cent-days | `STATEMENT.interest_sum` | 1026.7(b)(5), comment 7(b)(5)-4.i.C |
| Total Interest of the period | D1 | 1026.7(b)(6)(ii) |
| Total Interest of the calendar year to date | the sum of D1 over the account's statements up to this one whose **closing day** lies in the calendar year of this one's | 1026.7(b)(6)(ii), comment 7(b)(6)-3.i |
| The date by which the new balance must be paid to avoid interest, where there is one | `due_day` | 1026.7(b)(8) |

**The year to date** adds amounts that were charged, each already truncated; it does not divide the sum of the sums. The closing day decides the year, not the day of the cut. The two differ when the TICK that cuts a December statement comes in January (E67).

**The date** is shown on a statement with `NO_GRACE` 0, a balance above 0 and a rate above 0. After a statement with `NO_GRACE` the next cycle is charged from its first day, and payment in full by `due_day` does not spare the balance its interest. That statement shows no date and says so: payment by the due day does not avoid interest on the balance, which is charged for each day of the next cycle at whose end it is unpaid (E51). With nothing owed, or at a rate of 0, neither is shown.

In the cycle in which grace is lost, the sum shown is that of the balances charged. The part of the old balance that was repaid in time is in none of them.

**What a shown statement still leaves out of 1026.7(b).** The explanation of how the balance was determined, or the name of its method with a telephone number (1026.7(b)(5)); the estimates of how long repayment takes at the minimum payment, with their warning (1026.7(b)(12)); the itemizing of interest by type of transaction, which has one type here (1026.7(b)(6)(ii)); the address for notices (1026.7(b)(9)); and the layout of 1026.7(b)(13). The name of the method would be "daily balance" (1026.60(g)(4)): the balance of each day with new purchases added and payments and credits taken off. No average is formed, so it is not the "average daily balance" of (g)(1)(i), although both give the same exact interest. The length or loss of a grace period, the start of interest at posting, and late fees and unpaid interest in the balance make no separate method (1026.60(g)). The sum of the daily balances is one of the forms that comment 7(b)(5)-4 lists. `../decisions/regulation-z-gaps.md` has the whole list.

## 8. Invariants

`rules-design.md` §7 says what a barrier is and when it is clean. `m` is the lesser of `cycles_closed` and `C`, and `i(c)` is D1 applied to `statement(a, c).interest_sum`. V1 to V30, VL1 to VL5, VS1 to VS6 and VP1 to VP8 hold in version 8, five of them in this form:

| Id | In version 8 |
|---|---|
| V2 | `posted_balance` has the sum of `i(c)` over the cut statements added |
| V3 | `new_balance` of statement `c` has `i(c)` added |
| V13 | leaves out the bytes that §4 claims |
| V19 | the minimum is that of §6.5 |
| V20 | reads bit 0 of `flags` |

Six are new:

| Id | Read from | Holds at | Invariant |
|---|---|---|---|
| VI1 | one table | every barrier | `interest_sum` is never negative. On a statement it is 0 unless that statement or the one before it carries `NO_GRACE` |
| VI2 | one table | every barrier | Bits 2 to 7 of `grace` and of a cut statement's `flags` are 0. Bit 0 of `grace` is `NO_GRACE` of the last statement. `NO_GRACE` and bit 1 of `grace` follow from the full-balance test as `PAST_DUE` and `past_due` follow from the test of the minimum in V20 |
| VI3 | one table | every barrier | `PAST_DUE` implies `NO_GRACE`, and `past_due = 1` implies bit 1 of `grace` |
| VI4 | one table | every barrier | `rate` is at most 10,000, and 0 on an account that is not open |
| VI5 | one table and the ingress before the barrier | every barrier | `interest_sum` of every cut statement and of LEDGER equals a count from the records, without a running sum (§8.1) |
| VI6 | two tables | every pair of barriers | While `cycles_closed` of an account stays the same, bit 1 of its `grace` does not go from 1 to 0 |

A checker with one table evaluates VI1 to VI4. One that lacks the ingress names VI5 as skipped, and one that lacks an earlier table VI6. In a run with `R <= 7` a checker neither evaluates nor names any of the six.

### 8.1 The recount

VI5 is the check that makes interest sure. VI1 bounds a wrong sum from one side only: a charged cycle with a wrong sum above 0 satisfies V2, V3 and VI1 together, because all of them read the same field. The recount reads the records before the barrier, the TICKs among them, and takes from the table only what other invariants judge: the closing, cut and due days, the late fees, the new balances, the rate, and the interest of earlier statements.

- Each taken part of an approval is owed from day `(S − 1) / DAY_NS` on, `S` being the first effective TICK after it. **The day comes from the ingress**: a slot keeps the second of the part taken last, and an approval in parts has several posting days.
- Each credited payment counts from day `p / DAY_NS` on, `p` being the effective TICK before the one that credits it, or `START_NS`.
- A late fee is owed from the day after the due day that brought it, and the interest of a statement from the day after its closing day.
- Days before the first day closed by the step that contains the opening add nothing.

`G(d)` is what the account owes on day `d` by this count, and never below 0; `B(d)` the parts of steps after the cut of the last statement that are owed on day `d`. A cycle that began charged has the sum of `G(d)` over its days. One that lost grace has the unpaid part for the days from the cut to the due day, `B(d)` for its days up to the due day, and `G(d)` for those after it. A cut statement of a free cycle has 0, and a free cycle that is still running the sum of `B(d)`.

The recount needs no well-formed stream. It holds with missing TICKs, records out of place and dead letters, because it takes the steps from the stream itself. It judges the running sum at every barrier, so an error shows on the day it is made and not at the next close. The numbers are integers and the interest an exact fraction rounded down, so there is no tolerance.

### 8.2 A restart in the middle of a cycle

A wrong sum lives until the next close, up to 31 days and as many barriers. All that a cycle carries from one step to the next is in slots: `interest_sum` and `grace` on LEDGER, `rate` on AUTH, the last statement's `new_balance`, `cut_day` and `due_day`. A run that ends after any barrier and starts again from the table gives the same bytes as one that never ended (E68). What is fresh in a step lives in the memory of that step alone, and no barrier stands inside a step. A program that keeps the sum of a cycle beside the table passes every comparison without a restart, and loses the sum with one.

## 9. What No Check Can See

- **Whether a rate is the one the cardholder was promised.** The opening says what it is, and nothing else does.
- **Which cents a payment repaid.** One balance and one rate make it a question without an answer in the table.
- **Whether a mark was set too often,** from one table alone, once later payments have reached the balance: VI2 allows bit 1 of `grace` on any statement whose due day has passed. The recount finds it at the first step that charges by it.
- **What a free cycle would have cost.** Its sum is dropped at the close.
- **Whether the cardholder read the sentence** on a statement that shows no date. A statement is text; no record says that it was delivered.
- **The year to date.** It is on no slot, so no invariant judges it. Examples E25 and E67 do.

These wrong programs, among others, leave tables that satisfy every invariant:

| Wrong program | What finds it |
|---|---|
| It keeps the sum of the running cycle in its memory and writes it to the slot as well | a restart in the middle of a cycle (E68), or a start from a table (E45, E46). As long as the process lives, every table is right |
| It keeps the marks of grace in the same way | the same |
| The year to date is computed from the sums of the year, with one division | a statement as text (E67) |
| The year to date never starts again | a statement as text (E25, E47, E67) |
| The year to date goes by `cut_day` | a statement cut in the year after its closing day (E67) |
| The date by which to pay is on a statement with `NO_GRACE` too | a statement as text (E47, E51) |
| A statement at a rate of 0 shows a date | a statement as text (E51) |

The recount finds nothing in the first two until a process has ended. A test of version 8 therefore has to stop a run between two days of a charged cycle and go on from the bytes. The other five stand for a class: no slot holds a text, so every misreading of what a statement shows satisfies the invariants, and only a comparison of texts finds it.

One more misreading is rare in a stream and has an example for that reason: a program that forms the product of the sum and the rate in 64 bits is right for every balance below about 10^13 cents. The last row of E45 finds it.

## 10. Well-Formed Streams

A version 8 stream is well formed when it has the properties of `approval-parts-design.md` §10, and every opening has a rate of at most 10,000 and is the only one of its account. In such a stream a step closes no day or exactly one, so `u` is 0 wherever it is read, and the day of a payment or a part is the day of its own timestamp.

## 11. How the Area Meets the Others

| Area | Meeting point |
|---|---|
| Payments, due day, late fee | The rules of `rules-design.md` §5.6, §6.5 and §6.6 are unchanged. The late fee bears interest from the day after it is charged, and its cap contains the interest of the statement that was missed |
| Life of an approval | Only posting matters. Confirming, releasing and expiring change no balance |
| Reversal and clearing in parts | The added amount of each part, in the step that posts it (§6.2) |
| Request limit | Interest lowers open-to-buy, so a request can be declined for funds because of it. It neither uses a place nor gives one back |
| A change of version, inside a run or between the two parts of a year | None is defined to or from version 8 (§1). The operator of the request limit owns bytes 40 to 45 of a slot, which on LEDGER are part of `interest_sum`. It writes no LEDGER slot |
| Stand-in | An approval costs nothing before it is posted, whoever approved it. A part that is posted before the advice, flagged `NO_APPROVAL`, bears interest like any other, and so does all of a clearing for more than was approved. Interest can take open-to-buy below 0, which the network does not see. Stand-in takes AUTH `32..39` and no byte that interest takes |

**What later areas need.** Nothing of it is written here. The rules of §5 and §6 stay as they are; each area says to which amounts they are applied.

**Merchant refunds** are version 9. They lower a balance and are no payment. A refund counts on every day that the step crediting it closes, as a payment does. Three places have a form of their own for it, and no cent of a refund enters two of them (`refunds-design.md` §11):

1. *The day's addition.* In a charged cycle `posted_balance` has the refund in it. In a free cycle the refunds of purchases of this cycle come off `cycle_purchases`, never below 0. What a step posts and gives back at once is left out of the days before it once and not twice.
2. *The full-balance test.* It compares `cycle_payments` with what is left of `z`: `z.new_balance − r`, never below 0, `r` being what refunds since the cut have taken from the statement: all of a refund that is not for a purchase of the running cycle. What exceeds the rest of the statement does not pass over to the first place.
3. *The unpaid part*: what is left of `z` less `cycle_payments`, times `z.due_day + 1 − z.cut_day`.

A closed cycle is not opened again: a refund gives back no interest that was charged earlier. The recount takes the refunds from the ingress, as it takes the payments (`refunds-design.md` §8.1).

**Returned payments.** That area treats a payment that comes back as one that has repaid nothing, from its credit on, and applies the rules of this version unchanged to the amounts that then result. Version 15 does so (`payments-design.md` §8). The table of version 8 is not enough for it: a running sum has no days in it, and `STATEMENT.payments` is the total of a whole cycle. To judge and sum a closed cycle again, version 15 keeps:

| For each | Figures | Read by |
|---|---|---|
| closed day | the two amounts of §6.2, `posted_balance − u` and `cycle_purchases − u`, before the greater of 0 is taken: a day that was in credit through the payment may owe without it | the day's addition |
| cut statement | what was missing when its due day was closed, `new_balance` less the payments credited by then; whether the test was made at all; whether the next cycle began charged | the full-balance test and the unpaid part |
| closed cycle | the interest that it has been charged so far | the difference that is still owed |

- **How far back.** To the first day of the cycle in which the payment was credited, because losing grace charges the purchases of that cycle from their own days. That is at most 30 days before the credit, and the days from the credit to the return come on top; how many those may be is for that area to say. The statements are those whose due tests lie in the cycles since, and the one before them, whose test says whether the first of these cycles began charged.
- **In which order.** Cycle after cycle, the oldest first. Interest that is added for one is owed on the days after its close and is missing on every statement cut since, so it is in the amounts of the next.
- **One division for each cycle.** What is still owed for a cycle is D1 of its new sum less what it was charged. D1 of the added cent-days is another number: at 36.5% a sum of 999 costs 0 and one of 1,000 costs 1 (E14, E15), while the one cent-day between them costs 0 by itself.
- **What stays of a cut statement.** Its bytes, so also its sum and `NO_GRACE`: they say what was charged. V2 and V3 then need a term for the interest that was added. Bit 0 of `grace` need no longer be `NO_GRACE` of the last statement (VI2). The recount has to take the payment as credited for what was charged before the return, and as never credited for what comes after it (VI5).

1026.54(b)(2) takes an adjustment after a returned payment out of both limits of 1026.54(a). It permits the adjustment and does not demand it.

**A second rate** needs for each rate a balance, the new purchases of the cycle, a sum and, where its grace is its own, the two marks; on a statement a balance, a sum and a rate for each (1026.7(b)(4) to (6)); and a type on the request that says which rate a purchase has. D1 is then made once for each rate and statement, so less than a cent is dropped for each. The minimum payment contains the interest of all. 1026.53(a) orders the part of a payment above the minimum; that part is known when the payment is credited, from `minimum_due` of the last statement and `cycle_payments`. On an account that has a balance at another rate, balances that share a rate may be treated as one (comment 53-4). STATEMENT is full, so the further sums need a slot of their own. The place at which the order matters even with one rate is the cycle in which grace is lost: payments since the cut are applied to the old balance before new purchases (comment 54(a)(1)-5).

**Disputes** are version 11 (`disputes-design.md`). They take two things from here:

- *While one is open.* An amount in dispute may be withheld without loss of grace on what is undisputed (comment 13(d)(1)-3), so the full-balance test leaves it out, and the unpaid part with it. Whether it bears interest meanwhile is said there (§8); 1026.54(b)(1) allows interest on an amount that turns out to be owed.
- *When one ends with a credit.* A corrected error gives back the interest and the late fees that it caused (1026.13(e)(1)). An amount that stood in the sum of a cycle on `n` days put in `amount × n` cent-days, so its interest is a difference of two results of D1, as for a returned payment. The credit therefore needs the days on which the amount was posted and credited. The difference is exact where the account owed at least the amount on each of these days. On a day in credit the sum has 0 and not less, and no slot tells which days those were. A test that is made again needs the payments up to the due day, which no slot has either.

Bit 2 of `STATEMENT.flags` is `IN_DISPUTE`, theirs from that version on.

## 12. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-I1 | Rate of an account | hundredths of a percent, 0 to 10,000, fixed by the opening |
| HR-I2 | Balance charged | the sum of the end-of-day balances, new purchases from their posting day, late fees and earlier interest included |
| HR-I3 | Days in a year | 365, also in 2028 |
| HR-I4 | Rounding | truncated once per statement; no remainder kept, no minimum charge |
| HR-I5 | Condition for grace | the whole new balance credited by the due day; back with the cycle after |
| HR-I6 | Interest in the minimum payment | in full, beside the late fee |
| HR-I7 | Calendar year of interest | that of the closing day of its statement, as for fees (HR-36) |
| HR-I8 | Amounts posted by a step after midnight | owed on none of the days that the step closes |

## 13. Sources

Regulation Z was opened at the eCFR's versioner service in the issue of 2026-12-22; the hashes of the files are in `../card-year-design.md` §8.2.

| Used for | Source | Grade |
|---|---|---|
| Grace of at least 21 days, and what a grace period is | 1026.5(b)(2)(ii)(B)(1), (3); comment 5(b)(2)(ii)-3 | opened and verified |
| What an account-opening table shows: rate, minimum interest charge, grace period and its conditions, balance method | 1026.6(b)(2)(i), (iii), (v), (vi) | opened and verified |
| The statement's rate, balance, totals of interest and date | 1026.7(b)(4), (5), (6)(ii), (8); comments 7(b)(5)-4 and -5, 7(b)(6)-3 | opened and verified |
| Annual percentage rate from a periodic rate; leap year; interest on unpaid interest | 1026.14(a), (b); comments 14(a)-4, -6 | opened and verified |
| Day of a payment | 1026.10(a) | opened and verified |
| Withholding in a dispute, correction of an error | 1026.13(d)(1), (e)(1); comment 13(d)(1)-3 | opened and verified |
| Cap of a late fee | 1026.52(b)(2)(i)(A); comment 52(b)(2)(i)-1 | opened and verified |
| Refund of a credit balance | 1026.11(a) | opened and verified |
| Order of rates in a payment | 1026.53(a); comments 53-1, -4 | opened and verified |
| Limits when grace is lost | 1026.54(a), (b); comments 54(a)(1)-1 to -6 | opened and verified |
| No increase of a rate | 1026.55(a), (b) | opened and verified |
| Names of balance methods | 1026.60(g) | opened and verified |

The regulation's own example of a cycle in which grace is lost (comment 54(a)(1)-6.i) assumes a cycle that ends on the last day of a month, which no account of the card year has. Its amounts and days give `10,000 × 30 + 15,000 × 21 = 615,000` cent-days, and 252 cents at 15% (E45). E7 has the same pattern in a cycle of the card year.

### 13.1 Where the card year departs from the source

| The regulation | What the card year does |
|---|---|
| 1026.6(b): the terms are disclosed when an account is opened | The opening carries a rate. No text is produced for it |
| 1026.7(b)(5), (9), (12), (13) | Left out of a shown statement (§7) |
| 1026.7(b)(5): a balance in dollars | The sum of the daily balances is shown in cent-days |
| 1026.53: order of rates | Not exercised (§3) |
| 1026.54(b): adjustments after a dispute or a returned payment | In versions 8 to 10 no dispute exists, and up to version 14 no returned payment, so nothing is adjusted. What a dispute brings back from version 11 on is in `disputes-design.md` §7, what a returned payment adds from version 15 on in `payments-design.md` §8 |
| 1026.55(b)(2) and (3): a rate may vary with an index, or rise for new purchases after a notice | A rate never changes |
| 1026.11(a): a credit balance is refunded within seven business days of a written request, and in good faith when it stands for more than six months | It stays on the account and earns nothing |

## 14. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/interest.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What a step leaves out of the days it closes** | The amounts that this step added to `posted` | `posted` of the approvals whose `posted` was 0 before; the whole `posted` of an approval posted to | An approval can be posted to in 32 steps. The first rejected rule charges a further part for days before its posting; the second spares a first part that is owed already (E58) |
| **Where the recount takes a posting day from** | The ingress, with its TICKs | `APPROVAL.clearing_s` | The slot keeps the time of the part taken last |
| **What the recount judges** | Every cut statement and the running sum, in any stream | Cut statements of well-formed streams | A wrong sum would stay hidden for a cycle, and streams with missing TICKs would not be judged at all, although `u` matters only there |
| **An amount posted by a step after midnight** | Owed on none of the closed days | Owed on the last of them | A step at 01:00 on the 15th ends a window of the 15th. Otherwise a purchase made at 00:30 on the 15th would cost interest for the 14th |
| **Payments credited by such a step** | Count on every day it closes | Counted from their posting day | It is what the test of the minimum does with them, and it costs the cardholder nothing |
| **Fresh amounts of a step that closes a cycle and further days** | Left out on the days after the close as well | Owed from the day after the close, because the statement contains them | They have one posting day, and no statement moves it (E50) |
| **Days that a step closes before the opening it contains** | Added like the others | Left out | The cycle close counts them too, and the first cycle is free, so the sum is dropped |
| **Sum of a free cycle** | Kept on LEDGER, dropped at the close | Not kept; the days of the purchases recounted when grace is lost | A recount would read every approval of the account and need the day of every part. The cost: `LEDGER.interest_sum` of a free cycle is no charge, and a reader has to look at `grace` |
| **Sum on a free statement** | 0 | The dropped sum | The statement shows the balance to which the rate was applied, and it was applied to none |
| **Amount that keeps grace** | The whole `new_balance` | The purchases on the statement, without fee and interest | One amount is on the statement and one test reads it. Comment 54(a)(1)-1 leaves such conditions to the issuer |
| **A statement that is never tested** | Has not failed | Tested at the next close | It leaves no past-due mark either, and it arises only when a statement is cut late |
| **A purchase in a cycle that began charged, after the old balance is paid** | Charged from its posting day to the close | Free from the day on which the test passes | The issuer in comment 54(a)(1)-2.ii.A does the same (§6.3). Sparing it needs a second sum |
| **A rate of 0** | An ordinary rate: sums and marks are kept | No sums at a rate of 0 | One rule for all accounts, and a run with rates of 0 can be compared with version 7 |
| **A change into version 8 inside a run** | None | From a cycle close on, with rates given by a record | It needs a record that sets the rate of an open account, and a rule for the statement that is open at the change. Nothing asks for it yet, and it can be added without a change to this version |
| **Files** | A design, a specs and an examples file of its own | Sections in those of version 3 | The version reads as one piece |

## 15. Requirement Lines

The lines are in `interest-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-INTEREST-…`.

| Section | Lines |
|---|---|
| §1 | 001, 002, 003, 004 |
| §4 | 005 to 018 |
| §5 | 018, 025, 041 to 044 |
| §6.1 | 019, 039, 040 |
| §6.2 | 020 to 031 |
| §6.3 | 032 to 038 |
| §6.4 | 041 to 053 |
| §6.5 | 054, 055 |
| §7 | 056 to 064 |
| §8 | 066 to 082 |
| §8.1 | 075, 078, 079 |
| §8.2 | 065 |

Lines of the other files that end at version 7, or name 8 as well, because of version 8: `WIRE-013`, `WIRE-023`, `WIRE-039`, `WIRE-076`, `WIRE-083`, `WIRE-104`, `WIRE-105`, `WIRE-124`, `WIRE-139`, `STMT-015`, `STMT-020`, `STMT-040`, `STMT-059`, `STMT-060`, `INV-002`, `INV-003`, `INV-013`, `INV-030`, `INV-031`, `STANDIN-026`, `STANDIN-072`, `LIFE-040`, `LIFE-051`, `LIFE-056`, `LIFE-059`, `LIFE-070`, `LIFE-072` and `LIFE-096`. The lines of `interest-specs.md` that end at version 8 because of refunds are in the last table of `refunds-specs.md`.

## 16. Open Questions

1. Whether a rate can change, and what the notice of a change looks like in a stream (1026.55(b)(3), which refers to the notices of 1026.9).
2. Whether the terms of 1026.6(b) should be shown as text when an account is opened.
