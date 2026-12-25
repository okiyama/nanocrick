# FORKS: rules versions 4 and 5, model A

Written from `rules-specs.md` and `approval-life-specs.md` before the examples file was opened. "Impl." is the reading `model.py` takes.
Inputs use `A = 2`, `N = 4`, one approval of 30,000 cents decided and recorded on 1 January 09:30, confirmed by the 10:00 TICK, `HOLD_DAYS = 7`, unless they say otherwise.

## The text contradicts itself or leaves a gap

| # | Place | Reading 1 | Reading 2 | Impl. | Input on which they differ |
|---|---|---|---|---|---|
| F1 | **`STMT-027` against `LIFE-076` with `STMT-018`, `R = 5`.** `STMT-027` names no version, is not in the table of replaced lines, and so holds | `STATEMENT.purchases` is the sum of the amounts `d` posted since the last statement (`LIFE-076`, `STMT-018`) | It is "the sum of `APPROVAL.posted` over exactly those approvals ... that were posted by settlement steps after" the last statement, which takes the whole `posted` of an approval again for each cycle in which a part posts | 1; reading 2 also breaks `INV-003` | Cycle day 1, `DAYS = 60`. Part 0 of 10,000 (`more` 1) on 1 January, part 1 of 5,000 (`more` 0) on 3 January. Second statement: 5,000 or 15,000 |
| F2 | **`STMT-025` against `LIFE-077`, `R = 5`.** `STMT-025` is not replaced either: every clearing the step posts is included in `purchase_count` | One count per approval and step | One count per clearing | 1, `LIFE-077` says "however many parts" | Parts 0 and 1 between two TICKs, cycle close after: `purchase_count` 1 or 2 |
| F3 | `INV-019`, `INV-020` forbid a checker to report the clean-barrier invariants V14, V15, V16, V21 at an unclean one. `LIFE-107`, `-109` and `-112` are clean-only as well and are not named | They too are not reported, since the predicate itself says "at a clean barrier" | A checker without the stream may report them | 1 | An accepted `CLEARING` of a part directly before a CHECKPOINT: `posted < clearing_amount`, `LIFE-109` |
| F4 | `INV-021` says which invariants a checker evaluates from one table. Only its parameter list is replaced (`LIFE-116`); no line says which of `LIFE-100` to `-115` must be evaluated from one table | All but `-101`, `-102` (need an earlier table) and the three clean-only ones | Free to the program | 1 (checker only, no table differs) | None in a table |
| F5 | The table lets `SETTLE-032` to `-047` hold in version 4 "for states 0, 1 and 3; state 4 is added", and `LIFE-073` says the same. State 2, and state 4 already posted, are named by no post line | Nothing more is posted: every post line asks for `posted` 0 | Undefined | 1 | A second `CLEARING` after the first posted: the line `AUTH-046` already ignores it, so no stream shows it |

## The text decides, but a reader could go the other way

| # | Place | Reading 1 | Reading 2 | Impl. | Input on which they differ |
|---|---|---|---|---|---|
| F6 | `LIFE-057`: the term is counted on stored, truncated seconds | `now - settled_s` | Elapsed nanoseconds | 1 | Confirming TICK 2 January 00:00:00.9, TICK 9 January 00:00:00.0: stored difference 604,800, elapsed 604,799.1 s. `EXPIRED` or `OPEN` |
| F7 | `LIFE-057`: start of the term | The step that confirmed | `request_s` | 1 (`-064`, `-066`) | Request 1 January 23:30, HOLD 7: at the 9 January TICK both expire; with the confirm delayed to a TICK on 5 January, 1 stays open to 12 January |
| F8 | `LIFE-082`: `AFTER_END` on an approval that never had one. State 0 becomes 2 with the first part, so the second part of the same clearing is "after the end" | flags 5 | flags 1; there was no approval that could end | 1, literal. State 3 with two parts keeps flags 1 although "ended" includes state 3 | No `AUTH_DECIDE`, part 0 (`more` 1), TICK, part 1, TICK: 5 or 1 |
| F9 | `LIFE-082`: a second final part, or any part after the final one, taken in the same window as the first | No `AFTER_END`: the state before the rule is `OPEN` | `AFTER_END`, since a clearing followed the final one | 1. So `flags` depend on where a TICK falls, and only `legs` bit 3 shows it always | Two final parts of 10,000: one window, flags 0; two windows, flags 4 |
| F10 | Full reversal and a clearing of 10,000 in one window | `CLEARED`, flags 2: the post rule is before the release rule | `REVERSED`, flags 6, as when a TICK lies between them | 1 (`LIFE-054`, `-088`) | As stated |
| F11 | `LIFE-088`, `-090`: a non-final part that uses the whole of what stands | Ends the approval, state 2, `legs` bit 2 clear | Stays `OPEN` with `hold` 0 until a final part | 1 (`LIFE-106` forbids 2) | Part 0 of 30,000 with `more` 1 |
| F12 | `LIFE-079`: a non-final part posted to a `PENDING` approval, whose `AUTH_RECORD` comes later | Stays 2 with `NO_APPROVAL`, no hold ever | Confirmed later, hold for the rest | 1 | Part 0 of 5,000 before the request, TICK, then the request: state 2, no hold of 25,000 although the decision was approved |
| F13 | `LIFE-058`, `-059`, `-060` each repeat the condition that `-057` and `-060` switch off (`state` 1, old `settled_s`). `SETTLE-056` says this for the post rule in version 4; in versions 4 and 5 nothing says it for expiry, nor in version 5 for release | All conditions on the slot as the rule before left it | One after the other | 1 (from "as the rule before left it", `LIFE-053`, `-054`) | Any expiry: hold 0, or hold still 30,000 |
| F14 | `SETTLE-030`: "create the hold for the full `request_amount` at the effective TICK", with a reversal already received | True inside the step; after the TICK `hold` is what the release rule left | `hold` = 30,000 after the TICK, released at the next one | 1 | Reversal of 10,000 before the 10:00 TICK: hold 20,000 or 30,000 |
| F15 | `LIFE-094`: a reversal after the approval was cleared or expired | Sets `OVER_CLEARED` with nothing posted; `settled_s` stays (`-097`) | No change to an ended approval | 1 | Clearing of 30,000 posted, reversal of 1 later: flags 2 or 0 |
| F16 | `LIFE-048`, reversal of a declined or never requested approval | Stored, no other effect | Ignored | 1 | Reversal of 10,000 for an unused slot: `reversed_amount` 10,000, `legs` 16 |
| F17 | `LIFE-118`: "cleared for more" when a part arrives twice with two amounts | The amount taken | The sum of accepted records | 1 | Part 0 of 20,000 twice: 20,000 or 40,000 against 30,000 |

Contradictions or gaps in the text: 5 (F1 to F5). Readings the text decides: 12.

## What agrees

`selftest.py`: hand-computed cases, with worked examples of `rules-specs.md` run at every version they can hold at; the CRCs and bytes of `LIFE-028` to `-030` are right.
`fuzz.py 1 250` (`fuzz.log`): on 250 random streams with disorder, missing legs, repeats and missing TICKs, no violation of the invariants in `invariants.py`, nor of `LIFE-008`, `-009`, `-098`, `-099`, `-118`. Not looked at: `INV-031`, `-034`, `-036`, `-037` (past-due marks and late fees, unchanged by versions 4 and 5).
