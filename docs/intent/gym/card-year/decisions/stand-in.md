---
node: card-year
---

# Decision: Stand-in, the Network Answering for a Late Issuer

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

Today the issuer always answers. An `AUTH_DECIDE` leg passes the network's routing check, and `card.issuer` decides it from the account's slot. In the parent's table of hops (`../card-year-design.md` §5) the row "Network: stand-in" is absent. This area makes it *simplified*: present, with values that are house rules. When the issuer's answer is late, the network answers in its place, within limits of its own, and then tells the issuer with an *advice*.

What makes this more than a second decision rule is that two parties then hold different books. Between the network's approval and the advice, the issuer does not know that credit has been promised. It may approve more than the account can carry, and a clearing may arrive for an approval it has never heard of. If the design hides that gap, the area is decoration. If it leaves the gap undefined, credit is lost or counted twice.

Words are used as the leaves define them: *leg*, *intake*, *window*, *settlement step*, *approval*, *hold* and *decision log* in `../rules/rules-design.md` §1.1, *barrier* in its §7. Four more are used here:

| Word | Meaning |
|---|---|
| Timer, `T` | How long the network waits for the issuer |
| Late | Of an answer: it takes longer than `T`, or never comes |
| Stand-in answer | The network's own approval or decline of a request whose answer is late |
| Unadvised | Of a stand-in approval: its advice has not arrived |

**Sources.** Two public rule books cover stand-in: Mastercard's *Transaction Processing Rules* (9 June 2026), rules 2.2.2 and 2.3, and Visa's *Core Rules* (13 April 2024), IDs 0004385 and 0005498. They were read as a summary, not as text: a tool answered questions about the page. By that reading a request whose answer is late goes to stand-in, the issuer is liable for every stand-in approval, and there are limits with floors, some accumulated by day. The reading found no timer table in the public Mastercard edition, a reported 10 seconds for point-of-sale requests in the United States at Visa, no accumulated limit for credit cards, and nothing on the advice. So the shape of this area has a public source. The timer's value, the limits, the codes and everything about the advice are house rules of the card year, and none is evidence of what a real network does. Links are in `../rules/stand-in-design.md` §10.

## 2. Criteria

In the project's order.

- **K1, resilience before performance before breadth.** After a kill, the network's limits and the issuer's ignorance must come back exactly as they were.
- **K2, earlier rules versions keep every byte.** Stand-in is one more rules version, the next free number when it lands. Every byte, bit, code and record kind it claims is reserved, zero or rejected below that version.
- **K3, the thinnest complete slice first.** Complete means late answer, limits, advice and its failures.
- **K4, an attack that can fail lands with it**: the one the landing order names (`../card-year-design.md` §6, area 4).
- **K5, state bounded by the run parameters.** No queue of outstanding answers or advices.
- **K6, reach.** A record reaches one slot, and an operator reads only the bytes it owns. Only settlement joins slots.

K6 bites hardest here. `card.network` owns bytes `32..40` of every slot. It cannot read `status`, `open_to_buy`, `window_base` or the decision log, which lie in the issuer's bytes. So it does not know whether an account is open, what it may spend, or whether a request has already been answered.

## 3. The Questions

### Question 1. How can an issuer be late in a run that is a function of one file?

There is no clock, and nothing outside the file can be waited for. Lateness must therefore be written into the stream. The question is in what form, and who compares it with the timer.

**1A. The request carries the answer time.** A `u32` field `answer_ms` in the authorization legs says how many milliseconds the issuer takes to answer this request. The greatest value means never. `T` is a run parameter below that value. `card.network` compares: `answer_ms <= T` is in time, anything else is late. A silent issuer is a stretch of the stream in which the generator gives every request of that issuer the greatest value.

**1B. The issuer has a state.** A record switches an issuer to silent or back. A leg of one account cannot see an issuer's slot, so settlement copies the state into a byte of every account at each step.

**1C. The answer is a record.** The request leaves a mark on the account. Later the stream brings either the issuer's answer or a timer record, and whichever stands first is the answer.

| | 1A, answer time on the request | 1B, issuer state | 1C, answer as a record |
|---|---|---|---|
| Bytes | none in a slot; payload `16..20` of the authorization legs, from `16..32` held for stand-in | a new slot kind, one per issuer, which changes `slot_count`; one byte of AUTH `32..40` | a pending mark per request in AUTH `32..40`; the log is cleared at each TICK and its request numbers are then decided for good, so an answer that crosses a TICK needs a second log |
| Stream | no new record; the generator draws an answer time per request and silent periods per issuer | one new record kind | two new kinds; a third leg for every request, a fourth where the answer comes late; the generator writes the timer records |
| Oracle | one comparison | a state per issuer and its spread | pending requests and their order |
| Invariants | with the ingress: a stand-in answer exactly where the answer was late | silence equal on all accounts of an issuer | no request pending longer than the timer: not visible in the table |
| Attack | all of the timer's edges, to the millisecond | none: silence starts and ends at a TICK, and there is no deadline | all edges, as positions in the file |
| Engine | as it is | as it is | as it is, but the egress record is no longer the approved `AUTH_DECIDE` leg, and V17 needs another form |

