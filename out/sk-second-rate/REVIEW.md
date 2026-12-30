# Review of the decision draft "a second interest rate, with payment allocation"

Draft: `docs/intent/gym/card-year/decisions/second-rate.md`, branch `cc/sk-second-rate`, `ac802c4c`. Amounts are in cents.

## Verdict: ACCEPT-WITH-CHANGES

A rules text may be written from this draft once the nine findings below are closed. The structure holds: one offer per account, two endings, the split by the last statement, two new slot kinds, no engine change. I rebuilt the model of a cycle independently, and every figure I recomputed in the worked tables came out as printed. The faults lie in what the tables do not show: one sentence would mislead a cardholder, one rule described as kind to the cardholder is not kind for half of the offers, and several cases have no answer or two.

## 1. Findings to close before a text is written

### F1. In the last two cycles of a deferred-interest offer, the statement names the wrong amount for keeping purchases interest-free

**Where.** Choice F ("With E1 the amount that keeps the standard balance free is its part of the statement and as much of the minimum as the offer absorbs. A statement shows that amount."), and "What a statement shows" in §4.

**What is wrong.** The amount is `S + min(m, O)`. In the last two cycles the excess goes to the offer first, so the standard part is reached only after the whole offer part is paid. The amount is then `S + O`.

**Worked.** Deferred-interest purchase of 100,000 on 10 February, a standard purchase of 20,000 on the 12th of each month, standard rate 24%. The cardholder pays `S + m` = 22,500 on the 20th, as the statement says. The statement cut on 2 July shows 20,000 / 90,000.

- The payment of 20 July goes to the offer in full: 20,000 / 67,500 of that statement are left.
- The standard part fails its test on 24 July. Interest: 20,000 × 31 days + 20,000 × 21 days = 1,040,000 cent-days = **683**. The next cycle costs 1,105.
- Needed to keep grace: 110,000, not 22,500.

The turn is required by 1026.53(b)(1)(i), and comment 54(a)(1)-3 accepts that following it may cost the grace period. Comment 7(b)(8)-3 does not even ask the statement to mention the effect. A statement that names a wrong amount is worse than one that is silent.

**Smallest change.** Give both formulas, and say that in those two cycles only payment of the whole statement keeps purchases free. Add the case to §5 and a planted defect (the ordinary formula used in the last two cycles). Name the effect under question 2 or 10, because a specialist will ask.

### F2. Money beyond the statement: the rule hurts holders of a deferred-interest offer, and the strict alternative costs no bytes

**Where.** Choice D "Money beyond the statement", question 8, and "moderate. One more amount to store".

**What is wrong.** Three statements do not hold.

1. *"That is in the cardholder's favour."* True for a promotional offer, not for deferred interest. Moving money off the offer purchase raises both what accrues and what must be paid by the last day.
2. *The regulation leaves room.* Comment 53-2.ii allocates the surplus to a purchase that exists when the payment is credited. No comment describes moving it later. A person who makes a down payment on a sofa sees it moved to the groceries.
3. *"which needs eight bytes more."* It needs none. How much of the new offer purchases is already covered is `offer purchases of the cycle − offer_balance` when that is positive, and both fields are already in the OFFER slot. I ran the strict rule from those two fields and the existing LEDGER fields on 60,000 random streams. It never differed from a literal, payment-by-payment allocation.

**Worked.** Window cycle, no earlier statement, deferred interest at 24%. Sofa 60,000 on 5 February, 60,000 paid on the 8th, a standard purchase of 30,000 on the 12th.

| | Statement of 1 March, standard / offer | Then 3,000 paid on the 20th, March to August: interest to 1 October | Late fee |
|---|---|---|---|
| Draft | 0 / 30,000 | **3,373** | 3,000 |
| Money stays where it was credited | 30,000 / 0 | 2,985 | 2,500 |

Hand check of the draft's accrued interest: 60,000 × 3 + 30,000 × 37 + 27,000 × 31 + 24,000 × 30 + 21,000 × 31 + 18,000 × 30 + 15,000 × 31 + 12,000 × 13 = 4,659,000 cent-days = 3,063.

