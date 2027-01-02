# Hand-worked cases, third batch

### H1. A credit made of a payment that can still come back: one credit limit of it is paid out (D-613 against D-918)

Run: `R = 15`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 2 Jan 10:10 | `PAYMENT` account 0, payment 0, 99,999,999 | dropped |
| 3 Jan 10:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **9 Jan 00:30** | **state** | PAYOUT #0: `amount` 50,000; LEDGER 3: `posted_balance` −99,949,999 |
| 10 Jan 10:10 | `PAYMENT_RETURN` account 0, payment 0, 99,999,999 of 2 Jan 10:10 | dropped |
| **10 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 50,000; AUTH 1: `open_to_buy` 0 |
