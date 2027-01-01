---
node: card-year
---

# Decision: Interest on the Account

## Context

Without interest an account of the card year borrows for nothing. A statement asks for a minimum payment, and a cardholder who pays in part pays no price for the time. This document decides how the card year charges for it. The rules are in `../rules/interest-design.md`.

Regulation Z (12 CFR Part 1026) does not say how interest is computed. It says what a statement discloses and sets limits. The method is therefore the card year's own, inside these limits:

| Limit | Source |
|---|---|
| A grace period is optional and may carry conditions. If there is one, the statement is delivered at least 21 days before it expires | 1026.5(b)(2)(ii)(B)(1); comment 54(a)(1)-1 |
| When grace is lost, no interest on days before the most recent cycle, and none on the part of the balance repaid before grace expired | 1026.54(a)(1)(i), (ii) |
| No balance from the days of two cycles when grace is lost | comment 54(a)(1)-4 |
| A payment counts from the day of receipt, unless a delay costs the cardholder nothing | 1026.10(a) |
| Money above the minimum goes to the balance with the highest rate first | 1026.53(a) |
| A rate does not rise, outside listed exceptions | 1026.55(a), (b) |
| The statement shows the rate, the balance it was applied to, the interest of the period and of the calendar year to date, and the date by which grace expires | 1026.7(b)(4), (5), (6)(ii), (8) |
| Interest on unpaid interest is not prohibited by the regulation; other law may prohibit it | comment 14(a)-4 |

A settlement step at 00:00 UTC posts and credits everything received that day before it closes the day. At the close of a day `LEDGER.posted_balance` is therefore that day's balance, and one pass over all accounts already runs there.

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited).

**Weighted criteria**

- **C1, resilience**: major. Everything is state that a kill between two days must preserve, bounded by the run parameters.
- **C2, exactness**: major. Integers, few divisions, and a result that an independent program can check as a fraction without a tolerance.
- **C3, an attack that can fail**: major. It lands with the area.
- **C4, the thinnest complete slice**: moderate. The limits of 1026.54 must apply to something.

## Options in the Domain

### 1. Which balance is charged?

| Option | Judgement |
|---|---|
| **Daily balances, new purchases included** | A purchase costs interest from the day it is posted when the cycle is charged. Losing grace has an effect worth attacking (C3) |
| Daily balances, new purchases left out | The same bytes. Losing grace changes less, and an error in it shows less |

### 2. How is it kept?

| Option | Judgement |
|---|---|
| **One addition for each closed day, in cents times days** | Eight bytes on LEDGER. Exact, with no division before the close (C2); a kill between any two days of a cycle finds part of it (C1) |
| Balance times days, added when the balance changes | Four bytes more, for the day up to which the sum is good. It spares writes that no commit is spared today. The second model of the rules computes this way |
| Nothing kept, computed at the close | The day of each payment and part is in no slot, so payments would need a slot kind |
| Interest posted each day | Up to 31 divisions a cycle, and a field for parts of a cent (fails C2) |

### 3. The grace period

| Option | Judgement |
|---|---|
| None | Lawful and thinnest. The limits of 1026.54 would have nothing to limit (C4), and who pays in full would pay interest |
| **Lost at the due day, regained with the next cycle** | Two bits on LEDGER and one on a statement. A cycle is charged from its first day when the statement before the last was not paid in full by its due day, and to its close even when the last one is. Comment 54(a)(1)-2.ii.A describes an account that is charged so |
| As before, but regained within the cycle, on the day the old balance is paid | Kinder to the cardholder. It needs a second sum of eight bytes, and LEDGER has no place for one |

### 4. The rate, the division and the rounding

| Option | Judgement |
|---|---|
| **Hundredths of a percent a year, one truncating division for each statement** | Two bytes on AUTH. The interest is the exact fraction less a part of a cent, and never above it (C2) |
| A daily rate as a decimal fraction | Rounded before it is used, so the error grows with the sum and a check needs a tolerance |
| One division, with the remainder carried | Exact over a year. Four bytes more, for less than a cent a statement |
| Rounded to the nearest cent | Sometimes charges more than the exact amount |

