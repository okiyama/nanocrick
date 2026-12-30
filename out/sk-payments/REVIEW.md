# Review of the draft "payments completed"

Draft: `docs/intent/gym/card-year/decisions/payments.md`, branch `cc/sk-payments` at `92a9e482`. Documents only; nothing was built or run in Rust.

## Verdict: ACCEPT-WITH-CHANGES

The frame is right: a slot for each payment, a record for a return, payments kept whole, the test remade up to the end of the next cycle, one fee per cycle. My own model gives the draft's figures in tables F and G, column I3 and the full case. No engine change is needed.

A rules text must not be written yet. Six findings are open. In three of them a cardholder can lose money. In two the issuer can. In one, a hostile stream owes 30,000 all year and never sees a fee, a minimum or a cent of interest.

The days are the draft's: S0 closes 1 January, is cut on the 2nd and due on the 24th; S1 is due 24 February, S2 24 March. The year is 2028, so February has 29 days. Amounts are in cents.

---

## Findings to close before a text is written

### M1. Paying and returning avoids every fee and all interest, for ever
**Place:** choice I ("Next cycle", "Later"), choice F (last bullet, and "a return later than that only raises the balance"), choice J4's argument.

The draft remakes a test only when the returned payment *counted in that test*. It says nothing of a payment that lowered the *balance of a cut statement* and then came back. That statement asked for too little, and no test ever fails.

Worked, at 24%, purchase of 30,000 on 10 January, no other purchase:

| Stream | Every statement shows | Fees | Interest in the year | Without paying at all |
|---|---|---|---|---|
| On the 26th of each month a bad cheque for the whole balance, returned on the 3rd | 0, minimum 0 | 0 | 0 | |
| On the 20th of each month the same, returned on the 3rd | 0, minimum 0 | 0 | 0 | |
| A bad cheque on the 20th, returned on the 2nd two closes later, then again | 0, minimum 0 | 0 | 0 | |
| Never pays (the balance starts on 1 January) | | 46,955 | 11,865 | the comparison |

Step by step for the second row: the cheque of 20 February is credited in the cycle whose last statement S1 asked for 0. It comes back on 3 March. The remade test of S1 compares 0 with 0 and passes. S2, cut on 2 March, already shows 0 and never changes. On 20 March the next cheque comes. This needs one place a month, and `P = 2 × C + 8` gives more than that.

The draft rejects I1 and I2 because "a cheque that bounces after the close buys more than two months without interest". Its own recommendation allows twelve. It states that a late return "brings neither fee nor interest for the past". It does not state that it can be repeated without end, nor that interest does not run from the day of the return either.

**Smallest change.** Any return that comes after the close of the cycle of its credit makes the returned amount bear interest from the day of the return, whether or not a test fails and however late it comes. No earlier day is charged, so 1026.54(a)(1)(i) is kept. With this rule the three streams cost 5,138, 3,668 and 1,895 in interest, and the interest left on the bill brings minimums and fees. What remains, no fee for the returned cheque itself, is then the honest consequence of leaving out the returned-payment fee, and has to be stated in those words. An account with rate 0 still pays nothing; state that too.

### M2. The interest after a return is not defined, and the plain reading charges twice
**Place:** choice I, "Three details"; section 4, "From interest".

**(a) Double charge in the next cycle.** The interest rules add, when a full-balance test fails and bit 0 of `grace` is 0, the unpaid part of the statement for every day from the cut to the due day (`interest-design.md` §6.3, `cc/v8-text`). The draft's new bit already charges the whole balance from the day of the return. It asks interest to change two invariants and does not mention this rule.
S0 30,000 paid by a bad cheque, returned 3 February; purchases of 50,000 on 10 January, so S1 = 50,000, not paid.
- Daily sum from 3 February to 1 March: 80,000 × 28 = 2,240,000 cent-days.
- On 24 February the ordinary rule adds 50,000 × 23 = 1,150,000. Of these 23 days, 22 are in the sum already.
- Charged 2,229 cents. Right is 2,290,000 cent-days, 1,505 cents. The cardholder pays 724 too much.

