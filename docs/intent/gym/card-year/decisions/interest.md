---
node: card-year
---

# Decision: Interest on the Account

> **Status: draft for decision.** Nothing in this document is built or specified. It proposes rules version 4, which follows the late fee of version 3.

## Context

An account of the card year borrows for nothing. Its LEDGER slot says what it owes, a statement asks for a minimum payment, and a cardholder who pays late or in part pays no price for the time. Interest adds that price. In the path (`../card-year-design.md` §5) the row *Statement* loses "no interest", and in the landing order (§6) this is the second half of area 6, whose attack is *interest against exact rational arithmetic*, and month ends.

Regulation Z does not say how interest is computed. It prescribes what a statement discloses and sets limits. The method is therefore the card year's own, a house rule, inside these limits:

| Limit | Source |
|---|---|
| A grace period is optional and may carry conditions. If there is one, the statement is delivered at least 21 days before it expires | 1026.5(b)(2)(ii)(B)(1); comment 54(a)(1)-1 |
| When grace is lost, no interest on days before the most recent cycle, and none on the part of the balance repaid before grace expired | 1026.54(a)(1)(i), (ii) |
| The two-cycle average daily balance is not allowed when grace is lost | comment 54(a)(1)-4 |
| A payment counts from the day of receipt, unless a delay costs the cardholder nothing | 1026.10(a) |
| Money above the minimum goes to the balance with the highest rate first | 1026.53(a) |
| A rate does not rise, outside listed exceptions. A rise by advance notice is excluded in an account's first year | 1026.55(a), (b)(3)(iii) |
| The statement shows the rate, the balance it was applied to and how that was determined, the interest of the period and of the calendar year to date, and the date by which grace expires | 1026.7(b)(4), (5), (6)(ii), (8) |
| Interest on unpaid earlier interest is not prohibited by the regulation; other law may prohibit it | comment 14(a)-4 |

The sections 1026.5, .7, .10, .53, .54 and .55 and Supplement I are in the registry (`../card-year-design.md` §8). The texts of **1026.14** (how an annual percentage rate is determined) and **1026.60(g)** (names of balance methods) are not; `../rules/interest-design.md` §10 gives their hashes.

**What exists already.** The due test reads, for every closed day and account, the last statement and the payments credited since its cut. A step at 00:00 UTC posts and credits everything received that day before it closes the day. So at the close of a day `LEDGER.posted_balance` is that day's balance, and one pass over all accounts already runs there.

## Criteria

In the project's order; the first two are gates.

- **Gate 1.** Every stream has one outcome, and versions 1 to 3 keep every byte.
- **Gate 2.** The engine as it is, without a request of `../engine/engine-design.md` §8.
- **C1, resilience.** All of it is state that a kill between two days must preserve, bounded by the run parameters.
- **C2, exactness.** Integers only, few divisions, and a result that an independent program can check as a fraction without a tolerance.
- **C3, an attack that can fail** lands with it.
- **C4, thinnest complete slice**, but one in which the limits of 1026.54 apply to something.

Interest joins an account's balance, its last statement and its days. No record can do that: it is work of settlement throughout. Intake adds only the rate.

## Question 1: which balance is charged, and how is it kept?

All options post interest once per cycle, at the close, as one sum. Posting it daily would divide and round up to 31 times a cycle and need a field for fractions of a cent.

**The balance**

| | A. Daily balances, new purchases included | B. Daily balances, new purchases excluded |
|---|---|---|
| Charged on a day | `posted_balance` at the day's close, 0 when negative | the same less `cycle_purchases` |
| A purchase costs interest | from the day it is posted, when the cycle is charged | from the cycle after its own |
| Bytes, records, engine | the same | the same |
| Consequence | an account that carries a balance has no free purchases, so losing grace has an effect worth attacking | gentler; losing grace changes less, and an error in it shows less |

The day of posting, not of purchase, starts the count. Comment 7(b)(5)-5 describes the practice, and the table knows that day (`APPROVAL.settled_s`).

