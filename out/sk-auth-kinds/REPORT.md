# Kinds of authorization: report on the decision draft

**The section "Revision" at the end is the present state. Where the parts above it differ, it holds** (questions, bytes, the refund announcement, `mcc`).

**No engine change is needed** (`crates/**`, `conformance/**`). This rests on reading the card year's engine design, not on code or a build.

- Draft: `/home/julian/Projects/nanocrick-sk-auth-kinds/docs/intent/gym/card-year/decisions/authorization-kinds.md`
- Branch `cc/sk-auth-kinds`, commit `18b6780a`, base `c73a4fde`. Not pushed. One file, documents only.

## Findings that matter most

1. **Version 4's start of term already gives the manual's calendar count.** Confirming step plus T days, ended at a day-closing step, is the end of calendar day D + T for every request whose legs arrive in its own window, with a TICK at each midnight. Checked over 5,760 combinations of time of day, settlement period (15 min to 1 day) and term (1, 5, 7, 30): none differs. It differs only for late legs, late advices and missing TICKs. So nothing has to move, and a second way to count is not needed. The count takes the approval day as day zero; the only text found for that is a debit example.
2. **An extending request should join the first approval** (its amount moves there, the term starts again), not keep a hold of its own.
3. **Settlement must confirm and join all approvals of an account before it posts to, releases or expires any.** Otherwise an extension in the last window comes too late (E4). Version 7's text does all steps per approval. This has no effect on earlier versions' results, by reasoning, not by a run.
4. **The issuer's part of the APPROVAL slot is full.** The draft reuses `mcc` on extending requests to hold the number of the first approval, and takes the last two free bits of `legs`.
5. **A single-use virtual card and an extension collide** (tokens area). That draft has to say what happens.

## Questions and recommendations

| # | Question, short | Recommended | Rests on |
|---|---|---|---|
| 1 | Mark for estimate or final, 30 and 7 days | yes | rules 2.5.1, 2.7, 2.8 |
| 2 | No mark means final | yes | house rule |
| 3 | Term counted from the recording step, not from the message's date | yes | cases S1 to S6; day-zero count to be confirmed |
| 4 | An estimate can be extended, by 0 or by an amount | yes | 2.9 |
| 5 | An extension starts 30 days anew for the whole amount | yes | 2.9, 3.15.1 |
| 6 | No limit on how often | yes | none found |
| 7 | Extension by 0 approved although over the limit | yes | **no source**; case Z3 |
| 8 | With nothing to extend, it stands by itself | yes | 2.8, and the answer already given; price in E3 |
| 9 | Only estimates can be extended | yes | 2.9 |
| 10 | Only by the same merchant | yes | **house rule** |
| 11 | An extension counts against the request limit | yes | case L4 |
| 12 | Stand-in may approve one | yes | no exception found |
| 13 | A final request claimed for another amount: posted, marked only when more | yes | 2.7, 3.15.1 |
| 14 | A refund can be announced, pending for 5 days | yes | 2.8, 2.13.1, 2.13.2 |
| 15 | The announcement gets no answer | yes, stated departure | house rule |
| 16 | It does not raise the available credit | yes | 2.13.2 |
| 17 | It does not prevent a late fee | yes | **no source**; cases R6, R7 |
| 18 | A refund nobody announced is credited | yes | 12 CFR 1026.12(e)(2); the manual contradicts itself |
| 19 | No partial approvals | yes | 2.12 does not name credit cards |
| 20 | Tips above the approval stay marked | yes, stated | 3.3.1, US section |
| 21 | Fuel: 1 dollar is held as 1 dollar | yes, stated | 4.10.1 |
| 22 | Offline sale treated as final | yes | 2.7, 2.8 |
| 23 | No change into this version in mid-year | yes | the project alone; possible in principle |

First for a specialist: 7, 8, 17, 10, then the day count in 3.

## Room: needed, and found free. Nothing is claimed

| Need | Found free after versions 6 to 12 as planned |
|---|---|
| 1 record kind (refund announcement) | 12 and up; tokens want one too |
| 3 payload bytes on the authorization legs | `33..64`, held for tokens |
| 2 bits of APPROVAL `legs` | bits 6 and 7, **the last two** |
| 2 bytes at intake on an extending request's own slot | none; `mcc` (`2..4`) gives way there |
| 4 bytes at settlement on APPROVAL (`added_amount`) | `36..40`, the last not held |
| 1 APPROVAL state, 1 bit of `flags` | state 6, bit 3 |
| REFUND slot: 1 bit, 12 bytes, 3 states | `20..28`, `60..64`, `legs` bits, `state` values |
| 2 run parameters | `ESTIMATE_DAYS` 30, `REFUND_DAYS` 5 |
| Response code, mask, operator, slot kind, AUTH, LEDGER, STATEMENT | none needed |