**(b) A purchase paid in time costs interest.** Same case, but S1 is paid in full on 20 February. S1 named 24 February as the date by which paying avoids interest (1026.7(b)(8)). The draft charges the whole balance: 30,000 × 28 + 50,000 × 17 = 1,690,000 cent-days, 1,111 cents. The returned money alone costs 552.
The draft says I3 "does not need the exception of 1026.54(b)(2)". Here it does. (a)(1)(ii) forbids interest on a part of a balance under grace that was repaid before grace ended, and these 50,000 were. One can answer that the account lost grace by not paying S0 (comment 54(a)(1)-1.i.B), or rely on (b)(2). Either is an argument to make, not to skip. The draft also omits 1026.5(b)(2)(ii)(B)(1)(ii), which forbids interest from lost grace when a payment that satisfies the grace terms comes within 21 days, and has no exception for returned payments.

**(c) A second return in the same cycle.** The remade test "adds the ordinary amount: the part of the statement that is now unpaid". S0 = 30,000; 10,000 and 5,000 paid in time; the test on the 24th fails and adds 15,000 × 23. On 27 January the 10,000 come back. Read literally, 25,000 × 23 is added on top: 1,100,000 cent-days, 723 cents. An account that never paid pays 611. Adding nothing gives 345, adding only the newly unpaid 10,000 × 23 gives 496. The draft gives no answer.

**Smallest change.** One rule closes all three, and M1 as well:
- In a cycle that is otherwise free, each day from the return on adds the lesser of the balance and the money returned after a close. S1's own test then works by the ordinary rule. S1 never contained the returned money, so nothing is counted twice. Results: case (a) 30,000 × 22 + 50,000 × 23 + 80,000 × 6 = 2,290,000, 1,505 cents; case (b) 552; J3 39 and J4 552 as in the draft.
- It needs a second running sum of eight bytes. LEDGER `32..40`, set free by this same area, is enough, and settlement can write it.
- For (c): add only what the return made newly unpaid, times the days from the cut to the due day.
- Put "interest on the whole balance, or only on the returned money" to the specialist as a question of its own. The draft made this choice silently, against its own criterion K3.

### M3. A payment can still vanish without a trace
**Place:** choice A, table row 4; K1; invariant VQ7.

A payment whose number was used before, with *another* amount, "the first counts". It is accepted, so it is no dead letter, and no mark is set. For a return the draft sets a mark in the same situation; for a payment it does not. This breaks K1 ("one that is not accepted stands in the dead letters") and makes VQ7 ("every accepted payment and return stands in its slot") false.

The project's own tools write such streams. `payment_number_ahead` adds 1 to 16 to a payment's number (`src/world/mutate/edit.rs`, 283 to 286), and the account's later payment with that number is then a repeat with another amount. `payment_flood` uses up the 43 numbers behind a payment (310 to 320). In both a real payment is lost and a late fee can follow. The built versions do the same; the area exists to end it.

**Smallest change.** A bit in `legs`, written at intake by `card.issuer`: a second payment with this number and another amount arrived. Reword K1 and VQ7 to "stands in its slot, or its slot carries the mark". No byte of another area is touched. Whether the second amount should be credited is a question for Julian; it is not asked.

### M4. The last place: "a stream that no generator makes" is not true
**Place:** choice B, "The price is the third row"; question 3.

`generate` does not make such a stream. `mutate`, in the same crate, does, and the proof runs it as a standing suite (`hostile-payments-payment_flood`, `proof-design.md` line 383).
- The set `payments` has `C = 3`, so `P = 14`. A flood behind payment 0 has numbers 1 to 43: 13 credited, 30 dead letters. Versions 3 to N−1 credit all 43.
- The flood exists to pass 32 bits: 43 × 99,999,999 = 4,299,999,957, just above 2^32. With 14 places at most 1.4 × 10^9 is credited, and with the 32 of `year` 3.2 × 10^9. **The attack stops testing what it was written for.**

