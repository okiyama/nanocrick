# FORKS: stand-in (rules version 4), model A

Written from `stand-in-specs.md` and `rules-specs.md` alone, before `stand-in-examples.md` was opened. "Taken" is what
`model.py` does. A name in capitals is the switch (`Model(params, alt=(NAME,))`) that turns the other reading on; the
self-test shows for each that the input separates the two readings. `t` is `STANDIN_TIMER_MS`, limits are the defaults,
the account is open and requests are routed unless said otherwise.

## A. Two readings of one rule

| # | Place | Taken | Other reading | Input on which they differ | Does the text decide? |
|---|---|---|---|---|---|
| A1 | `-042`, `-052`, `-053`: a late request beyond the log (`n - window_base >= 16`) that stand-in approves | It uses up the day's sum and count although it is never logged, never emitted and ends as 15 / `DECLINED` | Only a logged approval counts (BEYOND_FREE) | First request is n = 16, 70 cents, late: `standin_sum` 70, `standin_count` 1; or 0, 0 | Yes, `-052`. It is surprising: an approval nobody is told of eats the limit |
| A2 | `-045`: which requests raise `network_next` | Every accepted `AUTH_DECIDE` | Only those the network answered (NEXT_ONLY_LATE) | n = 1 in time, then n = 0 late: 6; or 5 | Yes, "in time or late" |
| A3 | `-045`: an unrouted request | Raises it | Does not (NEXT_ROUTED) | n = 1 to a wrong issuer, then n = 0 late: 6; or 5 | Yes, "routed or not" |
| A4 | `-037`: a late request below `network_next` that was never seen | Stand-in declines, code 6, logged | Declines only true repeats (GAP_OK) | n = 1 late, then n = 0 late, 10 cents each: entry 0 is 6; or 5 | Yes, `-037` compares numbers only. In time, the same n = 0 may still get 1 |
| A5 | `-061`: amount of the hold | `request_amount` | The advised amount (HOLD_ADVICE) | Request 10 cents, advice 5 cents: hold 10; or 5 | Yes |
| A6 | `-067`: an advice after an unadvised stand-in approval was cleared | Bit 2 of `legs` is set, `flags` stays 1 | Clears `NO_APPROVAL` (ADVICE_REPAIRS) | Request and clearing, TICK, advice, TICK: `flags` 1; or 0 | Yes |
| A7 | `-060`, `-063`: advised, but no `AUTH_RECORD` | No hold; a clearing posts with `flags` 1 | The advice stands in for the record leg (ADVICE_IS_RECORD) | Decide and advice and clearing, no `AUTH_RECORD`: `flags` 1; or 0 or 2 | Yes, "bits 0 and 2" |
| A8 | `-068`: when the counters return to 0 | At the TICK that closes a day | When the first record stamped on a new day arrives (RESET_BY_STAMP) | Late on day 1; late stamped on day 2 but standing before the midnight TICK: count 2; or 1 | Yes, `-068`, and `WIRE-017` (the stamp may change no such byte). The table's words "between two resets" (`-004`, `-005`) are the only hint in the parameter lines; the names `DAY_SUM`, `DAY_COUNT` point the other way |
| A9 | `-069`: the effective TICK at `START_NS` | Leaves the counters | Resets them (RESET_AT_START) | Late request before the first TICK, then TICK at `START_NS`: count 1; or 0 | Yes, `-069` |
| A10 | `-032` against `-035`: late and unrouted | 4, counters untouched | The network answers first (LATE_BEFORE_ROUTE) | Late, issuer 9: 4; or 5 | Yes, `-032` |
| A11 | `-042`, `-045` against `-051`: a repeat of a logged request | The whole slot stays | `-042` / `-045` are applied to it, since they say "when an `AUTH_DECIDE` record is accepted" and "when stand-in approves" | None: `network_next >= window_next >= n + 1`, so stand-in declines a repeat (`-037`) and the maximum changes nothing | The lines agree on every reachable table. On a table given from outside with `network_next < window_next` they conflict (`-045` writes, `-051` forbids); nothing says which wins |
| A12 | `SETTLE-047` "the confirm rule (state 0 to 1 or 3)": `settled_s` of a stand-in hold | Set to the step's second | Not set: no STANDIN line says so, and `SETTLE-030`, the line about a hold that comes in a later window, is limited to response 1 | Late 700 cents, TICK 01:00, advice, TICK 03:00: `settled_s` 97,200; or 0 | Only by reading "the confirm rule" of `SETTLE-047` as including `-060`. `-063` ("stay as they are") supports it. One sentence at `-060` would close it |
| A13 | "Request beyond the log" repeated, first in time, then late | Second is 6 inside the network and changes nothing | Approved once, because no log entry exists | n = 16 in time, then n = 16 late 70 cents: sum 0; or 70 | Yes, `-037`, since the first raised `network_next` |

## B. Gaps: the text leaves something open

| # | Place | What is missing | What I did |
|---|---|---|---|
| B1 | `-076`, `-077` (VS4, VS5) | "Well formed" is defined in `stand-in-design.md` §7, which the specs file does not restate. Without it, is VS4 meant for a stream whose last late request of a day stands after the midnight TICK? Late 5 times on day 1, then after the midnight TICK one more late request stamped 23:59 on day 1: count reset, code 5, six approvals with `request_s` on day 1, VS4 violated if such a stream is well formed | Evaluated only on request; no result claimed |
| B2 | "Who is bound" of `rules-specs.md`, taken over by proviso 3 | Its list of lines that do not bind the oracle names no STANDIN line, so by its letter `-007`, `-008`, `-010`, `-085`, `-086` and `-087` (defaults, recorded version, checker) bind the oracle, although the lines they replace or extend (`WIRE-013`, `WIRE-143`, `INV-021`, `INV-020`, `INV-035`) are on the list or of its kind | Not modelled in `Model`; the defaults stand in `Params`, some checks in `invariants.py` |
| B3 | `-030`, `-064` | `SETTLE-026` gave codes 5 to 14 an outcome; at `R = 4` codes 7 to 14 have none | Unreachable by any stream; the model declines them like 15 |
| B4 | `-086` | V14 to V16 and V21 count "no effective TICK before the barrier" as a case of its own (`INV-019`); `-086` names only "the last effective TICK before it" | No difference: VS3 needs `last_settle_ns > START_NS` |
| B5 | Preamble item 1 | "Is 2 or higher / 3 or higher" is settled for `R = 4`; lines that say "where `R` is 3" without "or higher" are `WIRE-008` and `WIRE-143` only, both replaced. `STMT-038`, `-039`, `-051` say "is 2" and rightly end there | Nothing open |

The forks proper, on which a reachable stream gives different tables, are A1 to A10, A12 and A13 (12). Ten of these the text
settles outright in the line cited; at A8 (the parameter names) and A12 a reader could honestly go wrong.
