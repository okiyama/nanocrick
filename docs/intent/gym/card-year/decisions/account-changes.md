---
node: card-year
---

# Decision: Changing the Limits of an Account

## Context

Up to rules version 7 an account keeps the credit limit of its opening to the last day. No message raises or lowers it. A limit on the number of requests in a cycle is set once and never changed or removed.

An issuer changes both in the life of an account. Such a change is the first message of the card year that replaces a value. Payments, clearings and reversals are added to sums, where order does not matter, or move something forward once. Two changes in the wrong order leave the wrong limit for good, and every later approval depends on it.

This document decides which terms of an account an issuer can change during a run, how a change is recorded, which of several holds, and what a lower limit does to what is already owed or approved. The rules are in `../rules/account-changes-design.md`.

**Words.** A *change* sets one term of one account to a new value; its *kind* is the term, the credit limit or the request limit. Its *number* is its position among the changes of the account, given by the issuer from 0. *Left* is the open-to-buy: credit limit less balance less open holds. A *cut* lowers the credit limit.

**What published text says.** No rule asks an issuer to change a limit. A lower credit limit needs notice under Regulation Z only before a fee or a penalty rate that is charged for exceeding it (12 CFR 1026.9(c)(2)(vi)), and an issuer may pay a transaction above the limit without consent if it charges no fee for it (1026.56(b)(2)). Regulation B asks for a notice within 30 days after a cut (12 CFR 1002.9(a)), and before a raise an issuer considers the cardholder's ability to pay (1026.51(a)(1)(i)). How often issuers change limits, how fast a change takes effect, and what an issuer does when its own messages arrive out of order, no source found says. The network manuals read for the card year say nothing on changing the terms of an open account. The answers to these are house rules (`../rules/account-changes-design.md` §13).

## Decision Elements

**Gates**

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte** (inherited). The request limit of version 5 stays as it is below the new version.

**Weighted criteria**

- **C1, no change vanishes without a trace**, and no approval loses its charge: major.
- **C2, one outcome**: major. The value that holds in the end follows from the changes received, as far as possible not from the order in which they came.
- **C3, an attack that can fail lands with it**: major. A part that brings none has to be needed by a published rule.
- **C4, an outcome can be checked from the table** at a barrier: major.
- **C5, room**: moderate. A record reaches one slot, an operator writes only bytes it owns, and AUTH has two bytes left. State is bounded by the run parameters.

## Options in the Domain

### 1. How is a change recorded?

| Option | Judgement |
|---|---|
| The record writes the term when it is read | Holds for the next request. But a repeated old change sets the old value again, a change that comes before the opening is overwritten by it, and no table shows what happened (against C1, C2, C4) |
| A record kind for each term, with a number on AUTH | AUTH has no room for the numbers (against C5) |
| **One record kind, and a slot for each number of each account.** Intake stores the change in its slot, and the next settlement step puts it into force | A repeat is recognised by its slot, a change for an account that is not open waits, and every change stays in the table with its day and the value it replaced. Eight slots are 512 bytes for an account |

What the third option gives up is speed. Until the next step, requests are decided under the old limit: up to an hour with an hourly TICK, and longer where TICKs are missing. What can still be lent in that time is what was left under the old limit, and no more.

When one number arrives with two contents, the first holds and the slot is marked. Nothing in the stream says which is right.

### 2. Which change holds?

An account has a limit of 100,000 and owes 60,000. The issuer sends change 0, a limit of 50,000, and then change 1, a limit of 90,000. Then a purchase of 20,000 is requested.

| Case | The one that takes effect last | Each waits for all lower ones | **The highest number of its kind** |
|---|---|---|---|
| Both in order, in two windows | 90,000; approved | 90,000; approved | 90,000; approved |
| Reversed, in two windows | **50,000 for good; declined** | 90,000; approved | 90,000; approved |
| Reversed, in one window, taken in ascending number | 90,000; approved | 90,000; approved | 90,000; approved |
| Change 0 never arrives | 90,000; approved | **100,000 for good.** Approved, and so is a second one of 20,000, which 90,000 does not cover | 90,000; approved |

