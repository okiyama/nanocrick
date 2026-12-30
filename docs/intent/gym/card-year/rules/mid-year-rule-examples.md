# rules — Worked Examples of the Request Limit and of a Year That Changes Its Rules

Specs: `mid-year-rule-specs.md`. Design: `mid-year-rule-design.md`. K1 to K33 are runs of version 5 around a request limit. Y1 to Y17 are about a year in which version 5 follows version 4. Every value follows from the requirement lines; no example adds a rule.

What is stated is in the tables and in the lines "At the end". The sentences beside them explain. Where one of them seems to say something else than a table, the table holds.

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 32`, `I = 4`, `RUN_TAG = 77`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`. So `C = 2` and `slot_count = 73`.
- The slots are AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5 and 6 for account 0 and 7 and 8 for account 1, APPROVAL `9 + n` for request `n` of account 0 and `41 + n` for request `n` of account 1.
- `ACCOUNT_OPEN` for slot 1, limit 1,000,000, cycle day 10, stamped 23:00 on the day before the range. Account 1 is not opened. The cycles of account 0 close with the TICKs of 11 January 00:00 and 11 February 00:00.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. The CHECKPOINTs are numbered 1, 2, 3, …, so epoch `g` is committed at 00:00 on the `g`-th day of the range: epoch 1 on 1 January, 38 on 7 February, 61 on 1 March.
- A record stands after every TICK and CHECKPOINT stamped at or before its own time, and before the next. An END_OF_STREAM ends the stream.
- Every request and clearing has merchant 77 and category 5411, and every data record `sequence_id` 0. No value here but the digests depends on them.

**How to read the tables.** Times are UTC of the year 2028, amounts cents. A *request* `n` is an `AUTH_DECIDE` and after it an `AUTH_RECORD`, both at the given time and to the account's own issuer. A *leg* `n` is an `AUTH_DECIDE` alone. Records are for account 0 unless they name account 1. "Code 1" is an approval, and the record is emitted. "No code" means that the leg gets no decision and leaves the decision log alone. A row of the second table at a full hour shows the slot after that TICK, and a row at another time shows it after the last record up to that time. "Responses" are the `APPROVAL.response` of the account's requests from 0 on, `×` a repetition; every request not listed has 0. A dash says that the example makes no statement there.

## K1: used up and refused

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 1,000 | code 1 |
| 12 Jan 10:07 | request 2 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:00 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
| 12 Jan 10:06 | 1 | 2 | 2 | 2 | 2 | 0x11 | 2,000 | 1,000,000 | — |
| 12 Jan 10:07 | 1 | 2 | 2 | 3 | 3 | 0x511 | 2,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |

| At | Slot | `state` | `response` | `hold` | `flags` | `settled_s` |
|---|---|---|---|---|---|---|
| 12 Jan 11:00 | 10 | 1 | 1 | 1,000 | 0 | 1,076,400 |
| 12 Jan 11:00 | 11 | 3 | 5 | 0 | 0 | 1,076,400 |

At the end: 2 egress records, 0 dead letters.

## K2: no limit

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 1,000 | code 1 |
| 12 Jan 10:07 | request 2 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:07 | 1 | 0 | 0 | 0 | 3 | 0x111 | 3,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |

At the end: 3 egress records, 0 dead letters.

## K3: declined for another reason and counted

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 12 Jan 10:05 | request 0 of 2,000,000 | code 2 |
| 12 Jan 10:06 | request 1 of 1,000, issuer 2 | code 4 |
| 12 Jan 10:07 | request 2 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 2 | 1 | 1 | 1 | 0x2 | 0 | 1,000,000 | — |
| 12 Jan 10:06 | 1 | 2 | 2 | 2 | 2 | 0x42 | 0 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 1,000,000 | 2, 4, 5 |

At the end: 0 egress records, 0 dead letters.

## K4: the order of the tests

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 2,000,000 | code 5 |
| 12 Jan 10:07 | request 2 of 1,000, issuer 2 | code 4 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:07 | 1 | 1 | 1 | 3 | 3 | 0x451 | 1,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 1 | 1 | 3 | 3 | 0x0 | 0 | 999,000 | 1, 5, 4 |

At the end: 1 egress record, 0 dead letters.

Request 1 exceeds the open-to-buy as well and gets 5, not 2. Request 2 is refused by the limit as well and gets 4, not 5.

## K5: set in the middle of a window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 10:01 | request 0 of 1,000 | code 1 |
| 12 Jan 10:02 | request 1 of 1,000 | code 1 |
| 12 Jan 10:03 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:04 | request 2 of 1,000 | code 1 |
| 12 Jan 10:06 | request 3 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:02 | 1 | 0 | 0 | 0 | 2 | 0x11 | 2,000 | 1,000,000 | — |
| 12 Jan 10:03 | 1 | 1 | 0 | 0 | 2 | 0x11 | 2,000 | 1,000,000 | — |
| 12 Jan 10:04 | 1 | 1 | 1 | 3 | 3 | 0x111 | 3,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 1 | 1 | 4 | 4 | 0x0 | 0 | 997,000 | 1, 1, 1, 5 |

At the end: 3 egress records, 0 dead letters.

## K6: an account opened after its limit was set

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 1, account 1 | accepted |
| 12 Jan 10:05 | request 0 of 1,000, account 1 | code 3 |
| 12 Jan 10:06 | request 1 of 1,000, account 1 | code 3 |
| 12 Jan 10:07 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
| 12 Jan 10:08 | request 2 of 1,000, account 1 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:06 | 2 | 1 | 1 | 2 | 2 | 0x33 | 0 | 0 | — |
| 12 Jan 10:07 | 2 | 1 | 1 | 2 | 2 | 0x33 | 0 | 1,000,000 | — |
| 12 Jan 11:00 | 2 | 1 | 1 | 3 | 3 | 0x0 | 0 | 1,000,000 | 3, 3, 5 |

At the end: 0 egress records, 0 dead letters.

The second request is refused by the limit and gets 3 all the same. The opening leaves the three fields of the limit alone.

## K7: repeated in its window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | leg 0 of 1,000 | no code |
| 12 Jan 10:07 | request 1 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:06 | 1 | 2 | 1 | 1 | 1 | 0x1 | 1,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |

At the end: 2 egress records, 0 dead letters.

