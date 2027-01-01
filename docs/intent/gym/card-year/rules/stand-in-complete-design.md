# rules — Stand-In Completed (rules version 17)

Extends: `stand-in-design.md`, `mid-year-rule-design.md`, `approval-life-design.md`, `rules-design.md`
Stands on: `approval-parts-design.md` (rules version 7), `interest-design.md` (rules version 8), `refunds-design.md` (rules version 9), `front-of-path-design.md` (rules version 10), `disputes-design.md` (rules version 11), `tokens-design.md` (rules version 12)
EARS: `stand-in-complete-specs.md` (`NC-GYM-CARD-RULES-STANDIN`, from 092 on)
Worked examples: `stand-in-complete-examples.md`; cases with a reversal or a failed check: `versions-together-examples.md`
Decision: `../decisions/stand-in-complete.md`
Models: `gym/card-year/third-model/stand-in-complete/`

## 1. Context

A purchase request goes to the card's issuer. When the issuer does not answer in time, the network answers for it, blind to the account's credit, up to limits of its own. That is *stand-in*, and version 6 has its first half: the network answers, reports each approval later, and starts its limits again every midnight.

Three things are missing there. An outage can last for days, and a limit that starts again each day is no limit on the outage. An issuer that is slow, and not down, does answer: then there are two answers to one request, and version 6 has none of the second. And a report that is lost is lost without a trace.

Version 17 adds them:

- **The limits add up over a block of up to four days** (§5.1, §6.3, §9).
- **The issuer's late answer is a record** (§3, §5.3). The network's answer stands, always. A late yes reserves the credit at once, where the network had approved (§7).
- **When a block ends, the network's own count and sum are held against what the issuer knows** (§10).
- **The network reports its refusals too, and the amount in a report is compared** (§5.5).

It adds one record kind, one response code, one flag, one field each on LEDGER and WORLD, and three bits in a byte of AUTH that version 6 uses for a count. It adds no slot, no state of an approval and no operator.

The version's number is 17. It is written in `rules-design.md` §1, in HR-S17 and as one constant of the models, and every requirement line says "17 or higher". Version 17 contains the versions 1 to 12 that `rules-design.md` §1 defines. A number that it leaves out is no version, and a run that names it is refused (`WIRE-124`). Where this document compares with version 6, it speaks of the rules of stand-in, which are the same from version 6 to version 12 but for what a number changes (§11).

## 2. Terms and Run Parameters

| Term | Meaning |
|---|---|
| Late answer | the issuer's answer to a request that the network has already answered because the time was over |
| Late yes, late no | a late answer that reserves the credit, and one that does not |
| Report | an `ADVICE` record (version 6): the network tells the issuer what it answered |
| Known | of an approval by the network: the issuer knows of it, by its own late yes or by a report |
| Block | the days, one to four, over which the network adds up its approvals for one account |
| Marked | of an open block: the issuer has answered a request of this account in time since the block opened |
| Break | a block at whose end the network's figures and the issuer's differ |

| Parameter | Default | Accepted | Meaning |
|---|---|---|---|
| `STANDIN_DAY_SUM`, `STANDIN_DAY2_SUM`, `STANDIN_DAY3_SUM`, `STANDIN_DAY4_SUM` | 50,000, 75,000, 75,000, 75,000 | `0 ..= 99,999,999` cents, none lower than the one before | the greatest sum of the network's approvals for one account from the opening of the block to the end of its day 1, 2, 3, 4 |
| `STANDIN_DAY_COUNT`, `STANDIN_DAY2_COUNT`, `STANDIN_DAY3_COUNT`, `STANDIN_DAY4_COUNT` | 5, 8, 8, 8 | `0 ..= 31`, none lower than the one before | the same for their number |

The first of each row is version 6's parameter with the same default. The limits of a day include what the days before it used: 75,000 on day 2 is not 75,000 more. `STANDIN_TIMER_MS` (2,000 ms) and `STANDIN_MAX_AMOUNT` (20,000 cents for one approval) are as in version 6. **All of these figures are invented** (§19). Outside the ranges the run is refused (`STANDIN-092` to `STANDIN-095`). A count above 31 does not fit in the five bits it has.

**A higher limit of day 1 needs the later ones with it.** The days that a run does not name have the defaults, and no limit may be lower than the one before. A run that sets `STANDIN_DAY_SUM` to 80,000 and nothing else is refused, because day 2 has 75,000; so is one that sets `STANDIN_DAY_COUNT` to 9, because day 2 has 8.

Without the six new values the manifest is made with the defaults, and a manifest that lacks one is refused (`STANDIN-097`, `STANDIN-098`).

## 3. The Late Answer

`LATE_ANSWER` is record kind 17. It is addressed to the account's AUTH slot, like the `AUTH_DECIDE` it answers, and carries that record's payload.

| Record bytes | Field | In a late answer |
|---|---|---|
| `16..20` | `domain_id` | the AUTH slot, equal to `account_slot` |
| `20..22` | `category_code` | 17 |
| `24..32` | `primary_value` | the amount the issuer names, 1 to 99,999,999 cents |
| `64..80` | `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer` | those of the request |
| `80..84` | `answer_ms` | that of the request; it is not read |
| `84..128` | | zero |

**The record does not say yes or no.** It says that the issuer has reached the request, and the issuer's books say which it is, when the record is applied: the account is open, does not stand at its request limit and has the credit left, or not. So the pipeline, which holds the issuer's books, decides. A stream that stated the answer would only be believed.

A record with a wrong slot, amount or byte is a dead letter with reason 11, as for the other kinds (`STANDIN-104` to `STANDIN-108`; example S117); the amount 0 is a good one, since an extension can ask for 0 (`LIFE-218`). A record with sound fields is accepted whatever it answers, also when it answers nothing (`STANDIN-109`).

