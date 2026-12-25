Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — Interest, Rules Version 4 (`NC-GYM-CARD-RULES`)

Parent: `rules-design.md`, which this document extends. Decision draft: `../decisions/interest.md`.
Specs: `interest-specs.md`. Worked examples: `interest-examples.md`.

Everything here holds in a run with `R >= 4` only. Version 4 contains version 3 and adds interest on the account. Runs with `R <= 3` keep every byte: the fields of §2 are reserved there and zero. Section numbers with "rules" in front are those of `rules-design.md`.

## 1. What Version 4 Is

An account has one balance and one annual rate, fixed when it is opened. Interest is charged once per billing cycle, at the close, on the sum of the cycle's daily balances. New purchases are in that balance from their posting day. A grace period spares an account that pays its statements in full.

| Regulation Z (12 CFR Part 1026) requires | How version 4 meets it |
|---|---|
| A grace period, where there is one, ends no earlier than 21 days after the statement is delivered, and a payment that satisfies its terms within those 21 days costs no interest (1026.5(b)(2)(ii)(B)(1)) | Grace ends with `due_day`, which is at least `cut_day + 21` (rules §6.4) |
| When grace is lost: no interest on days in cycles before the most recent one (1026.54(a)(1)(i)) | A day of an earlier cycle is never added. The sum starts at 0 at each close, and a cycle that ends free drops its sum |
| When grace is lost: no interest on the part of the balance repaid before grace ended (1026.54(a)(1)(ii)) | Only the unpaid part, `new_balance − cycle_payments` at the end of the due day, is added for the days up to it (§4.3) |
| No two-cycle average daily balance (comment 54(a)(1)-4) | One cycle, one sum |
| A payment is credited as of the day of receipt (1026.10(a)) | It lowers the balance of the day on which its window ends (rules §6.5) |
| Money above the minimum goes to the balance with the highest rate first, then down in order (1026.53(a)) | Not exercised. The account has one rate, so the rule has nothing to order, and no run of version 4 can show that it is kept or broken (§5) |
| No rate rises outside the listed exceptions (1026.55(a), (b)) | No record changes a rate |
| The statement shows the rate, the balance it was applied to and how that was determined, the interest of the period and of the calendar year to date, and the date by which grace ends (1026.7(b)(4), (5), (6)(ii), (8)) | §4.6, but for the explanation of the balance (§12) |

The regulation prescribes no method of computing interest and does not require a grace period (comment 54(a)(1)-1). The method is a house rule inside these limits.

### 1.1 Terms

| Term | Meaning |
|---|---|
| Rate | `AUTH.rate`: hundredths of a percent a year. 2,499 is 24.99% |
| Cent-day | One cent owed for one day; the unit of `interest_sum` |
| Charged, free | Of an account's current cycle: *charged* while `LEDGER.grace` is not 0, *free* while it is 0 |
| Full-balance test | The check, on a statement's due day, that its whole `new_balance` has been credited (§4.3) |
| Posting day, day of receipt | Of a purchase and of a payment: the day in which the window of its settlement step ends, `(S − 1) / DAY_NS`; a window that ends at 00:00 UTC ends the day before (rules HR-26). In a well-formed stream it is the day of the record's own timestamp |

## 2. Bytes

| Slot | Off | Type | Field | By | Meaning |
|---|---|---|---|---|---|
| AUTH | 6 | u16 | `rate` | I | the rate, 0 to 10,000; written by the opening |
| LEDGER | 40 | i64 | `interest_sum` | S | cent-days of the current cycle |
| LEDGER | 57 | u8 | `grace` | S | bit 0 `CHARGED_FROM_START`: the current cycle was charged from its first day. Bit 1 `NOT_PAID_IN_FULL`: the last statement failed its full-balance test |
| STATEMENT | 41 | u8 | `flags` | S | bit 1 `NO_GRACE`: the statement before this one failed its full-balance test. Bit 0 stays `PAST_DUE` |
| STATEMENT | 56 | i64 | `interest_sum` | S | the cent-days that were charged; 0 for a free cycle |

