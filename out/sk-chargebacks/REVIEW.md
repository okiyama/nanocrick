# Review: decision draft "Chargebacks" (`decisions/chargebacks.md`, `cc/sk-chargebacks` at `83e2f21f`)

Reviewed 30 December 2026, cold first, then with the author's report. Amounts are in cents. `d54` means day 54. "P" is the contested purchase.

## Verdict: ACCEPT-WITH-CHANGES

The shape is sound: a slot per chargeback, two messages, an exchange that ends by an answer or by silence, the issuer keeping the loss when the merchant wins. No engine change is needed. No house number is presented as the network's.

A rules text may be written once the ten findings of section 1 are closed. Findings 2 to 5 let money move wrongly. Findings 1, 7 and 8 are rules that give two different answers. **The reason-code and time-frame half cannot be final until the Chargeback Guide has been read.** No file with "chargeback" in its name was in `/home/julian/Documents/` at the start or at the end of this review.

---

## 1. Must be closed before a text is written

### 1. The rule for what is "not asked for meanwhile" (F4) contradicts its own table

*Place.* Choice F, option F4; case T3; the invariant "Due test and grace".

*What is wrong.* F4 says the amount is left out "while the exchange is open". The invariant says the same ("open contested amounts"). In T3 the merchant answers in full on d40 and the due day is d54, so on d54 the exchange is not open. By the words of the rule T3 is a fee of 2,500, grace lost, 62,500 owed. The table says no fee, grace kept, 60,000 owed. The table follows another rule, that of the disputes text: opened by the due day and not ended when the statement was cut.

*How I know.* I recomputed T1 to T7 under both rules. Only T3 differs. Every other cell of the table is right.

*Smallest change.* Choose one. I recommend the words, not the table: **open at the due test, and nothing else.** The disputes rule protects a cardholder who has been told that payment may be withheld. This cardholder is told nothing (choice I1) and holds a statement that asks for 2,500 by d54. The simple rule also removes the draft's only stated argument against F4. Correct T3 to "2,500, lost, 62,500", drop the sentence that F2 and F4 agree "in every row", and restate the price in question 9.

If the table's rule is kept, the text must also say what happens to an exchange that is opened after the cut and ends at once. A chargeback applied on d40 whose answer is already waiting would then excuse the whole minimum, although nothing was ever open.

### 2. The same money can come off a statement twice

*Place.* Choice F4 and "What the neighbours need", disputes and refunds.

*What is wrong.* A purchase can be contested, disputed by the cardholder and refunded, all at once. The refunds draft already has the rule "one item, one subtraction" between refund and dispute. This draft adds a third subtraction and never says how the three combine.

*Case.* A statement of 100,000 contains P = 60,000 and 40,000 that nobody questions. P is contested for want of approval (open) and the cardholder has disputed it (open). Nothing is paid.

| | Left of the statement | Required | Fee |
|---|---|---|---|
| Both subtractions | 100,000 − 60,000 − 60,000, so 0 | 0 | none, grace kept |
| Right | 40,000 | 2,500 | 2,500, grace lost |

A refund of P during the exchange gives the same error.

*Smallest change.* For each purchase, what comes off is: its refunds and credits first, and then the greater of the open disputed and the open contested amount, at most what is left of the item. Say this once, for all three areas.

### 3. The cardholder can be credited twice for one purchase

*Place.* Choice F, "at most what is left of the item"; the need stated from disputes.

*What is wrong.* The limit binds only the credit of this area. The need asks that a claim on a purchase "that an authorization chargeback *has already credited*" covers only the rest. A claim opened **before** the exchange ends is not covered.

*Case.* P = 60,000, never approved. Chargeback applied d12. The cardholder claims 60,000 on d20; the item is whole, so the claim is good for 60,000. The exchange ends in silence on d42: credit 60,000. The verdict, or the lapse, comes later and credits "the whole disputed amount": 60,000 more. **120,000 credited for 60,000; the issuer loses 60,000.** The same can happen inside one closed day, because exchanges end before disputes lapse.

*Smallest change.* Require of the disputes text that a dispute ends with at most what is left of the item **at the moment it ends**, after refunds and after credits of this area. The refunds draft already asks this for refunds.