Is it the same loss as the one the area ends? No. A dead letter is a trace, so the draft's outcome is defensible. But the cardholder still owes the money and can be charged a fee, and 1026.10(c) would ask for that charge back. The draft should say so.

**Closing it costs little:** `P` is a run parameter and `2 × C + 8` only its lower bound. With 43 places more, `payments` (32 accounts) grows by 88 KB. In `year` it would be 2.8 MB, 2.1% of the table.

**Smallest change.** Correct the sentence and question 3. Say that sets made to be mutated state a `P` that holds their mutations, and that one named set keeps too few on purpose, so the dead letter is tested as well. State that the generator *caps* repeated payments at eight; the draft only says that it makes no more.

### M5. What the issuer can lose is understated, and the two neighbouring drafts contradict each other
**Place:** choices J and K, questions 14 and 15, "From the credit balance: nothing".

**Purchases (K1).** The draft's table shows an account 25,000 over a limit of 50,000. But a payment may be 99,999,999, and a credit raises the room above the limit in full (`rules-design.md` §6.5). Limit 50,000, used up. Bad payment of 99,999,999 on the 1st. Purchases of 99,999,999 on the 2nd are approved and clear. Return on the 4th. **The account owes 100,049,999**, two thousand times its limit. With 32 places this can be done 32 times: 3,199,999,968, or 32 million dollars from one account.

**Payout (J1).** The same numbers with a payout instead of purchases. Pay 99,999,999 on 3 March, ask on the 4th, paid on the 9th, returned on the 10th: owes 99,999,999, and the money has left as cash.

**The two drafts together.** The credit-balance draft was revised so that "no payout or take-back can put an account over its limit" and rejects a loss of 5,000,000 of exactly this shape (its cases K4 and K6, answered by H2 and H4). Its section on neighbours says that it *needs* from this area "a decision whether a payout leaves such money out and for how long". This draft answers that the credit balance needs "nothing". Its J1 opens again what H2 and H4 closed.

**An option is missing.** J2 is rejected because a good cardholder "has to ask again". That is a property of J2 as written, not of waiting. The credit-balance draft shows that seven calendar days never exceed seven business days, and pays after five. *J3: when a payment younger than some days stands behind the credit, the payout is made on the seventh day after the request instead of the fifth.* In the draft's row 2 the payout falls on 11 March, and the return of 10 March comes first: nothing is lost. The good cardholder gets the money, two days later and within the rule. Comment 11(a)-2 supports it: the amount is that on the day of the refund, after "other debits". It narrows the hole and does not close it.

**A cheaper hold is missing too.** *K3: money from payments of the last days frees room up to the credit limit, but not above it.* An ordinary cardholder who pays what is owed notices nothing. The loss per bad payment falls from 99,999,999 to at most one credit limit. It is one term when settlement writes `open_to_buy`, and the PAYMENT slots have the day.

**Smallest change.** Put the two extreme rows in the tables and in questions 14 and 15, add J3 and K3 as options, and correct the sentence about the credit balance. I would take J3 and K3. K1 with J1 may stand as a stated omission only if Julian reads the figure of 32 million first. The reason given ("the card year leaves the detection of fraud out") is honest for detection, but a limit on room is not detection, and the project did set one for refunds.

### M6. A fee can be charged for a minimum that is not due yet
**Place:** choice F, `AFTER_TEST`, settlement step 4.

A statement that is cut late can be due after the next close. The tree says it is never tested and brings no fee (§6.5, §6.6). The PAYMENT slot knows only `AFTER_TEST`, "the last statement had its due test in an earlier step". For a statement never tested the mark is 0, which reads as "in time".

