# entry limits — Worked Examples (rules version 20)

Rules: `entry-limits-design.md`. Requirement lines: `entry-limits-specs.md`. Every number here follows from those lines and from the lines of the versions before. Two models of the rules (`gym/card-year/third-model/entry-limits/`) give every value below, and a script raises each number of a result by one and sees that the example then disagrees. `STANDIN_DAY2_SUM` to `STANDIN_DAY4_SUM` are 75,000 and `STANDIN_DAY2_COUNT` to `STANDIN_DAY4_COUNT` 8 in every example; none reaches the second day of a block. Examples with a reversal or with a charge in parts are in `entry-limits-waiting-examples.md`.

**Common to all examples**, unless one says otherwise:

- The parameters are those of `tokens-examples.md` with `R = 20`: `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 20`, `I = 4`, `RUN_TAG = 1`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `STANDIN_TIMER_MS = 2,000`, `STANDIN_MAX_AMOUNT = 20,000`, `STANDIN_DAY_SUM = 50,000`, `STANDIN_DAY_COUNT = 5`; and `ENTRY_MAX_SWIPED = 50,000`, `ENTRY_MAX_KEYED = 20,000`, `ENTRY_MAX_ON_FILE = 100,000`, `ENTRY_MAX_ONLINE = 50,000`, `ENTRY_POINTS = 100`.
- Slots, TICKs, "request:", "dropped", "refused", presentations, numbers and rows marked **state** are used as in `tokens-examples.md`: AUTH slots 1 and 2, LEDGER 3 and 4, and the approvals of account 0 from slot 7 and those of account 1 from slot 27.
- "requests 0 to 9: …, 100 each" are ten requests with both legs, in this order; "`CLEARING`s" in the same way.
- In a `decision_log` the last digit is the lowest request number of the window. `b` is 11, `DECLINED_ENTRY`.
- `card_left` is read with its sign. A `presentation` of 128 or more has the mark: 70 is an online purchase that proves nothing, 198 the same with the virtual card.

## Ceilings and points

### E01. Each ceiling, and one cent above it

Points are switched off, so that only the ceilings are at work. An online purchase whose authentication brought no result has the same ceiling as one without any. A proven purchase has none.