1C looks like the real race, but in a file written before the run its winner is fixed as well, by the order the generator chose. 1A leaves the comparison to the pipeline and to the oracle, where it can be wrong. What 1A gives up is that two answers never compete inside the pipeline. The defect "both answered" is excluded by construction and is not attacked. The stand-in answer also takes effect at the request's place in the stream, not `T` later.

1B becomes useful later for something else: a network that stops waiting for an issuer it knows to be down.

**Recommended: 1A.** The field holds the time and never a ready verdict "late", since that would move the comparison into the generator.

### Question 2. From which bytes does the network decide?

It needs its limits for the day and a way to recognise a repeated request, all in AUTH `32..40`.

**2A. Its own counters only.** The network counts what it has itself approved for the account since the last day was closed. It knows nothing of the issuer's books, so it can approve a request the issuer would have refused, for lack of credit or because the account is not open. The limits bound the damage.

| AUTH | Field | Written by |
|---|---|---|
| `32..36` | `standin_sum`, cents approved by stand-in since the last day close | `card.network`; settlement sets it to 0 |
| `36..38` | `network_next`, one more than the highest request number routed | `card.network`, on every accepted `AUTH_DECIDE` |
| `38` | `standin_count`, approvals in `standin_sum` | `card.network`; settlement sets it to 0 |
| `39` | stays reserved | — |

**2B. The same counters, with the day stored beside them.** The network resets them when a leg's timestamp names another day. Settlement is not needed.

**2C. Counters and a copy of the issuer's figures.** At each step settlement writes for each account what the network may still promise: nothing for an account that is not open, otherwise at most its open-to-buy. The network subtracts from it.

| | 2A, own counters | 2B, counters and a day | 2C, a copy of the issuer's figures |
|---|---|---|---|
| Bytes | seven of the eight | two more for the day: nine, unless fields are packed | eight, as two 24-bit sums and `network_next`; no room for a count, and limits must fit 24 bits |
| Stream | nothing more | nothing more | nothing more |
| Oracle | counters, one reset per closed day | a reset by timestamp | a copy per account and step |
| Invariants | limits never exceeded; `network_next = window_next` | the same | the copy equals the issuer's figures at a clean barrier |
| Attack | limits exhausted in a window, over a day and across midnight; approvals the issuer would have refused | a leg with a false timestamp resets the limits | the refusals all but vanish, and with them the case that hurts |
| Engine | as it is; settlement writes bytes `card.network` owns, as it does for payments | as it is | the same, on every account at every step |

2B breaks a rule: a timestamp is recorded and never compared with another record's (`../rules/rules-design.md` §2.2). Under 2A a day ends at the step that closes it, as for payments. The limits then hold between two such steps. When the TICK at midnight is missing, or a request stands behind the TICK that closed the day of its timestamp, one UTC day can hold more approvals than one set of limits allows.

`network_next` is what keeps a repeated request from consuming a limit twice, since the network cannot see the decision log. A late request whose number is below it is a repeat or was overtaken, and the network refuses it without counting. If the request had been answered, the issuer's bytes show that and nothing changes. The field has a second use: both operators count the same legs, each in its own bytes, so `network_next = window_next` must hold at every barrier of every stream.

**Recommended: 2A.** 2C is the natural second step.

### Question 3. What is an advice, and what if it goes missing?

**3A. A leg.** A new record kind `ADVICE`, the third leg of an approval, is addressed to its APPROVAL slot. The generator writes one for each stand-in approval, stamped when the issuer can be reached again. `card.issuer` sets bit 2 of `legs`. The next step then confirms: a request approved by stand-in becomes `OPEN`, with its hold, only when that bit is set. Until then it stays `PENDING`, which already means that a leg is missing.

**3B. A job of settlement.** The step that closes the window tells the issuer itself, by placing the hold.

**3C. A field on the request.** It says after how many steps the advice arrives, or that it never does. Settlement counts down.

| | 3A, a leg | 3B, settlement's job | 3C, a field |
|---|---|---|---|
| Bytes | bit 2 of APPROVAL `legs` | none | payload byte; a countdown in APPROVAL `32..40` |
| Stream | a record kind, the next free one; the generator needs only what it knows, which requests are late and which the model put in egress | nothing | a second field on the request |
| Oracle | a third leg | one more case in the confirm rule | a countdown |
| Invariants | no hold without an advice; an unadvised approval is visible as `PENDING` with response `STANDIN_APPROVED` | a hold for each approval | as 3A, and the countdown |
| Attack | lost, repeated and late are edits of the file, and `mutate` can make them | nothing to attack: an advice cannot be lost | lost and late; a repeat cannot be written |
| Engine | as it is; the wrapper that notes addressed approvals (`../engine/engine-design.md` §4.1) must note this kind too | as it is | the index of approvals that can be due needs a third source |