**It says nothing of the card.** Of its request it has the slots, the amount, the merchant, the category, the issuer and the answer time. How the card was presented and under which number stands on the two authorization legs alone (`front-of-path-design.md` §2, `tokens-design.md` §3.1): bytes `84..128` and `secondary_value` are 0 here, as on a report. So nothing says under which number a late yes was given. The request does.

## 4. Slots and Codes

| Slot | Bytes | Field | Written by |
|---|---|---|---|
| AUTH | byte 38, bits 0 to 4 | `standin_count`: the network's approvals in the block, 0 to 31 | network at intake; settlement |
| AUTH | byte 38, bits 5 to 7 | `standin_block`: 0 no block; 1 to 4 its day; 5, 6, 7 day 1, 2, 3 of a marked block | the same |
| AUTH | `32..36` | `standin_sum`: their sum in cents, now over the block | the same |
| LEDGER | `28..30` | `block_first`: 0, or 1 more than the first request number that can belong to the block | settlement |
| WORLD | `32..36` | `standin_breaks`: blocks of an account that ended with a difference | settlement |
| APPROVAL | byte 50, bit 5 | `UNREPORTED` (32): the block ended and the issuer did not know of this approval | settlement |

`WORLD` bytes `36..64`, LEDGER bytes `30..32` and, below version 20, AUTH byte 39 stay reserved and zero.

A marked day 4 needs no number: a block ends after day 4 with or without a mark. That is why eight values are enough.

**One new response code**, 12 `STANDIN_CONFIRMED`: the network approved and the issuer's late yes has reserved the credit. It is written into the decision log in place of 6 and becomes `APPROVAL.response`. It says that the issuer knows, and settlement treats it like 1. The codes 8, 11, 13 and 14 stay unused. A late no and a late yes to a refused request leave no code (§14).

## 5. Intake

### 5.1 The network's answer

The network answers a routed, late request as in version 6, from its own books alone, with the limits of the block's day `d`, or of day 1 when no block is open. It approves when all of these hold, equality included:

1. the request number has not been passed: `n >= network_next`;
2. `x <= STANDIN_MAX_AMOUNT`;
3. `standin_sum + x` is at most the sum allowed for day `d`;
4. `standin_count + 1` is at most the number allowed for day `d`.

An approval is counted and emitted with code 6. If no block is open, it **opens one on day 1** (`STANDIN-122`). A refusal counts nothing and opens nothing.

The first approval is the first thing the network does for the account in an outage. When the outage itself began it cannot know for an account that asked nothing.

### 5.2 An answer in time marks the block

When the issuer answers a request in time, an open block of day 1, 2 or 3 is marked (`STANDIN-124`), and it ends at the next midnight. A refusal by the issuer is an answer and marks as well, also one of a virtual card, with code 9 or 10, and in version 20 one by the limits of the entry method, with code 11. The limits do not change before midnight.

The network marks from what it sees. An answer in time counts when the request was routed and its number was not passed before (`n >= network_next`). So these do not mark:

- a second copy of a request: nobody is asked again;
- a request that arrives after one with a higher number. The issuer answers it, but the network has room for one number and no list, and takes it for a second copy;
- an answer that came before the block opened: there was nothing to mark (example S93);
- a request with a token that is not good. The network refuses it itself with code 9, in time and late (`tokens-design.md` §5.2), and the issuer has shown nothing.

An answer in time to a request beyond the decision log does mark: the network saw it (S116).

### 5.3 What a late answer does

`i = n − window_base` is the request's place in the decision log. The late answer has an effect only when **all** of these hold:

1. `0 <= i <= 15` and entry `i` is 6: the network approved this request in this window;
2. the record names the issuer of the account;
3. the account is open;
4. it has no request limit, or fewer requests this cycle than the limit;
5. the amount named is at most `open_to_buy − holds_window`.

Then the entry becomes 12 and the amount is added to `holds_window`: the next request sees less credit. Nothing is emitted, since the shop has its answer. The amount named is reserved, not the one asked: it is what the issuer says it did, and the step compares it with the record (§6.1).

When one of them fails, no byte changes. Three to five are a **late no**. The entry stays 6, so a second copy is decided again. After a late yes the entry is 12, so a second copy finds nothing to answer.

The late answer touches no byte of the network: not the count, not the sum, not `network_next`, not the mark. An issuer that only ever answers too late does not end a block.

### 5.4 The request limit

A late answer is no request. It does not add to `cycle_requests` and does not move `limit_next`.

The issuer refuses when the account stands at its limit at that moment (condition 4). That is not always what it would have said in time. The count includes the late request itself, and it does not say which request reached the limit. *Example:* a limit of 1, and the one request is late. In time it would have been approved. Its late answer finds 1 of 1 used and is a no (S112). To tell the two apart, the issuer would need the numbers of the requests that counted, and it has room for a count. The error is on one side: an approval that a late yes could have shown at once waits for the report. The opposite error cannot occur. A request that the limit refused only because it arrived after a higher number was refused by the network for the same reason, and a late answer to a refused request does nothing.

### 5.5 The report

A report sets bit 2 of `legs`, and nothing else, at intake. Two things are new.

**The amount is compared.** When the request's record leg is there and the amounts differ, the report has no effect (`STANDIN-136`). It is not a dead letter, because its form is right. A later report with the right amount works. If none comes, the approval stays unknown to the issuer, and the end of the block marks it: a wrong report ends like a lost one, and there it is seen (S110). Before the record leg there is nothing to compare with, and the report counts (S111); no well-formed stream has that order.

**Refusals are reported.** The network sends the same record for a request it refused. The bit is set on the approval slot of a purchase that was refused, and that is all: a refusal reserved nothing, so there is nothing to undo. What it is good for is §7: the issuer that would have said yes learns that the purchase did not happen.

## 6. Settlement

The step has the order of the versions below, for an approval that of `approval-parts-design.md` §7: confirm, post, release, over-clearing, expiry. What changes:

### 6.1 Window close

