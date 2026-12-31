---
parent: rules
prefix: NC-GYM-CARD-RULES-STANDIN
---

# rules — The Network Answers for a Late Issuer (rules version 6)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `mid-year-rule-design.md` (rules version 5), `approval-life-design.md` (rules version 4)
Specs: `stand-in-specs.md` (`NC-GYM-CARD-RULES-STANDIN`)
Examples: `stand-in-examples.md`
Decision: `../decisions/stand-in.md`
Extended by: `approval-parts-design.md` (rules version 7, reversal and clearing in parts)

Extended by: `stand-in-complete-design.md` (rules version 17)
Models, streams and test vectors: `gym/card-year/third-model/stand-in/`

Extended by: `front-of-path-design.md` (rules version 10, how a card was presented). At version 10 everything here holds for the requests that reach the network and the issuer, and one that is refused for its presentation reaches neither. Where a sentence differs at version 10, it says so.

## 1. Context

An authorization request goes from the network to the issuer. When the issuer's answer is late, the network answers in its place, within limits of its own. The acquirer has its answer. The issuer does not know of it: it learns of an approval from a message that follows, the *advice*.

Until the advice arrives, two parties hold different books. The network has promised money that the issuer still counts as free. The issuer may lend it again, and a clearing may arrive for an approval the issuer has never heard of. Version 6 gives each of these cases an outcome, leaves the gap visible in the table, and asks of a program that a kill between approval and advice brings both books back.

Version 6 contains version 5 and adds one record kind, one field on the authorization legs, three fields on AUTH, two response codes, one bit of `legs` and four run parameters. It adds no slot, no state of an approval, no flag and no operator. "Version 6" as a mark means every run with `R >= 6`, as `rules-design.md` §1 says for the other versions. Version 17 replaces the daily limits, the reset, the advice whose amount is not compared and four of the invariants; where it does, this document is about versions 6 to 16. Below it none of this exists.

A run with `R = 5` and one with `R = 6` over the same stream, with the same `RUN_TAG` and the same other parameters, differ in the one field `network_next` when no request carries an answer time other than 0 and no advice stands in the stream.

## 2. Terms and Run Parameters

| Term | Meaning |
|---|---|
| Timer | `STANDIN_TIMER_MS`: how long the network waits for the issuer |
| In time, late | The issuer's answer takes at most as long as the timer; it takes longer, or never comes |
| Routed | The request names the account's own issuer |
| Stand-in approval, stand-in decline | The network's own answer to a routed, late request |
| Advice, advised | The message that tells the issuer of a stand-in approval; of an approval: its advice has arrived |
| Reset | A settlement step that closes at least one day. It sets the network's two counters to 0 |

| Name | Meaning | Accepted | Default |
|---|---|---|---|
| `STANDIN_TIMER_MS` | the timer, in milliseconds | `0 ..= 4,294,967,294` | 2,000 |
| `STANDIN_MAX_AMOUNT` | greatest amount of one stand-in approval, in cents | `0 ..= 99,999,999` | 20,000 |
| `STANDIN_DAY_SUM` | greatest sum of an account's stand-in approvals between two resets, in cents | `0 ..= 99,999,999` | 50,000 |
| `STANDIN_DAY_COUNT` | greatest number of an account's stand-in approvals between two resets | `0 ..= 255` | 5 |

They reach a run as `HOLD_DAYS` does: the manifest always states them, a missing one is refused, and the oracle's `Params` has a `u32` field for each. A limit of 0 means that the network never approves; it still answers. The three limits need no order among themselves.

## 3. Records

**The answer time.** Payload `16..20` of `AUTH_DECIDE` and `AUTH_RECORD` (record bytes 80 to 83) holds `answer_ms`, a `u32`: how many milliseconds the issuer takes to answer this request. 4,294,967,295 means that it never answers, and is always late, because no timer reaches it. Both legs carry the field so that their payloads stay equal. Only the one on `AUTH_DECIDE` is read. Payload `20..64` is zero below version 10, which has the presentation of the card in `20..32` (`front-of-path-design.md` §2).

The stream states how long the issuer takes, never that it was too late. Whether it was is decided by the rules, from the timer.

**The advice.**

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 7 | `ADVICE` (version 6) | APPROVAL | the advised amount, in cents |