TICKs are missing from 1 January on, and the next step stands at 00:00 on the 5th. S0 is cut on 5 January; the due day must be at least 21 days later, 26 January, so it falls on 24 February. The next close is 1 February. A payment of 4,000 on 10 January meets S0. It is returned on 3 February, in the next cycle, with `AFTER_TEST` 0. Step 4 remakes a test that was never made: 0 against 4,000, a fee of 3,000, three weeks before the due day.

The definition of "in time" would exclude it; the mark that a program reads does not. **Smallest change:** a test is remade only if it was made, that is, if the statement's due day lies before the closing day of the next one, or before the current day for the last statement.

---

## Other findings

**O1. A fee correction would never find this fee.** Statement completeness gives each statement one place for a fee given back, and looks for the fee of missed statement `j` where its due test put it. Here the fee for S0 stands on S2 and in `fee_charged` of a PAYMENT slot. A waiver or correction for S0 waits for ever. This draft says that such a fee "could be given back by a fee correction". Add it to "What the neighbours need".

**O2. "Versions 3 up to N − 1 keep the window" leaves out version 2.** Version 2 uses the same eight bytes (`payments_window`, `payment_next`). Write "2 to N − 1" in G2 and in choice L.

**O3. What "the same" means between N − 1 and N is not said precisely.** See "Versions 3 to 5" below. The text should name the bytes to compare. In choice L the first row, like the second, holds only while every number has a place.

**O4. One fee per cycle, whichever comes first, can keep the small one.** S0 = 100, paid by a bad cheque; purchases of 400,000 on 28 January; return on 4 February: fee 100. S1 (minimum 4,000) is missed on 24 February: its fee of 3,000 is given up. The choice is lawful. "The larger of the two, still one fee" would be too. State the case. A stream that lets every second payment bounce and misses the others pays about half the fees of one that misses them all.

**O5. A stray return waits without limit.** Return for number 1 of 3,960 on 10 January by mistake. The good payment number 1 of 3,960 on 20 February is taken back in the same step. S1 is missed, fee 3,000, past due. The draft says a waiting return moves no money; it does so later. That is the price of D1 and I agree with D1, but the case belongs among those given up.

**O6. Deferred interest has no owner.** The second-rate draft leaves open whether accrued interest is charged when the payment that completed an offer comes back after its end. This draft lands first and only says that area "has to say which balance rises". Name the open case. By the logic of F3 it would be charged when the return comes within the next cycle, and not later.

**O7. Two sentences of the credit-balance draft become false** and must be named as needs: "an account in credit has covered its last statement, so both of its tests pass", and "a payout never causes a fee". S0 = 30,000; 80,000 paid on 5 January; payout of 50,000 on the 11th; return on the 13th; nothing more is paid. Fee 2,500 on 24 January, owes 82,500. The result is right; the sentences are not.

**O8. Comment 14(c)-5 does not apply to credit cards.** Section 1026.14(c) is for plans secured by a home. The table says only that the comment "is about stating the annual rate". Drop it or say so.

**O9. The source for question 10 is better than the draft says, and has a catch.** The draft writes that the comment "does not mention returns there". The next item, 52(b)(1)(ii)-1.i.B, does: a returned payment occurs in the cycle "in which the payment is returned". It speaks of the returned-payment violation, so H1a stays an inference for a *late* fee, but a well supported one. The catch: in the issue read, the same comment says that no late fee may exceed $8 whatever came before. It knows no repeat amount for late fees. The author's report says so, the draft does not.

**O10. Same-cycle interest treats like days unlike.** In J2 the payment stood from the 20th to the 26th. The 20th to 24th are charged, the 25th and 26th are not. It follows from the ordinary rule and is small (39 cents for the two days). One sentence would do.

---

## Versions 3 to 5 (hard place 1)

Read in the worktree; no run.

