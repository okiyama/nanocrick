Provisional: built on the draft's recommended option. Julian has not ruled.

# mid-year rule — Worked Examples (`NC-GYM-CARD-RULES`, version 4)

Specs: `mid-year-rule-specs.md`, on top of `rules-specs.md`. Every value here follows from those lines. The examples add no requirement.

## 1. Setup

Every example is a run of its own. Unless it says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 32`, `I = 4`, `R = 4`, `RUN_TAG = 77`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`. So `C = 2` and `slot_count = 73`.
- Slots: AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5 and 6 for account 0 and 7 and 8 for account 1, APPROVAL `9 + n` for request `n` of account 0 and `41 + n` for account 1.
- TICKs stand at every full hour from `START_NS` to `END_NS`. A CHECKPOINT follows each one at 00:00, with `sequence_id` 1, 2, 3, …, so epoch `g` is committed at 00:00 on the `g`-th day of the range: epoch 1 on 1 January, 38 on 7 February, 61 on 1 March. END_OF_STREAM ends the stream.
- Account 0 is opened at 2027-12-31T23:00 with limit 1,000,000 and cycle day 10. Its cycles close with the TICKs at 11 January 00:00 and 11 February 00:00, and its due days are the 5th. Account 1 is not opened.
- A *request* `n` of `x` cents is an `AUTH_DECIDE` and after it an `AUTH_RECORD`, both at the given time, with the account's own issuer, merchant 7 and category 5411. A *leg* `n` is an `AUTH_DECIDE` alone. All requests are for 1,000 cents and account 0 unless another amount or account is given.
- A record stamped at a full hour stands after the TICK of that hour, and after its CHECKPOINT.
- Where two examples or two runs are compared, the records they share have the same 128 bytes in both, `sequence_id` included: a record more or less does not number the others anew. No other value here depends on the `sequence_id` of a data record.
- All times are of the year 2028, and all records are accepted unless the example says so.

"Claimed" is the triple `request_limit, cycle_requests, limit_next` (bytes 40, 42 and 44 of the AUTH slot). "Log" is `decision_log` directly before the TICK that ends the window, entry 0 rightmost. "OTB" is `open_to_buy` after that TICK. "Responses" are those of the requests in ascending number, after it.

## 2. The Limit

Account 0, except L6. The TICK is the one at 11:00 on 12 January, except where a time is given.

