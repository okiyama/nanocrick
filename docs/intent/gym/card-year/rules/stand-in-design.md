Provisional: built on the draft's recommended option. Julian has not ruled.

# stand-in — The Network Answers for a Late Issuer (rules version 4)

Parent leaf: `rules-design.md` (`NC-GYM-CARD-RULES`)
Specs: `stand-in-specs.md` (`NC-GYM-CARD-RULES-STANDIN`)
Worked examples: `stand-in-examples.md`
Two models written from the requirement lines, a generator of random streams and test vectors: `gym/card-year/third-model/stand-in/`
Options and their costs: `../decisions/stand-in.md`

## 1. What Version 4 Adds

An authorization request goes from the network to the issuer. When the issuer's answer is late, the network answers in its place, within limits of its own. The acquirer has its answer. The issuer does not know it yet: it learns of an approval from a message that follows, the *advice*.

Until the advice arrives, two parties hold different books. The network has promised money that the issuer still counts as free. The issuer may lend it again, and a clearing may arrive for an approval it has never heard of. Version 4 gives each of these cases an outcome, and leaves the gap visible in the table.

Version 4 contains version 3. This document says only what differs. Bytes, records and steps it does not name are those of `rules-design.md`. A stream in which every issuer answers after 0 ms and no advice stands has the same outcome under versions 3 and 4, but for the one field `network_next` (§4).

| Term | Meaning |
|---|---|
| Timer | `STANDIN_TIMER_MS`: how long the network waits for the issuer |
| In time, late | The issuer's answer takes at most as long as the timer; it takes longer, or never comes |
| Stand-in approval, stand-in decline | The network's own answer to a late request |
| Advice | The message that tells the issuer of a stand-in approval |
| Advised | Of an approval: its advice has arrived |

## 2. Run Parameters

`R` may be 4. A run with `R = 4` has the parameters of version 3 and four more, which reach it as the fee amounts do: the manifest always states them, and the oracle's `Params` has a `u32` field for each.

| Name | Meaning | Accepted | Default |
|---|---|---|---|
| `STANDIN_TIMER_MS` | the timer, in milliseconds | `0 ..= 4,294,967,294` | 2,000 |
| `STANDIN_MAX_AMOUNT` | greatest amount of one stand-in approval, in cents | `0 ..= 99,999,999` | 20,000 |
| `STANDIN_DAY_SUM` | greatest sum of an account's stand-in approvals in a day, in cents | `0 ..= 99,999,999` | 50,000 |
| `STANDIN_DAY_COUNT` | greatest number of an account's stand-in approvals in a day | `0 ..= 255` | 5 |

A limit of 0 means that the network never approves; it still answers. The limits need no order among themselves. "In a day" means between two *resets*, the settlement steps that close a day (§5.4).

**The manifest** of version 4 is that of version 3 with seven more lines: `standin_timer_ms`, `standin_max_amount`, `standin_day_sum` and `standin_day_count` after `late_fee_repeat`; `records_advice` after `records_payment`; `advices` and `advices_beyond_range` after `payments_beyond_range`. All seven are required at version 4 and refused below it. The world leaf's lines that stop at version 3 would refuse such a manifest; the last table of `stand-in-specs.md` says how they read at version 4.

## 3. Records

**The answer time.** Payload `16..20` of `AUTH_DECIDE` and `AUTH_RECORD` holds `answer_ms`, a `u32`: how many milliseconds the issuer takes to answer this request. 4,294,967,295 means that it never answers, and is always late, because no timer reaches it. Both legs of a request carry the field so that their payloads stay equal. Only the one on `AUTH_DECIDE` is read. Payload `20..64` is zero.

The stream therefore states how long the issuer takes, and never that it was too late. Whether it was is decided by the rules, from the timer.

**The advice.** `ADVICE` is record kind 6, addressed to an APPROVAL slot. Its payload is that of a `CLEARING`: `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer`, then zeros. Its amount must lie in `1 ..= MAX_AMOUNT`, as on every data record, and is not used after that check: the amount of record is that of the `AUTH_RECORD` leg.