- **Written and read.** The window is written at intake only by `card.network` (`src/ops/network.rs`, `take_in`; its mask is bytes `32..40`), and read and cleared by settlement (`src/settle/settlement.rs`, `credit_payments`). The oracle has its own copy (`oracle/src/legs.rs`, `payment`). The checker judges it in V21 and V22. All branch on the rules version already, so a separate path for N leaves versions 3 to 5 untouched. G2 can be kept. `card.issuer` owns bytes `0..32` of every slot, so it can write the PAYMENT slot.
- **Byte for byte is not possible, and the draft does not claim it.** It says "same balances, fees and statements; another layout". The streams already differ, because `PAYMENT` has another `domain_id`; an unchanged stream run under N would dead-letter every payment. `RUN_TAG`, `slot_count`, all slot numbers behind the new kind and LEDGER `32..40` differ (`payment_next` is not 0 in N − 1).
- **What should agree,** on the re-addressed stream with no return, no number at or above `P` and none lost in the window: AUTH, STATEMENT and APPROVAL whole, LEDGER without `32..40`, WORLD without `run_tag`, the egress but for its addresses, and the dead letters but for theirs. I found nothing in the settlement order that breaks this. It is an argument from reading, not a run.
- V20, V24 and V25 change as well as V2 to V4: a returned payment has to be taken off `cycle_payments` before the comparison.

## Cases on the test, fee and mark (hard place 2)

S0 = 400,000, minimum 4,000. 12,000 are paid on 20 February and on 20 March unless the row says otherwise. No interest. Grace is lost at S0 in every row, since the 400,000 were never paid in full; the grace cases are in M1 and M2.

| # | Case | Fee | Mark | S1 / S2 balance | S1 / S2 minimum | Right? |
|---|---|---|---|---|---|---|
| 1 | 4,000 on 20 Jan, back 22 Jan | 3,000 on S1 | S1 | 403,000 / 391,000 | 7,030 / 3,910 | yes |
| 2 | back 24 Jan, the due day | 3,000 on S1 | S1 | same | same | yes |
| 3 | back 25 Jan | 3,000 on S1 | S1 | same | same | yes |
| 4 | back 4 Feb | 3,000 on S2 | none | 396,000 / 391,000 | 3,960 / 6,910 | yes, example vii |
| 5 | back 26 Feb, after the next due day | 3,000 on S2 | none | 396,000 / 391,000 | 3,960 / 6,910 | yes, a house rule |
| 6 | 50,000 paid, back 27 Jan | 3,000 on S1 | S1 | 403,000 / 391,000 | 7,030 / 3,910 | yes |
| 7 | 3,999 paid, back 27 Jan | 3,000 on 24 Jan, no second | S1 | 403,000 / 391,000 | 7,030 / 3,910 | yes |
| 8 | 4,000 and 5,000; the 5,000 back 4 Feb | 0 | none | 391,000 / 384,000 | 3,910 / 3,840 | yes, example iii |
| 9 | 3,999 and 5,000; the 5,000 back 4 Feb | 3,000 on S2 | none | 391,001 / 387,001 | 3,910 / 6,870 | yes |
| 10 | number 7, then number 1 out of turn; number 1 back 27 Jan | 0 | none | 396,000 / 384,000 | 3,960 / 3,840 | yes |
| 11 | back 27 Jan, sent again 5 Feb | 3,000 once | S1 | 403,000 / 391,000 | 7,030 / 3,910 | yes |
| 12 | return for number 3, never received | 0 | none | 396,000 / 384,000 | 3,960 / 3,840 | yes; it waits (O5) |
| 13 | stray return 10 Jan, good payment 20 Feb | 3,000 on S2 | S2 | 396,000 / 399,000 | 3,960 / 6,990 | the cardholder loses (O5) |
| 14 | back 4 Feb, S1 missed | 3,000 on S2, once | S2 | 396,000 / 403,000 | 3,960 / 7,030 | yes, G1 |
| 15 | back 2 Mar, two closes later | 0 | none | 396,000 / 384,000 | 3,960 / 3,840 | as written; see M1 |
| 16 | back 24 Feb, S1 missed in the same step | 3,000 on S2; 4,100 on S3 for S2 | S2, S3 | 396,000 / 403,000 | 3,960 / 7,030 | yes |
| 17 | back 1 Mar, last day of the next cycle | 3,000 on S2 | none | 396,000 / 391,000 | 3,960 / 6,910 | yes |