### 4. A partial answer after a partial dispute credit costs the issuer money it need not lose

*Place.* Choice F, the amount of the credit: "what the merchant's side has not taken again, and at most what is left of the item".

*Case.* P = 60,000. The cardholder's dispute was upheld for 30,000, credited. An authorization chargeback recovers 60,000. The merchant answers for 30,000.

| | Cardholder's credits | Kept from the merchant | Issuer bears |
|---|---|---|---|
| Draft: min(60,000 − 30,000, 60,000 − 30,000) = 30,000 | 60,000 | 30,000 | **30,000** |
| Counting the credit already given | 30,000 | 30,000 | 0 |

With a dispute credit of 40,000 and an answer of 25,000 the draft leaves the issuer with a loss of 25,000 instead of 5,000.

*Smallest change.* The credit is what the merchant's side has finally given up for the purchase, less all credits the cardholder already has for it, never below 0, and at most what is left of the item.

### 5. A refund around a dispute chargeback: the draft's reason is wrong, and one day moves 60,000

*Place.* Choice H, "A refund of the same purchase came before the chargeback: lower the limit. The money is back already."

*What is wrong.* After a dispute credit the refund does not go to the issuer. It goes to the cardholder, who then has the money twice.

*Case.* P = 60,000, dispute credit 60,000 on d50.

| | Cardholder ahead by | Issuer | Merchant's side pays |
|---|---|---|---|
| Refund d55, chargeback d58 (refused: limit 0) | 60,000 | **loses 60,000** | 60,000 |
| Chargeback d52, refund d55 | 60,000 | 0 | **120,000** |

The draft names the second row as a need and never mentions the first. Once credit balances are paid out, the 60,000 leaves the issuer as cash.

There is a third row. In an authorization exchange with a refund of 20,000 before the end, silence gives the cardholder 40,000, and **the issuer keeps 20,000** that belongs to nobody on its side. The draft's invariant allows this ("negative only where a refund came after") and no question mentions it. Manual rule **2.20, Correction of Errors**, which the draft does not cite, says a customer unjustly enriched through an error must reimburse the one that lost.

*Smallest change.* Make the issuer's debit after a refund (comment 13(c)(2)-2) a condition of this version, not a wish. Correct the reason in choice H. State the third row as a departure from rule 2.20.

### 6. A late fee charged on a purchase that is credited later: a choice made silently

*Place.* Choice F and question 10, which speak of interest only.

*Case.* P = 60,000 posted d10, on the statement cut d30, due d54. The cardholder does not pay for something never approved. Fee 2,500 on d54. The issuer's desk sends the chargeback on d56, in time (60 days run to d70). The exchange ends in silence on d86, and the cardholder is credited 60,000. **He still owes the 2,500, has the mark, and has lost grace.** F4 does not help, because nothing was open on d54.

It also happens inside an exchange when the account pays interest. Let P be posted on d31, with nothing else owed. The statement cut d60 holds P and 1,232 of interest on it (30 days at 24.99%). The exchange is open from d56 to d86, and on d84 the test leaves out P but not the interest: required 1,232, unpaid, fee 1,232. On d86 P is credited, and 2,464 remain, before the interest of the current cycle, for a purchase the merchant gave up. Disputes credit both the fee and the interest in the same situation.

*Smallest change.* Add a question: does a late fee that only this purchase caused stay? "Yes" is lawful, since no billing error was claimed (1026.13(e)(1)). The draft must then say that this cardholder is worse off than one who complains, and that after the credit there is nothing left of the item to complain about.

### 7. "Not past due" has two readings, and the mark lives only a few days

*Place.* Choice D, *Could honour*; cases N4 to N8; question 5.

*What is wrong.* The draft defines good standing as "has not missed its last minimum" and tests "is not past due". The field `LEDGER.past_due` is set at the due day and **cleared at the next cycle close**, five to eight days later. After that only the flag `PAST_DUE` on the new statement says it.