The cardholder thinks the sofa is paid, and it is not. If they pay what the statement says keeps purchases free, the draft charges 3,613 and a fee of 3,000. The strict rule charges nothing, although it asks for 30,000 in March where the draft asks for 2,500.

Over 4,000 random streams with an overpayment in the window and equal payments under both rules:

| Offer | Streams | Draft dearer | Draft cheaper | Largest extra cost |
|---|---|---|---|---|
| Promotional, 0% | 1,321 | 0 | 1,259 | 0 |
| Promotional, 6% | 1,323 | 0 | 1,287 | 0 |
| Deferred interest | 1,356 | **721** | 584 | **3,224** |

**Smallest change.** Recommend the strict rule: money put on a new purchase stays there, and a credit is used by the next debits as they post. State its true cost: no byte, but in this one case the split depends on the order of events. Condition (d) of I1 can then be judged only with the ingress, and `offer_balance` can no longer be worked out again from the table. If the draft keeps its rule, question 8 must say that it hurts deferred-interest holders, with the figures, and must drop the claim about bytes.

### F3. Nothing says whether the balance that joins at the end of an offer has a grace period

**Where.** Choice H "What becomes of the balance"; §4 "Settlement".

**What is wrong.** The offer balance was carried unpaid and joins a standard balance that may have its grace. Does the next cycle charge the joined money from its first day? The draft does not say. Its figures silently answer "no, it takes the standard balance's mark": I reproduce its table only on that reading.

| Case | As the draft's figures assume | If the joined balance has no grace |
|---|---|---|
| Choice A, five payments and the sixth on 5 September, 0% / deferred | 49 / 9,516 | 88 / 9,555 |
| Choice A, minimum each month, 6% / 0% / deferred | 5,532 / 2,021 / 17,339 | 5,562 / 2,051 / 17,534 |
| 120,000, minimums paid, the whole rest paid on 24 September: interest of the last cycle, 0% / deferred | 0 / 0 | 1,518 / 1,740 |

**Smallest change.** One sentence. I recommend the reading in the figures: the joined balance takes the standard balance's mark. It favours the cardholder and needs no extra mark. Make it a question of its own.

### F4. Membership of a purchase that posts without a confirmed approval is not fixed, and version 7 cannot supply what the draft asks for

**Where.** Choice B ("always the second and the amount of its clearing count"; "membership can be worked out again at any time"), and the need stated to clearing in parts.

**What is wrong.** In version 7, `clearing_amount` is the sum of all parts taken and `clearing_s` the second of the part taken last. Both change with every part.

**Worked.** Least amount 10,000, window 2 February to 1 March, no confirmed approval. A part of 6,000 posts on 20 February: below the least amount, so standard. A second part of 6,000 posts on 3 March. The slot now says 12,000 on 3 March. By the sum the purchase is an offer purchase, by the second it is outside the window, and the first 6,000 is already on a statement as standard. I2 would report a break or miss one.

No byte is unclaimed on APPROVAL: `36..40` has three claimants and `40..48` is held.

**Smallest change.** Settle membership once, at the first posting. Either take one of the four free bits of `APPROVAL.flags` (4 to 7), set by settlement, and drop the claim that nothing on APPROVAL is needed; or let every posting that carries `NO_APPROVAL` be standard, which needs nothing but takes the offer from a cardholder whose request was lost. I recommend the bit.

### F5. Interest accrued on returned goods is charged, and this is not put to Julian

**Where.** "From refunds" in "What the neighbours need": "a refund … lowers what must be paid, not what has accrued on it so far."

**What is wrong.** A choice that costs the cardholder money appears as a remark about a neighbour. It is in no question.

**Worked.** A sofa of 60,000 and a lamp of 5,000, both deferred, on 10 February. The sofa is returned on 10 July. One cent of the lamp is left on 1 September. The sofa alone has accrued 60,000 × 151 days = 9,060,000 cent-days = **5,957**, all of it charged, for goods the cardholder no longer has.

I found nothing in the sections I read that forbids or allows it. H1 already makes one cent dear; this makes it dear for a purchase that no longer exists.

**Smallest change.** A question of its own. I recommend giving it back: lower `accrued_sum` by the refunded amount times the days from the approval's `clearing_s` to the refund's day, never below 0. If that is judged too much for this version, state the loss under "What is given up", with the figure.