Its payload is `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer`, then zeros. Its amount lies in `1 ..= MAX_AMOUNT`, as on the other legs of an approval, and is not used after that check: the amount of record is that of the `AUTH_RECORD` leg. An advice with a wrong slot, a bad amount or a non-zero byte that must be zero is dead-lettered with reason 11 and changes nothing, like any malformed leg.

At `R = 6` every kind above 7 is unknown; in version 7 kind 8 is the `REVERSAL` (`approval-parts-design.md` §4). Below version 6 kind 7 is unknown as well, and a non-zero `answer_ms` is a non-zero reserved byte: both are dead letters with reason 11.

## 4. Slots and Codes

**AUTH** gains three fields, in the network's zone.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 32 | u32 | `standin_sum` | I, S | version 6: cents approved by stand-in since the last reset |
| 36 | u16 | `network_next` | I | version 6: one more than the highest request number the network has seen |
| 38 | u8 | `standin_count` | I, S | version 6: number of approvals in `standin_sum` |
| 39 | u8 | reserved | — | |

Of APPROVAL version 6 uses bit 2 of `legs` and no other new byte: `32..40` and `51` stay reserved and zero, and are not held for stand-in. Bytes `32..40` of LEDGER stay the payments' (`rules-design.md` §4.4). The three fields of AUTH and those of LEDGER have the same offsets and nothing else in common.

**APPROVAL**: bit 2 of `legs`, an advice was received. Bits 3 to 7 stay 0 at `R = 6`; version 7 uses three of them (`approval-parts-design.md` §5).

**Response codes**: 6 is `STANDIN_APPROVED`, 7 is `STANDIN_DECLINED`, in the decision log and in `response`. Codes 8 to 14 are reserved.

The network's part of the rules reads and writes AUTH `32..39` and reads the record, and nothing else. It does not see whether the account is open, what it may spend, whether it has a request limit, or whether a request was answered before. That blindness is intended: a network does not have the issuer's books.

## 5. Intake

### 5.1 Who answers

Let `n` be the request number and `x` the amount of an `AUTH_DECIDE`. The first row that applies gives the response code. At version 10 a request that ought to prove itself and does not is a dead letter before any of these rows, whoever would have answered (`front-of-path-design.md` §5.1):

| Order | Case | Code | `standin_sum`, `standin_count` |
|---|---|---|---|
| 1 | the request is not routed | 4 `DECLINED_NO_ROUTE` | unchanged |
| 2 | `answer_ms <= STANDIN_TIMER_MS` | the issuer's credit decision: 3, 5, 2 or 1, in the order of `rules-design.md` §5.3 | unchanged |
| 3 | `n < network_next`: a repeat, or overtaken by a higher number | 7 `STANDIN_DECLINED` | unchanged |
| 4 | `x > STANDIN_MAX_AMOUNT`, or `standin_sum + x > STANDIN_DAY_SUM`, or `standin_count + 1 > STANDIN_DAY_COUNT` | 7 `STANDIN_DECLINED` | unchanged |
| 5 | otherwise | 6 `STANDIN_APPROVED` | `+ x`, `+ 1` |

Afterwards, in every case, `network_next = max(network_next, n + 1)`. The issuer takes no credit decision on a late request, so its tests for an open account, the request limit and the funds are not made there.

### 5.2 The request limit

The limit test of `mid-year-rule-design.md` §5.2 is made on every accepted `AUTH_DECIDE`, late ones and unrouted ones included, and writes `cycle_requests` and `limit_next` as it does in version 5. For a request that the network answers its result is not used: **the request is counted, and the network's answer stands.** The network does not know the limit. The issuer learns afterwards how often the card was used, so a late request uses one up, whether the network approved it or not.

Code 5 is therefore given only to a request that is routed and in time, on an account that is open.

### 5.3 What the account records

The cases of `rules-design.md` §5.2 follow:

- A request number below `window_base`, or one whose log entry is taken, is dropped and changes nothing but the bytes of the limit test, whoever answered first and whoever would answer now. The network's part has changed nothing either, because such a number is always below `network_next`. One stretch of a year that changed from version 5 to 6 is the exception (`year-change-design.md` §5.2).
- Beyond the log's sixteen entries nothing is logged and nothing is emitted. The network cannot see that. When it approved, its counters have risen and stay so until the reset.
- Otherwise the code of §5.1 is logged. The leg is emitted for code 1 and for code 6.

Code 6 does not add to `holds_window`. The issuer has not heard of the approval, so its next decision ignores it.

### 5.4 `ADVICE`