*Case.* The minimum is missed on d54, the statement is cut on d60, and a late part of 18,000 arrives on d70 with no credit free. By the ledger's field the account is not past due, the part is honoured, contestable 0. By "last minimum" it is contestable, 18,000.

*Smallest change.* Define it: when the last statement has had its due test, the ledger's mark; before that, the flag on that statement. Say also that the mark stays after a late payment, so an account that has paid everything a day late still counts as not in good standing.

### 8. The day on which a message counts is stated in two ways

*Place.* Choice G, G1 and its last case.

*What is wrong.* "A message counts on the day in which its window ends." An answer in a window that ends on d192 would then miss a last day of d190. The last case says it counts. The case is right for payments (`rules-design.md` §6.5). The disputes text uses the opposite rule for verdicts. The draft does not say:

- whether a **chargeback** in a late step is judged like the answer, or by the last day of the step;
- which day "the day the chargeback is applied" is, when the step closes several days. The start of the 30 days depends on it.

*Smallest change.* One sentence for both messages: in time when taken by the step that closes the last day, or by an earlier one. And one for the start: the last day that the step closes, or the running day when it closes none.

*Also.* `answer_by` is a 16-bit day. With the latest range the rules allow (60,000 + 3,660) it overflows when `ANSWER_DAYS` is above 1,875. The four parameters need accepted ranges, and none is given.

### 9. The position: the card year has four issuers, and the place is already planned

*Place.* Choice A; question 1; the introduction to section 6 ("one invented issuer").

*What is wrong.* "The card year keeps one issuer's books" is not so. `I` is a run parameter with default 4, and account `a` belongs to issuer `1 + (a mod I)` (`rules-design.md` §2.1, §2.4). One total on WORLD would add up the debts of four banks.

The draft on acquirers, not written when this one was, gives every issuer and every acquirer a slot with a position, recommends that it land **before** chargebacks, and puts the acquirer's number on the approval. It does not want WORLD `32..64`, so the conflict that the author reports does not exist.

*Smallest change.* Recommend A3 on those slots: a chargeback moves the position of the account's issuer up and that of the approval's acquirer down, an answer moves them back. No WORLD byte is needed. Keep A2 only as the fallback if acquirers are dropped, and then per issuer. Rewrite question 1.

### 10. "Late" catches claims that the manual protects

*Place.* Choice D, *The term*; "all after the hold ended".

*What is wrong.* In version 7 a hold also ends when the final part is taken or when the parts have used it up. A part that the final one overtook is posted with `AFTER_END` on, say, the third day. The draft would count it as late, although rule 2.8 protects it until the seventh day. A further part of a purchase whose approval record came late is marked the same way.

*Smallest change.* Late means that the term has run out, counted from the approval, not that the hold is gone. If a part after the final one is to be contestable for another reason (rule 2.10.1.1 allows none after it), say so as a kind of its own.

---

## 2. Other findings

11. **The list of questions that wait for the guide is incomplete.** See section 5. Question 18 is missing outright: its own text says that the network may allow a second chargeback for another reason. Questions 8, 9 and 11 depend on the guide in part.

12. **What a chargeback message is has to be said.** Choice H reasons that "the merchant's side believes the amount in the message", so the message has gone out. Refused, late and dead-lettered ones are treated "as if not sent", and a waiting one starts its clock later, so it has not gone out. Say: the message is the desk's *instruction*, and it goes to the network only when the books apply it. Otherwise every refusal leaves the two sides with different books, which is the harm choice H wants to avoid.

13. **The dispute chargeback always comes after the issuer's decision: a silent choice.** Row "while the dispute is still open: wait". An issuer can also contest first and use the merchant's answer as evidence for its finding (1026.13(f) asks for a reasonable investigation). Then a merchant who proves its case leads to a denial, not to a loss for the issuer. This is likely the first thing a specialist says about question 11. Add a question. I still agree with the draft's order.

14. **Two invariants are false as written.**
    - *Who bore it*: while an authorization exchange is open, 60,000 is recovered and nothing is credited, so the issuer's part is −60,000 without any refund. Restrict it to ended exchanges, or add the open amount.
    - *Limits*: "those for want of approval at most the contestable amount". A stand-in report that arrives after the chargeback was applied makes the contestable amount 0. The limit holds at the moment of applying and cannot be read from a later table.