- When a block is open and `block_first` is 0, the block opened in this window: `block_first` becomes the old `window_base + 1`. The requests before it in the window belong to the range too, and do no harm: none of them has code 6.
- The comparison of `holds_window` with the recorded amounts takes the entries 1 and 12. A late answer that named another amount shows there: one more in `recon_breaks` (S76).

### 6.2 Each approval

- `response` 12, with the record leg: `OPEN`, a hold of the recorded amount, and a term of `HOLD_DAYS` that begins with this step, as after a yes in time. The report is not needed.
- `response` 6: as in version 6, `OPEN` when the report has come.
- Clearing in parts, reversal and expiry treat 12 like 1: a part before the report finds a hold and leaves the rest of it, where one that finds `response` 6 without a report ends the approval (`approval-parts-design.md` §7.1). None of them and no report clears the bit `UNREPORTED`.

### 6.3 The end of a day

This takes the place of version 6's daily reset. When the step closes `k >= 1` days, for each account with an open block on day `d`:

- not marked and `d + k <= 4`: the block is on day `d + k`. Count and sum stay.
- marked, or `d + k > 4`: the block **ends**. The comparison is made (§10), after the approvals of this step were confirmed, posted, released and expired. Then count, sum, block and `block_first` become 0.

The next approval by the network opens a new block on day 1, also when the issuer is still silent on what would be day 5. The effective TICK at the start of the range closes no day, so the day before the range is part of the first day (S101).

## 7. Two Answers to One Request

The network answers when the time is over. If the issuer answers after that, there are two answers. **The network's stands, in every case.** The shop has acted on it, and the rules make the issuer liable for what the network approves in its name (§19). The issuer's answer decides one thing: whether the issuer reserves the credit now, or only when the report arrives.

**What the parties are told.** The shop is told once, by the network. The issuer is told by the network, together with its late answer, that it was late *and what the network had answered*; and later by the report. Both halves of the first are assumptions without a source (§19), and the tables behind this one say what each is worth.

The purchase is for 20,000. "At once" is the instant of the late answer, "after the step" the next settlement step, with the record leg there and before any report.

| The network | The issuer, late | At once: log entry, reserved | After the step: state, `response`, hold | Shop is told | Issuer is told | Example |
|---|---|---|---|---|---|---|
| approved | yes | 12; 20,000 | `OPEN`, 12, 20,000 | yes | late; approved | S73 |
| approved | no | 6; nothing | `PENDING`, 6, none. The report makes a hold of 20,000, also over the limit | yes | late; approved | S75 |
| approved | yes, for 15,000 | 12; 15,000 | `OPEN`, 12, 20,000; `recon_breaks` + 1 | yes | late; approved | S76 |
| approved | no, for 60,000 | 6; nothing | as for no | yes | late; approved | S77 |
| approved | never, or lost | 6; nothing | `PENDING`, 6, none until the report | yes | the report alone | S74 |
| approved | yes, twice | 12; 20,000 once | as for one yes | yes | late, twice | S80 |
| approved | no, then yes | 6, then 12; what the second names | as for yes | yes | late, twice | S80, S81 |
| approved, beyond the log | any | no entry; nothing | `DECLINED`, 15, none | nothing | late; approved | S84 |
| refused, for a limit | yes | 7; nothing | `DECLINED`, 7, none | no | late; refused | S78 |
| refused, for a limit | no, or any other amount | 7; nothing | `DECLINED`, 7, none | no | late; refused | S79 |
| refused, for a limit | never | 7; nothing | `DECLINED`, 7, none | no | the report alone | S107 |
| never saw it: the check of the card failed | any | 0; nothing | unchanged | nothing | nothing | U1 |
| refused, for a token that is not good | any | 9; nothing | `DECLINED`, 9, none | no | nothing | |
| refused, for a virtual card | any | 7; nothing | `DECLINED`, 7, none | no | late; refused | |
| nothing was asked, or not yet | any | 0; nothing | unchanged | nothing | nothing | S82 |
| answered by the issuer in time | any | 1, 2, 3, 5, 9, 10; unchanged | as in version 12 | that answer | nothing | S82 |
| no route | any | 4; nothing | `DECLINED`, 4, none | no | nothing | S82 |
| approved | forged, from another issuer | 6; nothing | as for never | yes | nothing | S83 |
| approved | forged, in the issuer's name | 12; what it names | as for yes | yes | nothing it asked for | S83 |

No row has a flag at once. `UNREPORTED` can follow at the end of the block, where `response` is 6 and no report came. `standin_sum` and `standin_count` are the network's and are the same in every row with "approved", whatever the issuer says.

A request that ought to prove itself and does not is a dead letter before anybody reads the account (`front-of-path-design.md` §5.1), so a late answer to it finds what it finds when nothing was asked.

A late answer that finds no entry 6 has no effect, so one to a refused request that comes twice, or that another issuer sent, is no case of its own (`STANDIN-127`).

**A late no is told and has no force.** The issuer can only refuse the next purchase. *Example:* 10,000 left, 20,000 approved by the network. After the report the account is 10,000 over its limit, and the statement shows a purchase like any other.

### If the assumptions are wrong

**The issuer learns only that it was late, not what the network said.** Then it cannot tell a yes that stands from one that came after a refusal. It has to choose one treatment for both:

| The network | The issuer, late | Reserve on every late yes | Reserve on none |
|---|---|---|---|
| approved 20,000, 50,000 left | yes | 30,000 left; a next request for 40,000 is refused, rightly | 50,000 left; it is approved, and the report takes the account to −10,000 |
| refused 25,000, 50,000 left | yes | 25,000 left for a purchase that never happened; a next request for 50,000 is refused, wrongly | 50,000 left; it is approved, rightly |

Reserving on every late yes needs an end to the wrong ones: a report of the refusal, or the end of the term. Reserving on none is version 6. The first column is why the report of a refusal exists here at all.

**The issuer does not even learn that it was late.** Then it takes its own yes for the answer that stands and reserves in both rows, and it takes its no for a refusal. The first column holds, and the report is the first it hears of the network's part.