### F6. Interest charged at a close on an account in credit has no rule

**Where.** The split in §4 ends with the credit and does not mention interest posted afterwards. §5 has the edge, without an answer. I1(e) forbids the result.

**Worked.** Offer balance 50,000 at 6%, standard 0. 2,500 is paid on 20 March, and 60,000 on 28 March after grace is lost. At the close the standard balance is −12,500 and the offer is charged 203. Read literally the statement shows −12,500 / 203, which breaks I1(e). It also breaks the statement on which the payout of credit balances rests, "a credit exists only when the offer balance is 0".

**Smallest change.** "Interest posted at a close is set against a credit in the same step: that of the standard balance first, then that of the offer." The case gives −12,297 / 0.

### F7. After a missing TICK, the window of an offer can lie before the step that takes the offer in

**Where.** Record table: "overtaken by a purchase: no matter: the window lies behind the step that takes the offer in"; §4 "Settlement", where approvals come before the offer.

**Worked.** An offer is received on 1 March at 22:00, the account closes on the 1st, and the next TICK is on 3 March at 01:00. The step posts a purchase requested and cleared on 2 March as standard, because no offer is known yet. It then takes the offer in, with 1 March not yet closed, so the window begins on 2 March. By the offer's days that purchase belongs to it, and I2 breaks.

**Smallest change.** "The window begins with the first cycle whose first day lies after the day in which the step's window ends."

### F8. A refund that exceeds its balance: is the rest fixed or worked out again?

**Where.** Choice G: "goes to the standard balance first and then to the offer".

**Worked.** Statement 0 / 50,000, nothing paid. A refund of 10,000 comes for a standard purchase repaid long ago; it finds no standard balance and lowers the offer to 40,000. Then a standard purchase of 10,000 posts. If the refund is worked out afresh at each step, the account owes 0 / 50,000. If it stays where it was put, 10,000 / 40,000. The offer's test also differs: is 40,000 or 50,000 of its part left?

**Smallest change.** Say which. Under the strict rule of F2, it stays.

### F9. Question 9 must say what the choice is, and its missing source exists

**Where.** Choice E, question 9, and the bold sentence in §1 "No source that was read says how issuers apply the minimum payment itself".

**What it is.** Among orders by rate, lowest rate first is the choice **least favourable to the cardholder that 1026.53 allows**, because it leaves the dearest debt standing longest. The draft says "the dearer one" and rests the choice partly on giving a test something to see. Whoever judges it should read the first plainly, and the second is no reason a specialist will accept.

**It is a documented practice.** I read these agreements as text in the CFPB's public collection. All date from 2016 or 2017.

| Agreement | What it says of the minimum payment |
|---|---|
| Capital One, consumer cards (file of October 2017) | generally applies credits and payments up to the minimum first to the lowest rate, then to higher rates |
| Citi ThankYou Preferred (file of October 2016, changed December 2017) | may apply it first to interest charges, then to the lowest rate, then to higher ones |
| SunTrust Cash Rewards (revision 3/16) | may allocate it starting with the lowest rate |
| Comenity, Ann Taylor (rates of August 2017) | as it sees fit; lower-rate balances may be paid first, which may cost more interest |
| WebBank, Petal | any method it chooses; usually interest charges first, then balances |

The CFPB's page on minimum payments says the choice is generally the issuer's.

**A third option is missing.** *E3:* the minimum pays the last statement's standard interest and late fee first, then the lowest rate. Citi and Petal describe something close to it, and it needs no byte. On the draft's own F2 table: paying the standard part 2,823 instead of 2,868; one cent less than needed 1,558 instead of 2,562; the minimum 9,921 instead of 10,208.

**I agree with E1.** Its ground should be the agreements, with their age stated. It should say that for a deferred-interest offer E1 is hardly dearer than E2: with a sofa of 60,000, purchases of 20,000 a month and minimums paid, 21,471 against 21,430, because it also pays the offer down.

## 2. Other findings