The payload of `ACCOUNT_OPEN` carries the rate in bytes 2 to 3 (record bytes 66 to 67). Byte 1 and bytes 4 to 63 stay zero. A rate above 10,000 is dead-lettered with reason 11.

STATEMENT holds the sum and not the interest. The interest follows from the sum and the rate, and also from the other money fields of the statement; a table in which the two disagree is wrong. The interest alone would not give back the balance that 1026.7(b)(5) asks for.

LEDGER keeps `28..32` and `60..64` free, STATEMENT keeps the bits 2 to 7 of `flags`.

## 3. Arithmetic: Where Each Division Truncates

All values are integers. Products are formed before the division, in a width that holds them exactly.

| # | Division | When | Truncated |
|---|---|---|---|
| D1 | `interest = (interest_sum × rate) / 3,650,000` | once per cycle close, after the last day of the cycle is in the sum | the part of a cent below 1. Nothing is carried to the next cycle |
| D2 | `new_balance / 100` in the minimum payment | once per cycle close, after the interest is in `new_balance` | before the late fee and the interest are added |

There is no other division of money. In particular:

- no daily interest is computed, so nothing is truncated per day;
- no daily rate is formed: neither `rate / 365` nor `interest_sum / 365` appears;
- no average is formed: `interest_sum` is not divided by the days of the cycle;
- the days of the cycle in which grace is lost enter by a multiplication (§4.3).

`3,650,000` is 365 days times 10,000 hundredths of a percent per unit. It is the same in a leap year: comment 14(a)-6 lets a variance that comes only from 29 February be disregarded. Every operand of D1 is 0 or more, so truncation toward zero is rounding down, and the cardholder is never charged more than the exact amount.

**Widths.** The bounds of rules §2.3 grow by the interest. Principal and fees stay below 6.6 × 10^12 cents. A cycle has at most 31 days, so interest at the highest rate multiplies a balance by at most `1 + 31/365` a cycle, and over 3,660 days by less than 25,000. A posted balance therefore stays below `2^58` and a sum, at most 31 such balances, below `2^63`: both fit an `i64`. The product of D1 can need 77 bits. It may be formed in 128, or avoided: with `interest_sum = a × 3,650,000 + b`, the interest is `a × rate + (b × rate) / 3,650,000`, the same value in 64 bits. Comparisons stay exact (rules §2.3).

## 4. Settlement

### 4.1 Order

The step of rules §6.1 is unchanged but for its second part. For every closed day `d` in ascending order:

1. **the day's balance** of every account is added to its `interest_sum` (§4.2);
2. the **due tests**: that of the minimum payment with its late fee (rules §6.5, §6.6) and that of the full balance (§4.3);
3. the **cycle closes**, each with its interest (§4.4).

So a late fee charged at the end of day `d` is first owed on day `d + 1`, and so is the interest posted by a close on day `d`. The two tests of one day do not influence each other: neither the late fee nor the mark is an operand of the full-balance test.

### 4.2 The day's balance

Let `P` be the sum of the clearings that this step posts to the account, and let `u` be 0 when `S = (d + 1) × DAY_NS` and `P` otherwise.

| Account at the start of day `d`'s processing | Added to `interest_sum` |
|---|---|
| `AUTH.status = 0` | 0 |
| open, cycle charged | the greater of 0 and `posted_balance − u` |
| open, cycle free | the greater of 0 and `cycle_purchases − u` |

- "At the start" is after the tests and closes of the days before `d` in the same step.
- `P` counts the clearings whose `posted` this step sets. `u` keeps a purchase from being owed before its posting day, also on the days after a cycle close in the same step. An ordinary step stands at 00:00 UTC, closes one day and has `u = 0`. It matters only when a TICK is missing.
- Payments credited by the step count on every day it closes, in the cardholder's favour.
- An account opened in a window whose step closes several days is open on all of them, as it is for the cycle close (`STMT-008`).
- A day on which the account is in credit adds 0. A credit balance earns nothing.
- In a free cycle the sum holds the new purchases only. They are charged if grace is lost, and dropped if it is kept.

### 4.3 The grace period