Parameters that differ: `ENTRY_POINTS = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 50,000, swipe | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 50,001, swipe | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 20,000, keyed | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 20,001, keyed | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 100,000, on file | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 100,001, on file | dropped |
| 1 Jan 09:36 | request: account 0, request 6, 50,000, online | **emitted** |
| 1 Jan 09:37 | request: account 0, request 7, 50,001, online | dropped |
| 1 Jan 09:38 | request: account 0, request 8, 50,001, online without a result | dropped |
| 1 Jan 09:39 | request: account 0, request 9, 50,001, online confirmed | **emitted** |
| 1 Jan 09:40 | request: account 0, request 10, 100,001, chip | **emitted** |
| 1 Jan 09:41 | request: account 0, request 11, 100,001, contactless | **emitted** |
| **1 Jan 09:41** | **state** | AUTH 1: `decision_log` `0x111bb1b1b1b1`, `holds_window` 470,003, `entry_points` 0, `network_next` 12, `window_next` 12; egress so far: requests 0, 2, 4, 6, 9, 10, 11 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `response` 1, `hold` 50,000; APPROVAL 8: `state` 3, `response` 11, `presentation` 67, `hold` 0; AUTH 1: `open_to_buy` 529,997 |

### E02. What a request costs

One point for the request, and one for each full 100 dollars in it. A chip purchase of 1,500 dollars costs nothing.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 9,999, keyed | **emitted** |
| **1 Jan 09:30** | **state** | AUTH 1: `entry_points` 1 |
| 1 Jan 09:31 | request: account 0, request 1, 10,000, keyed | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 3 |
| 1 Jan 09:32 | request: account 0, request 2, 19,999, keyed | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `entry_points` 5 |
| 1 Jan 09:33 | request: account 0, request 3, 20,000, keyed | **emitted** |
| **1 Jan 09:33** | **state** | AUTH 1: `entry_points` 8 |
| 1 Jan 09:34 | request: account 0, request 4, 99,999, on file | **emitted** |
| **1 Jan 09:34** | **state** | AUTH 1: `entry_points` 18 |
| 1 Jan 09:35 | request: account 0, request 5, 100,000, on file | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `entry_points` 29 |
| 1 Jan 09:36 | request: account 0, request 6, 150,000, chip | **emitted** |
| **1 Jan 09:36** | **state** | AUTH 1: `entry_points` 29, `decision_log` `0x1111111` |

### E03. One point too many, and then one that fits

Request 0 costs 5. Request 1 costs 6, one too many, and uses nothing up, so that request 2, for 5, fits exactly. After that no claimed request passes and every proven one does.

Parameters that differ: `ENTRY_POINTS = 10`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 49,999, on file | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 50,000, on file | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 5 |
| 1 Jan 09:32 | request: account 0, request 2, 40,000, on file | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1, keyed | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 1, chip | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 1, online confirmed | **emitted** |
| 1 Jan 09:36 | request: account 0, request 6, 1, online | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `entry_points` 10, `decision_log` `0xb11b1b1`, `holds_window` 90,001; egress so far: requests 0, 2, 4, 5 |

### E04. A hundred requests of one cent

A stranger has the bare number and sends a hundred typed requests of one cent. Sixteen are approved; for the others the log of the window has no room, and they use their points all the same. From then on the subscription of request 100 is declined until the cycle closes on the 15th. The card itself, a phone and a confirmed online purchase go on working.

Parameters that differ: `N = 120`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | requests 0 to 15: account 0, 1 each, keyed | **emitted**, each |
| 1 Jan 09:31 | requests 16 to 99: account 0, 1 each, keyed | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 100, `holds_window` 16, `network_next` 100 |
| 1 Jan 10:30 | request: account 0, request 100, 3,000, on file | dropped |
| 1 Jan 10:31 | request: account 0, request 101, 3,000, chip | **emitted** |
| 1 Jan 10:32 | request: account 0, request 102, 3,000, contactless | **emitted** |
| 1 Jan 10:33 | request: account 0, request 103, 3,000, online confirmed | **emitted** |
| **1 Jan 10:33** | **state** | AUTH 1: `entry_points` 100, `decision_log` `0x111b` |
| 15 Jan 23:30 | request: account 0, request 104, 3,000, on file | dropped |
| 16 Jan 00:30 | request: account 0, request 105, 3,000, on file | **emitted** |
| **16 Jan 00:30** | **state** | AUTH 1: `entry_points` 1, `decision_log` `0x1` |

### E05. The most that a number alone can take

Ten purchases of 999.99 dollars from a merchant's file cost ten points each. Together they are 9,999.90 dollars, and no other choice of claimed requests in one cycle is worth more.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,500,000, cycle day 15 | dropped |
| 1 Jan 09:30 | requests 0 to 9: account 0, 99,999 each, on file | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 10, 1, on file | dropped |
| 1 Jan 09:32 | request: account 0, request 11, 100,000, chip | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `entry_points` 100, `holds_window` 1,099,990, `decision_log` `0x1b1111111111` |

### E06. Declined, and the points are used

The network asks no issuer before it takes the points. Request 0 is declined for lack of credit, request 1 for a virtual card that was never issued, request 2 by the limit of the card. Account 1 is not open.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 10,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,000, keyed | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `entry_points` 3 |
| 1 Jan 09:31 | request: account 0, request 1, 100, online, virtual card | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 4 |
| 1 Jan 09:32 | `CREDENTIAL` account 0, issue virtual card, reusable, 50, last month 3 | dropped |
| 1 Jan 09:33 | request: account 0, request 2, 100, online, virtual card | dropped |
| 1 Jan 09:34 | request: account 1, request 0, 100, keyed | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `entry_points` 5, `decision_log` `0xa92`; AUTH 2: `entry_points` 1, `decision_log` `0x3` |

### E07. What uses no points

Only one point is there. An amount above its ceiling, another issuer than the account's, a token that is not good, a chip without its value, which is a dead letter, a request that the network answers and a proven one leave it. Then request 6 takes it.

Parameters that differ: `ENTRY_POINTS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 20,001, keyed | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 100, on file, issuer 9 | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, on file, second token | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, chip without a value | refused |
| 1 Jan 09:34 | request: account 0, request 4, 100, on file, `answer_ms` never | **emitted** |
| 1 Jan 09:35 | request: account 0, request 5, 100, chip | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `entry_points` 0, `decision_log` `0x16094b` |
| 1 Jan 09:36 | request: account 0, request 6, 100, keyed | **emitted** |
| 1 Jan 09:37 | request: account 0, request 7, 100, keyed | dropped |
| **1 Jan 09:37** | **state** | AUTH 1: `entry_points` 1, `decision_log` `0xb116094b` |

### E08. A number that was passed

Request 3 comes after request 5 and is refused, though it may be honest. Request 4 is proven and is not asked for its number. The repeats of 3 and 5 find their answers. Request 7 is proven and raises the number all the same, so request 6 is refused.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 5, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 3, 100, keyed | dropped |
| 1 Jan 09:32 | request: account 0, request 4, 100, chip | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, keyed | dropped |
| 1 Jan 09:34 | request: account 0, request 5, 100, keyed | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `entry_points` 1, `decision_log` `0x11b000`, `network_next` 6 |
| 1 Jan 09:35 | request: account 0, request 7, 100, chip | **emitted** |
| 1 Jan 09:36 | request: account 0, request 6, 100, keyed | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `entry_points` 1, `decision_log` `0x1b11b000`, `network_next` 8; egress so far: requests 5, 4, 7 |

### E09. Without points the number does not matter

The same first two requests with `ENTRY_POINTS` 0. The ceiling stays.