## K8: overtaken

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
| 12 Jan 10:05 | request 1 of 1,000 | code 1 |
| 12 Jan 10:06 | request 0 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:06 | 1 | 5 | 1 | 2 | 2 | 0x15 | 1,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 5 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 5, 1 |

At the end: 1 egress record, 0 dead letters.

Four requests are left of the limit, and request 0 is refused.

## K9: numbers left out

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
| 12 Jan 10:05 | request 3 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 5 | 1 | 4 | 4 | 0x1000 | 1,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 5 | 1 | 4 | 4 | 0x0 | 0 | 999,000 | 15 × 3, 1 |

At the end: 1 egress record, 0 dead letters.

## K10: repeated after the limit was set

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 08:05 | request 0 of 1,000 | code 1 |
| 12 Jan 08:30 | `LIMIT_SET` 1 | accepted |
| 12 Jan 08:40 | leg 0 of 1,000 | no code |
| 12 Jan 08:50 | request 1 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 08:40 | 1 | 1 | 1 | 1 | 1 | 0x1 | 1,000 | 1,000,000 | — |
| 12 Jan 09:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 1, 5 |

At the end: 1 egress record, 0 dead letters.

The repeated leg finds `limit_next` 0 and counts. It has no other effect.

## K11: beyond the log

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
| 12 Jan 10:05 | request 16 of 1,000 | no code |
| 12 Jan 10:06 | request 0 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 5 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 5 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | 5, 15 × 16 |

| At | Slot | `state` | `response` | `hold` | `flags` | `settled_s` |
|---|---|---|---|---|---|---|
| 12 Jan 11:00 | 10 | 0 | 15 | 0 | 0 | 0 |
| 12 Jan 11:00 | 25 | 3 | 15 | 0 | 0 | 1,076,400 |

At the end: 0 egress records, 0 dead letters.

## K12: limit and log full at once

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 16 | accepted |
| 12 Jan 10:05 | requests 0 to 15 of 1,000 | code 1 |
| 12 Jan 10:06 | request 16 of 1,000 | no code |
| 12 Jan 10:07 | request 17 of 1,000 | no code |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 16 | 16 | 16 | 16 | 0x1111111111111111 | 16,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 16 | 16 | 18 | 18 | 0x0 | 0 | 984,000 | 1 × 16, 15 × 2 |

At the end: 16 egress records, 0 dead letters.

Request 16 is refused by the limit and lies beyond the log. No code is taken for it, so its response is 15 and not 5.

## K13: the greatest limit

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 65,535 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 11:00 | 1 | 65,535 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |

At the end: 2 egress records, 0 dead letters.

## K14: repeated after its window closed and the limit was set

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:10 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:20 | leg 0 of 1,000 | no code |
| 12 Jan 10:30 | request 1 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:20 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 12 Jan 11:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 1, 5 |

At the end: 1 egress record, 0 dead letters.

`window_base` is 1 when leg 0 is repeated, so the leg gets no decision. The limit test is made all the same.

## K15: a limit used up by repeated legs

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 08:05 | requests 0 to 3 of 1,000 | code 1 |
| 12 Jan 09:00 | `LIMIT_SET` 3 | accepted |
| 12 Jan 10:05 | leg 1 of 1,000 | no code |
| 12 Jan 10:06 | leg 2 of 1,000 | no code |
| 12 Jan 10:07 | leg 3 of 1,000 | no code |
| 12 Jan 10:08 | request 4 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:07 | 1 | 3 | 3 | 4 | 4 | 0x0 | 0 | 996,000 | 1 × 4 |
| 12 Jan 11:00 | 1 | 3 | 3 | 5 | 5 | 0x0 | 0 | 996,000 | 1 × 4, 5 |

At the end: 4 egress records, 0 dead letters.

Request 4 is the account's first new request since the limit was set. Repeated in the order 3, 2, 1, only the first leg would count, and request 4 would be approved.

## K16: overtaken, after the window closed

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 5 | accepted |
| 12 Jan 10:05 | request 1 of 1,000 | code 1 |
| 12 Jan 11:05 | request 0 of 1,000 | no code |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 12:00 | 1 | 5 | 1 | 2 | 2 | 0x0 | 0 | 999,000 | 15, 1 |

At the end: 1 egress record, 0 dead letters.

Request 0 lies below `window_base` 2 when it arrives, so it gets no code. In K8, inside one window, it gets 5.

## K17: beyond the log, and the next window

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:05 | leg 16 of 1,000 | no code |
| 12 Jan 10:06 | request 17 of 1,000 | no code |
| 12 Jan 11:05 | request 18 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 1 | 1 | 17 | 17 | 0x0 | 0 | 1,000,000 | — |
| 12 Jan 11:05 | 1 | 1 | 1 | 19 | 19 | 0x5 | 0 | 1,000,000 | 15 × 18 |
| 12 Jan 12:00 | 1 | 1 | 1 | 19 | 19 | 0x0 | 0 | 1,000,000 | 15 × 18, 5 |

At the end: 0 egress records, 0 dead letters.

Leg 16 is counted although no decision is taken on it.

## K18: repeated in later windows

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 12:05 | leg 0 of 1,000 | no code |
| 15 Jan 12:05 | leg 0 of 1,000 | no code |
| 16 Jan 10:07 | request 1 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 15 Jan 12:05 | 1 | 2 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 16 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |

At the end: 2 egress records, 0 dead letters.

## K19: set once

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 12 Jan 09:30 | `LIMIT_SET` 9 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 1,000 | code 1 |
| 12 Jan 10:07 | request 2 of 1,000 | code 5 |
| 13 Jan 09:30 | `LIMIT_SET` 1 | accepted |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 09:30 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
| 13 Jan 10:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |

At the end: 2 egress records, 0 dead letters.

## K20: a clearing for a refused request

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 2,500 | code 5 |
| 12 Jan 12:00:01 | `CLEARING` 1 of 2,500 | accepted |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 13:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 996,500 | 1, 5 |

| At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
|---|---|---|---|---|---|---|---|
| 12 Jan 13:00 | 10 | 3 | 5 | 0 | 2,500 | 1 | 1,083,600 |

| At | Slot | `posted_balance` | `confirmed_holds` | `cycle_purchases` | `cycle_purchase_count` |
|---|---|---|---|---|---|
| 12 Jan 13:00 | 3 | 2,500 | 1,000 | 2,500 | 1 |