15. **Finding the work after a restart.** The draft says settlement's list of addressed slots must hold this kind. That is not enough. A chargeback that waits for its dispute becomes due through a message to *another* slot, or through a lapse with no message at all. A run without a stop would miss it; a run that was restarted scans everything and would find it. The two tables would differ. The engine leaf has to look at all exchanges of the account when a dispute ends, and at all open ones on each closed day, as it does for expiry. This needs no engine change and belongs among the planted defects.

16. **`new_part` is stored "once" and used twice.** A purchase that is new when the chargeback is applied on d28 is old when the credit comes on d58, after the cut of d30. The stored value is right for the first moment and wrong for the second. It can be repaired by rule: after any cut since the application the new part is 0. The text must say so.

17. **"The contested amounts that stand on a statement" is undefined for a purchase already paid.** A statement of 50,000 consists of new purchases; P = 60,000 stood on the one before, was paid, and is now contested. Is 50,000 required, or nothing? State it. The reading consistent with the refunds draft is: nothing.

18. **The answer names only the account and its slot.** It can arrive before the chargeback and is then kept. A misaddressed or early answer therefore cancels a later chargeback of that slot in the step that applies it. Let the answer name the approval too, and let a mismatch have no effect, with a mark. Bytes `28..32` of the slot are free.

19. **A chargeback for want of approval that comes one window too early is refused, a dispute chargeback waits.** The difference is defensible, but it uses up a place and should be a stated choice.

20. **The generated year would hardly test the late exception.** One late claim in 1,000 purchases, on an account that has missed its minimum *and* has no room, is close to none in a year. No draw produces an excess at all, so N2, N3, N7 and N8 come from edited streams only. Either draw them or say so. The wrong-program list needs a floor for late claims not honoured.

21. **Form.** Three places read as a session's record: "Three scripted requests were refused (HTTP 403)", "had not been written when this was", and the wording of the needs that depend on it. State the present condition only. Otherwise it reads cold.

---

## 3. The hard places

**(1) The cardholder keeps the credit.** Allowed. No clause obliges a creditor to take a credit back, and comment 13(c)-2 lets it correct an error without any investigation. **The draft should cite that comment; it is the best support for its choice and is not mentioned.** The draft is honest that taking the credit back in time is lawful and probably common, and that it has no source for practice. My cases with the due day inside the exchange: P = 60,000, cut d30, due d54, claim d35, upheld d40, chargeback d41, last day of the claim about d120.

| Answer in full | E1 | E2 |
|---|---|---|
| d50, before the due day | owes 0; issuer −60,000 | charged again d50 as a new charge. d54: nothing required, no fee. Statement d60 asks 2,500 by d84 |
| d50, but the charge is put back on the *old* statement | — | fee on d54 with four days to pay. Not allowed: 1026.13(g)(2) gives the usual time to pay without charges, and (g)(3) at least 10 days before the amount is reported late |
| d120 | owes 0; issuer −60,000 | owes 60,000; issuer 0 |
| d121 | the same | owes 0; issuer −60,000 |

What E1 costs the proof: within this area the cardholder's balance moves at most once per exchange, and only downward. The edge between d120 and d121, worth the whole purchase, is given up, and so is a debit that follows a credit across a cut and a restart. That second movement will be attacked elsewhere: in the debit after a refund (finding 5), in the taking back of a refund and in returned payments. E1 also avoids charging again money that was already paid out as a credit balance. **I agree with E1.**

**(2) Posted but not asked for.** The printed statement does ask for more than is required (2,500 against 0), and nobody is told. With the rule of finding 1 this harms no one who pays as printed. Under F4 no late fee arises on the contested principal while the exchange is open. A fee on an amount credited later does arise in the two ways of finding 6. Interest runs on P throughout and stays: at 24.99%, 1,232 for 30 days, 1,848 for 45, 3,697 for 90. An exchange still open at the year's end leaves P on the balance, with no credit and no wrong mark. That is acceptable. With 30 days to answer, one exchange can span two due days when these are 28 or 29 days apart: opened on 5 February, open on 5 March.

