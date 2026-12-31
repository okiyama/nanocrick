# stand-in completed — Examples That Wait for Other Rules

Design: `stand-in-complete-design.md` §17. These cases need rules that this tree does not have: the reversal (rules version 7, branch `cc/v7-text`, `approval-parts-design.md`) and a check of how the card was presented (rules version 10, branch `cc/fop-text`, `front-of-path-design.md`). They bind nothing here. When those rules stand in this tree, each case is to be played on models that have all of them, and becomes an example of the file that then owns it.

**How far each is checked.** T1 to T6 have no stand-in. The model of version 7 gives their values. T7 to T14 were worked out by hand from the two texts, and no program has played them. So was U1.

**Common to all:** the parameters of `stand-in-complete-examples.md`; account 0 with a limit of 50,000; one purchase of 20,000 at 1 January 09:30, request 0, APPROVAL slot 7. `REVERSAL` states the total taken back so far, here 20,000. `state` 5 is `REVERSED`. In `legs`, 1 is the record leg, 4 the report and 32 a reversal.

## A shop that hears nothing takes its request back

The source gives the shop's side a general duty: when the answer cannot be delivered, the request is reversed in full. In T1 to T6 the issuer answered in time and the answer was lost on the way to the shop.

| Case | What happens | After the step | Rule at work |
|---|---|---|---|
| T1 | reversal at 09:30:40 | 10:00: `state` 5, `legs` `1 + 32 = 33`, `hold` 0, `settled_s` 122,400; 50,000 left | the hold is opened and freed in one step |
| T2 | reversal at 10:20 | 10:00: `OPEN`, `hold` 20,000, 30,000 left. 11:00: `state` 5, `hold` 0, `settled_s` 126,000; 50,000 left | freed one step later |
| T3 | the reversal overtakes the request: 09:30, and the request 09:31 | 10:00: as T1 | the reversal waits on the approval's slot |
| T4 | the reversal is lost | the hold stands until its term ends: 9 January 00:00, `state` 4, 50,000 left | nothing else frees it |
| T5 | T1, and the shop charges all the same on 3 January 12:20 | 13:00: `state` 5, `posted` 20,000, `flags` `4 + 2 = 6`; the account owes 20,000 | a charge always posts, and is flagged: nothing was left to claim |
| T6 | the issuer had refused, and the shop reverses | 10:00: `state` 3, `response` 2, `hold` 0 | there is nothing to free |

## The network answered, and the shop heard nothing

The issuer is silent or late. The network approves and counts 20,000, and its answer does not reach the shop.

| Case | What happens | What has to come out | The need |
|---|---|---|---|
| T7 | reversal at 09:30:40; no report yet | 10:00: `PENDING`, `response` 6, `legs` 33, `hold` 0. Report at 10:30. 11:00: `state` 5, `legs` `1 + 4 + 32 = 37`, `hold` 0; 50,000 left throughout | a reversal before the report waits; the report must not leave a hold behind |
| T8 | report at 10:30, reversal at 11:20 | 11:00: `OPEN`, 20,000 held. 12:00: `state` 5, `hold` 0 | `REVERSED` also with `response` 6 |
| T9 | late yes at 09:30:09, reversal at 09:30:40 | until 10:00 the 20,000 are reserved: a request for 40,000 at 09:40 is refused. 10:00: `state` 5, `response` 12, `hold` 0; 50,000 left | `REVERSED` also with `response` 12; `recon_breaks` stays 0, since the late yes and the record agree |
| T10 | the network refused (`response` 7); the shop, told nothing, reverses | `DECLINED`, `hold` 0 | nothing |
| T11 | as T7, and an answer in time to another request ends the block at midnight before any report | 2 January 00:00: `flags` 32, one break. Report on 2 January 09:30. 10:00: `state` 5, `flags` 32 | the mark and `REVERSED` stand together: an invariant that wants `flags` 0 on a reversed approval has to leave bit 5 out |
| T12 | approved beyond the log (S84): the shop hears nothing in any case, and reverses | `DECLINED`, `response` 15, `hold` 0. The block still ends with a break | a reversal does not mend the count |

**The network's count does not go back.** After T7 the block still counts 1 and 20,000, so `50,000 − 20,000 = 30,000` is left for day 1. The limits bound what the network promised in the issuer's name. A shop that takes a purchase back gives the promise up, and the network could count it back; nothing read says that it does. The error is towards fewer approvals and ends with the block.

| Case | What happens | What has to come out |
|---|---|---|
| T13 | the shop hears nothing, reverses, and asks again as request 1 at 09:35, late as well | the network counts both: 40,000 on day 1. The reversal of request 0 frees only request 0 |
| T14 | the shop hears nothing and does not reverse; no report comes either | `PENDING` for good, marked at the end of the block. No hold, so nothing to free |

## A failed check while the issuer is silent

| Case | What happens | What has to come out |
|---|---|---|
| U1 | the value that proves the card is wrong, in a request with an `answer_ms` of 9,000; nine seconds later a late answer names it all the same | the request is a dead letter, reason 11, before the network or the issuer sees it. No log entry, no count, no sum, no block, and its number stays free. The late answer finds entry 0: no effect, as when nothing was asked (S82). After the step no hold |

An open block is not marked by such a request, in time or late: nobody answered it. The genuine request with the same number is answered as if nothing had come before it, and in time it marks.
