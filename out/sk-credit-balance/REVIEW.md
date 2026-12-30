# Paying out a credit balance, and taking back a refund: review of the decision draft

**ACCEPT-WITH-CHANGES**

30 December 2026. Read: `decisions/credit-balance.md` on `cc/sk-credit-balance` at `3dbadb09`. The reviewer did not write it. The draft was read before its report. Nothing was built; a few lines of Python checked dates and tables.

The structure is sound and may be kept: a numbered slot for each payout, the amount as it stands on the payout day, six statements in a row for "six months", a take-back addressed to the refund's own slot. The six-statement rule was attacked hardest and holds: it never pays later than the regulation asks, except when TICKs are missing. The one-flag-bit idea does fail. No change to the engine is needed.

Six things must be closed before a rules text is written. Two of them (2 and 3) let a hostile stream take money out of the issuer far beyond any credit limit, under the recommended answers to questions 14 and 3. Two (5 and 6) can hurt an honest cardholder.

Amounts are in cents. "Tree" means the rules of versions 1 to 5.

## 1. Must be closed before a text is written

### 1.1 The day a request was received stands nowhere, and "received" has two meanings

**Where.** Choice C (`R` is "the day in which the request's window ends"), the PAYOUT slot table, choice F's third condition, R3, and the invariant "a request has ended exactly when the day `R + N` is closed".

**What is wrong.**
- *Request.* The slot stores only `request_s`, the second in the record's own stamp. The day in which its window ended is known to the step that ends the window and to no later one. Five days later settlement cannot know `R`. The table cannot be checked against the invariant either.
- *Take-back.* It is in time when "received no later than the day after `credited_day`", and the REFUND slot keeps "the second of receipt". That reads as the record's own stamp. `credited_day` is a window day.

**How I know.** Tree §2.2: a leg's timestamp "is recorded and never compared with another record's". Tree §6.5: a payment's own timestamp "decides nothing"; it counts from the day its window ends.

**What goes wrong.** Refund of 30,000 credited 6 March. A take-back stands in the stream on 20 June, stamped 7 March. By the stamp it is accepted 105 days late and the cardholder owes 30,000. By the window it is refused. A request stamped 31 December that stands in March is paid at the turn of the year by the stamp, in March by the window. Two models written from this draft would differ.

**Smallest change.** Say that the window day decides everywhere, for the request, the take-back and R3. The step that ends the request's window writes a state "waiting" and the day into the PAYOUT slot. `state` and `day` are then written twice, not "once".

### 1.2 H1 with "the issuer always agrees" is a cash machine

**Where.** Choice H (H1), choice F ("the issuer agrees whenever the three conditions hold"), questions 11 and 14.

**The case.** Credit limit 100,000. The cardholder, working with a merchant, sends a request on 1 March (`R + N` = 6 March). The merchant refunds 5,000,000 on 6 March.

| | Balance | In the cardholder's hands | Merchant |
|---|---|---|---|
| 6 March, refund credited | −5,000,000 | 0 | −5,000,000 |
| step closing 6 March, payout | 0 | 5,000,000 | −5,000,000 |
| 7 March, take-back, in time, whole, "duplicate" | **5,000,000 owed** | 5,000,000 | 0 |

The issuer has lent 50 times the limit to someone who can walk away. Nothing bounds it but the largest amount of one record, and there are several request places. The draft calls the crossing "narrow". It is narrow by accident and easy on purpose.

**What the draft leaves out.** Rule 2.11.1 makes the issuer's agreement a condition, so an issuer may refuse. Rule 2.13.2 lets an issuer put a temporary hold on refund funds where circumstances warrant and the law allows. The draft rejects H3 because "the regulation does not provide for" paying less and never mentions that rule.

**Smallest change.** Take H2: a take-back is refused when a payout has been made since the refund was credited. It is one more condition, it needs no byte, it keeps the regulation's amount, and it uses the right the manual gives the issuer. Its cost is that an honest merchant is out of the money in this one crossing and has to settle it outside the network, as for a take-back that is a day late. H3 is the second choice; it leaves the last day's refunds out of the payout. If H1 is kept, question 14 must show the table above.

### 1.3 O1 lets an account end far over its limit, and the draft's example hides how far

**Where.** Choice C, "Open holds", and question 3.

The draft says the account goes over "by at most the credit that was paid out". That is true and is no bound: a credit can be any size, and it raises the open-to-buy while it stands.

