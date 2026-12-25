Provisional: built on the draft's recommended option. Julian has not ruled.

# rules — Worked Examples for Disputes (rules version 4)

Rules: `disputes-specs.md`, on top of `rules-specs.md`. Every value here follows from those lines; where the two disagree, the lines hold. Design: `disputes-design.md`.

## 1. Setting

Every example is a run of its own with `R = 4`, `A = 2`, `N = 8`, `I = 4`, `D = 4`, `LATE_FEE_FIRST = 3,000` and `LATE_FEE_REPEAT = 4,100`. Unless an example says otherwise:

- `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, so `C = 2`. TICKs are hourly from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00.
- `ACCOUNT_OPEN` for account 0, limit 1,000,000, cycle day 1, stands at 23:00 on the day before the range. Statements close on the 1st, are cut on the 2nd and are due on the 24th.
- A *purchase* is one request of account 0 at 09:30 on the day named (`AUTH_DECIDE`, `AUTH_RECORD`, issuer 1), and its `CLEARING` at 15:15 for the same amount. Payments take the numbers 0, 1, 2, … in stream order.
- Legs stand in the stream in the order of their times, a leg after every TICK stamped at or before its own time.

Slots for account 0: `auth(0)` 1, `ledger(0)` 3, `statement(0, c)` `5 + c`, `approval(0, n)` `5 + 2C + n`, `dispute(0, k)` `21 + 2C + k`. Amounts are cents. "S`c`" is `statement(0, c)`, as cut by the last TICK shown. `M` and "required" (`req`) are those of `disputes-specs.md`. A DISPUTE slot is listed once a leg has reached it; settlement fields that are not listed are 0. `cycle_purchases` and `cycle_payments` are not listed.

## 2. Days and refused legs

**E1. `resolve_by`.** For the `opened_day` and cycle day given:

| Cycle day | `opened_day` | `r + 90` | Second complete cycle ends | `resolve_by` |
|---|---|---|---|---|
| 15 | 21,193 (2028-01-10) | 21,283 (2028-04-09) | 21,258 (2028-03-15) | 21,258 (2028-03-15) |
| 15 | 21,198 (2028-01-15) | 21,288 (2028-04-14) | 21,258 (2028-03-15) | 21,258 (2028-03-15) |
| 15 | 21,199 (2028-01-16) | 21,289 (2028-04-15) | 21,289 (2028-04-15) | 21,289 (2028-04-15) |
| 15 | 20,834 (2027-01-16) | 20,924 (2027-04-16) | 20,923 (2027-04-15) | 20,923 (2027-04-15) |
| 15 | 21,259 (2028-03-16) | 21,349 (2028-06-14) | 21,350 (2028-06-15) | 21,349 (2028-06-14) |
| 1 | 21,459 (2028-10-02) | 21,549 (2028-12-31) | 21,550 (2029-01-01) | 21,549 (2028-12-31) |
| 28 | 21,243 (2028-02-29) | 21,333 (2028-05-29) | 21,332 (2028-05-28) | 21,332 (2028-05-28) |
| 28 | 21,546 (2028-12-28) | 21,636 (2029-03-28) | 21,608 (2029-02-28) | 21,608 (2029-02-28) |

**E2. The last day for a claim with reason 3**, `cut_day + 60`:

| `cut_day` | Last `opened_day` that is not late |
|---|---|
| 20,818 (2026-12-31) | 20,878 (2027-03-01) |
| 20,820 (2027-01-02) | 20,880 (2027-03-03) |
| 21,185 (2028-01-02) | 21,245 (2028-03-02) |
| 21,216 (2028-02-02) | 21,276 (2028-04-02) |
| 21,154 (2027-12-02) | 21,214 (2028-01-31) |

**E3. Dead letters.** In the setting of §1 (`C = 2`; DISPUTE slots 25 to 28 for account 0, 29 to 32 for account 1; `slot_count` 33) a leg that is right but for the point named is dead-lettered:

| Leg | Point | `dlq_reason`, `dlq_op_index` |
|---|---|---|
| `DISPUTE_CLAIM` | `domain_id` 9, an APPROVAL slot | 11, 0 |
| `DISPUTE_CLAIM` | `domain_id` 33 | 8, `0xFF` |
| `DISPUTE_CLAIM` | `domain_id` 25, `account_slot` 2 | 11, 0 |
| `DISPUTE_CLAIM` | `domain_id` 25, `account_slot` 1, `approval_slot` 17, of account 1 | 11, 0 |
| `DISPUTE_CLAIM` | `reason` 2 | 11, 0 |
| `DISPUTE_CLAIM` | `primary_value` 0 | 11, 0 |
| `DISPUTE_VERDICT` | `verdict` 0 | 11, 0 |
| `DISPUTE_VERDICT`, `DENIED` | `primary_value` 0 | 11, 0 |
| `DISPUTE_VERDICT` | record bytes 68 to 71 hold 9 | 11, 0 |
| `DISPUTE_CLAIM` in a run with `R = 3` | `domain_id` 9 | 11, 0 |

**E4. Stored seconds.** Two streams of §1 that differ only in the time of one claim, 10 January 2028 12:00:00 in one and 12:00:01 in the other, with its CRC, have equal slots except `claim_s`: 907,200 in one and 907,201 in the other. `OPEN_NS` is 31 December 2027 00:00:00.

## 3. Runs

### G1. Upheld in full

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 30,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 10 Jan 2028 13:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,216 | 21,238 |

S1 shows the credit in its `new_balance` only: 30,000 + 0 − 0 + 0 − 30,000 = 0, the last term being the credits with `closed_cycle` 1. S0 required 0 at the due test of 24 January.

### G2. Upheld in part

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 20,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 3 `CREDITED_PART`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 20,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 10,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 990,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 3 `CREDITED_PART`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 20,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 10,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 990,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 10,000 | 2,500 | 0 | 21,216 | 21,238 |

### G3. Denied

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `DENIED`, 30,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 970,000 |
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 32,500, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 2. `auth(0)`: `open_to_buy` 967,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,216 | 21,238 |

S0 required 0: the dispute was opened by the due day of S0 and ended after S0 was cut, so it counts for S0 although it was denied. S1 counts the item again: its required minimum is 2,500, and the due test of 24 February fails.

### G4. No verdict: the dispute lapses

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 120` (`C = 4`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 29) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 1 Apr 2028 23:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 970,000 |
| 2 Apr 2028 00:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,216 | 21,238 |
| S2 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,245 | 21,267 |
| S3 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,276 | 21,298 |