The first option fails C2: the second and the third case have the same records and differ by a TICK. The second lets one lost message stop all later ones. The third has neither fault. Its two kinds share one series of numbers and are otherwise independent, so a late change of the credit limit is not overtaken by one of the request limit.

### 3. What if a number is far too high?

One wrong high number would end the changes of its kind for the year: every later one is overtaken. Intake cannot stop it, because a record sees its own slot alone. Settlement sees all of them.

| Case, with eight numbers | No bound | **Refused for good when more than 2 lower numbers are missing** | It waits until no more than 2 are missing |
|---|---|---|---|
| 0 (90,000), then by mistake 7 (a limit of 1 cent), then 1 (80,000) | **1 cent for the rest of the year** | 7 is refused; 80,000 | 80,000. When 4 has arrived, months later, 7 takes effect: **1 cent** |
| 3 first, then 0, 1, 2, each in its own window | 3 holds | **3 is refused, 2 holds.** The issuer sends its value again as 4 | 3 holds in the end |
| 0; then 1, 2 and 3 are lost; then 4, 5, 6 | 6 holds | **All three are refused** until the issuer repeats one of 1 to 3 | They wait; 0 holds |
| A hostile stream | One record freezes a limit | Three records freeze it | One record waits in its slot |

The second option is taken. A mistake then costs one number, stands in the table and never acts later. Its price is the second and the third case: a change that runs ahead of three others is lost although it was meant. Counting slots of the account from the greatest number taken keeps the rule on what a step can see. A slot reused for several numbers was rejected with the first option: it has no bound and loses the history as well.

So C2 holds within a distance. The two and the eight are guesses and named as such. The eight is a run parameter. The two is part of the version, because it says when a message is believed.

### 4. What does a lower credit limit do to what is there?

The limit is 100,000 and the account owes 60,000.

| Case | **Nothing: approvals stand** | The cut waits until debt and holds fit under it | Approvals above it are taken back |
|---|---|---|---|
| Cut to 40,000; then a payment of 30,000 | left −20,000, then 10,000 | The limit is still 100,000. A purchase of 40,000 before the payment is approved | as the first |
| Another 20,000 on hold; cut to 70,000; the purchase clears | left −10,000 throughout; owes 80,000 | No effect while 80,000 are owed or held | The approval is taken back, and 10,000 can be spent again. Both clear: **owes 90,000** |
| 5,000 in credit instead; cut to 0 | left 5,000: the cardholder can spend the credit | the same | the same |

The second lets a cardholder avoid the lower limit by spending. The third protects nobody: the merchant holds an approval, so the money is owed all the same. The first is taken. An account above its limit pays no fee, and its minimum payment follows from the balance alone, so no notice under 1026.9(c)(2)(vi) is ever due.

A limit of 0 is allowed. It stops all credit without closing the account.

### 5. Does a cut keep a cardholder from a credit balance?

The area of the credit balance pays out what the cardholder asks for as long as nothing is lent by it. With a limit that never changes, the open-to-buy says so. After a cut the issuer's own act makes the payout smaller, and 1026.11(a)(2) excuses nobody for that.

| Case | The limit in force decides | **Holds from before a cut are measured by the limit before it** | Every cut is ignored |
|---|---|---|---|
| Limit 100,000, credit 5,000, held 20,000; cut to 10,000; the cardholder asks | left −5,000: pays 0 | pays 5,000 | pays 5,000 |
| Limit 100,000, credit 5,000,000, held 5,000,000; cut to 0; the cardholder asks | pays 0 | pays 100,000 and later owes 100,000, as if there had been no cut | the same |
| Cut to 10,000 with nothing held; then credit 50,000 and new approvals of 60,000 | pays 0 | pays 0 | **pays 50,000 and owes 60,000 on a limit of 10,000** |
| The same, but 60,000 were held at the cut and are reversed after it | pays 0 | pays 0 | the same |
| Limit 100,000, held 80,000, cut to 50,000; credit 60,000, a purchase of 30,000; cut to 10,000; the cardholder asks | left −40,000: pays 0 | pays 50,000, as before the second cut | pays 50,000 |