Bit 2 of `legs` is set. Nothing else changes, whatever the slot holds, and the leg is dropped. An advice may come before its request, for a request nobody approved, or twice.

## 6. Settlement

**Confirm.** The rule of `rules-design.md` §6.3, for an approval that is `PENDING`, with its record leg and with a response:

| `response` | Advised | Effect |
|---|---|---|
| 1 | either | `OPEN`, with its hold |
| 6 | yes | `OPEN`, with a hold of `request_amount`, also when that takes the account beyond its credit limit and also when the account is not open |
| 6 | no | none: it stays `PENDING` |
| 2 to 5, 7, 15 | either | `DECLINED` |

`settled_s` becomes the stored second of the step that confirms, so the term of an advised hold begins with that step.

**Post.** Unchanged. A stand-in approval that is cleared before it is advised is `PENDING` when the post rule reaches it. The clearing is posted in full, the state becomes `CLEARED` and `NO_APPROVAL` is set. The issuer owes what the network approved. An advice that comes later sets its bit and has no further effect. In version 7 the same holds for the first part of a purchase that is cleared in parts, and a reversal that comes before the advice waits for it (`approval-parts-design.md` §7).

**Expire.** Unchanged (`approval-life-design.md` §5). An advised hold is a hold like any other.

**The reset.** A step that closes at least one day sets `standin_sum` and `standin_count` of every account to 0, open or not. No other rule of the step reads these fields, so the place of the reset in the order of the step makes no difference. The effective TICK at `START_NS` closes no day; the day before the range and its first day share one set of limits. No TICK writes `network_next`, but for the first one after a change from version 5 to 6 (`year-change-design.md` §5.1).

The limits hold between two resets. They hold for a UTC day as well when a reset stands exactly at midnight and every request on its own side of it, as in every well-formed stream (§11). In other streams a UTC day can hold more approvals than one set of limits allows, in two ways:

- *The TICK at midnight is missing.* The day's first requests still use the old counters, and those after the late reset use new ones. When every request stands between the TICKs its timestamp lies between, a UTC day meets at most two sets of limits (example S46).
- *A request stands behind the TICK that closed the day of its timestamp.* It uses the new counters (example S47). No bound for the UTC day follows from the rules then.

Neither is an error the pipeline could see: no rule compares the times of two records.

**`recon_breaks`** compares the issuer's own approvals of a window with their record legs. Stand-in approvals are not in `holds_window` and not in the comparison.

## 7. What Stand-In Means for Versions 3, 4 and 5

| Rule | With a stand-in approval | Example |
|---|---|---|
| **Request limit**, version 5 | A late request is counted, and the network's answer stands. A request the network approves at a limit that is used up is approved; the issuer refuses the next one in time | S53, S54 |
| — on a request that is not routed | Code 4 comes first; the limit still counts the request | S55 |
| — on a request the network declines | Code 7 also when the limit is used up: code 5 is the issuer's | S70 |
| — after the reset | The step at midnight ends the counters of the network. The count of the limit ends with the cycle | S67 |
| — on a repeat | A repeat of a request from before the limit is counted by the limit and by nobody else | S56 |
| — beyond the log | Both parties count | S57 |
| **Expiry**, version 4 | An approval that is never advised has no hold, so nothing expires. It stays `PENDING`, also past the day on which a hold of it would have ended, to the end of the run or to its clearing | S59 |
| — an advice after that day | Creates the hold, with a whole term of its own | S60 |
| — a clearing after the end of an advised hold | `AFTER_END`, as for any approval, with `OVER_CLEARED` when it is for more | S61 |
| **Late fee**, version 3 | The clearing of an approval the issuer was never told of is a purchase of its cycle. It stands on the statement, raises the minimum payment, and costs a late fee when that is not paid. An approval without a clearing is on no statement | S62 |
| **Payments out of turn**, version 3 | `payments_owed` is on LEDGER, the counters of stand-in on AUTH. Neither rule reads the other's bytes | S63 |
| **A stop**, every version | The counters, `network_next`, the approvals that wait, the count of the limit and the payments that are owed stand in one committed table and come back together | S41, S64 |

## 8. The Cases That Hide a Mistake