**Refusals.** A run with a parameter out of range is refused. A record with a non-zero byte that must be zero, or an advice whose slots do not agree, is dead-lettered with reason 11 and changes nothing, like any other malformed leg. Every record kind above 6 is unknown. In a run with `R <= 3` kind 6 is unknown, and a non-zero `answer_ms` is a non-zero reserved byte.

## 4. Slots and Codes

**AUTH**, bytes `32..40`, the network's own bytes of the account:

| Off | Type | Field | Written | Meaning |
|---|---|---|---|---|
| 32 | u32 | `standin_sum` | intake; settlement sets it to 0 | cents approved by stand-in since the last step that closed a day |
| 36 | u16 | `network_next` | intake | one more than the highest request number the network has seen |
| 38 | u8 | `standin_count` | intake; settlement sets it to 0 | approvals in `standin_sum` |
| 39 | u8 | reserved | — | |

**APPROVAL**, bit 2 of `legs`: an advice was received.

**Response codes.** 5 is `STANDIN_APPROVED`, 6 is `STANDIN_DECLINED`, in the decision log and in `response`. Codes 7 to 14 stay reserved.

The network's part of the rules reads and writes `32..39` and the record, and nothing else. It does not see whether the account is open, what it may spend, or whether a request was answered before. That blindness is intended: a network does not have the issuer's books.

## 5. What Happens

### 5.1 `AUTH_DECIDE`: the network's part

Let `n` be the request number and `x` the amount. The first row that applies gives the response code:

| Case | Code | `standin_sum`, `standin_count` |
|---|---|---|
| `issuer` is not the account's issuer | 4 `DECLINED_NO_ROUTE` | unchanged |
| `answer_ms <= STANDIN_TIMER_MS` | the issuer's decision: 1, 2 or 3 | unchanged |
| `n < network_next`: a repeat, or overtaken by a higher number | 6 | unchanged |
| `x > STANDIN_MAX_AMOUNT`, or `standin_sum + x > STANDIN_DAY_SUM`, or `standin_count + 1 > STANDIN_DAY_COUNT` | 6 | unchanged |
| otherwise | 5 | `+ x`, `+ 1` |

Afterwards, in every case, `network_next = max(network_next, n + 1)`.

### 5.2 `AUTH_DECIDE`: the account's part

The cases of `rules-design.md` §5.2 come after the network's part and are the same:

- A request number below `window_base`, or one whose log entry is taken, changes nothing and is dropped, whoever answered first and whoever would answer now. Here the network's part has changed nothing either, because such a number is always below `network_next`.
- Beyond the log's sixteen entries nothing is logged and nothing is emitted. The network cannot see that. When it approved, its counters have risen and stay so until the day is closed.
- Otherwise the code of §5.1 is logged. The leg is emitted for code 1 and for code 5.

Code 5 does not add to `holds_window`. The issuer has not heard of the approval, so its next decision ignores it.

### 5.3 `ADVICE`

Bit 2 of `legs` is set. Nothing else changes, whatever the slot holds, and the leg is dropped. An advice may come before its request, for a request nobody approved, or twice.

### 5.4 Settlement

**Confirm.** The rule of `rules-design.md` §6.3, for an approval that is `PENDING`, with its record leg and with a response:

| `response` | Advised | Effect |
|---|---|---|
| 1 | either | `OPEN`, with its hold |
| 5 | yes | `OPEN`, with a hold of `request_amount`, also when that takes the account beyond its limit and also when the account is not open |
| 5 | no | none: it stays `PENDING` |
| 2, 3, 4, 6, 15 | either | `DECLINED` |

**Post.** Unchanged. A stand-in approval that is cleared before it is advised is `PENDING` when the post rule reaches it. So the clearing is posted in full, the state becomes `CLEARED` and `NO_APPROVAL` is set. The issuer owes for what the network approved. An advice that comes later sets its bit and has no further effect.

**The limits' day.** A step that closes at least one day sets `standin_sum` and `standin_count` of every account to 0. No other rule reads these fields, so their place in the order of the step makes no difference. The effective TICK at `START_NS` closes no day; the day before the range and its first day share one set of limits.

The limits hold between two resets. They hold for a UTC day as well when the reset stands exactly at midnight and every request on its own side of it, as in every well-formed stream (§7). In other streams a UTC day can hold more approvals than one set of limits allows, in two ways:

