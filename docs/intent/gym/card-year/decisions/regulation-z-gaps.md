---
node: card-year
---

# Decision: Where the Card Year Does Less than Regulation Z

**Status: draft for decision. No option here is chosen or built until Julian chooses it.**

## 1. Context

The card year takes its statement dates, the crediting of payments and the shape of its late fee from Regulation Z (12 CFR Part 1026). In some places it does less than a clause asks, or takes a side where the text leaves a doubt. `../rules/rules-design.md` names each of these places where it occurs. This document asks what to do about those whose repair would change an outcome, a byte or a line of output.

All clauses are those of the eCFR issue of 2026-12-22, with the official comments of Supplement I (`../card-year-design.md` §8).

| # | Clause | Reached by | Effect today |
|---|---|---|---|
| 1 | 1026.10(a), a payment is credited as of its receipt | hostile streams only | a payment is lost for good |
| 2 | 1026.11(a)(2), (3), refund of a credit balance | the named set `year` | a credit is carried without limit |
| 3 | 1026.7(b)(11)(i)(B), the statement names the possible late fee | every version 3 statement | the amount is not shown |
| 4 | 1026.10(b)(2)(ii), earliest cut-off | every run with payments | met or not, depending on a place that is not named |
| 5 | 1026.10(c), reversal of a charge caused by late crediting | hostile streams only | the fee stays |
| 6 | 1026.52(b)(1)(ii), amounts of a late fee | every version 3 run by default | $30 and $41, not printed today and in force only by inference |
| 7 | 1026.7(b)(2), (3), (9), (12), contents of a statement | every statement | parts are missing |

## 2. Criteria

- **K1, no money disappears.** The card year claims that no cent is lost or altered. A rule that loses one is worse than a line missing from a statement.
- **K2, earlier rules versions keep every byte.** A changed outcome takes a new rules version.
- **K3, room.** LEDGER has 17 free bytes and STATEMENT 8, and interest has claims on both (`../rules/rules-design.md` §12). A payment is handled at intake by an operator that owns only LEDGER `32..40`, and those bytes are full.
- **K4, a repair can be attacked.** A repair no stream can exercise proves nothing.

## 3. The Questions

### Question 1. Should a payment that a higher number overtook be credited?

**The clause.** 1026.10(a): a payment is credited as of the date of receipt, except where a delay causes no charge. The exception covers a delay, not a payment that is never credited.

**Today.** An account's payments carry ascending numbers, and LEDGER remembers the highest one taken. A lower number that arrives later has no effect, because it cannot be told from a repeat. Of two payments whose order is exchanged, the first number is lost. Example at version 3: payment 1 of 100 cents on 10 January and payment 0 of 600,000 cents on 12 January, due day 24 January. On 25 January the account owes 602,900 cents, is past due and has been charged 3,000. The generator numbers payments in stream order, so no well-formed stream holds such a pair. The mutation `payment_numbers_exchanged` makes one.

| Option | What it means | Cost |
|---|---|---|
| A. Leave it | The gap stays stated in the rules | K1 is broken in hostile streams, and only the stream shows it |
| B. Remember the last 32 numbers | A `u32` map beside the highest number; a lower number not yet taken is credited | Four bytes of LEDGER, `28..32`, move to the operator that takes payments. A payment overtaken by more than 32 numbers is still lost. A new rules version |
| C. A slot for each payment | Every payment is recorded, and a repeat is recognised by its slot | A new slot kind and a larger table. It also gives Question 7 the single payments of a statement |

**Recommended: B**, in the next rules version that touches payments, and A until then. It ends the loss for every reordering a stream is likely to hold, for four bytes. Interest has a use for the same bytes (the last day accrued), which also fits `60..64`.

### Question 2. Should a credit balance be refunded?

**The clause.** 1026.11(a)(2): refund within seven business days of a written request. 1026.11(a)(3): a good faith effort to refund what remains in the account for more than six months. Both concern a credit balance above $1.

**Today.** A credit balance is carried until purchases use it up. In the set `year` with its default seed, 225 of 1,000 accounts are in credit by more than $1 at some time, and one, account 75, stays so without a break for 186 days, from 19 April 2028. That is more than six months.

| Option | What it means | Cost |
|---|---|---|
| A. No refund | The gap stays stated | An ordinary year contains a case the regulation speaks to |
| B. Refund by settlement | The step that cuts a statement refunds a credit that has stood on enough statements in a row | A rule for counting six months; a place for the refund on LEDGER and STATEMENT, since the new balance no longer follows from purchases, payments and fee |
| C. Refund on request | A new record kind, and a deadline in business days | A calendar of business days, beside the cost of B |

**Recommended: B, with the rest of the account (area 6)**, whose bytes are being shared out in any case. Comment 11(a)-1 allows an earlier refund, so the rule may count statements and err on the early side. C adds a calendar for little that B does not test.

### Question 3. Should the text of a version 3 statement name the late fee that may be charged?

**The clause.** 1026.7(b)(11)(i)(B): each statement gives the amount of any late fee that may be imposed. Where the amount can vary, the issuer may state the range, or the highest fee with an indication that it could be lower.

**Today.** The two amounts are run parameters. No slot holds them and no line of output shows them. The totals of fees already appear when a program shows a statement as text (`STMT-063`, `STMT-064`).