| Id | Records | Log | Claimed after the TICK | Responses | OTB | Egress records in the run |
|---|---|---|---|---|---|---|
| **L1**, used up and refused | `LIMIT_SET` 2 at 12 Jan 09:00; requests 0, 1, 2 at 10:05, 10:06, 10:07 | `0x511` | 2, 2, 3 | 1, 1, 5 | 998,000 | 2 |
| **L2**, no limit | as L1 without the `LIMIT_SET` | `0x111` | 0, 0, 0 | 1, 1, 1 | 997,000 | 3 |
| **L3**, declined for another reason and counted | `LIMIT_SET` 2 at 09:00; request 0 of 2,000,000 at 10:05; request 1 with issuer 2 at 10:06; request 2 at 10:07 | `0x542` | 2, 2, 3 | 2, 4, 5 | 1,000,000 | 0 |
| **L4**, order of the tests | `LIMIT_SET` 1 at 09:00; request 0 at 10:05; request 1 of 2,000,000 at 10:06; request 2 with issuer 2 at 10:07 | `0x451` | 1, 1, 3 | 1, 5, 4 | 999,000 | 1 |
| **L5**, set in the middle of a window | requests 0, 1 at 10:01, 10:02; `LIMIT_SET` 1 at 10:03; requests 2, 3 at 10:04, 10:06 | `0x5111` | 1, 1, 4 | 1, 1, 1, 5 | 997,000 | 3 |
| **L6**, account 1, opened after its limit | `LIMIT_SET` 1 at 09:00; requests 0, 1 at 10:05, 10:06; `ACCOUNT_OPEN` with limit 1,000,000 and cycle day 20 at 10:07; request 2 at 10:08 | `0x533` | 1, 1, 3 | 3, 3, 5 | 1,000,000 | 0 |
| **L7**, repeated in its window | `LIMIT_SET` 2 at 09:00; request 0 at 10:05; leg 0 at 10:06; request 1 at 10:07 | `0x11` | 2, 2, 2 | 1, 1 | 998,000 | 2 |
| **L8**, overtaken | `LIMIT_SET` 5 at 09:00; request 1 at 10:05; request 0 at 10:06 | `0x15` | 5, 1, 2 | 5, 1 | 999,000 | 1 |
| **L9**, numbers left out | `LIMIT_SET` 5 at 09:00; request 3 at 10:05 | `0x1000` | 5, 1, 4 | 15, 15, 15, 1 | 999,000 | 1 |
| **L10**, repeated after the limit was set | request 0 at 08:05; `LIMIT_SET` 1 at 08:30; leg 0 at 08:40; request 1 at 08:50; TICK 09:00 | `0x51` | 1, 1, 2 | 1, 5 | 999,000 | 1 |
| **L11**, beyond the log | `LIMIT_SET` 5 at 09:00; request 16 at 10:05; request 0 at 10:06 | `0x5` | 5, 1, 17 | 5, then 15 for 1 to 16 | 1,000,000 | 0 |
| **L12**, limit and log full at once | `LIMIT_SET` 16 at 09:00; requests 0 to 17, one a minute from 10:05 | `0x1111111111111111` | 16, 16, 18 | 1 for 0 to 15, 15 for 16 and 17 | 984,000 | 16 |
| **L13**, the greatest limit | `LIMIT_SET` 65,535 at 09:00; requests 0, 1, 2 as in L1 | `0x111` | 65,535, 3, 3 | 1, 1, 1 | 997,000 | 3 |
| **L26**, repeated after the window closed and the limit was set | request 0 at 09:05; `LIMIT_SET` 1 at 10:10; leg 0 at 10:20; request 1 at 10:30 | `0x5` | 1, 1, 2 | 1, 5 | 999,000 | 1 |
| **L27**, a limit used up by repeated legs | requests 0 to 3 at 08:05 to 08:08; `LIMIT_SET` 3 at 09:00; legs 1, 2, 3 at 10:05, 10:06, 10:07; request 4 at 10:08 | `0x5` | 3, 3, 5 | 1, 1, 1, 1, 5 | 996,000 | 4 |
| **L29**, overtaken, after the window closed | `LIMIT_SET` 5 at 09:00; request 1 at 10:05; request 0 at 11:05; TICK 12:00 | `0x0` | 5, 1, 2 | 15, 1 | 999,000 | 1 |
| **L30**, beyond the log, and the next window | `LIMIT_SET` 1 at 09:00; leg 16 at 10:05; request 17 at 10:06; request 18 at 11:05; TICK 12:00 | `0x5` | 1, 1, 19 | 15 for 0 to 17, then 5 | 1,000,000 | 0 |

- L1: approvals 0 and 1 are `OPEN` with `hold` 1,000 each, approval 2 is `DECLINED` with `hold` 0. LEDGER 3 has `confirmed_holds` 2,000.
- L4: request 1 exceeds the open-to-buy as well and gets 5, not 2. Request 2 has the wrong issuer and gets 4, not 5.
- L6: requests 0 and 1 are both `DECLINED_NOT_OPEN`, although the second is refused by the limit. The opening leaves the claimed bytes alone.
- L10: the repeated leg finds `limit_next = 0` and counts. It has no other effect, and request 1 finds the limit used up.
- L11: approval 16 has its `AUTH_RECORD` and is `DECLINED` with response 15; approvals 1 to 15 stay `PENDING`.
- L12: request 16 is refused by the limit and lies beyond the log. No code is taken for it, so its response is 15 and not 5.
- L26: `window_base` is 1 when leg 0 is repeated, so the leg gets no decision. The limit test is made all the same (`AUTH-059`), finds `limit_next = 0` and counts: claimed 1, 1, 1 after the leg. A program that skips the test below `window_base` has 1, 0, 0 there and approves request 1. After request 1 both have 1, 1, 2, so the claimed bytes at the TICK do not tell them apart; the response does.
- L27: request 4 is the account's first new request since the limit was set. Repeated in the order 3, 2, 1, the legs would leave claimed 3, 1, 4, and request 4 would be approved.
- L29: request 0 is below `window_base`, 2, when its leg arrives, so it gets no code. In L8, inside one window, it gets 5.
- L30: leg 16 is counted although no decision is taken on it. Request 18, entry 0 of the next window, is the first one with a code.