- **O1. An invariant of interest stops being true.** "The existing balance invariants keep their form" overlooks VI3 of version 8 (a missed minimum implies lost grace). With 0 / 80,000 on the statement and nothing paid, the minimum is missed while the standard part, being 0, passes its test. VI2 needs the same care. A deferred-interest offer has no grace test at all. List both under "From interest".
- **O2. I1 is stated for payments only.** With a refund, `S`, `O` and the new debits must first be reduced by the old and new parts of each balance, and with a dispute by the disputed amount. Say so, or I1 reports false breaks.
- **O3. I2 cannot be judged for an approval posted partly before and partly after the offer's end,** because no slot keeps the amount of each part. Only a hostile stream produces it. Exempt it, or name the ingress as an input.
- **O4. A window that starts one cycle late passes every one-table invariant.** The OFFER slot does not keep when the offer was received, so I7 checks the days against each other and not against the record. Name the ingress, or keep the second in four of the six free bytes.
- **O5. The scope sentence for 1026.55 is missing.** What the area exercises is 1026.53(a) and (b)(1)(i), 1026.54 for each balance, 1026.55(a) with the exception (b)(1), and 1026.7(b)(14). It exercises nothing else of 1026.55. Comment 55(c)(1)-2 says protected balances do not arise in an account's first year.
- **O6. Choice A leaves out a lawful option.** A *lower* rate for new purchases, without an end, is allowed in the first year (comment 55(b)-3) and also gives two balances. A4 as described is only an increase. A1 and A2 remain the better choice because they end; name the option and reject it.
- **O7. A useful source is missing for choice F.** The CFPB's 2017 report says, in its section on grace periods and balance transfers, that deferred-interest promotions generally do not cost an account its grace period on purchases. Comenity's agreement describes grace for each credit plan, and Citi's describes the opposite (the whole balance, transfers included).
- **O8. The statement of a deferred-interest balance.** Comment 7(b)-1.ii and .iii: until it is charged, the deferred balance must stay out of the "Balance Subject to Interest Rate" and carry another name. The draft separates the accrued interest but not the balance.
- **O9. The grade of the bulletin.** The draft says "opened and read"; the author's report says the last page was not read. I read all five pages, and the claim stands.
- **O10. Widths.** State that `accrued_sum` can run over 48 cycles. The most it can hold is 6.6 × 10^12 × 1,488 days = 9.7 × 10^15, which fits. Its product with the rate does not fit 64 bits, so the two-step division of interest is needed here too.
- **O11. The minimum after the cliff should be announced.** The statements of the last two cycles should say that any remainder brings the accrued interest into the next minimum.

## 3. The hard places

**Is a split fixed at the last statement allowed?** Yes. Comment 53-2 names the day the preceding cycle ends as one of the permitted days. The two billing cycles before the end are also counted rightly: the offer ends with its cycle, after the due day, so comment 53(b)-2 gives exactly the last two. The one departure is the surplus (F2). The day-of-crediting reading is another permitted choice and is sometimes kinder, as the draft says.

Statement 20,000 standard / 50,000 offer and minimum 2,500, unless the row says otherwise. Results are what is owed, standard / offer.

| # | Events since the cut | Draft | Literal, last statement | Literal, day of crediting |
|---|---|---|---|---|
| 1 | paid 1,000, then 21,500 | 0 / 47,500 | the same | the same |
| 2 | paid 2,500; standard purchase 10,000; paid 20,000 | 10,000 / 47,500 | the same | the same |
| 3 | no offer balance on the statement: offer purchase 50,000; paid 22,500 | 0 / 47,500 | the same | the same |
| 4 | paid 80,000; standard purchase 10,000 | 0 / 0 | the same | the same |
| 5 | standard purchase 10,000; paid 27,500 | 10,000 / 42,500 | the same | 5,000 / 47,500 |
| 6 | offer purchase 8,000; paid 75,000; standard purchase 10,000 | 5,000 / 8,000 | **10,000 / 3,000** | 10,000 / 3,000 |
| 7 | no statement yet: offer 60,000; paid 60,000; standard 30,000 | 0 / 30,000 | **30,000 / 0** | 30,000 / 0 |
| 8 | last two cycles: standard purchase 30,000; paid 22,500 | 50,000 / 27,500 | the same | the same |
| 9 | payment 5 of 22,500 credited, then payment 4 of 3,000 out of turn | 0 / 44,500 | the same | the same |
| 10 | no statement yet: offer 60,000; paid 10,000 three days before the cut | 0 / 50,000, and the new statement still asks for its minimum | the same | the same |