The areas are drafts or texts in work; the front of the path had no committed text when I looked, so its bytes are from its rulings.

## How each source was read

| Source | How |
|---|---|
| Transaction Processing Rules, 9 June 2026 | the text file, rules 2.5 to 2.13.2, 3.3.1, 3.14, 3.14.1, 3.15, 3.15.1, 4.10.1, 4.10.2, and the US sections of chapters 2 and 3. Not the whole manual |
| 12 CFR 1026.12, 1026.56, Supplement I | eCFR, issue 2026-12-22, fetched as XML. 1026.56 was read, 1026.12 for (e). Supplement I: the comments cited were read. 1026.12 and Supplement I have the registry's SHA-256; 1026.56 (`071d7abb37980538c11d4fa83014ef304b4d8378fd578545956c6692e3b9887d`) is not in the registry |
| 12 CFR Part 1026, whole | searched for "hold" and "authorization" only. No length for a credit hold found |

## To fetch by hand

- The network's Chargeback Guide (authorization-related and late-presentment sections). Not opened, no attempt to download it. Only the chargebacks area waits for it.

The first request for 1026.56 was answered with "too many requests" (429); one retry after a pause succeeded.

## Rested on and not verified

- How issuers really answer an extension by 0, an extension they cannot match, or one for an account over its limit.
- That the manual's 30 days count the approval day as day zero for credit.
- That the network has no greatest number of extensions: none in the rules read.
- That no program relies on `mcc` of an approval slot: the rules say it is carried and not interpreted. A search of the Rust sources by name showed only layouts, copies and tests in the part of the output I read (30 lines); it is no proof.
- That confirming first changes no earlier result: by reasoning.
- The generator's rates are invented.

## Checked

- A scratch model of one account gave the figures of the version 7 table (nine examples, as final and as estimate), of case Z3, and of the recommended outcomes of E1 to E8. S1 to S6 were computed from the formula. The other cases and the columns of rejected options were worked by hand. The model is not in the repository.
- No build or test was run; nothing but one document changed.

## What the neighbours must know

- **Reversal and parts:** V8 (an open approval has no flag), V30 (`settled_s` never moves) and "stands at" need a form that a later version can widen.
- **Stand-in:** an `ADVICE` of 0 from this version on; VS2 then holds in one direction only.
- **Refunds:** `state` needs room for pending, refused and lapsed; a clearing credits from each of them.
- **Front of the path:** an extension brings no proof of presentation and must not be refused for that.
- **Tokens:** see finding 5.
- **Limits by entry method:** `mcc` must not be read from an extending request's slot.

## Revision

Commit `12048751` on `cc/sk-auth-kinds`, not pushed. Still no engine change; this time the masks and the engine's check of them were read in the code (`crates/nanocrick-core/src/pipeline/mod.rs`, `exec.rs`; `gym/card-year/src/ops/`, with `limit.rs` from `cc/v5`). Nothing was built.

### Each finding

| Finding | Checked how | What was done |
|---|---|---|
| 1, the hold beside the claim | rule 2.9 reread: the claim carries the first identifiers, items 2 and 3 have the issuer match all approvals and release the rest. The case gives −28,000 as the reviewer says | **Taken, with another rule than his.** His release at midnight after a final part leaves three gaps: parts (W3), a claim that overtakes the extension's record (W7), a cancellation (W9). New: the numbers of a purchase settle with each other in every step, and a final part closes all. 15 cases by hand, W1 to W15 |
| 1, "E5 stays as is" (extension after a final part) | rule 2.10.1.1: after the final part the authorization is closed | **Not taken.** The hold could never be claimed under the first number, and it is the same picture as an extension whose record comes late (W7). Now nothing is held (W8) |
| 2, raise `request_amount` | against version 7: a reversal names the total reversed so far, taken from the raised amount; five cases. A repeated record writes nothing; `recon_breaks` reads before the join | **Taken.** One thing differs: the amount *moves*, so the extension's own `request_amount` becomes 0, and an estimate that ends keeps only what was used. His formula for the original amount (raised less the finished requests) does not hold then; the ingress is needed |
| 3, refund announcement | rules 2.8, 2.13.1, 2.13.2, 3.3.1, 3.14.1 | **Taken.** Left out with four reasons; both rules named; a refund is credited with or without an authorization (item 445) |
| 4, `mcc` | — | **Taken.** Number at APPROVAL `44..46` |
| 5, endless renewal | manual: no greatest number and no longest time in rules 2.5 to 2.13, 3.3.1, 3.15.1; a search of the whole text for "incremental" and "additional authorization" found none either. **Confirmed** | Three options with four cases. **Differs from the reviewer**, who would accept none: recommended is 90 days in all, a run parameter |
| 6, 8, 9, 10, 15, 16, 17 | — | Taken: the false sentence, whose calendar (T1, T2), "at the latest", wrong late marks as a need of chargebacks, rule 2.2, the year, the note about the model |
| 7, day zero in 2.13 | read | Taken |
| 11 | — | Falls away with the announcement |
| 12 a to d | each run in the model | a: stands by itself; b: settled when the record comes, one gap left (below); c: 0 held (W10); d: the flag now stands only on finished requests |
| 13, 14 | — | Taken: transitions listed; "card on file" |
| Question 10, merchant compared | rule 2.9 matches by identifiers; version 7 does not interpret the merchant of a clearing or reversal | **Turned round:** not compared. His own case 5 shows the hold that a false mismatch leaves |