Under either, the network's answer still stands and no row of money in the first table changes but the reserved sum between the late answer and the report.

## 8. Between Two Settlement Steps

**The late answer has no effect once the next settlement step has passed** (`STANDIN-134`). The step closes the window, and the log it clears was the only place where the answer could be noted.

*Example (S85), both requests in the last seconds before 10:00, both answered after nine seconds:*

| Request | Late answer | Effect |
|---|---|---|
| 09:59:50, 10,000 | 09:59:59 | 10,000 is reserved, and is a hold at 10:00 |
| 09:59:55, 5,000 | 10:00:04 | none. 5,000 waits for the report |

The second is not wrong, only later: the report makes the hold. What is lost is the credit check in between. The limit of the effect is a property of the hourly step and not of any payment system: a real issuer would reserve whenever it answers. With answers that take seconds and steps that are an hour apart, few answers are lost to it.

**What a restart must bring back.** A CHECKPOINT may stand between the network's answer and the issuer's. The image must then hold the entry 6, or the late answer finds nothing to change; and `holds_window`, or the reserved credit is lost or counted twice. After a late yes it must hold the entry 12, or a second copy reserves again.

**The attack this area exists for.** Two parties write about one request inside one window, in either order, with a kill between them:

| Order | Kill | What has to come out | What a wrong program shows | Example |
|---|---|---|---|---|
| network, issuer | between | a late yes: entry 12, credit reserved once | the late answer finds an empty log; the next request is approved without the credit | S86 |
| network, issuer | after both | entry 12; a repeat changes nothing | the credit is reserved twice | S88 |
| issuer, network | between | the late answer had no effect and has none after the restart; the network answers alone | a program that remembers the early record reserves for it | S87 |

## 9. The Limits Over the Days

What the defaults allow one account in a silence that lasts:

| | Day 1 | Day 2 | Day 3 | Day 4 | Day 5 |
|---|---|---|---|---|---|
| Limit on the sum since the block opened | 50,000 | 75,000 | 75,000 | 75,000 | a new block: 50,000 |
| Three requests for 20,000 each day: approved (S89) | 40,000 | 20,000 | 0 | 0 | 40,000 |
| The same, limits that start again each day (version 6) | 40,000 | 40,000 | 40,000 | 40,000 | 40,000 |

**Limits do not fall** from one day of a block to the next. A lower limit on day 3 would refuse a purchase for having waited, and the printed tables of the source mostly rise or stand still (§19).

**A new count after day 4, also if the issuer is still silent.** Ten silent days allow at most `75,000 + 75,000 + 75,000 = 225,000`, where a limit for each day allows 500,000 and a count that never starts again 75,000.

**An answer in time ends the count at the next midnight.** The two other choices fail:

- *If it ended the count at once*, a slow issuer would have no limit. S91 has four late requests for 20,000 with an answer in time after each. The count to midnight allows 40,000; a count that ends at once would allow 80,000, and more with more requests.
- *If it ended nothing*, one slow day would use up the outage that follows. S92: on 1 January the issuer is slow twice, 40,000, and then answers in time. From 2 January it is silent. The next three days have 60,000 between them. With a count that ran on they would have `75,000 − 40,000`, and with requests of 20,000 that is 20,000.

**Quiet days are not lost.** A block opened by one cent that asks nothing until day 4 has 74,999 left for that day, and day 5 has its own 50,000: 124,999 in two days, where a limit for each day gives 100,000 (S95). The limits bound a block, not two days that touch.

### A missing midnight step

The day of the block is stored, so within a block a late step gives nobody a second day. The requests after midnight are judged by the day before, and the late step moves the block on (S97).

**At the end of a block it can still allow more.** S96: the block is on day 4 with one cent used, and the step at the midnight after it is missing. Until the late step the requests use what day 4 left, 74,999. After it they use a new day 1, 50,000. That one UTC day has 124,999, where 50,000 is its limit. The excess is at most one day's limit less one cent, here `75,000 − 1`, and it can occur once for each block. With `STANDIN_DAY4_SUM = 50,000` it would be 49,999, the figure of version 6. In number, the excess is at most `8 − 1 = 7` approvals. No well-formed stream lacks a midnight step.

A step that closes several days moves the block by that number, and ends it once (S98).

## 10. The Comparison When a Block Ends

Each side has its own figures for the block. The network's are `standin_count` and `standin_sum`. The issuer's are the number and the recorded amounts of the approvals it knows of. When the block ends, they are compared:

- they agree: nothing happens;
- they differ in number or in sum: `standin_breaks` rises by one, for the account and the block, however many approvals are missing;
- each approval of the block with `response` 6 and no report is marked `UNREPORTED`.

**A break is counted and is no failure of the run.** No money moves, nothing stops, nothing is sent again. It says that at this midnight the issuer's books lacked something the network had promised.

**Why at the end of a block, and not each midnight.** No report can arrive while the issuer is unreachable. A comparison on the second midnight of an outage would find every approval missing and say nothing that the outage did not say already. The end of a block is the first moment at which it can say something: either an answer in time has shown that the issuer is back, or four days are over.

**It can still speak too early.** A mark ends the block at the first midnight after the issuer's return. Reports that arrive after that midnight are late and not lost, and the block counts as a break. The same holds when a silence outlasts its block: on day 4 no report has come, and none could. A generated world with no lost report and a delay of one second still has breaks as long as its issuers fall silent, and has none when they are only slow (`../world/world-design.md` §25.3). So a count above 0 is not a count of lost reports.

| | At the end of the block | Later |
|---|---|---|
| Reported in time | no mark | |
| Reported late | marked, one break | the report sets bit 2 and opens the hold; the mark stays (S104) |
| Report lost | marked, one break | bit 2 stays clear; no hold; a clearing is posted with `NO_APPROVAL` |
| Report with a wrong amount | marked, one break | as lost, until a right one comes |
| Report lost, but a late yes | no mark, no break | nothing is missing: the issuer knew (S105) |
| Refusal, report lost | no mark, no break | `response` 7 with bit 2 clear is the only trace (S107) |