A statement's grace period ends with its `due_day`. The full-balance test is made when the test of the minimum is made: for the last statement `z` of an account, when the closed day `d` is `z.due_day`. It *fails* when `cycle_payments < z.new_balance`. A balance of 0 or less cannot fail it.

When it fails:

1. if the cycle was free, `(z.new_balance − cycle_payments) × (z.due_day + 1 − z.cut_day)` is added to `interest_sum`: the unpaid part of the old balance, for each day from the delivery of the statement to the due day;
2. bit 1 of `grace` is set. The cycle is charged from the next day on.

If the cycle was charged from its start, its days are in the sum already and only bit 1 is set. When the test passes, nothing is written: a cycle that was charged from its start stays charged to its close.

| Cycle of statement `c` | Condition | Pays interest on |
|---|---|---|
| free throughout | statements `c − 1` and `c − 2` passed or were not tested | nothing |
| grace lost at the due day | `c − 1` failed, `c − 2` did not | the unpaid part of `c − 1` from its cut; each new purchase from its posting day; from the day after the due day, the whole balance |
| charged from its start | `c − 2` failed | the whole balance on every day |

Grace is thus lost on one missed balance and regained with the cycle after the one in which a balance is paid in full.

- An ordinary cut falls on the first day of the cycle. After a late cut, the days between the closing day and the cut are free unless the cycle was charged from its start.
- A statement that is never tested, because its due day comes after the next close, has not failed. The next cycle begins free.
- The first cycle is free: there is no statement to fail.
- The amount that keeps grace is the whole `new_balance`, with the late fee and interest in it. One cent short loses it.

### 4.4 Interest at the close

For the cycle that closes on day `d`, with `c = cycles_closed`:

1. `q` = `interest_sum` when `grace` is not 0, else 0.
2. `i = q × AUTH.rate / 3,650,000` (D1).
3. `posted_balance += i`.
4. The statement is written as rules §6.4 says, with `new_balance` the posted balance after step 3, and with `interest_sum = q`, `NO_GRACE` = bit 1 of `grace`, and the minimum payment of §4.5.
5. `LEDGER.interest_sum = 0`, in a free cycle too. Bit 0 of `grace` takes the value of bit 1, and bit 1 becomes 0.

Interest is no purchase: `purchases` and `purchase_count` do not contain it. It uses up open-to-buy, which the step computes afterwards. Being part of the balance, it bears interest itself from the next day on when the next cycle is charged (comment 14(a)-4 notes that the regulation does not prohibit this and that other law may).

A sum gathered after an account's last close of the range stays on LEDGER and is on no statement.

### 4.5 Minimum payment

For a balance `b`, a late fee `f` and interest `i` of the same statement:

- 0 when `b <= 0`;
- else the least of `b`, `MAX_AMOUNT` and the greater of 2,500 cents and `b / 100 + f + i` (D2).

Without the interest, 200,000 cents at 24% for 30 days would cost 3,945 and ask for 2,500, and an account that pays every minimum would owe more each month. 1026.7(b)(12)(ii) prescribes a warning for such an account. The cap of the late fee is this minimum (1026.52(b)(2)(i)(A), comment 52(b)(2)(i)-1).

### 4.6 What a shown statement says

| Shown | From | Regulation Z |
|---|---|---|
| Annual Percentage Rate, two decimals | `AUTH.rate` | 1026.7(b)(4)(i) |
| Balance Subject to Interest Rate: the sum of the daily balances on which interest is charged, in cent-days | `STATEMENT.interest_sum` | 1026.7(b)(5), comment 7(b)(5)-4.i.C |
| Interest of the period | D1 | 1026.7(b)(6)(ii) |
| Interest of the calendar year to date: the sum of D1 over the account's statements that close in the same calendar year, up to this one | D1 | 1026.7(b)(6)(ii), comment 7(b)(6)-3.i.B |
| The date by which the new balance must be paid to avoid interest, where there is one | `due_day` | 1026.7(b)(8) |