**L14, repeated in later windows.** `LIMIT_SET` 2 at 12 Jan 09:00; request 0 at 12 Jan 10:05; leg 0 at 12 Jan 12:05 and again at 15 Jan 12:05; request 1 at 16 Jan 10:07. After the TICK at 16 Jan 11:00: claimed 2, 2, 2; `open_to_buy` 998,000; both approved; 2 egress records.

**L15, set once.** `LIMIT_SET` 2 at 12 Jan 09:00, `LIMIT_SET` 9 at 12 Jan 09:30, `LIMIT_SET` 1 at 13 Jan 09:30, and the requests of L1. Everything is as in L1, also after the TICK at 13 Jan 10:00: claimed 2, 2, 3. There are no dead letters.

**L16, a clearing for a refused request.** `LIMIT_SET` 1 at 12 Jan 09:00; request 0 at 10:05; request 1 of 2,500 at 10:06; at 12:00:01 a `CLEARING` of 2,500 for request 1. After the TICK at 13:00 approval 1 (slot 10) has `state` 3, `response` 5, `flags` 1 (`NO_APPROVAL`), `hold` 0, `posted` 2,500, `settled_s` 1,083,600. LEDGER 3: `posted_balance` 2,500, `confirmed_holds` 1,000, `cycle_purchases` 2,500, `cycle_purchase_count` 1. AUTH 1: `open_to_buy` 996,500, claimed 1, 1, 2.

## 3. The Cycle

**L17, used up, refused, and free again.** `LIMIT_SET` 2 at 5 Jan 09:00; requests 0, 1 at 10 Jan 10:05, 10:06; request 2 at 10 Jan 23:59:59; request 3 at 11 Jan 00:00:00.

| After the TICK | Claimed | `open_to_buy` | Responses so far |
|---|---|---|---|
| 10 Jan 11:00 | 2, 2, 2 | 998,000 | 1, 1 |
| 11 Jan 00:00, closes the cycle | 2, 0, 3 | 998,000 | 1, 1, 5 |
| 11 Jan 01:00 | 2, 1, 4 | 997,000 | 1, 1, 5, 1 |

**L18, one second before and after the close.** `LIMIT_SET` 1 at 5 Jan 09:00; request 0 at 10 Jan 23:59:59; request 1 at 11 Jan 00:00:01. Both are approved. Claimed after the TICK at 11 Jan 00:00: 1, 0, 1. After that at 01:00: 1, 1, 2, `open_to_buy` 998,000.

**L28, a timestamp of the next cycle.** `LIMIT_SET` 1 at 5 Jan 09:00; request 0, stamped 11 Jan 00:00:05, stands after the TICK at 10 Jan 23:00 and before that at 11 Jan 00:00; request 1 at 11 Jan 00:10. Request 0 belongs to the cycle that this TICK closes, by its position. Both are approved. After the TICK at 01:00: claimed 1, 1, 2, `open_to_buy` 998,000, 2 egress records. A count by timestamp would refuse request 1.

**L19, two cycle closes in one step.** No TICK or CHECKPOINT stands after the TICK at 10 Jan 21:00 and before that at 12 Feb 00:00. `LIMIT_SET` 2 at 5 Jan 09:00; request 0 at 10 Jan 21:05; request 1 at 11 Feb 21:05; request 2 at 12 Feb 00:10. Directly before the TICK at 12 Feb 00:00: log `0x11`, claimed 2, 2, 2, since both requests stand in one window. That TICK cuts two statements, both with `cut_day` 21,226 and `due_day` 21,248, and closing days 21,193 and 21,224. Claimed after it: 2, 0, 2. After the TICK at 01:00: 2, 1, 3, `open_to_buy` 997,000. All three requests are approved.

**L20, each account has its own cycle.** Account 1 is opened like account 0, with cycle day 20. Both get `LIMIT_SET` 3 at 5 Jan 09:00 and make request 0 at 10 Jan 10:05.

| After the TICK | AUTH 1, claimed | AUTH 2, claimed |
|---|---|---|
| 11 Jan 00:00 | 3, 0, 1 | 3, 1, 1 |
| 21 Jan 00:00 | 3, 0, 1 | 3, 0, 1 |