| Case | Outcome |
|---|---|
| The network approves, the issuer would have declined | The approval stands. With the advice the hold is placed, and `open_to_buy` may fall below 0 |
| The network approves for an account that is not open | The same. The hold waits, and counts when the account opens |
| Between approval and advice the issuer approves again | Both approvals stand. The account may exceed its credit limit by all that the network has approved. `STANDIN_DAY_SUM` bounds that between two resets only, so it grows with each day of silence, and the issuer goes on lending until the step that ends the window of the advice |
| The advice is lost | No hold is ever placed. The clearing is posted in full and flagged. Without a clearing the approval stays `PENDING` to the end of the run |
| The advice is repeated | No effect |
| The advice comes in the window of the clearing, before or after it | Confirmed, then posted, in one step: no flag |
| The advice comes a window or more after the clearing | Posted and flagged; the bit is set and no hold is placed |
| Several requests in one instant | Each is tested after the one before it has been counted, in stream order |
| The issuer returns in the middle of a burst | Each request has its own answer time. Nothing carries over from the one before |
| A late request that a higher number overtook | Declined, although nobody has answered it: the network keeps one number, not a list |
| The process is killed between approval and advice | Approval, counters and `network_next` are in one committed table. The advice is a record of the stream, which the pipeline reads and never writes, so the kill can neither lose nor double one |
| The issuer is silent across a cycle close | An unadvised approval is on no statement, like any hold. Its clearing is a purchase of the cycle in which it is posted |

## 9. Invariants

The invariants of the versions before hold with these changes at version 6: V8, V11 and V28 accept `response` 6 beside 1 when the approval is advised; V10 excludes 6 from `DECLINED`; V13 releases AUTH `32..39`; V16 allows `PENDING` for an approval with `response` 6 that is not advised; V17 counts code 6 beside 1. For V8 and V11 version 7 has a form of its own (`approval-parts-design.md` §8), and for V13 versions 8 (`interest-design.md` §8) and 9 (`refunds-design.md` §8); the rest holds there as well. Six are added:

| Id | Invariant | Holds at |
|---|---|---|
| VS1 | `network_next = window_next` | every barrier |
| VS2 | `standin_sum` and `standin_count` are within their limits, `standin_sum <= standin_count × STANDIN_MAX_AMOUNT`, one is 0 exactly when the other is, and `standin_count` is at least the number of 6s in the decision log | every barrier |
| VS3 | after a step at midnight, other than the one at `START_NS`, both counters are 0 | clean barriers |
| VS4 | the approvals with `response` 6 of one account and one UTC day are within all three limits, counted from the approvals | every barrier of a well-formed stream |
| VS5 | a decided request has code 6 or 7 exactly when its answer was late, unless its code is 4 or 15 | every barrier of a well-formed stream; needs the ingress |
| VS6 | both counters equal the number and the sum of the network's approvals since the last reset, counted from ingress and egress; they may be higher when a late request beyond the log stands there | every barrier; needs the ingress |

VS1 holds because the network and the account count the same legs, each in bytes of its own. In a year that changed from version 5 to 6 it holds from the first TICK after the change on, and VS6 has a bound until the counters next start again (`year-change-design.md` §9).

**Flags of a well-formed stream.** Up to version 5 no approval of such a stream has a flag. At `R = 6` an approval with `response` 6 may have `NO_APPROVAL`, when its clearing was posted before its advice came. No other flag stands there, and none on an approval with another response. For version 7 see `approval-parts-design.md` §8.

## 10. What No Check Can See

**In a well-formed stream no barrier tests the counters.** Every CHECKPOINT of one follows directly after the TICK at 00:00 UTC, and that step has just set both counters to 0. In every image of every well-formed run `standin_sum` and `standin_count` are 0. A program that never saves them, or never restores them, commits the right table at every barrier, resumes from every barrier without a fault and writes the right egress. VS2, VS3 and VS6 hold in all its images. A year of kills on a well-formed stream says nothing about these five bytes. The suites must therefore, beside the well-formed runs:

- run streams that have CHECKPOINTs inside a day, with `standin_count` above 0 in the committed image and a late request after it whose answer depends on the counters (example S41);
- aim kills at the commit and at the restore of such a barrier, and count how often the restored image had a counter above 0; a suite in which that number is 0 has not tested the claim and does not pass;
- compare the outcome with the oracle's, whose answer after the barrier shows a counter that was lost.

An approval that waits for its advice is seen better: it stands `PENDING` across midnights, so the images of a well-formed run hold it, and a kill between approval and advice is an ordinary kill.

