# FORKS: places where the text of rules version 4 admits two readings or leaves a case open (model A)

Written from `rules-specs.md` and `mid-year-rule-specs.md` only, before `mid-year-rule-examples.md` was opened. `R = 4`
unless stated. "Impl." is the reading of `model.py`. LS(x) is an accepted `LIMIT_SET` of x, D(n) an accepted
`AUTH_DECIDE` for request n with the right issuer on an open account with funds. Account 0, base 0.

## Forks that change bytes or the outcome of a program

| # | Place | Reading 1 | Reading 2 | Input on which they differ | Impl. |
|---|---|---|---|---|---|
| L1 | `SWITCH-011`, "a data record (`status_flag = 0x01`) with `category_code` 6 stands, accepted or not": does a record that fails a host check count (bad CRC, layout 7)? | Yes: only the two bytes are looked at | No: `WIRE-157` and others write "data record that passes every host check", and a damaged record is no `LIMIT_SET` | A record with those two bytes and a wrong CRC, then CHECKPOINT 1; change asked at 1: refused (1), done (2) | 1 |
| L2 | `SWITCH-011` against `SWITCH-003`: the *early barrier* of the Words allows a change after a rejected `LIMIT_SET`, the program must refuse it | `SWITCH-001` to `-008` also bind there, reachable only by a pipeline driven without the program | The refusal narrows what an early barrier is | LS(0), which is dead-lettered, then CHECKPOINT 1 | 1; `switched` can do it, `changed_run` refuses |
| L3 | `SWITCH-010`: are "accepted" CHECKPOINTs judged with the stream's `R = 4` over the whole stream, those after END_OF_STREAM included? | A CHECKPOINT after an accepted END_OF_STREAM is never applied, so it is not accepted: refuse | Every CHECKPOINT that passes the host checks | TICK, END_OF_STREAM, CHECKPOINT 5; change asked at 5 | 1 (`WIRE-063`) |
| L4 | `SWITCH-009` to `-011` name only "`R = 3` on a stream of 4" | A request for `R = 1` or `2`, or for `R = 4` on a stream of 3, is outside the lines | It must be refused too | "apply this stream of 4 with `R = 2` up to 1" | The model refuses streams that are not 4 and offers no other version |
| L5 | *Changed run*, "`RUN_TAG` included": the tag comes from the manifest, and the manifest states the version | The tag is the one of the `R = 4` manifest in both parts | A run whose first part has a manifest of its own with `rules_version` 3 has another tag, so byte 0 to 7 of WORLD differ at every early barrier and `SWITCH-001` fails | Any stream with one TICK | 1, by the words |

## Cases the text decides, but where a reader with the plain idea "N requests per cycle" goes wrong

| # | Place | What the text gives | The other expectation | Input |
|---|---|---|---|---|
| L6 | `AUTH-061`: a fresh, lower number that arrives late | Refused, code 5, although the count is below the limit | It is a request like any other: counted, approved | LS(5) D(3) D(1): log `0x1050` against `0x1010` |
| L7 | `AUTH-059`, `-062`: a request decided before the limit was set and delivered again after it | Counted: `limit_next` is still 0. The redelivery uses up the limit | A redelivery is never counted (as it is not once the limit stands) | D(0) LS(1) D(0) D(1): request 1 gets 5 against 1; count 1 either way |
| L8 | `AUTH-059`, `-062`: numbers more than 15 past the base, or below the base | Counted, although they get no decision | Only decided requests count | LS(1) D(16) D(17): `cycle_requests` 1, `limit_next` 18 against 0, 0 |
| L9 | `AUTH-065`: requests refused for route, status or funds | Counted | Only approved ones count | LS(1), D(0) with a wrong issuer, D(1): 5 against 1 |
| L10 | `AUTH-056`: requests of the running cycle before the limit was set | Not counted; a limit set in mid-cycle allows its full number | Counted | D(0) D(1) LS(1) D(2): 1 against 5 |
| L11 | `AUTH-057`: a second `LIMIT_SET` | Accepted and without effect, not dead-lettered; a limit can be neither changed nor removed | It replaces the first | LS(1) LS(2) D(0) D(1): 5 against 1 |
| L12 | `AUTH-059` at `status` 0, `STMT-006`: an account never opened | Its requests count and no cycle ever resets the count | No count before opening | LS(1) D(0), then `ACCOUNT_OPEN`, D(1): 5 against 1 |
| L13 | `STMT-102`: a request stamped after midnight that stands before the TICK of midnight | Counted for the closing cycle, by position | By timestamp | cycle day 1: LS(1), D(0) stamped 2 January 00:00:05, TICK 2 January 00:00, D(1): 1 against 5 |

## Gaps with no visible effect in any stream

| # | Place | Gap | Impl. |
|---|---|---|---|
| L14 | `AUTH-061` to `-063` | `cycle_requests > request_limit` is covered by no line. No stream reaches it; a table handed in could | stops with an error |
| L15 | `STMT-104` against a step that closes several cycles of an account | "The cycle that this step closes" is not one cycle. The count is written nowhere, so nothing shows | the count goes to 0 once for each close |
| L16 | `SETTLE-009` | The order of the step does not name the reset of the count. Nothing in the step reads it | at the cycle close |
| L17 | `INV-041`, second half | It does not say `n < N` for entries of `decision_log`, as `SETTLE-059` and `INV-017` do. An entry with `window_base + i >= N` is an error in any case, but only by other invariants if its code is 5 and `n < limit_next` | as written |
| L18 | `SWITCH-007` | A part stopped before it has committed a table: the first part has "a table the run committed" only after its first CHECKPOINT. `INV-028` (start again from the first record) must be read into it; the second part resumes from `E` | that |

## Where the specs cannot be read alone

| # | Place | What is missing |
|---|---|---|
| L19 | `SWITCH-017` | The runs N1 to N5 are defined only in `mid-year-rule-design.md` §8.1. The line cannot be met or tested from the specs. Not modelled |
| L20 | `INV-039` to `-043` | They are numbered V26 to V30 "in that order" by the design; the lines themselves suffice |

Not modelled: `SWITCH-012` to `-018` (they bind a report), `INV-044` and `-045` beyond the choice of V26 to V30 by `R`, `WIRE-013` and
`WIRE-143` (manifests).