At the end: 1 egress record, 0 dead letters.

## K21: used up, refused, and free again

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 10 Jan 10:05 | request 0 of 1,000 | code 1 |
| 10 Jan 10:06 | request 1 of 1,000 | code 1 |
| 10 Jan 23:59:59 | request 2 of 1,000 | code 5 |
| 11 Jan 00:00 | request 3 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 11:00 | 1 | 2 | 2 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |
| 11 Jan 00:00 | 1 | 2 | 0 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |
| 11 Jan 01:00 | 1 | 2 | 1 | 4 | 4 | 0x0 | 0 | 997,000 | 1, 1, 5, 1 |

At the end: 3 egress records, 0 dead letters.

The TICK of 11 January 00:00 closes the cycle. It sets the count to 0 and leaves the limit and `limit_next`.

## K22: one second before and after the close

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 10 Jan 23:59:59 | request 0 of 1,000 | code 1 |
| 11 Jan 00:00:01 | request 1 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 1 | 1 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 11 Jan 01:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |

At the end: 2 egress records, 0 dead letters.

## K23: a timestamp of the next cycle

Run: `R = 5`. Request 0 is stamped 11 Jan 00:00:05.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 10 Jan 23:10 | request 0 of 1,000 | code 1 |
| 11 Jan 00:10 | request 1 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 1 | 1 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 11 Jan 01:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |

At the end: 2 egress records, 0 dead letters.

Request 0 belongs to the cycle that the TICK after it closes, by its position in the stream. A count by timestamp would refuse request 1.

## K24: two cycle closes in one step

Run: `R = 5`. No TICK after 10 Jan 21:00 and before 12 Feb 00:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 10 Jan 21:05 | request 0 of 1,000 | code 1 |
| 11 Feb 21:05 | request 1 of 1,000 | code 1 |
| 12 Feb 00:10 | request 2 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Feb 21:05 | 1 | 2 | 2 | 2 | 2 | 0x11 | 2,000 | 1,000,000 | — |
| 12 Feb 00:00 | 1 | 2 | 0 | 2 | 2 | 0x0 | 0 | 998,000 | 1, 1 |
| 12 Feb 01:00 | 1 | 2 | 1 | 3 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |

At the end: 3 egress records, 0 dead letters.

Both requests stand in one window and are counted for the first of the two cycles that its TICK closes. Both statements have `cut_day` 21,226.

## K25: each account has its own cycle

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 08:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
| 5 Jan 09:00 | `LIMIT_SET` 3 | accepted |
| 5 Jan 09:00 | `LIMIT_SET` 3, account 1 | accepted |
| 10 Jan 10:05 | request 0 of 1,000 | code 1 |
| 10 Jan 10:05 | request 0 of 1,000, account 1 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 1 | 3 | 0 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 11 Jan 00:00 | 2 | 3 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 21 Jan 00:00 | 1 | 3 | 0 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |
| 21 Jan 00:00 | 2 | 3 | 0 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |

At the end: 2 egress records, 0 dead letters.

By 21 January both holds have reached the end of their term.

## K26: no reset while the account is not open

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 1, account 1 | accepted |
| 6 Jan 10:05 | request 0 of 1,000, account 1 | code 3 |
| 12 Jan 09:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 10 | accepted |
| 12 Jan 10:08 | request 1 of 1,000, account 1 | code 5 |
| 11 Feb 00:10 | request 2 of 1,000, account 1 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 2 | 1 | 1 | 1 | 1 | 0x0 | 0 | 0 | 3 |
| 12 Jan 11:00 | 2 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 3, 5 |
| 11 Feb 00:00 | 2 | 1 | 0 | 2 | 2 | 0x0 | 0 | 1,000,000 | 3, 5 |
| 11 Feb 01:00 | 2 | 1 | 1 | 3 | 3 | 0x0 | 0 | 999,000 | 3, 5, 1 |

At the end: 1 egress record, 0 dead letters.

## K27: no close before the range ends

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 15 Feb 09:00 | `LIMIT_SET` 1 | accepted |
| 15 Feb 10:05 | request 0 of 1,000 | code 1 |
| 29 Feb 10:05 | request 1 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 1 Mar 00:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 1, 5 |

At the end: 1 egress record, 0 dead letters.

## K28: records that are refused

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 0 | dead letter |
| 12 Jan 09:01 | `LIMIT_SET` 65,536 | dead letter |
| 12 Jan 09:02 | `LIMIT_SET` −1 | dead letter |
| 12 Jan 09:03 | `LIMIT_SET` 2, record byte 64 is 1 | dead letter |
| 12 Jan 09:04 | `LIMIT_SET` 2, record byte 127 is 1 | dead letter |
| 12 Jan 09:05 | `LIMIT_SET` 2, record byte 32 is 1 | dead letter |
| 12 Jan 09:06 | `LIMIT_SET` 2, `domain_id` 3 | dead letter |
| 12 Jan 09:07 | `LIMIT_SET` 2, `domain_id` 0 | dead letter |
| 12 Jan 09:08 | `LIMIT_SET` 2, `domain_id` 9 | dead letter |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:00 | 1 | 0 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
| 12 Jan 10:00 | 2 | 0 | 0 | 0 | 0 | 0x0 | 0 | 0 | — |

At the end: 0 egress records, 9 dead letters.

Each dead letter has `dlq_reason` 11 and `dlq_op_index` 0. Record byte 32 is the first of `secondary_value`; slot 3 is a LEDGER slot, 0 the WORLD slot and 9 an APPROVAL slot.

## K29: the version before

Run: `R = 4`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 2 | dead letter |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 12 Jan 10:06 | request 1 of 1,000 | code 1 |
| 12 Jan 10:07 | request 2 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:07 | 1 | 0 | 0 | 0 | 3 | 0x111 | 3,000 | 1,000,000 | — |
| 12 Jan 11:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 997,000 | 1, 1, 1 |

At the end: 3 egress records, 1 dead letter.

The records of K1. Kind 6 is unknown at version 4, and bytes 40 to 47 of the slot, where version 5 has its fields, stay 0.

## K30: an expiry gives no place back

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 1 | accepted |
| 12 Jan 10:05 | request 0 of 1,000 | code 1 |
| 21 Jan 10:05 | request 1 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 19 Jan 00:00 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 999,000 | 1 |
| 20 Jan 00:00 | 1 | 1 | 1 | 1 | 1 | 0x0 | 0 | 1,000,000 | 1 |
| 21 Jan 11:00 | 1 | 1 | 1 | 2 | 2 | 0x0 | 0 | 1,000,000 | 1, 5 |