- *The TICK at midnight is missing.* The day's first requests still use the old counters, and those after the late reset use new ones. When every request stands between the TICKs its timestamp lies between, a UTC day meets at most two sets of limits.
- *A request stands behind the TICK that closed the day of its timestamp.* It uses the new counters. No bound for the UTC day follows from the rules then.

Neither is an error the pipeline could see: no rule compares the times of two records (§12).

**`recon_breaks`** compares the issuer's own approvals of a window with their record legs. Stand-in approvals are not in `holds_window` and not in the comparison. A stand-in approval whose two legs disagree on the amount is therefore not counted; its hold is the recorded amount. Nor is one whose record leg never comes: until a clearing is posted it stays `PENDING` with code 5 and bit 0 of `legs` clear, and only those fields show it.

### 5.5 The cases that hide a mistake

| Case | Outcome |
|---|---|
| The issuer answers after the network has | The stream carries one answer time per request, so one party answers. A second copy of the request, in time or late, finds the entry taken: one answer reaches egress, and the first one stands |
| The network approves, the issuer would have declined | The approval stands. With the advice the hold is placed, and `open_to_buy` may fall below 0 |
| Between approval and advice the issuer approves again | Both approvals stand. The account may exceed its limit by all that the network has approved. `STANDIN_DAY_SUM` bounds that between two resets only, so it grows with each day of silence. The issuer goes on lending against credit it does not have until the step that ends the window of the advice, not until the advice |
| The advice is lost | No hold is ever placed. The clearing is posted in full and flagged. Without a clearing the approval stays `PENDING` to the end of the run |
| The advice is repeated | No effect |
| The advice comes in the window of the clearing, before or after it | Confirmed, then posted, in one step: no flag |
| The advice comes a window or more after the clearing | Posted and flagged; the bit is set and no hold is placed |
| Several requests in one instant | Each is tested after the one before it has been counted, in stream order |
| The issuer returns in the middle of a burst | Each request has its own answer time. Nothing carries over from the one before |
| The process is killed between the approval and the advice | The approval, the counters and `network_next` are in the same committed table. The advice is a record of the stream, which the pipeline reads and never writes, so none can be lost or doubled by the kill; if it is applied again after the restart, it is applied to the earlier table |
| The issuer is silent across a cycle close | An unadvised approval is on no statement, like any hold. Its clearing is a purchase of the cycle in which it is posted |

## 6. Invariants

The invariants of `rules-design.md` §7 hold with these changes: V8, V11 and V17 accept code 5 where they accept `APPROVED`, V8 and V11 only when the approval is advised; V10 excludes code 5 from `DECLINED`; V13 releases AUTH `32..39`; V16 allows `PENDING` for code 5 without an advice. Five are added:

| Id | Invariant | Holds at |
|---|---|---|
| VS1 | `network_next = window_next` | every barrier |
| VS2 | `standin_sum` and `standin_count` are within their limits, `standin_sum <= standin_count × STANDIN_MAX_AMOUNT`, and one is 0 exactly when the other is | every barrier |
| VS3 | after a step at midnight, other than the one at `START_NS`, both counters are 0 | clean barriers |
| VS4 | the approvals with code 5 of one account and one UTC day are within all three limits, counted from the approvals | every barrier of a well-formed stream |
| VS5 | a decided request has code 5 or 6 exactly when its answer was late, unless its code is 4 or 15 | every barrier of a well-formed stream; needs the ingress |

VS1 holds because the network and the account each count the same legs in bytes of their own. VS3 alone would hide a fault: in a well-formed stream every CHECKPOINT follows a midnight step, where the counters are 0 whether or not limits work. VS2 says something only at a barrier in the middle of a day, and VS4 is there because it does not read the counters.

## 7. Well-Formed Streams

A version 4 stream is well formed when it has the properties of `rules-design.md` §9 and these:

- The two legs of a request agree in `answer_ms`.
- An `ADVICE` stands after both legs of the stand-in approval it names, at most once for each, with its amount, and before the end of the range. A stand-in approval may be without one, or have it after its clearing.
- A clearing names a request whose `AUTH_DECIDE` leg the run writes to egress, by code 1 or by code 5. One that stand-in approved beyond the decision log is not among them.