| Limit 100,000 | Credit | Open holds | O1 pays, then owes | O2 pays, then owes | O3 pays, then owes |
|---|---|---|---|---|---|
| draft's last row | 50,000 | 140,000 | 50,000, 140,000 | 0, 90,000 | 10,000, 100,000 |
| same, larger | 5,000,000 | 5,000,000 | **5,000,000, 5,000,000** | 0, 0 | 100,000, 100,000 |

Pay in 5,000,000, ask for it back, buy for 5,000,000 on the fifth day, receive the 5,000,000, and let the purchases clear a day later. The five days of waiting give time for exactly this.

**The source.** The draft says the regulation speaks of debits "and a hold is neither". Comment 11(a)-2 says "intervening *purchases* or other debits to the consumer's account", also those on no statement yet. Whether an approved purchase that has not cleared is an "intervening purchase" is open, not settled against the issuer.

**Smallest change.** Recommend O3 for asked payouts: pay as long as the open-to-buy stays at 0 or above. What is held back stays the cardholder's and can be asked for again. If O1 is kept, question 3 must show the second row. For aged payouts O3 needs one more rule: a payout that leaves a rest is followed by another close with six credits behind it, and place `floor(c / k)` is then taken. Either aged payouts have one place for each cycle, or they stay with O1 and the draft says that the hole is open there.

### 1.4 Four requests use up the year, and forged ones do harm

**Where.** Choice B ("A forged request can therefore only send cardholders their own money"), question 8, "What is given up".

A place is used by every accepted request, also one that ends with nothing to pay. With `Q = 4`: four requests arrive in January for an account that owes money. All end. On 10 May the account is in credit by 50,000 and the cardholder asks. The fifth request is a dead letter. The aged payout comes at the sixth close, between 10 October and 9 November depending on the closing day. The regulation asks for seven business days.

So the quoted sentence is false: a forged request can take away the right to a payout on request. An honest cardholder who asks five times in a year meets the same. The outcome table shows the dead letter, but "What is given up" does not list it, and no question asks about it. The review of the refunds draft closed the same fault there (the 65th refund).

**Smallest change.** State the departure from 1026.11(a)(2) under "What is given up". Correct the sentence on forged requests. Add the question "may an account run out of requests?". Consider refusing a new request while one waits, or freeing a place that ended with nothing to pay; the second needs a rule for repeats.

### 1.5 A take-back can mark a cardholder past due who had paid all that was left

**Where.** Choice G, R3, question 12.

In every row of the draft's table that ends in a fee, nothing was paid. This row is missing:

> Statement 10,000, minimum 2,500, due 24 March. A refund of 8,000 (old part) is credited on 22 March: 2,000 is left, and 2,000 is required. The cardholder pays 2,000 the same day. The take-back is received on 23 March.

Before the take-back both tests pass. After it R3 asks for 2,500 again: 2,000 is too little, so a fee of 2,500, a past-due mark, and grace is lost. The cardholder owed nothing more on that statement for a day, and has one day to notice. No message tells them, and the draft does not list that under "What is given up". In R3's favour: someone who pays the printed minimum is always safe.

The argument for R3 over R2 is that R2 gives a month without a minimum for a one-day mistake. R3 gives the same month in T3, and every rule gives it in T4.

**Smallest change.** Add the row and put it to Julian. My recommendation is to split the two tests. The relief **stays** for the minimum, the fee and the mark. It **goes** for the full-balance test, by R3. Then a merchant's mistake never marks anyone, and money that is owed still bears interest. T1 and T2 become "no fee, grace lost". This also makes questions 12 and 13 one choice each; both now bundle fee and interest.

### 1.6 A take-back that comes first cancels an honest refund months later

**Where.** Choice F, "A take-back before its refund".

The time condition has an upper end only. A take-back for refund place 7 over 30,000, sent on 2 February by mistake, waits. The real refund 7 over 30,000 comes on 20 May, is credited and taken back in one step, and the cardholder has lost it. The manual corrects a refund that *has been* presented (2.13).

**Smallest change.** A take-back whose refund has not arrived when its own window ends is refused and marked, and the refund is credited when it comes. It needs no byte. The cost is an exchange of the two across a window, which then costs the merchant.

## 2. Other findings

