# Hand-worked cases, second batch

Worked by hand before any run. Format of `versions-together-examples.md`; `play_md.py` plays them.

### P1. A payout keeps back what open approvals claim beyond the limit

Run: `R = 14`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 20 | dropped |
| 1 Jan 10:10 | `PAYMENT` account 0, payment 0, 50,000 | dropped |
| 1 Jan 12:10 | request: account 0, request 0, 140,000 | **emitted** |
| 2 Jan 10:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **8 Jan 00:30** | **state** | PAYOUT #0: `amount` 10,000; LEDGER 3: `posted_balance` −40,000; AUTH 1: `open_to_buy` 0 |

### T1a. A refund taken back the day after it was credited

Run: `R = 14`, `F = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 20 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| **10 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 0 |
| 11 Jan 12:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2 | dropped |
| **11 Jan 13:00** | **state** | LEDGER 3: `posted_balance` 60,000 |

### T1b. The same take-back two days after the credit: refused

Run: `R = 14`, `F = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 20 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 60,000 | dropped |
| 12 Jan 12:10 | `REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2 | dropped |
| **12 Jan 13:00** | **state** | LEDGER 3: `posted_balance` 0 |

### P13m. The payments text's example P13, on the joined models (the register's 11.89 of D-632)

Run: `R = 15`, `DAYS = 61`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 2,400 | dropped |
| 1 Jan 12:00 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 12:10 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 10 Jan 12:00 | request: account 0, request 1, 50,000 | **emitted** |
| 10 Jan 12:10 | `CLEARING` account 0, request 1, 50,000, part 0, `more` 0 | dropped |
| 20 Jan 12:00 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 3 Feb 12:00 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 12:00 | dropped |
| **4 Feb 00:30** | **state** | PAYMENT #0: `interest_added` 1,367; LEDGER 3: `posted_balance` 81,367 |
| 20 Feb 12:00 | `PAYMENT` account 0, payment 1, 50,000 | dropped |
| **2 Mar 00:30** | **state** | STATEMENT #2: `interest_sum` 1,809,643, `new_balance` 32,556 |