So `NO_APPROVAL` may be set in a well-formed stream, on approvals with code 5 only.

## 8. How the Area Meets the Others

No rule of another unbuilt area is assumed here. What they share is a common supply of numbers and bytes.

| Area | What touches |
|---|---|
| A rule added to a running year | **Its draft claims response code 5 as well** (`DECLINED_LIMIT`, a decline). Here 5 is `STANDIN_APPROVED`. One of the two has to move before they are combined. It treats every code but 1 as a decline, which is false of 5 here. Its record kind takes "the next free code", which is 6 as here. Its bytes, `40..48`, are free. It has to say whether its limit applies to a request the network answers |
| Life of an approval | Its record kinds also begin at 6, and it claims bits of `legs`; bit 2 is the first free one and is used here. It has to say what a reversal and an expiry do to an approval that is `PENDING` with code 5: there is no hold to release, and an advice may still come. Its fields in the payload of a `CLEARING` do not meet `answer_ms`, which exists on authorization legs only |
| Interest, other fees | `rules-design.md` §12 plans interest as version 4, the number used here. Whichever lands second takes the next one. No byte is shared. A clearing posted without an approval is a purchase like any other |
| Disputes | Nothing is shared but the supply of record kinds. A posting flagged `NO_APPROVAL` with code 5 was approved by the network, on the issuer's account. A dispute rule that reads the flag must not take it for an unauthorised use |
| Tokens and virtual card numbers | Payload `32..64` of the authorization legs stays free for it. Its controls are the issuer's or the network's; if they are the issuer's, stand-in does not know them |
| Front of the path | The networks' public rules require card verification, the e-commerce authentication value and the chip cryptogram to be checked in stand-in too. The card year has none of them. The area that brings them adds a test to §5.1, before the limits, and may set limits by entry mode. Payload `20..32` of the authorization legs is free for that |
| Clearing and settlement positions | A stand-in approval is owed by the issuer. A position needs no distinction between codes 1 and 5 |

## 9. House Rules

Each is the card year's own.

| Id | Rule | Value |
|---|---|---|
| HR-S1 | Version number, and what it leaves alone | 4; versions 1 to 3 keep every byte |
| HR-S2 | The timer, and its edge | 2,000 ms, a run parameter; an answer after exactly that time is in time |
| HR-S3 | Limits | 20,000 cents for one approval, 50,000 cents and 5 approvals for an account between two resets; run parameters; a limit may be reached and not passed; a decline uses nothing |
| HR-S4 | How lateness enters a stream | the answer time stands on the request |
| HR-S5 | The advice | record kind 6; recognised by its approval slot; its amount is not compared; stand-in declines are not advised |
| HR-S6 | Bytes | AUTH `32..39`, bit 2 of `legs` |
| HR-S7 | Codes | 5 and 6; one code for all reasons to decline |
| HR-S8 | A request without a route | declined as such, also when the answer would be late |
| HR-S9 | What the network knows, and what the issuer learns at once | its own counters; nothing |
| HR-S10 | Repeats at the network | recognised by the ascending request number; a late request with a number already passed is declined |
| HR-S11 | An approval beyond the decision log | counts against the limits, is not logged and not emitted |
| HR-S12 | Effect of an advice | the hold, at the step that ends its window, without regard to the limit |
| HR-S13 | Clearing of an unadvised approval | posted in full, flagged `NO_APPROVAL`, not healed by a later advice |
| HR-S14 | The day of the limits | ends with the settlement step that closes a UTC day, whatever the timestamps of the requests |
| HR-S15 | The manifest | seven lines more than version 3, required at version 4 and refused below it |

## 10. Sources

Two public rule books cover stand-in. Both were read as a summary: a tool answered questions about the page, and its answers were not compared with the page text. They are cited by rule number for substance, never for wording. Every figure from them below is a reported one, and no requirement line takes a value from either.