In row 9, payment 4 credited after the cut counts in the next cycle, with its first cents to the offer. Rows 6 and 7 are the only ones where the draft leaves its own source, and with deferred interest they cost the cardholder money (F2).

**Question 15 on a small account.** A deferred purchase of 30,000 on 10 February, minimums of 2,500 paid from March to August. 15,000 is left and 4,807,500 cent-days have accrued = 3,161.

| | Balance of 1 September | Next minimum | After paying 2,500 again |
|---|---|---|---|
| Accrued interest in the minimum | 18,161 | 3,342 | past due, late fee 3,000 |
| Left out | 18,161 | 2,500 | neither |

The amount can be foreseen: every statement shows the accrued interest and the last day (1026.7(b)(14)). That the *minimum* jumps cannot, unless a statement says so (O11). I found no regulation that limits the size of the minimum here. Comment 53-1 leaves it to the issuer, 1026.55(c)(2) protects only balances under (b)(3), and 1026.52(b)(2)(i)(A) ties the late fee to the minimum, so a higher minimum also raises the fee's cap. Practice is divided: Citi's formula contains billed interest in full, while Comenity adds the accrued interest to the regular balance and asks for 5% of it.

**Expiry inside a cycle** does not arise, because an offer ends with a cycle. That is the right choice, and comment 55(b)-2.iii supports it.

**Grace for each balance** is compatible with 1026.54. Comment 54(a)(1)-1 allows a grace period limited to types of transactions, and comment 54(a)(1)-6.ii works a case with two balances in this way. The bulletin describes the other practice as permitted and objects to failing to disclose it.

**The first year.** The draft reads 1026.55(b)(3)(iii) correctly. "This exception does not permit" an increase "during the first year after the account is opened" limits that exception only, so the end of an offer under (b)(1) is lawful in the first year. Comment 55(b)-3.i.A is that case.

**I1.** I rebuilt it from the draft's sentences. On 47,616 small cases, and on 20,000 cases with large and boundary amounts, it admitted only the draft's split. I could not find a wrong allocation of payments at a barrier that it misses. It does not see a split that was wrong earlier in the cycle and has since been corrected (only I5 does), the window start (O4), or the cases of O2 and F6. Under the strict rule of F2, condition (d) weakens as described there.

**Restart.** Two balances need, from the table: both sums, both grace marks, `accrued_sum`, the offer's days and state, and an offer received but not taken in. The draft names them. Under F2's strict rule `offer_balance` joins the list.

**Zero, maximum, last day.** At a standard rate of 0 every offer is refused, which is right. An offer whose end lies beyond the run never charges its accrued interest; the draft says so.

## 4. The draft's own tables

Recomputed with my own model and equal to the printed figures: choice A (all rows, on the reading of F3), the 4,577 of choice B, choice D, choices E and F (all 24 figures), choice G interest (all eight), the one-cent and unpaid rows of H1, the four next minimums, the split table, the full cycle of §4, and the case for the turn. The refund and dispute splits and example 53-5.v I checked by hand. The H2 column was not recomputed.

## 5. Sources

Read as text by me: 1026.53, .54, .55, .59 and the comments to 53, 54, 55(a), 55(b), 55(b)(1), 55(c); the parts of 1026.7(b), 1026.9 and 1026.16 that the draft uses, with comments 7(b)-1 and 7(b)(4) to (8); the 2014 bulletin, whole; the 2017 report's passages on allocation, grace and deferred interest.

| Claim | Finding |
|---|---|
| 53(a), (b)(1); comments 53-1 to -5, 53(b)-2, -3 | says it. The surplus moving afterwards: silent, as the draft admits |
| 54(a)(1)-1, -3; deferred interest is no grace period (-2.i) | says it; the draft does not cite -2.i and should |
| 55(b)(1), (b)(3)(iii), (b)(4); comments 55(b)-2.iii, -3, -5, 55(b)(1)-2, -3 | says it. Six cycles after the window is stricter than (b)(1) needs for an offer on a period's purchases, and right for one on a single purchase |
| 55(b)-4, date of a purchase with an estimated hold | says otherwise than the house rule; the draft admits it |
| 7(b)(14); 7(b)(4)-4; 16(h)(2) | says it |
| 9(c)(2)(v)(B), 9(g), 59 | says it |
| Bulletin 2014-02 | says it; grade to correct (O9) |
| Report of 2017 | says it; O7 is missing |
| "No source says how issuers apply the minimum" | true of what the author read; F9 has sources |