| At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
|---|---|---|---|---|---|---|---|
| 20 Jan 00:00 | 9 | 4 | 1 | 0 | 0 | 0 | 1,728,000 |

At the end: 1 egress record, 0 dead letters.

The term of the hold ends on 19 January at 11:00, and the first step after that which closes a day is the one of 20 January 00:00. The money is free again. The request is still counted.

## K31: a request overtaken across the cycle close

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:00 | `LIMIT_SET` 2 | accepted |
| 10 Jan 10:05 | request 1 of 1,000 | code 1 |
| 11 Jan 00:10 | request 3 of 1,000 | code 1 |
| 11 Jan 00:20 | request 2 of 1,000 | code 5 |
| 11 Jan 00:30 | request 4 of 1,000 | code 1 |
| 11 Jan 00:40 | request 5 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 1 | 2 | 0 | 2 | 2 | 0x0 | 0 | 999,000 | 15, 1 |
| 11 Jan 00:20 | 1 | 2 | 1 | 4 | 4 | 0x15 | 1,000 | 999,000 | 15, 1 |
| 11 Jan 01:00 | 1 | 2 | 2 | 6 | 6 | 0x0 | 0 | 997,000 | 15, 1, 5, 1, 1, 5 |

At the end: 3 egress records, 0 dead letters.

Request 2 is refused although one request is left, and it uses none up: request 4 is still approved.

## K32: a limit from the day before the range

Run: `R = 5`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:30 | `LIMIT_SET` 2 | accepted |
| 5 Jan 10:05 | request 0 of 1,000 | code 1 |
| 5 Jan 10:06 | request 1 of 1,000 | code 1 |
| 5 Jan 10:07 | request 2 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 00:00 | 1 | 2 | 0 | 0 | 0 | 0x0 | 0 | 1,000,000 | — |
| 5 Jan 10:07 | 1 | 2 | 2 | 3 | 3 | 0x511 | 2,000 | 1,000,000 | — |
| 5 Jan 11:00 | 1 | 2 | 2 | 3 | 3 | 0x0 | 0 | 998,000 | 1, 1, 5 |

At the end: 2 egress records, 0 dead letters.

A data record may be stamped from 31 December 00:00 on, a day before the first settlement step. That holds for a `LIMIT_SET` as for an `ACCOUNT_OPEN`.

## K33: request numbers above 255

Run: `R = 5`, `N = 512`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 12 Jan 09:00 | `LIMIT_SET` 3 | accepted |
| 12 Jan 10:05 | request 255 of 1,000 | no code |
| 12 Jan 11:05 | request 256 of 1,000 | code 1 |
| 12 Jan 11:06 | leg 255 of 1,000 | no code |
| 12 Jan 11:07 | request 257 of 1,000 | code 1 |
| 12 Jan 11:08 | request 258 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|
| 12 Jan 10:05 | 1 | 3 | 1 | 256 | 256 | 0x0 | 0 | 1,000,000 |
| 12 Jan 11:05 | 1 | 3 | 2 | 257 | 257 | 0x1 | 1,000 | 1,000,000 |
| 12 Jan 11:06 | 1 | 3 | 2 | 257 | 257 | 0x1 | 1,000 | 1,000,000 |
| 12 Jan 11:08 | 1 | 3 | 3 | 259 | 259 | 0x511 | 2,000 | 1,000,000 |
| 12 Jan 12:00 | 1 | 3 | 3 | 259 | 259 | 0x0 | 0 | 998,000 |

| At | Slot | `state` | `response` | `hold` | `settled_s` |
|---|---|---|---|---|---|
| 12 Jan 11:00 | 264 | 3 | 15 | 0 | 1,076,400 |
| 12 Jan 12:00 | 265 | 1 | 1 | 1,000 | 1,080,000 |
| 12 Jan 12:00 | 267 | 3 | 5 | 0 | 1,080,000 |

At the end: 2 egress records, 0 dead letters.

Request 255 lies beyond the log and is counted without a decision. A program that keeps `limit_next` in 8 bits holds 0 after it, and counts the repeated leg 255 a second time.

# A year that changes its rules

In the examples Y1 to Y15 `HOLD_DAYS` is 14. "Lives" says which version applies the stream up to and including the CHECKPOINT of which epoch; each life after the first begins with nothing but the table committed there. The run parameters are those of the line "Run" in every life, so the manifest says 5 also while version 4 is applied. "SHA-256" is that of a table, `slot_count × 64` bytes in slot order; it rests on merchant 77 and category 5411 in every request, which no other value here depends on. The digests were computed by the two models of `gym/card-year/third-model/mid-year-rule/`, every other value was worked by hand first.

## Y1: the throughout run

Run: `R = 5`, `HOLD_DAYS = 14`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 5 Jan 09:30 | request 0 of 600,000 | code 1 |
| 5 Jan 15:15 | `CLEARING` 0 of 600,000 | accepted |
| 26 Jan 10:05 | request 1 of 40,000 | code 1 |
| 30 Jan 10:05 | request 2 of 50,000 | code 1 |
| 3 Feb 12:05 | `PAYMENT` 1 of 1,000 | accepted |
| 7 Feb 09:00 | `LIMIT_SET` 2 | accepted |
| 8 Feb 10:05 | request 3 of 1,000 | code 1 |
| 8 Feb 10:06 | request 4 of 1,000 | code 1 |
| 8 Feb 12:05 | `PAYMENT` 0 of 2,000 | accepted |
| 9 Feb 10:05 | request 5 of 1,000 | code 5 |
| 10 Feb 12:05 | `CLEARING` 2 of 50,000 | accepted |
| 12 Feb 10:05 | request 6 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|
| 7 Feb 00:00 | 1 | 0 | 0 | 0 | 3 | 308,000 | 1 × 3 |
| 8 Feb 00:00 | 1 | 2 | 0 | 0 | 3 | 308,000 | 1 × 3 |
| 9 Feb 00:00 | 1 | 2 | 2 | 5 | 5 | 308,000 | 1 × 5 |
| 10 Feb 00:00 | 1 | 2 | 2 | 6 | 6 | 348,000 | 1 × 5, 5 |
| 11 Feb 00:00 | 1 | 2 | 0 | 6 | 6 | 348,000 | 1 × 5, 5 |
| 1 Mar 00:00 | 1 | 2 | 1 | 7 | 7 | 350,000 | 1 × 5, 5, 1 |