There is such a date only on a statement with `NO_GRACE` 0, a balance above 0 and a rate above 0. After a statement with `NO_GRACE` the next cycle is charged from its first day, so payment in full by `due_day` does not spare the balance its interest. That statement shows no date and says so: interest is charged for each day of the next cycle at whose end the balance is unpaid. With nothing owed, or at a rate of 0, neither is shown.

Amounts are whole cents and dates are year, month and day, as `card-year report` prints them for the earlier versions.

In the cycle in which grace is lost, the sum shown is that of the balances charged: the part of the old balance repaid in time is in none of them (§4.3).

The method is "average daily balance (including new purchases)" of 1026.60(g)(1)(i). That section says that the existence or length of a grace period, the start of interest at posting, and the adjustment by late fees and unpaid finance charges make no separate method. The sum in place of the average is one of the forms that the comment lists.

## 5. Payment Allocation

1026.53(a) orders the part of a payment above the minimum by annual percentage rate. Purchases, late fees and unpaid interest of an account all bear `AUTH.rate`, so there is no order for it to impose, and a payment lowers one balance. The minimum part is outside 1026.53 (comment 53-1).

Version 4 therefore does not exercise 1026.53. No requirement line states an allocation by rate and no test can fail for the want of one. A claim that the card year allocates payments as 1026.53 asks needs a second rate first.

The one place where it matters *which* cents a payment repays is the cycle in which grace is lost: there the payments credited since the cut are applied to the old balance before new purchases, which is the way comment 54(a)(1)-5 names.

A second rate on the account (cash advances, a promotional or a penalty rate) needs a balance and a sum per rate. That is a later version (§8, question 3).

## 6. Invariants

They continue those of rules §7. V26 to V29 need one table and the run parameters. V30 needs also the accepted `PAYMENT` records before the barrier, because no slot keeps the day of a payment, and the statement that the stream is well formed. V31 compares two tables of one stream. A checker that lacks an input of V30 names V30 as skipped, so that a green report never hides that nobody recomputed the sums. `m` is the lesser of `cycles_closed` and `C`, and `i(c)` is D1 applied to `statement(a, c).interest_sum`.

- **V2, V3, V4** gain the interest: V2 adds the sum of `i(c)` over the cut statements, and V3 adds `i(c)` to the `new_balance` of statement `c`. V4 is unchanged, because interest enters `posted_balance` only at a close.
- **V19** takes the minimum of §4.5. **V20** reads bit 0 of `flags` only.

| Id | Invariant | Holds at |
|---|---|---|
| V26 | `interest_sum` is never negative. On a statement it is 0 unless that statement or the one before it carries `NO_GRACE` | every barrier |
| V27 | Bits 2 to 7 of `grace` and of a cut statement's `flags` are 0. Bit 0 of `grace` is `NO_GRACE` of the last statement. `NO_GRACE` and bit 1 of `grace` follow from the full-balance test as `PAST_DUE` and `past_due` follow from the test of the minimum in V20 | every barrier |
| V28 | `PAST_DUE` implies `NO_GRACE`, and `past_due = 1` implies bit 1 of `grace` | every barrier |
| V29 | `rate` is at most 10,000, and 0 on an account that is not open | every barrier |
| V30 | In a well-formed stream, each statement's `interest_sum` equals a count from the posting days of the approvals and the days of receipt of the payments, item by item, without a running sum. A payment stamped at 23:30 is received on that day, although the TICK that credits it stands at 00:00 of the next | every barrier |
| V31 | From any barrier to any later one at which an account has the same `cycles_closed`, bit 1 of its `grace` does not go from 1 to 0 | every pair of barriers |

V26 bounds a wrong sum only from one side: a charged cycle with a wrong sum above 0 passes V26 and V3 together, since both read the same field. Only V30 or a replay finds it.

V30 judges cut statements. The sum of the running cycle on LEDGER is judged when the cycle closes, and after the last close of the range by a replay only. V27 is silent on a tested statement whose credits reached `new_balance` after the due day, as V20 is on the minimum; V31 finds a mark that such a payment took away.

## 7. How This Area Meets the Others

Nothing here depends on an area that is not built. Where one arrives, these are the points of contact.