Parameters that differ: `ENTRY_POINTS = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 5, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 3, 100, keyed | **emitted** |
| 1 Jan 09:32 | request: account 0, request 6, 20,001, keyed | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `entry_points` 0, `decision_log` `0xb101000` |

### E10. The close of a cycle

The cycle of account 0 closes with the 1st, that of account 1 with the 15th. The step at 23:00 gives nothing back, the one at midnight only to account 0, and the midnight after it to nobody.

Parameters that differ: `ENTRY_POINTS = 3`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 22:30 | request: account 0, request 0, 20,000, keyed | **emitted** |
| 1 Jan 22:31 | request: account 1, request 0, 100, keyed | **emitted** |
| 1 Jan 23:30 | request: account 0, request 1, 1, keyed | dropped |
| **1 Jan 23:30** | **state** | AUTH 1: `entry_points` 3; AUTH 2: `entry_points` 1 |
| **2 Jan 00:00** | **state** | AUTH 1: `entry_points` 0; AUTH 2: `entry_points` 1; LEDGER 3: `cycles_closed` 1; LEDGER 4: `cycles_closed` 0 |
| 2 Jan 00:30 | request: account 0, request 2, 20,000, keyed | **emitted** |
| **3 Jan 00:00** | **state** | AUTH 1: `entry_points` 3; LEDGER 3: `cycles_closed` 1 |

### E11. Beyond the log

The seventeenth request of a window gets no answer. The network does not know that and takes its point.

Parameters that differ: `ENTRY_POINTS = 17`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | requests 0 to 15: account 0, 100 each, keyed | **emitted**, each |
| 1 Jan 09:31 | request: account 0, request 16, 100, keyed | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 17, `network_next` 17 |
| 1 Jan 10:30 | request: account 0, request 17, 100, keyed | dropped |
| 1 Jan 10:31 | request: account 0, request 18, 100, chip | **emitted** |
| **1 Jan 10:31** | **state** | AUTH 1: `entry_points` 17, `decision_log` `0x1b`; APPROVAL 23: `state` 3, `response` 15 |

### E12. A late issuer

The one point is used, and the ceiling for typed numbers is 50 dollars. Requests 1 and 2 are answered by the network, which asks for neither and lends within its own limits. Request 4 is above those.

Parameters that differ: `ENTRY_POINTS = 1`, `ENTRY_MAX_KEYED = 5,000`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,000, swipe, `answer_ms` never | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 15,000, keyed, `answer_ms` never | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 100, keyed, `answer_ms` 2,000 | dropped |
| 1 Jan 09:34 | request: account 0, request 4, 20,001, keyed, `answer_ms` never | dropped |
| **1 Jan 09:34** | **state** | AUTH 1: `entry_points` 1, `decision_log` `0x7b661`, `standin_sum` 35,000, `standin_count` 2 |

### E13. Every pair of reasons

Each cell is one request on file, in time, to which the reason of its row and that of its column both apply. On the diagonal there is one reason alone. The amount is 100. *Presentation* is a value where none belongs: the request is a dead letter then, whatever else applies to it, and gets no code and uses no point: *dead*; *points* and *overtaken* say that all points are used, and that the network has seen a higher request number. *Token*: the first token, never issued. *Card number*: the virtual card, ended. *Request limit*: a limit of 1, used up. *Ceiling*: 50 for the entry mode. *Control*: a virtual card with 50 left. *Funds*: a credit limit of 50.

The code:

| | route | token | card number | not open | presentation | request limit | ceiling | points | overtaken | control | funds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| route | 4 | 4 | 4 | 4 | dead | 4 | 4 | 4 | 4 | 4 | 4 |
| token | 4 | 9 | — | 9 | dead | 9 | 9 | 9 | 9 | — | 9 |
| card number | 4 | — | 9 | 9 | dead | 9 | 9 | 9 | 9 | 9 | 9 |
| not open | 4 | 9 | 9 | 3 | dead | 3 | 3 | 3 | 3 | 3 | 3 |
| presentation | dead | dead | dead | dead | dead | dead | dead | dead | dead | dead | dead |
| request limit | 4 | 9 | 9 | 3 | dead | 5 | 5 | 5 | 5 | 5 | 5 |
| ceiling | 4 | 9 | 9 | 3 | dead | 5 | 11 | 11 | 11 | 11 | 11 |
| points | 4 | 9 | 9 | 3 | dead | 5 | 11 | 11 | 11 | 11 | 11 |
| overtaken | 4 | 9 | 9 | 3 | dead | 5 | 11 | 11 | 11 | 11 | 11 |
| control | 4 | — | 9 | 3 | dead | 5 | 11 | 11 | 11 | 10 | 10 |
| funds | 4 | 9 | 9 | 3 | dead | 5 | 11 | 11 | 11 | 10 | 2 |

The points that the request uses:

| | route | token | card number | not open | presentation | request limit | ceiling | points | overtaken | control | funds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| route | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| token | 0 | 0 | — | 0 | 0 | 0 | 0 | 0 | 0 | — | 0 |
| card number | 0 | — | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 1 |
| not open | 0 | 0 | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 1 |
| presentation | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| request limit | 0 | 0 | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 1 |
| ceiling | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| points | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| overtaken | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| control | 0 | — | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 1 |
| funds | 0 | 0 | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 1 |

### E14. The request limit

Two requests are allowed. Request 1 is refused by its ceiling and counts there. Request 2 is refused by the request limit and uses its point. Request 3 has both reasons, and the request limit speaks first.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 2 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 20,001, keyed | dropped |
| 1 Jan 09:32 | request: account 0, request 2, 100, keyed | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 20,001, keyed | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `decision_log` `0x55b1`, `cycle_requests` 2, `entry_points` 2 |

### E15. Tokens

A phone proves each purchase and uses nothing. A number in the file of merchant 77 is claimed each time and uses points like the card itself; used at merchant 78 it is not good and uses none. Neither leaves the mark of a virtual card on its approval.

Parameters that differ: `ENTRY_POINTS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue first token, device wallet, last month 3 | dropped |
| 31 Dec 23:11 | `CREDENTIAL` account 0, issue second token, merchant's file, merchant 77, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, contactless, first token | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 100, on file, second token | **emitted** |
| 1 Jan 09:32 | request: account 0, request 2, 100, on file, second token, merchant 78 | dropped |
| 1 Jan 09:33 | request: account 0, request 3, 100, on file, second token | **emitted** |
| 1 Jan 09:34 | request: account 0, request 4, 100, on file, second token | dropped |
| 1 Jan 09:35 | request: account 0, request 5, 100, contactless, first token | **emitted** |
| **1 Jan 09:35** | **state** | AUTH 1: `entry_points` 2, `decision_log` `0x1b1911`; APPROVAL 7: `presentation` 34; APPROVAL 8: `presentation` 69 |