**The sum.** For an average daily balance the average is not needed. Interest is the *sum* of the daily balances times a daily rate, and that sum is one of the forms in which the balance may be disclosed (comment 7(b)(5)-4.i.C). The method has a name in comment 7(b)(5)-7, "average daily balance (including new purchases)". A cycle that loses grace after a part payment leaves the part repaid in time out of the sum (Question 2). That needs no other name: under 1026.60(g), methods that differ in the allocation of payments or in the existence or length of a grace period are not separate methods.

| | K1. One addition per closed day | K2. Balance times days, added when the balance changes | K3. Nothing kept; computed at the close |
|---|---|---|---|
| Bytes | the sum, 8: LEDGER `40..48` | the sum, and the day it is good for: 4 more, LEDGER `28..32` | none on LEDGER, but the day of each payment is in no slot: a slot kind for payments |
| Stream, generator | — | — | — |
| Oracle | a loop over days | the same result by other means | a scan of the account's approvals and payments |
| Invariant at a barrier | the sum of the open cycle, from approvals and the ingress payments | the same, after extending to the barrier's day | nothing to check until the close |
| Attack | a kill between any two days of a cycle | the same; and every order of changes within one day | the scan only |
| Engine | writes every LEDGER slot once a day | writes only slots that changed. Matters only if the engine marks written pages (request 3) | reads every approval of the account |

**Take A with K1.** The charged quantity is then a field that already exists, added once per day in a pass that already runs. K2 saves writes that no commit is spared today, and it is a good second formula for a test. K3 makes payments an entity for this one purpose.

## Question 2: the grace period

A cycle is *charged* or *free*. The question is what makes it so. In all options with grace, it expires at the end of `due_day`, which is at least 21 days after the cut already, and its test is the due test with another amount: `cycle_payments >= new_balance` of the last statement. A statement with a balance of 0 or less passes.

| | G0. No grace period | G1. Lost at the due day, regained with the next cycle | G2. As G1, but regained within the cycle |
|---|---|---|---|
| Rule | every cycle is charged | a cycle starts charged when the statement before the last was not paid in full by its due day. A free cycle becomes charged when the last statement fails the test | when a charged cycle passes the test, its new purchases become free at once; only the old balance is charged up to its payment |
| Someone who always pays in full | pays interest | pays none | pays none |
| Bytes | none | two bits, LEDGER `57`; one bit of STATEMENT `flags` | the same, and a second sum of 8 bytes, because old balance and new purchases must be told apart until the due day |
| Stream, generator | a rate only | payers who miss once and recover, and who pay a cent too little | the same |
| Oracle | one rule | three cases per cycle | four |
| Invariants | interest on every positive sum | a statement's sum is 0 unless it or the one before it says that grace was lost | the same, and a relation between two sums |
| Attack | arithmetic only; 1026.54 has nothing to limit | both sides of the due day, part payments, loss and recovery | the same |
| Engine | no request | no request | no request |

**How G1 meets 1026.54(a)(1)(ii) without a further byte.** Interest is charged for the days of the cycle in which grace is lost, never for an earlier one. Of the old balance only the unpaid part may be charged, though on each of those days, while a payment arrives on some day in between. So:

- while a cycle is free, a closed day adds `cycle_purchases` to the sum, not the balance;
- when the due test fails in a free cycle, it adds `(new_balance − cycle_payments) × (due_day + 1 − cut_day)` once: the unpaid part, for each day from the cut to the due day. An ordinary cut falls on the first day of the cycle; after a late one, the days before it are free;
- from the next day on, a closed day adds the whole balance, as in a cycle that started charged;
- a cycle that is still free at its close drops the sum, and its statement shows 0.

With the balances, dates and rate of the regulation's own example (comment 54(a)(1)-6.i), and its $500 as all that is paid, this gives what the comment allows: a balance of $600 at the close of March, a purchase of $150 on 10 April, $500 paid on 25 April, the due day. The sum is `15,000 × 16 + 10,000 × 25 + 25,000 × 5 = 615,000` cent-days, which is $100 for 30 days and $150 for 21.