**The race itself is not there.** "Late" is the comparison of two numbers in one record. No clock runs, no message is under way, and two answers never meet. The case that both parties answered one request is excluded by construction: a request has one answer time, so one party answers it. A second copy of the request with another answer time finds the entry taken; that tests the repeat of a request and not a second answer. No suite attacks the excluded case, and none may claim to.

**A lost advice leaves no mark.** An approval that waits looks the same whether its advice is lost or is still to come. Only a clearing ends the doubt, with `NO_APPROVAL`; an approval that is neither advised nor cleared stays `PENDING` with `response` 6 to the end, and nothing in the table counts or reports it as wrong.

**Two defects of a stand-in approval are counted nowhere.** `recon_breaks` leaves stand-in approvals out. When the two legs of one disagree on the amount, the hold is the recorded amount and nothing shows the difference. When the record leg never comes, only the clear bit 0 of `legs` beside `response` 6 shows it.

**An approval beyond the log is known to nobody.** The network has counted it, nothing is emitted, and settlement gives it 15. That the counters stand higher than egress explains is the only trace, and it ends with the reset.

**The invariants do not check who should have answered.** A table with `response` 1 in place of 6, or with 2 in place of 7, satisfies every invariant that reads one table; so does one in which a stand-in approval was added to `holds_window` in an open window, one in which a clearing did the work of the missing advice, or one in which a late advice took the flag `NO_APPROVAL` back. VS5 finds the first two in a well-formed stream from the ingress. The rest only the comparison with an independent program shows.

**The values are not checked against the world.** Timer and limits are house values (§13). Nothing here shows that a network would choose them.

## 11. Well-Formed Streams

A version 6 stream is well formed when it has the properties of `rules-design.md` §9 and these:

- The two legs of a request agree in `answer_ms`.
- An `ADVICE` stands after both legs of the stand-in approval it names, at most once for each, with its amount, and before the end of the range. A stand-in approval may be without one, or have it after its clearing, or after the day on which its hold would have ended.
- A clearing names a request whose `AUTH_DECIDE` leg the run writes to egress, by code 1 or by code 6. One that the network approved beyond the decision log is not among them.

So `NO_APPROVAL` may be set in a well-formed stream, on approvals with `response` 6 only. What version 7 asks of parts and reversals is in `approval-parts-design.md` §10. An advice that is lost, repeated or late is an edit of the input file, and each edit has an outcome (§8). What a generator draws, and which edits a suite makes, is `../world/world-design.md`.

## 12. The Version of a Run

Version 6 is a version for a whole run. The manifest names it with `rules_version = 6`, and every process that works under that manifest applies it. `--apply-rules 6` on such a stream asks for what happens anyway. `--apply-rules` with another version on it is refused, and so is `--apply-rules 6` on a stream whose manifest names another version (`SWITCH-037`): a run with one manifest changes its version from 4 to 5 and in no other way.

A change from 5 to 6 at a barrier would not be the change that `mid-year-rule-design.md` §9 describes. There the new fields are 0 in both runs until the first record of the new kind. `network_next` is written by every request, so at a barrier of a version 5 run it is 0 where a throughout run of version 6 has `window_next`, and the two tables differ from the start. So a year that goes on under version 6 after a first part under version 5 has two manifests and a rule for how the network begins in the middle of it. Both are in `year-change-design.md`.

## 13. House Rules

Each is the card year's own.

| Id | Rule | Value |
|---|---|---|
| HR-S1 | Version number, and what it leaves alone | 6; versions 1 to 5 keep every byte |
| HR-S2 | The timer, and its edge | 2,000 ms, a run parameter; an answer after exactly that time is in time |
| HR-S3 | Limits | 20,000 cents for one approval, 50,000 cents and five approvals for an account between two resets; run parameters; a limit may be reached and not passed; a decline uses nothing |
| HR-S4 | How lateness enters a stream | the answer time stands on the request |
| HR-S5 | The advice | record kind 7; recognised by its approval slot; its amount is not compared; stand-in declines are not advised |
| HR-S6 | Bytes | AUTH `32..39`, bit 2 of `legs`, payload `16..20` of the authorization legs |
| HR-S7 | Codes | 6 and 7; one code for all reasons to decline |
| HR-S8 | A request without a route | declined as such, also when the answer would be late |
| HR-S9 | What the network knows, and what the issuer learns at once | its own counters; nothing |
| HR-S10 | Repeats at the network | recognised by the ascending request number; a late request with a number already passed is declined |
| HR-S11 | An approval beyond the decision log | counts against the network's limits, is not logged and not emitted |
| HR-S12 | Effect of an advice | the hold, at the step that ends its window, without regard to the credit limit, with a term that begins there |
| HR-S13 | Clearing of an unadvised approval | posted in full, flagged `NO_APPROVAL`, not healed by a later advice |
| HR-S14 | The day of the limits | ends with the settlement step that closes a UTC day, whatever the timestamps of the requests |
| HR-S15 | A late request on an account with a request limit | counted; the network's answer stands |
| HR-S16 | An approval that is never advised | no hold, no end: `PENDING` until it is cleared |