| Area | Point of contact |
|---|---|
| Life of an approval | Interest reads `posted_balance`, `cycle_purchases` and the amount a step posts. A posting in several parts is several amounts with posting days of their own; the rule needs no change if `P` is the sum of all that a step posts. A release or expiry of a hold does not touch a balance |
| Disputes | An amount in dispute may not cost the grace period of what is undisputed (comment 13(d)(1)-3), and interest on an amount found wrong is given back (1026.13(e)(1)). The full-balance test and the day's balance are the two places that would leave an amount out. 1026.54(b)(1) allows an adjustment after a dispute. Bit 1 of `STATEMENT.flags` is `NO_GRACE`; a mark for disputes takes another bit |
| Stand-in | None. An approval by stand-in costs interest only after it is posted |
| A rule added to a running year | LEDGER `40..48` is `interest_sum`. An operator whose mask covers `40..48` on AUTH or APPROVAL owns those bytes on LEDGER too, and must write no LEDGER slot |
| Refunds and returned payments | A refund lowers a balance like a payment, but it is not a payment for either test unless that area says so. 1026.54(b)(2) allows an adjustment after a returned payment |

## 8. Provisional Answers

The questions are those of `../decisions/interest.md`.

| # | Question | Taken | If Julian takes the other |
|---|---|---|---|
| 1 | Does an account that pays in full pay no interest? | Yes: a grace period, lost at the due day and regained with the next cycle (G1) | §4.3, `grace`, `NO_GRACE` and V26 to V28 and V31 go; every cycle is charged from its start; the rows of 1026.54 in §1 have nothing to limit. With G2, regaining within the cycle, LEDGER needs a second sum of eight bytes |
| 2 | Do purchases cost interest from their posting day while a balance is carried? | Yes | In a charged cycle §4.2 adds `posted_balance − cycle_purchases`, and §4.3 adds the unpaid part only; the free row of §4.2 goes |
| 3 | One balance with one rate? | Yes | Each further rate takes a second LEDGER slot per account and a second STATEMENT slot per cycle, a type on the request, and allocation by 1026.53(a): the part of a payment above `minimum_due` to the highest rate first, equal rates as one. The id plan changes |
| 4 | May the minimum payment become 1% plus the interest? | Yes. It also raises the cap of the late fee, which is the minimum that was missed: with 334 of 1%, a fee of 2,500 and interest of 950 the next fee may be 3,784, and without the interest 2,834 | §4.5 loses `i`; the warning of 1026.7(b)(12)(ii) becomes due on some statements |
| 5 | Which rates do the accounts have? | Any from 0 to 10,000, carried by the opening. Bands between 0% and 30% are the generator's, and are not set here | Nothing here changes. One rate for all accounts would make it a run parameter and free AUTH `6..8` |
| 6 | Is a part of a cent per statement given to the cardholder? | Yes: D1 truncates and nothing is carried | A remainder of four bytes on LEDGER `28..32`, added to the next product; or a rounding rule in D1 |

The draft does not ask these. They are answered here because a program needs an answer.

| # | Question | Taken | If Julian takes the other |
|---|---|---|---|
| 7 | When a TICK is missing and the step that posts a purchase stands after midnight, from which day is the purchase owed? | From its posting day, so on none of the closed days. The draft has it owed on the last of them | `u` is 0 for the last closed day whatever `S` is |
| 8 | Do unpaid interest and late fees bear interest? | Yes, both, as in the draft's text. The regulation does not prohibit it; other law may (comment 14(a)-4) | The day's balance leaves them out, which needs a second balance on LEDGER and a rule for which part a payment repays |
| 9 | What does a statement without grace say about avoiding interest? | No date, and a sentence that payment by the due day does not avoid interest on the balance | `STMT-122` goes, and the statement is silent |