An advice that leaves the pipeline as an output would need record emission (request 4 of `../engine/engine-design.md` §8). Reading it back would close the loop that `intake-and-settlement.md` rules out.

With 3A the rules for missing and repeated legs already give each failure an outcome:

| Advice | Outcome |
|---|---|
| Lost | The issuer places no hold, and its open-to-buy stays too high. The clearing is posted in full and flagged `NO_APPROVAL`: the issuer owes for what the network approved |
| Repeated | Bit 2 is already set; nothing changes |
| Arrives windows later | The hold is placed by the step that ends the window it arrives in, even if it takes the account beyond its limit |
| Arrives a window or more after the clearing | The approval is `CLEARED` and flagged; the bit is set and no hold is placed |
| Two advices in reverse order | No difference within one window: each has its own slot, and settlement adds sums |
| For a request nobody approved, or one the issuer decided | The bit is set and nothing follows. An advice confirms an approval and never makes one |

**Recommended: 3A, with no healing.** A lost advice stays lost until the clearing. A repair at day close, as if the network sent a daily list, would put a bound on the error. It would also hide the loss from every later barrier, so it should come after the failure has been attacked in the open.

### Question 4. One operator or two?

`../engine/engine-design.md` §8 leaves this open.

**4A. `card.network` alone.** After the routing check it compares the time, tests the limits, counts, and passes its result in the scratch byte it already owns: no route, forward to the issuer, stand-in approves, stand-in declines. `card.issuer` turns that into a log entry and a verdict.

**4B. An operator `card.standin` between network and issuer.** It has its own mask, scratch byte and stage.

| | 4A, one operator | 4B, two |
|---|---|---|
| Bytes | AUTH `32..40`, already in the operator's mask | a mask holds for every slot kind, and payments use all of LEDGER `32..40` in `card.network`; so only the slack `40..48` is left, which is held for the rule added to a running year |
| Stream, oracle | no difference | no difference |
| Invariants | no difference | those that read the counters read them at other offsets |
| Attack | the topology matrix keeps its four partitions | a chain of four has eight partitions; either every version runs the longer chain or the chain depends on the version |
| Engine | as it is; names, masks and chain unchanged | as it is, but every earlier run gets another chain or a second assembly |

**Recommended: 4A.** 4B buys a cleaner name and pays with the bytes of another area.

## 4. Recommended First Slice

One rules version, made of 1A, 2A, 3A and 4A.

**Parameters** of the run, in the manifest of this version only. All values are invented for the card year.

| Parameter | Proposed default |
|---|---|
| `T`, the timer | 2,000 ms; an answer after exactly `T` is in time |
| Greatest amount of one stand-in approval | 20,000 cents |
| Greatest sum per account and day | 50,000 cents |
| Greatest number per account and day | 5 |

**Records.** Both authorization legs carry `answer_ms`, read only on `AUTH_DECIDE`. An `ADVICE` leg carries the account, approval slot and amount of its request, and `card.edge` checks it as it checks a `CLEARING`. The amount of record stays that of the `AUTH_RECORD` leg.

**Intake of `AUTH_DECIDE`.** The first row that applies gives the network's result.

| Case | Result | Counters |
|---|---|---|
| Wrong issuer on the leg | no route, as today | unchanged |
| `answer_ms <= T` | forward; the issuer decides as today | unchanged |
| Request number below `network_next` | stand-in declines | unchanged |
| Amount, sum or count would exceed its limit | stand-in declines | unchanged |
| Otherwise | stand-in approves | `standin_sum` and `standin_count` rise |

In every case `network_next` becomes the greater of itself and the request number plus one, after the test. `card.issuer` first applies its tests for late, repeated and unloggable requests, as today. It then logs response code 5 `STANDIN_APPROVED` or 6 `STANDIN_DECLINED`, and emits the leg for code 5. It does not add to `holds_window`: the log records what was answered, and the hold waits for the advice.

**Settlement.** The confirm rule treats code 5 with bit 2 of `legs` as an approval, code 5 without it as a leg still missing, and code 6 as a decline. A step that closes at least one day sets the two counters to 0 after the approvals.

**Generator.** It draws an answer time per request, with some placed exactly at, one below and one above `T`, and silent periods per issuer. It adds the advices, with a delay. The draws have concerns of their own, so purchases do not move. An advice due after the end of the range is not written and is counted in the manifest.