**Take G1.** G0 is lawful and the thinnest, but it would leave the limits that make this area hard to a later version. G2 is kinder to the cardholder and costs a sum. In a charged cycle that is paid in full, G1 charges the new purchases as well, as the issuer in comment 54(a)(1)-2.ii.A does. A later version can refine it.

## Question 3: the rate, the division, the rounding

| | R1. Basis points, one division | R2. A daily rate as a decimal fraction | R3. As R1, and the remainder is carried |
|---|---|---|---|
| Held as | hundredths of a percent a year, `u16`, e.g. 2,499 for 24.99% | parts of 10^10 a day, `u32` | as R1 |
| Interest of a cycle | `sum × rate / 3,650,000`, truncated (3,650,000 = 365 × 10,000) | `sum × daily rate / 10^10`, truncated | `(sum × rate + remainder) / 3,650,000` |
| Against exact arithmetic | charged is the exact amount less a part of a cent, per statement | off twice: the rate is rounded before it is used, and the error grows with the sum | exact over any number of cycles, less a part of a cent in all |
| Bytes | the rate, 2: AUTH `6..8` | the rate, 4: AUTH has only 2 for this area | the rate, and 4 for the remainder: LEDGER `28..32` |
| Stream | `ACCOUNT_OPEN` carries the rate in payload `2..4`, zero today | the same, 4 bytes | as R1 |
| Oracle, invariant | one table shows it: `0 <= sum × rate − interest × 3,650,000 < 3,650,000` | shows agreement with the rounded rate only | needs the chain of statements |
| Attack | equality with a fraction rounded down | a tolerance, which can hide an error | equality over the chain |
| Engine | no request: the edge checks the rate, the issuer writes it at the opening in bytes it owns | no request | no request |

**Take R1, truncating.** It is the repository's division, it never charges more than the exact amount, and what the cardholder keeps is less than a cent per statement. Rounding half to even would sometimes charge more. The product can exceed 64 bits at the edge of the accepted run parameters and is formed in 128.

**A year of 366 days.** The divisor stays 365 in 2028 too. An account charged on every day of that year pays 366/365 of its nominal rate, and comment 14(a)-6 allows a variance caused only by 29 February to be disregarded in the disclosed rate. A divisor of 366 would change the daily rate at a year's end inside a cycle, and then a cycle needs two sums.

**Whose rate.** One per account, fixed by its opening. A run parameter for all accounts would be simpler by a payload field, but gives one numeric case per run. The opening is accepted once, so the rate cannot change, and 1026.55 holds because nothing raises a rate. The accepted range should be 0 to 10,000 (100%): the sum then stays below `2^63` for every accepted run, interest on interest included.

## Question 4: how many balances, and where do the bytes come from?

| | B1. One balance, bytes squeezed | B2. One balance, a second slot per statement | B3. A balance per rate |
|---|---|---|---|
| Bytes | LEDGER `40..48` and `57`, AUTH `6..8`, STATEMENT `56..64` and one bit of `flags` | the LEDGER and AUTH bytes of B1; STATEMENT keeps its reserve | a second LEDGER slot per account and a second STATEMENT slot per cycle |
| Slots added | none | `A × C`: 12 per account to the 2,062 of the set `year` | `A × (1 + C)` |
| Id plan | unchanged | `slot_count` and the place of APPROVAL slots depend on `R`, in the engine side, the oracle, the generator and the checker | the same |
| Stream | the rate | the rate | and a type on the request, such as a cash advance |
| Oracle | one sum | one sum | payment allocation, a grace period for one balance and not the other |
| Invariants | those of this page | the interest as a field of its own, compared with the sum | conservation per balance |
| Attack | as in Question 1 to 3 | the same | and allocation at the edge of the minimum and between equal rates |
| Engine | no request | no request | no request |

**Take B1.** Space is no argument against B2. The changed id plan is: every part of the exhibit computes slot ids, and version 4 would gain nothing from it that it needs.