**L21, no reset while the account is not open.** Account 1: `LIMIT_SET` 1 at 5 Jan 09:00; request 0 at 6 Jan 10:05; `ACCOUNT_OPEN` with limit 1,000,000 and cycle day 10 at 12 Jan 09:00; request 1 at 12 Jan 10:08; request 2 at 11 Feb 00:10. The responses are 3, 5, 1. Claimed after the TICK at 12 Jan 11:00: 1, 1, 2. The close at 11 Feb 00:00 is the account's first: 1, 0, 2. After the TICK at 11 Feb 01:00: 1, 1, 3, `open_to_buy` 999,000.

**L22, no close before the range ends.** `LIMIT_SET` 1 at 15 Feb 09:00; request 0 at 15 Feb 10:05; request 1 at 29 Feb 10:05. The responses are 1 and 5. In the table of epoch 61: claimed 1, 1, 2, `open_to_buy` 999,000.

## 4. Records That Are Refused

**L23.** Each of these records of kind 6 is dead-lettered with reason 11 and `dlq_op_index` 0, and leaves every slot unchanged. All are stamped 12 Jan 09:00 and are otherwise correct, except the last.

| `domain_id` | `primary_value` | Other |
|---|---|---|
| 1 | 0 | |
| 1 | 65,536 | |
| 1 | −1 | |
| 1 | 2 | record byte 64 is 1 |
| 1 | 2 | `secondary_value` 1 |
| 3, a LEDGER slot | 2 | |
| 0, the WORLD slot | 2 | |
| 1 | 2 | stamped 1 Mar 00:00, which is `END_NS` |

**L24, version 3.** The stream of L1 in a run with `R = 3`. The `LIMIT_SET` is dead-lettered with reason 11 and index 0. The rest is as in L2: log `0x111`, bytes 40 to 47 of AUTH 1 zero, 3 egress records, `open_to_buy` 997,000.

**L25, the bytes of a `LIMIT_SET`.** Account 0, limit 2, `sequence_id` 12, 7 Feb 09:00 (`1,833,526,800,000,000,000`):

```
0c0000000000000000a02800e9fe7119
01000000060001a00200000000000000
0000000000000000c9f7d75101000000
00000000000000000000000000000000   (five times)
```

`record_crc32 = 0x51D7F7C9`.

## 5. A Year That Changes Its Rules

### 5.1 The stream

All examples of this section use one stream of account 0, called `Y`, except where they say what differs:

| Time | Record |
|---|---|
| 5 Jan 09:30, 15:15 | request 0 of 600,000; its `CLEARING` for 600,000 |
| 30 Jan 10:05 | request 1 of 50,000 |
| 7 Feb 09:00 | `LIMIT_SET` 2 |
| 8 Feb 10:05, 10:06 | requests 2 and 3 |
| 9 Feb 10:05 | request 4 |
| 10 Feb 12:00 | `CLEARING` of 50,000 for request 1 |
| 12 Feb 10:05 | request 5 |

It has 1,519 records. The statement of 10 January has `new_balance` 600,000, `minimum_due` 6,000 and `due_day` 21,219 (5 February). Nothing is paid, so the TICK at 6 Feb 00:00 charges a late fee of 3,000.

The epochs 1 to 38 are early. The CHECKPOINT of epoch 38 (7 Feb 00:00) is the last before the `LIMIT_SET`, which is the next data record. "SHA-256" below is that of a table, `slot_count × 64` bytes in slot order.

**W1, the throughout run.** `R = 4` from the first record. Egress holds the requests 0, 1, 2, 3 and 5. There are no dead letters.