1. **REFUND bytes are claimed twice.** The kinds-of-authorization draft wants `20..28`, `60..64`, a `legs` bit and `state` values (`INVENTORY.md` conflict 2). This draft needs far less than it asks for. With window days, a take-back that is accepted falls on `credited_day` or the day after, so **one bit** replaces the four bytes at `60`. The second of receipt decides nothing and can go. What remains is the reason, the amount (`28..32` is free and in the issuer's zone), the cycle at `51` and two bits. The coordinator should settle this with the other draft before either text.
2. **A colluding merchant gives free credit for ever.** Statement 100,000. Each month a refund of 100,000 is credited on the due day and taken back the next day (T4). No minimum, no fee, no interest, every month, at the merchant's cost of one day. R1, R2 and R3 all allow it. The refunds draft states a similar hole (its W8); this one should too.
3. **Interest is asked for something its text does not give.** The draft says the days on which the refund stood "are not counted again". The provisional interest text charges, when grace is lost, the unpaid part for *every* day from the cut to the due day. T1 at 24%, cut on 1 March: 24 × 100,000 = 2,400,000 cent-days, 1,578 cents. Without the one day on which nothing was owed: 2,300,000, 1,512 cents. The need has to name this place and the subtraction.
4. **An underpaid payout passes the invariant.** "The account owes at most what that step charged after it" catches a payout that is too large. One that is too small leaves a credit and passes. It should say "owes exactly". With O3 or H3 the invariant needs their terms as well.
5. **`N = 7` is at or over the edge.** The step that closes `R + 7` stands at 00:00 of `R + 8`, and money can be sent only after the commit. Allow `0 ..= 6`. The default of 5 is safe (section 3, case 1).
6. **The payment instruction needs the run's tag.** Slot numbers are unique in one run. A second year has the same ones, and "pay each slot number once" would then suppress its payouts. The number must be `RUN_TAG` and slot.
7. **Returned payments are not mentioned.** The world has none today; they are listed as a candidate version (`OWNERS.md`, item 221). A payout of a credit that came from a payment which then bounces is the classic loss in this area. U.S. Bank's page, which the draft cites, says that a credit caused by a payment may need more research, with an answer in 10 to 14 business days. The draft leaves that out. It belongs under the needs of the neighbours.
8. **"It is reversed whole" is not all the manual says.** Rule 2.13 speaks of a reversal for the purchase amount *or an adjustment for less*. Rule 2.11.1 ties adjustments to the single message system. "Whole only" is a fair reading for dual message and should say that. The manual's day zero is the day of presentment; the draft's is `credited_day`, a house choice that question 10 does not own up to.
9. **The restricted flag-bit idea fails too.** The draft says it would work if payouts happened only at a close and always down to 0. It would not. Previous −10,000, a payment of 2,000 is lost, the close pays 10,000: new balance 0, bit set, difference 12,000. Both checks pass.
10. **Pending at the end.** A request whose `R + N` lies after the last day waits for ever in the final table. The draft lists the case for testing and never states the outcome.
11. **Finding the work.** The card year's own index of addressed slots covers approvals only (`engine-design.md` §4.1). Received take-backs must be noted there, and waiting requests need a look at every request place on each closed day. This is work for the card year's engine leaf, not for the engine. The draft should name it as a need, as the refunds draft does.
12. **Two duplicates, the first taken back.** A purchase of 10,000 of this cycle is refunded twice: A is all new, B all old. If A is taken back, B stays "old" and lowers the last statement by 10,000. This favours the cardholder and is small; one sentence is enough.
13. **Small.** The set `year` has 12 cycles, so the default is 6 slots and 384 bytes, not the 7 of the example with 13. Record kinds: kinds of authorization also counts on the next free one. The place of PAYOUT slots in the id plan is open, as for every new kind.

## 3. The hard places, one by one

**1. Six statements.** *Does it ever pay later than asked? No.* A credit that stands without a break for more than six months is in credit at every close within them, and the sixth close is never after the sixth month. I recomputed it for every start day of 2025 to 2031 and closing days 1 to 28: 151 to 184 days, none after six calendar months. The step after the close is never later than the first day after them. For 2028 the author's figures are right (152 to 184; `k = 7` gives 182 to 215; `k = 5` gives 121 to 153). 60,000 random accounts gave 19,104 payouts and no day in credit beyond six months.

| Case | Outcome | Against the regulation |
|---|---|---|
| 190 days in credit, exactly 0 on one closing day | count starts again | no part "remained" through that day, so no duty |
| credit changes size | whole credit paid | early for the newer part; comment 11(a)-1 allows it |
| in debit for one day between two closes | not seen, paid early | allowed |
| missing TICKs | paid by the next step | late when the gap runs past the sixth month. The draft says so for asked payouts only |

**2. Five calendar days.** Seven business days are never fewer than seven calendar days, so a count in calendar days is safe. A business day is a day on which the offices are open to the public for substantially all business (1026.2(a)(6)). This world has no offices, so the strictest reading is that every day is one, and the limit is seven days. Received 3 March, paid by the step at 00:00 of 9 March: six days. Not in credit on the day: ends, stated. Repeated: no effect, stated. Forged: 1.4. Never in credit: ends, but costs a place.

**3. A kill between deciding and recording.** There is no such gap inside the program. The slot and the balance are written by one handler call, and a commit takes the whole table.

| Attack | Result |
|---|---|
| Killed after the step, before the commit | the step runs again on the same file and decides the same |
| Newest image damaged, older one restored | the same payout again, same slot, same amount; the payer knows the number |
| Payer misses an image | the slot is in every later one |
| A late clearing after the payout | posts as a debt (P5); the paid slot does not move |
| Payer acts before the commit | excluded by the rule "only from a committed image" |
| Another run with the same slot numbers | **breaks it** (finding 6) |

**4. Taking back.** T1 to T6 are right. Findings 1.2, 1.5, 1.6, and 2 and 3 of section 2. Across a cycle close nothing goes wrong against the cardholder: a refund credited on the closing day lowers the new statement, the take-back a day later stands on the next one, and nothing is asked for it until that is due.

**5. One flag bit.** Confirmed that it fails, by X5 and by finding 9.

**6. Room and engine.** Checked in the code. The engine knows no slot kinds; `SlotKind` is the card year's (`gym/card-year/src/wire/plan.rs`). The pipeline takes a `slot_count` up to 2^32 (`crates/nanocrick-core/src/pipeline/mod.rs:636`), a tick handler "may read and write any slot byte" (`:352`), and a restore compares `slot_count` and profile only (`savepoint.rs:870`). `on_tick` returns nothing, so A4 would indeed need an engine change. A new slot kind therefore needs nothing of the engine, here or in the entry-limits draft. The two only have to agree on the order of the blocks.

**7. Where the money goes.** Nothing outside the issuer's books sees a payout, and nothing in the proof plays the payer. The two payer rules are never exercised, so "paid once" is shown only as "the table is the same at every barrier". See Worth.

## 4. Cases worked

| # | Case | Arithmetic | Result |
|---|---|---|---|
| 1 | Request 3 March, `N = 5` | step at 00:00 of 9 March | in time |
| 2 | Refund 5,000,000, payout, take-back | −5,000,000; 0; +5,000,000 | **limit bypassed** (1.2) |
| 3 | Credit and holds 5,000,000, limit 100,000 | paid 5,000,000, then +5,000,000 | **limit bypassed** (1.3) |
| 4 | Four idle requests, then a real one | place 5 does not exist | **not honoured** (1.4) |
| 5 | Statement 10,000, refund 8,000, paid 2,000, take-back | required 2,000, then 2,500 | **fee 2,500, past due** (1.5) |
| 6 | Take-back in February, refund in May | +30,000 and −30,000 in one step | **honest refund lost** (1.6) |
| 7 | Take-back stamped 7 March, standing on 20 June | stamp: taken; window: refused | **two answers** (1.1) |
| 8 | Refund on due day, taken back next day, monthly | nothing required, 100,000 owed | **free credit** |
| 9 | Interest in T1 | 1,578 against 1,512 | **66 cents too much** unless subtracted |
| 10 | Statement 100,000 paid in full, refund 100,000, payout, take-back | 0; −100,000; 0; 100,000 | payments 100,000 cover both tests; no fee |
| 11 | Request and aged payout in one step | asked first, credit 0, statement 0 | no double payment |
| 12 | Interest of 50 posted at a close, credit 100, aged | 100 − 50 = 50 paid | statement 0 |
| 13 | Request on 28 December, `N = 5` | due 2 January, after the range | waits for ever (finding 10) |
| 14 | Credit of 1 | pays 1 | as stated |

**The draft's own tables.** X1 to X6, P1 to P5, O1 to O3, S1 to S6, L1 to L4, T1 to T6 and K1 to K4 are arithmetically right as printed (T and the open-hold rows by script, the rest by hand). The claim that a payout never makes a test fail is right: a balance below 0 means that payments and old parts already exceed the statement.

## 5. Sources

| Draft says | Finding |
|---|---|
| 1026.11(a): above $1, seven business days, more than six months, no tracing beyond address and telephone | **says it** |
| Comment 11(a)-1: may pay earlier | **says it**. It adds that after a failed early effort the issuer need not try again |
| Comment 11(a)-2: the amount at the time it must be paid, less later debits | **says it**, with the word "purchases", which question 3 leaves out (1.3) |
| Comments 11(a)(2)-1, 11(a)(3)-1, -2 | **says it** |
| 15 U.S.C. 1666d | **says it**: "upon request", with no form and no number of days. Read at govinfo, edition of 2024 |
| 1026.5(b)(2)(i); comments 7(b)(1)-1, 7(b)(10)-1 | **says it** |
| 1026.2(a)(6) | **says it**; "open to the public" is left out |
| 1026.25(a), comment 25(a)-1 | **says it** |
| Rules 2.11.1, 2.13: clerical error, agreement, one day, day zero | **says it**; "whole" is incomplete (finding 8) |
| Rule 2.13.2 | **not used**, and it bears on question 14 (1.2) |
| Rules 3.14, 3.14.1; "nothing on credit balances" | **right**: silent on taking back; a search for "credit balance" and "overpay" finds nothing |
| 1026.12(e) | cited only through the refunds draft; silent on taking a refund back |
| U.S. Bank page | figures confirmed. Leaves out the research on payments (finding 7), and that a banker verifies the caller's details, which bears on question 8 |
| CFPB page | **says it** |
| "No source read says what an open hold does" | **right** as a direct statement |

The grades are honest. No value rests on a source that does not carry it, apart from the reading of comment 11(a)-2 in question 3.

## 6. The questions

| # | One choice? | My view | Remark |
|---|---|---|---|
| 1 | yes | **yes** | cost of reversing is right |
| 2 | yes | **yes** | best supported of all |
| 3 | yes | **no: O3** | as asked, it hides the size of the exposure (1.3) |
| 4 | yes | **yes** | limit the range to 6 |
| 5 | yes | **yes** | "never later" holds; add "unless TICKs are missing" |
| 6 | yes | **yes** | |
| 7 | yes | **yes** | a specialist will say nobody mails a cent; harmless |
| 8 | yes | **yes**, with the harm of 1.4 stated | the one bank page read verifies the caller |
| 9 | yes | **yes** | say that it uses up a place |
| 10 | no: whether, whole, how long | **yes** to each | say that day zero is a house choice |
| 11 | yes | **no**: not when a payout came between | 1.2 |
| 12 | no: fee and interest | fee **no**, interest **yes** | 1.5 |
| 13 | no: fee and interest | **yes** to both | falls away for the fee if 12 is split |
| 14 | yes | **no: H2** | 1.2. "Reversing later: cheap" is right |
| 15 | no: returned checks and tracing | **yes**, as a gap | |

**Choices made silently that need a question:** an account can run out of requests (1.4); a take-back may come before its refund (1.6); only the first take-back is judged, so a merchant's typing error cannot be corrected; the cardholder gets no notice of a take-back.

**For the specialist first:** 14 with 11, then 3, then 12.

## 7. Worth

The regulation asks for both payouts, so the area is worth having whatever the proof gains. For the proof it brings little that is new:

| Failure | Already shown by |
|---|---|
| something that waits for days over a restart | expiry of a hold (4) |
| a rule that looks back over months | the late fee's repeat amount (3) |
| a repeated message with a slot of its own | refunds (9) |
| **a lookback that its own action resets**, and a message that undoes an earlier one's effect on a test | new here |

One cheap addition would make "paid once" more than a sentence: a check that plays the payer. It reads the paid slots of every committed image before and after each kill and demands that no tag and slot ever appears with two amounts or disappears.

The take-back is asked for by no regulation. It is the more dangerous half: four of the six findings of section 1 concern it. It can be landed apart, as the draft says, or dropped with a stated omission, in which case a duplicate refund stays with the cardholder as in version 9. I would land the payout first.

## 8. Room, fit and form

- No response code, no STATEMENT, LEDGER, AUTH, APPROVAL or WORLD byte: consistent with `INVENTORY.md`. REFUND bytes: finding 1 of section 2.
- No change into this version in mid-year: right, `slot_count` changes.
- What refunds settled is not reopened silently. Taking a refund back replaces that draft's "not at all", openly. The rule for old and new parts is kept.
- It reads cold, mentions no session or ruling, and claims nothing as taken. "Version 14 as planned" is worded safely. In choice D the table names readings only by letter; a short name beside each would help.

## 9. What was not verified

- U.S. Bank's page was read through a summarising tool. The Nationwide agreement was not opened.
- The network's chargeback guide, state law and unclaimed-property law were not looked at.
- The interest text used is the provisional one; version 8 is being rewritten and may state the lost-grace charge differently.
- The free bytes come from drafts and from `INVENTORY.md`, which was not checked against each branch.
- "225 of 1,000 accounts" and "account 75 for 186 days" stand in the tree and were not rerun. That 186 days from 19 April 2028 hold at least six closes for every closing day was checked.
- The author's 200,000 random accounts were not repeated; the claim was checked by argument.
- The proposals of section 1 (O3, H2, the split of the two tests, the refusal of an early take-back) were worked on the cases shown here and in no model.
- Rust was read, not run.