### E16. A cost above 255

No ceiling. Request 0 costs 256 points and request 1 costs 10,000; neither number fits into the byte that keeps the points, and neither may be cut to it. Request 2 costs 255.

Parameters that differ: `ENTRY_MAX_ON_FILE = 0`, `ENTRY_POINTS = 255`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 99,999,999, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 2,550,000, on file | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 99,999,999, on file | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 0 |
| 1 Jan 09:32 | request: account 0, request 2, 2,549,999, on file | **emitted** |
| 1 Jan 09:33 | request: account 0, request 3, 1, on file | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `entry_points` 255, `decision_log` `0xb1bb` |

### E17. Before the account is open

The network cannot see whether an account is open. Two requests before the opening use the points of the first cycle up.

Parameters that differ: `ENTRY_POINTS = 2`.

| When | Record | Outcome |
|---|---|---|
| 1 Jan 09:30 | request: account 0, request 0, 1, keyed | dropped |
| 1 Jan 09:31 | request: account 0, request 1, 1, keyed | dropped |
| 1 Jan 09:32 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:33 | request: account 0, request 2, 100, keyed | dropped |
| 1 Jan 09:34 | request: account 0, request 3, 100, chip | **emitted** |
| **1 Jan 09:34** | **state** | AUTH 1: `entry_points` 2, `decision_log` `0x1b33` |

### E18. A kill between two requests

The points stand in the image. A run that lost them would approve request 1.

Parameters that differ: `ENTRY_POINTS = 2`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000, keyed | **emitted** |
| 1 Jan 09:30 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:31 | request: account 0, request 1, 1, keyed | dropped |
| — | the process is killed and resumed from the image | — |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 2, `decision_log` `0x1` |
| 1 Jan 09:31 | request: account 0, request 1, 1, keyed | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `entry_points` 2, `decision_log` `0xb1` |

## What a virtual card gets back

### E19. A lower charge

A card with a limit of 100 dollars. 80 are approved and 60 charged. For account 0 the hold is confirmed first and charged an hour later; for account 1 one step does both. Both end with 40 left.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | `CLEARING` account 1, request 0, 6,000 | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `card_left` 2,000; AUTH 2: `card_left` 2,000 |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; AUTH 2: `card_left` 4,000; APPROVAL 7: `state` 1, `hold` 8,000, `presentation` 198; APPROVAL 27: `state` 2, `posted` 6,000, `presentation` 198 |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 6,000 | dropped |
| **1 Jan 10:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 4,000 |
| 1 Jan 11:30 | request: account 0, request 1, 4,001, online, virtual card | dropped |
| 1 Jan 11:31 | request: account 0, request 2, 4,000, online, virtual card | **emitted** |
| **1 Jan 11:31** | **state** | AUTH 1: `card_left` 0, `decision_log` `0x1a`, `entry_points` 3 |

### E20. A higher charge

The charge takes more than the approval did. Account 1 is charged past the limit of the card: the amount left is below 0, and not one cent is approved.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 9,500 | dropped |
| 1 Jan 10:31 | `CLEARING` account 1, request 0, 10,500 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 500; AUTH 2: `card_left` −500; APPROVAL 7: `flags` 2, `posted` 9,500 |
| 1 Jan 11:30 | request: account 0, request 1, 500, online, virtual card | **emitted** |
| 1 Jan 11:31 | request: account 1, request 1, 1, online, virtual card | dropped |
| **1 Jan 11:31** | **state** | AUTH 1: `card_left` 0; AUTH 2: `card_left` −500, `decision_log` `0xa` |

### E21. A hold that ends, and a charge after it

The hold is confirmed at 10:00 on the 1st and ends with the first step at midnight that is seven days later or more, that of the 9th. Its amount is there for request 1. Then the first purchase is charged after all. When the second hold ends, only the late charge is left standing against the limit.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| **8 Jan 23:30** | **state** | AUTH 1: `card_left` 2,000 |
| **9 Jan 00:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 4, `hold` 0 |
| 9 Jan 09:30 | request: account 0, request 1, 5,000, online, virtual card | **emitted** |
| **9 Jan 09:30** | **state** | AUTH 1: `card_left` 5,000 |
| 9 Jan 10:30 | `CLEARING` account 0, request 0, 8,000 | dropped |
| **9 Jan 11:00** | **state** | AUTH 1: `card_left` −3,000; APPROVAL 7: `state` 4, `flags` 4, `posted` 8,000 |
| **17 Jan 00:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 8: `state` 4 |

### E22. A card that has ended