Items of the triage: 62, claims above and below the amount are in the generator's ordinary traffic; 88, both terms have the manual as source; 445, see 3.

### Questions, new and old

| New | Question, short | Recommended | Old |
|---|---|---|---|
| 1 | Mark for estimate or final, 30 and 7 days; no mark is final | yes | 1, 2 |
| 2 | An estimate can be extended, by 0 or an amount | yes | 4, 5, 9 |
| 3 | Extension by 0 approved although over the limit | yes, **no source** | 7 |
| 4 | After the end, kept as an approval of its own | yes | 8 |
| 5 | A claim uses up what is held for the purchase under its other numbers | yes, rule 2.9 | new |
| 6 | "Approved" is told although nothing is held or extended | yes, stated | new |
| 7 | A hold ends after 90 days in all | yes, **no source** | 6, turned round |
| 8 | The merchant is not compared | yes | 10, turned round |
| 9 | An extension counts against the request limit | yes | 11 |
| 10 | Single-use virtual card: extended in time, not in amount | yes, **no source** | new |
| 11 | Refund announcement left out | yes, stated | 14, turned round |
| 12 | The approval day is day zero | yes | 3 |
| 13 | The day is the UTC day | yes, stated | new |

Now text and no question: old 12 (stand-in), 13 (final amount differs), 18 (follows from 11), 19 to 22 (four things left out, listed for the specialist), 23 (no change in mid-year). Old 15 to 17 are gone. The count is 13, not 12: the reviewer's eight, his four, less one (6 and "longest life" are the same question), plus day zero and the calendar.

### Room needed now

| Need | Place |
|---|---|
| Payload of the authorization legs, 3 bytes | `33..36` |
| APPROVAL `legs` | bits 6 and 7 |
| First approval's number on an extending request, 2 bytes | APPROVAL `44..46`, **written by `card.limit`**, whose mask is `40..48`. No mask or chain change. `NC-GYM-CARD-ENGINE-OPS-063` and `-064` have to be bounded |
| **New:** day of the first confirmation, 2 bytes | APPROVAL `46..48`, written by settlement. If refused, the limit falls back to a count of renewals, which needs no byte |
| State, flag | 6 `SERVED`; bit 3 `UNMATCHED` |
| Parameters | `ESTIMATE_DAYS` 30, `ESTIMATE_LIFE_DAYS` 90 |
| Given back | record kind 13; REFUND bytes, bit and states; APPROVAL `36..40`; `mcc` |

### Not closed, and why

- **A claim under an extension's own number before that extension's record.** The slot does not say yet whose it is. Free is −18,000 until the record comes, then right; if it never comes, until the first term ends. No rule can close it with what a slot holds.
- **A cancellation of a first request whose record never arrives** leaves a waiting extension held to its own end. Nothing is posted there.
- **`AFTER_END` on three kinds of claim that the manual calls in time** (late record, late advice, the 90 days). Chargebacks has to deal with it.
- **How real issuers act** on an extension by 0, over the limit, or on a single-use card; whose calendar counts. For the specialist.
- **The 90 days** are invented.

### Checked

- A scratch model of the revised rules: the figures of cases W1 to W15 except W6b, X1, X3, Z3, N1 with and without the limit, and the five reversal cases came from it and agree with the hand work. The columns of rejected options, O, U, T and N2 were worked by hand.
- 18,000 random streams (extensions within the term, after it, and of a final request; late records, parts, reversals, claims under any number): no hold above what was approved less claims and reversals once all records were in, none after a final part. With the settling or the closing taken out of the model, the check fails at once. Taking out the zeroing of an ended estimate fails only in the streams after the term, as it should.
- The model does not cover stand-in, tokens, disputes or the checks of `card.edge`. No Rust was run.