| At | Slot | `posted_balance` | `confirmed_holds` | `cycles_closed` | `cycle_payments` | `payments_owed` | `payment_next` | `past_due` | `cycle_late_fee` |
|---|---|---|---|---|---|---|---|---|---|
| 7 Feb 00:00 | 3 | 602,000 | 90,000 | 1 | 1,000 | 1 | 2 | 1 | 3,000 |
| 9 Feb 00:00 | 3 | 600,000 | 92,000 | 1 | 3,000 | 0 | 2 | 1 | 3,000 |
| 10 Feb 00:00 | 3 | 600,000 | 52,000 | 1 | 3,000 | 0 | 2 | 1 | 3,000 |
| 11 Feb 00:00 | 3 | 650,000 | 2,000 | 2 | 0 | 0 | 2 | 0 | 0 |
| 1 Mar 00:00 | 3 | 650,000 | 0 | 2 | 0 | 0 | 2 | 0 | 0 |

| At | Slot | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `closing_day` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 11 Jan 00:00 | 5 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,193 | 21,194 | 21,219 |
| 11 Feb 00:00 | 6 | 600,000 | 50,000 | 3,000 | 3,000 | 650,000 | 9,500 | 1 | 21,224 | 21,225 | 21,248 |

| Epoch | SHA-256 |
|---|---|
| 38 | `180300032a39d563e1b5dd220680e999ecee61605080f1447d726cfb2219dea0` |
| 39 | `6cb2d532b7cb445f741ef7d27c70e940e0c581a030504322aaab6f2ffb7689fe` |
| 40 | `7bbd70c1f5b10c66fa3921ac56447dee1cdc6c20bfd78a2973ccfa49f26a8d85` |
| 41 | `87d9636579ecb13d93e6eb831d4eb7edc42c67afbd681cfcd905266a15688f5c` |
| 42 | `173970283465779b4a3e11e23ef4a76c2d997117d2149d10fd8ecfc783a48913` |
| 61 | `07ec8ad788bfca27dd773f3141e787109acde5830bb0c65937752cd6c1651aa6` |

At the end: 6 egress records, 0 dead letters.

The epochs 1 to 38 are early: the `LIMIT_SET` is the first data record after the CHECKPOINT of epoch 38, 7 February 00:00. At that barrier the table holds everything that versions 3 and 4 can carry over a change: a late fee charged for the 5th of February and not yet on a statement, a mark `past_due`, payment 0 owed because payment 1 overtook it, and two open holds, of which one is cleared later and one runs out.

## Y2: the change at the last early barrier

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1.

Lives: version 4 to epoch 38, then version 5.

| At | Slot | Bytes 40 to 47 | `window_base` | `window_next` | `open_to_buy` | `credit_limit` |
|---|---|---|---|---|---|---|
| 7 Feb 00:00 | 1 | 00 00 00 00 00 00 00 00 | 3 | 3 | 308,000 | 1,000,000 |
| 9 Feb 00:00 | 1 | 02 00 02 00 05 00 00 00 | 5 | 5 | 308,000 | 1,000,000 |

At the end: 6 egress records, 0 dead letters.

The first row was written by version 4, the second by version 5. Every table and both outputs are those of Y1. No byte at epoch 38 shows which version wrote it.

## Y3: any early barrier

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1.

Lives: version 4 to epoch 1, then version 5.

At the end: 6 egress records, 0 dead letters.

The same holds for the change at each of the epochs 2 to 38.

## Y4: back and forth

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1.

Lives: version 4 to epoch 10, then version 5 to epoch 20, then version 4 to epoch 30, then version 5 to epoch 35, then version 4 to epoch 38, then version 5.

At the end: 6 egress records, 0 dead letters.

## Y5: the change inside a window

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1 and one CHECKPOINT more.

Lives: version 4 to epoch 31, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 30 Jan 10:10 | `CHECKPOINT` | accepted |

| At | Slot | `window_base` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 30 Jan 10:10 | 1 | 2 | 3 | 0x1 | 50,000 | 360,000 |
| 30 Jan 11:00 | 1 | 3 | 3 | 0x0 | 0 | 310,000 |

| At | Slot | `legs` | `state` | `response` | `hold` |
|---|---|---|---|---|---|
| 30 Jan 10:10 | 11 | 1 | 0 | 0 | 0 |
| 30 Jan 11:00 | 11 | 1 | 1 | 1 | 50,000 |

| At | Slot | `confirmed_holds` |
|---|---|---|
| 30 Jan 10:10 | 3 | 40,000 |
| 30 Jan 11:00 | 3 | 90,000 |

At the end: 6 egress records, 0 dead letters.

The new CHECKPOINT is epoch 31, and those after it are one higher than in Y1. Version 4 takes the decision, version 5 settles it.

## Y6: a kill between counting and refusing

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1 and one leg more.

Lives: version 4 to epoch 38, then version 5 to epoch 40, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 9 Feb 09:10 | leg 4 of 1,000 | no code |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 9 Feb 00:00 | 1 | 2 | 2 | 5 | 5 | 308,000 |
| 9 Feb 09:10 | 1 | 2 | 2 | 5 | 5 | 308,000 |
| 10 Feb 00:00 | 1 | 2 | 2 | 6 | 6 | 348,000 |

At the end: 6 egress records, 0 dead letters.

The third life refuses request 5 by a count that the second made. The repeated leg has no effect in it.

## Y7: a kill with one request left

Run: `R = 5`, `HOLD_DAYS = 14`.

Lives: version 4 to epoch 38, then version 5 to epoch 40, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 7 Feb 09:00 | `LIMIT_SET` 3 | accepted |
| 8 Feb 10:05 | request 0 of 1,000 | code 1 |
| 8 Feb 10:06 | request 1 of 1,000 | code 1 |
| 9 Feb 10:05 | request 2 of 1,000 | code 1 |
| 9 Feb 10:06 | request 3 of 1,000 | code 5 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|
| 9 Feb 00:00 | 1 | 3 | 2 | 2 | 998,000 |
| 10 Feb 00:00 | 1 | 3 | 3 | 4 | 997,000 |