At a barrier a mark with bit 2 set means late, and one with bit 2 clear means lost or still to come. **Nothing tells a lost report from one that is still to come,** at any barrier, until a clearing makes the question moot.

**What makes a break without a lost report.** An approval beyond the log, which the network counted and nobody else knows of (S84); a record leg that never came, or two legs that disagree (S106). In the last case the network's report names the amount it approved, and is disregarded because the record says another. That is the price of comparing the amount in a report.

A block that is still open when the range ends is never compared.

## 11. What It Means for Versions 3 to 12

| Situation | Outcome | Example |
|---|---|---|
| **Request limit** (version 5): a late request at a limit that is used up | As in version 6: the network does not know the limit and answers; it is counted | S68 |
| — a late answer at that limit | A late no. No late answer is counted as a request | S112 |
| **Expiry** (version 4): whose term has a hold made by a late yes | That of any hold: `HOLD_DAYS` from the step that opened it, which is the step that ends the window of the request. A hold made by a report has its term from the step after the report. Two approvals of one minute can so end a day apart | S113 |
| — a report after a hold known by a late yes has ended | Sets bit 2 and brings nothing back | S113 |
| **Late fee** (version 3) | Untouched. A late yes, a report, a break and a mark change no payment, no minimum and no fee. A purchase reaches the statement when it is posted, whoever approved it | |
| **Clearing** | On 12 like on 1; on 6 without a report in full with `NO_APPROVAL`; on 7 in full, `NO_APPROVAL`, the approval stays `DECLINED` | S114 |
| — in parts (version 7) | On 12 a part takes from the hold, and the rest stays held. On 6 without a report the first part ends the approval, and nothing is held for the rest, whatever the report says later | |
| **Reversal** (version 7) | On 12 like on 1. On 6 it waits for the report, which then opens the hold and releases it in one step. The late answer itself looks at no reversal: it reserves what it names until the step, as an answer in time does. On an approval that is `REVERSED` the mark `UNREPORTED` can stand | T7 to T11 |
| — the network's count | Does not go back, by a reversal or a clearing: the limits bound what was promised. The amount in a report is compared with the requested amount, whatever was taken back | T7, T13 |
| **Interest** (version 8) | On what is posted, on the day it is posted. The answer that stood behind it, a report, a break and a mark change nothing | |
| **Refunds** (version 9) | They name a purchase that was posted, and change neither the block nor its comparison | |
| **How the card was presented** (version 10) | A request that has to prove itself and does not is a dead letter, in time and late. It opens no block and marks none, moves no request number and uses up no limit. Every other request is answered as if it had presented nothing | U1 |
| **Tokens** (version 12) | The block belongs to the account, whatever token was used, and a token has no limit of its own. A good one is approved within the limits of the block's day. One that is not good gets 9 from the network, counts nothing and marks nothing | |
| **Virtual card** (version 12) | The network declines it with 7 for a late issuer, since only the issuer knows its controls. So a late answer never finds an approval to confirm, and nothing is taken from what is left on the card. In time the issuer answers, and the answer marks | |
| **Reports** | Name the approval and no number, as in version 12. A refusal is reported whatever its code, 9 included | |
| **A change of version inside a year** | Below version 17 there is no block, so none can span the change point of a year that goes on under a version below 17. A change into version 17 is possible only with a rule for an outage that spans it, and none is offered (§16) | |

**The examples of version 6.** The 68 examples of `stand-in-examples.md` that play a stream give at version 17 the outcomes printed there, but for 15 of them. In thirteen the count goes on after a midnight, or a mark appears when a block ends (S11, S12, S13, S25, S40, S46, S47, S59, S60, S62, S67, S68, S71). In two a report names another amount than the record (S35, S39). The table at the end of `stand-in-complete-examples.md` gives each changed value. The other 53 hold as printed. Among them is every example with a late request that stays inside one day, but for the two whose report names another amount. The scripts play all of them on both models, which have the rules of versions 1 to 6 and 17. What version 7 adds to the printed values is in a table of its own there: bit 3 of `legs` after a clearing, and two records of S42. A third record of S42 is accepted from version 13 on.

**A stream in which every answer is in time** gives the same egress, dead letters and slots at versions 16 and 17, byte for byte, when no report and no late answer stands in it (`STANDIN-100`), and with `OFFERS = 0` at version 15 too (`OFFER-003`).

## 12. The Cases That Hide a Mistake

| Case | Wrong reading that passes ordinary streams | Example |
|---|---|---|
| Late yes after a refusal | the issuer reserves for a purchase that did not happen | S78 |
| Late answer twice | reserved twice | S80 |
| Late answer that names what is left, exactly | taken as too much | S80 |
| Late answer at a used-up request limit | the limit is not looked at, or the answer uses one up | S112 |
| Late answer beyond the log | the block is thought not to exist, because no entry shows it | S84 |
| Answer in time just before midnight, just after it, and before the block | the mark is lost, comes a day late, or is set without a block | S93 |
| Answer in time that is a refusal | does not mark | S94 |
| A second copy in time | marks | S94 |
| Limits met exactly on day 2 | passed by one cent or by one approval | S100 |
| Day 4, then day 5 | the block goes on, or its count is carried over | S89 |
| One step for two days | the block moves by one | S98 |
| Block over a restart | the day is lost and the limits of day 1 hold | S102 |
| Comparison in a step that also ends a hold or posts | what the same step changed is left out, or the counters are 0 already | S113, S103 |
| Report one second before the ending step, and at its instant | on the wrong side | S108 |
| Mark and other flags | a clearing overwrites the mark, or the mark a clearing's flag | S104, S109 |
| Report off by one cent | taken | S110 |
| Late answer on an account over its limit | the negative rest is read as a very large number | S122 |
| Late answers to the sixteenth and the seventeenth request of a window | the sixteenth has no entry, or the seventeenth gets that of the first | S123 |
| Late answer with an answer time within the timer, or stamped before the last step | passed over | S124, S125 |
| Late answer that names more than the request and more than the network may approve | bounded by either | S126 |
| Record leg after the end of the block | a judge takes its amount for the comparison that is over | S127 |