Account 0 has a single-use card, account 1 one that is ended by a record while it holds an amount. The amount left follows what was used, and neither card comes back to life.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | `CREDENTIAL` account 1, end virtual card | dropped |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 6,000 | dropped |
| 1 Jan 10:31 | `CLEARING` account 1, request 0, 5,000 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 4,000, `card_word` `0x75`; AUTH 2: `card_left` 5,000, `card_word` `0x74` |
| 1 Jan 11:30 | request: account 0, request 1, 100, online, virtual card | dropped |
| 1 Jan 11:31 | request: account 1, request 1, 100, online, virtual card | dropped |
| **1 Jan 11:31** | **state** | AUTH 1: `decision_log` `0x9`; AUTH 2: `decision_log` `0x9` |

### E23. The decision comes last

The record leg and the charge are settled at 10:00 without an answer: the charge takes its 40. The decision then takes 40 more, and the step at 11:00, which finds the approval closed, gives those back.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_RECORD` account 0, request 0, 4,000, online, virtual card | dropped |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 4,000 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 6,000; APPROVAL 7: `state` 2, `flags` 1, `presentation` 198 |
| 1 Jan 10:30 | `AUTH_DECIDE` account 0, request 0, 4,000, online, virtual card | **emitted** |
| **1 Jan 10:30** | **state** | AUTH 1: `card_left` 2,000 |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 6,000; APPROVAL 7: `state` 2, `response` 1, `hold` 0 |

### E24. The charge comes first

Account 0: the merchant charges, a step posts it, and only then he asks. The approval gets no mark, the 40 of the decision stay taken, and 60 are left. Account 1: the charge has arrived before the record leg, and no step lies between them. The mark stands, the step counts the 10 that were charged, and 90 are left.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `CLEARING` account 0, request 0, 4,000 | dropped |
| 1 Jan 09:31 | `AUTH_DECIDE` account 1, request 0, 4,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | `CLEARING` account 1, request 0, 1,000 | dropped |
| 1 Jan 09:33 | `AUTH_RECORD` account 1, request 0, 4,000, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; AUTH 2: `card_left` 9,000; APPROVAL 27: `state` 2, `flags` 0, `posted` 1,000, `presentation` 198 |
| 1 Jan 10:30 | request: account 0, request 0, 4,000, online, virtual card | **emitted** |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 6,000; APPROVAL 7: `state` 2, `response` 1, `presentation` 70 |

### E25. Declined, and charged all the same

A charge is posted whatever the answer was. Request 0 is declined for lack of credit, request 1 by the network, which declines every virtual card. Neither used anything of the card; the charges do.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 5,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 6,000, online, virtual card | dropped |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 3,000 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 7,000; APPROVAL 7: `state` 3, `response` 2, `flags` 1, `presentation` 198 |
| 1 Jan 10:30 | request: account 0, request 1, 1,000, online, virtual card, `answer_ms` never | dropped |
| 1 Jan 10:31 | `CLEARING` account 0, request 1, 500 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 6,500; APPROVAL 8: `response` 7 |

### E26. The lowest value

The card has the greatest limit there is, and 23 charges of that size arrive. After 22 of them the amount left is 21 times 999,999.99 dollars below 0. The last would bring it to −2,199,999,978, below what 32 bits can hold, and it stops at their lowest value. The account owes every charge in full.

Parameters that differ: `N = 30`, `ENTRY_MAX_ONLINE = 0`, `ENTRY_POINTS = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 99,999,999, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 99,999,999, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 99,999,999, online, virtual card | **emitted** |
| 1 Jan 09:31 | requests 1 to 22: account 0, 99,999,999 each, online, virtual card | dropped |
| 1 Jan 09:32 | `CLEARING`s 0 to 21: account 0, 99,999,999 each | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` −2,099,999,979 |
| 1 Jan 10:30 | `CLEARING` account 0, request 22, 99,999,999 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` −2,147,483,648; LEDGER 3: `posted_balance` 2,299,999,977 |

### E27. Legs that contradict each other

For account 0 the decision was made for the card itself and the record leg names the virtual card. For account 1 the two name different amounts, and the reconciliation shows a break. When the holds end, the cards get back what they never gave: 150 and 189 dollars are left of 100.

Parameters that differ: `HOLD_DAYS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 5,000, online | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 5,000, online, virtual card | dropped |
| 1 Jan 09:32 | `AUTH_DECIDE` account 1, request 0, 100, online, virtual card | **emitted** |
| 1 Jan 09:33 | `AUTH_RECORD` account 1, request 0, 9,000, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; AUTH 2: `card_left` 9,900; WORLD 0: `recon_breaks` 1; APPROVAL 27: `hold` 9,000 |
| **3 Jan 00:00** | **state** | AUTH 1: `card_left` 15,000; AUTH 2: `card_left` 18,900 |
| 3 Jan 09:30 | request: account 1, request 1, 18,900, online, virtual card | **emitted** |

### E28. The highest value

As account 1 of the example before, with the greatest limit there is. The amount left stops where no card can have more.

Parameters that differ: `HOLD_DAYS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 99,999,999, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 100, online, virtual card | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 99,999,999, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 99,999,899 |
| **3 Jan 00:00** | **state** | AUTH 1: `card_left` 99,999,999 |

### E29. No record leg