| Used for | Source |
|---|---|
| A transaction whose answer from the issuer misses its time goes to stand-in, or to another provider the issuer names | Mastercard, *Transaction Processing Rules*, 9 June 2026, rule 2.3, https://www.mastercard.com/content/dam/mccom/shared/business/support/rules-pdfs/transaction-processing-rules.pdf |
| Issuers must use the service; the issuer is liable for every approval; there are limits with floors, daily accumulated ones among them; the verification checks named in §8 run in stand-in | the same, rule 2.2.2 |
| When the issuer's response does not come within a stated limit, Visa answers for the issuer. The limit for point-of-sale requests is a reported 10 seconds, 5 in Europe | Visa, *Visa Core Rules and Visa Product and Service Rules*, 13 April 2024, §7.3.4.1, ID 0004385, https://bo.review.visa.com/content/dam/VCOM/download/visa-rules-public.pdf |
| For a stand-in approval the acquirer receives an authorization code, and passes it on | the same, §7.3.2.1, ID 0005498 |

Neither describes the advice, its fields or its failures, as far as they were read.

**Where version 4 is simpler than these rules, or differs:**

- *The timer.* Mastercard's rule 2.3 refers to a table of times that was not found in the public edition. Visa's figure for the United States is a reported 10 seconds. The default here is 2.
- *The limits.* For the United States, figures were found for debit cards only: for the standard debit programme a reported floor of 50 US dollars for one card-present approval, and floors of 4 approvals and 50 dollars on day 1, rising to 6 approvals and 200 dollars by day 4 (Mastercard rule 2.2.2, United States region). The tables of other regions also have a reported floor, of 30 to 50 dollars, for one card-not-present approval on cards that are not debit cards. No accumulated limit for credit cards was found. The defaults here lie above the first-day floors. The published limits accumulate over up to four days of an outage. Here every day starts at 0.
- *Checks.* None runs in stand-in, because the card year has none (§8).
- *Not modelled:* the network's right to stop standing in where it sees fraud, the issuer's option to block stand-in, and PIN checks.

## 11. Provisional Answers

The questions `../decisions/stand-in.md` leaves to Julian, and the recommended option taken here.

| Question | Taken | If he takes the other |
|---|---|---|
| Question 1, how an issuer can be late | 1A, the answer time on the request | 1B, a state per issuer: `answer_ms` goes, a record kind and an issuer slot come, "late" becomes a byte of AUTH that settlement writes. 1C, an answer as a record: a pending mark on AUTH, a second log, two record kinds, and §5.1 is written anew. §5.3 and §5.4 stay either way |
| Question 2, what the network decides from | 2A, its own counters | 2B: the reset moves from settlement to intake. 2C: settlement writes what the network may still promise, the third and fourth rows of §5.1 compare with it, `standin_count` goes and the limits must fit 24 bits |
| Question 3, what an advice is | 3A, a leg, with no repair | 3B: kind 6 and bit 2 go, code 5 confirms like code 1. 3C: a field on the request and a countdown on the approval |
| Question 4, one operator or two | 4A, one | Nothing here changes but the place of the counters: AUTH `40..47` instead of `32..39` |
| 1. May stand-in rest on house rules where the public operating rules give no value, and on a summary of those rules where they do? | Yes. The shape of the area is sourced (§10); the values and the advice are house rules | If he wants the text itself read first, rules 2.2.2 and 2.3 can change the numbers and add checks. If he wants more of the published shape first, limits over several days come next, as counters that a day's end moves on instead of clearing; they need more bytes than AUTH `39` |
| 2. Is it enough that the race is a comparison of times? | Yes | As 1C above |
| 3. May the network approve for an account without credit, or one that is not open? | Yes, up to the limits | As 2C above |
| 4. Does a lost advice stay lost until the clearing? | Yes | A repair at the day's end: the step that closes a day sets bit 2 on every approval with code 5. One line in §5.4; the row "lost" of §5.5 ends with the day |
| 5. Are 2,000 ms, $200, $500 and five approvals acceptable? | Yes, as run parameters | Four numbers in §2 and in one requirement line, and the examples that use the defaults. 10,000 ms would match the reported Visa figure |
| Which rules version is this? `rules-design.md` §12 plans interest as version 4 | 4 | The area that lands second takes the next number; every "`R` is 4" here moves with it |
| What is response code 5? The draft on a rule added to a running year wants it as a decline | A stand-in approval | Another free code, 7 to 14, for one of the two. They cannot land together as they are: a table with `response` 5 would mean an approval under one and a decline under the other |
| Who gets record kind 6 and bit 2 of `legs`? The life of an approval claims both, too | The advice | The next free kind and bit for whichever lands second |
| May the network decline a late request it has never answered, because a higher number passed first? | Yes: request 0, one minute after request 1 and both late, is declined | Approve it when a limit allows. The network then needs a list of numbers in place of `network_next`, and more bytes than AUTH `39` |
| Do the limits end with a settlement step, although a UTC day can then hold up to two sets of them when the TICK at midnight is missing? | Yes | The day is stored beside the counters (2B), one or two bytes more, and a leg with a false timestamp resets the limits |
| Does the manifest count the advices, and those due after the range? | Yes, as it counts payments | `records_advice`, `advices` and `advices_beyond_range` go, and advices count as `records_other` |