## 13. Invariants

At a barrier, beside the invariants of versions 1 to 12, VS1 and VS5 among them. VS2, VS3, VS4 and VS6 speak of limits that start again each day and end below this version.

| Id | Statement | Judged from |
|---|---|---|
| VS5 | `response` 6, 7 or 12 exactly for late requests, those with a token that is not good left out, and 12 only where a late answer names the request | ingress, one decision leg for each request |
| VS7 | sum, count and block are 0 together or none is; sum and count are within the limits of the block's day; the sum is at most the count times the greatest amount; the count is at least the number of entries 6 and 12 in the log | one table |
| VS8 | `block_first` is 0 without a block, never above `window_base`, and at a clean barrier not 0 with one | one table; the last part needs the clean barrier |
| VS9 | sum, count and block are what the approvals in egress, the answers in time and the steps give when the blocks are played again. Which token was good, and so whether a request in time was answered by the issuer, is played again as VT2 plays it (`tokens-design.md` §8) | ingress and egress |
| VS10 | an approval with `response` 6 and no report, of a block that has ended, has the mark, and only an approval with `response` 6 of a block that has ended has one | one table |
| VS11 | `standin_breaks` is the number of ended blocks whose figures differ, played again with the reports and the recorded amounts as they stood at the step that ended each block | ingress and egress, and one table for the approvals with `response` 12 |
| VS12 | `holds_window` is the sum of the recorded amounts of the approvals with a log entry 1 or 12. It is judged for an account where each of these has its record leg, and where decision, record leg and late answer name one amount | ingress |
| VS13 | `holds_window` is 0 or at most `open_to_buy`, which can be negative | one table |
| VS14 | an account that is not open has nothing reserved and no log entry 1 or 12 | one table |
| VS15 | a late answer in the name of the account's own issuer names each approval with an entry or a `response` of 12 | ingress |

The records do not say which late answers were a yes: that takes the issuer's books. So VS11 believes the table where it says 12, and finds a wrong late yes only when something else contradicts it. *Example* for the amounts of VS11: S127, whose record leg comes after the block has ended.

Beside these, `recon_breaks` is 0 at every barrier of a stream in which each emitted request has its record leg with the same amount before the next step and each late answer names that amount too, as in every well-formed stream (`INV-023`). It is the check at the step of what VS12 checks inside the window.

VS9 is not judged for an account that had a late request beyond the log, and VS11 for no barrier after one. Such a request can have opened a block that no output shows. *Example:* S84, whose block opens with a request that nobody was told of.

V8, V11, V17, V28 and VP2 accept 12 beside 1, and V10 excludes it. V13 releases the bytes of §4. In a stream whose clearings are in order, flags stand only on approvals with `response` 6, and only 0, 1, 5, 32, 33 or 37: `NO_APPROVAL` for a clearing before the report, `AFTER_END` beside it for a further part, and the mark beside either.

## 14. What No Check Can See

**A well-formed stream tests the block, and not the late answer.** Its CHECKPOINTs stand directly behind the step at 00:00 UTC. In version 6 the counters are 0 there, so a year of kills says nothing about them. At version 17 they are not: an open block with its day, sum and count stands in ordinary images, and a kill that loses it changes later answers. But a request and its late answer always lie in one window of such a stream, so no CHECKPOINT comes between them, and no kill in a generated year can lose a late yes. The suites must therefore run streams with a CHECKPOINT between the two, kill there, and count how often the restored image had an entry 6 whose late answer was still to come, and an entry 12. A suite in which either number is 0 has not tested §8.

**Whether a late answer was treated rightly.** Whether it is a yes depends on the issuer's books at that instant, and no record says which it was. Of 62 wrong programs planted in a model, 13 pass every invariant on every one of 240 streams. Eleven of them get a late answer wrong. A late yes

- leaves no trace at all, as if it had been a no;
- makes its hold only when the report comes;
- is taken without a look at the request limit;
- is refused when it names exactly what is left, another amount than the request, more than the request, or more than the network may approve;
- is passed over when it belongs to the sixteenth request of a window, states an answer time within the timer, or is stamped before the last step;

or a late answer that finds no log entry becomes a dead letter. The other two let the mark overwrite the other flags, or let a report take the mark back. Each of the 13 breaks a worked example and differs from the other model on seeded streams. So this part of the rules rests on the comparison with the oracle and on the examples, and not on the invariants.

The invariants do see a late yes that reserves nothing and writes its entry, or reserves twice (VS12, `INV-023`), one taken without a look at the credit (VS13), at whether the account is open (VS14) or at the issuer it names (VS15).

**Who sent a late answer.** A record that names the right issuer is taken, also when the request says that this issuer never answers (S83). Nothing in the table keeps the record's author, and the reserved credit looks like any other.

**That a late yes to a refused request was ever there.** Neither it nor a late no leaves a trace. A program that ignored both would be right.

**That a report named a wrong amount.** It ends as if it had been lost.

**That a request was counted twice as an answer.** A program that marks from every answer in time, overtaken ones included, differs only in when a block ends, and each invariant on one table holds for it. VS9 sees it.

**A mark on an approval whose report came in time.** The mark stays when a report comes late, so a table with both looks right. Only the comparison with the oracle finds a mark too many.

**The two assumptions of §7, and all figures.** They are not checked against any payment system.

## 15. Well-Formed Streams

A version 17 stream is well formed when it has the properties of a version 12 stream (`tokens-design.md` §10), those of `stand-in-design.md` §11 among them, and these:

- A `LATE_ANSWER` stands after both legs of a routed, late request whose `answer_ms` is not 4,294,967,295, at most once for each, with its amount and the first 20 bytes of its payload, stamped with the request's timestamp plus its answer time. It may be missing, and it may stand after the next step.
- An `ADVICE` may stand for every routed, late request that has a log entry, approved or refused, at most once, with its amount.

A late answer that is lost, repeated, moved, changed or invented is an edit of the input, and each has an outcome: lost or moved behind the step, the approval waits for its report; repeated, nothing; changed, S76 and S77; invented, S83.

## 16. The Version of a Run

Version 17 is a version for a whole run. The manifest names it with `rules_version = 17`. `--apply-rules 17` on such a stream asks for what happens anyway. `--apply-rules` with another version on it is refused, and so is `--apply-rules 17` on a stream whose manifest names another version (`SWITCH-037`).

**Could a run change into it in the middle of a year?** From a version that has the stand-in of version 6 it is possible only with a rule that says how an outage that spans the change goes on. Of the bytes nothing has to be levelled at a barrier directly after a step that closed a day. The daily reset has just set count and sum to 0. Byte 38 gets another layout, but the 0 that stands there means the same in both: nothing is counted. `block_first`, `standin_breaks` and bit 5 are bytes that were always 0. The scripts change runs there and go on without a fault. Three things follow, and a text that offers the change has to state them:

- **At no other barrier.** Inside a day the count is above 0 and byte 38 would be read as a count without a block. At the barrier of `START_NS` it can be too: that step closes no day, and the requests of the day before the range are still counted.
- **An outage that spans the change starts again on day 1** where the text says nothing else. The version before does not keep the days, so that is the rule it would have to state.
- **Approvals from before the change belong to no block.** They are never compared and never marked, also when no report comes. VS10 would call them wrong, so a checker needs the request number at which each account changed.

From a version without stand-in the change would first have to say how `network_next` begins (`stand-in-design.md` §12). This text offers no change.

## 17. What Other Areas Need, and What Is Needed of Them

None of this is a rule here. What versions 7 to 12 have of it is in §11.

| Area | The need |
|---|---|
| **The change of version in a running year** | That the change is made at a barrier as §16 describes, that each life's limits are its own version's, and that the checker is told the request number of each account at the change |
| **A shop that hears nothing** | A shop that got no answer in time takes its request back with a reversal for the full amount. That is the source's general duty when an answer cannot be delivered (§19). The rules of version 7 take such a reversal, before the report and after it; that the shop has to send one is a rule for the acquirer's side. The pair, a shop that heard nothing while the network counted an approval, is worked out in `versions-together-examples.md`, T1 to T14 |
| **Limits by entry method** | Version 20 has them (`entry-limits-design.md`). They do not change the network's answer to a late request, and a late request uses none of their points. A late answer says nothing of how the card was presented, so it cannot be held to them: it is judged as at version 17 |
| **Disputes** | A clearing marked `NO_APPROVAL` can be one the network refused, and one it approved without the issuer's knowledge. `response` tells them apart |

## 18. House Rules

Each is the card year's own.

| Id | Rule | Value |
|---|---|---|
| HR-S17 | Version number, and what it leaves alone | 17; versions 1 to 12 keep every byte |
| HR-S18 | When a block begins | with the first approval by the network, per account; that settlement day is day 1 |
| HR-S19 | When it ends | at the first step that closes a day after an answer in time, and after the fourth day; then a new count, also if the silence goes on |
| HR-S20 | What is an answer in time | any response of the issuer, a refusal included, to a request with a number the network had not passed; not the network's own refusal of a token |
| HR-S21 | The limits of the days | 50,000, 75,000, 75,000, 75,000 cents and 5, 8, 8, 8 approvals since the block opened; run parameters; never falling |
| HR-S22 | The late answer | record kind 17, addressed to the account; it states an amount and no yes or no |
| HR-S23 | Whose answer stands | the network's, always |
| HR-S24 | What the issuer is told with its late answer | that it was late, and what the network had answered |
| HR-S25 | A late yes | reserves the amount it names, at once, only where the network approved in the same window; response code 12 |
| HR-S26 | A late answer on an account at its request limit | a late no; no late answer is counted as a request |
| HR-S27 | A late answer after the next settlement step | no effect |
| HR-S28 | A report with another amount than the record | no effect |
| HR-S29 | Reports of refusals | sent with the same record; they set the bit and change nothing else |
| HR-S30 | The comparison | when a block ends, number and sum; a difference is counted once for the account and the block |
| HR-S31 | The mark on an approval nobody told the issuer of | bit 5 of `flags`; it stays |
| HR-S32 | Bytes | AUTH byte 38 split five and three; LEDGER `28..30`; WORLD `32..36` |

## 19. Sources

The texts were read; none is copied here. No requirement line takes a value from one.

| Used for | Source | Read as |
|---|---|---|
| The network answers when the issuer is unavailable, when the request cannot be delivered and when the time is over; the issuer answers for every transaction authorized that way | Mastercard, *Transaction Processing Rules*, 9 June 2026, definition of the service, rules 2.2.2 and 2.3 | text |
| Limits are "accumulative" and, in the global text, daily; tables for debit cards run over days 1 to 4 | the same, rule 2.2.2, global text and regional tables | text |
| Card verification codes, the authentication value of electronic commerce and the chip cryptogram are to be checked in stand-in as well | the same, rule 2.2.2 | text |
| A request whose answer cannot be delivered to the terminal is reversed in full; a rule of its own covers single-message terminals; a hold is released within 60 minutes of a matched reversal | the same, rules 2.11.1, 2.11.4 and 2.11.2 | text |
| The issuer's liability for stand-in stands on the condition that the network uses the issuer's parameters correctly | Mastercard, *Switch Rules*, 16 December 2025, rule 5.4.2 | text |

**What the tables print.** They give the *lowest* limits an issuer may set, for Debit Mastercard programmes, prepaid cards excluded. They are printed for the United States and also for Asia/Pacific, Canada, Europe and Latin America and the Caribbean.