**Invariants that change or are added**

- V8, V10, V11 and V17 count code 5 as an approval; V8 also asks for bit 2 of `legs`. V16 allows `PENDING` for code 5 without the bit.
- At every barrier of every stream: `network_next = window_next`; `standin_sum` and `standin_count` are within their limits, and one is 0 exactly when the other is.
- At every barrier of a well-formed stream, for each account and UTC day of `request_s`: the approvals with code 5 are within the daily count and sum. This is read from the approvals and not from the counters.
- With the ingress, for a well-formed stream: a request whose window is closed has code 5 or 6 exactly when its answer was late, unless its response is `UNLOGGED`.
- In a well-formed stream `NO_APPROVAL` may be set, but only where the response is code 5.

**Earlier versions.** Masks, chain and egress form stay. A stream in which every answer takes 0 ms has the same ingress bytes as today. Its run must differ from one under the version before only in `network_next` and in the run tag.

**Why this slice.** It needs no request of `../engine/engine-design.md` §8, no slot kind and no new leg on ordinary requests, and it contains every failure the landing order names.

**What is given up**

- Two answers never compete inside the pipeline.
- A late issuer's own decision leaves no trace: it learns only what the advice says.
- An advice takes effect at the next settlement step, so decisions later in the same window do not see it.
- Stand-in declines are not advised, since they would change nothing in the issuer's books.
- One code covers all three limits, so the table does not say which one refused.
- A request beyond the log's sixteen entries may consume a limit although its response is `UNLOGGED`. The error is on the side of fewer approvals and ends with the day.

**What follows it,** each a version of its own: limits that know the issuer's figures (2C); repair of lost advices; a network that stops waiting for an issuer known to be silent, or stops standing in for it (1B); limits by how the card was read, with area 10. The area of the approval's life must say what a reversal or an expiry does to an unadvised approval, and it shares `legs`, the free response codes and the next record kinds with this one. Whichever lands second takes what is left.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Timer | answer times 0, `T − 1`, `T`, `T + 1` and never |
| Silence | shorter than a window; across a TICK; across midnight; across a cycle close; ending in the middle of a burst |
| Limits | one amount at and one cent above its limit; a sum that ends exactly on the limit and one cent above; the fifth and sixth approval; all of it within one window; the last request before midnight and the first after it |
| Disagreement | stand-in approves for an account without credit and for one that is not open; stand-in declines what the issuer would have approved |
| Advice | lost; repeated in the same and in a later window; one window before and one after the clearing; before its own request; for a request the issuer approved, and for one it declined |
| Repeats | a late request repeated in the same and in a later window, which must count once |
| Kill | directly after the commit of an image that holds counters above 0 and an unadvised approval |

**How it could pass while the feature is wrong**

1. **Every look at the counters finds zeros.** In a well-formed stream each CHECKPOINT follows the TICK at 00:00, whose step has just reset them. Limit invariants would then hold for a network without limits, and a restart that loses the counters would survive every kill. *Prevention:* streams with a CHECKPOINT in the middle of a day and in the middle of a silence, the aimed kill above, and the invariant that sums approvals instead of reading counters. A coverage floor requires a compared barrier with `standin_count` above 0.
2. **The edits land where they change nothing.** An advice moved within its window, or exchanged with a neighbour, has no effect under any implementation. An issuer that decided every late request itself would also often give the network's answer, and egress does not say who answered. *Prevention:* an advice edit counts as landed only when it crosses a TICK or the clearing. The coverage floor requires both kinds of disagreement, and for each of the three limits a request that this limit alone refuses.

Agreement at the deadline between pipeline and oracle could also be a shared misreading of "late". The timer cases therefore carry expected values written by hand. Planted defects to be caught: `<` for `<=` at the timer; a hold without an advice; counters that settlement does not reset; a repeat that counts twice; an advice kind the settlement index does not note.

## 6. What Only Julian Can Decide

1. **May stand-in be built with the shape that the public rules give it, read as a summary only, and with house rules for every value and for the advice?** Recommended: yes, shown as "simplified", with the values labelled as invented. Reading the text of the rules later can change the numbers and add checks.
2. **Is it enough that the race between a late answer and the network is a comparison of times, and not two records competing?** Recommended: yes. In a file written before the run, the order of two records is a comparison made earlier by the generator.
3. **Should the network stand in blind, so that it may approve for an account that has no credit or is not open?** Recommended: yes, up to the daily limit. The disagreement is what the area is about.
4. **Should a lost advice stay lost until the clearing arrives?** Recommended: yes in the first slice, with a daily repair as a later version.
5. **Are 2,000 ms, $200 per request, $500 and five approvals per account and day acceptable as defaults?** Recommended: yes, as run parameters, so that no attack depends on them.