**(3) The thresholds.** The 30% is the manual's, from the United States text of rule 3.3.1, and applies only to the named kinds of purchase. All boundary cases N1 to N10 are right. The jump at N3, where one cent more makes 3,001 contestable, agrees with the manual: for this kind of card the merchant must obtain an approval "for the amount in excess of the authorized amount", not for the part above 30%. The draft should say so, because a specialist will question the jump. It must also be a comparison without division (excess × 100 against approved × 30). The good-standing exception is rule 3.15.1; the manual never defines the words, as the draft says. The stand-in exception is rule 2.2.2. "Known" must be read from bit 2 of `legs` (the report has arrived) and **not** from `response`: the table already holds code 6 there before any report, so N10 would come out as 0.

**(4) A chargeback as input.** The decision to send is then outside the system under proof, as the draft admits. What a hostile stream can do:

| Attempt | Outcome by the draft | Judgement |
|---|---|---|
| For a purchase never disputed, reason "dispute" | refused, no right | right |
| Twice, same slot; twice, two slots | no effect; refused by the limit | right |
| For more than was posted | refused whole | right |
| After the house deadline | refused, late | right in ordinary streams; finding 8 for missing TICKs |
| After a refund | limit lowered | right for want of approval; finding 5 for a dispute |
| 16 worthless ones first | the places are used up; a real one is a dead letter and the issuer loses the money | stated in general, not as an attack. The sender is the issuer's own desk |
| Answers in full to everything, or in advance | the issuer loses every recovery | follows from "one answer ends it"; say it plainly |

If the books raise the chargeback themselves (C1), rows 1 to 6 vanish, with `K`, the 60 days and most of choice H. What remains is the part that is really new: the wait that moves money because nothing came. The draft's cell "few: an answer to nothing" undersells C1. What C2 adds, a message lost, repeated or early, is already shown by claim and verdict. **I still agree with C2,** because the limits and the two-sided order are worth having and because a credit without a chargeback can be read from the table. It should be a named house simplification, with C1 as the fallback if the text grows too large.

**(5) Kills.** I found no path on which a kill alone doubles or loses money. Everything an exchange needs is in slots that are committed together, messages come again from the input, and the first step after a restart scans everything. Between credit and chargeback, the credit is in the table and the message still in the file. Between answer and books, bit 1 is set and `state` is still 1, and the next step takes it. The one weakness is the reverse: the run **without** a stop can miss work (finding 15). The author's warning that well-formed streams never hold a waiting message at a commit is right and important.

**(6) Room.** The coordinator's allotment (`ALLOCATION.md`, which appeared during this review) gives chargebacks APPROVAL `44..48`, so the triple claim on `36..40` is settled. If those bytes fall away, there is a place nobody has named: `hold` at `52..56` is 0 in every state but `OPEN`, belongs to settlement, and a late part exists only after that. The version would have to narrow V8 and count `hold` only for open approvals.

The weaker form without a byte should not be used. The draft says it loses N7 and N6. It loses more, in the worse direction: it judges the account when the chargeback comes. N4, posted to an account in good standing, becomes contestable for 30,000 if the account misses a minimum in between. **That breaks rule 3.15.1, which obliged the issuer to accept the claim.** If there is no byte, drop late claims from this version instead.

**(7) Twice the same money.** Three paths credit or subtract twice: findings 2, 3 and 5. One charges the issuer too much: finding 4. The two kinds of chargeback on one purchase are safe through the common limit. A refund before an authorization chargeback is safe too.

---

## 4. Further cases

