# Cases worked by hand for the specialist's brief, first batch

Format of `versions-together-examples.md` on the line (`7d935085`); played by `../play_md.py`. Amounts are cents.
`KIND #n` is slot `n` of that kind for account 0. Every **state** value was worked by hand before the run.

### A1. Two purchases on one credit line, the first charged after its hold ended

Run: `R = 7`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 50,000 | **emitted** |
| **8 Jan 12:00** | **state** | APPROVAL #0: `state` 1, `hold` 50,000; AUTH 1: `open_to_buy` 0 |
| **9 Jan 00:30** | **state** | APPROVAL #0: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 50,000 |
| 9 Jan 10:10 | request: account 0, request 1, 50,000 | **emitted** |
| 9 Jan 10:20 | `CLEARING` account 0, request 1, 50,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `CLEARING` account 0, request 0, 50,000, part 0, `more` 0 | dropped |
| **10 Jan 11:00** | **state** | APPROVAL #0: `state` 4, `flags` 4, `posted` 50,000; APPROVAL #1: `state` 2, `posted` 50,000; LEDGER 3: `posted_balance` 100,000; AUTH 1: `open_to_buy` −50,000 |

### A2. Paid in advance, the hold ends, the credit is paid out, the purchase is charged on the fifteenth day

Run: `R = 14`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 20 | dropped |
| 1 Jan 10:10 | `PAYMENT` account 0, payment 0, 150,000 | dropped |
| 1 Jan 12:10 | request: account 0, request 0, 150,000 | **emitted** |
| **1 Jan 13:00** | **state** | APPROVAL #0: `state` 1, `hold` 150,000; LEDGER 3: `posted_balance` −150,000; AUTH 1: `open_to_buy` 100,000 |
| 9 Jan 10:10 | `PAYOUT_REQUEST` account 0 | dropped |
| **9 Jan 11:00** | **state** | APPROVAL #0: `state` 4, `hold` 0; AUTH 1: `open_to_buy` 250,000 |
| **15 Jan 00:30** | **state** | PAYOUT #0: `state` 1, `amount` 150,000; LEDGER 3: `posted_balance` 0 |
| 15 Jan 10:10 | `CLEARING` account 0, request 0, 150,000, part 0, `more` 0 | dropped |
| **15 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 150,000; AUTH 1: `open_to_buy` −50,000; APPROVAL #0: `flags` 4 |

### A3. A first part overtakes the network's report (the register's case of D-525)

Run: `R = 7`, `STANDIN_MAX_AMOUNT = 30,000`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, `answer_ms` never | **emitted** |
| 1 Jan 10:30 | `CLEARING` account 0, request 0, 12,000, part 0, `more` 1 | dropped |
| **1 Jan 11:30** | **state** | APPROVAL #0: `state` 2, `hold` 0, `posted` 12,000, `flags` 1; AUTH 1: `open_to_buy` 38,000 |
| 1 Jan 12:10 | `ADVICE` account 0, request 0, 30,000 | dropped |
| 1 Jan 13:10 | request: account 0, request 1, 38,000 | **emitted** |
| **1 Jan 14:30** | **state** | APPROVAL #0: `state` 2, `hold` 0; APPROVAL #1: `state` 1, `hold` 38,000; AUTH 1: `open_to_buy` 0 |
| 2 Jan 10:10 | `CLEARING` account 0, request 0, 18,000, part 1, `more` 0 | dropped |
| **2 Jan 11:00** | **state** | APPROVAL #0: `posted` 30,000, `flags` 5; LEDGER 3: `posted_balance` 30,000, `confirmed_holds` 38,000; AUTH 1: `open_to_buy` −18,000 |

### A4. The network approves for an account that has no credit left

Run: `R = 7`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 10,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 10,000 | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 10:30** | **state** | LEDGER 3: `posted_balance` 10,000; AUTH 1: `open_to_buy` 0 |
| 1 Jan 11:10 | request: account 0, request 1, 20,000, `answer_ms` never | **emitted** |
| 1 Jan 11:20 | `ADVICE` account 0, request 1, 20,000 | dropped |
| **1 Jan 12:30** | **state** | APPROVAL #1: `state` 1, `hold` 20,000; AUTH 1: `open_to_buy` −20,000 |
| 2 Jan 10:10 | `CLEARING` account 0, request 1, 20,000, part 0, `more` 0 | dropped |
| **2 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 30,000; AUTH 1: `open_to_buy` −20,000 |