| Epoch | AUTH 1 | LEDGER 3 | SHA-256 |
|---|---|---|---|
| 38 | `window_next` 2, `open_to_buy` 347,000, claimed 0, 0, 0 | `posted_balance` 603,000, `confirmed_holds` 50,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1 | `914c85af92c93ffdedb4188263c37ae5d45ff1e057f75ad51e78b0721afaad03` |
| 39 | the same but claimed 2, 0, 0 | the same | `c28ad5e6b6703d4c40dbea53933d3a5427bfd16ceb781fddd61d60bcb6b68054` |
| 40 | `window_next` 4, `open_to_buy` 345,000, claimed 2, 2, 4 | `confirmed_holds` 52,000, the rest the same | `ad42d8b60cee51e4de947b8815dd304a08ae059f3e43a6f7500ec42b1d68f785` |
| 41 | `window_next` 5, `open_to_buy` 345,000, claimed 2, 2, 5 | the same | `24a445c2f6a2b61bb866bef314d520504f539a4bd9574d8b4bcbb06479325a60` |
| 42 | `window_next` 5, `open_to_buy` 345,000, claimed 2, 0, 5 | `posted_balance` 653,000, `confirmed_holds` 2,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2 | `4df694514c38b6d3dd4d1dc5be0be946b3decc2ef9f675e1e201ef040e9bf225` |
| 61 | `window_next` 6, `open_to_buy` 344,000, claimed 2, 1, 6 | `posted_balance` 653,000, `confirmed_holds` 3,000, `cycles_closed` 2 | `969a425736238725da1013bf36666820d5f99e571248cb17c084ae9b41f48ba9` |

STATEMENT 6, cut by the TICK at 11 Feb 00:00: `previous_balance` 600,000, `purchases` 50,000, `late_fee` 3,000, `new_balance` 653,000, `minimum_due` 9,530, `flags` 1, `due_day` 21,248. Approval 4 (slot 13) has `response` 5 and `state` 3; approvals 2, 3 and 5 are `OPEN`.

### 5.2 Before and after: runs that must agree

**W2, the change at the last early barrier.** `R = 3` up to epoch 38, `R = 4` after it.

| AUTH 1 | Before: the image at `E = 38`, written with `R = 3` | After: epoch 40, written with `R = 4` |
|---|---|---|
| bytes 0 to 31 | `window_base` and `window_next` 2, `open_to_buy` 347,000, `credit_limit` 1,000,000 | `window_base` and `window_next` 4, `open_to_buy` 345,000, `credit_limit` 1,000,000 |
| bytes 40 to 47 | `00 00 00 00 00 00 00 00` | `02 00 02 00 04 00 00 00` |

The table at epoch 38 has the SHA-256 of W1, and so has every later one. The hold of request 1, the mark and the late fee were written by the first part and are used by the second: they give STATEMENT 6. Egress and dead letters are those of W1.

**W3, any early barrier.** The same change at each of the epochs 1 to 37. Every table and both outputs are those of W1.

**W4, back and forth.** `R = 3` to epoch 10, 4 to 20, 3 to 30, 4 to 35, 3 to 38, and 4 after it. Everything is as in W1.

**W5, the change inside a window.** `Y` with one more CHECKPOINT at 30 Jan 10:10, so the epochs from there on are one higher: the new one is 31, and that at 31 Jan 00:00 is 32. Epoch 31 is early and not clean. Change there.

| | Before: epoch 31, `R = 3` | After: epoch 32, `R = 4` |
|---|---|---|
| AUTH 1 | `window_base` 1, `window_next` 2, `decision_log` `0x1`, `holds_window` 50,000, `open_to_buy` 400,000 | `window_base` 2, `window_next` 2, `decision_log` 0, `holds_window` 0, `open_to_buy` 350,000 |
| APPROVAL 10 | `legs` 1, `response` 0, `state` 0 | `response` 1, `state` 1, `hold` 50,000 |
| LEDGER 3 | `confirmed_holds` 0 | `confirmed_holds` 50,000 |
| SHA-256 | `0b8aa10949d83ead58b0bd7bc51fbb94730f412160da2c3e3c90baf53212ebbf` | `88ecc0644f82a594da204f338b1badc3b75d99da6f6f12457311f181f04ab522` |

The decision was taken under version 3 and is settled under version 4. The last table is that of W1, SHA-256 `969a4257…8ba9`.

**W6, a kill between counting and refusing.** The run of W2, killed after the commit of epoch 40 and resumed from it with `R = 4`. The image holds claimed 2, 2, 4. Request 4 is refused, with `response` 5, by a count that was made before the kill. Everything is as in W1. The same holds when leg 3 is repeated at 9 Feb 09:10: it is taken as refused by the limit, has no effect, and epoch 41 still holds claimed 2, 2, 5.