1. *Zero.* A purchase whose refunds equal what was posted: limit 0, refused. Right.
2. *Largest.* A purchase posted at 3,199,999,968 needs 32 chargebacks of 99,999,999; an account has 16 places. The rest cannot be recovered. No ordinary stream does this; one sentence is enough.
3. *Account in credit.* Statement 60,000 paid in full, then contested, silence: balance −60,000, nothing required, no mark. Right.
4. *Due day itself.* Chargeback d24, silence to d54: the credit comes before the test of d54, as T5 says. Right.
5. *Answer on the due day.* Chargeback d28, answer in the last window of d54. Under the rule of finding 1 the exchange is ended before the test: fee 2,500, as printed.
6. *Across a cut.* Chargeback d50, silence to d80, statement cut d60 includes P. At d84 the credit is old, and what is left is the statement less 60,000. Right.
7. *Late and honoured in one step.* Two late parts of 30,000 each, past due, 30,000 free. Both are measured against the account "as the step found it", both fit, contestable 0, although only one could be paid. One clear answer, but lenient; say so.
8. *Excess in time, then a late part.* Approved 30,000, 40,000 posted in time, 5,000 late and not honoured: the greater of 5,000 and 15,000 is 15,000. Right.
9. *Reversal that crosses a part.* Approved and posted 30,000, then 20,000 reversed: it stands at 10,000, excess 20,000, contestable. The 60 days run from the posting, not from the reversal. Say so.
10. *Last day of the year.* A chargeback whose dispute lapses at the last closed day is never applied, because chargebacks are taken before days close. It stays at `state` 0. Consistent with "leave open".

**The draft's own cases.** N1 to N10, T1 to T7 and M1 to M6 recomputed. All are right except T3 under F4 (finding 1). The five cases of choice G are right except that the last contradicts the rule above it (finding 8).

---

## 5. What must be asked again with the guide open