The step that closes 1 April ends the dispute before it cuts S3, so S3 has the credit and no `IN_DISPUTE`.

### G5. A denial in the last window of the last day

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 120` (`C = 4`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 29) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 29) | `DENIED`, 30,000, 1 Apr 2028 23:30 |

| After the TICK at | Result |
|---|---|
| 2 Apr 2028 00:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 970,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,216 | 21,238 |
| S2 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,245 | 21,267 |
| S3 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 | 21,276 | 21,298 |

S3 is cut after the denial and is not in dispute.

### G6. A denial one second too late

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 120` (`C = 4`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 29) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 29) | `DENIED`, 30,000, 2 Apr 2028 00:00:01 |

| After the TICK at | Result |
|---|---|
| 2 Apr 2028 00:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |
| 2 Apr 2028 01:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,216 | 21,238 |
| S2 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,245 | 21,267 |
| S3 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,276 | 21,298 |

The late verdict is recorded at intake (`legs` 3, `verdict` 2, `verdict_amount` 30,000) and changes nothing else.

### G7. The 90 days decide: a denial on the last day of the year

`START_DAY = 21,428` (1 Sep 2028), `DAYS = 123` (`C = 5`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Sep 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 31) | request number 0, 30,000, reason 1, 2 Oct 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 31) | `DENIED`, 30,000, 31 Dec 2028 23:30 |

| After the TICK at | Result |
|---|---|
| 1 Jan 2029 00:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,459 (2 Oct 2028), `resolve_by` 21,549 (31 Dec 2028), `closed_cycle` 4, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 32,500, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 967,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,429 | 21,451 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,459 | 21,481 |
| S2 | 32,500 | 0 | 0 | 0 | 32,500 | 2,500 | 2 | 21,490 | 21,512 |
| S3 | 32,500 | 0 | 0 | 0 | 32,500 | 2,500 | 2 | 21,520 | 21,542 |

Two complete cycles after 2 October end on 1 January 2029; 2 October + 90 days is 31 December.

### G8. The 90 days decide: a denial after them

`START_DAY = 21,428` (1 Sep 2028), `DAYS = 123` (`C = 5`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Sep 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 31) | request number 0, 30,000, reason 1, 2 Oct 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 31) | `DENIED`, 30,000, 1 Jan 2029 00:30 |