At the end: 3 egress records, 0 dead letters.

A program that refuses every request after a restart until the cycle closes passes Y6 and fails here.

## Y8: a malformed `LIMIT_SET` before the change

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1 and one more.

Lives: version 4 to epoch 38, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 20 Jan 09:00 | `LIMIT_SET` 0 | dead letter |

At the end: 6 egress records, 1 dead letter.

Both versions dead-letter the record alike, so epoch 38 is still early. It is not offered: a program asked for this change refuses it, unless it has the argument of `SWITCH-043`.

## Y9: a hold approved before the change that ends after it

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1 and one more.

Lives: version 4 to epoch 38, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 20 Feb 12:05 | `CLEARING` 1 of 40,000 | accepted |

| At | Slot | `state` | `response` | `hold` | `posted` | `flags` | `settled_s` |
|---|---|---|---|---|---|---|---|
| 7 Feb 00:00 | 10 | 1 | 1 | 40,000 | 0 | 0 | 2,286,000 |
| 9 Feb 00:00 | 10 | 1 | 1 | 40,000 | 0 | 0 | 2,286,000 |
| 10 Feb 00:00 | 10 | 4 | 1 | 0 | 0 | 0 | 3,542,400 |
| 20 Feb 13:00 | 10 | 4 | 1 | 0 | 40,000 | 4 | 4,453,200 |

| At | Slot | `posted_balance` | `confirmed_holds` |
|---|---|---|---|
| 9 Feb 00:00 | 3 | 600,000 | 92,000 |
| 10 Feb 00:00 | 3 | 600,000 | 52,000 |
| 20 Feb 13:00 | 3 | 690,000 | 3,000 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|
| 20 Feb 13:00 | 1 | 2 | 1 | 7 | 307,000 |

At the end: 6 egress records, 0 dead letters.

Version 4 confirms the hold on 26 January at 11:00. Its term of 14 days ends on 9 February at 11:00, two days into version 5, and the step of 10 February 00:00 ends it. The term runs from the confirmation, not from the change: counted from 7 February it would end on 21 February. The late clearing is posted in full with `AFTER_END`, as in version 4.

## Y10: the change on the day before a late fee is charged

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1.

Lives: version 4 to epoch 36, then version 5.

| At | Slot | `posted_balance` | `cycle_payments` | `past_due` | `cycle_late_fee` | `cycles_closed` |
|---|---|---|---|---|---|---|
| 5 Feb 00:00 | 3 | 599,000 | 1,000 | 0 | 0 | 1 |
| 6 Feb 00:00 | 3 | 602,000 | 1,000 | 1 | 3,000 | 1 |

At the end: 6 egress records, 0 dead letters.

The statement was cut by version 4, with `minimum_due` 6,000 and `due_day` 21,219, the 5th of February. Version 5 closes that day, finds 1,000 paid and charges the fee.

## Y11: the change between a late fee and its statement

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1.

Lives: version 4 to epoch 37, then version 5.

| At | Slot | `posted_balance` | `past_due` | `cycle_late_fee` | `cycles_closed` |
|---|---|---|---|---|---|
| 6 Feb 00:00 | 3 | 602,000 | 1 | 3,000 | 1 |
| 11 Feb 00:00 | 3 | 650,000 | 0 | 0 | 2 |

| At | Slot | `late_fee` | `flags` | `new_balance` | `minimum_due` |
|---|---|---|---|---|---|
| 11 Feb 00:00 | 6 | 3,000 | 1 | 650,000 | 9,500 |

At the end: 6 egress records, 0 dead letters.

Version 4 charges the fee, version 5 puts it on the statement and into the minimum payment.

## Y12: a payment owed across the change

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1 and one more.

Lives: version 4 to epoch 38, then version 5.

| Record at | Record | Outcome at intake |
|---|---|---|
| 8 Feb 12:10 | `PAYMENT` 0 of 2,000 | accepted |

| At | Slot | `payments_window` | `payments_owed` | `payment_next` | `cycle_payments` | `posted_balance` |
|---|---|---|---|---|---|---|
| 3 Feb 12:05 | 3 | 1,000 | 1 | 2 | 0 | 600,000 |
| 7 Feb 00:00 | 3 | 0 | 1 | 2 | 1,000 | 602,000 |
| 8 Feb 12:05 | 3 | 2,000 | 0 | 2 | 1,000 | 602,000 |
| 8 Feb 12:10 | 3 | 2,000 | 0 | 2 | 1,000 | 602,000 |
| 8 Feb 13:00 | 3 | 0 | 0 | 2 | 3,000 | 600,000 |

At the end: 6 egress records, 0 dead letters.

Payment 1 arrives first, under version 4, which marks payment 0 as owed. Version 5 finds the mark in the table and takes payment 0, once. A second part without the mark would leave it out.

## Y13: a limit that never bites

Run: `R = 5`, `HOLD_DAYS = 14`. The records of Y1, with another `LIMIT_SET` in place of its own.

| Record at | Record | Outcome at intake |
|---|---|---|
| 7 Feb 09:00 | `LIMIT_SET` 65,535 | accepted |
| 9 Feb 10:05 | request 5 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|
| 12 Feb 11:00 | 1 | 65,535 | 1 | 7 | 7 | 346,000 | 1 × 7 |
| 1 Mar 00:00 | 1 | 65,535 | 1 | 7 | 7 | 350,000 | 1 × 7 |

At the end: 7 egress records, 0 dead letters.

A run with `R = 4` of the records of Y1 without the `LIMIT_SET` has the same outputs, and its last table differs in bytes 40 to 45 of AUTH 1 alone, where it has zeros.

## Y14: runs that must differ from Y1

These are the runs N1 to N5 of `SWITCH-030` to `SWITCH-034`, made with the argument of `SWITCH-043` or with a planted defect. Each life is read by itself: it applies the lines of its own version to the table it begins with. In N5 version 4 therefore leaves bytes 40 to 47 of AUTH as they stand, although no run of version 4 alone has such a table.