- **Two fees for one missed minimum:** I found no path.
- **A fee on a statement met with good money:** none, once M6 is closed. Row 13 is a good payment that a wrong return undid.
- **Avoiding a fee for ever:** yes, M1.

The draft's own tables: F, G, column I3 and the full case agree with my model; J2 by hand is 30,000 × 23 + 30,000 × 6 = 870,000, 572. H1, H2, J, "a return and a refund in one step", and the slot count (32,000 of 2,062,001, 1.6%) agree by hand. I did not work columns I1, I2 and I4 beyond the draft's two sums, nor tables C, D and E beyond reading them.

## Question 17 (hard place 3)

The tree's sentence gives way, and little is lost. "A fee therefore never uses up a credit balance" is a *consequence* of testing on the due day (`rules-design.md` §6.6), not a rule of its own. It stays true for versions 3 to N − 1. The regulation asks what minimum was due and whether it was met. Nothing in 1026.52 or its comments makes the fee depend on the balance on the day it is charged, and example vii charges a fee a cycle later. Had the cheque bounced on the 22nd, the same fee would have been charged and paid out of the same later payment.

Worked: 4,000 bad on 20 January, 500,000 good on the 28th.
- Back on 3 February: balance −104,000 + 4,000 + 3,000 = −97,000. A fee of 3,000 out of the credit.
- Back on 26 February: S1 asked for 0 and is due already, so the limit of H2b is 0. **No fee.**

So by H2b the fee falls on a credit only until the next due day. The draft does not notice this; put it into question 17. The refunds invariant "no fee without a debt" must be limited to fees of an ordinary due test.

I agree with "yes". A specialist may call it petty; an exception would need a mark in the slot.

## Sources

I read the regulation and its interpretations as text, eCFR issue 2026-12-22.

| Statement in the draft | What the source does |
|---|---|
| 1026.10(a); comments 10(a)-1, -2.i | says it. The draft leaves out the exception for a delay that causes no charge, and 1026.10(c), which matters for M4 |
| 1026.52(b)(2)(i)(A); comments -1, -2 | says it, also that the next minimum does not count (-1.iii) and that a second return brings no fee (-2.iii) |
| 1026.52(b)(2)(ii), one fee per cycle as an option | says it |
| comment 52(b)(2)(ii)-1 ii.A, iii, vii | says it. Late and returned are "a single event or transaction". ii.B, not cited, allows a further late fee when the *next* minimum is missed: it supports the draft's remark that G2 is lawful too |
| comment 52(b)(1)(ii)-1.i | says it for late payments. The draft wrongly says returns are not mentioned (O9), and does not say that no higher late fee exists there |
| 1026.54(a)(1), (b)(2); comments silent on (b)(2) | says it, and they are silent. The conclusion that I3 needs no exception does not hold for a statement paid in time (M2 b) |
| comment 14(c)-5 | the words are there, but for home-secured plans only (O8) |
| 1026.5(b)(2)(ii); comment -2 | says it for the minimum, silent on returns. Part (B), on grace, is missing and bears on M2 |
| 1026.7(b)(3); 1026.13(a)(4) | say it. 1026.7(b)(8), the date that avoids interest, is missing |
| 1026.11(a) | says it, no exception for fresh payments. Comment 11(a)-2 is missing and helps (M5) |
| 12 CFR 229.31(b)(1) | says it |
| 12 CFR 1005.6(b)(3), 1005.11(b)(1)(i) | say 60 days. So a debit can come back later than one close: M1's third stream is no fantasy |
| network rules | my word search of the transaction rules, the Mastercard Rules and the other saved texts found no rule on a cardholder paying the bill. The Mastercard Rules name a cardholder's dishonoured cheque once (rule 5.12.5): a merchant may not submit it as a transaction. It says nothing about the issuer's books |
| Nacha | not opened, said honestly; I did not open it either |