| After the TICK at | Result |
|---|---|
| 1 Jan 2029 00:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,459 (2 Oct 2028), `resolve_by` 21,549 (31 Dec 2028), `closed_cycle` 4, `credited` 30,000, `fee_credited` 2,500. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |
| 1 Jan 2029 01:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,459 (2 Oct 2028), `resolve_by` 21,549 (31 Dec 2028), `closed_cycle` 4, `credited` 30,000, `fee_credited` 2,500. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,429 | 21,451 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,459 | 21,481 |
| S2 | 32,500 | 0 | 0 | 0 | 32,500 | 2,500 | 2 | 21,490 | 21,512 |
| S3 | 32,500 | 0 | 0 | 0 | 32,500 | 2,500 | 2 | 21,520 | 21,542 |

### G9. Reason 3 on the 60th day

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 30,000, reason 3, 2 Mar 2028 23:30 |

| After the TICK at | Result |
|---|---|
| 3 Mar 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,245 (2 Mar 2028), `resolve_by` 21,335 (31 May 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 35,325, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 964,675 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,216 | 21,238 |
| S2 | 32,500 | 0 | 0 | 2,825 | 35,325 | 3,178 | 1 | 21,245 | 21,267 |

S0 was cut on 2 January (21,185); 21,185 + 60 = 21,245 is 2 March, across 29 February. The claim is received after the due days of S0 and S1, so the claim leaves both late fees as they are.

### G10. Reason 3 on the 61st day

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 30,000, reason 3, 3 Mar 2028 00:00 |

| After the TICK at | Result |
|---|---|
| 3 Mar 2028 01:00 | `dispute(0, 0)`: `state` 9 `REFUSED_LATE`. `ledger(0)`: `posted_balance` 35,325, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 964,675 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,216 | 21,238 |
| S2 | 32,500 | 0 | 0 | 2,825 | 35,325 | 3,178 | 1 | 21,245 | 21,267 |

A claim stamped 00:00:00 stands after the TICK of that time.

### G11. Reason 1 on the 61st day

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 30,000, reason 1, 3 Mar 2028 00:00 |

| After the TICK at | Result |
|---|---|
| 3 Mar 2028 01:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,246 (3 Mar 2028), `resolve_by` 21,336 (1 Jun 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 35,325, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 964,675 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,216 | 21,238 |
| S2 | 32,500 | 0 | 0 | 2,825 | 35,325 | 3,178 | 1 | 21,245 | 21,267 |

### G12. An item on no statement yet

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 5 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 3, 6 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 6 Jan 2028 13:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,189 (6 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,189 (6 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 970,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 21,185 | 21,207 |
| S1 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 2 | 21,216 | 21,238 |

`approval(0, 0).posted_cycle` is 1. S0 does not contain the item; S1 does and is in dispute.

### G13. An item that has not posted

| Input | |
|---|---|
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 4 Jan 2028 12:00 |
| purchase, request number 0 | 30,000, 5 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 6 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 0, 30,000, reason 1, 6 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 4 Jan 2028 13:00 | `dispute(0, 0)`: `state` 7 `REFUSED_NOT_POSTED`. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |
| 6 Jan 2028 13:00 | `dispute(0, 0)`: `state` 7 `REFUSED_NOT_POSTED`. `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,189 (6 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 21,185 | 21,207 |

The refusal is final for `dispute(0, 0)`: the second claim to it finds `legs` bit 0 set. The same item can be claimed in another slot.

### G14. An account that is not open

The stream has no `ACCOUNT_OPEN` for account 0. The clearing is posted with `NO_APPROVAL`.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 10 Jan 2028 13:00 | `dispute(0, 0)`: `state` 6 `REFUSED_NOT_OPEN`. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 0 |

### G15. One item twice in one window

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 2)` (slot 27) | request number 0, 30,000, reason 1, 10 Jan 2028 12:10 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 0, 10,000, reason 3, 10 Jan 2028 12:20 |

| After the TICK at | Result |
|---|---|
| 10 Jan 2028 13:00 | `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `dispute(0, 2)`: `state` 8 `REFUSED_DUPLICATE`. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

The lower slot opens, although its claim came later in the stream.

### G16. The same item again after a denial

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `DENIED`, 30,000, 20 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 0, 10,000, reason 3, 21 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 21 Jan 2028 13:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `dispute(0, 1)`: `state` 8 `REFUSED_DUPLICATE`. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

### G17. A claim above the posted amount

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 50,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 40,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

The disputed amount is 30,000. The verdict of 40,000 covers it, so the dispute is credited in full.

### G18. A claim for part of an item

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 10,000, reason 3, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 4,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 3 `CREDITED_PART`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 4,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 26,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 974,000 |
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 3 `CREDITED_PART`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 4,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 28,500, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 1. `auth(0)`: `open_to_buy` 971,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

S0 required M(30,000 − 10,000, 0) = 2,500 on 24 January, and nothing was paid.

### G19. Verdict before claim

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 30,000, 9 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 9 Jan 2028 13:00 | `dispute(0, 0)`: `state` 0. `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 10 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

The dispute opens and ends in one step.

### G20. Repeated legs

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| purchase, request number 1 | 20,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 1, 20,000, reason 3, 11 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `DENIED`, 30,000, 20 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 30,000, 20 Jan 2028 12:30 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 4 `DENIED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 50,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 950,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 50,000 | 0 | 0 | 50,000 | 2,500 | 0 | 21,185 | 21,207 |

The second claim and the second verdict change no byte: `approval_slot` names request number 0, `reason` is 1, `verdict` is 2.

### G21. Payment of exactly the required minimum

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| purchase, request number 1 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 10 Jan 2028 12:00 |
| `PAYMENT` | 2,500, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 627,500, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 372,500 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 627,500, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 372,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 630,000 | 0 | 0 | 630,000 | 6,300 | 0 | 21,185 | 21,207 |
| S1 | 630,000 | 0 | 2,500 | 0 | 627,500 | 6,275 | 2 | 21,216 | 21,238 |

`minimum_due` of S0 is 6,300. Required on 24 January: M(630,000 − 600,000, 0) = 2,500.

### G22. One cent less

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| purchase, request number 1 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 10 Jan 2028 12:00 |
| `PAYMENT` | 2,499, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 630,001, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 1. `auth(0)`: `open_to_buy` 369,999 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 630,001, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 369,999 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 630,000 | 0 | 0 | 630,000 | 6,300 | 0 | 21,185 | 21,207 |
| S1 | 630,000 | 0 | 2,499 | 2,500 | 630,001 | 8,800 | 3 | 21,216 | 21,238 |

The fee is the lesser of 3,000 and the required minimum of 2,500, not of 3,000 and `minimum_due`.

### G23. A claim in the last window of the due day

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 24 Jan 2028 23:59:59 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,207 (24 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 600,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 400,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

### G24. A claim one second after the due day, upheld: the late fee is credited too

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 25 Jan 2028 00:00:01 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 600,000, 5 Feb 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `ledger(0)`: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 397,000 |
| 25 Jan 2028 01:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,208 (25 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 397,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,208 (25 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 603,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 397,000 |
| 5 Feb 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,208 (25 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 2, `credited` 600,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |
| S1 | 600,000 | 0 | 0 | 3,000 | 603,000 | 9,030 | 3 | 21,216 | 21,238 |

Without the item S0 would have required M(0, 0) = 0. The fee of 3,000 stands on S1 and is credited in cycle 2.

### G25. The late fee is credited in part

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| purchase, request number 1 | 1,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 600,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `ledger(0)`: `posted_balance` 604,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 396,000 |
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 600,000, `fee_credited` 2,000. `ledger(0)`: `posted_balance` 2,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 998,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 601,000 | 0 | 0 | 601,000 | 6,010 | 0 | 21,185 | 21,207 |

Without the credited amount S0 would have required M(1,000, 0) = 1,000, and nothing was paid: a fee of 1,000 instead of 3,000. `cycle_late_fee` keeps the fee as charged.

### G26. The late fee is not credited

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 100,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 3 `CREDITED_PART`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 100,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 503,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 497,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

Without the credited amount S0 would have required M(500,000, 0) = 5,000, more than the fee of 3,000.

### G27. A payment that would have been enough

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `PAYMENT` | 3,000, 20 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 400,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 400,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `ledger(0)`: `posted_balance` 600,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 400,000 |
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 197,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 803,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

3,000 is below the 6,000 of S0, but not below M(600,000 − 400,000, 0) = 2,500.

### G28. A late fee caused by the item is withheld with it

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 600,000, reason 1, 26 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `ledger(0)`: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 397,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 603,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 397,000 |
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 603,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 397,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |
| S1 | 600,000 | 0 | 0 | 3,000 | 603,000 | 9,030 | 3 | 21,216 | 21,238 |

S1 has `flags` 3, `PAST_DUE` and `IN_DISPUTE`. Its required minimum is M(603,000 − 600,000 − 3,000, 0) = 0, so no second fee is charged.

### G29. Two disputes share one late fee

| Input | |
|---|---|
| purchase, request number 0 | 300,000, 1 Jan 2028 |
| purchase, request number 1 | 300,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 300,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 300,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 300,000, 28 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 1)` (slot 26) | `UPHELD`, 300,000, 29 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 300,000, `fee_credited` 0. `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 303,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 697,000 |
| 29 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 300,000, `fee_credited` 0. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 300,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

After the first credit S0 would have required 3,000, which leaves the fee as it is; after the second, 0. A program that judges each dispute alone credits no fee at all.

### G30. A credit on an item already paid for

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `PAYMENT` | 30,000, 5 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 30,000, 20 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` −30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,030,000 |
| 2 Feb 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` −30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 1,030,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 30,000 | 0 | −30,000 | 0 | 0 | 21,216 | 21,238 |

### G31. Claim, deadline and lapse in one step

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 120` (`C = 4`), cycle day 1. No TICK or CHECKPOINT stands after the TICK at 9 Jan 2028 23:00 and before that at 5 Apr 2028 00:00.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 29) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 9 Jan 2028 23:00 | `ledger(0)`: `posted_balance` 30,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,000 |
| 5 Apr 2028 00:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,192 (9 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,279 | 21,328 |
| S2 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,279 | 21,328 |
| S3 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,279 | 21,328 |

The window begins on 9 January, which is the day of receipt. The step makes the due test of 24 January, cuts S1 and S2 with the dispute open, ends it on 1 April and then cuts S3.

### G32. A verdict in a window that spans the last day

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 120` (`C = 4`), cycle day 1. No TICK or CHECKPOINT stands after the TICK at 1 Apr 2028 11:00 and before that at 2 Apr 2028 01:00.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 29) | request number 0, 30,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 29) | `DENIED`, 30,000, 1 Apr 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 2 Apr 2028 01:00 | `dispute(0, 0)`: `state` 5 `LAPSED`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 30,000, `fee_credited` 0. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 4. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,216 | 21,238 |
| S2 | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 2 | 21,245 | 21,267 |
| S3 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 | 21,276 | 21,298 |

The verdict counts as received on 2 April, after `resolve_by`.

### G33. A credit after the last cycle close

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 30,000, reason 1, 10 Feb 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 30,000, 20 Feb 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 20 Feb 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,224 (10 Feb 2028), `resolve_by` 21,305 (1 May 2028), `closed_cycle` 2, `credited` 30,000, `fee_credited` 2,500. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 2. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,216 | 21,238 |

`closed_cycle` is 2, which equals `C`: the credits stand on no statement of the run. S0 was missed on 24 January, before the claim, so its fee of 2,500 is credited as well.

### G34. A December statement and a claim in January

`START_DAY = 21,153` (1 Dec 2027), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Dec 2027 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 30,000, reason 3, 31 Jan 2028 23:30 |

| After the TICK at | Result |
|---|---|
| 1 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,214 (31 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 35,325, `past_due` 1, `cycle_late_fee` 2,825, `cycles_closed` 2. `auth(0)`: `open_to_buy` 964,675 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,154 | 21,176 |
| S1 | 30,000 | 0 | 0 | 2,500 | 32,500 | 2,825 | 1 | 21,185 | 21,207 |

S0 was cut on 2 December 2027; 60 days later is 31 January 2028.

### G37. A late fee for not paying a late fee

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 100,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 100,000, reason 1, 26 Feb 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 27) | `UPHELD`, 100,000, 28 Feb 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Feb 2028 00:00 | `ledger(0)`: `posted_balance` 106,025, `past_due` 1, `cycle_late_fee` 3,525, `cycles_closed` 2. `auth(0)`: `open_to_buy` 893,975 |
| 28 Feb 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,240 (26 Feb 2028), `resolve_by` 21,305 (1 May 2028), `closed_cycle` 2, `credited` 100,000, `fee_credited` 6,025. `ledger(0)`: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 3,525, `cycles_closed` 2. `auth(0)`: `open_to_buy` 1,000,000 |
| 25 Mar 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,240 (26 Feb 2028), `resolve_by` 21,305 (1 May 2028), `closed_cycle` 2, `credited` 100,000, `fee_credited` 6,025. `ledger(0)`: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 100,000 | 0 | 0 | 100,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 100,000 | 0 | 0 | 2,500 | 102,500 | 3,525 | 1 | 21,216 | 21,238 |
| S2 | 102,500 | 0 | 0 | 3,525 | 0 | 0 | 1 | 21,245 | 21,267 |

The only purchase was in error, so nothing is owed. S0 brought a fee of 2,500 and S1, which carries it, one of 3,525. Without the item S0 would have required 0, so its fee goes; without the item and that fee S1 would have required M(102,500 − 100,000 − 2,500, 0) = 0, so its fee goes as well. A program that asks about each statement alone credits 3,525 and leaves 2,500 owed.

### G38. A fee at the repeat amount because of an earlier fee

| Input | |
|---|---|
| purchase, request number 0 | 100,000, 1 Jan 2028 |
| purchase, request number 1 | 600,000, 5 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 100,000, reason 1, 26 Feb 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 100,000, 28 Feb 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Feb 2028 00:00 | `ledger(0)`: `posted_balance` 706,600, `past_due` 1, `cycle_late_fee` 4,100, `cycles_closed` 2. `auth(0)`: `open_to_buy` 293,400 |
| 28 Feb 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,240 (26 Feb 2028), `resolve_by` 21,305 (1 May 2028), `closed_cycle` 2, `credited` 100,000, `fee_credited` 3,600. `ledger(0)`: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 4,100, `cycles_closed` 2. `auth(0)`: `open_to_buy` 397,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 100,000 | 0 | 0 | 100,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 100,000 | 600,000 | 0 | 2,500 | 702,500 | 9,525 | 1 | 21,216 | 21,238 |

The undisputed purchase is on S1, whose minimum was missed in any case. The fee for S1 was 4,100 because S0 had brought one. With the fee of S0 credited in full, the fee for S1 is a first one: the lesser of 3,000 and M(702,500 − 100,000 − 2,500, 0) = 6,000. So 2,500 and 1,100 are credited.

### G39. Two disputes that end in one step

| Input | |
|---|---|
| purchase, request number 0 | 4,000, 1 Jan 2028 |
| purchase, request number 1 | 4,000, 1 Jan 2028 |
| purchase, request number 2 | 2,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 4,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 4,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 4,000, 28 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 1)` (slot 26) | `UPHELD`, 4,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 4,000, `fee_credited` 0. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 4,000, `fee_credited` 500. `ledger(0)`: `posted_balance` 4,000, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 1. `auth(0)`: `open_to_buy` 996,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 10,000 | 0 | 0 | 10,000 | 2,500 | 0 | 21,185 | 21,207 |

`dispute(0, 0)` ends completely before `dispute(0, 1)` does. After the first credit S0 would have required M(6,000, 0) = 2,500, the fee that was charged; after the second, M(2,000, 0) = 2,000. The lower slot is credited 0 of the fee and the higher one 500, not the reverse.

### G40. A payment after the due day, before the verdict

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 400,000, reason 1, 26 Jan 2028 12:00 |
| `PAYMENT` | 2,500, 27 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 400,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 197,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 802,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

Nothing was paid by 24 January. The 2,500 paid on 27 January reach M(600,000 − 400,000, 0) = 2,500, and every payment before the next cut counts, so the whole fee is credited.

### G41. A payment after the due day, after the verdict

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 400,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 400,000, 28 Jan 2028 12:00 |
| `PAYMENT` | 2,500, 29 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 500. `ledger(0)`: `posted_balance` 202,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 797,500 |
| 29 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 197,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 802,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

At the verdict 0 had been paid, and a fee of 2,500 would have remained. The step that credits the payment raises `fee_credited` to what G40 gives. The order of verdict and payment does not matter.

### G42. A withheld fee of which a part has been credited

| Input | |
|---|---|
| purchase, request number 0 | 590,000, 1 Jan 2028 |
| purchase, request number 1 | 8,000, 1 Jan 2028 |
| purchase, request number 2 | 2,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 590,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 8,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 590,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 590,000, `fee_credited` 500. `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 12,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 987,500 |
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 590,000, `fee_credited` 500. `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 14,500, `past_due` 1, `cycle_late_fee` 2,000, `cycles_closed` 2. `auth(0)`: `open_to_buy` 985,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |
| S1 | 600,000 | 0 | 0 | 3,000 | 12,500 | 2,625 | 3 | 21,216 | 21,238 |

`dispute(0, 0)` brings back 500 of the fee of 3,000, so 2,500 of it stand on S1. `dispute(0, 1)` is open and withholds them: S1 requires M(12,500 − 8,000 − 2,500, 0) = 2,000. Taking off the whole 3,000 would subtract the credited 500 twice and require 1,500.

### G43. A withheld fee does not raise the required minimum

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 590,000, reason 1, 26 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 605,500, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 2. `auth(0)`: `open_to_buy` 394,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |
| S1 | 600,000 | 0 | 0 | 3,000 | 603,000 | 9,030 | 3 | 21,216 | 21,238 |

S1 requires M(603,000 − 590,000 − 3,000, 0) = 2,500: the withheld fee is neither in the balance nor in the fee term. With the fee term kept it would be 3,100.

### G44. An item that already counted when the fee was charged

| Input | |
|---|---|
| purchase, request number 0 | 300,000, 1 Jan 2028 |
| purchase, request number 1 | 297,000, 1 Jan 2028 |
| purchase, request number 2 | 3,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 300,000, reason 1, 10 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 297,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 1)` (slot 26) | `UPHELD`, 297,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Jan 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 603,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 397,000 |
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,193 (10 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 297,000, `fee_credited` 500. `ledger(0)`: `posted_balance` 305,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 694,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

S0 required M(600,000 − 300,000, 0) = 3,000. The second look leaves the first item out as well: M(600,000 − 300,000 − 297,000, 0) = 2,500, so 500 are credited. With the first item in, the credit would be 0.

### G45. A second ending credits what the first has left

| Input | |
|---|---|
| purchase, request number 0 | 599,000, 1 Jan 2028 |
| purchase, request number 1 | 1,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 599,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 1,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 599,000, 27 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 1)` (slot 26) | `UPHELD`, 1,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 27 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 599,000, `fee_credited` 2,000. `dispute(0, 1)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 2,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 998,000 |
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 599,000, `fee_credited` 2,000. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 1,000, `fee_credited` 1,000. `ledger(0)`: `posted_balance` 0, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 1,000,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

After the first ending the fee would have been 1,000, after the second 0.

### G46. A payment of exactly the smaller minimum

| Input | |
|---|---|
| purchase, request number 0 | 600,000, 1 Jan 2028 |
| `PAYMENT` | 2,500, 20 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 500,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 500,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 500,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 97,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 902,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

M(600,000 − 500,000, 0) = 2,500, which was paid. Equality is enough, as in the due test.

### G47. A credit that leaves the minimum as it was

| Input | |
|---|---|
| purchase, request number 0 | 30,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 100, reason 1, 26 Jan 2028 12:00 |
| `PAYMENT` | 2,500, 27 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 100, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 100, `fee_credited` 0. `ledger(0)`: `posted_balance` 29,900, `past_due` 1, `cycle_late_fee` 2,500, `cycles_closed` 1. `auth(0)`: `open_to_buy` 970,100 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 30,000 | 0 | 0 | 30,000 | 2,500 | 0 | 21,185 | 21,207 |

S0 required 2,500, and M(30,000 − 100, 0) is 2,500 too. The fee would have been charged without the credited amount, so the late payment lifts nothing.

### G48. A fee credited in full is not counted for the next one

| Input | |
|---|---|
| purchase, request number 0 | 400,000, 1 Jan 2028 |
| purchase, request number 1 | 500,000, 5 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 400,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 400,000, 28 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 500,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 500,000 |
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 400,000, `fee_credited` 3,000. `ledger(0)`: `posted_balance` 503,000, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 2. `auth(0)`: `open_to_buy` 497,000 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 400,000 | 0 | 0 | 400,000 | 4,000 | 0 | 21,185 | 21,207 |
| S1 | 400,000 | 500,000 | 0 | 3,000 | 500,000 | 5,000 | 1 | 21,216 | 21,238 |

S1 shows the fee as charged in `late_fee` and the credit in its balance. Its `minimum_due` is M(500,000, 0) = 5,000, without the credited fee. The due test of 24 February fails and brings 3,000, a first fee, not 4,100.

### G49. A repeat amount while the item is in dispute

`START_DAY = 21,184` (1 Jan 2028), `DAYS = 91` (`C = 3`), cycle day 1.

| Input | |
|---|---|
| purchase, request number 0 | 100,000, 1 Jan 2028 |
| purchase, request number 1 | 600,000, 5 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 27) | request number 0, 100,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 27) | `UPHELD`, 100,000, 5 Mar 2028 12:00 |
| `PAYMENT` | 9,030, 20 Mar 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 25 Feb 2028 00:00 | `dispute(0, 0)`: `state` 1 `OPEN`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 0, `credited` 0, `fee_credited` 0. `ledger(0)`: `posted_balance` 706,600, `past_due` 1, `cycle_late_fee` 4,100, `cycles_closed` 2. `auth(0)`: `open_to_buy` 293,400 |
| 5 Mar 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 100,000, `fee_credited` 3,600. `ledger(0)`: `posted_balance` 603,000, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 397,000 |
| 25 Mar 2028 00:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 3, `credited` 100,000, `fee_credited` 3,600. `ledger(0)`: `posted_balance` 593,970, `past_due` 0, `cycle_late_fee` 0, `cycles_closed` 3. `auth(0)`: `open_to_buy` 406,030 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 100,000 | 0 | 0 | 100,000 | 2,500 | 0 | 21,185 | 21,207 |
| S1 | 100,000 | 600,000 | 0 | 2,500 | 702,500 | 9,525 | 3 | 21,216 | 21,238 |
| S2 | 702,500 | 0 | 0 | 4,100 | 706,600 | 11,166 | 3 | 21,245 | 21,267 |

The item touches S0 and counts for S1 and S2. The fee for S1 is 4,100 because of the fee for S0. 1,100 of it hang on the item, so S2 requires M(706,600 − 100,000 − 2,500 − 1,100, 3,000) = 9,030, and the payment of that amount passes the due test of 24 March. The verdict credits 2,500 and 1,100.

### G50. Which dispute carries a raised fee credit

| Input | |
|---|---|
| purchase, request number 0 | 300,000, 1 Jan 2028 |
| purchase, request number 1 | 200,000, 1 Jan 2028 |
| purchase, request number 2 | 100,000, 1 Jan 2028 |
| `DISPUTE_CLAIM` to `dispute(0, 0)` (slot 25) | request number 0, 300,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_CLAIM` to `dispute(0, 1)` (slot 26) | request number 1, 200,000, reason 1, 26 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 0)` (slot 25) | `UPHELD`, 300,000, 28 Jan 2028 12:00 |
| `DISPUTE_VERDICT` to `dispute(0, 1)` (slot 26) | `UPHELD`, 200,000, 28 Jan 2028 12:00 |
| `PAYMENT` | 2,500, 29 Jan 2028 12:00 |

| After the TICK at | Result |
|---|---|
| 28 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 300,000, `fee_credited` 0. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 200,000, `fee_credited` 500. `ledger(0)`: `posted_balance` 102,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 897,500 |
| 29 Jan 2028 13:00 | `dispute(0, 0)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 300,000, `fee_credited` 2,500. `dispute(0, 1)`: `state` 2 `CREDITED`, `opened_day` 21,209 (26 Jan 2028), `resolve_by` 21,275 (1 Apr 2028), `closed_cycle` 1, `credited` 200,000, `fee_credited` 500. `ledger(0)`: `posted_balance` 97,500, `past_due` 1, `cycle_late_fee` 3,000, `cycles_closed` 1. `auth(0)`: `open_to_buy` 902,500 |

| Statement | `previous_balance` | `purchases` | `payments` | `late_fee` | `new_balance` | `minimum_due` | `flags` | `cut_day` | `due_day` |
|---|---|---|---|---|---|---|---|---|---|
| S0 | 0 | 600,000 | 0 | 0 | 600,000 | 6,000 | 0 | 21,185 | 21,207 |

After both endings S0 would have required M(100,000, 0) = 2,500, so 500 of the fee are credited, with the second. The payment reaches that amount, and the other 2,500 go to `dispute(0, 0)`, the lowest slot credited in this cycle.

## 4. Records

The run of G1: `A = 2`, `C = 2`, `N = 8`, `D = 4`. The account slot is 1, the approval slot 9, the DISPUTE slot 25.

**G35. `DISPUTE_CLAIM` of G1**, `sequence_id` 9, `timestamp_ns` 1,831,118,400,000,000,000. `record_crc32 = 0x84962256`.

```
09000000000000000080aead7b706919
19000000060001a03075000000000000
00000000000000005622968401000000
00000000000000000000000000000000
01000000090000000100000000000000
00000000000000000000000000000000
00000000000000000000000000000000
00000000000000000000000000000000
```

**G36. `DISPUTE_VERDICT` of G1**, `sequence_id` 9, `timestamp_ns` 1,831,982,400,000,000,000. `record_crc32 = 0xB3D4A08C`.

```
09000000000000000080c45a49826c19
19000000070001a03075000000000000
00000000000000008ca0d4b301000000
00000000000000000000000000000000
01000000000000000100000000000000
00000000000000000000000000000000
00000000000000000000000000000000
00000000000000000000000000000000
```