**W7, the same with one request left.** A stream of its own: `LIMIT_SET` 3 at 7 Feb 09:00; requests 0 and 1 at 8 Feb 10:05 and 10:06; requests 2 and 3 at 9 Feb 10:05 and 10:06. Kill after the commit of epoch 40, resume with `R = 4`.

| Epoch | Claimed | `open_to_buy` |
|---|---|---|
| 40, before the kill | 3, 2, 2 | 998,000 |
| 41, after it | 3, 3, 4 | 997,000 |

Request 2 is approved and request 3 gets code 5. Egress holds 3 records. SHA-256 at epoch 61: `cd6650c3bdf1b4c01b66c1d1970a19a4d7de875f8d7f8ed8a85f24437823c769`. A program that refuses every request after a restart until the account's cycle closes fails here and passes W6. One that refuses for good fails W6 too, at request 5.

**W8, a malformed `LIMIT_SET` before `E`.** `Y` with a `LIMIT_SET` of value 0 for account 0 at 20 Jan 09:00. It is dead-lettered with reason 11 and index 0 under either version, so epoch 38 is still early, but it is not offered. The throughout run and the run changed at 38 have equal tables, those of W1, and equal outputs, with one dead letter. The changed run is made with the argument of `SWITCH-043`; a program asked for this change without it refuses.

### 5.3 Before and after: runs that must differ from W1

They are the runs N1 (W9), N4 (W10), N2 (W11), N5 (W12) and N3 (W13) of `SWITCH-030` to `SWITCH-034`, made with the argument of `SWITCH-043` or with a planted defect. Their values follow from the lines when each life is read by itself: it applies the lines of its own version to the table it begins with. For W12 this means that version 3 leaves bytes 40 to 47 as they stand (`AUTH-048`, `SETTLE-057`), although no run of version 3 alone has such a table. N2 is a changed run; W11 is made with `R = 4` from the start, which by `SWITCH-003` has the same tables.

| Id | Run | First table that differs | What it holds | Request 4 | Egress records | SHA-256 at epoch 61 |
|---|---|---|---|---|---|---|
| **W9**, no version 4 | `R = 3` throughout | 39 | AUTH 1 claimed 0, 0, 0. The `LIMIT_SET` is the one dead letter | approved | 6 | `b89fda8982f4d57bcb7c4cd17e430716fac15d3340bcee6a5eac98afb8c959d6` |
| **W10**, a barrier that is not early | `R = 3` up to epoch 39, 4 after it | 39 | as W9. The limit was lost before version 4 began, and nothing after it brings it back | approved | 6 | that of W9 |
| **W11**, the count kept in memory | `R = 4`; after a kill at epoch 40 `cycle_requests` is taken as 0 | 41 | claimed 2, 1, 5 and `open_to_buy` 344,000, where W1 has 2, 2, 5 and 345,000 | approved | 6 | `a12bad2fb1cf2db130e5cc6ef29149b3c09f68271759c131ac05845f36bf91aa` |
| **W12**, back to version 3 after the limit | `R = 4` up to epoch 40, 3 after it | 41 | claimed 2, 2, 4 beside `window_next` 5: a request was decided that the limit never tested | approved | 6 | `f86fd94b83cb664df98f041f594ef36a1e287bb594d716597148cc63995cd6c5` |
| **W13**, the old state lost | changed at epoch 38, the table emptied there | 39 | AUTH 1 has `request_limit` 2 and otherwise zeros. `status` 0: every later request gets code 3 | code 3 | 2 | — |

- W11 with the kill at epoch 42 instead equals W1: the cycle has just closed, and the count is 0 in the image. That kill tests nothing.
- W11 without a kill equals W1 as well. A changed run without a kill after the limit is set does not find this defect.

**W14, requests for a change that are refused.** A program is asked to apply version 3 to a version 4 stream. When it refuses, it applies no record and changes no file.