## 12. Decisions & Alternatives

Choices this document makes itself, beyond the options above.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Wrong issuer and late** | No route comes first, code 4 | Stand-in answers | A network that finds no issuer has nobody to wait for. |
| **Which amount becomes the hold** | That of the `AUTH_RECORD` leg | That of the advice; a comparison with a flag | One amount of record for every approval. A flag would be a new outcome for a case that no well-formed stream contains. |
| **A late request with a number already passed** | Declined, also when the network never saw it | Approved when a limit allows | The network has room for one number, not for a list. Given up: of two late requests whose order is reversed, the lower is declined. |
| **Such a decline** | Uses the same code 6 | A code of its own | A repeat never shows its code, since its entry is taken. Only the overtaken request would. |
| **Approval beyond the log** | The limits count it | The issuer's part gives the count back | The network's bytes would then depend on the issuer's. The error is toward fewer approvals and ends with the day. |
| **The limits' day** | Ends with a settlement step | Ends by the time on a request | No rule compares the times of two records. |
| **The day before the range** | Shares its limits with the first day | A reset at `START_NS` | It would be an exception to "a step that closes a day". A well-formed stream has openings on that day and hardly a request. |
| **`answer_ms` on the record leg** | Present and not read | Zero there; compared with the other leg | The legs of a request keep equal payloads. A record reaches one slot, so nothing at intake could compare them. |
| **A missing midnight TICK** | The counters stand until the step that closes the day | Reset by the first request stamped on a new day | The step that closes the day is the only event all programs agree on. Given up: outside well-formed streams the limits do not hold for a UTC day (§5.4). |
| **Where version 4 is written** | A second design and specs file in the leaf `rules/`, with a facet of its own, `STANDIN`, and a table of replaced lines | Editing the lines of `rules-specs.md` in place | Versions 1 to 3 keep their lines and marks, and ids of areas designed side by side cannot meet. Given up: a reader of version 4 needs both files, until the area is accepted and merged into them. |
| **The manifest lines of the other leaves** | Stated here, with a table of the lines they change | Editing `../world/world-specs.md` | The same reason. |
| **Counts of advices in the manifest** | `records_advice`, `advices`, `advices_beyond_range` | Advices counted as `records_other` | `records_other` is 0 in every stream that was not edited, and a checker relies on it. |
| **Stand-in approvals and `recon_breaks`** | Left out | Compared with `standin_sum` | `standin_sum` covers a day and the comparison a window. Given up: a stand-in approval whose legs disagree is not counted, nor one whose record leg never comes. |
| **Advice for a decline** | None; one that arrives has no effect | An advice for every answer | It would change nothing in the issuer's books. |

## 13. Open Questions

1. Whether the default timer should be the reported 10 seconds.
2. Whether limits should accumulate over the days of an outage, as the published ones do.
3. Whether an approval with code 5 that is never advised and never cleared should end some day. That belongs to the life of an approval.
4. Whether a merchant that receives an answer too late should reverse it. The published rules ask for that; it needs the reversal.
5. What a version 4 generator draws: answer times, silent periods, the delay of an advice, and mutation kinds for advices. `../world/` has to say so, together with the well-formed properties of §7 that its checker reports.