| Id | Lives | First epoch that differs | Response to request 5 | Egress records | Dead letters | SHA-256 at epoch 61 |
|---|---|---|---|---|---|---|
| N1 | version 4 | 39 | 1 | 7 | 1 | `5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c` |
| N2 | version 4 to epoch 38, then version 5 to epoch 40, then version 5 with every count at 0 | 41 | 1 | 7 | 0 | `c999b418bb2c0f6ad8875c5ae496722a3289fb485a44e60911967b708447bf8b` |
| N3 | version 4 to epoch 38, then version 5 with a table of zero bytes | 39 | 3 | 3 | 0 | `3ea43dc51aff43d24c47c89a57b0837865e307a7537676044892264482412d92` |
| N4 | version 4 to epoch 39, then version 5 | 39 | 1 | 7 | 1 | `5963ecb4b2327fa4b4146dfe0c6e8d610f36f87f47c750f4be70b9aedb76cc0c` |
| N5 | version 5 to epoch 40, then version 4 | 41 | 1 | 7 | 0 | `a197c7bf504b94ad9d5e55cece69cc6ef095d9ee99dba25be6963430690021ff` |

- N1 and N4 are equal. In N4 the limit was dead-lettered before version 5 began, and nothing after it brings it back.
- N2 has `cycle_requests` 1 and `open_to_buy` 347,000 at epoch 41, where Y1 has 2 and 348,000. With the kill at epoch 42 instead it equals Y1: the cycle has just closed, and the count in the table is 0. That kill tests nothing. Without a kill after the limit was set it equals Y1 as well.
- N3 has `status` 0 on AUTH 1, so every later request gets code 3.
- N5 has `limit_next` 5 beside `window_next` 6 at epoch 41: a request was decided that the limit never tested.

## Y15: requests for a change

A program is asked to apply version 4 to a stream whose manifest says 5. When it refuses, it applies no record and changes no file. "Unchecked" is the argument of `SWITCH-043`.

| Stream | Asked for | Answer |
|---|---|---|
| Y1 | version 4 to epoch 39 | refused, `SWITCH-011` |
| Y1 | version 4 to epoch 39, unchecked | done: the first part of N4 |
| Y1 | version 4 to epoch 62, which the stream does not have | refused, `SWITCH-010` |
| Y1 | version 4 to epoch 62, unchecked | refused, `SWITCH-010` |
| Y1 | version 4, no epoch | refused, `SWITCH-009` |
| Y1 and after its END_OF_STREAM a CHECKPOINT of epoch 62 | version 4 to epoch 62 | refused, `SWITCH-010` |
| Y1 and at 20 Jan 09:00 a `LIMIT_SET` that fails its CRC check | version 4 to epoch 38 | refused, `SWITCH-011` |
| the same | version 4 to epoch 20 | done |
| Y1, of which the run has committed epoch 38 | version 4 to epoch 37 | refused, `SWITCH-038` |
| the same | version 4 to epoch 38 | done, no record is applied |
| Y1 | version 3 to epoch 38 | refused, `SWITCH-037` |
| Y1 | version 5 | done |

# The stream Z

`Z` has every case that a comparison must contain (`SWITCH-014` to `SWITCH-016`, `SWITCH-019` to `SWITCH-024`, `SWITCH-051`, `SWITCH-052`). It differs from the setup in `DAYS = 91`, so that `C = 3`, `slot_count = 75`, the STATEMENT slots are 5 to 7 and 8 to 10 and the APPROVAL slots `11 + n` and `43 + n`; in TICKs at 00:00 and 12:00 only; and in one CHECKPOINT inside a window, epoch 31, after which every epoch number is one higher than the day. It has 308 records and 93 epochs.

## Y16: the throughout run of Z