## 9. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-37 | Rate of an account | hundredths of a percent, 0 to 10,000, fixed by the opening |
| HR-38 | Balance charged | the sum of the end-of-day balances, new purchases included from their posting day, late fees and earlier interest included |
| HR-39 | Days in a year | 365, also in 2028 |
| HR-40 | Rounding of interest | truncated once per statement, no remainder kept, no minimum charge |
| HR-41 | Condition for grace | the whole new balance credited by the due day; regained with the next cycle |
| HR-42 | Interest in the minimum payment | in full, beside the late fee |
| HR-43 | Calendar year of interest | that of the closing day of its statement, as for fees (HR-36) |

HR-18 accepts `R` up to 4, HR-24 gains version 4, and HR-27 takes the minimum of §4.5.

## 10. Sources

Regulation Z was opened at the eCFR's versioner service in the issue of 2026-12-22. The files of 1026.5, .7, .10, .13, .52, .53, .54, .55 and Supplement I have the SHA-256 values listed in `../card-year-design.md` §8.2. Two sections are not in that registry:

| Part | SHA-256 | Used for |
|---|---|---|
| 1026.14 | `616d2daa460f6ac9a9a10e3740d5dd210b432f744d3dc08f4e6bb68c6f0869da` | (b): the annual rate is the periodic rate times the periods in a year, which is why `rate / 365` a day is the rate disclosed |
| 1026.60 | `acfddaef19631cfe6ac3e7caad91ec5bb285111f1cca106e8290556920fc953c` | (g): names of the balance methods |

The regulation's own example (comment 54(a)(1)-6.i) assumes a cycle that ends on the last day of the month, which no account of the card year has. Its amounts and day counts give 615,000 cent-days, and 252 cents at 15%.

## 11. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **A purchase posted by a step that closes several days** | Owed from its posting day; when the step does not stand at midnight, on none of the days it closes | Owed on the last closed day in every case, as the decision draft words it | A step at 01:00 on the 15th ends a window of the 15th. Under the draft's wording a purchase made at 00:30 on the 15th would cost interest for the 14th. The two readings agree whenever the step stands at midnight. To reverse it, `u` is 0 for the last closed day whatever `S` is |
| **Payments credited by such a step** | Count on every day it closes | Counted from the posting day like purchases | It is what the due test does with them (rules §6.5), and it never costs the cardholder anything |
| **Purchases of a step that closes a cycle and further days** | Left out of the additions of all its days but one that ends at `S` | Counted from the day after the close, because the statement contains them | They have one posting day, and no statement moves it |
| **Days a step closes before the opening it contains** | Added to the sum like the others | Left out | The cycle close counts them too. It costs nobody anything: an account's first cycle is free, so its sum is dropped |
| **V30 without its inputs** | Named as skipped | Left out of the report | V30 alone recomputes a sum, so its absence must show |
| **Sum of a free cycle** | Kept on LEDGER during the cycle, dropped at the close | Not kept; the purchases' days recounted when grace is lost | A recount would have to read every approval of the account. The cost: `LEDGER.interest_sum` of a free cycle is not a charge, and a reader must look at `grace` |
| **Sum on a free statement** | 0 | The dropped sum | The statement shows the balance to which the rate was applied (1026.7(b)(5)); it was applied to none |
| **Amount that keeps grace** | The whole `new_balance` | The purchases on the statement, without fee and interest | One amount is on the statement and one test reads it. Comment 54(a)(1)-1 leaves such conditions to the issuer |
| **A statement that is never tested** | Counts as not failed | Tested at the next close | It leaves no past-due mark either (rules §6.5), and it arises only when a statement is cut late |
| **A rate of 0** | An ordinary rate: sums and marks are kept | No sums at a rate of 0 | One rule for all accounts, and a version 4 run with rates of 0 can be compared with version 3 |
| **Remaining edge of grace: a purchase made in a cycle charged from its start, after which the old balance is paid in full** | Charged from its posting day to the close | Free from the day the test passes | The issuer in comment 54(a)(1)-2.ii.A does the same. Sparing it needs a second sum |

## 12. Not Covered

Allocation of payments among rates (1026.53), cash advances, promotional and penalty rates, a change of rate, the explanation of the balance on a statement or the name of its method with a telephone number (1026.7(b)(5)), the repayment estimates of 1026.7(b)(12), a minimum interest charge, and the adjustments of 1026.54(b).