**Why eight statement bytes are enough.** The statement stores the *sum* of the daily balances and not the interest. The interest follows from it twice: by the formula of Question 3, and as `new_balance − previous_balance − purchases + payments − fee`. A table in which the two disagree is wrong, and one table shows it. If the interest were stored alone, the balance it was computed on, which the statement must disclose, could not be recovered. The year to date is the total over the account's statements and needs no byte; comment 7(b)(6)-3.i allows it to be counted in whole cycles.

**What one balance gives up.** Payment allocation (1026.53) has nothing to allocate; balances with one rate may be treated as one (comment 53-4). There are no cash advances, promotional rates or penalty rate, hence no balance protected by 1026.55. A late fee joins the one balance and bears its rate; comment 7(b)(4)-4 describes such a plan. B3 is the place for all of this, and the second slots are paid for when it comes.

**What version 3 has to leave free**: LEDGER `40..48` and one byte of `57..64`, AUTH `6..8`, STATEMENT `56..64` and one bit of `flags`. A fee fits STATEMENT `42..44`, which holds up to $655.35. If the late fee needs STATEMENT `56..64`, B2 becomes the choice.

## Recommended First Slice: Rules Version 4

A with K1, G1, R1, B1: one balance, one fixed rate per account, daily balances that include new purchases, a grace period, interest posted once per cycle.

| Where | Bytes | Holds |
|---|---|---|
| `ACCOUNT_OPEN` payload | `2..4` | the rate, `u16`, 0 to 10,000; above that the leg is dead-lettered. Below version 4 the bytes must be zero, as now |
| AUTH | `6..8` | the rate, written by the issuer at the opening |
| LEDGER | `40..48` | the sum of the current cycle in cent-days, `i64` |
| LEDGER | `57` | bit 0: the cycle began charged. Bit 1: the last statement was not paid in full by its due day |
| STATEMENT | `56..64` | the sum that was charged, `i64`; 0 for a free cycle |
| STATEMENT | `flags`, next free bit | `NO_GRACE`: the statement before this one was not paid in full by its due day, so the cycle after this one is charged from its first day |

LEDGER `40..48` lies in the zone that AUTH and APPROVAL hold for a rule added to a running year. A mask covers every kind of slot, so an operator that claims those bytes later would own them on LEDGER too, and the engine's ownership check would not stop it. That operator must be required to write no LEDGER slot, as `card.issuer` is for `0..32`.

**A closed day**, for all open accounts: the addition of Question 2; then the due tests, that of the minimum and that of the full balance; then the cycle closes. A close computes the interest, adds it to `posted_balance`, writes the statement, sets the sum to 0 and moves bit 1 to bit 0. `open_to_buy` is derived after that, so interest uses up credit. The next statement's balance contains the interest, so unpaid interest bears interest from then on.

**The minimum payment** has to change with it: today's greater of $25 and 1% of the balance does not cover the interest. $2,000 at 24% for 30 days costs $39.45 and asks for $25, so an account that pays every minimum owes more each month. 1026.7(b)(12)(ii) prescribes a separate warning for that case. In version 4 the 1% would be taken *plus the interest of the cycle*; the bounds by the balance and by `MAX_AMOUNT` stay.

**Edges the rules must state**

- *Several days closed by one step.* The step has posted clearings from any of these days. For each day but the last, what the step posted is taken off the amount that the day adds, never below 0, so that no purchase is charged for a day before the step's last one. Payments count for all the days. The handler needs the amount only while it works on the account; it is no state.
- *A statement never tested*, because it was cut late: the next cycle is free, as such a statement leaves no past-due mark either.
- *The first cycle* is free. The earliest interest is on an account's second statement, so the one-month slice shows none.
- *An account not open* and a day with a credit balance add 0. A credit balance earns nothing.
- *The last days of the range*, after an account's last close, leave a sum on LEDGER that no statement shows.

**The generator** gains rate bands with a draw of their own, and two behaviours: one that pays a cent less than the balance, and one that misses the full balance once and then pays in full. It asks the oracle for a statement's balance, as now. The oracle's interface does not change.

