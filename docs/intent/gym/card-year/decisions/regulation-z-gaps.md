---
node: card-year
---

# Decision: Where the Card Year Does Less than Regulation Z

## Context

The card year takes its statement dates and the crediting of payments from Regulation Z (12 CFR Part 1026). In some places it does less than a clause asks, or takes a side where the text leaves a doubt. `../rules/rules-design.md` names each place where it occurs. This document decides which of them are repaired, and which are stated and left.

If a gap is left without a word, a reader takes the card year for more than it is. If one is repaired without need, an outcome changes, and the few free bytes of a slot are gone before interest arrives.

Rules versions 1 and 2 are built. Version 3, which adds the late fee, is specified in `../rules/rules-design.md` and not built. Gaps 3, 5 and 6 concern that fee, and gap 1 is repaired together with it: the rules of version 3 hold the repairs of gaps 1 and 3.

All clauses are those of the eCFR issue of 2026-12-22, with the official comments of Supplement I (`../card-year-design.md` §8).

| # | Clause | Reached by | Effect in version 2 |
|---|---|---|---|
| 1 | 1026.10(a), a payment is credited as of its receipt; 1026.5(b)(2)(ii)(A)(2), a minimum payment received within 21 days of the statement is not late | hostile streams only | an overtaken payment is lost for good |
| 2 | 1026.11(a)(2), (3), refund of a credit balance | the named set `year` | a credit is carried without limit |
| 3 | 1026.7(b)(11)(i)(B), the statement names the possible late fee | every version 3 statement | none |
| 4 | 1026.10(b)(2)(ii), earliest cut-off | every run with payments | kept or not, depending on the place where payments are received |
| 5 | 1026.10(c), reversal of a charge caused by late crediting | hostile streams of version 3 only | none |
| 6 | 1026.52(b)(1)(ii), amounts of a late fee | every version 3 run by default | none |
| 7 | 1026.7(b)(2), (3), (9), (12), contents of a statement | every statement, at version 1 as well | parts are missing |

## Decision Elements

**Gate**

- **G1, an operator writes only bytes of its own** (inherited). A mask holds for a byte range on every slot kind, and the masks of two operators share no byte (`../engine/engine-design.md` §3). A payment is taken in by `card.network`, which owns `32..40`.

**Weighted criteria**

- **C1, no money disappears**: major. The card year claims that no cent is lost or altered. A rule that loses one is worse than a line missing from a statement.
- **C2, an outcome rests on what can be checked**: major. Another program can derive it from the stream, and no field that may be wrong without notice decides about money (tenets: bit-exact determinism over runtime ergonomics; local deterministic proof over cloud-scale evidence).
- **C3, room**: moderate. In version 2, 19 bytes of LEDGER and 10 of STATEMENT are free. The late fee and interest have claims on both (`../rules/rules-design.md` §12).
- **C4, a repair can be attacked**: moderate. A repair that no stream can exercise proves nothing.
- **C5, no figure passes for law that is not shown to be law**: moderate.

A changed outcome takes a new rules version whichever option is chosen, so that earlier versions keep every byte.

## Options in the Domain

### 1. A payment that a higher number overtook

1026.10(a) asks that a payment be credited as of the date of receipt, except where a delay causes no charge. The exception covers a delay, not a payment that is never credited.

An account's payments carry ascending numbers, and LEDGER remembers the highest one taken. A lower number that arrives later has no effect, because it cannot be told from a repeat. An account that owes 600,000 cents, with 6,000 due on 24 January, receives payment 1 of 100 cents on 10 January and payment 0 of 600,000 cents on 12 January. On 25 January it owes 599,900 cents and is past due. The generator numbers payments in stream order, so no well-formed stream holds such a pair; the mutation `payment_numbers_exchanged` makes one.

- **A. Leave it and state it.** Fails C1, though in hostile streams only.
- **B. A map of the last 32 numbers.** Four bytes at LEDGER `28..32`. *Eliminated by G1*: on AUTH the same bytes are `holds_window`, which `card.issuer` writes.
- **C. The last five numbers, in the payment's own bytes.** `payments_window` has 48 bits, and its sum stays below `2^43` (`../rules/rules-design.md` §2.3), so five bits of LEDGER `32..38` are free. Bit `k`, from 0 to 4, says that payment `payment_next − 2 − k` is still owed. Strong on C1 for every overtaking by at most five numbers, and on C3, since it takes no free byte. Strong on C4: the mutation above exercises it. A well-formed stream leaves all five bits 0.
- **D. A slot for each payment.** Strong on C1 without a limit. Weak on C3: a new slot kind and a larger table. It would also give a statement its single payments (gap 7).