| Question | What would change |
|---|---|
| 4. Post first, contest after | Whether a declined or never requested purchase is one right with the late one |
| 5. Late claims | Whether good standing is a condition of the chargeback, and whether "late presentment" and "expired protection period" are one right or two |
| 6. Tips | Whether the whole excess or only the part above 30% may be charged back |
| 7. Stand-in | Probably nothing; whether the approval must be shown in the answer |
| **8. Credit at the end** (not on the author's list) | Whether a condition of the reason code concerns the cardholder's account or complaint |
| **9. Not asked for meanwhile** (not on the list) | T5 and T6 rest on 30 days. A longer time to answer spans two due days regularly and doubles the price |
| **11. Cardholder keeps the credit** (not on the list) | Whether answers normally come before or after the last day of the claim. If after, E2 is nearly empty; if before, E1 gives away more |
| 12, 13. 60 and 30 days | The numbers, the events they count from, and whether they differ by reason |
| 14. Silence | Whether silence ends it, or a further step does |
| 15. One answer | The stages after the answer |
| 16. Partial answers | Whether allowed |
| 17. Too large an amount | Whether the network refuses or corrects |
| **18. No second chargeback** (**missing from the list**) | Whether another reason may be raised after an answer |

Questions 1, 2, 3, 10 and 19 do not depend on it, though the number of places in 2 follows from 15 and 18.

**House numbers.** 60 and 30 days are called the card year's own wherever they are introduced (choice G, questions 12 and 13). Choice F uses 30 days in T1 to T7 before they are introduced; add "house number" there. The generator's rates are marked. I found no place where a house number is dressed as the network's.

---

## 6. Sources

Regulation Z was fetched from the eCFR (issue 2026-12-22) and read as text. The SHA-256 of 1026.12, 1026.13 and Supplement I equal the registry's. The manual was read in its text copy.

| Statement of the draft | Result |
|---|---|
| "Chargeback" is in neither section nor in the whole interpretations | right; no hit in the three files |
| 1026.13(c)(2): two complete cycles, at most 90 days | says it |
| Comment 13(c)(2)-2: no reversal afterwards; the double-credit exception | says it, conditions included |
| Comment 13(c)-1: provisional correction | says it |
| **Comment 13(c)-2: correction without investigation** | **not mentioned; supports question 11** |
| 1026.13(e)(1), (d)(1) | say it; the draft is right that (d)(1) does not cover question 9 |
| 1026.13(g)(2), (3): time to pay after a finding for the merchant | named only as "a letter, time to pay"; should be cited under E2 |
| 1026.12(b), (c) | say it |
| Manual 2.8: 30 and 7 days, "deemed to be zero", other rights unaffected | says it. Omitted: five days for refunds, no limit for installments |
| 2.9: a further approval renews | says it |
| 2.10.1.1: authorization-related or late presentment | says it. It adds that none may follow the final part (finding 10) |
| 3.15.1: time frames, duty to accept late claims | says it. For a preauthorization it counts from the *latest* approval; the draft's section 1 leaves that out |
| 3.3.1, United States: 30% | says it, for the kinds named. Omitted: a partly approved purchase may not exceed the approval, and the "implied authorized amount" that includes the 30% |
| 3.3.1: a spoken code is no remedy; 2.2.2: stand-in liability; 2.18.2: good faith | say it |
| Appendix D: four messages | says it, in passing, as the draft states |
| **2.20: reimbursement of unjust enrichment** | **not mentioned; bears on finding 5** |
| Guide | graded "not opened". Honest |

Every grade is honest. No value is said to rest on a source that does not carry it.

---

## 7. The questions

| # | One choice? | My view | Likely objection; cost of reversing |
|---|---|---|---|
| 1 | yes, but on a false premise | **disagree**: use the banks' slots (finding 9) | cost understated if WORLD is used first |
| 2 | yes | agree | no issuer has a ceiling; cost true |
| 3 | yes | agree, with finding 12 | "who checks that the desk acts?" Cost true |
| 4 | two: late, and declined | agree; split them | issuers can refuse a declined purchase at the door; cost true |
| 5 | yes | agree after findings 7 and 10 | "good standing" means more than one missed minimum |
| 6 | yes | agree | 30% on every purchase falls on the cardholder unless he complains; say it |
| 7 | yes | agree | none |
| 8 | yes | agree after findings 3 and 4 | many would credit at once, or not at all; cost true |
| 9 | yes | agree, with the simple rule (finding 1) | nobody tells the cardholder |
| 10 | yes, but leaves out the fee | agree on interest; add the fee (finding 6) | goodwill would return both |
| 11 | yes | agree | "we take it back"; cost higher once credit balances are paid out |
| 12, 13 | yes | agree as settings | the numbers |
| 14 | yes | agree | none expected |
| 15 | yes | agree; say that the issuer then loses to any answer | the stages after it |
| 16 | two: a part may be taken, and the rest is accepted | agree | waits for the guide |
| 17 | yes | agree | waits for the guide |
| 18 | yes | agree for now | another reason may be allowed |
| 19 | yes | agree; cut at choice J if findings 2 to 4 make the text long | none |

**Missing questions:** the late fee of finding 6; contesting before or after the issuer's decision (13); who keeps the money when a refund arrives during an authorization exchange (5); whether an early authorization chargeback waits or is refused (19).

---

## 8. Room, fit and worth

- **Record kinds, codes, flags.** The claims hold. The allotment gives 18 and 19. No response code or bit is needed.
- **The slot.** The layout fits the zones: intake writes `0..28`, inside the mask of `card.issuer`, and settlement writes `48..64`. No operator or mask changes.
- **Engine.** "No change" is right for C2. I checked the code: the tick handler has no way to emit a record (`on_tick(tick_id, timestamp, &StateTable)`, `crates/nanocrick-core/src/pipeline/mod.rs`), so C3 would need one, as the draft says. Finding 15 is work in the card year, not in the engine.
- **Mid-year change.** Rightly excluded; `slot_count` changes.
- **Worth building.** New for the proof: a wait of weeks that moves money because nothing arrived, and a limit shared by several slots. Loss, repetition and order of messages are already shown by disputes and refunds. The late exception is the weakest part: the least tested by generated data, the most dependent on the guide and on our own reading of "good standing". If something has to go, drop it first, with a stated omission. Do not take the weaker form.

## 9. Not verified

- Anything that rests on the Chargeback Guide.
- What issuers do in practice with provisional credits, tips or unapproved purchases. No source was opened for it.
- The interest rules of version 8, whose text was not on its branch. Interest figures use the provisional text and a rate of 24.99%.
- The final disputes text; findings 2, 3 and 5 are judged against the provisional one and must be checked against its rewrite.
- The regional and terminal sections of the manual beyond the places the draft cites and the search for "chargeback".
- How rare late claims without room are in a generated year (finding 20): judged from the rates, not run. No Rust was run.