**Invariants.** V2 and V3 gain the interest, computed from the sum on the statement and the rate. New ones: the sum on a statement is 0 unless it or its predecessor carries `NO_GRACE`; `PAST_DUE` implies `NO_GRACE`; a statement whose payments stayed below the balance before it, once tested, carries `NO_GRACE`; and, with the ingress payments, the sums equal a count from the approvals' posting days.

**Given up**: everything listed under one balance; the adjustment of interest after a returned payment or a dispute (1026.54(b)), since neither exists; the repayment estimates of 1026.7(b)(12), which become computable and belong to a later version; a notice before a rate changes, since none does.

**What follows**: the repayment estimates of Appendix M1; then a second balance with its own rate (B3), which brings allocation, and with it the exceptions of 1026.55.

## The Attack That Lands with It

**The reference** computes interest from the stream and the posting days as exact fractions, purchase by purchase and payment by payment: what each item costs for each day it was owed, with 0 for a day on which the account is in credit. It has no running sum. Two comparisons are made for every statement: the sum in cent-days must be *equal*, and the interest must be the fraction rounded down.

**Cases with values worked out by hand**, on the worked example of `../rules/rules-design.md` §10.2 at 36.50%, where 1,000 cent-days cost one cent. Account 0 closes with 30,000 cents on 1 January, has its due day on 24 January and closes again on 1 February, 31 days later.

| Payment | Sum on the second statement | Shows |
|---|---|---|
| none | 930,000; interest 930 | the unpaid balance on all 31 days |
| 30,000 in the last window of the due day | 0 | grace kept |
| 30,000 in the first window after it | 690,000; interest 690 | 23 days; the same record on the other side of a TICK |
| 29,999 on the due day | 31; interest 0 | grace is lost by one cent; only `NO_GRACE` and the sum show it |
| 10,000 on 10 January | 620,000; interest 620 | the part repaid costs nothing on any day. A plain sum of balances gives 700,000 |

Further edges:

- Loss, then recovery: the cycle in which the full balance is paid still charges that balance up to the day of payment, and its new purchases; the next cycle is free.
- Sums of 999 and 1,000 cent-days at 36.50%, and the rates 0, 1 and 10,000.
- Every cycle day over December to March, so cycles of 28 to 31 days, a year's end and 29 February.
- A credit balance in a charged cycle; a balance large enough for the product to pass 64 bits.
- A step that closes several days, among them a due day or a cycle day.
- A kill between two days of a charged cycle, and between the due test and the close.

**How it could pass while the feature is wrong**

1. *The cent hides the day.* One day too many on $10 at 20% is about half a cent, and truncation often swallows it. The comparison of the sums prevents this, since cent-days are not rounded.
2. *Nobody pays interest.* If every payer keeps grace, or the stream has one cycle, every sum is 0 on both sides. The suite needs a floor for each: statements with a positive sum, cycles that lost grace after a part payment, cycles that regained it, and charged cycles that contain 29 February.
3. *Both programs share one misreading.* They are written from one text, and the oracle also shapes the stream. The hand-worked values and the regulation's example are held against each program by itself, and the reference is written from the limits in the Context and not from the formula of the due test.

Mutants that must be caught: the paid part charged; the due day counted twice; a divisor of 366; the sum kept in the handler's memory; the grace bit moved one cycle late.

## What Only Julian Can Decide

1. **Should an account that pays in full pay no interest from the first version on?** Recommendation: yes, G1; without a grace period the limits of 1026.54 would never be tested.
2. **Do purchases cost interest from the day they are posted while an account carries a balance?** Recommendation: yes; it is the stricter product, and the one in which losing grace shows.
3. **Is one balance with one rate enough for now, with no cash advances and no payment allocation?** Recommendation: yes; a second rate gets its own version and its own slots.
4. **May the minimum payment change to 1% plus the interest?** Recommendation: yes, in version 4 only; otherwise accounts that pay every minimum can sink deeper each month.
5. **Which rates do the simulated accounts have?** No source sets them. Recommendation: three or four bands of the card year's own between 0% and 30%, labelled as invented, and fixed for the year.
6. **Is a part of a cent per statement always given to the cardholder?** Recommendation: yes; it keeps one division and an exact check.