The second option is taken. A change's slot keeps three things for it: the open holds at the change, the limit before it, and the number of the account's next request, which says of every hold whether it is from before. The price is the second case. An issuer that cuts a limit because it fears a loss still pays out what the old limit covered.

**The number is needed.** With the two amounts alone the fourth case pays 50,000, and 60,000 are owed under a limit of 10,000, because a sum of holds does not say which holds it counts.

**One error stays.** Where a later request can extend an approval, the extension stands in the hold of the first request and counts as old with it, up to what was held at the cut. It favours the cardholder and does not lead beyond the greatest limit the account has had.

### 6. What does it mean to remove a request limit?

| Option | Judgement |
|---|---|
| It becomes 0, the value of an account that never had one | A repeated `LIMIT_SET` brings the old limit back (against C2) |
| It becomes 65,535, a limit that nobody can use up | An account with a limit refuses a request that a later one has overtaken. A cardholder without a limit would be told "over the limit" because two requests changed places |
| **It becomes 65,535, and from this version on that means no limit** | Such a request is decided on its amount. Below this version 65,535 stays what it is |

A lowered request limit leaves the count of the cycle alone, so the count can stand above it until the next close. Clearing it would give the cardholder more than either limit allows.

### 7. Which other terms change?

| Term | Judgement |
|---|---|
| The cycle day | **No.** No published rule asks for a move; comment 7(b)(11)-7 allows one. It would bring one new failure and reopen interest, credit balance, a second rate, disputes, the limits for a cycle and statement completeness, which all count on cycles from one day of the month to the same day. It would rest on two house rules without a source, and it costs some cardholders interest (appendix) |
| The rate | **No.** An issuer may raise a rate in some cases, two of them open in the first year of an account: a rate that follows a public index (1026.55(b)(2)), and a payment more than 60 days late ((b)(4)). It never has to. An issuer with a fixed rate for each account that it never changes keeps the section completely. A changed rate needs a rate stored for each statement, and there is no room |
| A token or virtual card, suspended and resumed | **No.** The two messages in the wrong order are the case of element 2 again. A lost card is ended at once by the message that exists, and a suspension that begins with the next settlement step is of little use to someone who has mislaid a card |
| The account itself, closed | **No.** Outside the card year |

## Selection

**An account that changes during the year is rules version 24**, which stands on version 7, with the marked options.

| Question | Answer |
|---|---|
| What can change? | The credit limit, raised or lowered, also to 0; the request limit, raised, lowered or removed |
| How is a change known? | By its number, which is its slot. An account has eight numbers in a run unless the run says otherwise |
| Which one holds? | The highest number of its kind. One that arrives while more than two lower numbers are missing is refused for good |
| When does it take effect? | At the settlement step that ends its window |
| What does a cut do to approvals? | Nothing. They are charged in full, without a fee |
| What do versions 1 to 7 do? | What they did |
| Can a run change to version 24? | No. The new slots change the size of the table |

**What is given up.** A lower limit takes effect up to a window late. A change that runs ahead of three others is lost, and three lost ones in a row stop the changes of an account until one is repeated. Of two records with one number the first holds, right or wrong. No notice under Regulation B is written and no ability to pay is checked. No limit ends by itself. After a cut more corrections of mistaken refunds fail, because the account would end above its limit, and the merchant bears them.

**The attack that lands with it.** Kills between a change and the step that applies it, and between two changes; changes repeated, reversed and contradicted, in one window and across several; two and three missing numbers; the last number and the one behind it; a change before the opening and a second opening after it; a cut to the cent of what is owed and held; requests in the window of a change; a request limit lowered below the count and one removed.

**How it could pass while the feature is wrong.** Changes always arrive in order, and the three options of element 2 give one result. Or most accounts are far from their limit, and it never decides anything. Or nobody asks after a removal. The streams are therefore counted, and a run fails when one of the counts is too low: changes that arrive behind their successor, requests that the old and the new limit decide differently, and cuts of an account in credit with open holds. A request that is overtaken after a removal is too rare in a generated stream to be counted on; a worked example holds it (R9).