### B1. A statement paid in full and in time still bears interest when the one before was not

Run: `R = 8`, `DAYS = 62`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |
| **25 Jan 00:30** | **state** | LEDGER 3: `posted_balance` 97,500, `interest_sum` 2,242,500, `past_due` 0 |
| **2 Feb 00:30** | **state** | STATEMENT #1: `new_balance` 100,522, `minimum_due` 4,027, `interest_sum` 3,022,500; LEDGER 3: `posted_balance` 100,522 |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 1, 100,522 | dropped |
| **25 Feb 00:30** | **state** | LEDGER 3: `posted_balance` 0, `interest_sum` 804,176, `past_due` 0 |
| **2 Mar 00:30** | **state** | STATEMENT #2: `new_balance` 804, `interest_sum` 804,176; LEDGER 3: `posted_balance` 804 |

### B2. A late fee, and interest on the fee and on interest

Run: `R = 8`, `DAYS = 62`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| **25 Jan 00:30** | **state** | LEDGER 3: `posted_balance` 102,500, `interest_sum` 2,300,000, `past_due` 1, `cycle_late_fee` 2,500 |
| **2 Feb 00:30** | **state** | STATEMENT #1: `new_balance` 105,620, `minimum_due` 6,676, `interest_sum` 3,120,000, `late_fee` 2,500 |
| **25 Feb 00:30** | **state** | LEDGER 3: `posted_balance` 109,720, `cycle_late_fee` 4,100 |
| **2 Mar 00:30** | **state** | STATEMENT #2: `interest_sum` 3,087,580, `new_balance` 112,807 |

### B3a. A refund before the due day lowers what the statement asks for

Run: `R = 9`, `F = 1`, `LATE_FEE_FIRST = 3,000`, `DAYS = 40`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 10 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 58,000 | dropped |
| **25 Jan 00:30** | **state** | LEDGER 3: `posted_balance` 4,000, `past_due` 1, `cycle_late_fee` 2,000 |

### B3b. The same refund a day after the due day: the fee stays

Run: `R = 9`, `F = 1`, `LATE_FEE_FIRST = 3,000`, `DAYS = 40`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 1 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 25 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 58,000 | dropped |
| **25 Jan 11:00** | **state** | LEDGER 3: `posted_balance` 4,500, `past_due` 1, `cycle_late_fee` 2,500 |

### C2. A dispute credit, then a refund that makes a surplus (the register's case of D-815)

Run: `R = 11`, `F = 1`, `D = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 60,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 60,000, part 0, `more` 0 | dropped |
| 3 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0 | dropped |
| 5 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 30,000 | dropped |
| **5 Jan 11:00** | **state** | DISPUTE #0: `state` 2, `credited` 30,000; LEDGER 3: `posted_balance` 30,000 |
| 7 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 40,000 | dropped |
| **7 Jan 11:00** | **state** | REFUND #0: `refund_amount` 40,000, `debit` 10,000; LEDGER 3: `posted_balance` 0 |

### C3a. A claim, a refund, a later part, then the verdict (the cap of call 39)

Run: `R = 11`, `F = 1`, `D = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 400,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 200,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 1 | dropped |
| 3 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 100,000, posted on 1 January, statement 0 | dropped |
| 5 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 100,000 | dropped |
| 6 Jan 10:10 | `CLEARING` account 0, request 0, 100,000, part 1, `more` 0 | dropped |
| 7 Jan 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 100,000 | dropped |
| **7 Jan 11:00** | **state** | DISPUTE #0: `state` 2, `credited` 0; LEDGER 3: `posted_balance` 100,000 |

### C3b. The same with the verdict before the later part

Run: `R = 11`, `F = 1`, `D = 1`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 400,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 200,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 1 | dropped |
| 3 Jan 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 100,000, posted on 1 January, statement 0 | dropped |
| 5 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 100,000 | dropped |
| 5 Jan 12:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 100,000 | dropped |
| 6 Jan 10:10 | `CLEARING` account 0, request 0, 100,000, part 1, `more` 0 | dropped |
| **7 Jan 11:00** | **state** | DISPUTE #0: `state` 2, `credited` 0; LEDGER 3: `posted_balance` 100,000 |