Nothing on the approval says which number was used. The 20 that were not charged stay used up, also when the leg comes later.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 6,000 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 2, `flags` 1, `presentation` 0 |
| 1 Jan 11:30 | `AUTH_RECORD` account 0, request 0, 8,000, online, virtual card | dropped |
| **1 Jan 12:00** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `state` 2, `presentation` 70 |

### E30. A card that was never issued

The approval has its mark, and there is no card to charge. A card that is issued afterwards starts with its whole limit.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 500, online, virtual card | dropped |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 500 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 0, `card_word` `0x0`; APPROVAL 7: `state` 3, `response` 9, `posted` 500, `presentation` 198 |
| 1 Jan 10:30 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 10,000 |

### E31. A charge and an end in one step

Request 0 was confirmed by the bank's app and is proven, so only request 1 uses a point. The step at midnight charges the one for less and ends the other: 20 and 40 come back.

Parameters that differ: `HOLD_DAYS = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 3,000, online confirmed, virtual card | **emitted** |
| 1 Jan 09:31 | request: account 0, request 1, 4,000, on file, virtual card | **emitted** |
| **1 Jan 09:31** | **state** | AUTH 1: `card_left` 3,000, `entry_points` 1 |
| **1 Jan 10:00** | **state** | APPROVAL 7: `presentation` 182; APPROVAL 8: `presentation` 197 |
| 2 Jan 23:30 | `CLEARING` account 0, request 0, 1,000 | dropped |
| **2 Jan 23:30** | **state** | AUTH 1: `card_left` 3,000 |
| **3 Jan 00:00** | **state** | AUTH 1: `card_left` 9,000; APPROVAL 7: `state` 2; APPROVAL 8: `state` 4 |

### E32. Refused by a ceiling before the card is asked

Request 0 leaves the single-use card active and its limit whole. For account 1 the amount is above the ceiling and above the limit of the card, and the ceiling speaks first.

Parameters that differ: `ENTRY_MAX_ONLINE = 5,000`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, single use, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 100, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 5,001, online, virtual card | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `card_left` 10,000, `card_word` `0x6d`, `holds_window` 0 |
| 1 Jan 09:31 | request: account 0, request 1, 5,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | request: account 1, request 0, 5,001, online, virtual card | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `card_left` 5,000, `card_word` `0x75`, `holds_window` 5,000, `decision_log` `0x1b`; AUTH 2: `decision_log` `0xb` |

### E33. Kills around a charge

The first kill loses the charge, and the run makes it again, once. The second comes after the image that has the 40.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:30 | CHECKPOINT, `sequence_id` 1 | commits |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 6,000 | dropped |
| — | the process is killed and resumed from the image | — |
| **1 Jan 09:31** | **state** | AUTH 1: `card_left` 2,000; APPROVAL 7: `legs` 1 |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 6,000 | dropped |
| 1 Jan 10:30 | CHECKPOINT, `sequence_id` 2 | commits |
| — | the process is killed and resumed from the image | — |
| **1 Jan 10:30** | **state** | AUTH 1: `card_left` 4,000; APPROVAL 7: `posted` 6,000 |

## Versions and parameters

### E34. The same records at version 12

No ceiling, no points, no mark, and nothing comes back.

Parameters that differ: `R = 12`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 6,000 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000, `entry_points` 0; APPROVAL 7: `presentation` 70, `posted` 6,000 |
| 1 Jan 10:30 | request: account 0, request 1, 20,001, keyed | **emitted** |

### E35. Run parameters

With the other parameters of this file:

| Value | Run |
|---|---|
| `R = 20` | accepted |
| `R = 13` | refused |
| `R = 19` | refused |
| `R = 25` | refused |
| `ENTRY_POINTS = 255` | accepted |
| `ENTRY_POINTS = 256` | refused |
| `ENTRY_MAX_SWIPED = 99,999,999` | accepted |
| `ENTRY_MAX_SWIPED = 100,000,000` | refused |
| `ENTRY_MAX_KEYED = 100,000,000` | refused |
| `ENTRY_MAX_ON_FILE = 100,000,000` | refused |
| `ENTRY_MAX_ONLINE = 100,000,000` | refused |
| `ENTRY_MAX_SWIPED = 0`, `ENTRY_MAX_KEYED = 0`, `ENTRY_MAX_ON_FILE = 0`, `ENTRY_MAX_ONLINE = 0`, `ENTRY_POINTS = 0` | accepted |

## Numbers out of reach

### E36. Sixteen numbers and one

The network has seen request 0, so an unproven request may have a number up to 16. Request 17 is out of reach and nothing happens to it: no answer, no point, no place in the count of the request limit. Request 16 is within reach, and then the reach ends at 32. A late request is bound in the same way. A chip without its value is a dead letter, and its number counts for nothing. Request 40 comes from the chip and may have any number. The approval of request 17 is there all the same, and when the window has passed it, it is declined without an answer.

Parameters that differ: `N = 60`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `LIMIT_SET` account 0, 9 requests | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 17, 100, keyed | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `network_next` 1, `window_next` 1, `entry_points` 1, `cycle_requests` 1, `limit_next` 1, `decision_log` `0x1` |
| 1 Jan 09:32 | request: account 0, request 16, 100, keyed | dropped |
| **1 Jan 09:32** | **state** | AUTH 1: `network_next` 17, `window_next` 17, `entry_points` 2, `cycle_requests` 2, `limit_next` 17 |
| 1 Jan 09:33 | request: account 0, request 33, 100, keyed, `answer_ms` never | dropped |
| 1 Jan 09:34 | request: account 0, request 34, 100, chip without a value | refused |
| **1 Jan 09:34** | **state** | AUTH 1: `network_next` 17, `window_next` 17, `entry_points` 2, `cycle_requests` 2, `standin_sum` 0, `standin_count` 0 |
| 1 Jan 09:35 | request: account 0, request 40, 100, chip | dropped |
| 1 Jan 09:36 | request: account 0, request 41, 100, on file | dropped |
| **1 Jan 09:36** | **state** | AUTH 1: `network_next` 42, `window_next` 42, `entry_points` 3, `cycle_requests` 4 |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 42; APPROVAL 24: `state` 3, `response` 15, `presentation` 68 |
| 1 Jan 10:30 | request: account 0, request 42, 100, on file | **emitted** |
| **1 Jan 10:30** | **state** | AUTH 1: `entry_points` 4, `decision_log` `0x1` |

### E37. The last number of the run

A stranger sends one cent with the last number there is. For account 0 he has the bare number: nothing happens, and the cardholder goes on with his own. For account 1 he holds the key. The window moves behind the last number, and no request of the account is answered again.

Parameters that differ: `N = 60`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 59, 1, on file | dropped |
| 1 Jan 09:31 | request: account 1, request 59, 1, chip | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `network_next` 0, `window_next` 0, `entry_points` 0; AUTH 2: `network_next` 60, `window_next` 60 |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 0; AUTH 2: `window_base` 60; APPROVAL 66: `state` 0, `legs` 1, `response` 0 |
| 1 Jan 10:30 | request: account 0, request 0, 5,000, chip | **emitted** |
| 1 Jan 10:31 | request: account 0, request 1, 3,000, on file | **emitted** |
| 1 Jan 10:32 | request: account 1, request 0, 5,000, chip | dropped |
| **1 Jan 10:32** | **state** | AUTH 1: `decision_log` `0x11`, `network_next` 2; AUTH 2: `decision_log` `0x0` |

### E38. What a stranger still can do with numbers

Every request here is on file, for one cent, and within reach. On account 0 four of them walk to the last number in a few minutes. On account 1 one an hour is enough: each moves the window past sixteen numbers, and the chip of the cardholder, who has used one of his, gets no answer in any later hour.

Parameters that differ: `N = 60`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 15, 1, on file | **emitted** |
| 1 Jan 09:31 | request: account 0, request 31, 1, on file | dropped |
| 1 Jan 09:32 | request: account 0, request 47, 1, on file | dropped |
| 1 Jan 09:33 | request: account 0, request 59, 1, on file | dropped |
| **1 Jan 09:33** | **state** | AUTH 1: `network_next` 60, `entry_points` 4, `decision_log` `0x1000000000000000` |
| 1 Jan 09:40 | request: account 1, request 15, 1, on file | **emitted** |
| 1 Jan 09:41 | request: account 0, request 0, 5,000, chip | **emitted** |
| 1 Jan 09:42 | request: account 1, request 0, 5,000, chip | **emitted** |
| **1 Jan 10:00** | **state** | AUTH 1: `window_base` 60; AUTH 2: `window_base` 16 |
| 1 Jan 10:30 | request: account 0, request 1, 5,000, chip | dropped |
| 1 Jan 10:31 | request: account 1, request 1, 5,000, chip | dropped |
| 1 Jan 10:40 | request: account 1, request 31, 1, on file | **emitted** |
| **1 Jan 11:00** | **state** | AUTH 1: `window_base` 60; AUTH 2: `window_base` 32, `entry_points` 2 |
| 1 Jan 11:30 | request: account 1, request 2, 5,000, chip | dropped |
| **1 Jan 11:30** | **state** | AUTH 2: `decision_log` `0x0` |

### E39. Sixteen of the cardholder's own are lost

Requests 1 to 16 of account 0 never arrive. Request 17, on file, is out of reach, and so is every later one that proves nothing. The chip brings the number up; its own request 19 stands behind the log and gets no answer either, and in the next hour everything works again. For account 1 only fifteen are lost, and nobody notices.

Parameters that differ: `N = 60`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, on file | **emitted** |
| 1 Jan 09:31 | request: account 1, request 0, 100, on file | **emitted** |
| 1 Jan 10:30 | request: account 0, request 17, 100, on file | dropped |
| 1 Jan 10:31 | request: account 1, request 16, 100, on file | **emitted** |
| **1 Jan 10:31** | **state** | AUTH 1: `network_next` 1, `entry_points` 1, `decision_log` `0x0`; AUTH 2: `network_next` 17, `entry_points` 2, `decision_log` `0x1000000000000000` |
| 1 Jan 11:30 | request: account 0, request 18, 100, on file | dropped |
| 1 Jan 11:31 | request: account 0, request 19, 100, chip | dropped |
| **1 Jan 11:31** | **state** | AUTH 1: `network_next` 20, `entry_points` 1, `decision_log` `0x0` |
| **1 Jan 12:00** | **state** | AUTH 1: `window_base` 20; APPROVAL 24: `state` 3, `response` 15; APPROVAL 26: `state` 3, `response` 15 |
| 1 Jan 12:30 | request: account 0, request 20, 100, on file | **emitted** |
| **1 Jan 12:30** | **state** | AUTH 1: `entry_points` 2, `decision_log` `0x1` |

## Repeats, contradictions and stops

### E40. A declined request raises the number

Request 5 is above its ceiling and gets 11. Its number counts all the same, so request 3 was passed.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 5, 20,001, keyed | dropped |
| **1 Jan 09:30** | **state** | AUTH 1: `network_next` 6, `window_next` 6, `entry_points` 0 |
| 1 Jan 09:31 | request: account 0, request 3, 100, keyed | dropped |
| 1 Jan 09:32 | request: account 0, request 4, 100, chip | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `entry_points` 0, `decision_log` `0xb1b000` |

### E41. The number comes with the second record leg

The first record leg names the card itself and decides. The virtual card has given nothing and gets nothing back.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 5,000, online | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 5,000, online | dropped |
| 1 Jan 09:32 | `AUTH_RECORD` account 0, request 0, 5,000, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 1, `hold` 5,000, `presentation` 70 |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 4,000 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 2, `posted` 4,000 |

### E42. One sum for each approval

The legs of request 0 name 1 cent and 50 dollars, so the amount left is almost the highest value when 90 dollars are charged. The hold of 50 and the charge of 90 make one sum, 40 less. Had the 50 come back first, they would have met the stop.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 99,999,999, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 99,999,999, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 1, online, virtual card | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 5,000, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 99,999,998; APPROVAL 7: `state` 1, `hold` 5,000 |
| 1 Jan 10:30 | `AUTH_DECIDE` account 0, request 1, 100, online, virtual card | **emitted** |
| **1 Jan 10:30** | **state** | AUTH 1: `card_left` 99,999,898 |
| 1 Jan 10:31 | `CLEARING` account 0, request 0, 9,000 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 99,995,898; APPROVAL 7: `state` 2, `flags` 2, `posted` 9,000 |

### E43. An approval by the network with a mark

The network answers a request that names the card itself. Its record leg names the virtual card, and the advice arrives in the same hour. The mark is what counts, whoever approved: 10 come back that were never taken.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 5,000, online, `answer_ms` never | **emitted** |
| 1 Jan 09:31 | `AUTH_RECORD` account 0, request 0, 5,000, online, virtual card, `answer_ms` never | dropped |
| 1 Jan 09:32 | `ADVICE` account 0, request 0, 5,000 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 10,000; APPROVAL 7: `state` 1, `response` 6, `hold` 5,000, `presentation` 198 |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 4,000 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 11,000; APPROVAL 7: `state` 2, `posted` 4,000 |

### E44. A higher charge before the record leg

The charge of 95 arrives before the record leg, in the same hour. The step finds the mark and takes the 15 above the approval as well: 5 are left.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | `CLEARING` account 0, request 0, 9,500 | dropped |
| 1 Jan 09:32 | `AUTH_RECORD` account 0, request 0, 8,000, online, virtual card | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 500; APPROVAL 7: `state` 2, `flags` 2, `posted` 9,500, `presentation` 198 |

### E45. The reach without any limit

No ceiling and no points: how far an unproven request may leap over numbers does not hang on them. After request 0, request 17 is out of reach, and request 1 is approved whatever its amount.

Parameters that differ: `N = 40`, `ENTRY_MAX_SWIPED = 0`, `ENTRY_MAX_KEYED = 0`, `ENTRY_MAX_ON_FILE = 0`, `ENTRY_MAX_ONLINE = 0`, `ENTRY_POINTS = 0`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 100, keyed | **emitted** |
| 1 Jan 09:31 | request: account 0, request 17, 100, keyed | dropped |
| **1 Jan 09:31** | **state** | AUTH 1: `network_next` 1, `window_next` 1, `decision_log` `0x1` |
| 1 Jan 09:32 | request: account 0, request 1, 300,000, on file | **emitted** |
| **1 Jan 09:32** | **state** | AUTH 1: `network_next` 2, `window_next` 2, `entry_points` 0, `decision_log` `0x11` |

### E46. A step between the charge and the record leg

Both charges are posted at 10:00, when nothing says yet which number was used. The record legs come after that, so there is no mark and nothing is made good: 20 are left on both cards. After 50 charged, 50 would be right, and after 95 charged, 5.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 1, limit 100,000, cycle day 15 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 31 Dec 23:10 | `CREDENTIAL` account 1, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE` account 0, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:31 | `AUTH_DECIDE` account 1, request 0, 8,000, online, virtual card | **emitted** |
| 1 Jan 09:32 | `CLEARING` account 0, request 0, 5,000 | dropped |
| 1 Jan 09:33 | `CLEARING` account 1, request 0, 9,500 | dropped |
| **1 Jan 10:00** | **state** | AUTH 1: `card_left` 2,000; AUTH 2: `card_left` 2,000; APPROVAL 7: `state` 2, `posted` 5,000, `presentation` 0; APPROVAL 27: `state` 2, `posted` 9,500, `presentation` 0 |
| 1 Jan 10:30 | `AUTH_RECORD` account 0, request 0, 8,000, online, virtual card | dropped |
| 1 Jan 10:31 | `AUTH_RECORD` account 1, request 0, 8,000, online, virtual card | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` 2,000; AUTH 2: `card_left` 2,000; APPROVAL 7: `state` 2, `presentation` 70; APPROVAL 27: `state` 2, `presentation` 70 |
