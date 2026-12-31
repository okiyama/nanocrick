# year-change — Worked Examples (a year that changes its rules version)

Rules: `year-change-design.md`. Requirement lines: `mid-year-rule-specs.md`, `SWITCH-054` and higher. Every number here follows from those lines and from the lines of the versions the examples change between. Two models of the rules (`gym/card-year/third-model/year-change/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees.

**Common to all examples**, unless one says otherwise:

- The year changes from version 5 to version 6: `PRIOR_R = 5`, `R = 6`. `E` is 1, the CHECKPOINT with `sequence_id` 1. The first part has the tag `PRIOR_TAG = 1` and the second `RUN_TAG = 2`.
- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`.
- Then `C = 1` and `slot_count = 47`: WORLD 0; AUTH 1, 2; LEDGER 3, 4; STATEMENT 5, 6; APPROVAL 7 to 26 for account 0 and 27 to 46 for account 1. Request `n` of account 0 has slot `7 + n`.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant. The TICKs are not listed, but for those that are ignored.
- "request:" stands for two adjacent records, `AUTH_DECIDE` and `AUTH_RECORD`, with the same time, amount and payload. The outcome given is that of the first; the second is dropped.
- Authorizations, clearings and advices carry merchant 77, category 5411 and the account's own issuer (1 for account 0, 2 for account 1). Times are UTC, amounts are cents. `answer_ms` "never" is 4,294,967,295; where none is given it is 0.
- A row marked **state** gives fields as they stand after every record above it and every TICK up to and including its time. It does not list every field that is not 0.
- "dropped" means accepted, with nothing written to egress or to the dead letters.

"The whole year" is a run that applies version 6 from the first record.

## The first requests after the change

### J01. The next request, late

The first part leaves `network_next` at 0. The next request has number 1, which is not below 0, so the network answers it as it would in the whole year, where it compares 1 with 1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 1, `window_next` 1, `network_next` 0, `open_to_buy` 85,000; WORLD 0: `run_tag` 1, `windows_settled` 11 |
| 1 Jan 10:30 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 10:30** | **state** | AUTH 1: `decision_log` `0x6`, `network_next` 2, `window_next` 2, `standin_sum` 20,000, `standin_count` 1, `holds_window` 0; WORLD 0: `run_tag` 1; egress so far: requests 0, 1 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 2, `window_base` 2, `standin_sum` 20,000, `open_to_buy` 85,000; WORLD 0: `run_tag` 2, `windows_settled` 12, `ticks_ignored` 0; APPROVAL 7: `state` 1, `hold` 15,000; APPROVAL 8: `state` 0, `response` 6, `hold` 0 |

### J02. A request of the first part again, late, directly after the change

Request 0 was approved by the issuer before the change. The account drops the repeat, because 0 is below `window_base` 2. The network does not know the number: 0 is not below `network_next` 0, 20,000 is within 20,000, and 0 + 20,000 is within 50,000. It approves and counts. Then 20,000 + 20,000 = 40,000 is within the sum and 40,000 + 20,000 = 60,000 is not, so request 3 is declined.

In the whole year `network_next` is 2, the repeat is declined and not counted, and requests 2 and 3 are both approved: 0 + 20,000 + 20,000 = 40,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 1, `standin_sum` 20,000, `standin_count` 1, `window_next` 2, `decision_log` `0x0`; egress so far: requests 0, 1 |
| 1 Jan 10:20 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:21 | request: account 0, request 3, 20,000, `answer_ms` never | dropped |
| **1 Jan 10:21** | **state** | AUTH 1: `network_next` 4, `standin_sum` 40,000, `standin_count` 2, `window_next` 4, `decision_log` `0x76`; egress so far: requests 0, 1, 2 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 4, `standin_sum` 40,000, `standin_count` 2 |
| **2 Jan 00:00** | **state** | AUTH 1: `network_next` 4, `standin_sum` 0, `standin_count` 0 |

### J03. The same repeat after the first TICK

The TICK at 11:00 has set `network_next` to 2. The repeat is declined and nothing is counted, as in the whole year.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 11:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 11:10** | **state** | AUTH 1: `network_next` 2, `standin_sum` 0, `standin_count` 0; WORLD 0: `run_tag` 2 |
| 1 Jan 11:20 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 11:21 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 11:21** | **state** | AUTH 1: `network_next` 4, `standin_sum` 40,000, `standin_count` 2; egress so far: requests 0, 1, 2, 3 |

### J04. An account that makes no request after the change

Both accounts have requests in the first part and none in the second. The first TICK gives each the number that the whole year has.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 100 | **emitted** |
| 1 Jan 09:32 | request: account 1, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:59** | **state** | AUTH 1: `network_next` 0, `window_next` 1; AUTH 2: `network_next` 0, `window_next` 2 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 1, `window_next` 1; AUTH 2: `network_next` 2, `window_next` 2 |

### J05. An account that is not open

Account 1 is never opened. Its request is declined with code 3 and raises `window_next` all the same, so the network has seen it in the whole year. The TICK does not ask whether an account is open.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 09:30 | request: account 1, request 0, 100 | dropped |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 2: `status` 0, `window_next` 1, `network_next` 0; APPROVAL 27: `state` 3, `response` 3 |
| **1 Jan 11:00** | **state** | AUTH 2: `status` 0, `window_next` 1, `network_next` 1; AUTH 1: `window_next` 0, `network_next` 0 |

## A change inside a window

No program offers this change (`year-change-design.md` §6). The rules define its outcome all the same.

### J06. A number never seen, lower than one before the change

Requests 0 and 2 stand before the change, request 1 after it. In the whole year it is overtaken: 1 is below 3, and the network declines. Here 1 is not below 0. The network approves, the log entry is free, and the leg goes to the merchant. The log is read from the right: request 0 has code 1, request 1 code 6, request 2 code 1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 2, 100 | **emitted** |
| 1 Jan 09:45 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:45** | **state** | AUTH 1: `window_base` 0, `window_next` 3, `network_next` 0, `decision_log` `0x101`, `holds_window` 200 |
| 1 Jan 09:50 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 09:50** | **state** | AUTH 1: `decision_log` `0x161`, `network_next` 2, `window_next` 3, `standin_sum` 20,000, `standin_count` 1, `holds_window` 200; egress so far: requests 0, 2, 1 |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 3, `network_next` 3, `open_to_buy` 99,800; APPROVAL 8: `state` 0, `response` 6; WORLD 0: `recon_breaks` 0 |

### J07. Requests overtaken before and after the change

Request 0 again finds its entry taken. The account drops it, and the network counts 5,000. Request 3 raises `network_next` to 4, so request 2 after it is overtaken by a request of the second part: 2 is below 4, and it is declined as in the whole year. Request 1 never comes.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:45 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:50 | `AUTH_DECIDE` account 0, request 0, 5,000, `answer_ms` never | dropped |
| **1 Jan 09:50** | **state** | AUTH 1: `decision_log` `0x1`, `holds_window` 100, `network_next` 1, `window_next` 1, `standin_sum` 5,000, `standin_count` 1; egress so far: request 0 |
| 1 Jan 09:51 | request: account 0, request 3, 100, `answer_ms` never | **emitted** |
| 1 Jan 09:52 | request: account 0, request 2, 100, `answer_ms` never | dropped |
| **1 Jan 09:52** | **state** | AUTH 1: `decision_log` `0x6701`, `network_next` 4, `window_next` 4, `standin_sum` 5,100, `standin_count` 2 |
| **1 Jan 10:00** | **state** | AUTH 1: `network_next` 4, `window_base` 4; APPROVAL 8: `response` 15, `state` 0; APPROVAL 9: `response` 7, `state` 3; APPROVAL 10: `response` 6 |

### J08. The first TICK is ignored, in an open window

The TICK is stamped before the last one, so it is ignored and closes no window. It is accepted, so it levels: `network_next` becomes `window_next`, which is 2, and not `window_base`, which is 0.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 09:45 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 08:00 | TICK | ignored |
| **1 Jan 09:50** | **state** | AUTH 1: `network_next` 2, `window_base` 0, `window_next` 2, `decision_log` `0x11`, `holds_window` 200; WORLD 0: `run_tag` 2, `ticks_ignored` 1, `windows_settled` 10 |
| 1 Jan 09:55 | `AUTH_DECIDE` account 0, request 1, 5,000, `answer_ms` never | dropped |
| **1 Jan 09:55** | **state** | AUTH 1: `network_next` 2, `standin_sum` 0, `standin_count` 0, `decision_log` `0x11` |
| **1 Jan 10:00** | **state** | AUTH 1: `network_next` 2, `window_base` 2; WORLD 0: `windows_settled` 11 |

## The first TICK

### J09. The first TICK is ignored

As J02, with an ignored TICK directly after the change. A rule that levelled only in a settlement step would have let it pass: the ignored TICK writes the new tag, and with it goes the mark by which the step would have known that it is the first.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:00 | TICK | ignored |
| **1 Jan 10:05** | **state** | AUTH 1: `network_next` 2, `window_next` 2; WORLD 0: `run_tag` 2, `ticks_ignored` 1, `windows_settled` 11 |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 2, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 10:20 | request: account 0, request 2, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:21 | request: account 0, request 3, 20,000, `answer_ms` never | **emitted** |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 4, `standin_sum` 40,000, `standin_count` 2; WORLD 0: `windows_settled` 12; egress so far: requests 0, 1, 2, 3 |

### J10. The TICKs after the change are missing

Until a TICK comes the network goes on without the numbers of the first part. The repeat at 13:00 is counted. The one at 18:00 is not: 0 is now below 1. The TICK that comes at last levels the account and, because it closes a day, ends the counters.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100 | **emitted** |
| 1 Jan 10:00 | TICK | effective |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 13:00 | `AUTH_DECIDE` account 0, request 0, 6,000, `answer_ms` never | dropped |
| 1 Jan 18:00 | `AUTH_DECIDE` account 0, request 0, 6,000, `answer_ms` never | dropped |
| **1 Jan 18:00** | **state** | AUTH 1: `network_next` 1, `window_next` 3, `standin_sum` 6,000, `standin_count` 1; WORLD 0: `run_tag` 1 |
| 2 Jan 00:00 | TICK | effective |
| **2 Jan 00:00** | **state** | AUTH 1: `network_next` 3, `window_next` 3, `standin_sum` 0, `standin_count` 0; WORLD 0: `run_tag` 2, `days_closed` 1 |

### J11. The first TICK closes a day

It levels the account and resets the counters in one step. The two write different bytes, so their order does not show.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 22:30 | request: account 0, request 0, 20,000 | **emitted** |
| 1 Jan 22:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 23:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 23:30 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 23:30** | **state** | AUTH 1: `network_next` 1, `standin_sum` 20,000, `standin_count` 1 |
| 2 Jan 00:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **2 Jan 00:10** | **state** | AUTH 1: `network_next` 2, `standin_sum` 0, `standin_count` 0; WORLD 0: `run_tag` 2, `days_closed` 1 |

## What repeats can use up

### J12. Five repeats use up a whole day's limits

The most that repeats of the first part can do. Five of them, in ascending order and 10,000 cents each, use 5 × 10,000 = 50,000 cents and all five approvals. The next request is for one cent and is declined. At midnight the counters start again. In the whole year the five are declined and request 5 is approved.

Account 1 does the same with 100 cents each: 5 × 100 = 500 cents. For its request 5, of one cent, the sum would be 501 and far below its limit, but it would be the sixth approval. The number alone declines it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 10,000 | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 10,000 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 10,000 | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 10,000 | **emitted** |
| 1 Jan 09:40 | request: account 1, request 0, 100 | **emitted** |
| 1 Jan 09:41 | request: account 1, request 1, 100 | **emitted** |
| 1 Jan 09:42 | request: account 1, request 2, 100 | **emitted** |
| 1 Jan 09:43 | request: account 1, request 3, 100 | **emitted** |
| 1 Jan 09:44 | request: account 1, request 4, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 10,000, `answer_ms` never | dropped |
| 1 Jan 10:11 | `AUTH_DECIDE` account 0, request 1, 10,000, `answer_ms` never | dropped |
| 1 Jan 10:12 | `AUTH_DECIDE` account 0, request 2, 10,000, `answer_ms` never | dropped |
| 1 Jan 10:13 | `AUTH_DECIDE` account 0, request 3, 10,000, `answer_ms` never | dropped |
| 1 Jan 10:14 | `AUTH_DECIDE` account 0, request 4, 10,000, `answer_ms` never | dropped |
| **1 Jan 10:14** | **state** | AUTH 1: `standin_sum` 50,000, `standin_count` 5, `network_next` 5, `window_next` 5 |
| 1 Jan 10:20 | request: account 0, request 5, 1, `answer_ms` never | dropped |
| **1 Jan 10:20** | **state** | AUTH 1: `standin_sum` 50,000, `standin_count` 5, `network_next` 6, `decision_log` `0x7` |
| 1 Jan 10:30 | `AUTH_DECIDE` account 1, request 0, 100, `answer_ms` never | dropped |
| 1 Jan 10:31 | `AUTH_DECIDE` account 1, request 1, 100, `answer_ms` never | dropped |
| 1 Jan 10:32 | `AUTH_DECIDE` account 1, request 2, 100, `answer_ms` never | dropped |
| 1 Jan 10:33 | `AUTH_DECIDE` account 1, request 3, 100, `answer_ms` never | dropped |
| 1 Jan 10:34 | `AUTH_DECIDE` account 1, request 4, 100, `answer_ms` never | dropped |
| **1 Jan 10:34** | **state** | AUTH 2: `standin_sum` 500, `standin_count` 5, `network_next` 5, `window_next` 5 |
| 1 Jan 10:40 | request: account 1, request 5, 1, `answer_ms` never | dropped |
| **1 Jan 10:40** | **state** | AUTH 2: `standin_sum` 500, `standin_count` 5, `network_next` 6, `decision_log` `0x7` |
| 2 Jan 00:30 | request: account 0, request 6, 1, `answer_ms` never | **emitted** |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_sum` 1, `standin_count` 1, `network_next` 7; egress so far: requests 0 to 4, 0 to 4 of account 1, 6 |

### J13. Repeats that use nothing up

A repeat above the limit for one approval is declined, one without a route is not asked about, and one in time belongs to the issuer. None changes the counters. All three raise `network_next`: the network has seen their numbers.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100 | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 20,001, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 1, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 10:11 | `AUTH_DECIDE` account 0, request 1, 100, `answer_ms` never, issuer 2 | dropped |
| **1 Jan 10:11** | **state** | AUTH 1: `network_next` 2, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 10:12 | `AUTH_DECIDE` account 0, request 2, 100, `answer_ms` 2,000 | dropped |
| **1 Jan 10:12** | **state** | AUTH 1: `network_next` 3, `standin_sum` 0, `standin_count` 0, `window_next` 4, `decision_log` `0x0`; egress so far: requests 0 to 3 |

### J14. A request beyond the decision log

The window begins at 1, so request 17 has no entry in the log: 17 − 1 = 16. The network approves it, nobody else learns of it, and settlement gives it 15.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:10 | request: account 0, request 17, 100, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 18, `window_next` 18, `standin_sum` 100, `standin_count` 1, `decision_log` `0x0`; egress so far: request 0 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 18, `window_base` 18; APPROVAL 24: `response` 15 |

## What is carried over the change

### J15. A request limit that is half used

The limit of 3 was set in the first part and two requests have used it. The late request 2 is counted by the issuer and answered by the network. Request 3 is in time and finds the limit used up: code 5. The log is read from the right, 6 for request 2 and 5 for request 3.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 3 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 1: `request_limit` 3, `cycle_requests` 2, `limit_next` 2, `network_next` 0 |
| 1 Jan 10:20 | `AUTH_DECIDE` account 0, request 1, 100, `answer_ms` never | dropped |
| **1 Jan 10:20** | **state** | AUTH 1: `cycle_requests` 2, `limit_next` 2, `network_next` 2, `standin_sum` 100, `standin_count` 1 |
| 1 Jan 10:30 | request: account 0, request 2, 5,000, `answer_ms` never | **emitted** |
| 1 Jan 10:31 | request: account 0, request 3, 100 | dropped |
| **1 Jan 10:31** | **state** | AUTH 1: `cycle_requests` 3, `limit_next` 4, `network_next` 4, `decision_log` `0x56`, `standin_sum` 5,100, `standin_count` 2 |
| **1 Jan 11:00** | **state** | APPROVAL 9: `state` 0, `response` 6; APPROVAL 10: `state` 3, `response` 5 |

### J16. A hold of the first part ends in the second

The hold was confirmed at 1 January 10:00, second 86,400 + 36,000 = 122,400. Its term of 7 days, 604,800 seconds, is over at second 727,200, which is 8 January 10:00. It ends at the next midnight, second 9 × 86,400 = 777,600. The change stands on 3 January, two days after the confirmation, and neither writes the field nor lengthens the term.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000 | **emitted** |
| 3 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **8 Jan 00:00** | **state** | APPROVAL 7: `state` 1, `hold` 15,000, `settled_s` 122,400; LEDGER 3: `confirmed_holds` 15,000; AUTH 1: `open_to_buy` 85,000 |
| **9 Jan 00:00** | **state** | APPROVAL 7: `state` 4, `hold` 0, `settled_s` 777,600; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 100,000 |

### J17. The record leg comes after the change

The decision is a record of the first part and the record leg one of the second. The step at 10:00 finds a decided approval of 100 without its record leg and counts a `recon_break`. The step at 11:00 confirms it.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 0, `response` 1, `legs` 0; WORLD 0: `recon_breaks` 1 |
| 1 Jan 10:30 | `AUTH_RECORD` account 0, request 0, 100, `answer_ms` never | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `legs` 1, `hold` 100, `settled_s` 126,000; WORLD 0: `recon_breaks` 1 |

### J18. An advice for an approval of the first part

The issuer gave the approval itself, so the advice tells it nothing. The bit is set and nothing else happens.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:30 | `ADVICE` account 0, request 0, 100 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `legs` 5, `hold` 100, `settled_s` 122,400 |

### J19. A late fee, a payment that is owed, and the statement after the change

The change stands at 29 January, between the late fee and the statement that shows it.

- Statement 0 closes on 5 January and is cut at 6 January: new balance 40,000, minimum due the greater of 2,500 and 400, so 2,500. It is due on 28 January.
- Payment 1 arrives before payment 0, so number 0 is owed. 40,000 − 1,000 = 39,000.
- 28 January closes with 1,000 paid of 2,500. The fee is the lesser of 3,000 and the minimum due: 2,500. The balance is 41,500. **The change stands here.**
- Payment 0 arrives in the second part and clears the mark: 41,500 − 500 = 41,000.
- Statement 1 is cut at 6 February: 40,000 + 0 − 1,500 + 2,500 = 41,000, minimum due 410 + 2,500 = 2,910. Open-to-buy is 100,000 − 41,000 − 10,000 = 49,000 with the advised hold.

Parameters that differ: `DAYS = 60`. Then `C = 2` and `slot_count = 49`: STATEMENT 5, 6 and APPROVAL 9 to 28 for account 0.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 5 | dropped |
| 2 Jan 09:30 | request: account 0, request 0, 40,000 | **emitted** |
| 3 Jan 09:30 | `CLEARING` account 0, request 0, 40,000 | dropped |
| 20 Jan 10:00 | `PAYMENT` account 0, number 1, 1,000 | dropped |
| 29 Jan 00:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **29 Jan 00:00** | **state** | STATEMENT 5: `new_balance` 40,000, `minimum_due` 2,500, `cut_day` 21,189, `due_day` 21,211; LEDGER 3: `past_due` 1, `cycle_late_fee` 2,500, `posted_balance` 41,500, `cycle_payments` 1,000, `payments_owed` 1, `payment_next` 2 |
| 30 Jan 10:30 | `PAYMENT` account 0, number 0, 500 | dropped |
| **30 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 41,000, `cycle_payments` 1,500, `payments_owed` 0, `payment_next` 2 |
| 31 Jan 09:30 | request: account 0, request 1, 10,000, `answer_ms` never | **emitted** |
| 31 Jan 09:45 | `ADVICE` account 0, request 1, 10,000 | dropped |
| **6 Feb 00:00** | **state** | STATEMENT 6: `previous_balance` 40,000, `purchases` 0, `payments` 1,500, `late_fee` 2,500, `new_balance` 41,000, `flags` 1, `minimum_due` 2,910, `cut_day` 21,220, `due_day` 21,242; LEDGER 3: `cycle_late_fee` 0, `past_due` 0; AUTH 1: `open_to_buy` 49,000, `network_next` 2; APPROVAL 10: `state` 1, `response` 6, `hold` 10,000 |

### J20. The counts of WORLD and the last epoch go on

The tag is the only field of WORLD that tells the parts apart. The second part knows which epoch was the last: a CHECKPOINT with the number of `E` is not above it and is a dead letter. 49 TICKs stand from 1 January 00:00 to 3 January 00:00, and 73 to 4 January 00:00.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 08:00 | TICK | ignored |
| 3 Jan 00:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **3 Jan 00:00** | **state** | WORLD 0: `run_tag` 1, `windows_settled` 49, `days_closed` 2, `ticks_ignored` 1, `last_settle_ns` 1,830,470,400,000,000,000 |
| 3 Jan 00:30 | CHECKPOINT, `sequence_id` 1 | dead letter, reason 9 |
| **4 Jan 00:00** | **state** | WORLD 0: `run_tag` 2, `windows_settled` 73, `days_closed` 3, `ticks_ignored` 1, `last_settle_ns` 1,830,556,800,000,000,000; AUTH 1: `network_next` 1 |

### J21. Records that the first part rejects

Under version 5 an answer time is a non-zero byte in a zero field, and kind 7 is unknown. Both are dead letters, and they stay dead letters. The same records after the change are good. The rejected request has left no trace, so its number is free.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, `answer_ms` never | dead letter, reason 11 |
| 1 Jan 09:40 | `ADVICE` account 0, request 0, 100 | dead letter, reason 11 |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 1: `window_next` 0, `network_next` 0; APPROVAL 7: `legs` 0; egress so far: nothing |
| 1 Jan 10:00 | request: account 0, request 0, 100, `answer_ms` never | **emitted** |
| 1 Jan 10:01 | `ADVICE` account 0, request 0, 100 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `response` 6, `legs` 5, `hold` 100; AUTH 1: `network_next` 1, `standin_count` 1; egress so far: request 0 |

### J22. A request number that needs two bytes

Request 256 is beyond the log and raises `window_next` to 257, on both accounts. On account 0 the repeat of a lower number leaves `network_next` at 256. The TICK sets both bytes of each number.

Parameters that differ: `N = 300`. Then `slot_count = 607`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 256, 100 | dropped |
| 1 Jan 09:30 | request: account 1, request 256, 100 | dropped |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 257, `window_next` 257, `network_next` 0 |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 255, 100, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 256, `standin_sum` 100, `standin_count` 1 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 257, `window_next` 257; AUTH 2: `network_next` 257, `window_next` 257 |

## Restarts

### J23. A restart exactly at the change, and one before the first TICK

The process dies twice after the change: before it has read a record, and at 10:30. Both times it goes back to the image of `E`, reads the repeat again and counts it once. The third restart is from an image of the second part, which holds the levelled number.

Only the TICKs listed stand in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 00:00 | TICK | effective |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | TICK | effective |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| — | the process is killed and resumed from the image | — |
| **1 Jan 10:00** | **state** | AUTH 1: `network_next` 0, `window_next` 2; WORLD 0: `run_tag` 1 |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 1, `standin_sum` 20,000, `standin_count` 1 |
| — | the process is killed and resumed from the image | — |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 0, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 10:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| 1 Jan 11:00 | TICK | effective |
| 1 Jan 11:00 | CHECKPOINT, `sequence_id` 2 | commits |
| — | the process is killed and resumed from the image | — |
| 1 Jan 11:10 | `AUTH_DECIDE` account 0, request 0, 20,000, `answer_ms` never | dropped |
| **1 Jan 11:10** | **state** | AUTH 1: `network_next` 2, `standin_sum` 20,000, `standin_count` 1; WORLD 0: `run_tag` 2; egress so far: requests 0, 1 |

### J24. A program that loses the number at a restart

The table at CHECKPOINT 2 holds `network_next` 4. This is the right outcome. A program that comes back from every restart with `network_next` 0 has 0 at CHECKPOINT 3, where 4 is right, because the TICK at 12:00 is not the first after the change and leaves the number alone. If the rule levelled at *every* TICK, the same program would have 4 there, the right table, and the loss would show nowhere in this stream.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 11:30 | request: account 0, request 3, 100 | **emitted** |
| 1 Jan 11:40 | CHECKPOINT, `sequence_id` 2 | commits |
| **1 Jan 11:40** | **state** | AUTH 1: `network_next` 4, `window_base` 1, `window_next` 4 |
| — | the process is killed and resumed from the image | — |
| 1 Jan 12:00 | CHECKPOINT, `sequence_id` 3 | commits |
| **1 Jan 12:00** | **state** | AUTH 1: `network_next` 4, `window_base` 4, `window_next` 4 |

## From version 4 to version 5

### J25. A limit that the first part rejects

Version 4 does not know kind 6, so the first `LIMIT_SET` is a dead letter and the account has no limit after the change either. In a run of version 5 from the first record request 2 is refused: it is the third with a limit of 2. **This stream shows by its bytes that version 4 ran in the first part.** No generated stream does.

After the change the second `LIMIT_SET` allows 1 request. Request 3 is that one and request 4 is refused. The log is read from the right: 1, 1, 5 for the requests 2, 3, 4.

Parameters that differ: `PRIOR_R = 4`, `R = 5`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 08:30 | `LIMIT_SET` account 0, 2 requests | dead letter, reason 11 |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | AUTH 1: `request_limit` 0, `cycle_requests` 0, `limit_next` 0; WORLD 0: `run_tag` 1 |
| 1 Jan 10:30 | request: account 0, request 2, 100 | **emitted** |
| 1 Jan 10:40 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 10:45 | request: account 0, request 3, 100 | **emitted** |
| 1 Jan 10:46 | request: account 0, request 4, 100 | dropped |
| **1 Jan 10:46** | **state** | AUTH 1: `request_limit` 1, `cycle_requests` 1, `limit_next` 5, `decision_log` `0x511`; egress so far: requests 0 to 3 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 0, `window_next` 5; WORLD 0: `run_tag` 2 |

### J26. A change from 4 to 5 inside a window

This change is offered at every barrier. Nothing is levelled, because version 5 has no field that a request of the first part would have written: `network_next` belongs to version 6, and its bytes stay 0.

Parameters that differ: `PRIOR_R = 4`, `R = 5`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:45 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 09:45** | **state** | AUTH 1: `decision_log` `0x1`, `holds_window` 100, `window_base` 0, `window_next` 1 |
| 1 Jan 09:50 | `LIMIT_SET` account 0, 1 request | dropped |
| 1 Jan 09:55 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 09:56 | request: account 0, request 2, 100 | dropped |
| **1 Jan 09:56** | **state** | AUTH 1: `decision_log` `0x511`, `holds_window` 200, `cycle_requests` 1, `limit_next` 3 |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 3, `network_next` 0, `open_to_buy` 99,800; WORLD 0: `run_tag` 2, `recon_breaks` 0 |

## Parameters

### J27. Run parameters of a changed year

With the other parameters of this file:

| Value | Year |
|---|---|
| `PRIOR_R = 5`, `R = 6` | accepted |
| `PRIOR_R = 4`, `R = 5` | accepted |
| `PRIOR_R = 4`, `R = 6` | refused |
| `PRIOR_R = 3`, `R = 4` | refused |
| `PRIOR_R = 2`, `R = 3` | refused |
| `PRIOR_R = 1`, `R = 2` | refused |
| `PRIOR_R = 5`, `R = 5` | refused |
| `PRIOR_R = 6`, `R = 5` | refused |
| `PRIOR_R = 5`, `R = 4` | refused |
| `PRIOR_R = 6`, `R = 7` | refused |
| `PRIOR_TAG = 2` | refused; the second part has it |
| `PRIOR_TAG = 0` | refused |
| `PRIOR_TAG = 18,446,744,073,709,551,615` | accepted |
| `CHANGE_EPOCH = 0` | refused |
| `CHANGE_EPOCH = 18,446,744,073,709,551,615` | accepted |
| `STANDIN_DAY_COUNT = 256` | refused, as in a year without a change |
| `PRIOR_R = 4`, `R = 5`, `STANDIN_DAY_COUNT = 256`, handed over other than by a manifest | accepted; the value is not read |

## The two directories

The directories, files and code names are those of `../engine/engine-design.md` §5.8. J28 to J30 share one year, with the parameters of this file. Its first run has version 5 and stops at CHECKPOINT 2:

| From | To | Records of the first stream | Their number |
|---|---|---|---|
| 31 Dec 23:00 | | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | 1 |
| 1 Jan 00:00 | 08:00 | nine TICKs, one at each hour | 9 |
| 08:30 | | request 0, 100 | 2 |
| 09:00 | | TICK, CHECKPOINT 1 | 2 |
| 09:30 | | request 1, 15,000 | 2 |
| 10:00 | | TICK, CHECKPOINT 2 | 2 |
| 10:30 | 12:00 | request 3, 20,000; TICK, CHECKPOINT 3; request 4, 500; TICK, CHECKPOINT 4; END_OF_STREAM | 9 |

The second stream is the same, but for requests 3 and 4, whose `answer_ms` is never.

### J28. The numbers of the successor manifest

Up to CHECKPOINT 2 there are 1 + 9 + 2 + 2 + 2 + 2 = 18 records. Both requests are approved, so egress has 2, and nothing is a dead letter. The hash of no dead letters is the SHA-256 of the empty text. The whole stream has 18 + 9 = 27 records, 27 × 128 = 3,456 bytes.

| Line | Value |
|---|---|
| `format` | 2 |
| `rules_version` | 6 |
| `ingress_bytes` | 3456 |
| `predecessor_rules_version` | 5 |
| `change_epoch` | 2 |
| `change_records` | 18 |
| `change_egress_records` | 2 |
| `change_dlq_records` | 0 |
| `change_dlq_sha256` | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |

### J29. What a start makes of the second directory

"Resumes at 2" means that the second part begins behind CHECKPOINT 2. Every refusal leaves every file as it was. "Computed again" says that the last line of the manifest was made to fit after the change; nothing prevents that.

| What was done to the directory | A start |
|---|---|
| nothing | resumes at 2 |
| the image of epoch 4 of the second part in place of that of `E` | resumes at 4 |
| the image of epoch 3 of the second part beside that of `E` | resumes at 3 |
| `first.manifest` is gone | `NC-E-INPUT-MISSING` |
| a line of `ingress.manifest` changed, the identity not | `CARD-E-MANIFEST` |
| a line of `first.manifest` changed, the identity not | `CARD-E-MANIFEST` |
| the manifest of another first run, with `hold_days = 8`, as `first.manifest` | `CARD-E-PREDECESSOR`: not the identity that is named |
| `predecessor_rules_version = 4`, the identity computed again | `CARD-E-PREDECESSOR`: the first manifest says 5 |
| `hold_days = 8`, the identity computed again | `CARD-E-PREDECESSOR`: the first manifest says 7 |
| `change_epoch = 3`, the identity computed again | `CARD-E-PREDECESSOR`: record 18 is CHECKPOINT 2 |
| `change_state_root` of another table, the identity computed again | `CARD-E-IMAGE-FOREIGN` |
| `issuers = 5`, the identity computed again | `CARD-E-PREDECESSOR`: the first manifest says 4 |
| `change_dlq_sha256` of another text, the identity computed again | `CARD-E-PREDECESSOR` |
| `change_egress_records = 1` with the hash of that one record, the identity computed again | `CARD-E-IMAGE-FOREIGN`: the image counts 2 |
| `format = 1`, the identity computed again | `CARD-E-MANIFEST`: ten lines that do not belong there |
| `format = 2` without the ten lines | `CARD-E-MANIFEST` |
| a byte of the first record of `ingress.bin` | `CARD-E-INGRESS-MISMATCH` |
| the same byte, `ingress_sha256` and the identity computed again | `CARD-E-PREDECESSOR`: not the records of the first part |
| a byte of the first record of `egress.bin` | `CARD-E-PREDECESSOR` |
| no image | `CARD-E-PREDECESSOR` |
| a byte of the image, its root not computed again | `NC-E-SAVEPOINT-INVALID` |
| a byte of the image, its root computed again | `CARD-E-IMAGE-FOREIGN` |
| the same, `change_state_root` and the identity computed again | **resumes at 2**: no check of a start finds it; the oracle's table at `E` is another |
| the count of egress in the header of the image one lower, the header's checksum computed again | `CARD-E-IMAGE-FOREIGN` |
| the count of dead letters there one higher, the same | `CARD-E-IMAGE-FOREIGN` |
| the image of epoch 1 of the first run beside that of `E` | `CARD-E-IMAGE-FOREIGN` |
| the image of epoch 3 of the first run, had it gone on, in place of that of `E` | `CARD-E-IMAGE-FOREIGN` |
| a stream whose CHECKPOINT 3 stands before the next TICK, every line made for it | `CARD-E-PREDECESSOR` |
| the same, with the image of epoch 3 of the first run, which has the tag of the first part | `CARD-E-PREDECESSOR`: the stream is refused before an image is looked at |
| a stream with one CHECKPOINT after that of `E`, which has the number 2 again, every line made for it | `CARD-E-PREDECESSOR`: the run accepts none after `E` |
| a first run stopped inside a window, every line made for it | `CARD-E-PREDECESSOR` |
| `--apply-rules 5` | `CARD-E-VERSION` |
| the image of epoch 3 of the second part in the directory of the first run | `CARD-E-IMAGE-FOREIGN` |

### J30. When a second directory is made

The year may change under the version named last. Where nothing else is said the second stream is the one above, for version 5 as the newer one the first.

| The first run; the newer version | Result |
|---|---|
| version 5, stopped at epoch 2; version 6 | written |
| version 4, stopped at epoch 2; version 5 | written |
| version 4, stopped inside a window; version 5 | written |
| version 5, stopped inside a window; version 6 | `CARD-E-PREDECESSOR` |
| version 4; version 6 | `CARD-E-VERSION` |
| version 5; version 4 | `CARD-E-VERSION` |
| version 5; version 5 | `CARD-E-VERSION` |
| version 5, stopped before the first TICK; version 6 | `CARD-E-IMAGE-UNTAGGED` |
| version 5, no savepoint yet; version 6 | `CARD-E-PREDECESSOR` |
| version 5, finished; version 6 | `CARD-E-PREDECESSOR`: nothing follows the last CHECKPOINT |
| version 5, stopped at epoch 2, a new stream without a TICK before CHECKPOINT 3; version 6 | `CARD-E-PREDECESSOR` |
| version 5, stopped at epoch 2, a new stream with another record before `E`; version 6 | `CARD-E-PREDECESSOR` |
| the second directory of a changed year; version 6 | `CARD-E-PREDECESSOR`: a year changes once |
| version 5, stopped at epoch 2, its `epochs.tsv` with a line `applied 0 4`; version 6 | `CARD-E-PREDECESSOR`: a year changes once |
| version 5, stopped at epoch 2, without an `epochs.tsv`; version 6 | `CARD-E-PREDECESSOR`: nothing says which version ran |

## Purchases that the whole year decides otherwise, and damaged records

### J31. Late repeats change what is approved after them

A late repeat uses up a part of the network's limits and nothing else. What comes after it can then be decided otherwise than in the whole year, in both directions, and no limit is broken in either year.

Account 0, the cardholder's money. Of the 40,000 cents request 0 takes all, and requests 1 and 2 are declined for want of funds. The clearing of request 0 is for 10,000, so 30,000 are free from 11:00 on. The late repeats of 1 and 2 use up 2 × 20,000 = 40,000 cents of the network's 50,000. Request 3 would bring the sum to 60,000 and is declined. The whole year approves it, its advice comes, and the hold leaves 10,000. So request 4 of 20,000 is declined there. Here the advice finds no approval, nothing is held, and request 4 is approved.

Account 1, the network's sum. The late repeat of 10,100 is counted. Request 1 brings the sum to 30,100. Request 2 would bring it to 50,100 and is declined. Request 3 brings it to 45,100 and is approved. The whole year does not count the repeat: it approves request 2, with a sum of 40,000, and declines request 3, which would make it 55,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 40,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 40,000 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 20,000 | dropped |
| 1 Jan 09:40 | request: account 1, request 0, 10,100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| **1 Jan 10:00** | **state** | APPROVAL 8: `response` 2; APPROVAL 9: `response` 2; AUTH 1: `open_to_buy` 0 |
| 1 Jan 10:01 | `CLEARING` account 0, request 0, 10,000 | dropped |
| 1 Jan 10:05 | `AUTH_DECIDE` account 0, request 1, 20,000, `answer_ms` never | dropped |
| 1 Jan 10:06 | `AUTH_DECIDE` account 0, request 2, 20,000, `answer_ms` never | dropped |
| **1 Jan 10:06** | **state** | AUTH 1: `standin_sum` 40,000, `standin_count` 2, `network_next` 3 |
| 1 Jan 10:10 | request: account 0, request 3, 20,000, `answer_ms` never | dropped |
| 1 Jan 10:15 | `ADVICE` account 0, request 3, 20,000 | dropped |
| 1 Jan 10:20 | `AUTH_DECIDE` account 1, request 0, 10,100, `answer_ms` never | dropped |
| 1 Jan 10:21 | request: account 1, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 10:22 | request: account 1, request 2, 20,000, `answer_ms` never | dropped |
| 1 Jan 10:23 | request: account 1, request 3, 15,000, `answer_ms` never | **emitted** |
| **1 Jan 11:00** | **state** | AUTH 1: `open_to_buy` 30,000, `standin_sum` 40,000, `standin_count` 2, `network_next` 4; APPROVAL 10: `response` 7; AUTH 2: `standin_sum` 45,100, `standin_count` 3, `network_next` 4; APPROVAL 28: `response` 6; APPROVAL 29: `response` 7; APPROVAL 30: `response` 6 |
| 1 Jan 11:30 | request: account 0, request 4, 20,000 | **emitted** |
| **1 Jan 12:00** | **state** | APPROVAL 11: `response` 1; AUTH 1: `open_to_buy` 10,000; egress so far: request 0, 0 of account 1, 1 of account 1, 3 of account 1, 4 |

### J32. A damaged request and a damaged TICK in the stretch

"damaged:" stands for the record with the lowest bit of its byte 30 changed after its CRC was computed. The host rejects it, and a rejected record does nothing: the network has not seen the request, and the TICK levels nothing and writes no tag. The repeat after it is still one that the network does not know. The next good TICK levels.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100 | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100 | **emitted** |
| 1 Jan 10:00 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 10:10 | damaged: `AUTH_DECIDE` account 0, request 5, 100, `answer_ms` never | dead letter, reason 4 |
| **1 Jan 10:10** | **state** | AUTH 1: `network_next` 0, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 10:30 | damaged: TICK | dead letter, reason 4 |
| **1 Jan 10:30** | **state** | AUTH 1: `network_next` 0, `window_next` 2; WORLD 0: `run_tag` 1, `ticks_ignored` 0 |
| 1 Jan 10:40 | `AUTH_DECIDE` account 0, request 0, 100, `answer_ms` never | dropped |
| **1 Jan 10:40** | **state** | AUTH 1: `network_next` 1, `standin_sum` 100, `standin_count` 1 |
| **1 Jan 11:00** | **state** | AUTH 1: `network_next` 2, `window_next` 2; WORLD 0: `run_tag` 2; egress so far: requests 0, 1 |

### J33. The last entry of the decision log

Sixteen requests fill the log before a change inside their window: request 15 has the entry 15 − 0 = 15, the last one. Its late repeat finds the entry taken, so it is a repeat (J02) and no request beyond the log (J14).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | sixteen requests: account 0, requests 0 to 15, 100 each | **emitted** |
| 1 Jan 09:40 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:50 | `AUTH_DECIDE` account 0, request 15, 100, `answer_ms` never | dropped |
| **1 Jan 09:50** | **state** | AUTH 1: `network_next` 16, `window_base` 0, `window_next` 16, `standin_sum` 100, `standin_count` 1 |
| **1 Jan 10:00** | **state** | AUTH 1: `network_next` 16, `window_base` 16; APPROVAL 22: `response` 1; egress so far: requests 0 to 15 |