Run: `R = 5`, `HOLD_DAYS = 14`, `DAYS = 91`, TICKs at 00:00 and 12:00 only.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN`, account 1, limit 1,000,000, cycle day 20 | accepted |
| 5 Jan 09:30 | request 0 of 600,000 | code 1 |
| 5 Jan 15:15 | `CLEARING` 0 of 600,000 | accepted |
| 30 Jan 10:05 | request 1 of 50,000 | code 1 |
| 30 Jan 10:10 | `CHECKPOINT` | accepted |
| 10 Feb 15:05 | `CLEARING` 1 of 50,000 | accepted |
| 18 Feb 15:05 | `PAYMENT` 1 of 1,000, account 1 | accepted |
| 20 Feb 10:05 | request 2 of 1,000 | code 1 |
| 21 Feb 09:00 | `LIMIT_SET` 3 | accepted |
| 21 Feb 10:05 | request 3 of 1,000 | code 1 |
| 21 Feb 10:06 | request 4 of 1,000 | code 1 |
| 22 Feb 10:05 | request 5 of 1,000 | code 1 |
| 22 Feb 10:06 | request 6 of 1,000 | code 5 |
| 23 Feb 10:05 | requests 0 to 3 of 1,000, account 1 | code 1 |
| 24 Feb 15:05 | `PAYMENT` 0 of 2,000, account 1 | accepted |
| 12 Mar 10:05 | request 7 of 1,000 | code 1 |

| At | Slot | `request_limit` | `cycle_requests` | `limit_next` | `window_next` | `decision_log` | `holds_window` | `open_to_buy` | Responses |
|---|---|---|---|---|---|---|---|---|---|
| 30 Jan 10:10 | 1 | 0 | 0 | 0 | 2 | 0x1 | 50,000 | 400,000 | 1 |
| 6 Feb 00:00 | 1 | 0 | 0 | 0 | 2 | 0x0 | 0 | 347,000 | 1 × 2 |
| 21 Feb 00:00 | 1 | 0 | 0 | 0 | 3 | 0x0 | 0 | 346,000 | 1 × 3 |
| 22 Feb 00:00 | 1 | 3 | 2 | 5 | 5 | 0x0 | 0 | 344,000 | 1 × 5 |
| 23 Feb 00:00 | 1 | 3 | 3 | 7 | 7 | 0x0 | 0 | 343,000 | 1 × 6, 5 |
| 24 Feb 00:00 | 2 | 0 | 0 | 0 | 4 | 0x0 | 0 | 997,000 | 1 × 4 |
| 11 Mar 00:00 | 1 | 3 | 0 | 7 | 7 | 0x0 | 0 | 342,900 | 1 × 6, 5 |
| 12 Mar 12:00 | 1 | 3 | 1 | 8 | 8 | 0x0 | 0 | 341,900 | 1 × 6, 5, 1 |

| At | Slot | `posted_balance` | `confirmed_holds` | `cycles_closed` | `cycle_payments` | `payments_owed` | `payment_next` | `past_due` | `cycle_late_fee` |
|---|---|---|---|---|---|---|---|---|---|
| 30 Jan 10:10 | 3 | 600,000 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| 6 Feb 00:00 | 3 | 603,000 | 50,000 | 1 | 0 | 0 | 0 | 1 | 3,000 |
| 21 Feb 00:00 | 3 | 653,000 | 1,000 | 2 | 0 | 0 | 0 | 0 | 0 |
| 21 Feb 00:00 | 4 | −1,000 | 0 | 2 | 0 | 1 | 2 | 0 | 0 |
| 25 Feb 00:00 | 4 | −3,000 | 4,000 | 2 | 2,000 | 0 | 2 | 0 | 0 |
| 6 Mar 00:00 | 3 | 657,100 | 3,000 | 2 | 0 | 0 | 0 | 1 | 4,100 |
| 11 Mar 00:00 | 3 | 657,100 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |

| Epoch | SHA-256 |
|---|---|
| 31 | `7c2c7cb7f65016249c0562f7229c3ad276ec80cc0ffc00c4b3c7b817d0034586` |
| 38 | `4c8985df9838a9517808572f74d26734644a997b3dd5c8c75400f6b6167523df` |
| 53 | `4138f400d92c18da9a53de5d5417ec936b8a1c2d2e2227b7dcc2bde043ff257b` |
| 54 | `dc72be94736c139071538d95528d14fa56b56aa9b01358a740aa25f3c00bab83` |
| 55 | `7af331ed7a92f380f98bd27466c9149ddf8aaf667134ea5b00579ea4c1a3b888` |
| 72 | `c38c6b1c7c9370f9e08e7c06faabe3d2dbbb56223578125cc496dc70e3fc3a8c` |
| 93 | `557605fc13bf5b954bb4f56c7ec12de8724bae0aa3acc9eb41124866d99b3fc7` |

At the end: 11 egress records, 0 dead letters.

The epochs 1 to 53 are offered. The last, 53, is the CHECKPOINT of 21 February 00:00.

| Line | Where `Z` has the case |
|---|---|
| `SWITCH-015` | `E = 31`: request 1 is decided and not settled |
| `SWITCH-016` | `E` from 32 to 42: the hold of request 1, cleared on 10 February |
| `SWITCH-019` | `E` from 38 to 42: the TICK of 11 February 00:00 cuts STATEMENT 6 with `late_fee` 3,000 |
| `SWITCH-020` | `E` from 43 to 53: the TICK of 6 March 00:00 charges 4,100, and would charge 3,000 if STATEMENT 6 had lost its `late_fee` |
| `SWITCH-051` | `E = 53`: the hold of request 2, confirmed on 20 February at 12:00, ends at the TICK of 6 March 00:00 |
| `SWITCH-052` | `E` from 51 to 53: account 1 owes payment 0, which arrives on 24 February |
| `SWITCH-014`, `SWITCH-021` | a kill after the commit of epoch 54: the count is 2 of 3. Request 5 is approved as the last one, request 6 refused |
| `SWITCH-022` | request 6, the close at 11 March 00:00, request 7 |
| `SWITCH-023` | request 2 stands before the `LIMIT_SET`. Request 5 is approved after three others in its cycle |
| `SWITCH-024` | account 1, request 3, after three others in its cycle; the smallest limit is 3 |

## Y17: comparisons over Z

The complete comparison passes. It has a changed run for each `E` from 1 to 53; kills in the first part, in the commit of epoch 53, while the second part restores it, and after epoch 54; a run with version 4 to epoch 3, version 5 to 6, version 4 to 53 and version 5 after it; and N1 to N5. Each row below changes one thing.

| Changed | Result | By |
|---|---|---|
| The first parts apply version 5, and their records say so | failed | `SWITCH-028` |
| The first parts apply version 5, and their records say 4, in N4 too | failed | `SWITCH-029`: no dead letter |
| The same in the changed runs only, from another executable than N4, whether or not it has the same name | failed | `SWITCH-029`: two hashes |
| Only the changed runs lack the argument of `SWITCH-043` | failed | `SWITCH-029`: other arguments |
| The throughout run is killed after epoch 54 and resumed, by a correct program or by one that keeps the count in memory | failed | `SWITCH-013`: two lives |
| The throughout run is not compared with the oracle | incomplete | `SWITCH-044` |
| A run stops in order at the epochs 3, 5, 53 and 54, and three of its records say killed | failed | `SWITCH-046`: no signal, no evidence |
| A life killed while it read is recorded as killed in a commit or a restore | failed | `SWITCH-046`: another phase |
| Records and bytes are written down from the oracle, and no program is started | incomplete | `SWITCH-047` |
| A second stream of 365 days is added whose first request follows its change in July | incomplete | `SWITCH-048` |
| The second parts begin again at position 0 with an empty table | failed | `SWITCH-028` |
| One of N1 to N5 is not made | incomplete | `SWITCH-017` |
| N2 has no kill | failed | `SWITCH-031` |
| No run back and forth | incomplete | `SWITCH-027` |
| One of the four kills is left out | incomplete | `SWITCH-026`, or `SWITCH-014` and `SWITCH-021` |
| No change at one of the epochs 1 to 53 | incomplete | `SWITCH-025` |
| The records of one case are left out of `Z` | incomplete or failed | the line of the case |
| The change loses the holds, the decision log, `past_due`, the fee of the cycle, the late fees on statements, the owed payments or the seconds from which terms run | failed | `SWITCH-040` |
| The count is kept in memory, or a restart uses every limit up until the cycle closes | failed | `SWITCH-040`, at the kill after epoch 54 |
| The count is never reset, requests before the limit count, or the limit holds for all accounts | failed | `SWITCH-013` |

A stream of 365 days beside `Z` passes, and the report claims the year, when account 0 clears 600,000 on 5 June and does not pay, has a request of 50,000 on 7 July that is cleared on 12 July and one of 7,000 on 2 July that is never cleared, and gets its limit on 20 July: at the CHECKPOINT of 8 July both holds are open and `cycle_late_fee` is above 0.

Two comparisons pass although they show nothing: one whose records, evidence and hashes are all written by hand to fit, and one of a single executable that applies version 5 at offered barriers, version 4 in N4, and records 4 in both. They are forgeries, which no line about a comparison finds (`mid-year-rule-design.md` §10.5).