| Table | Number, days 1 to 4 | Sum, days 1 to 4 |
|---|---|---|
| United States, standard | 4, 6, 6, 6 | 50, 100, 150, 200 dollars |
| United States, enhanced | | 100, 200, 300, 400 dollars |
| United States, business and professional | 4, 6, 6, 6, both as the least and as recommended | 750, 1,000, 1,000, 1,000 dollars |
| Canada | 4, 6, 6, then **5** | |

One printed number falls, Canada's on day 4. For a **credit** card in the United States nothing is printed: its limits stand at or above the network's defaults, and the defaults are in a form that the rule book names and does not show. So the shape of the limits here, four days that add up, is borrowed from debit, and against it stands the word "daily" in the global text, which covers credit as well.

**What no source read says.** When day 1 begins; what follows day 4; how the issuer learns of the network's answer; whether it learns that its own came late; what becomes of a late answer; which of two answers holds, but for the liability above. §5.2, §5.3, §7 and §10 are house rules.

**Where the card year departs.**

- *The figures are invented:* 50,000 and 75,000 cents, 5 and 8 approvals. The rise once and then a standstill is the shape of the business table and of the printed numbers.
- *One set of limits* for all kinds of purchase, where the source has them by category.
- *One cause.* An issuer that is down, a request that was not delivered and a late answer are one case.
- *The late answer counts only until the next hourly step* (§8).
- *A failed check* gets no answer here, from the network or the issuer: such a request is a dead letter (`front-of-path-design.md` §5.1).
- *Not modelled:* a refusal by the network because of fraud on many cards, another provider in the network's place, a repair of a lost report, a measure of how often an issuer fails.

## 20. Decisions & Alternatives

The options, with their cases, are in `../decisions/stand-in-complete.md`. This table has the choices of detail made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What marks a block** | An answer in time to a number the network had not passed | Every answer in time that the issuer logs | The network cannot know whether a passed number is a repeat. The mark is in its byte, and it should not depend on the issuer's log |
| **An answer in time before the block opened** | Does not count | It marks the block that opens later that day | At that moment there is no block to mark, and it would take one more bit. Given up: an issuer that was well at nine and silent from ten on gets no mark for nine |
| **The late answer states yes or no** | No: the issuer's books decide when it is applied | A field for the answer | The pipeline holds the issuer's books. An answer in the stream would be checked against nothing |
| **Addressed to** | AUTH | APPROVAL | The credit is on AUTH, and a record reaches one slot |
| **`answer_ms` on the late answer** | That of the request, not read | Zero; compared | The payload stays that of the request. The request is not at hand to compare with |
| **What a late yes reserves until the step** | The amount it names | The amount of the request | AUTH does not keep the amount of a request. The step corrects it and counts a break |
| **Second copy after a late no** | Decided again | Refused | The entry has no room for "asked and refused" unless code 13 is used, and a second no costs nothing |
| **Reports of refusals** | The same record kind | A kind of its own; none | The approval slot already says that it was refused. No byte is needed. Without them the issuer that would have said yes never learns that the purchase did not happen |
| **A lost report of a refusal** | Not counted | Part of the comparison | The network keeps no count of its refusals |
| **A break** | Counted once for a block | Once for each approval | The marks already count the approvals |
| **The mark after a late report** | Stays | Cleared | It says what was missing at the end of the block. With bit 2 it still tells late from missing |
| **Own files for this version** | Beside those of version 6 | One file for both | The scripts of version 6 read its files whole, and its lines stay as they are but for their upper version |

## 21. Specification Map

| Section | Lines of `STANDIN` |
|---|---|
| §2, §16, parameters and versions | 092 sums, 093 numbers, 094 and 095 never falling, 096 accepted values, 097 defaults, 098 a manifest without one, 099 values below version 17, 100 versions 16 and 17, 101 no late request |
| §3 | 102 kind, 103 payload, 104 bytes that must be zero, 105 unknown kinds, 106 a slot of the wrong kind, 107 another account slot, 108 a wrong approval slot, 109 what is accepted, 110 request number, 111 what is not read, 112 known bytes |
| §4 | 113 AUTH, 114 LEDGER, 115 WORLD, 116 flags, 117 codes |
| §5.1, §5.2 | 118 what the network reads, 119 sum, 120 number, 121 approved, 122 a block opens, 123 no other approval or refusal changes it, 124 the mark, 125 no mark, 126 beyond the log |
| §5.3, §5.4, §8 | 127 no approval to answer, 128 another issuer, 129 a late no, 130 the entry, 131 the credit, 132 nothing else, 133 no output, 134 after the step |
| §5.5 | 135 a report, 136 another amount, 137 one bit, 138 bytes of each kind |
| §6.1, §6.2 | 139 and 140 the block's first request, 141 `recon_breaks`, 142 to 145 the hold of a late yes, 146 clearing and expiry, 147 refusals |
| §6.3, §9, §10 | 148 the next day, 149 the end, 150 no day closed, 151 and 152 the comparison, 153 and 154 the mark, 155 it stays, 156 nothing else, 157 bytes of a step |
| §13 | 158 VS7, 159 VS8, 160 VS9, 161 VS10, 162 VS11, 163 VS5, 164 V8, 165 V10, 166 V11, 167 V17, 168 V28, 169 the flags of a stream without irregular clearings, 175 VS12, 176 VS13, 14, 177 VS14, 15, 178 VS15, 179 VP2 |
| §13, the checker | 170 one table, 171 what is no longer judged, 172 requests beyond the log, 173 below version 17, 174 the slot reported |

## 22. Open Questions

1. The two assumptions of §7: is an issuer told that its answer came late, and what the network answered?
2. Whether the limits of a credit card in the United States add up over days at all.
3. Whether an issuer should be asked again after four silent days before the network goes on.
4. Whether a lost report should be sent again. A mark says which one is missing, and no rule repairs it.