| Stream | Asked for | Answer |
|---|---|---|
| `Y` | up to epoch 39 | refused, `SWITCH-011` |
| `Y` | up to epoch 39, with the argument of `SWITCH-043` | done; this is the first part of W10 |
| `Y` | up to epoch 62, which the stream does not have | refused, `SWITCH-010` |
| `Y` | no barrier | refused, `SWITCH-009` |
| `Y` followed by a CHECKPOINT 62 after the END_OF_STREAM | up to epoch 62 | refused, `SWITCH-010` |
| `Y` with a `LIMIT_SET` at 20 Jan 09:00 that fails its CRC check | up to epoch 38 | refused, `SWITCH-011` |
| the same | up to epoch 20 | done |
| `Y`, of which the run has committed epoch 38 | up to epoch 37 | refused, `SWITCH-038` |
| the same | up to epoch 38 | done, no record is applied |
| `Y` | version 2, up to epoch 38 | refused, `SWITCH-037` |

### 5.4 A limit that never bites

**W15.** `Y` with the value 65,535 in its `LIMIT_SET`, with `R = 4`, against `Y` without the `LIMIT_SET`, with `R = 3`. All six requests are approved in both, and the outputs are equal. At epoch 61 the tables differ in bytes 40 to 45 of AUTH 1 alone: 65,535, 1, 6 against zeros. Both have `open_to_buy` 343,000 and `confirmed_holds` 4,000 on LEDGER 3.

### 5.5 A stream with every case

**W16.** The stream `Z` has every case `SWITCH-014` to `SWITCH-024` ask for. It differs from the setup of §1 in this: `DAYS = 91`, so `C = 3`, `slot_count = 75`, STATEMENT slots 5 to 7 and 8 to 10, APPROVAL `11 + n` and `43 + n`; TICKs stand at 00:00 and 12:00 only; account 1 is opened like account 0, with cycle day 20; and one more CHECKPOINT stands at 30 Jan 10:10. That one is epoch 31, and those from 31 January on are one higher. It has 306 records and 93 epochs.

| Time | Record |
|---|---|
| 5 Jan 09:30, 15:15 | request 0 of 600,000; its `CLEARING` for 600,000 |
| 30 Jan 10:05 | request 1 of 50,000 |
| 10 Feb 15:00 | `CLEARING` of 50,000 for request 1 |
| 20 Feb 10:05 | request 2 |
| 21 Feb 09:00 | `LIMIT_SET` 3 |
| 21 Feb 10:05, 10:06 | requests 3 and 4 |
| 22 Feb 10:05, 10:06 | requests 5 and 6 |
| 23 Feb 10:05 to 10:08 | account 1: requests 0 to 3 |
| 12 Mar 10:05 | request 7 |

Request 6 gets code 5, every other request code 1; egress holds 11 records and there are no dead letters. The epochs 1 to 53 are offered. The last, 53, is the CHECKPOINT of 21 Feb 00:00.

| Epoch | AUTH 1 | LEDGER 3 | SHA-256 of the throughout run |
|---|---|---|---|
| 31 | `open_to_buy` 400,000, `holds_window` 50,000, claimed 0, 0, 0 | `posted_balance` 600,000, `confirmed_holds` 0 | `115c0cdb29ce27539d0b1d4e069e3b9659e81bd08bda2b2f65716a1e74b35c5b` |
| 38 | `open_to_buy` 347,000, claimed 0, 0, 0 | `posted_balance` 603,000, `confirmed_holds` 50,000, `past_due` 1, `cycle_late_fee` 3,000 | `47d618330559dfc7810df261151da3c69d75588d610e093cb9d2eec78801bf12` |
| 53 | `open_to_buy` 346,000, claimed 0, 0, 0 | `posted_balance` 653,000, `confirmed_holds` 1,000, `cycles_closed` 2 | `8830dc3860e063e13c6068de2ee32d5378b097241ca0b062cc31865e7703f4a3` |
| 54 | `open_to_buy` 344,000, claimed 3, 2, 5 | `confirmed_holds` 3,000, the rest the same | `213ca06243ee6eecc5d9cbc6d33d6d23db4cfae177f1fe7c88dc02e5390bb26e` |
| 55 | `open_to_buy` 343,000, claimed 3, 3, 7 | `confirmed_holds` 4,000, the rest the same | `ac9d03f6930e629e6f663f5b4325e4603889295e6ab20b5980b528ea18923859` |
| 72 | `open_to_buy` 338,900, claimed 3, 0, 7 | `posted_balance` 657,100, `cycles_closed` 3 | `8c7b605b1ed66da50c744460f06607560db5abeefb4088c4c0c9bfef7be039b8` |
| 93 | `open_to_buy` 337,900, claimed 3, 1, 8 | `posted_balance` 657,100, `confirmed_holds` 5,000 | `50ff99e98387b33a4195954db080120dbc1daf10029496d7717e3e3f3809fcce` |