## 14. Sources

Two public rule books cover stand-in. No requirement line takes a value from either; what they say shapes the area and no more.

| Used for | Source | Read as |
|---|---|---|
| When the issuer's response does not come within the required time, the transaction times out and goes to stand-in, or to another authorization provider that the issuer names | Mastercard, *Transaction Processing Rules*, 9 June 2026, rule 2.3 | text |
| An issuer must use the service for all its credit programmes, and is liable for every transaction the service authorizes | the same, rule 2.2.2, global text; the use also in its United States text | text |
| Limits: the parameters of credit programmes stand at or above the network's defaults; daily "accumulative limits" exist, and an issuer may set them higher | the same, rule 2.2.2, global text and United States Region | text |
| The service answers when the issuer is unavailable, when the request cannot be delivered, and when the issuer exceeds the response time | the same, definition of *Stand-In Processing Service* | text |
| When the issuer's response does not come within a stated limit, the network answers for the issuer. The limit for point-of-sale requests is a reported 10 seconds, 5 in Europe | Visa, *Visa Core Rules and Visa Product and Service Rules*, 13 April 2024, ID 0004385 | summary, not compared with the text |
| For a stand-in approval the acquirer receives an authorization code, and passes it on | the same, ID 0005498 | summary, not compared with the text |

**What the Mastercard text does not give.**

- *A timer.* Rule 2.3 refers to the message timer table in Appendix E of the network's message system guides, which are other documents and were not read. Appendix E of the rule book itself holds cardholder verification and transit limits.
- *A limit for a credit card in the United States.* The defaults are in a form the rule book names and does not print. It prints lower bounds, by transaction category, for debit programmes, and for a few regions outside the United States also for one kind of credit transaction.
- *The advice.* Neither rule 2.2.2, nor rule 2.3, nor the definition says how the issuer learns of an approval, or what follows when it does not. The advice, its fields and its failures are house rules.

**Where version 6 is simpler, or differs.**

- *The limits' days.* The printed lower bounds of the debit programmes run over one to four days: for the standard programme in the United States 4 approvals and 50 dollars on day 1, 6 approvals and 200 dollars by day 4. Here every day starts at 0, and there is one limit for one approval instead of one for each transaction category.
- *One cause.* An issuer that is down, a request that cannot be delivered and an answer that is late are one case here.
- *Checks.* Rule 2.2.2 requires card verification, the authentication value of electronic commerce and the chip cryptogram to be checked in stand-in as well. Below version 10 the card year has none of these data and checks none. From version 10 on it checks one value of its own in their place, for a late request as for one in time (`front-of-path-design.md` §13).
- *Not modelled:* the network's right to decline where it sees fraud on a range of cards, the issuer's option to block stand-in for card ranges it does not use, PIN validation, and another provider in the network's place.

## 15. Decisions & Alternatives

