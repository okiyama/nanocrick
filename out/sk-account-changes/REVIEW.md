# An account that changes during the year: review of the decision draft

**Verdict: ACCEPT-WITH-CHANGES**

30 December 2026. Read: `decisions/account-changes.md` on `cc/sk-account-changes` at `17d2b897`, cold, and the author's report afterwards. The reviewer did not write it.

- **First version (accounts that open during the year): a rules text may be written now.** I found no wrong case in it.
- **Second version (changes by a numbered message): not before findings 1 to 7 are closed.** The mechanism is sound: a place for each change, and the highest number wins. The moved cycle day is not finished, and my recommendation is to leave it out and say so (finding 1). That closes findings 2 to 4 at once and removes the draft's least certain question.
- **Suspension and rates: leaving both out is right.** The reason given for rates is wrong and has to be rewritten (finding 5).

A payments specialist should see first: finding 1 (is a moved cycle day worth it), finding 4 (a move can cost a cardholder interest) and finding 7 (a lowered limit can block the payout of the cardholder's own money).

---

## A. Must be closed before a text is written

### 1. The cycle day costs every other area more than it proves. Recommendation: a stated omission

*Place:* choices A and F, questions 10 to 12, §4.3.

**What it costs.** This version lands after interest, refunds, disputes, credit balance and the second rate. Each of those is written for cycles that run from one day of the month to the same day. A cycle day that can move changes accepted text, invariants and examples in all of these:

| Area | What must change | In the draft's list? |
|---|---|---|
| Interest | the proof that a sum fits its field; interest itself, which rises for some cardholders (finding 4) | the first, with a wrong number; the second is denied |
| Credit balance | the payout after six months. It rests on "D1 is never late". With one move that is false | yes |
| Second rate | an offer's length, and the days its slot stores from the cycle day at the time of the offer | the length only |
| Disputes | the stored last day, and the invariant that judges it (DV4) | the day only |
| Request limit, and the points of the entry limits | both start again at the cycle close, so a used-up limit can lock a cardholder out for 61 days instead of 31 | **no** |
| Statement completeness | the period a statement covers, year-to-date totals over a year with fewer statements, repayment estimates that assume a month | **no** |
| Base rules | V6; §6.6, "an account's next cycle day comes at least five days after its due day" (it can now be one day); §6.4, "an account's due day of the month is never its cycle day" | V6 only |
| The generator's payers | they plan by the due day of the month | said to need nothing; not shown |

The late fee and its cap, the chargeback deadlines (counted in days) and the refunds' "posted in the current cycle" (an index, not a date) need nothing. I checked each.

**What it brings.** The draft names two failures. "A received message can rightly wait for weeks" is not new: a payout request, a dispute and a fee correction all wait across restarts by then. "A decision about a day moves all later deadlines" is new. It is one failure, and it brings the two house rules the author is least sure of (questions 11 and 12). No published rule asks for it: comment 7(b)(11)-7 says an issuer *may* move a due day.

**Smallest change.** Recommend "no" in question 10, with this reason. Drop choice F, questions 11 and 12, the slot fields `cycle` and `day`, and the §4.3 entries that follow from them. State in one sentence: "An account keeps its cycle day for the whole run. An issuer may move it (comment 7(b)(11)-7) and need not."

**The other side.** Julian asked for the final version to cover everything set aside, and item 96 names the cycle day. If he wants it, the draft's bridge is the right family (section C), and findings 2, 3 and 4 have to be closed as well as the table above.

### 2. The moved cycle is longer than the draft says: up to 61 days, and 87 after a late cut

*Place:* choice F ("24 to 58 days, and more than 45 in 37%"), question 11 ("up to 58 days"), §4.3 interest ("up to 61 days").

The calculation assumed that every move takes effect on the day after the last close. I repeated it and got the author's figures exactly (27,216 pairs, 24 to 58 days, 37.1% above 45, 36.5% with a skipped month, 360 pairs like M4). Then I let the move take effect on each possible day of the cycle (828,576 cases): **24 to 61 days**, 38.2% above 45, 37.6% with a skipped month, still never two months skipped and never two closes in a month.

Example: closed 20 July 2028, moved to day 19 on 20 August. The next 19th is 19 September: 61 days.

With missing TICKs a statement is cut late, so its due day is late, and the bridge waits for that due day. Closed 6 March 2027, cut 12 March, so due 1 May instead of 1 April; moved to day 1: the next close is 1 June, **87 days**. That is still below a quarter of a year. The interest proof has to hold for every stream, so it must use 87. By my estimate the true maximum still fits in 64 bits: about 6.9 × 10^18 against 9.2 × 10^18.

*Smallest change:* put 61 and 87 in choice F, question 11 and §4.3.

### 3. The table cannot say which day closes a moved cycle, and the new invariant fails on a correct run

*Place:* §4.2, slot field `day`; invariant "a closing day in a moved cycle is the first day that meets F3".

**The invariant is false as written.** Closed 20 January 2028, due 15 February; the move to day 16 arrives on 18 February. The first day that meets F3 is 16 February, but it is over. The correct close is 16 March. A checker built from the sentence reports an error.

**`day` does not repair it.** Changes are applied after the closes of their step. Take a close on 10 February 2028, due 5 March, and a move to day 6 that is sent on 6 March:

| Sent | Applied by the step at | `day` stored | Closes | Length |
|---|---|---|---|---|
| 22:30 | 23:00 | 6 March | 6 March | 25 days |
| 23:30 | 00:00, after that day's closes | 6 March | **6 April** | 56 days |

The two slots hold the same `cycle` and `day` and close a month apart.

*Smallest change:* store the first day not yet closed, `S / DAY_NS`, instead of the day in which the window ends. State the invariant as: the first day from there on that meets F3.

### 4. "The longer cycle costs the cardholder nothing" is false once interest exists

*Place:* choice F, recommendation: "Without missing TICKs the longer cycle costs the cardholder nothing: interest counts days, and the old statement keeps its due day and its grace."

A cardholder who has lost grace pays interest on new purchases from their posting until that cycle closes. A longer cycle keeps them in that state longer, also when they have already paid everything.

Worked by the rules of `interest-design.md` §6 at 24%, cycle day 20:

- 50,000 are bought on 5 January. Only 2,500 is paid by 15 February, so grace is lost and the cycle from 21 February is charged from its start.
- The whole 48,468 of the February statement is paid on 25 February. On 1 March 100,000 are bought. The next statement is paid in full.

| | March purchase in a charged cycle | Interest of that cycle |
|---|---|---|
| No move: closes 20 March | 20 days | 1,442 |
| Moved to day 5 on 25 February, F3: closes 5 April | 36 days | **2,494** |
| The same move under F1: closes 5 March | 5 days | 456 |

The move costs this cardholder 1,052 cents (100,000 × 16 days × 24% / 365), and it can be a move the issuer chose. The regulation does not forbid it: it is one cycle and grace was lost. But it is money, and the draft tells Julian there is none.

*Smallest change:* strike the sentence, give this case, and put the cost into question 11.

### 5. The reason for leaving rates out is wrong, though leaving them out is right

*Place:* the table in §1 ("a rise is unlawful on nearly every day of the year the card year shows"), case R1 ("No rise before 31 December 2028"), question 16.

12 CFR 1026.55(b) lists several rises that are lawful in an account's first year, because each exception stands alone ("even if that increase would not be permitted under a different exception"). Only (b)(3), the rise by notice, is barred in the first year.

| Lawful rise in the first year | Paragraph | Notice | Touches old balances |
|---|---|---|---|
| A temporary rate of six months or more ends | (b)(1) | disclosed beforehand | yes, up to the rate disclosed |
| **A variable rate follows a public index** | (b)(2) | none (1026.9(c)(2)(v)(C)) | yes |
| A minimum payment more than 60 days late | (b)(4) | 45 days | yes, with a cure after six payments on time |
| A hardship arrangement ends; military relief ends | (b)(5), (6) | by paragraph | limited |

The second is how many cards work, and a specialist will object at once. The draft's own source row says "except in listed cases" and then does not use the cases.

**The reason that holds:** each of these is something an issuer may do and never must. An issuer with one fixed rate that never raises it keeps 1026.55 completely. The first is shown by the second rate. A protected balance cannot arise in the first year (comment 55(c)(1)-2), so showing one needs an account older than the run.

**Would a small rule show the protection cheaply?** No. It needs an opening message with an earlier opening date, a notice that waits 45 days, a 14-day boundary on the day of each purchase, and a second balance with its own interest and payment order. The second-rate area already shows two balances and that order.

**Lowering a rate is not cheap either.** The draft says I2 "changes one factor of one multiplication". Interest stores the sum of a cycle and not the interest, and works the interest of every *earlier* statement out from `AUTH.rate` as it stands (`interest-design.md` §4, V3, §8). One lowered rate would falsify all statements already cut. This is a better argument for the omission than the one the draft gives.

*Smallest change:* rewrite the table row, the introduction to R1, I2 and question 16. Name variable rates and the 60-day rise as left out, as `second-rate.md` does.

### 6. A "removed" request limit goes on refusing requests

*Place:* choice G, G2, case Q3 ("no limit").

Under G2 "removed" stores 65,535. The limit test refuses every request whose number is below `limit_next` on an account whose limit is not 0 (`mid-year-rule-design.md` §5.2, second row). So after the removal, requests 11 and then 10 arrive in that order, each for 1,000 with 50,000 left:

| Account | Request 11 | Request 10 |
|---|---|---|
| Never had a limit | approved | approved |
| Limit removed under G2 | approved | **refused, code 5, "over the limit"** |

A cardholder without a limit is declined for exceeding one.

*Smallest change:* in this version the test treats 65,535 as "no limit": it refuses nothing and writes nothing. Then restate Q6, because requests made while there is no limit are not counted, and VL2 and VL5.

### 7. A lowered credit limit blocks the payout of the cardholder's own money

*Place:* §4.3, credit balance: only the count of six months is listed.

`credit-balance.md` recommends O3: a payout is the lesser of the credit and the open-to-buy, and an aged payout is made in full or not at all. The limit is therefore an input of the payout.

A credit of 5,000 and an open hold of 20,000; the cardholder asks for the credit in writing:

| Limit | Open-to-buy | Paid |
|---|---|---|
| 100,000 | 85,000 | 5,000 |
| cut to 10,000 before the pay day | 10,000 + 5,000 − 20,000 = −5,000 | **0, and the request has ended** |

12 CFR 1026.11(a)(2), which was served to me and which I read, asks for the refund within seven business days of a written request. The issuer could avoid it by cutting the limit. The same area lets the issuer refuse to give back a mistaken refund when the account would end over its limit (H4), so a cut also decides who bears that loss.

*Smallest change:* list the need. The payout should measure holds against the limit in force when they were approved, or the departure must be stated as the issuer's own doing. That is a question for Julian, and it is missing.

---

## B. Other findings

8. **One wrong number ends all changes of a kind for the year.** With eight places, a change that arrives in place 7 first makes places 0 to 6 overtaken for good, and there is no place 8. The issuer can then never cut that account's limit again. The draft says only that a ninth change is rejected. Say it under "What is given up" and in question 6.
9. **A number used twice with different values vanishes without a trace.** The first to arrive wins, in silence. That contradicts the draft's own K1 ("no change vanishes without a trace") and K2 (the outcome does not depend on order). Payments have the same rule. Say so, and weaken K1.
10. **K2 does not hold for the cycle day.** Move 1 to day 5 and move 2 to day 10, both in one cycle that closed on 20 January. In order, in two windows: closes on 5 March and 10 April. Reversed: closes on 10 March and 10 April, because move 1 is overtaken. The final day is equal; the statement, its due day (28 March or 5 April) and its fee are not. "When a value began to hold" does not describe that. (Falls with finding 1.)
11. **Undoing a mistake costs a second odd cycle.** Moved from 20 to 5 by mistake and back a day later: closes on 5 March and 20 April, with no statement in February. The draft says the second move waits "also when it only moves the day back" and does not show the price. (Falls with finding 1.)
12. **The bridge can be shorter at no cost.** F3 asks for a day *after* the due day. The due day itself would do: the due test of a day comes before its close. In M5 the cycle would be 26 days instead of 55. It concerns one new day for each old day from 6 on. V20 would have to say "on or before". (Falls with finding 1.)
13. **Moving the day in every cycle is not covered by the comment the draft cites.** Comment 2(a)(4)-3 excuses the unequal cycle of a creditor that "occasionally" changes its cycles, and comment 7(b)(11)-7 wants the new day to stay the same "on an ongoing basis". M6 under F3 breaks both. The draft gives up a limit such as one move a year without saying that this leaves the regulation. (Falls with finding 1.)
14. **A limit of 0.** L5 and choice H rely on it, but an amount of 0 fails acceptance test 5 of `rules-design.md` §3.4. The text must state the range for this record, `0 ..= MAX_AMOUNT`, and that a negative value is a dead letter.
15. **E2 is defined in one way and worked in another.** By its definition ("until the account *owes* no more than the new limit") it takes effect at once in L4, where 60,000 are owed and the limit is 70,000. The table says "no effect" because it also counts holds. The recommendation does not depend on it.
16. **A change that sets the value already in force** is not covered. For the cycle day it uses up the one move of the cycle and, after a late cut, changes the next closing day (20 March instead of 20 February in one case I ran).
17. **How long the old limit still lends.** "Up to one window late" is an hour only while TICKs come. Without them it lasts until the next TICK. The loss is bounded by the old open-to-buy; say so.
18. **LEDGER bytes.** The coordinator has given this area `30..32`; `28..30` belongs to the completed stand-in. The draft's "two of `28..32`" is to be narrowed.
19. **Interest E49** says a newly opened account is open on all days its step closes. The first version restates it. No money follows, because the first cycle is free of interest.

---

## C. The hard places

**1. The two omissions.** Rates: finding 5. Suspension: I agree with leaving it out. Reversed "suspend" and "resume" are case N2 of the credit limit again, and "ended, then resumed" is a rule the tokens area has. A kill exposes nothing new in it. The draft is honest that a suspension starting up to an hour late is of little use. One dependence to state: the argument leans on the numbered places and on a limit of 0, so if the second version is dropped, it has to be made again.

**2. Openings.** Every case O1 to O6 is right. More, by hand:

| Case | Result under B3 |
|---|---|
| P1. Opened 5 January 23:30, cycle day 5 | The window ends the day: opening day 5 January. First close 5 February, 31 days; due 28 February, 23 days later |
| P2. The same message, but it stands after the TICK of 00:00 | Opening day 6 January. The same first close |
| P3. Opening repeated on 1 March with another limit | Nothing changes, as today. After a cut the old limit does not return |
| P4. Clearing of 10,000 on 3 January, opening on 10 January 14:00, cycle day 20 | The clearing is posted and flagged. Open-to-buy at the opening is the limit less 10,000. It stands on the statement of 20 January |
| P5. Opened 31 December 2027, cycle day 1 | Opening day is the day before the range, stored as 1. First close 1 January, as today: no old stream changes |
| P6. A change in place 0 arrives before the opening | It waits and is applied by the step that finds the account open. `old_value` is the limit of the opening |
| P7. Opening day in the last month, after its cycle day | No statement, no due test, and the count of statements is never exceeded |

The step that finds an account open can never close it, because every day that step closes is on or before the opening day. That is a simpler way to state the rule. The old fault (O3, O4) is gone.

**3. A moved cycle day.** M1 to M6 recalculated: all dates, lengths and fees are right.

| Move | F3 closes | Days | Due | Days to pay |
|---|---|---|---|---|
| Forward: closed 20 Jan, moved on 22 Jan to 25 | 25 Feb | 36 | 20 Mar | 24 |
| Back: closed 20 Jan, moved on 25 Jan to 5 | 5 Mar | 45 | 28 Mar | 23 |
| February: closed 10 Feb, moved on 12 Feb to 6 | 6 Mar | 25 | 1 Apr | 26 |

- *Never under 21 days:* confirmed, always 23 to 26.
- *Two closes or none in a month:* never two; none in 37.6% of cases, never twice running.
- *Late fee:* one test for each statement, so none is lost or doubled. The look back is six cycles, as 1026.52(b)(1)(ii) says.
- *"Same day each month":* comments 7(b)(11)-7 and -8 allow both the change and a month without a due day.
- *Least harmful bridge:* F1 is kindest to the cardholder and loses due tests and grace tests, so an issuer cannot run it. F2 loses tests too. Of the rules that keep every test, F3 is the least harmful, and the draft took it. It would be better with the due day itself allowed (finding 12).

**4. A limit below the debt.** L1 to L6 are right, but for the definition of E2. More: 60,000 owed, 20,000 held, cut to 50,000 gives −30,000 left. A refund of 30,000 brings it to 0, and a request for 1 cent is declined. If the hold expires instead of clearing, 20,000 come back. No fee, minimum or due date reads the limit. I agree that nothing of 1026.9(c)(2)(vi) is left to show: its notice is owed only before an over-the-limit fee or a penalty rate, and there is neither. The same holds of 1026.9(g)(4). The one harm is finding 7.

**5. Highest number wins.** Five changes of two kinds in all 120 orders, with every placement of TICKs between them and one repeat with another value (1,920 runs of a toy model): the final values were always those of the highest numbers. A kill between receiving and applying loses nothing, because each step reads all places from the table. A change for an account that is not open waits. One number series for all kinds is safe, because "overtaken" looks at one kind. What remains is findings 8 to 10.

**6. The other areas:** finding 1.

---

## D. Sources

All read as text from the eCFR issue of 2026-12-22, today. **12 CFR 1026.11 and Supplement I were served at the first attempt (status 200).** Nothing has to be fetched by hand.

| Statement in the draft | Finding |
|---|---|
| 1026.9(c)(2)(vi): notice of a lower limit only before a fee or penalty rate | Says it. Comment 9(c)(2)(v)-1.i confirms it |
| 1026.9(c)(2)(i), (ii), (v)(A); comment 9(c)(2)-3 on a changed cycle | Says it. The notice is owed when the change touches a disclosed term; the comment's example is fewer days of grace |
| 1026.56(b)(2): over the limit without consent if there is no fee | Says it. Comment 56(b)(2)-1.iii is close to L3 |
| 1026.51(a): ability to pay before a higher limit | Says it, and asks the same **before an account is opened**, which the draft leaves out although accounts now open during the year |
| 1002.2(c), 1002.9(a) | Says it. Left out: it must not affect "all or substantially all of a class" of accounts |
| 1026.2(a)(4), comment 2(a)(4)-3 | Says it, for a creditor that "occasionally" changes (finding 13) |
| 1026.7(b)(11)(i)(A), comments -7, -8 | Says it. Comment -8, which makes a skipped month lawful, deserves to be cited by number |
| 1026.5(b)(2)(ii)(A) | Says it. The draft quotes (A)(2); the 21 days before the due date are (A)(1) |
| 1026.55(a), (b), (c) | The row is right in words. The conclusion drawn from it is **not carried** (finding 5) |
| Comment 55(b)(3)-6, a notice during the first year | Says it |
| 1026.11(a)(3), "the six months" | Says "remaining in the account for more than six months". The draft's concern is right. With one move the sixth statement in credit closed after the six months in 35% of the cases I tried, by up to 26 days |
| 1026.13(c)(2) | "2 complete billing cycles (but in no event later than 90 days)". Comment 13(c)(2)-1: two *actual* cycles. "Taking the earlier day is always lawful" is right |
| 1026.12(b) | Says it; no suspension is asked for |
| Network manual of 9 June 2026, and the Mastercard Rules, security rules and switch rules | I searched all four for credit limit, credit line, billing cycle, suspend and resume. Nothing on how an issuer changes an account. The draft searched only the first |

Silent, and rightly called house rules: how fast a change takes effect, numbering, order, how a cycle is bridged.

---

## E. The questions

| # | One choice? | My answer | What a specialist will say, or what is missing |
|---|---|---|---|
| 1 | yes | yes | |
| 2 | yes | yes | |
| 3 | yes | yes | Many issuers cut a short first statement; both are lawful |
| 4 | yes | yes, if time allows | The proof is the only reason; the draft says so |
| 5 | two choices: numbering, and eight | yes | Add finding 8 |
| 6 | yes | yes | Add findings 8 and 9 |
| 7 | yes | yes | "An issuer would act at once." True; it is stated |
| 8 | yes | yes | Right and ordinary |
| 9 | two letters in one question | yes | Add the check before an *opening* |
| 10 | yes | **no** | Finding 1 |
| 11 | yes | falls; if kept, yes with 61 days, the cost in interest, and the due day allowed | The numbers shown to Julian are wrong today |
| 12 | yes | falls; if kept, yes | Show the price of an undo |
| 13 | three in one: raise, lower, remove | yes | Finding 6 |
| 14 | yes | yes | |
| 15 | yes | yes | Cardholders do lock and unlock cards; say it is common and left out |
| 16 | yes | yes, with the other reason | "Most cards have variable rates." Finding 5 |

**Missing questions:** may a lowered limit hold back a cardholder's credit (finding 7); is a limit of 0 allowed; what happens to a number used twice.

**Costs of reversing:** as stated, except question 10. "Cheap, one kind of change is no longer sent" is true only of the message. The changes to five other areas would stay in their texts.

---

## F. Room, engine, worth and form

- **Room:** the claims fit `ALLOCATION.md` and `INVENTORY.md`: record kind 21, a slot kind of its own, LEDGER `30..32`, no response code. No other area wants them.
- **Engine:** no change needed, checked in code. `TickHandler::on_tick` receives the whole `StateTable` (`crates/nanocrick-core/src/pipeline/mod.rs`), and the card year's settlement already writes AUTH. `card.issuer` owns bytes `0..32` of every slot kind. The restated lines are named correctly (`SETTLE-022`, `TICK-037`, `STMT-008`). The table of what the handler may write (`engine-design.md` §4.3) changes with them.
- **Mid-year change:** none into either version; stated and right.
- **Worth:** openings bring an account that begins between two barriers, and remove a real fault. The credit limit brings the first value that a late message can overwrite, which nothing earlier shows. The request limit adds little and costs little. The cycle day: finding 1.
- **Form:** reads cold, says plainly what is given up, claims no byte as taken. The worked cases are its strength.

---

## G. Not verified

- Nothing was built or run in Rust. The calculations are small Python scripts in `/tmp/claude-1000/s/932045526554/scratchpad/acct4eNd/`, written by me from the texts. They are not the card year's own models.
- The interest case was worked from `interest-design.md` on `cc/v8-text` at `0a6081c4`, which is still being written.
- Second rate, credit balance, disputes, entry limits and statement completeness were read in the passages that name cycles, limits or days, not whole. Tokens, payments, refunds and chargebacks were searched.
- The estimate that the sum still fits at 87 days is an estimate, not a proof.
- That many cards have variable rates and that issuers let cardholders lock a card is general knowledge, not a source I opened.
- State law, issuers' agreements and Regulation B's comments were not read.