| Line | Where `Z` has the case |
|---|---|
| `SWITCH-015` | `E = 31`, request 1 decided and not settled |
| `SWITCH-016` | `E` from 32 to 42, the hold of request 1 |
| `SWITCH-019` | `E` from 38 to 42; the TICK at 11 Feb 00:00 cuts STATEMENT 6 with `late_fee` 3,000 |
| `SWITCH-020` | `E` from 43 to 53; the TICK at 6 Mar 00:00 charges 4,100, and would charge 3,000 if STATEMENT 6 had lost its `late_fee` |
| `SWITCH-014`, `SWITCH-021` | a kill after the commit of epoch 54: count 2 of 3 in the image. Request 5 is approved as the last one, request 6 refused |
| `SWITCH-022` | request 6, the close at 11 Mar 00:00, request 7 |
| `SWITCH-023` | request 2 stands before the `LIMIT_SET`. Request 5 is approved after three others in its cycle |
| `SWITCH-024` | account 1, request 3, after three others in its cycle; the smallest limit is 3 |

**W17, comparisons over `Z` that have not passed.** The complete comparison passes: a changed run for each `E` from 1 to 53; kills in the first part, in the commit of epoch 53, while the second part restores it, and after epoch 54; a run with version 3 to epoch 3, 4 to 6, 3 to 53 and 4 after it; and N1 to N5. Each row below changes one thing.

| Changed | Result | By |
|---|---|---|
| The first parts apply version 4, and their records say so | failed | `SWITCH-028` |
| The first parts apply version 4, and their records say 3, in N4 too | failed | `SWITCH-029`: no dead letter |
| The same in the changed runs only, from another executable than N4, whether or not it has the same name | failed | `SWITCH-029`: two hashes |
| Only the changed runs lack the argument of `SWITCH-043` | failed | `SWITCH-029`: other arguments |
| The throughout run is killed after epoch 54 and resumed, by a correct program or by one that keeps the count in memory | failed | `SWITCH-013`: two lives |
| The throughout run is not compared with the oracle | incomplete | `SWITCH-044` |
| A run stops in order at the epochs 3, 5, 53 and 54, and three of its records say killed | failed | `SWITCH-046`: no signal, no evidence, nothing read again |
| A life killed while it read is recorded as killed in a commit or a restore | failed | `SWITCH-046`: another phase |
| Records and bytes are written down from the oracle, and no program is started | incomplete | `SWITCH-047` |
| A second stream of 365 days is added whose first request follows its change in July | incomplete | `SWITCH-048` |
| The second parts begin again at position 0 with an empty table | failed | `SWITCH-028` |
| One of N1 to N5 is not made | incomplete | `SWITCH-017` |
| N2 has no kill | failed | `SWITCH-031` |
| No run back and forth | incomplete | `SWITCH-027` |
| One of the four kills is left out | incomplete | `SWITCH-026`, or `SWITCH-014` and `-021` |
| No change at one of the epochs 1 to 53 | incomplete | `SWITCH-025` |
| The records of one case are left out of `Z` | incomplete or failed | the line of the case |
| The change loses the holds, the decision log, `past_due`, the fee of the cycle, or the late fees on statements | failed | `SWITCH-040` |
| The count is kept in memory, or a restart uses every limit up until the cycle closes | failed | `SWITCH-040`, at the kill after epoch 54 |
| The count is never reset, requests before the limit count, or the limit holds for all accounts | failed | `SWITCH-013` |

A stream of 365 days beside `Z` passes, and the report claims the year, when account 0 clears 600,000 on 5 June, does not pay, has a request of 50,000 on 7 July that is cleared on 12 July, and gets its limit on 20 July: at the CHECKPOINT of 8 July the hold is open and `cycle_late_fee` is above 0.

Two comparisons pass although they show nothing: one whose records, evidence and hashes are all written by hand to fit, and one of a single executable that applies version 4 at offered barriers, version 3 in N4, and records 3 in both. They are forgeries, which no line about a comparison finds (design §8.5).