### D1. A payment that comes back on the sixty-first day (the register's case of D-845, with the greatest amount a record holds)

Run: `R = 15`, `DAYS = 90`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 2 Jan 10:10 | `PAYMENT` account 0, payment 0, 99,999,999 | dropped |
| **2 Mar 12:00** | **state** | AUTH 1: `open_to_buy` 50,000; PAYMENT #0: `state` 1, `held` 99,999,999 |
| **3 Mar 00:30** | **state** | AUTH 1: `open_to_buy` 100,049,999 |
| 3 Mar 10:10 | request: account 0, request 0, 99,999,999 | **emitted** |
| 3 Mar 10:20 | `CLEARING` account 0, request 0, 99,999,999, part 0, `more` 0 | dropped |
| 4 Mar 10:10 | `PAYMENT_RETURN` account 0, payment 0, 99,999,999 of 2 Jan 10:10 | dropped |
| **4 Mar 11:00** | **state** | PAYMENT #0: `state` 1; LEDGER 3: `posted_balance` 0; AUTH 1: `open_to_buy` 50,000 |

### D2. A payment comes back, and the next statement, paid in full and in time, bears interest on its purchases

Run: `R = 15`, `DAYS = 62`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 20 Jan 10:10 | `PAYMENT` account 0, payment 0, 30,000 | dropped |
| 25 Jan 10:10 | request: account 0, request 1, 50,000 | **emitted** |
| 25 Jan 10:20 | `CLEARING` account 0, request 1, 50,000, part 0, `more` 0 | dropped |
| **2 Feb 00:30** | **state** | STATEMENT #1: `new_balance` 50,000, `interest_sum` 0; LEDGER 3: `posted_balance` 50,000, `grace` 0 |
| 3 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 0, 30,000 of 20 Jan 10:10 | dropped |
| **3 Feb 11:00** | **state** | LEDGER 3: `posted_balance` 81,330, `grace` 1; PAYMENT #0: `state` 2, `interest_added` 1,330 |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 1, 81,330 | dropped |
| **2 Mar 00:30** | **state** | STATEMENT #2: `interest_sum` 649,310, `new_balance` 649; LEDGER 3: `posted_balance` 649 |

### D3a. The credit of a dispute on an account that bears interest, with no payment that comes back (payments design, section 19, item 5)

Run: `R = 15`, `D = 1`, `DAYS = 62`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| **2 Feb 00:30** | **state** | STATEMENT #1: `new_balance` 103,100, `interest_sum` 3,100,000 |
| 5 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 80,000 | dropped |
| **20 Feb 00:30** | **state** | LEDGER 3: `posted_balance` 23,100, `interest_sum` 1,055,800 |
| 20 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000 | dropped |
| **20 Feb 11:00** | **state** | DISPUTE #0: `credited` 60,000, `interest_credited` 1,860; LEDGER 3: `posted_balance` −38,760, `interest_sum` 0 |
| **26 Feb 00:30** | **state** | LEDGER 3: `posted_balance` −38,760, `interest_sum` 0 |

### D3b. The same with 1,000 paid on 11 February that come back on the 25th

Run: `R = 15`, `D = 1`, `DAYS = 62`.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 200,000, cycle day 1, rate 3,650 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 100,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 100,000, part 0, `more` 0 | dropped |
| 5 Feb 10:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0 | dropped |
| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 80,000 | dropped |
| 11 Feb 10:10 | `PAYMENT` account 0, payment 1, 1,000 | dropped |
| 20 Feb 10:10 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000 | dropped |
| **20 Feb 11:00** | **state** | LEDGER 3: `posted_balance` −39,760, `interest_sum` 0 |
| 25 Feb 10:10 | `PAYMENT_RETURN` account 0, payment 1, 1,000 of 11 Feb 10:10 | dropped |
| **25 Feb 11:00** | **state** | LEDGER 3: `posted_balance` −38,760, `interest_sum` 329,920 |