The divisor is 365 days in 2028 too (comment 14(a)-6). A divisor of 366 would change inside a cycle at a year's end, and such a cycle would need two sums.

### 5. How many balances?

| Option | Judgement |
|---|---|
| **One balance and one rate for each account** | Fits the bytes that are free. 1026.53 then has nothing to order |
| One balance, with a second slot for each statement | The id plan would depend on the rules version, for room that this version does not need |
| A balance for each rate | Payment allocation, a type on the request, a grace period for one balance and not the other: an area of its own |

### 6. What does the statement store?

| Option | Judgement |
|---|---|
| **The sum of the daily balances** | The interest follows from it and the rate, and again from the balances of the statement. A table in which the two disagree is wrong |
| The interest | The balance on which it was computed, which a statement must disclose, could not be recovered |

### 7. Does the minimum payment contain the interest?

| Option | Judgement |
|---|---|
| **Yes: 1% of the balance, plus the late fee and the interest** | An account that pays every minimum owes less each month once its statements carry the interest. The statement of a free cycle has none to ask for, so the debt can rise once: 200,000 cents at 24%, with every minimum paid on the 20th, go to 201,525, then 199,284 and 197,505 |
| No | A balance of 200,000 cents at 24% costs 3,945 cents in 30 days and asks for 2,500. It grows although every minimum is paid |

### 8. Do unpaid interest and late fees bear interest?

| Option | Judgement |
|---|---|
| **Yes, both, from the day after they are charged** | One balance stays one balance. Allowed by comment 14(a)-4 as far as this regulation goes |
| No | A second balance, with a rule for which of the two a payment lowers |

## Selection

**Interest is rules version 8**, with the marked option of each table. It stands on version 7, holds for a whole run, and takes AUTH bytes 6 and 7, LEDGER bytes 40 to 47 and 57, STATEMENT bytes 56 to 63 and bit 1 of a statement's `flags`.

| Question | Answer |
|---|---|
| Does an account that always pays in full pay interest? | No |
| What if one cent of the balance is missing on the due day? | That cent is charged for each day up to the due day, and the whole balance from the day after it |
| When is grace back? | With the cycle after the one in which a statement is paid in full by its due day |
| Can a rate change? | No, the opening fixes it, between 0 and 100% |
| Which day does a purchase count from? | The day on which it is posted, for each part of a clearing by itself |
| What does a reversal change? | Nothing: it returns no money |
| Which rates do simulated accounts have? | Bands between 0% and 30% that the generator invents |

**What it obliges.** The settlement step has to use the amount that it adds to `posted`, not `posted` itself, because an approval can be posted to in 32 steps. A recount from the stream, with no running sum and no tolerance, has to judge every sum at every barrier.

**What is given up.** Payment allocation, cash advances and penalty rates; adjustments after a returned payment, which rules version 15 brings (`payments.md`), and after a dispute, which rules version 11 brings (`disputes.md`); the repayment estimates of 1026.7(b)(12); a notice of a changed rate, since none changes. A purchase in a charged cycle costs interest up to the close even when everything else has been paid, and the old balance until it is paid, as for the account of comment 54(a)(1)-2.ii.A. A later area relies on this: when a payment comes back and an earlier statement turns out unpaid, the next one bears interest although it was paid in time.

**What it forecloses.** STATEMENT has no free byte left and LEDGER no free field of eight. A second balance or another kind of fee takes a slot of its own.

**What would reopen a question.**

- The third: a stream is to show an account that regains grace within a cycle, and there is room for a second sum.
- The fourth: rates change during a year, or a check over many cycles needs the parts of a cent.
- The fifth: an area brings cash advances or a promotional rate.
- The whole-run rule: a stream needs accounts that begin to bear interest in mid-year. It takes a record that sets the rate of an open account and a rule for the statement that is open at the change.