The options for how an issuer can be late, what the network decides from, what an advice is and which program part holds the counters are in `../decisions/stand-in.md`. This table has the choices made here.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Wrong issuer and late** | No route comes first, code 4 | Stand-in answers | A network that finds no issuer has nobody to wait for |
| **The request limit and a late request** | Counted; the network's answer stands | Not counted; the network declines at a used-up limit | A limit on requests that an outage suspends is no limit. The network cannot decline for a limit it does not know |
| **An approval that is never advised** | `PENDING` without end | Ended after `HOLD_DAYS` from the request | There is no hold to release, and the issuer has nothing in its books that could end. Given up: such an approval stays in the table for the rest of the run |
| **The term of an advised hold** | Begins with the step that confirms it | Begins with the request | One rule for every hold. An issuer that learns of an approval on the sixth day reserves the money from the sixth day |
| **Which amount becomes the hold** | That of the `AUTH_RECORD` leg | That of the advice; a comparison with a flag | One amount of record for every approval. A flag would be a new outcome for a case that no well-formed stream contains |
| **A late request with a number already passed** | Declined, also when the network never saw it | Approved when a limit allows | The network has room for one number, not for a list. Given up: of two late requests whose order is reversed, the lower is declined |
| **Such a decline** | Uses the same code 7 | A code of its own | A repeat never shows its code, since its entry is taken. Only the overtaken request would |
| **Approval beyond the log** | The network's limits count it | The issuer's part gives the count back | The network's bytes would then depend on the issuer's. The error is toward fewer approvals and ends with the reset |
| **The limits' day** | Ends with a settlement step | Ends by the time on a request | No rule compares the times of two records. A leg with a false timestamp would reset the limits |
| **The day before the range** | Shares its limits with the first day | A reset at `START_NS` | It would be an exception to "a step that closes a day" |
| **`answer_ms` on the record leg** | Present and not read | Zero there; compared with the other leg | The legs of a request keep equal payloads. A record reaches one slot, so nothing at intake could compare them |
| **Stand-in approvals and `recon_breaks`** | Left out | Compared with `standin_sum` | `standin_sum` covers a day and the comparison a window |
| **Advice for a decline** | None; one that arrives has no effect | An advice for every answer | It would change nothing in the issuer's books |
| **VS6** | Judged from ingress and egress | Left to the oracle alone | It is the one invariant that sees a counter that is within its limits and wrong |

## 16. Specification Map

The lines are in `stand-in-specs.md`. 005, 018, 027, 057, 065, 079, 081, 085 and 086, and what 016 and 017 say of a clearing, end at version 6; the last table of that file names their counterparts for version 7.

| Section | Lines of `STANDIN` |
|---|---|
| §1, §2, §12, parameters and versions | 001 the timer, 002 one approval, 003 the sum, 004 the number, 005 accepted values, 006 defaults, 007 a manifest without one, 008 values below version 6, 009 versions 5 and 6, 010 no late request |
| §3, the answer time | 011 payload, 012 bytes that must be zero, 013 every value accepted, 014 the record leg |
| §3, the advice | 015 kind, 016 payload, 017 bytes that must be zero, 018 unknown kinds, 019 a slot of the wrong kind, 020 a wrong account slot, 021 a wrong approval slot, 022 slots that differ, 023 what is accepted, 024 account and request number, 025 known bytes |
| §4 | 026 AUTH, 027 `legs`, 028 response codes, 029 upper bytes |
| §5.1 | 030 not routed, 031 in time, 032 no count then, 033 late, 034 what the network reads, 035 overtaken, 036 amount, 037 sum, 038 number, 039 approved, 040 counted, 041 a decline counts nothing, 042 `network_next` |
| §5.2, the request limit | 043 the test is made, 044 the answer stands, 045 the count stands |
| §5.3 | 046 log entry, 047 code 6 emitted, 048 code 7 not, 049 no hold in the window, 050 `window_next`, 051 a repeat, 052 beyond the log, 053 no other output |
| §5.4 | 054 the bit, 055 nothing else, 056 no output, 057 bytes of each kind |
| §6, confirm | 058 advised, 059 the hold, 060 the holds of the account, 061 when it begins, 062 not advised, 063 declines, 064 no hold |
| §6, post, expire, reset | 065 a clearing without an advice, 066 an advice too late, 067 expiry, 068 the reset, 069 no reset, 070 `network_next` stays, 071 `recon_breaks`, 072 bytes of a step |
| §9, the added invariants | 073 VS1, 074 VS2, 075 VS3, 076 VS4, 077 VS5, 078 VS6 |
| §9, the changed ones | 079 V8, 080 V10, 081 V11, 082 V16, 083 V17, 084 V28, 085 the flags of a stream without irregular clearings |
| §9, the checker | 086 one table, 087 a barrier that is not known to be clean, 088 a stream that is not well formed, 089 a request with two decision legs, 090 below version 6, 091 the slot reported |

## 17. Open Questions

1. Whether limits should accumulate over the days of an outage, as the printed bounds of the debit programmes do. Version 17 lets them (`stand-in-complete-design.md` §9); whether a real network does for credit cards is open.
2. Whether a merchant that receives an answer too late should take its request back.
3. Whether a year may change from version 5 to 6 while a window is open. The rules define it, and it approves a request that a year under version 6 as a whole declines (`year-change-design.md` §6).