### 2. Refund of a credit balance

1026.11(a) speaks of a credit balance above $1. (a)(2) asks for a refund within seven business days of a written request, (a)(3) for a good faith effort to refund what remains for more than six months.

A credit balance is carried until purchases use it up. The ordinary set `year` reaches the case: with its default seed 225 of 1,000 accounts are in credit by more than $1 at some time, and account 75 stays so without a break for 186 days, from 19 April to 23 October 2028.

- **A. No refund, stated.** Passes C1: the balance stays on the ledger and on every statement cut meanwhile. Costs nothing.
- **B. Refund by settlement.** The step that cuts a statement refunds a credit that has stood on enough statements in a row; comment 11(a)-1 allows an earlier refund. Weak on C3: the new balance no longer follows from purchases and payments, so the refund needs a place on LEDGER and STATEMENT.
- **C. Refund on request.** A record kind and a calendar of business days, beside the cost of B.

### 3. The possible late fee on a statement

1026.7(b)(11)(i)(B) asks each statement for the amount of any late fee that may be imposed. Where the amount can vary, the range will do, or the highest fee with an indication that it could be lower.

Versions 1 and 2 have no late fee, so there is nothing to name. In version 3 the two amounts are run parameters, which no slot holds.

- **A. Leave it out.** A gap that a reader of a statement notices at once.
- **B. A line of the statement's text form**, such as "late fee up to $41.00", with the higher of the two parameters. No slot byte and no digest depends on it.
- **C. Two bytes of STATEMENT.** Weak on C3, for a value that is the same on every statement of a run.

### 4. The place where payments are received

1026.10(b)(2)(ii) allows a cut-off no earlier than 5 p.m. on the due date at the location the creditor specifies for receiving payments. The cut-off is 00:00 UTC, which is 19:00 in Eastern and 16:00 in Pacific standard time.

- **A. A place that keeps UTC.** The clause is kept. The place is an invention, like the issuers, and changes no outcome.
- **B. No place named.** The clause is neither kept nor broken.
- **C. A cut-off at 01:00 UTC**, 17:00 in Pacific standard time. The due test leaves the day boundary, and payments near it have new outcomes.

### 5. A payment that is stamped in time and stands late

1026.10(c) asks an issuer that credited a payment too late to avoid a charge to credit the charge back during the next billing cycle.

A payment is received when it stands in the stream, not when its stamp says. One stamped 24 January 23:59:59 that stands after the TICK of 25 January 00:00 is late. In version 2 it leaves a past-due mark, and there is no charge to credit back; in version 3 it can cost a late fee. Whether the clause then applies depends on what the stamp means. Read as the moment the payment reached the issuer, or as the moment the cardholder authorized it on the issuer's web site (comment 10(a)-2.iv), it would make the fee one to be credited back. A well-formed stream has no such payment.

- **A. Position is receipt, and a fee stays.** Strong on C2: every leg goes by position.
- **B. The fee is taken back.** Weak on C2: money would depend on a stamp that nothing can check. Weak on C3: LEDGER would need the due day and a sum of such payments.

### 6. The default amounts of the late fee

1026.52(b)(1)(ii) prints a safe harbor of $8 for a late fee, and of $32 and $43 for an issuer with fewer than one million open accounts. A court stayed the rule that wrote these figures on 10 May 2024, before it took effect, and vacated it on 15 April 2025. The text before it had $30, and $41 for a repeat. The same court called those the current safe harbor on 6 December 2024, before the vacatur. That they are in force is therefore an inference; none of the sources in the registry (`../card-year-design.md` §8.1) says which amounts have been in force since the vacatur. An issuer that bases its fee on its costs may charge another amount ((b)(1)(i)).

- **A. 3,000 and 4,100 cents.** Passes C5 when labelled as chosen. Strong on C4: the first and the repeat amount differ, so a default run tests the span of six cycles between them.
- **B. 800 and 800.** Weak on C5, a figure of a vacated rule, and on C4, since the two amounts no longer differ.
- **C. 3,200 and 4,300.** Weak on C5, for the same reason.