The grades are honest. The house rules are named as such, except the choices listed under "Missing questions".

## Each question

| # | One choice? | My view | A specialist's likely objection; is the cost of reversing true? |
|---|---|---|---|
| 1 | yes | agree | none; true |
| 2 | yes | agree | none; true |
| 3 | yes | agree in substance, reword (M4) | "you never refuse money"; true |
| 4 | yes | agree | debits come back whole; true |
| 5 | yes | agree, state O5 | "a return without a payment goes to a clerk"; true |
| 6 | yes | agree | the same; true |
| 7 | yes | agree | none; true |
| 8 | yes | agree | "real issuers date the return back and charge what was due"; true |
| 9 | yes | agree, state O4 | many would charge both misses; true |
| 10 | yes | agree; better support than stated | "there is no repeat late fee in this text"; true |
| 11 | yes | agree | none; true |
| 12 | no: it hides "whole balance or returned money" and "only if a test fails" | not as written (M1, M2) | issuers go back to the day of the credit, which (b)(2) allows; "moderate" is true |
| 13 | yes | agree, define the second return (M2 c) | none; true |
| 14 | yes | prefer J3 (M5) | "we never pay out uncollected funds"; true |
| 15 | yes | prefer K3 (M5) | every issuer holds large payments; "moderate" is fair |
| 16 | yes | agree, required by the never list | it is the usual fee for this event, and without it M1's streams have no fee of their own; true |
| 17 | yes | agree, add the H2b case | see above; true |
| 18 | yes | agree, unless M2's second sum takes the bytes | none; true |
| 19 | yes | agree | none; true |

**Missing questions,** choices made silently:
1. Does a payment that came back after a close bear interest even if no test fails (M1)?
2. Interest on the whole balance, or on the returned money only (M2)?
3. Is a second payment with a used number and another amount lost, marked or credited (M3)?
4. In a cycle with two missed minimums, the first fee or the larger (O4)?

## Room and fit

- Record kind 20, a slot kind and bit 2 of `LEDGER.grace` are free on the tree and allotted in `ALLOCATION.md`. No response code is needed. The offsets agree with the PAYMENT slot of statement completeness.
- "LEDGER has eight spare bytes, held for other uses" was right on the tree. Four of them have since been given away.
- **Engine:** no change needed. Operators get the rules version from the run constants, `card.edge` can check the new address, and the owned-byte masks fit. I read the card year's operators and settlement, not `crates/**` beyond what they call.
- **Mid-year change:** ruling it out is right; the slot count and an address change.

## Worth

The area earns its place. A later message turns a passed test into a failed one, possibly behind a cut statement and a restart; no earlier version shows that. The recommended attacks are good. Add: M1's three streams with a floor above 0 for interest; a statement never tested; the next statement failing after a return; two returns for one statement after its test failed; a used number with another amount.

## Form

It reads cold, marks itself as a draft and claims no number. It says plainly what it leaves out, but for the size of the losses (M5) and the streams of M1.

## What I did not verify

- Nothing was compiled or run. The agreement of N − 1 and N is read from code.
- My model is mine alone: one step a day, no refunds, disputes, payouts or offers. The payout, purchase, O7 and M6 cases are by hand.
- That a remade test can be worked out from the refund and dispute slots, above all after a refund has been taken back.
- The rule I propose in M1 and M2 is worked on the cases shown and not beyond. It needs its own model.
- The claim that a start reads the whole file anyway (choice B).
- How long real issuers hold payments, and Nacha's time limits.

The scripts are in `/tmp/claude-1000/s/932045526554/scratchpad/payrev.E4is/m/` (`model.py`, `draft.py`, `att.py`); that directory does not survive a reboot.