**What would reopen a question.**

- The first: a purchase is to be declined in the second after a cut.
- The third: a source says how far apart an issuer's messages can arrive.
- The fifth: a source says that an open purchase keeps back nothing of a credit balance. Then a payout reads no limit at all.
- The seventh: another area needs cycles of unequal length anyway.

## Appendix. A Moved Cycle Day, If It Were Ever Added

This is where a design would start.

**The bridge.** A statement's due day lies 23 to 26 days after its closing day, on a day of the month that follows from the cycle day. Only the last statement of an account has a due test, so a close before the due day takes the test away. After a move, the cycle therefore closes *on the first new cycle day that comes after the last statement's due day and lies in a later calendar month than its closing day*. Before the first statement it closes on the next new cycle day.

| Case, 2028; the minimum of 2,500 is not paid | On the next new day | By the bridge |
|---|---|---|
| Closed 20 Jan, due 15 Feb; moved on 25 Jan from day 20 to 5 | 5 Feb, 16 days: **no test, no late fee** | 5 Mar, 45 days, with the fee |
| The same, moved on 22 Jan to day 25 | 25 Jan: two statements in January, no fee | 25 Feb, 36 days, with the fee |
| Closed 1 Jan, due 24 Jan; moved on 5 Jan to day 28 | 28 Jan: 13 closes in a year with room for 12 | 28 Feb, 58 days, 12 closes |
| Closed 6 Jan, due 1 Feb; moved on 9 Jan to day 1 | 1 Feb, 26 days, on the due day | 1 Mar, 55 days |
| Closed 20 Jan; moved after every close to 10, 1, 20, 10, … | every close comes before the due day of the one before: **never a late fee** | every due day is tested |

**Its figures.** Over every closing day of 2027 to 2029, every new day and every day on which the move can take effect, 828,576 cases:

- the moved cycle has 24 to 61 days, and more than 45 in 38% of the cases. Closed 20 July 2028 and moved to day 19 on 20 August: 19 September, 61 days;
- a month has no statement in 38% of the cases, never two running, and no month has two. Comment 7(b)(11)-8 allows regular cycles of two or three months, so a month without a due date is not forbidden as such;
- the due day is again 23 to 26 days after the close;
- behind a late cut the cycle can be longer: closed 6 March 2027, cut 12 March, due 1 May, moved to day 1: 1 June, 87 days. That is below a quarter of a year (1026.2(a)(4)).

**What it costs a cardholder.** At 24% and cycle day 20: 50,000 are bought on 5 January and only 2,500 are paid by the due day, 15 February, so grace is lost. The February statement of 48,468 is paid in full on 25 February. On 1 March 100,000 are bought. Without a move the cycle closes on 20 March with 1,442 cents of interest. Moved to day 5 on 25 February, it closes on 5 April with 2,494 cents. The move costs 1,052 cents, although the cardholder owed nothing when it was made.

**What such a design still has to settle**

- *Which day closes the cycle follows from the table.* A change applied by the step at midnight takes effect after that day's close. So the slot has to store the first day not yet closed, `S / DAY_NS`, and not the day in which its window ends. The invariant is then: the closing day is the first day from there on that meets the bridge.
- *The due day itself could be allowed.* A day's due test comes before its close, so the fourth case could close on 1 February. The invariant on the past-due mark (V20) would have to say "on or before".
- *A second move in one cycle* has to wait for the next close, or a series of moves postpones the statement for ever. Then an undone mistake costs a second odd cycle: moved from 20 to 5 and back a day later, the account closes on 5 March and 20 April.
- *How often.* Comment 2(a)(4)-3 excuses the unequal cycle of a creditor that "occasionally" changes its cycles, and comment 7(b)(11)-7 wants the new day to stay the same. A move in every cycle is outside both.
- *Everything named in element 7.* The proof that a sum of interest fits its field has to hold for 87 days.