### 7. The rest of the statement

(b)(2) with 1026.8(a)(1)(ii) asks for the seller's name and the place of each purchase; the place may be omitted for some, such as an internet or telephone order. (b)(3) asks for each credit with its amount and, once a delay in crediting can cause a charge, its date. (b)(9) asks for an address for notices of billing errors, (b)(12) for a warning about minimum payments with estimates. The card year has a merchant's number, the payments of a cycle as one sum, and neither address nor warning.

- **A. Leave them out and list each omission.** None of them moves money, so C1 is untouched.
- **B. Add the single payments.** A slot for each payment, as in option D of gap 1.
- **C. Add everything.** Merchant names in the generator, estimates by Appendix M1 and fixed text: an area of its own, most of it presentation.

## Selection

| # | Gap | Decision | Takes effect |
|---|---|---|---|
| 1 | An overtaken payment | **C.** It is credited, with five bits in LEDGER `32..38` | with version 3; specified, not built |
| 2 | Refund of a credit balance | **A, for now.** It is not refunded, and the rules say so | version 2, as it is |
| 3 | The possible late fee on a statement | **B.** The text form names the higher parameter, as the most the fee can be | with version 3; specified, not built |
| 4 | The place where payments are received | **A.** A place that keeps UTC | version 2; no outcome changes |
| 5 | A payment stamped in time that stands late | **A.** Position in the stream is the moment of receipt; no fee is credited back | version 2, as it is; for the fee, with version 3. From `R_STATEMENT` on position still decides, and the issuer can give the charge back by a correction (`statement-completeness.md`) |
| 6 | The default late fees | **A.** 3,000 and 4,100 cents | with version 3; specified, not built |
| 7 | Seller names, single payments, the address for billing errors, the repayment warning | **A.** They are left out, and the rules list each | every version below `R_STATEMENT`, as it is. From it on **C**, but for the names, the address and the single payments (`statement-completeness.md`) |

The decision turns on C1. An overtaken payment is the one gap in which money disappears, so a sentence in the rules is not an answer to it. In every other gap nothing is lost, and stating it is honest and costs nothing, except where the repair costs as little as the statement: the place of receipt is one house rule, and the possible fee is one line of output.

Gap 1 joins version 3 and gets no version of its own, because version 3 is not built and every version has to be kept for good. Versions 1 and 2 stay as they are, and in version 2 an overtaken payment is lost.

**What it obliges**

- `../rules/rules-design.md` states each of these gaps that version 1 or 2 has: §6.4 what a statement leaves out, §6.5 and §11 the overtaken payment, the credit balance, the moment of receipt and the place.
- Version 3 credits a payment whose bit is set and then clears the bit, so that a repeat still has no effect. The settlement step credits the sum alone and keeps the bits. A pinned hostile stream shows the credit, because no well-formed one can.
- The rules of version 3 say that a payment whose number is more than five below the highest is still lost, without a dead letter. Five is a count of numbers, whether or not a payment came for each.
- A payment credited after it was overtaken is received when its own record stands in the stream (gap 5). A past-due mark or a late fee that came before it stays.
- Versions 2 and 3 are sure to give equal tables only where each account's payment numbers come in order with none left out and no late fee is charged.
- The text of every version 3 statement names the greater of the two fee amounts with the words "up to", also on a statement that asks for no payment. No slot holds it.
- The late-fee amounts are described as chosen for the card year, never as the regulation's current figures.
- With the late fee, (b)(3) asks for the date of each credit as well, and the rules of version 3 add that to the list of what a statement leaves out.

**What it forecloses.** The five bits above the sum of the window hold `payments_owed` from version 3 on. No later version can widen the sum or use them for something else, and none can remember a sixth number without another byte of LEDGER.

**What would reopen it**

- A second rate or another kind of fee lands. The refund of gap 2 is then weighed again. With interest at one rate (`../rules/interest-design.md`) a credit balance is still carried, earns nothing and is charged nothing. The estimates of (b)(12) come with the version that completes the statement, `R_STATEMENT` (`../rules/statement-design.md` §1).
- An official text states the late-fee amounts in force.
- An area gives every payment a slot of its own. Gap 1 would then have no limit of five, and the statement could list its payments.