SHA-256: Citi `a422c24a…`, Capital One `e5476405…`, SunTrust `1c478009…`, Ann Taylor `ce9e18fc…`, Petal `26b9aeb1…`, all under `https://files.consumerfinance.gov/a/assets/credit-card-agreements/pdf/`.

## 6. What changes with version 8's interest text

Read: the committed models and examples on `cc/v8-text` (`ee68cff0`), and the design page, which lay uncommitted in that worktree and may still change.

- Holds: the daily balance, grace by the due day, truncation, 1% plus interest, interest on interest.
- Version 8 subtracts from a day's balance what the step itself added ("fresh"). This area needs that amount for each balance, and no slot keeps it.
- VI2 and VI3 do not carry over (O1). `NO_GRACE` speaks of the standard balance only.
- Version 8 recounts its sum from the ingress at every barrier, so I5 can extend VI5.
- Version 8 shows no interest-free date at a rate of 0 or with nothing owed. The draft must say what a statement with only an offer balance shows.

## 7. The questions

| # | View |
|---|---|
| 1 | Agree. |
| 2 | Agree. It is the best part of the area. Add the effect of F1 to what it rests on. |
| 3 | Agree. |
| 4 | Agree. Likely objection: real store cards run several offers at once. |
| 5 | Agree. |
| 6 | Agree. Likely objection: comment 55(b)-4. A purchase estimated the evening before the window, whose amount arrives inside it, is dated inside by the comment and refused by the house. Say so in the question. |
| 7 | Agree. |
| 8 | **Disagree** (F2). The stated cost of reversing is wrong. |
| 9 | Agree, on other grounds (F9). |
| 10 | Agree. Cite O7. |
| 11 | Agree. |
| 12 | Agree, with F5 and F8. Capital One's agreement treats credits like payments up to the minimum, so G4 is not idle. |
| 13 | Agree. |
| 14 | Agree. |
| 15 | Agree, with O11. "No source was read" can be replaced by the two agreements. |
| 16 | Agree. |

**Missing:** the grace of the joined balance (F3); accrued interest on returned goods (F5); whether purchases may lose their grace in the last two cycles because the regulation sends the money to the offer (F1); how a purchase without a confirmed approval is placed (F4).

## 8. Room, engine, worth, form

- **Room.** Correct against the tree and `INVENTORY.md`: 13 slots, 832,000 bytes for 1,000 accounts. The 50 and 42 bytes fit beside the network's zone with eight-byte fields aligned, and six bytes of OFFER stay free. One of those fields must lie in `40..48`, inside `card.limit`'s mask; that operator writes AUTH slots only, so it is safe, but say it. Five other drafts also count on the next free record kinds. F4 adds one bit.
- **Engine.** No change is needed; I checked the code on `cc/v5`. The pipeline hands each operator the slot named by `domain_id` whatever its kind, the TICK handler may write any byte, and the slot count is a number up to 2^32. The kinds of slot live in the card year's own code.
- **Mid-year change.** None, rightly.
- **Worth.** New: money on the wrong balance with a right total, a sum that lives for eight months without showing, and a one-cent cliff. No earlier version shows these.
- **Form.** Reads cold. It names "Version 15"; "a later version" would claim less.

## 9. Not verified

- Current cardholder agreements. The five are from 2016 and 2017. To fetch by hand: a current agreement of a large issuer and of a store-card issuer.
- The H2 column, the generator's numbers, and every claim about the disputes text.
- The comments to 1026.9, and those to 1026.55(b)(2) and (b)(5) to (7), on which nothing rests; of 1026.9 itself I read only the passages the draft uses.
- The author's report was read before the outside sources, though after the draft.
- My models are Python scratch, not kept in a repository: `/tmp/claude-1000/s/932045526554/scratchpad/rev-sr-zcmj/`.
