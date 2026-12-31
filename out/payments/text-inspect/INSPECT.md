# Inspection of the text of rules version 15: payments completed

Branch `cc/pay-text`, commits `0b46ff5a..2c95f5f4`, read on 30 and 31 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`, "rulings" means `RULINGS-PAYMENTS.md`. Requirement ids leave out the prefix `NC-GYM-CARD-`; `PAY-…`, `INTEREST-…` and the like leave out `RULES-` too.

**The fix round (`297c294f`) has a verdict of its own, at the end of this page: "Second look". What follows judges `2c95f5f4`.**

## Verdict: DO NOT MERGE as it is. Two older requirement lines have to be bounded first

The rules of this version are right: my own model, written from the text alone, agrees with every example, every vector and every random stream, and the equality on which the version rests held in every case I could build. But two older lines, both marked as built and both without an upper bound, are false at version 15. One forbids what a new line demands; the other promises that a payment's time stamp changes nothing but two fields. A code lane that starts from this text finds binding lines that cannot all hold, with passing tests behind them. The change is one clause in each line. With both, my verdict is MERGE; no rule and no figure has to change.

## Blocking

**1. `ENGINE-OPS-043` and `ENGINE-OPS-098` contradict each other.**

- Place: `engine/engine-specs.md`, lines 60 and 525.
- `OPS-043`, marked `[x]`: "When `card.issuer` receives a data record with `category_code` 5, it shall leave every byte of the addressed slot unchanged, at every `R`."
- `OPS-098`: where `R` is 15 or higher, `card.issuer` writes bytes `0..32` of the PAYMENT slot when it receives a `PAYMENT`. A `PAYMENT` still has `category_code` 5 (`payments-design.md` §4.3), and the slot it addresses is the PAYMENT slot.
- How known: by reading. The search for older lines that the new version breaks found 202 and missed this one. Three existing tests stand behind the line (`tests/ops/payments.rs:467`, `tests/ops/issuer.rs:232`, `tests/ops/overtaken.rs:239`), and `engine-design.md` names it in lines 57 and 78 as what guards `0..32` of LEDGER.
- Smallest change: in `OPS-043`, "at every `R`" becomes "at every `R` lower than 15". It is then the 203rd bounded line. The fault is this branch's, not the base's.

**1b. `RULES-WIRE-017` is false at version 15.**

- Place: `rules/rules-specs.md`, line 55, marked `[x]`, no bound of versions.
- It says that two streams which differ only in the `timestamp_ns` of one accepted data record give equal slots, equal egress and equal dead letters, except the time in the egress record and the fields `request_s` and `clearing_s` of an APPROVAL slot.
- At version 15 the PAYMENT slot stores the time stamp in `paid_ns` (`PAY-021`), so the slots differ. And a return names that time stamp, so the money differs too.
- How known: by a run (`model/cases_v15.py stamp`). 60,000 bought, 10,000 paid under number 0, and a return that names the payment. The balance at the end is 67,836. With the payment stamped one nanosecond later the return fits nothing, and the balance is 53,519.
- Six places in the tests and the oracle carry the id, among them `tests/ops/intake.rs:526` and `oracle/tests/payments.rs:457`.
- Smallest change: begin the line with "Where the run parameter `R` is lower than 15". The disputes text has bounded the same line for its own reasons ("10 or lower", `cc/v11-text`), so the join takes the lower of the two. The fault is this branch's, not the base's.

## Not blocking
**2. `INTEREST-055` is missing from the list of lines that end at version 14.** The header of `payments-specs.md` lists `INTEREST-054` and says "Every other line that holds at version 14 holds at version 15". `INTEREST-055` gives the minimum for eleven triples of balance, late fee and interest of the cycle, "8 or higher": (200,000, 0, 3,945) gives 5,945. At version 15 the same triple gives more when the statement shows interest that a return added (`PAY-057`). Known by reading and by my model. Change: add `INTEREST-055` to the list. It belongs in the same edit as findings 1 and 1b, because it is the same kind of fault. It matters less, since the line is a table of examples in which no payment came back. The exceptions to the interest lines stand only in that header, and `interest-specs.md` does not point to it; one sentence there would help.

**3. "A payment that comes back costs the issuer at most one credit limit" is true only when it comes back in time.**

- Places: `payments-design.md` §9.3, last sentence; `decisions/payments.md`, option 7 and C5.
- Case, run on my model: limit 50,000, 50,000 owed. A payment of 99,999,999 is credited. On day 60 its hold ends, and on day 61 the account spends 100,049,999. Then the payment comes back. The return is refused with `TOO_LATE`. The account owes 50,000 on the books and the issuer has lost 99,999,999.
- `PAY-078` is exact: it counts "payments that the run takes back". Decision §4 says that the loss of a late return is the issuer's, and gives no size.
- Change: "a payment that comes back within the 60 days". Say in one sentence that a return after them has no bound.

**4. The room after a return is not what it would have been without the payment, and the text does not say so.** Limit 50,000, 30,000 owed. A bad payment of 30,000 on day 2, a good one of 30,000 on day 10, and the bad one comes back on day 12. When the good one arrived, nothing was owed, so all of it is held, and that is never written again (`PAY-076`). From day 12 to day 70 the account has 20,000 to spend; without the bad payment it has 50,000 from day 11. The claim in §8.2 covers balance, interest and grace only, so nothing is wrong; but a reader takes "what it would have been without it" to cover the room. In 220 of the 750 streams that I compared with the same stream without the bad payments, the equality held and the room at the end differed. Change: one sentence in §8.2 or §9.2.

**5. No check notices who carries the added interest, when the payments are numbered in another order than they were paid.** This is the "next such error" after P55; see part 3. A program that puts the amount on the payment *credited first* instead of the one with the *lowest number* passes all 55 examples, all 128 vectors, every invariant and my streams. Change: one more example. The case: 30,000 bought on 1 January 2028 at 36.5%, cycle day 1, no late fees; 1,000 paid on 3 February under number 1, 29,000 on 10 February under number 0; both back on 5 March. `interest_added` is 637 on number 0 and 0 on number 1.

**6. Seven more wrong readings pass all examples** (part 3, numbers 2, 20, 24, 26, 27, 28 and 29). Six are found by a few vectors, most also by invariants that need the ingress. **Number 28 is found by nothing else at all:** a program that sums a cycle longer than 92 days without leaving out the days before the account opened meets slots of HISTORY that later days have overwritten, and counts a purchase twice. The two examples I would add first: a payment that arrives days after its own time stamp and then comes back (number 2), and the case for number 28. An account opened on day 100, 36.5%, cycle day 1; 30,000 bought on day 105, 10,000 paid on day 106 and back on day 108. After the TICK that closes day 108, `interest_sum` is 120,000; the wrong program has 210,000.

**7. Two cheap checks catch the four wrong programs that pass every invariant.** I wrote and tried both; see part 7. For one of them it is enough to let VY8 compare more fields of a PAYMENT slot (part 3).

**8. Smaller contradictions between leaves.**

- `world-design.md`, line 1158, "the version 8 additions exactly when it is 8", and line 1155, "one of version 8 without those of §16.1", against `WORLD-589` ("8 or 15") and §17.3. The author edited this sentence and left that part. Change: "8 or 15".
- `PROOF-1399` says that VI5 is named as skipped without the ingress, at "8 or higher". `PAY-091` and `PROOF-1450` say that VI5 is not evaluated at 15, and name only V21 and V22 as left unnamed. Whether a checker names VI5 at 15 has two answers. Change: bound `PROOF-1399`, or name VI5 in `PAY-091`.
- `PROOF-584` and `proof-design.md`, line 517, "each missed minimum counts once": at 15 a minimum found missed by a return after one close has the mark `MINIMUM_MISSED` and no `PAST_DUE`, and the line `minimums` does not count it. Change: say which it is.
- `PROOF-1380`, line `interest` of a run: it leaves out the interest that returns added, and no line of the report shows that sum. Change: one more figure, or a sentence that it is left out.
- `payments-design.md` §1, "The dead letters agree but for the addresses of payments": a record of another kind that is addressed between the two sizes of the table is a dead letter with reason 8 at version 8 and reason 11 at version 15. `PAY-006` claims only slots and egress and is right. Known by a run on the author's model A: three kinds of record addressed to slot 19 of a table of 17 slots, or of 177. Change: say "of the records of such a stream", or drop the sentence.
- A second delivery of the same *return* is counted in `returns_refused`; a second delivery of the same *payment* is counted nowhere. The report then cannot tell a duplicate from a stray return. That may be meant; the text should say so.

**9. Two sentences about sources.** `payments-design.md` §3 says of 12 CFR 229.31(b)(1) that a cheque "is on its way back by the second business day". The rule asks for more: it is to be *received* by the depositary bank by 2 p.m. on the second business day after it was presented. And 1026.52(b)(2)(ii) has a second sentence, that an issuer may comply by "imposing no more than one fee … during a billing cycle". That is the strongest support for `HR-Y7` (one fee in a cycle), and the text does not quote it.

**10. Faults that the base already has.** `world-design.md`, line 81, "version 7 also those of §15.1, which every other version refuses"; `proof-design.md`, line 154, "for version 7 only"; `WORLD-304` against `WORLD-562` on version 8 (the author knows this one). They belong to the fix round of version 8. So does `WORLD-287`, `[x]`: it says that `mutation_kinds` returns "none for any other value but 5" beside versions 1 to 4, while `WORLD-522`, `WORLD-593` and here `WORLD-646` return kinds for 7, 8 and 15. It has been false since version 7, and it stands so on every branch I looked at.

## 1. The equality

**What I ran.** My model takes each payment back by the rule of the text. Beside it runs a ghost: a day-by-day account in exact fractions, in which every payment returned so far had been credited with 0. They are compared after every settlement step, and so are the two models of the author.

| My streams | Number | Returns after 0, 1, 2 and 3 closes | Differences |
|---|---|---|---|
| Drawn, seeds 1000 to 2499, also against both models of the author | 1,500 | 2,312, 1,161, 649, 0 | 0 |
| Drawn, seeds 2500 to 2749 | 250 | not counted | 0 |
| Aimed at three closes, seeds 9000 to 9499, also against both models of the author | 500 | 659, 385, 336, 505 | 0 |

That is 2,250 streams. In 750 of them late fees were 0 and the limit was wide, and there I also ran the *same* stream without the bad payments and their returns through the same program. Balance, sum and marks were equal in all 750. The 1,500 have 3,397 payments of the whole statement, some in two halves, 1,311 of more than was owed, 388 pairs on one day, 528 returns delivered twice, 565 returns that fit no payment, 614 returns that came too late, 1,406 returns after the last close of the year, 2,806 gaps of missing TICKs, and rates from 0% to 100%.

**Where the equality is exact.** Balance, sum of cent-days and marks of grace, to the cent and the cent-day, at the step of the return and at every later one. It holds before a close and after one, two and three closes; for a payment that paid a statement in full, with the grace given and taken back; for one of two payments on a day; for a payment larger than the balance; for returns after the last close; at rates from 0% to 100%; and with missing TICKs. Three closes can lie within 60 days only for a payment on a closing day in January or February of a year without 29 February, or where a step closed several days at once. I aimed streams at the first case, because my first 1,750 had none.

**Where it does not hold, and whether the text says so.**

| What differs | In the text? |
|---|---|
| Late fees stay as they were charged, on their days, and the interest on them | Yes, §8.2 |
| The fee that the return itself charges | Yes, §7.2 |
| Statements that were cut keep their figures; the added interest stands in the next one | Yes, §8.1 and `PAY-057` |
| Purchases that would have been refused, and fees the other account would have had | Yes, last paragraph of §8.2 |
| A payment back after more than 60 days stays credited | Yes, §4 of the decision and `PAY-078`; the loss sentence overstates (finding 3) |
| The room of the account | **No** (finding 4) |

## 2. A return names the time stamp of its payment

- **The case that needs it.** 60,000 owed. Number 0 brings 10,000 on day 1 and, by mistake, another 10,000 on day 3. The second is refused and counted. Then the second cheque bounces. With the time stamp the return fits nothing, is counted, and the balance at the end is 64,955. Matched by number and amount alone it takes back the good payment, and the balance is 80,186.
- **One time stamp and one amount under two numbers:** two payments; each comes back alone. **Under one number:** a copy, credited once. A second return of it is counted as refused.
- **Stamp or amount that fits no payment:** counted, and the right return still works afterwards.
- **A return before its payment** waits, and the payment is then credited and taken back in one step. If another payment comes under the number, the waiting return gives way and is counted.
- **HISTORY never evicts a day that a valid return needs.** At most 90 days are read (30 of the cycle before the credit, the day itself, 59 after it) and 92 are kept; at most four statements, and four are kept. My model and the author's script agree.
- **The return of a payment whose days are gone** is one after more than 60 days. It moves no money. On day 60 the payment is taken back with 1,224 of added interest; on day 61 it stays credited for good, and the account owes 24,680 where one that never paid owes 91,756. That is the issuer's loss, and the slot has only the mark `TOO_LATE`. The report counts such slots (`PAY-084`) but gives no sum of money. I would add the sum.

## 3. Wrong readings of the added interest

I planted 29 in my own model. "Streams" is of 30 random ones, judged by my versions of the invariants and by the ghost.

| | Wrong reading | Examples | Vectors of 128 | Streams | Checks that noticed |
|---|---|---|---|---|---|
| 1 | Days lifted from the day after the credit | P5, P15, P47, P48, P49 | 83 | 24 | VY7 days, VY9, VY7 statements, VY9 cut, EQUALITY, PAY-072, VY6 |
| 2 | Days lifted from the day of the time stamp | **none** | 6 | 4 | VY7 days, VY7 statements, VY9 |
| 3 | A day in credit is lifted from 0, not from below 0 | P52 | 44 | 20 | VY7 days, VY9, VY7 statements, EQUALITY, VY9 cut |
| 4 | The difference of the sums is divided, not the sums apart | P5, P47, P49 | 7 | 6 | VY7 days, VY7 statements, VY9, VY9 cut, restart, EQUALITY |
| 5 | All closed cycles in one division | P4, P5, P6, P47, P49 | 9 | 8 | VY7 days, VY7 statements, VY9, VY9 cut, EQUALITY, restart |
| 6 | No interest on added interest | P3, P4, P5, P6 and more | 27 | 11 | VY7 days, VY9, VY7 statements, VY9 cut, EQUALITY |
| 7 | Added interest lifts its own cycle from the first day | P49 | 24 | 11 | VY7 days, VY7 statements, VY9, VY9 cut |
| 8 | Added interest not missing on the statements cut since | P8, P49 | 27 | 11 | VY7 statements, VY7 days, VY9, VY9 cut |
| 9 | Added interest missing on later statements but not on its own | P8, P49 | 27 | 11 | VY7 statements, VY7 days, VY9, VY9 cut |
| 10 | What is charged is not written back (a second return charges it again) | P49 | 27 | 11 | VY7 statements, VY7 days, VY9, VY9 cut |
| 11 | The mark of the next cycle is not written back | P3, P4, P8, P10 and more | 21 | 11 | VY7 statements, VY9, EQUALITY, VY9 cut, VY7 days |
| 12 | Whether a cycle is charged is taken from its own statement | P51 | 4 | 0 | **none** |
| 13 | Only the cycle of the credit is formed again | P4, P5, P6, P49 | 10 | 9 | VY7 statements, VY9, VY7 days, VY9 cut, EQUALITY |
| 14 | The running cycle is charged at once too | P2, P3, P4, P6 and more | stops | 21 | stops, VY9, EQUALITY, VY7 days, VY9 cut, VY7 statements |
| 15 | The running cycle is not formed again | P2, P3, P4, P6 and more | 48 | 15 | VY9, VY9 cut, VY7 days, VY7 statements, EQUALITY |
| 16 | The due day itself counted as charged purchase AND balance | P2, P3, P4, P5 and more | 37 | 10 | VY7 days, VY7 statements, VY9, VY9 cut, EQUALITY, PAY-072, VY6 |
| 17 | Grace lost without the days before the due day | P2, P3, P4, P5 and more | 37 | 10 | VY7 days, VY7 statements, VY9, VY9 cut, PAY-072, EQUALITY, VY6 |
| 18 | Only the returned amount is missing, not all that is missing | P51 | 6 | 4 | VY7 days, VY7 statements, VY9, VY9 cut, PAY-072, VY6, EQUALITY |
| 19 | A payment after the due day counts as missing | P5, P15 | 11 | 5 | VY7 statements, VY7 days, VY9, VY9 cut, EQUALITY |
| 20 | Added interest on the slot of the highest number | **none** | 3 | 0 | **none** |
| 21 | Added interest on the lowest number, whenever credited | P55 | 1 | 0 | **none** |
| 22 | Added interest on the payment credited first | **none** | 0 | 0 | **none** |
| 23 | Added interest not in the minimum | P3, P4, P5, P6 and more | 10 | 2 | V19 |
| 24 | The statements cut before are taken as formed with the payment gone (interest_sum lowered) | **none** | 1 | 3 | VY6, V19 |
| 25 | The opening is not guarded: days before 60 only | P5, P49 | 3 | 4 | VY7 days, VY7 statements, VY9, VY9 cut, PAY-072 |
| 26 | Purchases of a cycle without grace counted in the balance only | **none** | 9 | 10 | VY9, VY9 cut |
| 27 | The rate of the return day compounding: later returns first | **none** | 7 | 6 | VY7 statements, VY7 days, VY9, VY9 cut |
| 28 | Naive sum over the cycle, no guard for overwritten days | **none** | 0 | 0 | **none** |
| 29 | Days before the opening read as 0 and lifted | **none** | 3 | 3 | VY7 days |

In the last column EQUALITY is the comparison with the ghost, "VY9 cut" the sums of the cut statements, "VY7 days" and "VY7 statements" the two halves of VY7, and "restart" a run that starts again from the table.

**The next error of the kind of P55** is number 22, the payment credited first; nothing notices it. Number 28 (finding 6) is the other one that nothing noticed. Number 20, the highest number, is noticed by 3 of 128 vectors and by nothing else. Numbers 12 and 21 were found by an example and a few vectors, and by no stream of the 30. For 22 the case in finding 5 is enough. The invariants are blind to it because the recount with the ingress compares only part of a PAYMENT slot: VY8 names bytes 0 to 31, `state`, `TOO_LATE` and the two days, and VY9 the sums of the account. `held`, `interest_added`, `fee_charged` and `MINIMUM_MISSED` are compared by nothing. **If VY8 also compared `interest_added`, `fee_charged` and `MINIMUM_MISSED` with the recount, it would catch numbers 20, 21 and 22 here and the wrong mark of part 7.** The recount already forms all three. `held` needs the open holds of that step, which the recount does not follow; for it see the check HELD in part 7. That is one line changed, and I recommend it over any single example.

## 4. Two figures where rulings and text disagree

**a. Years that end dearer.** The two figures count different things.

- *Rulings, "in 10 of 5,000 years a payment in time then misses it".* The figure is from the model of the draft (`out/sk-payments/REPORT.md`). It counts years that *end dearer* than without the bad cheques. It does not count payments that missed a minimum. The rulings' sentence reads it as the second.
- *Text, 639 of 6,000.* It also counts years that end dearer, over three families of 2,000 years: 33, 10 and 596. Nearly all come from the third, in which the cardholder goes on paying the minimum *that the account without the bad cheques would read*. In the first two the good payments are drawn, or follow the minimum the cardholder really reads; that is near the 10 of 5,000.
- *My own years.*

| The good payments are | Years | Dearer, interest in the minimum | Dearer, interest left out | Dearer, both left out |
|---|---|---|---|---|
| drawn amounts | 962 | 38 | 14 | 0 |
| the minimum that the account reads on its own statement | 1,035 | 6 | 1 | 0 |
| the minimum that the account without the bad payments reads | 1,003 | 225 | 71 | 0 |
| **all** | **3,000** | **269** | **86** | **0** |

  The most by which a year was dearer is 33,055 cents. The shape is the text's: 4.0% against its 1.7% in the first family, 0.6% against 0.5% in the second, 22% against 30% in the third. The years are drawn differently, so the figures need not agree more closely.
- *What the rulings meant to count, payments in time that miss.* In my years 184 due tests failed that would have been passed without the added interest in the minimum, and 88 more that would have been passed without the fee of the return as well. Of the 184, 165 are in the third family, 19 in the first, and **none** in the second: a cardholder who pays the minimum on his own statement never misses it because of a return. That sentence is worth having in the text.
- The figure "10 of 5,000" should be replaced on the rulings page by the text's table.

**b. The money of a held payment.** The rulings say that the held part "raises no available credit beyond the limit and is not paid out". The text says that room is limit less balance less holds less held money. The sentence can be read as a cap: room is at most the limit. The two differ as soon as something is bought during the hold. With the cap, a limit of 50,000 was bought empty for 3,650,000 in three days; with the subtraction the same stream ends at 100,000. **A program must follow the text.** The second half, "not paid out", is also narrower in the text: a payout is bounded by the room. So up to one credit limit can be paid out while the payment can still come back, and the bound of one limit for each payment holds with that. I agree with the text; the rulings should be corrected to it.

## 5. The added interest and the next minimum

**Worked cases.** 80,000 bought on 1 January at 24%, cycle day 1, late fees 3,000 and 4,100. The cardholder goes on paying in time what the account without the bad cheque would read: 4,984, then 2,500 each month.

| | Interest and fee in the minimum (the text) | Interest left out | Both left out |
|---|---|---|---|
| **A.** Cheque for the whole balance (84,143) on 5 February, back on 10 March; adds 1,403, no fee | Minimum of 1 April is 3,826; the 2,500 misses it; late fees 3,826 and 4,100; owes 87,000 | Minimum 2,500; owes 78,866 | The same: 78,866 |
| **B.** Cheque for the minimum (2,500) on 10 January, back on 5 February; fee 2,500 | Minimum of 1 March is 4,921; owes 91,601 | 4,870; owes 91,601 | 2,500; owes 78,848 |
| The account that never sent the cheque | 78,866 | 78,866 | 78,866 |

So the author's reason holds. Leaving out the interest alone helps in case A and not in case B, because there it is the fee that raises the minimum.

**My view: keep the text's rule.** The minimum is on the statement that the cardholder receives, with a due date three weeks later. A cardholder who reads it can pay it. Those who are hurt pay by habit what they paid before. Leaving both out removes every dearer year, and makes a debt carried on bad cheques cheaper month by month, since neither the interest nor the fee is ever asked for. What a specialist would add is not a different minimum but a line on the statement that says why it is higher; `PAY-080` and `PAY-083` ask for that.

**What the regulation says**, read at ecfr.gov, issue of 22 December 2026:

- 1026.52(b)(2)(ii): "A card issuer must not impose more than one fee for violating the terms or other requirements of a credit card account … based on a single event or transaction. A card issuer may, at its option, comply with this prohibition by imposing no more than one fee for violating the terms or other requirements of an account during a billing cycle."
- Comment 52(b)(2)(ii)-1.ii.A, a $50 cheque received on the due date and returned two days later: "the card issuer may impose a late payment fee of $8 or a returned payment fee of $25. However, § 1026.52(b)(2)(ii) prohibits the card issuer from imposing both fees because those fees would be based on a single event or transaction."
- Comment -1.vii, the case of this version: a cheque for the $100 minimum due on February 25 comes back on March 4, after the next statement; one of the two fees is allowed "with respect to the $100 payment". When the $120 minimum of March is then paid in time, "the card issuer cannot impose a late payment fee in these circumstances".
- Comment -1.i.A: the next minimum "includes the $20 minimum payment due on March 25 and the $8 late payment fee imposed on March 26". If that minimum is missed, the rule "does not prohibit the card issuer from imposing a late payment fee". This permits the text's rule, and a second fee when the higher minimum is missed. Comment -1.i.B is the opposite case: the next minimum does not include the missed one, it is paid, and no second fee is allowed.
- 1026.52(b)(2)(i)(A): a fee must not exceed "the dollar amount associated with the violation". Comment 52(b)(2)(i)-1 takes the minimum due "immediately prior to assessment" of the fee. The text's cap (`PAY-063`) follows from it.
- 1026.52(b)(1)(ii): the safe harbour is $8 for a late payment, and $32 or $43 for other violations and for smaller issuers. The regulation does not say how a minimum is to be formed.

**A returned-payment fee together with a late fee** cannot arise. This version has no returned-payment fee (`HR-Y8`), at most one late fee for a statement, and at most one in a cycle. Checked against each of the examples i to vii that apply: nothing the text charges is forbidden.

## 6. The bound of one credit limit for each returned payment

- **The proof** in §9.3 has no gap that I could find. It is an induction over the steps: room after a step is limit less balance less holds less held money, so what can be bought between two steps is bounded by it, and a return raises the balance by no more than the part of the payment that was not held.
- **Attacks.** 60 streams of six greedy kinds, among them many small payments each returned, and pay, buy up to the limit and return, repeated daily. The account always took all the room there was. None went above limit × (1 + returned payments). Most owed: 500,000 on a limit of 50,000 after 12 bad payments. The reviewer's stream that reached 3,650,000 ends at 100,000.
- **Day 61.** The bound ends with the hold: finding 3. A return on day 60 leaves 100,000 owed, as the bound says. On day 61 there is none.
- **A credit balance that is paid out** belongs to the text of version 14. What it needs from here is written in §9.4 and §14: a payout only up to the room of §9.2. When it lands it must drop its own two sentences on payments that can still come back, and a payout must lower the room in the step that makes it. Otherwise a payout and a purchase could use the same room.

## 7. The four misreadings that pass every invariant

All 53 were run again at the head: every one breaks at least one example, and 50 of 53 show on one of 36 streams, as the page says. The three that did not show: a return on the 61st day accepted (P7), the fee capped by its own minimum alone (P22, P28), the interest on the lowest number whenever it was credited (P55).

| Passes every invariant | Example | Cheap invariant | Found on 60 of my streams |
|---|---|---|---|
| The whole payment is held | P1, P8, P16, P30 and more | HELD | 57 |
| An open hold is not owed | P31 only | HELD | 4 |
| New money is credited before the old is taken back | P8, P55 | HELD | 16 |
| The highest number carries the mark | P20 only | MARK | 2 |

- **HELD** needs the tables of two successive steps, as VY10 does. Take the balance before the step, plus what the step posted on approvals, plus the earlier payments it took back, less the new payments with smaller numbers. A payment credited in the step has `held = max(0, amount − max(0, that sum + confirmed_holds after the step))`.
- **MARK** needs one table. The payment with `MINIMUM_MISSED` has the lowest number among the payments in time for the same statement that came back on the same day.
- Neither named anything wrong on the unchanged model (60 streams, 456 credits). They are in `model/heldcheck_v15.py`.
- For the 61st day, VY8 with the ingress would do, but only on a stream that has such a return: my streams had 614 returns that were too late in 1,500 streams.

## 8. The 202 older lines

By script (`model/tools/pay_lines.py`): all documents together have 3,559 requirement lines at the base and 3,809 at the head (2,970 and 3,220 in the card year). None is lost and no id stands twice. 250 are new (107 rules, 68 world, 53 proof, 22 engine), all marked `[ ]`, each with one "shall". 202 are changed, and they are exactly those of the page. No marker changed. Every change adds a bound of versions, adds 15 to a list of versions, corrects a section number, or replaces `slot_count − 1` by `A × (2 + C + N)`, which is equal below 15. None changes what a version with code must do. The two that are missing are findings 1 and 1b.

**Lines without an upper bound that should have had one.** At the head 1,870 of the 2,016 built lines (`[x]`) have no upper bound or say "N or higher". I read 826 of them, each held against the slots, records and steps of version 15 as my model has them: every one that names a payment, a kind of record, a slot, a byte, a balance, a fee, a dead letter or a version, and every one of the rules, engine and world leaves that claims something of every byte, every slot or any time stamp. Of the other 1,044 I read a random 60 and found none that version 15 touches; most are about files, kills and exit codes. The list is made by `model/tools/pay_xlines.py`. The result: `OPS-043` and `WIRE-017` are false, `WORLD-287` was false before, and nothing else.

The version lists lack 6 and 9 to 14. Each of those has a branch of its own beside this one (`cc/v6-text`, `cc/v9-text`, `cc/fop-text` for 10, `cc/v11-text` to `cc/v14-text`), and I found no other reason.

## 9. A run that changes into version 15

The text forbids it, in `payments-design.md` §1 and §14, `PAY-005`, `ENGINE-RUN-245` and `-246`, and `PROOF-1430`: no run changes into 15 or out of it. That agrees with `cc/year-change-text`, rules §3, whose first condition excludes a change that adds slot kinds, and whose table says "no, until that text offers it" for versions above 6. If it is ever wanted, a new year would have to open with empty HISTORY, and payments credited in the old year could not come back. §14 should say that this is what is lost.

## 10. The texts beside this one

| Text | What it needs from here | Is it there? |
|---|---|---|
| Second rate (`cc/rate-text`) | Which payment came back and its cycle; the division with it and without it; day figures for each balance; 60 days during which a completed offer can come undone | Yes, §14. HISTORY keeps one balance a day, so a second balance needs further slots; §14 says so and that no model has run it |
| Openings (`cc/openings-text`) | What HISTORY holds for days before an account opens, and that its slots exist from the start | The rule is there (§4.5 and line 317). §14 does not name the text. One sentence would do. The naive sum over a first cycle longer than 92 days is wrong and no example shows it (finding 6) |
| Statement completeness (`cc/statement-text`) | That a statement whose fee was corrected is not tested again when its payment comes back; what the remade test counted | Yes, §14, in the same words. A payment whose *day* is moved must also move its `credited_day` and the day figures; that is not named and belongs to the later of the two |

**What collides**, by script. Beside new ids, 81 to 136 older lines are changed both here and in each of rate, disputes, credit balance, openings and year change, nearly all of them lists of versions; 17 in statement completeness and none in the fix round of version 8 (`01e71e5e`).

- With `cc/rate-text` (`8a5eca49`) 135 ids are used twice: `ENGINE-OPS` 097 to 102, `ENGINE-RUN` 240 to 246, `ENGINE-SETTLE` 098 to 100, `ENGINE-TICK` 053 to 058, `PROOF` 1427 to 1479, `WORLD` 604 to 663.
- With `cc/statement-text` (`eeabad44`) 104: `OPS` 097 to 102, `RUN` 240 to 245, `SETTLE` 098 to 100, `TICK` 053 to 056, `PROOF` 1427 to 1469, `WORLD` 604 to 645.
- With `cc/v11-text` (`df5829d6`) 80: `OPS` 097 to 102, `RUN` 240 to 246, `SETTLE` 098 and 099, `TICK` 053 to 058, `PROOF` 1427 to 1460, `WORLD` 604 to 628.
- With `cc/v14-text` (`caef7452`) 134: `OPS` 097 to 099, `RUN` 240 to 246, `SETTLE` 098 to 100, `PROOF` 1427 to 1479, `WORLD` 604 to 671.
- With `cc/year-change-text` 14: `OPS` 097 to 099, `RUN` 240 to 246, `PROOF` 1427 to 1430.
- With `cc/openings-text` (`10ed4274`) no id. It takes engine §12, world §16, proof §18, W23 and mutation kinds 69 to 72, which are version 8's.
- Section numbers engine §13, world §17 and proof §19 are taken by payments, rate and statement alike. So are property W24 and draw concern 19. Mutation kinds: 73 to 82 here, 73 to 77 in rate, 73 to 85 in statement.
- The lists of versions, and "Eight rules versions" in the world leaf, conflict with each of them.

## For the fix round and the join

Nothing here blocks this text alone.

**What this text's payments can do.** A payment can be credited, refused, or taken back whole. It cannot be moved to another day, and it cannot come back in part. A payment that arrives late counts from the step that credits it, whatever its time stamp says.

**With the statement text (22, `eeabad44`), a payment entered late and corrected.**

1. *The two rules pull apart when a corrected payment then comes back.* This text: the account owes what it would owe if the payment had never been made, so the interest that the correction gave back is owed again. The statement text, §7.3: a correction "takes nothing back", and a fee that has gone back does not hold again. §14 here names only the fee. Somebody has to say what becomes of the interest that was given back. I would charge it again, since the payment repaid nothing, and leave the fee, as both texts already say.
2. *HISTORY is two days short for a moved payment.* A valid return reads up to 90 of the 92 kept days, counted from the day of the credit. A payment moved `k` days back has to be lifted from its right day, and that reads up to `90 + k` days. From `k = 3` on, a needed day can be overwritten. The join must either lift from the day of the credit and take the sums of the place for the days before it, or keep more days.
3. *From which day the 60 days run* for a moved payment. By the letter of `PAY-043`, from the day on which it was credited. The join should say that a correction does not change it.
4. *Two sums may no longer be needed.* The statement text collects two sums in a place, and is not exact for days in credit, because version 8 counts such a day as 0 (its §7.4). HISTORY keeps each day's balance below 0 as well. For mistakes younger than 92 days the join can be exact with it.
5. `counted` of the statement text must be what the test found after a return has made it again. The number is not stored here, but it follows from the PAYMENT slots.

**With the disputes text (11, `df5829d6`).**

1. `DISP-145` is about money that comes *off* what a statement asked for. A return is the opposite, and does not go through it. That line leaves a payment entered on a wrong day to "the text that brings the correction". That is the statement text, not this one.
2. A return changes the totals of payments against which a dispute credit has judged all cut statements. This text makes one test again, two at most, and only within one close; the disputes text judges every statement in its kept book. The disputes text says in §13 that the kept book has to be worked out anew. The join must add that this may give no fee back twice, and must charge none that `PAY-065` leaves out.
3. The cycle total that a return is taken from, which the disputes text asks for, is there: `credited_cycle`, with `cycle_payments` left as it was and the returned payments subtracted at the test (`PAY-051`).

**With the credit balance text (14).** Both texts say the same: held money comes off the room, a payout goes up to that room, and so up to one credit limit can be paid out of money that comes back. Its own §14 names what ends then: that a payout causes no late fee, and the invariant VC12 (an account was never paid more than came in for it). §14 here names the first and, instead of VC12, "that an account in credit has passed both of its tests". Change here: add VC12.

**With the second rate (16, `8a5eca49`).** It leaves open whether accrued interest is charged when the payment that completed an offer comes back. §14 here answers it: yes, within the same 60 days. The join should take that answer, and keep `accrued_sum` for those 60 days. HISTORY then needs day figures for each balance.

## Edge audit

I took 30 of the 250 new lines at random (13 rules, 8 world, 6 proof, 3 engine; `model/tools/pay_edge.py`) and read each alone, with only the lines it names.

**Forks, where two faithful builds differ:**

- `ENGINE-RUN-241`: with `PLACES` out of range *and* a table that is too large, the error names `PLACES` "in the first case" and `slot_count` "in the second". Both cases hold. The two builds differ in the message, not in the refusal. Change: "`PLACES` where both hold".
- `PAY-088`, "the amount that `INV-004` gives for it at the version before". Today that is version 8, and one formula. After the join the version before 15 is 14, and `INV-004` is then no single formula. `PAY-039`, `PAY-047`, `PAY-091` and `PAY-102` use the same words. Change: name version 8.

The other 28 gave me one build each. `PROOF-1443` leaves its 3 seeds open, as older lines do.

**Lines that state more than one behaviour.** I read the 30 and the 45 longest new lines for this. These set several fields or state several rules in one line, where the base has a line for each:

- Several fields or effects of one event: `PAY-021`, `-040`, `-043`, `-055`, `-069`, `-070`, `-071`; `WORLD-615`, `-632`, `-665`.
- A layout: `PAY-012`, `-033`, `-034`, `-035`, `-036`; `ENGINE-RUN-244`.
- A list of cases or an order of steps: `PAY-014`, `-015`, `-039`, `-068`, `-102`, and above all `PAY-093` (nine conditions, 955 characters) and `PAY-096` (five, 1,025 characters).

`PAY-093` and `PAY-096` are the two I would split. Each is one invariant with one name, and a checker that leaves out one condition still seems to cover the line. Layouts in one line are the custom of the base (`WIRE-102` to `WIRE-106`).

## Claims and forks
Each fork as I see it:

1. **A statement paid in time bears interest when the payment for the one before it comes back** (1,189 instead of 598). It is version 8's fork, and it must turn in both or in neither. The doubt is real: 1026.54(b)(2) lifts one rule, and 1026.5(b)(2)(ii)(B)(1)(ii) is another. I would put it to a lawyer before a cardholder is charged so, and keep it here.
2. **Interest and fee in the next minimum:** keep; part 5.
3. **No returned-payment fee.** Correct and simple. But it leaves the odd result that whoever sends a bad cheque each month pays 2,708 in fees a year, and whoever sends nothing pays 46,955. A bad cheque is worth 44,000 a year. The regulation allows a returned-payment fee in place of the late fee. Of the things left out, I would add this one first.
4. **60 days from the credit.** Reasonable, and clearly marked as a house rule. The gap is the consumer who disputes a debit 60 days after the *statement* that shows it, which is up to 90 days after the debit. The text's own source, 12 CFR 1005.6(b)(3), counts from the statement. The page says that the clearing-house rules were not opened. Before a real issuer used this, that number would have to be found.
5. **Money beyond what was owed waits 60 days.** Keep. It is the only option of the four that bounds the loss. It is hard on honest cardholders who pay ahead, and the text says so.
6. **A second payment under a used number is not credited.** Acceptable for a source that numbers its own payments. For a real one it is a breach of 1026.10(a), and the text says that it departs.

I read the decision page without the other leaves. It is complete, it says what is given up and what would reopen each question, and it contains no history of the work.

**How much the author's two models share.** `pay_a.py` stands on `interest_a.py` and `pay_b.py` on `interest_b.py`, which were written separately; one judges cycles and the other relives days. The tests share more: `pay_equal`, `pay_invariants` and `pay_streams` take the constants and the record builders from model A. A wrong constant there would be wrong in both. My model shares nothing with them, and agreed.

## What I ran

| What | Result |
|---|---|
| My model on the 55 examples, before I opened the page | 55 of 55, 1,553 values, no difference at the first run; also with a restart at every barrier |
| My model on `vectors.json` | 128 vectors, 25,177 records, no difference in slots, egress, dead letters and hashes |
| My random streams | 2,250, no difference (part 1) |
| My 60 greedy streams | bound held in all (part 6) |
| My 3,000 years with bad cheques | part 4 |
| `pay_check.py examples` | 55 of 55 for each model, 1,598 values each; 3,588 states equal to those without the returned payments |
| `pay_check.py raised` | 1,214 numbers raised, 0 not noticed |
| `pay_check.py vectors` | 128, 0 differences |
| `pay_check.py planted` | 18 images, all as the table says |
| `pay_check.py bound 60`, `same 60` | 0 over the bound; 120 older streams, 5,153 tables, 0 differences |
| `pay_check.py compare 120 5000` | 180 streams, 0 differences, 0 violations. Of 558 returns one came after three closes; the page's 317 are from another setting that I did not run |
| `pay_check.py misreadings 24` | all 53 break an example, 50 show on a stream, 7 pass every invariant on these 36 streams: the four of the page, and the three that show on none |
| `pay_prose.py` | 63 equations, 216 raised, all other counts as on the page, 0 wrong |
| `pay_world.py` | W24 with 0 violations, 0 refused, every floor met, 154 returns |
| `pay_years.py ways` | the table of §7.3 to the cent |
| `pay_world.py attacks` | 13 kinds, four targets each, no refusal by the program; only the three malformed kinds make dead letters, as on the page |
| `lines_check.py`, `sections_check.py` (they only read) | as on the page: 250 new lines, 202 changed, 295 references, nothing missing |
| `pay_years.py 3000 0` | started and stopped by me to make room for my own years; the author's 639 is not repeated |

**My own errors, planted in the author's files** (beside the 29 in my model): 39 more.

- *In model A, 14.* Noticed by an example: 6 (payment and return of one step wait for the next step; the day of credit, or of return, is the day of the step; money held by the balance before holds expire; number `PLACES − 1` taken for the last place; the return's fee bears interest from the credit on). Noticed by vectors only: 5 (88 days kept instead of 92; three statements instead of four; payments of one step credited from the highest number down; a late part counted in the kept purchases; the third payment of a group lowering `cycle_payments`). **Noticed by nothing: 3.** A late fee counts for the higher amount when it is seven statements back, or not when it is six back: `PAY-053` and `PAY-062` repeat the rule of six statements, and no example or vector of version 15 has a year with it. And `refused_sum` cut to 32 bits, which needs 43 refused payments of the highest amount. Change: one example with fees six and seven statements apart.
- *In the examples, 7.* Noticed: an amount one cent higher, a return a day later, a row of a table deleted. Not noticed: an "After the TICK" line deleted (45 values compared instead of more, and no count is asked for); the word "not" lost from a sentence; two column heads exchanged, because the reader goes by the order of columns; a return an hour later on the same day, which changes no stated value and is no real error.
- *In sentences and requirement lines, 18.* Noticed by `pay_prose.py`: 2, a mutant with a wrong example and a wrong default of the world. **Not noticed: 16.** Among them: the 639, 2,708 and 596 of the comparison of years; 22,977 in the table of §7.3; `held` at byte 28; a wrong slot formula; 70 days for 60 in `HR-Y3` and 61 in §6.3; "plus" for "less the held money" in `PAY-077`; the wrong checksum in `PAY-019`; 27,123,287,671,233 in `ENGINE-TICK-057`; 33,797 in `PROOF-1473`; 1,198 for 1,189 in §8.4; 150,000 for 100,000 in §9.3; W11 for W24. The page does not claim that these are checked. I checked each of them myself against my model or by reading, and found all of them right as they stand, except the 6,000 years, which I measured with my own (part 4).

**Rust tests that read a document:** two, `tests/proof-core/versions.rs:606` and `tests/proof-errors.rs:164`, as the page says. I ran them once in a clone at the head, under the machine lock, with the library's tests: 31 December, 11:41:48 to 11:45:47, load 12 at the end, after the suspend had ended at 11:15. Exit code 0; 826, 234 and 74 tests passed, 0 failed, 2 ignored in the first and 2 in the last. The build output is removed.

**Places in Rust that will need change, beyond the page's list.** `RULES_VERSIONS` (`src/wire/consts.rs:6`) is a range, `1..=4`. As a list with gaps it breaks `.start()`, `.end()` and `.contains` in `src/run/inputs.rs:49, 55, 72` and `src/wire/plan.rs:245`, and tests at `tests/wire.rs:328, 339`, `tests/settle/index.rs:491` and `tests/world-params/pay.rs:177`. The layout of LEDGER `32..40` is used in `tests/settle/payments.rs`, `tests/settle/overtaken.rs`, `src/proof/check/tests/payments.rs`, `src/wire/record.rs`, `src/world/check.rs`, `src/world/mutate/targets.rs`, `tests/proof-evidence/mutants.rs`, `oracle/src/plan.rs` and `oracle/tests/support/mod.rs`. The tests behind `OPS-043` are named in finding 1.

## Statements about outside sources

Confirmed at ecfr.gov (issue of 22 December 2026): 1026.52(b)(1)(ii) and comment 52(b)(1)(ii)-1.i; (b)(2)(i) and its comments 1 and 2.i to 2.iv; (b)(2)(ii) and comment 1.i to 1.vii; 1026.54(a) and (b)(2), which has no comment; 1026.5(b)(2)(ii)(B)(1)(ii); comment 14(c)-5.ii.B; 1026.10(a), (b)(4)(i), (c) and comment 10(a)-2.i; 1026.11(a)(2), (a)(3) and comment 11(a)-2; 1005.6(b)(3). Understated: 229.31(b)(1) (finding 9). Contradicted: none. Silent, and the text says so: how long a debit can come back between banks.

No card network is named in a specs file or in the diff, and nothing allotted to another version is used.

## What I did not verify

- The author's 6,000 years. I measured 3,000 of my own instead.
- The author's 2,280 aimed streams and the 317 returns after three closes in them. I aimed 500 of my own, with 505 such returns.
- The older lines beyond the sample named in part 8.
- The clearing-house rules on returned debits. Nobody in this work has opened them.
- That the text can be built as Rust. I looked for the places that must change, and wrote none.
- That the texts beside this one agree with it in more than the points of part 10 and the next part. I read of them only what they say about payments, returns and corrections.

A slip of mine: for a few minutes I had four Python processes running, where the limit was three.

---

# Second look (31 December 2026, head `297c294f`)

## Verdict: MERGE AFTER ONE LINE IS CORRECTED

The two blocking lines of the first look are bounded rightly, and nothing I found changes a rule or a figure of an example. But the fix round brought in one new line that is false as it is worded: **`PAY-178`**. A checker built from it reports right tables as wrong. It needs two corrections of words, given below; no model, example or vector changes. Another look is not needed for it, if the sentence below is taken over.

Not blocking: `PAY-100` should get a clause in the same edit (part 4), the worked case (c) of the questions for the join is wrong, and questions (a) to (c) need a sentence more (part 6).

## The one blocking line: `PAY-178`

It says what `interest_added` of each returned payment shall be: the recount with the payments taken back up to the step of its return, less the recount with those up to the step before, "when no payment of its account that came back in the same step **and was credited in an earlier cycle than that of the return** has a lower number, and otherwise 0".

1. **The payment itself is not asked whether it was credited in an earlier cycle.** In P55 payment 1 (credited in January) and payment 0 (credited in February) come back in one step of February. No lower number than 0 exists, so the line asks 930 of payment 0. The example has 0 there, and `PAY-152`, `PAY-153` and `PAY-176` ask for 0. The line contradicts all three and an example of the page.
2. **"The closed cycles" has two readings.** They can be those closed before the step of the return, or those closed at the barrier that is judged. By the second, the interest of the cycle of the return is counted too once that cycle has closed. P56, run on past the next close: the slot has 637, and the line would ask 637 + 950 = 1,587.

I judged the right tables of the 60 streams of the page by it, and 60 streams of my own (`model/pay178_v15.py`):

| Reading | Right tables named wrong |
|---|---|
| cycles closed before the step | P55 |
| cycles closed at the last barrier | 24 examples, P1 among them; 21 of 60 streams |
| the sentence below | none |

The author's program (`judge_shares`) and the sentence on VY8 in design §12 are right. The error is in the requirement line alone. In its place:

> … `PAYMENT.interest_added` of each returned payment whose `credited_cycle` is less than its `returned_cycle` shall be what the recount of `PAY-100` gives for the cycles closed before the step of its return, with the payments taken back up to that step, less what it gives for the same cycles with those taken back up to the step before, when no other such payment of its account that came back in the same step has a lower number; that of every other returned payment shall be 0 (VY8).

## 1. The older lines

**`ENGINE-OPS-043`** ("at every `R` lower than 15") and **`RULES-WIRE-017`** ("lower than 15") are right. Their forms for 15 are right too: `OPS-098` for the first, `PAY-108` and `PAY-109` for the second. I tried these two on 60 drawn streams of mine: the time of a return moved by one nanosecond (152 times), and the time of a payment moved together with all that names it (150 times). Nothing changed but `paid_ns` of that place.

**The three further lines were false at 15, and are bounded rightly.**

- `ENGINE-TICK-023`: `cycle_payments` still contains what came back, so a sum of `2^32` can stand for nothing paid. `TICK-059` adds that nothing credited in the running cycle has come back.
- `ENGINE-TICK-027`: a return can have charged a fee in the cycle before the due test fails, and then the test charges none (`PAY-054`). `TICK-060` adds a `cycle_late_fee` of 0.
- `ENGINE-SETTLE-083`: a step can pass the due test and take back a payment of the cycle before, whose fee depends on six older statements. `SETTLE-101` leaves such a step out.

**40 lines the author judged true and I had not read.** Drawn by `random.seed(16)` from the 984 that neither my two word nets, nor my reading, nor my first sample of 60 had touched. All 40 hold at version 15:

PROOF-018, 029, 038, 046, 064, 075, 092, 159, 163, 219, 304, 312, 333, 336, 356, 357, 389, 402, 454, 496, 553, 599, 846, 966, 1015, 1028, 1032; ENGINE-OPS-007, 018, 032, 033; ENGINE-RUN-085, 171; WORLD-025, 082, 192, 236; RULES-WIRE-116, SETTLE-001, SETTLE-043.

`OPS-007` is the only one that rests on a sentence of version 15: `rules-design.md` §3.4, test 9, sends the two records to `payments-design.md` §4.3. The two samples together, 100 of 1,044, had no false line. That does not prove there is none.

The author's `old_lines_v15.py` gives what the page says: 205 lines, 697,863 tests, no unbounded line broken.

**For the join.** `cc/v11-text` ends `WIRE-017` at 10 and has `DISP-148` for "11 or higher", which says that `WIRE-017` holds for every record but the two of a dispute. At 15 that is false for a `PAYMENT`. The other way round, `PAY-108` is false for the two records of a dispute, whose times are stored. One of the two has to take over the other's exception.

## 2. The examples, vectors and streams

**P56 by hand.** The cycle to 1 March has 29 days, 2 February to 1 March. With both payments: 30,930 for 2 February, `30,930 − 1,000 = 29,930` for the 7 days 3 to 9 February, 930 for the 21 days from 10 February. That is `30,930 + 209,510 + 19,530 = 259,970`, 259, and the balance is `930 + 259 = 1,189`. Without them: `30,930 × 29 = 896,970`, 896. Added: 637. After the return `1,189 + 30,000 + 637 = 31,826`, for the four days 2 to 5 March `127,304`. The minimum of S1 was met by both payments and both are gone after one close: `MINIMUM_MISSED` on number 0, `past_due` stays 0. Both were credited before the running cycle, so the 637 stand on number 0. As the page has it.

**P57 by hand.** From 1 January to 18 April there are `31 + 29 + 31 + 18 = 109` days. No cycle of the account has closed, so its days count purchases only. 15 to 17 April give 90,000 before the return, and 18 April makes it 120,000; the payment touches the balance alone. The slots of 14, 15 and 16 January are 92 days before 15, 16 and 17 April, so a program that reads from 1 January has three days twice: 210,000. As the page has it.

| Run | Result |
|---|---|
| my model, 62 examples, each again with a restart at every barrier | 62 equal, 1,714 values |
| my model, `vectors.json` of the new head | 133 vectors, 25,860 records, 0 differences |
| my model, 200 new streams (seeds 3000 to 3099 and 9600 to 9699) against my ghost and both models of the author | 0 differences |
| the author's `examples`, `vectors`, `pay_prose.py`, `lines_check.py`, `sections_check.py` | as on the page |
| the author's `planted`; `compare 30 12000` | as on the page; no difference |

**The errors that nothing noticed.** I planted my 29 wrong readings again. Number 22 is found by P56 and number 28 by P57; 2, 20, 24 and 26 now have an example as well (P58, P56, P62, P57). Numbers 27 and 29 have none, as the author says; vectors and streams find them. A fee that looks back five statements, or seven, or thirteen, in either of the two tests, is found by P59 or P60.

No Rust was run. The two tests that read a document read lines of `world-specs.md` with "scale `release`" and the table after "The suite must be able to fail" in `proof-design.md`; `git diff` shows neither changed.

## 3. The refused invariants

**MARK from one table: refusal accepted.** I ran its case: payments 5 and 3 are both in time for S0; 5 comes back in the step of 06:00, 3 in that of 12:00. The mark stands on 5, both have the same `returned_day`, and my check would have named a right table. `PAY-179` judges by step and is right.

**HELD from two tables: refusal accepted.** Its case is real. A payment of 10,000 credited in the step of 02:00 beside a new hold of 10,000 has `held` 0. When the hold is reversed before midnight, my formula asks 10,000 of the next image. One phrase in design §13 says too much: the hold does not leave "no trace in the next image". The APPROVAL slot stands there, `REVERSED`, with both its times. What is in no slot is the step in which the payment was credited, since `credited_day` names only the day. Not blocking. The check stays possible where the ingress shows exactly one effective TICK between two images; the examples do its work.

My third proposal, that VY8 also compares the interest and the mark, was taken. Its line for the interest is the one that blocks.

## 4. Edge audit

**The two forks are closed.** `RUN-241` names `PLACES` in both cases and `RUN-247` has the other error alone. `PAY-088`, `-039`, `-047`, `-091` and `-102` name version 8.

**The six reworked lines have one reading each now:** `PAY-013`, `PAY-045`, `PAY-046` with `-186`, `WORLD-664` with `-679`, `PROOF-1455`, `TICK-055`.

**30 of the 284 that had no such reading,** drawn by `random.seed(17)`: PAY-012, 014, 024, 039, 054, 061, 083, 085, 101, 108, 116, 119, 123, 131, 150, 160, 169, 173, 176, 178; WORLD-646, 661, 668, 672, 678; PROOF-1437, 1446, 1472, 1480; ENGINE-SETTLE-100. 29 give one build. **One does not: `PAY-178`**, which also contradicts others (above). Because it was a line of this round, I then read all 94 new lines of the round against the lines they were split from and against each other. I found no second one among them.

**One looser line beside it, not blocking: `PAY-100`,** which this round reworded and which I passed over in the first look. It takes its count from the paragraph *The recount* of `interest-specs.md` "with every returned payment left out". That paragraph reads `new_balance` and the interest of a statement from the table, and there the printed ones still contain the payment. In P56, S2 has 259 of interest as printed and 896 in the count. Design §12 says what is meant: the count keeps a list of its own, every fee and every interest in it. The line should say so in the same edit: "the balance and the interest of a cut statement being those of the count and not the printed ones".

254 lines have still had no reading of this kind alone.

## 5. Wrong rule sentences are caught only by reading

What would close it is what `old_lines_v15.py` already does for older lines: a predicate in the words of each PAY line, run on the right tables of all examples, with every number, field and sign of the line taken from the sentence, so that a changed sentence fails. The text may join without it, because each line gets a test of its own when it is built, but the predicates of the invariant lines (`PAY-086` to `-105`, `-158` to `-185`) should be written before the checker is built: one of them on `PAY-178` would have failed at P55.

## 6. The four questions for the join

I do not decide them.

**(a) A corrected payment comes back.** The figures are right: my model ends at 30,930 for never paid, for paid on 20 January and back, and for paid on 5 February and back. The second reading is not quite fairly attributed. Statement text §7.3 says "takes nothing back" of a **fee**. Of interest it says nothing there, and its section on returned payments says that such a payment "leaves its day and gets none", which points to the first reading. "Today" should therefore add: for the late fee both texts already agree that one that has gone back does not hold again; only the interest is open.

**(b) HISTORY is too short.** The figures are right: 4 February and 60 days is 5 April; 2 January to 4 April are 93 days; 4 April has the slot of 2 January; with a payment moved by two days it fits. One way out is missing from the list, though the text touches it: **if the correction also moves `credited_day` to 1 February, the 60 days end on 2 April, at most 90 days are needed, and the 92 are enough.** The price is that a return on 3, 4 or 5 April is then too late.

**(c) Returned payments and `DISP-144`, `-145`. The worked case is wrong: in it the fee does not go back.** `DISP-089` gives a fee back only where the smaller statement asks for a smaller **minimum**. With 27,500 of 30,000 disputed, 2,500 are left, and their minimum is 2,500 as before; disputes design §7 and its E10 say that the fee then stays. I ran the case on both models of `cc/v11-text`:

| Disputed | Left, and paid one day late | Fee charged | Fee given back |
|---|---|---|---|
| 27,500 | 2,500 | 2,500 | **0** |
| 27,501 | 2,499 | 2,500 | 2,500 |
| 28,000 | 2,000 | 2,500 | 2,500 |

So 28,000 and 2,000 is a case that shows the question, and 27,501 is the smallest. By the second reading the fee that falls due again is then 2,000 and not 2,500, because it is capped by the smaller minimum. "Today" is stated fairly. It should add one thing: `DISP-144` compares with *all payments credited up to the next cut*, and in this text those still contain what came back (`cycle_payments` and `STATEMENT.payments` stay). So a dispute that ends after the return would let the bounced payment earn the fee back. The join has to take returned payments out of that sum, whichever reading is chosen.

**(d) The second rate.** The figures are right by the rate text's own division (§6.3 there, HR-A6): the second payment alone puts 2,500 on each balance, so the return puts nothing back on the offer and 5,000 on the standard balance. The readings and "today" are stated fairly. Worked by hand; no model has both.

**Numbers used twice.** Each of the 15 new numbers outside PAY is also used by at least one other branch (`cc/entry-text`, `cc/cb-text`, `cc/v14-text`, `cc/rate-text`, `cc/v12-text` and others). The page says that this had not been searched.

## What I did not verify in the second look

- The 254 new lines and the 944 older ones that I have not read one by one.
- `misreadings 24`, `raised`, and the author's 2,000 years: not repeated.
- The questions for the join on a model that has both areas. None exists.

At most three Python processes of mine ran at once. New files: `model/second_v15.py` (the cases above), `model/pay178_v15.py`, `model/look_v15.py` (the look-back of the fee), `model/tools/draw_second.py` and `edge_second.py` (the two draws), `model/tools/case_c.py` (case (c), needs a scratch copy of `cc/v11-text` in `v11/`).