| Option | What it means | Cost |
|---|---|---|
| A. Leave it out | The gap stays stated | — |
| B. Show it as text | One line on the text form, such as "late fee up to $41.00", with the higher of the two run parameters | One requirement line and one line of output; no slot byte and no digest changes |
| C. Store it on STATEMENT | Two bytes of the last eight | Room that interest needs, for a value that is the same on every statement of a run |

**Recommended: B.** It is cheapest before the text form of version 3 is fixed by golden files.

### Question 4. Where is the place at which payments are received?

**The clause.** 1026.10(b)(2)(ii): a cut-off may be no earlier than 5 p.m. on the due date at the location the creditor specifies for receiving payments.

**Today.** The cut-off is 00:00 UTC, and no place is named. That is 19:00 in Eastern and 16:00 in Pacific standard time.

| Option | What it means | Cost |
|---|---|---|
| A. Name a place that keeps UTC | One house rule: the issuers receive payments at a place whose clock is UTC | None in bytes. The place is an invention, like the issuers |
| B. Leave it unnamed | The rules keep saying where the bound is met and where not | The clause is neither met nor broken |
| C. A later cut-off | Payments count until 01:00 UTC of the next day, 17:00 Pacific standard time | The due test no longer falls on the day boundary; new outcomes for payments near it; a new rules version |

**Recommended: A.** Days are already UTC throughout (HR-1), and the sentence settles the clause.

### Question 5. Should a late fee be taken back when a payment was credited too late?

**The clause.** 1026.10(c): when an issuer fails to credit a payment in time to avoid a charge, it credits the charge back during the next billing cycle.

**Today.** A payment is received when it stands in the stream, not when its stamp says. A payment stamped 24 January 23:59:59 that stands after the TICK of 25 January 00:00 is late, and the fee it brings stays. Whether the clause applies depends on what the stamp means. Read as the moment the payment reached the issuer, or as the moment the cardholder authorized it on the issuer's web site (comment 10(a)-2, 2.iv), it makes the fee one that must be reversed. A well-formed stream has no such payment.

| Option | What it means | Cost |
|---|---|---|
| A. Position is receipt | As the rules say today; no payment that is credited is credited late | The stamp of a payment means nothing for its account |
| B. Reverse the fee | A payment stamped on or before the due day, and standing after it, takes the fee back when it completes the minimum | LEDGER needs a sum of such payments; a false stamp would earn a reversal; a new rules version |

**Recommended: A.** Every leg goes by position, and B would make one of them trust a stamp nobody can check. The other case the clause reaches, an overtaken payment, is settled by Question 1.

### Question 6. Which default amounts should the late fee have?

**The clause.** 1026.52(b)(1)(ii) prints a safe harbor of $8, and of $32 and $43 for an issuer with fewer than one million open accounts. A court stayed the rule that wrote these figures before it took effect, and vacated it on 15 April 2025. The text before it had $30 and $41, which the same court called the current safe harbor on 6 December 2024. No official text published since the vacatur says which amounts are in force (`../rules/rules-design.md` §13). A higher fee is allowed in every case to an issuer that bases it on its costs ((b)(1)(i)).

**Today.** 3,000 and 4,100 cents.

| Option | What it means | Cost |
|---|---|---|
| A. Keep 3,000 and 4,100 | The text before the vacated rule | Rests on the inference that the vacatur restored it |
| B. 800 and 800 | The printed safe harbor for a large issuer | A figure of a vacated rule; first and repeat fee no longer differ, so the default run stops testing the six cycles |
| C. 3,200 and 4,300 | The printed safe harbor for a smaller issuer | A figure of a vacated rule |

**Recommended: A.** It takes no figure from a vacated rule and keeps the repeat amount under test. The amounts are parameters, so B and C can be run at any time.

### Question 7. Should the statement carry what 1026.7(b) still asks for?

**The clauses.** (b)(2) with 1026.8(a)(1)(ii): the seller's name and place for each purchase. (b)(3): each credit with its amount and, once a delay can cost a charge, its date. (b)(9): an address for billing errors. (b)(12): the warning about minimum payments, with estimates.

**Today.** Purchases have a merchant's number. Payments appear as one sum. The address and the warning do not exist.

| Option | What it means | Cost |
|---|---|---|
| A. Leave them out | The rules list what is missing and claim no complete statement | — |
| B. Add the single payments | A slot for each payment, as in Question 1 C | A larger table |
| C. Add all of it | Merchant names in the generator, estimates by Appendix M1, fixed text | An area of its own, most of it presentation |

**Recommended: A.** None of it moves money. The estimates of (b)(12) become worth computing when interest exists, and belong to that area.

## 4. What Only Julian Can Decide

1. **Credit an overtaken payment, by remembering the last 32 numbers, in the next rules version that touches payments?** Recommended: yes.
2. **Refund a credit balance that has stood for about six months, together with the rest of the account?** Recommended: yes, without refunds on request.
3. **Show the highest possible late fee on the text of a version 3 statement?** Recommended: yes, before its golden files exist.
4. **Say that the issuers receive payments at a place that keeps UTC?** Recommended: yes.
5. **Keep position in the stream as the moment of receipt, with no reversal of a fee?** Recommended: yes.
6. **Keep $30 and $41 as default late fees?** Recommended: yes, until an official text states the amounts in force.
7. **Leave seller names, single payments, the billing-error address and the repayment warning off the statement for now?** Recommended: yes.
