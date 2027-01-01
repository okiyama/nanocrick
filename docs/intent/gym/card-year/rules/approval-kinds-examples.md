# rules — Worked Examples of Estimates and Extending Requests

Specs: `approval-kinds-specs.md`. Design: `approval-kinds-design.md`. Every value follows from the requirement lines; no example adds a rule. The first letter of an example says what it is about:

| Examples | About |
|---|---|
| E1 to E19 | extensions that join |
| W1 to W38 | claims and reversals under the numbers of one purchase |
| R1 to R6 | reversals and parts together with extensions |
| D1 to D4 | the days of a term |
| N1 to N7 | the longest life of an estimate |
| Q1 to Q3 | the request limit |
| X1 to X5 | refusals, bounds and neighbouring versions |
| J1 to J3 | extensions beside stand-in and beside a virtual card |

**The run of every example**, unless its line "Run" says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 60`, `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `ESTIMATE_DAYS = 30`, `ESTIMATE_LIFE_DAYS = 90`. "Run" always names `R`.
- The slots of account 0 are AUTH 1, LEDGER 3 and, where `DAYS` is 60, STATEMENT 5 and 6 and for request numbers 0 to 3 APPROVAL 9 to 12. Where `DAYS` is 121 an account has four statements and its first APPROVAL slot is 13.
- `ACCOUNT_OPEN` for slot 1, limit 50,000, cycle day 28, stamped 23:00 on the day before the range. Account 1 is never opened.
- One TICK at each full hour, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before its own time and before the next. The run ends with the last TICK that a table names.
- Every request goes to issuer 1. The two legs of a request have the same time, amount and mark, and a leg without a mark is that of a final request.
- Every request of a run with `R` 10 or higher reads the chip, with `entry_mode` 1, `evidence` 1 and the correct `evidence_value`, has the `answer_ms` 0 and carries no number, unless J1 to J3 say otherwise. Every account has the `rate` 0, `F` and `D` are 4 in the versions that have them, and no record of versions 8 to 12 comes. The fields that those versions add are not stated.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. The second table of an example shows the table after the named TICK: an approval's slot first, then `posted_balance` and `confirmed_holds` of LEDGER slot 3 and `open_to_buy` of AUTH slot 1. `posted`, `hold` and `open_to_buy` are what is claimed, what is held and what is free. `legs` is the sum of 1 `AUTH_RECORD` received, 2 a part taken, 8 a final part taken, 16 a second final part taken, 32 a `REVERSAL` received, 64 an estimate or an extending request and 128 an extending request. `flags` is the sum of 1 `NO_APPROVAL`, 2 `OVER_CLEARED`, 4 `AFTER_END` and 8 `UNMATCHED`. `response` is 1 after an approved request and the number of the code after a declined one. `WORLD.recon_breaks` is 0 at the end of a run unless the example says otherwise. The minimum payments and late fees that these runs also bring do not touch the values shown.

**Stored seconds** are easy to check by hand: the day before the range counts as day 0, so 00:00 on the `n`-th of January is second `n × 86,400`, and 00:00 on 1 February is second `32 × 86,400 = 2,764,800`. A term of seven days is `7 × 86,400 = 604,800` and one of thirty `30 × 86,400 = 2,592,000`. A request of 1 Jan 09:30 is confirmed at 10:00, second `86,400 + 36,000 = 122,400`. By itself its hold ends at 9 Jan 00:00 when it is a final request and at 1 Feb 00:00 when it is an estimate.

## E1: an extension adds 10,000

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 20 Jan 10:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 22 Jan 13:00 | 9 | 75 | 40,000 | 38,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 38,000 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |

The step of 20 Jan 10:00 confirms the extending request and joins it: `30,000 + 10,000 = 40,000` are held on slot 9, and slot 10 is finished with 0. `legs` of an estimate is `1 + 64 = 65`, of an extending request `1 + 64 + 128 = 193`. `first_number` of slot 10 is 1, the number 0 plus one. `first_day` of slot 9 is 2: the step that first confirmed it, second 122,400, lies in the day that ends at `2 × 86,400 = 172,800`. The claim uses 38,000 and frees `40,000 − 38,000 = 2,000`, so `50,000 − 38,000 = 12,000` is open to buy.

## E2: an extension for 0 keeps the credit for the hotel

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0 | approved, emitted |
| 5 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 40,000 | declined, code 2 |
| 10 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 30,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |
| 5 Feb 10:00 | 11 | 1 | 40,000 | 0 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 3,146,400 | 0 | 30,000 | 20,000 |
| 10 Feb 13:00 | 9 | 75 | 30,000 | 30,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 30,000 | 0 | 3,589,200 | 30,000 | 0 | 20,000 |

Without the extension the hold would end on 1 Feb at 00:00. With it the term runs from 20 Jan 10:00. The purchase of 40,000 does not fit into `50,000 − 30,000 = 20,000` and is declined, and the claim of 10 Feb is in time.

## E3: an extension in the last window of the term

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 31 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 0, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Jan 23:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 2,764,800 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 14 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,764,800 | 0 | 30,000 | 20,000 |
| 1 Mar 00:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 2,764,800 | 0 | 30,000 | 20,000 |
| 2 Mar 00:00 | 13 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 5,356,800 | 0 | 0 | 50,000 |

The step of 1 Feb 00:00 would end the hold. It joins first, and the term starts again at second `32 × 86,400 = 2,764,800`. Thirty days are `30 × 86,400 = 2,592,000` seconds, so the new end is `2,764,800 + 2,592,000 = 5,356,800`, which is 2 Mar 00:00, day `5,356,800 = 62 × 86,400`. February has 29 days in 2028.

## E4: a part, an extension and the final part

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0 | approved, emitted |
| 10 Feb 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 16:00 | 9 | 67 | 30,000 | 12,000 | 0 | 0 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 20,000 |
| 20 Jan 10:00 | 9 | 67 | 30,000 | 12,000 | 0 | 0 | 2 | 1 `OPEN` | 18,000 | 12,000 | 0 | 1,764,000 | 12,000 | 18,000 | 20,000 |
| 10 Feb 13:00 | 9 | 75 | 30,000 | 30,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 30,000 | 0 | 3,589,200 | 30,000 | 0 | 20,000 |

The part leaves `30,000 − 12,000 = 18,000` held and the term as it was. The extension renews the term and adds nothing. The final part of 10 Feb is in time.

## E5: a declined extension changes nothing

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 20,001, extending number 0 | declined, code 2 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |

`50,000 − 30,000 = 20,000` are free and 20,001 are asked for. The first approval keeps its hold and its term, which ends as if nobody had asked. A declined estimate or extending request stands at 0, so slot 10 shows `request_amount` 0, and so does slot 9 once its term is over.

## E6: two extensions in one window, out of order, and one that names another

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:10 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,000, extending number 0 | approved, emitted |
| 20 Jan 09:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0 | approved, emitted |
| 21 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 2,000, extending number 2 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 35,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 35,000 | 0 | 0 | 1,764,000 | 0 | 35,000 | 15,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 35,000 | 15,000 |
| 20 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 35,000 | 15,000 |
| 21 Jan 10:00 | 9 | 65 | 37,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 37,000 | 0 | 0 | 1,850,400 | 0 | 37,000 | 13,000 |
| 21 Jan 10:00 | 12 | 193 | 0 | 0 | 0 | 3 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,850,400 | 0 | 37,000 | 13,000 |

Both join in one step, `30,000 + 5,000 + 0 = 35,000`. The third names request number 2, which itself names number 0, so it belongs to the same purchase: `35,000 + 2,000 = 37,000`. Its `first_number` keeps the number it was sent with, `2 + 1 = 3`.

## E7: the same extension twice

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 25 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 25 Jan 10:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 25 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 19 Feb 00:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 20 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 4,406,400 | 0 | 0 | 50,000 |

The request number is decided and its slot is filled, so the copies change nothing: nothing is added twice, and the term does not start on 25 Jan. It started at second `20 × 86,400 + 36,000 = 1,764,000` and is over at `1,764,000 + 2,592,000 = 4,356,000`, which is 19 Feb 10:00. The next step that closes a day is that of 20 Feb 00:00.

## E8: an extension for 0 on an account over its limit

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 25,000 | dropped |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 0, extending number 0 | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 20,000 | declined, code 2 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 10 | 11 | 10,000 | 25,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 25,000 | 2 | 306,000 | 25,000 | 30,000 | −5,000 |
| 20 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 1,764,000 | 25,000 | 30,000 | −5,000 |
| 2 Feb 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 1,764,000 | 25,000 | 30,000 | −5,000 |
| 2 Feb 10:00 | 12 | 1 | 20,000 | 0 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 2,887,200 | 25,000 | 30,000 | −5,000 |

A shop claims 25,000 on an approval of 10,000, so `50,000 − 25,000 − 30,000 = −5,000` is open to buy. An extension for 0 asks for no credit and is approved all the same. Were it declined, the 30,000 would be free on 1 Feb, the purchase of 20,000 would be approved, and with the hotel's claim `25,000 + 20,000 + 30,000 = 75,000` would be owed under a limit of 50,000. As it is, 55,000 will be: `25,000 + 30,000 = 55,000`.

## E9: an extension for exactly what is free, and one for 0 when nothing is

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 20,000, extending number 0 | approved, emitted |
| 25 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 0, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 50,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 50,000 | 0 | 0 | 1,764,000 | 0 | 50,000 | 0 |
| 25 Jan 10:00 | 9 | 65 | 50,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 50,000 | 0 | 0 | 2,196,000 | 0 | 50,000 | 0 |

20,000 fit into 20,000. After that `50,000 − 50,000 = 0` is free, and 0 fits into 0.

## E10: a final request is raised

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 40,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 10:00 | 9 | 1 | 40,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 3 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 295,200 | 0 | 40,000 | 10,000 |
| 5 Jan 13:00 | 9 | 11 | 40,000 | 40,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 40,000 | 0 | 478,800 | 40,000 | 0 | 10,000 |

The amount joins, `30,000 + 10,000 = 40,000`, and the claim is covered. The start of the term stays at second 122,400, because only an estimate is extended in time. `legs` of a final request has neither bit 6 nor bit 7, and its `first_day` stays 0.

## E11: a final request is not extended in time

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 0, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 10:00 | 9 | 1 | 40,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 5 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 468,000 | 0 | 40,000 | 10,000 |
| 9 Jan 00:00 | 9 | 1 | 40,000 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 50,000 |

The extension for 0 finds an open approval and has nothing to do there, so it is finished with `UNMATCHED`, 8. The hold ends with the seven days that started on 1 Jan, `122,400 + 604,800 = 727,200`, at the step of 9 Jan 00:00.

## E12: a final request is raised in the step that ends it

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 8 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 10 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 40,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 9 Jan 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 10,000 | 40,000 |
| 9 Jan 00:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 777,600 | 0 | 10,000 | 40,000 |
| 10 Jan 13:00 | 9 | 75 | 10,000 | 40,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 40,000 | 2 | 910,800 | 40,000 | 0 | 10,000 |
| 10 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 910,800 | 40,000 | 0 | 10,000 |

Joined, the 10,000 would be released in the step that confirms them. The extension stands by itself instead. The first approval ends while a request of its purchase is open, so it counts as an estimate from then on: bit 6 is set, `1 + 64 = 65`, and it stands at 0. The claim takes the 10,000 that slot 10 holds and is above them by `40,000 − 10,000 = 30,000`: `OVER_CLEARED`, 2. It is not late, because slot 10 was open.

## E13: the greatest amount of a purchase

Run: `R = 13`, limit 99,999,999.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:10 | `PAYMENT`: number 0, 50,000,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 99,999,998, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 1, extending number 0 | approved, emitted |
| 21 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 1, extending number 0 | approved, emitted |
| 22 Jan 12:20 | `REVERSAL`: slot 9, 99,999,999 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 9 | 65 | 99,999,998 | 0 | 0 | 0 | 0 | 1 `OPEN` | 99,999,998 | 0 | 0 | 122,400 | −50,000,000 | 99,999,998 | 50,000,001 |
| 20 Jan 10:00 | 9 | 65 | 99,999,999 | 0 | 0 | 0 | 2 | 1 `OPEN` | 99,999,999 | 0 | 0 | 1,764,000 | −50,000,000 | 99,999,999 | 50,000,000 |
| 21 Jan 10:00 | 9 | 65 | 99,999,999 | 0 | 0 | 0 | 2 | 1 `OPEN` | 99,999,999 | 0 | 0 | 1,764,000 | −50,000,000 | 100,000,000 | 49,999,999 |
| 21 Jan 10:00 | 11 | 193 | 1 | 0 | 0 | 1 | 0 | 1 `OPEN` | 1 | 0 | 0 | 1,850,400 | −50,000,000 | 100,000,000 | 49,999,999 |
| 22 Jan 13:00 | 9 | 97 | 99,999,999 | 0 | 99,999,999 | 0 | 2 | 5 `REVERSED` | 0 | 0 | 0 | 1,947,600 | −50,000,000 | 1 | 149,999,998 |
| 22 Jan 13:00 | 11 | 193 | 1 | 0 | 0 | 1 | 0 | 1 `OPEN` | 1 | 0 | 0 | 1,850,400 | −50,000,000 | 1 | 149,999,998 |

A payment leaves the account with credit to spare: `99,999,999 + 50,000,000 − 99,999,998 = 50,000,001`. The first extension brings the approval to `99,999,998 + 1 = 99,999,999`, the most that one reversal can name. The second does not fit any more and stands by itself; the first approval is not renewed by it. The reversal of the whole amount ends the one hold and leaves the other. `legs` is `65 + 32 = 97`.

## E14: the two legs disagree, and a second record

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 30,000 | approved, emitted |
| 1 Jan 09:30 | `AUTH_RECORD`: slot 9, 30,000, estimate | dropped |
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 10, 10,000, extending number 0 | approved, emitted |
| 20 Jan 09:30 | `AUTH_RECORD`: slot 10, 10,000 | dropped |
| 20 Jan 09:50 | `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 20 Jan 10:00 | 10 | 1 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 28 Jan 00:00 | 10 | 1 | 10,000 | 0 | 0 | 1 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,419,200 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |

The first accepted `AUTH_RECORD` says what the request is. Slot 9 is an estimate and holds for 30 days. Slot 10 is final, holds for seven and joins nothing. The second record of slot 10 is a repeat; it leaves the number `0 + 1 = 1` in bytes 44 to 45, and no rule reads it, because bit 7 of `legs` is clear.

## E15: an extension from another merchant

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 8 set to 5: slot 10, 10,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |

Payload byte 8 is the lowest byte of `merchant`. The number decides and the merchant is not compared.

## E16: a second record that names another purchase

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 10,000, extending number 0 | approved, emitted |
| 20 Jan 09:40 | `AUTH_RECORD`: slot 11, 10,000, extending number 1 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 45,000 | 5,000 |
| 20 Jan 10:00 | 10 | 65 | 5,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 208,800 | 0 | 45,000 | 5,000 |
| 20 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 45,000 | 5,000 |

The first record that names a first approval decides. `first_number` of slot 11 stays `0 + 1 = 1`, and the 10,000 join slot 9. Slot 10 is another purchase and keeps its 5,000.

## E17: one cent for a final request

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000 | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 1, extending number 0 | approved, emitted |
| 20 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 10,001 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 10:00 | 9 | 1 | 10,001 | 0 | 0 | 0 | 0 | 1 `OPEN` | 10,001 | 0 | 0 | 122,400 | 0 | 10,001 | 39,999 |
| 3 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 295,200 | 0 | 10,001 | 39,999 |
| 9 Jan 00:00 | 9 | 1 | 10,001 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 50,000 |
| 20 Jan 13:00 | 9 | 11 | 10,001 | 10,001 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,001 | 4 | 1,774,800 | 10,001 | 0 | 39,999 |

The cent joins, `10,000 + 1 = 10,001`, and the hold ends after the seven days of the final request. The claim is late, `AFTER_END`, 4. If the extension stood by itself, the purchase would have an open request until 2 February, and the claim would not be late.

## E18: an added amount in the last window of the term

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 31 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, extending number 0 | approved, emitted |
| 10 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 35,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Jan 23:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 35,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 35,000 | 0 | 0 | 2,764,800 | 0 | 35,000 | 15,000 |
| 1 Feb 00:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,764,800 | 0 | 35,000 | 15,000 |
| 10 Feb 13:00 | 9 | 75 | 35,000 | 35,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 35,000 | 0 | 3,589,200 | 35,000 | 0 | 15,000 |

As in E3 the extension comes in the last window, here with an amount. The step of 1 Feb 00:00 joins before it looks for the end, so `30,000 + 5,000 = 35,000` stay held and the claim of 10 Feb is covered.

## E19: the greatest amount in one extension

Run: `R = 13`, limit 99,999,999.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:10 | `PAYMENT`: number 0, 50,000,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 50,000,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 49,999,999, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 9 | 65 | 50,000,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 50,000,000 | 0 | 0 | 122,400 | −50,000,000 | 50,000,000 | 99,999,999 |
| 20 Jan 10:00 | 9 | 65 | 99,999,999 | 0 | 0 | 0 | 2 | 1 `OPEN` | 99,999,999 | 0 | 0 | 1,764,000 | −50,000,000 | 99,999,999 | 50,000,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | −50,000,000 | 99,999,999 | 50,000,000 |
| 1 Feb 00:00 | 9 | 65 | 99,999,999 | 0 | 0 | 0 | 2 | 1 `OPEN` | 99,999,999 | 0 | 0 | 1,764,000 | −50,000,000 | 99,999,999 | 50,000,000 |
| 20 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 4,406,400 | −50,000,000 | 0 | 149,999,999 |

`50,000,000 + 49,999,999 = 99,999,999` is the most that one reversal can name, and it fits. The whole amount has the new term. If it did not fit, the first 50,000,000 would be free on 1 February.

## W1: the full amount after the end, claimed under the first number

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 2 Feb 10:00 | 10 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,887,200 | 0 | 40,000 | 10,000 |
| 3 Feb 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |

The merchant does what the network asks. Its first approval has ended and stands at 0. The new one stands by itself with 40,000. The claim comes under the first number, where nothing is approved, so 38,000 of what slot 10 is approved for move to slot 9. The part was final, so the purchase is closed and the other `40,000 − 38,000 = 2,000` are free as well. No flag is set. If the numbers knew nothing of each other, `50,000 − 38,000 − 40,000 = −28,000` would be open to buy until 4 Mar.

## W2: only the added amount after the end

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 2,887,200 | 0 | 10,000 | 40,000 |
| 3 Feb 13:00 | 9 | 75 | 10,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 2 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |

The merchant should have asked for the full amount. 10,000 cover part of the claim, which is above them by `38,000 − 10,000 = 28,000`. It is over, and it is not late: an approval of the purchase was open, one day old.

## W3: the full amount after the end, claimed in parts

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 5 Feb 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 28,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Feb 13:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,984,400 | 10,000 | 30,000 | 10,000 |
| 3 Feb 13:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,887,200 | 10,000 | 30,000 | 10,000 |
| 5 Feb 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 3,157,200 | 38,000 | 0 | 12,000 |
| 5 Feb 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 3,157,200 | 38,000 | 0 | 12,000 |

The first part takes 10,000 out of the hold of slot 10 and leaves `40,000 − 10,000 = 30,000`. The term of slot 10 does not move. The final part takes 28,000 more and closes the purchase.

## W4: the full amount after the end, claimed under the new number

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Feb 13:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 38,000 | 0 | 12,000 |
| 3 Feb 13:00 | 10 | 203 | 40,000 | 38,000 | 0 | 1 | 0 | 2 `CLEARED` | 0 | 38,000 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |

An ordinary claim: slot 10 pays for itself, and `193 + 2 + 8 = 203`. Slot 9 has ended and is not touched.

## W5: an extension before the record of its first approval

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 20 Jan 12:30 | `AUTH_RECORD`: slot 9, 30,000, estimate | dropped |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 11:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 1,767,600 | 0 | 10,000 | 40,000 |
| 20 Jan 13:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 21 | 1 `OPEN` | 40,000 | 0 | 0 | 1,774,800 | 0 | 40,000 | 10,000 |
| 20 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,774,800 | 0 | 40,000 | 10,000 |
| 22 Jan 13:00 | 9 | 75 | 40,000 | 38,000 | 0 | 0 | 21 | 2 `CLEARED` | 0 | 38,000 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |

`WORLD.recon_breaks` is 1 at the end.

Until slot 9 has its record nothing is open there, and slot 10 holds 10,000 by itself. The step that confirms slot 9 joins them. `first_day` is 21, the day of 20 Jan. The window that ends at 10:00 has an approved request without a record.

## W6: the full amount asked for twice

Run: `R = 13`, limit 100,000.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 2 Feb 14:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 10 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,887,200 | 0 | 40,000 | 60,000 |
| 2 Feb 15:00 | 10 | 193 | 80,000 | 0 | 0 | 1 | 34 | 1 `OPEN` | 80,000 | 0 | 0 | 2,905,200 | 0 | 80,000 | 20,000 |
| 2 Feb 15:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,905,200 | 0 | 80,000 | 20,000 |
| 3 Feb 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 2,984,400 | 38,000 | 0 | 62,000 |
| 3 Feb 13:00 | 10 | 193 | 42,000 | 0 | 0 | 1 | 34 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 38,000 | 0 | 62,000 |

A request with a new number is a new request, and nothing says that it repeats the other. Slot 10 is the open approval of the purchase, so slot 11 joins it: `40,000 + 40,000 = 80,000`. Both were approved, and both are held until the claim closes the purchase and frees `80,000 − 38,000 = 42,000`.

## W7: the same with a limit that allows one

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 2 Feb 14:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 40,000, extending number 0 | declined, code 2 |
| 3 Feb 09:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | dropped |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 15:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 2,905,200 | 0 | 40,000 | 10,000 |
| 3 Feb 10:00 | 10 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,887,200 | 0 | 40,000 | 10,000 |
| 3 Feb 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |

10,000 are free and the second request is declined. The copy of the first one is a repeat and changes nothing.

## W8: the claim overtakes the record of the extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |
| 3 Feb 14:20 | `AUTH_RECORD`: slot 10, 40,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Feb 13:00 | 9 | 75 | 0 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 6 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 15:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 6 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 15:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 2,991,600 | 38,000 | 0 | 12,000 |

`WORLD.recon_breaks` is 1 at the end.

When the claim is posted no approval of the purchase is open, so it is late and over: `4 + 2 = 6`. The record comes two hours later. Its request is for the full amount, 38,000 of which are claimed already, and the purchase is closed: nothing is held. No flag is ever cleared, so slot 9 keeps a mark that the network would not give.

## W9: the same with a part that is not final

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 3 Feb 14:20 | `AUTH_RECORD`: slot 10, 40,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Feb 13:00 | 9 | 67 | 0 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 6 | 2,984,400 | 10,000 | 0 | 40,000 |
| 3 Feb 15:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 6 | 2,984,400 | 10,000 | 30,000 | 10,000 |
| 3 Feb 15:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,991,600 | 10,000 | 30,000 | 10,000 |

`WORLD.recon_breaks` is 1 at the end.

The purchase is open. Of the full amount, 10,000 are claimed already and `40,000 − 10,000 = 30,000` are held.

## W10: an extension after a final part

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 21 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 30,000 | dropped |
| 22 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 21 Jan 13:00 | 9 | 75 | 30,000 | 30,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,861,200 | 30,000 | 0 | 20,000 |
| 22 Jan 10:00 | 9 | 75 | 30,000 | 30,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 1,861,200 | 30,000 | 0 | 20,000 |
| 22 Jan 10:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 1,936,800 | 30,000 | 0 | 20,000 |

The merchant has said that no claim follows. The extension was approved, holds nothing and is marked `UNMATCHED`.

## W11: a cancellation under the first number

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `REVERSAL`: slot 9, 40,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Feb 13:00 | 9 | 97 | 40,000 | 0 | 40,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 3 Feb 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 0 | 0 | 50,000 |

The reversal names 40,000 under a number that stands at 0. It takes them from slot 10. Nothing changes in the state of slot 9, so its `settled_s` stays.

## W12: a cancellation overtakes the record of the extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 10, 10,000, extending number 0 | approved, emitted |
| 20 Jan 10:20 | `REVERSAL`: slot 9, 40,000 | dropped |
| 20 Jan 12:20 | `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 11:00 | 9 | 97 | 30,000 | 0 | 40,000 | 0 | 0 | 5 `REVERSED` | 0 | 0 | 0 | 1,767,600 | 0 | 0 | 50,000 |
| 20 Jan 13:00 | 9 | 97 | 40,000 | 0 | 40,000 | 0 | 0 | 5 `REVERSED` | 0 | 0 | 0 | 1,767,600 | 0 | 0 | 50,000 |
| 20 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 1,774,800 | 0 | 0 | 50,000 |

`WORLD.recon_breaks` is 1 at the end.

The reversal names `40,000 − 30,000 = 10,000` more than slot 9 was approved for. The slot keeps the total, and the 10,000 that arrive later are used up by it.

## W13: joined, and claimed under the number of the extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 1,764,000 | 0 | 40,000 | 10,000 |
| 22 Jan 13:00 | 9 | 65 | 2,000 | 0 | 0 | 0 | 2 | 6 `SERVED` | 0 | 0 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |
| 22 Jan 13:00 | 10 | 203 | 38,000 | 38,000 | 0 | 1 | 0 | 6 `SERVED` | 0 | 38,000 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |

The whole hold is on slot 9 and the claim on slot 10. 38,000 move, the purchase is closed, and slot 9 ends as `SERVED`: its hold ended because of a claim under another number. The claim is not late, because slot 9 was open.

## W14: the first request was declined

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 60,000, estimate | declined, code 2 |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 10:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 2 Jan 10:00 | 10 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 208,800 | 0 | 40,000 | 10,000 |
| 3 Jan 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 38,000 | 1 | 306,000 | 38,000 | 0 | 12,000 |
| 3 Jan 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 306,000 | 38,000 | 0 | 12,000 |

A declined estimate stands at 0. The claim under its number carries `NO_APPROVAL`, 1, as every claim on a declined request does, and takes what the extension holds.

## W15: a final first request was declined

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 60,000 | declined, code 2 |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 9 | 1 | 60,000 | 0 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 122,400 | 0 | 0 | 50,000 |
| 2 Jan 10:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 3 Jan 13:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 3 `DECLINED` | 0 | 10,000 | 1 | 306,000 | 10,000 | 30,000 | 10,000 |
| 3 Jan 13:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 208,800 | 10,000 | 30,000 | 10,000 |

A final request that was declined keeps the amount that was asked for, 60,000, until an extension stands for its purchase. From then on it counts as an estimate and stands at 0, so its claim is taken from slot 10.

## W16: the full amount after the end, never claimed

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 40,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 14 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,887,200 | 0 | 40,000 | 10,000 |
| 3 Mar 23:00 | 14 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,887,200 | 0 | 40,000 | 10,000 |
| 4 Mar 00:00 | 14 | 193 | 0 | 0 | 0 | 1 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 5,529,600 | 0 | 0 | 50,000 |

The extension has a term of 30 days of its own: from second `33 × 86,400 + 36,000 = 2,887,200` to `2,887,200 + 2,592,000 = 5,479,200`, which is 3 Mar 10:00. The step of 4 Mar 00:00 ends it.

## W17: an extension for 0 after the end

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 2 Feb 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 2,887,200 | 0 | 0 | 50,000 |

Nothing is open that could be extended, and 0 holds nothing. The merchant was told "approved"; the slot says `UNMATCHED`.

## W18: a part in time, then the end, then the full amount

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 28,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Feb 00:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,764,800 | 10,000 | 0 | 40,000 |
| 2 Feb 10:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,764,800 | 10,000 | 30,000 | 10,000 |
| 2 Feb 10:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,887,200 | 10,000 | 30,000 | 10,000 |
| 3 Feb 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |
| 3 Feb 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 38,000 | 0 | 12,000 |

When the term ends, slot 9 stands at what was claimed under it, 10,000. The full amount of the purchase is 40,000, and 10,000 of it are posted already, so `40,000 − 10,000 = 30,000` are held. Holding 40,000 beside the 10,000 would tie up `10,000 + 40,000 = 50,000` for a purchase of 40,000.

## W19: an approval used up by parts, then an addition

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 30,000 | dropped |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 8,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 9 | 67 | 30,000 | 30,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 478,800 | 30,000 | 0 | 20,000 |
| 20 Jan 10:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 1,764,000 | 30,000 | 10,000 | 10,000 |
| 22 Jan 13:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 38,000 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |
| 22 Jan 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |

Nothing has expired here, so the 10,000 are an addition and are held whole. The part that follows is above the first approval by `38,000 − 30,000 = 8,000`, which come from slot 10. It carries no `AFTER_END`, although slot 9 had ended, because slot 10 was open.

## W20: the extension of an extension

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 40,000, extending number 0 | approved, emitted |
| 20 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 15, 0, extending number 0 | approved, emitted |
| 20 Mar 12:20 | `CLEARING`, `part` 0, `more` 0: slot 13, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Feb 10:00 | 14 | 193 | 40,000 | 0 | 0 | 1 | 34 | 1 `OPEN` | 40,000 | 0 | 0 | 4,442,400 | 0 | 40,000 | 10,000 |
| 20 Feb 10:00 | 15 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 4,442,400 | 0 | 40,000 | 10,000 |
| 4 Mar 00:00 | 14 | 193 | 40,000 | 0 | 0 | 1 | 34 | 1 `OPEN` | 40,000 | 0 | 0 | 4,442,400 | 0 | 40,000 | 10,000 |
| 20 Mar 13:00 | 13 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 6,958,800 | 38,000 | 0 | 12,000 |
| 20 Mar 13:00 | 14 | 193 | 2,000 | 0 | 0 | 1 | 34 | 6 `SERVED` | 0 | 0 | 0 | 6,958,800 | 38,000 | 0 | 12,000 |

The request of 20 Feb names the first number, which has ended. The open approval of the purchase is slot 14, and that is what it extends. `first_day` of slot 14 is 34, the day of 2 Feb. The claim of 20 Mar is in time.

## W21: reversed to nothing, then extended

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 5 Jan 12:20 | `REVERSAL`: slot 9, 30,000 | dropped |
| 6 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0 | approved, emitted |
| 7 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 40,000, extending number 0 | approved, emitted |
| 9 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 9 | 97 | 30,000 | 0 | 30,000 | 0 | 0 | 5 `REVERSED` | 0 | 0 | 0 | 478,800 | 0 | 0 | 50,000 |
| 6 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 554,400 | 0 | 0 | 50,000 |
| 7 Jan 10:00 | 11 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 640,800 | 0 | 40,000 | 10,000 |
| 9 Jan 13:00 | 9 | 107 | 68,000 | 38,000 | 30,000 | 0 | 0 | 5 `REVERSED` | 0 | 38,000 | 0 | 824,400 | 38,000 | 0 | 12,000 |
| 9 Jan 13:00 | 11 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 824,400 | 38,000 | 0 | 12,000 |

The extension for 0 finds nothing open. The one for 40,000 stands by itself. The claim comes under the reversed number and takes 38,000 from slot 11: slot 9 stands at `68,000 − 30,000 = 38,000`, what is posted. Its state stays `REVERSED`, and `legs` is `65 + 2 + 8 + 32 = 107`.

## W22: a claim under the extension's number before its record

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 10, 10,000, extending number 0 | approved, emitted |
| 21 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 38,000 | dropped |
| 23 Jan 12:20 | `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 21 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 38,000 | 30,000 | −18,000 |
| 21 Jan 13:00 | 10 | 10 | 0 | 38,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 38,000 | 1 | 1,861,200 | 38,000 | 30,000 | −18,000 |
| 23 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,034,000 | 38,000 | 0 | 12,000 |
| 23 Jan 13:00 | 10 | 203 | 10,000 | 38,000 | 0 | 1 | 0 | 2 `CLEARED` | 0 | 38,000 | 1 | 1,861,200 | 38,000 | 0 | 12,000 |

`WORLD.recon_breaks` is 1 at the end.

Until 23 Jan nothing in the table says that slot 10 belongs to slot 9. The claim is posted beside the hold, and `50,000 − 38,000 − 30,000 = −18,000` is open to buy. The step that receives the record finds a claim without an approval in the purchase and closes it. If the record never came, the hold would end on 1 Feb with its own term.

## W23: a part under a first number without a record

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 21 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 23 Jan 12:20 | `AUTH_RECORD`: slot 9, 30,000, estimate | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 11:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 1,767,600 | 0 | 10,000 | 40,000 |
| 21 Jan 13:00 | 9 | 2 | 0 | 10,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 10,000 | 1 | 1,861,200 | 10,000 | 0 | 40,000 |
| 21 Jan 13:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,861,200 | 10,000 | 0 | 40,000 |
| 23 Jan 13:00 | 9 | 67 | 30,000 | 10,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 10,000 | 1 | 1,861,200 | 10,000 | 0 | 40,000 |

`WORLD.recon_breaks` is 1 at the end.

A claim on a number without a record ends that approval, also when it is not final. It closes the purchase as well, because the record that comes later writes `request_amount` anew and no account could be kept there.

## W24: an extension and the final part in one window

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 22 Jan 12:10 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:40 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 22 Jan 13:00 | 9 | 75 | 40,000 | 38,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 38,000 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |
| 22 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,947,600 | 38,000 | 0 | 12,000 |

The step joins before it posts, so the claim finds 40,000. `UNMATCHED` stays clear, because the extension joined.

## W25: parts under two numbers in one window

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 22 Jan 12:40 | `CLEARING`, `part` 0, `more` 1: slot 10, 5,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 22 Jan 13:00 | 9 | 67 | 35,000 | 10,000 | 0 | 0 | 2 | 1 `OPEN` | 25,000 | 10,000 | 0 | 1,764,000 | 15,000 | 25,000 | 10,000 |
| 22 Jan 13:00 | 10 | 195 | 5,000 | 5,000 | 0 | 1 | 0 | 6 `SERVED` | 0 | 5,000 | 0 | 1,947,600 | 15,000 | 25,000 | 10,000 |

5,000 move from slot 9 to slot 10, and `40,000 − 5,000 = 35,000` stay there, of which 10,000 are claimed: `35,000 − 10,000 = 25,000` are held. In all `10,000 + 5,000 + 25,000 = 40,000`, what was approved.

## W26: a claim above the whole purchase, and one after it

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 42,000 | dropped |
| 24 Jan 12:20 | `CLEARING`, `part` 1, `more` 1: slot 10, 1,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 22 Jan 13:00 | 9 | 65 | 0 | 0 | 0 | 0 | 2 | 6 `SERVED` | 0 | 0 | 0 | 1,947,600 | 42,000 | 0 | 8,000 |
| 22 Jan 13:00 | 10 | 203 | 40,000 | 42,000 | 0 | 1 | 0 | 6 `SERVED` | 0 | 42,000 | 2 | 1,947,600 | 42,000 | 0 | 8,000 |
| 24 Jan 13:00 | 10 | 203 | 40,000 | 43,000 | 0 | 1 | 0 | 6 `SERVED` | 0 | 43,000 | 6 | 2,120,400 | 43,000 | 0 | 7,000 |

All 40,000 move, and the claim is above them by `42,000 − 40,000 = 2,000`: `OVER_CLEARED`. The part of 24 Jan finds the purchase closed and is late as well, `2 + 4 = 6`.

## W27: a claim under a declined extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 25,000, extending number 0 | declined, code 2 |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 10, 10,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 22 Jan 13:00 | 9 | 65 | 20,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 20,000 | 0 | 0 | 122,400 | 10,000 | 20,000 | 20,000 |
| 22 Jan 13:00 | 10 | 195 | 10,000 | 10,000 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 10,000 | 1 | 1,947,600 | 10,000 | 20,000 | 20,000 |

The claim belongs to the purchase whatever became of the request it names. It takes 10,000 from slot 9, and `30,000 − 10,000 = 20,000` stay held.

## W28: two rooms

Run: `R = 13`, limit 100,000.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 20,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,000, extending number 1 | approved, emitted |
| 22 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 25,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 55,000 | 45,000 |
| 20 Jan 10:00 | 10 | 65 | 25,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 25,000 | 0 | 0 | 1,764,000 | 0 | 55,000 | 45,000 |
| 20 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 2 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 55,000 | 45,000 |
| 22 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 25,000 | 30,000 | 45,000 |
| 22 Jan 13:00 | 10 | 75 | 25,000 | 25,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 25,000 | 0 | 1,947,600 | 25,000 | 30,000 | 45,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 25,000 | 0 | 75,000 |

Two estimates of one hotel are two purchases. The extension names number 1, so slot 9 is neither raised nor renewed, and the final claim for the second room leaves the hold for the first.

## W29: the record of the first request comes after the purchase was claimed

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 20 Jan 09:30 | `AUTH_DECIDE`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 10:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 21 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 10, 38,000 | dropped |
| 23 Jan 12:20 | `AUTH_RECORD`: slot 9, 30,000, estimate | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 21 Jan 13:00 | 10 | 203 | 10,000 | 38,000 | 0 | 1 | 0 | 2 `CLEARED` | 0 | 38,000 | 2 | 1,861,200 | 38,000 | 0 | 12,000 |
| 23 Jan 13:00 | 9 | 65 | 2,000 | 0 | 0 | 0 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,034,000 | 38,000 | 0 | 12,000 |
| 23 Jan 13:00 | 10 | 203 | 38,000 | 38,000 | 0 | 1 | 0 | 2 `CLEARED` | 0 | 38,000 | 2 | 1,861,200 | 38,000 | 0 | 12,000 |

`WORLD.recon_breaks` is 1 at the end.

The step of 23 Jan confirms slot 9 and finds its purchase closed. `38,000 − 10,000 = 28,000` move to slot 10, and nothing is held. In version 7 the 30,000 would stay held beside the claim until 23 Feb.

## W30: a final first request used up under the number of its extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 10, 40,000 | dropped |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 10:00 | 9 | 1 | 40,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 3 Jan 13:00 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 6 `SERVED` | 0 | 0 | 0 | 306,000 | 40,000 | 0 | 10,000 |
| 3 Jan 13:00 | 10 | 195 | 40,000 | 40,000 | 0 | 1 | 0 | 6 `SERVED` | 0 | 40,000 | 0 | 306,000 | 40,000 | 0 | 10,000 |
| 5 Jan 10:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 6 `SERVED` | 0 | 0 | 0 | 306,000 | 40,000 | 5,000 | 5,000 |
| 5 Jan 10:00 | 11 | 193 | 5,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 468,000 | 40,000 | 5,000 | 5,000 |

The claim stands under slot 10 and uses all 40,000 of slot 9, which ends as `SERVED`. It was not final, so the purchase stays open, and the next extension stands by itself with 5,000. From that step on the first approval, which has ended, counts as an estimate: `legs` goes from 1 to `1 + 64 = 65`.

## W31: the full amount after the end and its claim in one window

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 2 Feb 09:45 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 9 | 75 | 38,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 2,887,200 | 38,000 | 0 | 12,000 |
| 2 Feb 10:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 2,887,200 | 38,000 | 0 | 12,000 |

As W1, but the claim comes before the next step. The step confirms slot 10, posts the claim, moves 38,000 of what slot 10 is approved for to slot 9 and closes the purchase. The claim is covered and in time and has no flag. Slot 10 is marked `UNMATCHED`, because no hold ever stood for it at the end of a step. The mark says that nothing was held. It does not say that the request was of no use.

## W32: taken back after the end, then asked for anew

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 1 Feb 09:30 | `REVERSAL`: slot 9, 30,000 | dropped |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 30,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 30,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Feb 10:00 | 9 | 97 | 0 | 0 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 2 Feb 10:00 | 9 | 97 | 30,000 | 0 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 30,000 | 20,000 |
| 2 Feb 10:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,887,200 | 0 | 30,000 | 20,000 |
| 3 Feb 13:00 | 9 | 107 | 60,000 | 30,000 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 30,000 | 0 | 2,984,400 | 30,000 | 0 | 20,000 |
| 3 Feb 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 30,000 | 0 | 20,000 |

The reversal comes ten hours after the hold ended and has nothing to release. When the merchant asks for the full amount anew, slot 9 takes its own reversal into `request_amount`, 30,000, and slot 10 keeps its hold whole. The claim is then covered: slot 9 stands at `60,000 − 30,000 = 30,000`. Were the reversal taken from slot 10, the merchant would have been told "approved" with nothing held, and its claim would be marked late and above the approval.

## W33: the same with a final request

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 10 Jan 09:30 | `REVERSAL`: slot 9, 30,000 | dropped |
| 11 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 30,000, extending number 0 | approved, emitted |
| 12 Jan 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 30,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 10 Jan 10:00 | 9 | 33 | 30,000 | 0 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 50,000 |
| 11 Jan 10:00 | 9 | 97 | 30,000 | 0 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 30,000 | 20,000 |
| 11 Jan 10:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 986,400 | 0 | 30,000 | 20,000 |
| 12 Jan 13:00 | 9 | 107 | 60,000 | 30,000 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 30,000 | 0 | 1,083,600 | 30,000 | 0 | 20,000 |
| 12 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,083,600 | 30,000 | 0 | 20,000 |

Slot 9 counts as an estimate from 11 January on, `1 + 32 + 64 = 97`, and stands at `30,000 − 30,000 = 0`. The rest is as in W32.

## W34: taken back and asked for anew in one window

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Feb 09:10 | `REVERSAL`: slot 9, 30,000 | dropped |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 30,000, extending number 0 | approved, emitted |
| 3 Feb 12:20 | `REVERSAL`: slot 9, 60,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 9 | 97 | 30,000 | 0 | 30,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 30,000 | 20,000 |
| 2 Feb 10:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,887,200 | 0 | 30,000 | 20,000 |
| 3 Feb 13:00 | 9 | 97 | 60,000 | 0 | 60,000 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 3 Feb 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 2,984,400 | 0 | 0 | 50,000 |

The table does not say which of the two records of 2 February came first, so the reversal is read as one of the old approval. To cancel the new one the merchant names the total of both, `30,000 + 30,000 = 60,000`, or sends 30,000 under slot 10.

## W35: a request beside the full amount

Run: `R = 13`, limit 99,999,999.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:10 | `PAYMENT`: number 0, 50,000,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 2 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 99,999,999, extending number 0 | approved, emitted |
| 3 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 40,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Feb 00:00 | 9 | 67 | 10,000 | 10,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,764,800 | −49,990,000 | 0 | 149,989,999 |
| 2 Feb 10:00 | 10 | 193 | 99,989,999 | 0 | 0 | 1 | 0 | 1 `OPEN` | 99,989,999 | 0 | 0 | 2,887,200 | −49,990,000 | 99,989,999 | 50,000,000 |
| 3 Feb 10:00 | 10 | 193 | 99,989,999 | 0 | 0 | 1 | 0 | 1 `OPEN` | 99,989,999 | 0 | 0 | 2,887,200 | −49,990,000 | 100,029,999 | 49,960,000 |
| 3 Feb 10:00 | 11 | 193 | 40,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 40,000 | 0 | 0 | 2,973,600 | −49,990,000 | 100,029,999 | 49,960,000 |

The first request after the end is for the full amount, so what was claimed is taken out of it: `99,999,999 − 10,000 = 99,989,999`. The second is not, because a request of the purchase was open before the step. It does not fit, `99,989,999 + 40,000 = 100,029,999`, and stands by itself with all of its 40,000.

## W36: a first approval ends in the step in which its extension begins to stand

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 8 Jan 23:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 30,000 | dropped |
| 8 Jan 23:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, extending number 0 | approved, emitted |
| 10 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 5,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 Jan 23:00 | 9 | 1 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 9 Jan 00:00 | 9 | 3 | 30,000 | 30,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 777,600 | 30,000 | 5,000 | 15,000 |
| 9 Jan 00:00 | 10 | 193 | 5,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 777,600 | 30,000 | 5,000 | 15,000 |
| 9 Jan 01:00 | 9 | 67 | 30,000 | 30,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 30,000 | 0 | 777,600 | 30,000 | 5,000 | 15,000 |
| 10 Jan 13:00 | 9 | 75 | 35,000 | 35,000 | 0 | 0 | 0 | 2 `CLEARED` | 0 | 35,000 | 0 | 910,800 | 35,000 | 0 | 15,000 |
| 10 Jan 13:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 910,800 | 35,000 | 0 | 15,000 |

The seven days of slot 9 are over at 9 Jan 00:00, so it bears no join in that step and slot 10 stands by itself. *Convert* finds slot 9 still open and passes over it. Then the claim is posted and slot 9 ends as `CLEARED`. Only the next step finds a first approval that has ended beside an extension that stands, and it sets bit 6: `legs` goes from 3 to `3 + 64 = 67`, without any record of the account in its window. The final claim takes 5,000 from slot 10, `30,000 + 5,000 = 35,000`.

## W37: more taken back under a number that is used up, then a new request

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 5 Jan 09:30 | `REVERSAL`: slot 9, 20,000 | dropped |
| 6 Jan 09:30 | `REVERSAL`: slot 9, 30,000 | dropped |
| 7 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 25,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 10:00 | 9 | 99 | 30,000 | 10,000 | 20,000 | 0 | 0 | 2 `CLEARED` | 0 | 10,000 | 0 | 468,000 | 10,000 | 0 | 40,000 |
| 6 Jan 10:00 | 9 | 99 | 30,000 | 10,000 | 30,000 | 0 | 0 | 2 `CLEARED` | 0 | 10,000 | 2 | 468,000 | 10,000 | 0 | 40,000 |
| 7 Jan 10:00 | 9 | 99 | 40,000 | 10,000 | 30,000 | 0 | 0 | 2 `CLEARED` | 0 | 10,000 | 2 | 468,000 | 10,000 | 15,000 | 25,000 |
| 7 Jan 10:00 | 10 | 193 | 15,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 15,000 | 0 | 0 | 640,800 | 10,000 | 15,000 | 25,000 |

Slot 9 is used up and has not expired, so the new request is for 25,000 more and not for the full amount. The second reversal names 30,000 of an approval of 30,000 of which 10,000 are claimed. That leaves an excess of `10,000 + 30,000 − 30,000 = 10,000`, and it is taken from the new hold, `25,000 − 10,000 = 15,000`. What is posted and held is what the approvals less the reversals come to: `30,000 − 30,000 + 25,000 = 25,000 = 10,000 + 15,000`.

## W38: more claimed than was left, then a request that covers it

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 09:30 | `REVERSAL`: slot 9, 10,000 | dropped |
| 5 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 25,000 | dropped |
| 7 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 13:00 | 9 | 99 | 30,000 | 25,000 | 10,000 | 0 | 0 | 2 `CLEARED` | 0 | 25,000 | 2 | 478,800 | 25,000 | 0 | 25,000 |
| 7 Jan 10:00 | 9 | 99 | 35,000 | 25,000 | 10,000 | 0 | 0 | 2 `CLEARED` | 0 | 25,000 | 2 | 478,800 | 25,000 | 0 | 25,000 |
| 7 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 640,800 | 25,000 | 0 | 25,000 |

After the reversal `30,000 − 10,000 = 20,000` are left, and the part takes 25,000. The request for 5,000 covers what was claimed above that: `30,000 − 10,000 + 5,000 = 25,000`, all of it posted, and nothing stays held. A part of 25,000 in time, a reversal of 5,000 and then one of 10,000 in total leave the same `request_amount`, `clearing_amount`, `reversed_amount`, `state` and `flags` in slot 9. So the table cannot say whether an excess comes from a claim or from a reversal, and a rule that spared the new hold in W37 would hold 5,000 here beside a claim that is posted in full.

## R1: the total after the amount was raised

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 12:20 | `REVERSAL`: slot 9, 5,000 | dropped |
| 6 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 8 Jan 12:20 | `REVERSAL`: slot 9, 12,000 | dropped |
| 10 Jan 12:20 | `REVERSAL`: slot 9, 40,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 13:00 | 9 | 97 | 30,000 | 0 | 5,000 | 0 | 0 | 1 `OPEN` | 25,000 | 0 | 0 | 122,400 | 0 | 25,000 | 25,000 |
| 6 Jan 10:00 | 9 | 97 | 40,000 | 0 | 5,000 | 0 | 2 | 1 `OPEN` | 35,000 | 0 | 0 | 554,400 | 0 | 35,000 | 15,000 |
| 8 Jan 13:00 | 9 | 97 | 40,000 | 0 | 12,000 | 0 | 2 | 1 `OPEN` | 28,000 | 0 | 0 | 554,400 | 0 | 28,000 | 22,000 |
| 10 Jan 13:00 | 9 | 97 | 40,000 | 0 | 40,000 | 0 | 2 | 5 `REVERSED` | 0 | 0 | 0 | 910,800 | 0 | 0 | 50,000 |

A `REVERSAL` names the total so far, and that total is taken from the raised amount: `30,000 − 5,000 = 25,000`, `40,000 − 5,000 = 35,000`, `40,000 − 12,000 = 28,000` and `40,000 − 40,000 = 0`. The reversal of 8 Jan does not renew the term.

## R2: a reversal under the number of a joined extension

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |
| 24 Jan 12:20 | `REVERSAL`: slot 10, 10,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 24 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |
| 24 Jan 13:00 | 10 | 225 | 10,000 | 0 | 10,000 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |

The merchant takes the addition back under the number it was sent with. The amount moves back to slot 10, where the reversal stands, and `40,000 − 10,000 = 30,000` stay held. `legs` is `193 + 32 = 225`.

## R3: a full reversal and an extension in one window

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 20 Jan 09:10 | `REVERSAL`: slot 9, 30,000 | dropped |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 Jan 10:00 | 9 | 97 | 40,000 | 0 | 30,000 | 0 | 2 | 1 `OPEN` | 10,000 | 0 | 0 | 1,764,000 | 0 | 10,000 | 40,000 |
| 20 Jan 10:00 | 10 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 1,764,000 | 0 | 10,000 | 40,000 |

The approval is open when the step begins and the extension joins it. Then the reversal takes 30,000 of 40,000.

## R4: a part in the last window of 30 days

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 31 Jan 23:30 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Jan 23:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 67 | 12,000 | 12,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 2,764,800 | 12,000 | 0 | 38,000 |

One step posts 12,000, lowers the hold to `30,000 − 12,000 = 18,000` and ends it. The part is in time. The approval then stands at what was claimed, 12,000.

## R5: a late part on an estimate

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 31 Jan 23:30 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 1 Feb 00:30 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Feb 01:00 | 9 | 75 | 12,000 | 30,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 30,000 | 6 | 2,768,400 | 30,000 | 0 | 20,000 |

One hour later nothing is approved any more. The part is posted in full, `12,000 + 18,000 = 30,000`, late and above the 12,000 at which the approval stands. On a final request only `AFTER_END` would stand there.

## R6: the rest taken back after the end of an estimate

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 4 Jan 09:30 | `CLEARING`, `part` 0, `more` 1: slot 9, 10,000 | dropped |
| 2 Feb 09:30 | `REVERSAL`: slot 9, 20,000 | dropped |
| 3 Feb 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 40,000, extending number 0 | approved, emitted |
| 4 Feb 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 28,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Feb 10:00 | 9 | 99 | 10,000 | 10,000 | 20,000 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,764,800 | 10,000 | 0 | 40,000 |
| 3 Feb 10:00 | 9 | 99 | 30,000 | 10,000 | 20,000 | 0 | 0 | 4 `EXPIRED` | 0 | 10,000 | 0 | 2,764,800 | 10,000 | 30,000 | 10,000 |
| 3 Feb 10:00 | 10 | 193 | 30,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2,973,600 | 10,000 | 30,000 | 10,000 |
| 4 Feb 13:00 | 9 | 107 | 58,000 | 38,000 | 20,000 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 0 | 3,070,800 | 38,000 | 0 | 12,000 |
| 4 Feb 13:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 3,070,800 | 38,000 | 0 | 12,000 |

The part was claimed in time, and the reversal of the rest does not put it over: no flag. The full amount of 40,000 contains the 10,000 that are claimed and owes nothing to the 20,000 that were taken back, so `40,000 − 10,000 = 30,000` are held. The last claim moves 28,000 of them to slot 9, which then stands at `58,000 − 20,000 = 38,000`, and `30,000 − 28,000 = 2,000` are left under slot 10.

## D1: the end of the last day, for both kinds

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000 | approved, emitted |
| 1 Jan 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 10,000, estimate | approved, emitted |
| 1 Jan 23:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 10,000 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2 Jan 00:00 | 11 | 65 | 10,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 172,800 | 0 | 40,000 | 10,000 |
| 8 Jan 23:00 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 9 Jan 00:00 | 10 | 1 | 10,000 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 20,000 | 30,000 |
| 9 Jan 00:00 | 12 | 1 | 10,000 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 20,000 | 30,000 |
| 31 Jan 23:00 | 9 | 65 | 10,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 122,400 | 0 | 20,000 | 30,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 1 Feb 00:00 | 11 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |

With the day of the approval as day zero, seven days from 1 Jan end with 8 Jan and thirty with 31 Jan. All four holds end there, whether the step that confirmed them was that of 10:00 or that of midnight: `172,800 + 604,800 = 777,600`, which is 9 Jan 00:00, and `172,800 + 2,592,000 = 2,764,800`, which is 1 Feb 00:00.

## D2: the record comes two days late

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`: slot 9, 30,000, estimate | approved, emitted |
| 3 Jan 12:20 | `AUTH_RECORD`: slot 9, 30,000, estimate | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 306,000 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 306,000 | 0 | 30,000 | 20,000 |
| 3 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,937,600 | 0 | 0 | 50,000 |

`WORLD.recon_breaks` is 1 at the end.

The term starts at the step that confirms the approval, second `3 × 86,400 + 46,800 = 306,000`, and lasts until `306,000 + 2,592,000 = 2,898,000`, which is 2 Feb 13:00. The hold ends two days later than thirty days from 1 Jan would.

## D3: no TICK for two days

Run: `R = 13`. No TICK after 1 Jan 09:00 and before 3 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 06:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 280,800 | 0 | 30,000 | 20,000 |
| 2 Feb 00:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 280,800 | 0 | 30,000 | 20,000 |
| 3 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,937,600 | 0 | 0 | 50,000 |

A step that comes late does the same as a record that comes late.

## D4: approved in time, recorded too late

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 31 Jan 23:30 | `AUTH_DECIDE`: slot 10, 10,000, extending number 0 | approved, emitted |
| 1 Feb 00:10 | `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dropped |
| 5 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 38,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 1 Feb 01:00 | 10 | 193 | 10,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 2,768,400 | 0 | 10,000 | 40,000 |
| 5 Feb 13:00 | 9 | 75 | 10,000 | 38,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 38,000 | 2 | 3,157,200 | 38,000 | 0 | 12,000 |

`WORLD.recon_breaks` is 1 at the end.

The answer goes out on 31 Jan, and the slot of the first approval cannot know it. The hold ends at midnight, up to 30 days before the network requires it. An hour later the extension stands for its own 10,000. The claim is marked as above what is approved; by the network, where the extension counts from its approval, it is covered.

## N1: extended every month

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 31 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 0, extending number 0 | approved, emitted |
| 1 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 15, 0, extending number 0 | approved, emitted |
| 30 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 16, 0, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Jan 10:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 2,714,400 | 0 | 30,000 | 20,000 |
| 30 Mar 10:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 7,812,000 | 0 | 30,000 | 20,000 |
| 31 Mar 23:00 | 13 | 65 | 30,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 30,000 | 0 | 0 | 7,812,000 | 0 | 30,000 | 20,000 |
| 1 Apr 00:00 | 13 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 7,948,800 | 0 | 0 | 50,000 |

Each extension is in time. The step that first confirmed the approval lies in day 2 of the stored count, and 90 days after the end of that day are `(2 + 90) × 86,400 = 7,948,800`, which is 1 Apr 00:00. With 1 Jan as day zero, 31 Mar is day 90. Without the longest life the hold would last until 30 Apr, and with one more extension each month for ever.

## N2: a stay that grows

Run: `R = 13`, `N = 6`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 2,000, extending number 0 | approved, emitted |
| 4 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 2,000, extending number 0 | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 2,000, extending number 0 | approved, emitted |
| 25 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 0, extending number 0 | approved, emitted |
| 10 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 36,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 10:00 | 9 | 65 | 36,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 36,000 | 0 | 0 | 468,000 | 0 | 36,000 | 14,000 |
| 25 Jan 10:00 | 9 | 65 | 36,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 36,000 | 0 | 0 | 2,196,000 | 0 | 36,000 | 14,000 |
| 10 Feb 13:00 | 9 | 75 | 36,000 | 36,000 | 0 | 0 | 2 | 2 `CLEARED` | 0 | 36,000 | 0 | 3,589,200 | 36,000 | 0 | 14,000 |

Four extensions in three weeks, `30,000 + 3 × 2,000 = 36,000`. A limit on their number would punish the hotel that asks often. The longest life does not.

## N3: an extension in the last hour but one of the life

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 31 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 0, extending number 0 | approved, emitted |
| 1 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 15, 0, extending number 0 | approved, emitted |
| 31 Mar 22:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 16, 5,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 31 Mar 23:00 | 13 | 65 | 35,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 35,000 | 0 | 0 | 7,945,200 | 0 | 35,000 | 15,000 |
| 1 Apr 00:00 | 13 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 7,948,800 | 0 | 0 | 50,000 |
| 1 Apr 00:00 | 16 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 7,945,200 | 0 | 0 | 50,000 |

The extension joins, `30,000 + 5,000 = 35,000`, and an hour later the whole hold ends. The merchant gets less than 30 days for an approval of day 90.

## N4: an extension in the last window of the life

Run: `R = 13`, `DAYS = 121`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 31 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 0, extending number 0 | approved, emitted |
| 1 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 15, 0, extending number 0 | approved, emitted |
| 31 Mar 23:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 16, 5,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Apr 00:00 | 13 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 7,948,800 | 0 | 5,000 | 45,000 |
| 1 Apr 00:00 | 16 | 193 | 5,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 7,948,800 | 0 | 5,000 | 45,000 |
| 30 Apr 23:00 | 16 | 193 | 5,000 | 0 | 0 | 1 | 0 | 1 `OPEN` | 5,000 | 0 | 0 | 7,948,800 | 0 | 5,000 | 45,000 |
| 1 May 00:00 | 16 | 193 | 0 | 0 | 0 | 1 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 10,540,800 | 0 | 0 | 50,000 |

The step that confirms the extension is the one that ends the life of the first approval. Nothing joins an approval that ends in the same step whatever is done, so the 5,000 stand by themselves, with 30 days of their own: `7,948,800 + 2,592,000 = 10,540,800`, which is 1 May 00:00.

## N5: day 91

Run: `R = 13`, `DAYS = 121`, `N = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 30,000, estimate | approved, emitted |
| 31 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 0, extending number 0 | approved, emitted |
| 1 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 15, 0, extending number 0 | approved, emitted |
| 20 Mar 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 16, 0, extending number 0 | approved, emitted |
| 1 Apr 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 17, 0, extending number 0 | approved, emitted |
| 1 Apr 12:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 18, 25,000 | approved, emitted |
| 2 Apr 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 19, 30,000, extending number 0 | declined, code 2 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Apr 00:00 | 13 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 7,948,800 | 0 | 0 | 50,000 |
| 1 Apr 10:00 | 17 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 8 | 7,984,800 | 0 | 0 | 50,000 |
| 1 Apr 13:00 | 18 | 1 | 25,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 25,000 | 0 | 0 | 7,995,600 | 0 | 25,000 | 25,000 |
| 2 Apr 10:00 | 19 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 8,071,200 | 0 | 25,000 | 25,000 |

On day 91 an extension for 0 finds nothing. The cardholder has the credit back and buys for 25,000. When the merchant asks for the full amount anew, `50,000 − 25,000 = 25,000` are free and the request is declined like any other. That is what the longest life is for: a renewal without end needs new credit every 90 days.

## N6: a longest life below the term

Run: `R = 13`, `ESTIMATE_LIFE_DAYS = 10`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate | approved, emitted |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, estimate | approved, emitted |
| 5 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 0, extending number 1 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 Jan 10:00 | 10 | 65 | 10,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 10,000 | 0 | 0 | 468,000 | 0 | 20,000 | 30,000 |
| 11 Jan 23:00 | 9 | 65 | 10,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 10,000 | 0 | 0 | 122,400 | 0 | 20,000 | 30,000 |
| 12 Jan 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 1,036,800 | 0 | 0 | 50,000 |
| 12 Jan 00:00 | 10 | 65 | 0 | 0 | 0 | 0 | 2 | 4 `EXPIRED` | 0 | 0 | 0 | 1,036,800 | 0 | 0 | 50,000 |

The longest life holds for every estimate, extended or not: `(2 + 10) × 86,400 = 1,036,800`, which is 12 Jan 00:00. So an extension never makes a hold shorter.

## N7: two requests that wait until the first approval ends

Run: `R = 13`, `ESTIMATE_LIFE_DAYS = 5`, limit 99,999,999.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:10 | `PAYMENT`: number 0, 50,000,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 99,999,990, estimate | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 100, extending number 0 | approved, emitted |
| 4 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 100, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 10:00 | 9 | 65 | 99,999,990 | 0 | 0 | 0 | 0 | 1 `OPEN` | 99,999,990 | 0 | 0 | 122,400 | −50,000,000 | 100,000,190 | 49,999,809 |
| 4 Jan 10:00 | 10 | 193 | 100 | 0 | 0 | 1 | 0 | 1 `OPEN` | 100 | 0 | 0 | 295,200 | −50,000,000 | 100,000,190 | 49,999,809 |
| 4 Jan 10:00 | 11 | 193 | 100 | 0 | 0 | 1 | 0 | 1 `OPEN` | 100 | 0 | 0 | 381,600 | −50,000,000 | 100,000,190 | 49,999,809 |
| 7 Jan 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 604,800 | −50,000,000 | 200 | 149,999,799 |
| 7 Jan 00:00 | 10 | 193 | 200 | 0 | 0 | 1 | 4 | 1 `OPEN` | 200 | 0 | 0 | 381,600 | −50,000,000 | 200 | 149,999,799 |
| 7 Jan 00:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 604,800 | −50,000,000 | 200 | 149,999,799 |
| 9 Jan 00:00 | 10 | 193 | 0 | 0 | 0 | 1 | 4 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | −50,000,000 | 0 | 149,999,999 |

Neither extending request fits, `99,999,990 + 100 = 100,000,090`, so each stands by itself. The longest life of slot 9 ends on day `2 + 5 = 7`, and nothing could have kept it. So it bears no join in that step, and slot 11 joins slot 10, `100 + 100 = 200`, although no record of the purchase came for three days. The life of slot 10 runs from its own first day and ends on day `4 + 5 = 9`.

## Q1: an extension is refused by the limit

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `LIMIT_SET`: 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 5,000 | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 0, extending number 0 | declined, code 5 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 40,000 | 10,000 |
| 20 Jan 10:00 | 12 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 1,764,000 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |

The limit allows three requests in the cycle. The estimate and two purchases use them up. An extending request counts like any other, also for 0, so it is refused with code 5 and the hold ends with its first term.

## Q2: five requests marked as extensions of nothing

Run: `R = 13`, `N = 6`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `LIMIT_SET`: 3 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Jan 12:20 | `REVERSAL`: slot 9, 30,000 | dropped |
| 3 Jan 09:10 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 1,000, extending number 0 | approved, emitted |
| 3 Jan 09:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 1,000, extending number 0 | approved, emitted |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 12, 1,000, extending number 0 | declined, code 5 |
| 3 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 13, 1,000, extending number 0 | declined, code 5 |
| 3 Jan 09:50 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 14, 1,000, extending number 0 | declined, code 5 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 10:00 | 9 | 97 | 30,000 | 0 | 30,000 | 0 | 0 | 5 `REVERSED` | 0 | 0 | 0 | 219,600 | 0 | 2,000 | 48,000 |
| 3 Jan 10:00 | 10 | 193 | 2,000 | 0 | 0 | 1 | 4 | 1 `OPEN` | 2,000 | 0 | 0 | 295,200 | 0 | 2,000 | 48,000 |
| 3 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 6 `SERVED` | 0 | 0 | 0 | 295,200 | 0 | 2,000 | 48,000 |
| 3 Jan 10:00 | 12 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 295,200 | 0 | 2,000 | 48,000 |

When a request is answered nobody can see whether what it names is still open. A limit that did not count extensions could be passed with the mark alone. Two are approved, three are refused. The first of the two stands and the second joins it.

## Q3: an extension for 0 is refused by the limit and the claim is late

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 08:20 | `LIMIT_SET`: 2 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 5,000 | approved, emitted |
| 27 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 11, 0, extending number 0 | declined, code 5 |
| 5 Feb 12:20 | `CLEARING`, `part` 0, `more` 0: slot 9, 30,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 27 Jan 10:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 27 Jan 10:00 | 11 | 193 | 0 | 0 | 0 | 1 | 0 | 3 `DECLINED` | 0 | 0 | 0 | 2,368,800 | 0 | 30,000 | 20,000 |
| 1 Feb 00:00 | 9 | 65 | 0 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 2,764,800 | 0 | 0 | 50,000 |
| 5 Feb 13:00 | 9 | 75 | 0 | 30,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 30,000 | 6 | 3,157,200 | 30,000 | 0 | 20,000 |

The estimate and one purchase use up a limit of two. The request for more time is refused, so the hold ends on 1 February, and the claim four days later is late and above what is approved, `4 + 2 = 6`. It is posted in full.

## X1: malformed marks

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000, estimate | approved, emitted |
| 3 Jan 12:10 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 1 | dead-lettered, reason 11 |
| 3 Jan 12:11 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 2 | dead-lettered, reason 11 |
| 3 Jan 12:12 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 33 set to 3: slot 10, 10,000 | dead-lettered, reason 11 |
| 3 Jan 12:13 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 34 set to 1: slot 10, 10,000, estimate | dead-lettered, reason 11 |
| 3 Jan 12:14 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 34 set to 1: slot 10, 10,000 | dead-lettered, reason 11 |
| 3 Jan 12:15 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, estimate | dead-lettered, reason 11 |
| 3 Jan 12:16 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0 | dead-lettered, reason 11 |
| 3 Jan 12:17 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 35 set to 1: slot 10, 10,000, extending number 0 | dead-lettered, reason 11 |
| 3 Jan 12:18 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 32 set to 1: slot 10, 10,000, extending number 0 | dead-lettered, reason 11 |
| 3 Jan 12:19 | `AUTH_DECIDE`, then `AUTH_RECORD`, payload byte 36 set to 1: slot 10, 10,000, extending number 0 | dead-lettered, reason 11 |
| 3 Jan 12:20 | `CLEARING`, `part` 0, `more` 1, payload byte 33 set to 1: slot 9, 12,000 | dead-lettered, reason 11 |
| 3 Jan 12:21 | `REVERSAL`, payload byte 33 set to 1: slot 9, 12,000 | dead-lettered, reason 11 |
| 3 Jan 14:20 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | approved, emitted |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 13:00 | 9 | 65 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 3 Jan 15:00 | 9 | 65 | 40,000 | 0 | 0 | 0 | 2 | 1 `OPEN` | 40,000 | 0 | 0 | 313,200 | 0 | 40,000 | 10,000 |

In turn: a request that names itself; one that names a higher number; a kind that is none; an estimate and a final request that name a first approval; an amount of 0 that extends nothing, twice; the number `0 + 256 = 256`, above the request's own; bytes outside the mark; and a mark on a part and on a reversal, which have none. Both legs of a request are dead-lettered and no slot changes.

## X2: marks below version 13

Run: `R = 7`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000, estimate | dead-lettered, reason 11 |
| 1 Jan 09:40 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 7, 30,000 | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 8, 10,000, extending number 0 | dead-lettered, reason 11 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 Jan 10:00 | 7 | 1 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 2 Jan 10:00 | 7 | 1 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 9 Jan 00:00 | 7 | 1 | 30,000 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 50,000 |

Version 7 wants zeros in the bytes that carry the mark. The unmarked request is an ordinary one. This run has 31 days, so slot 7 is the first approval.

## X3: a request without a mark

Run: `R = 13`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 4 Jan 15:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 Jan 16:00 | 9 | 3 | 30,000 | 12,000 | 0 | 0 | 0 | 1 `OPEN` | 18,000 | 12,000 | 0 | 122,400 | 12,000 | 18,000 | 20,000 |
| 9 Jan 00:00 | 9 | 3 | 30,000 | 12,000 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 12,000 | 0 | 777,600 | 12,000 | 0 | 38,000 |

This is example P4 of version 7 with the same values. `request_amount` keeps the amount that was asked for, because nothing marks or extends the request.

## X4: run parameters at their bounds

Every parameter that a row does not name has the value above.

| `R` | `N` | `HOLD_DAYS` | `ESTIMATE_DAYS` | `ESTIMATE_LIFE_DAYS` | Outcome |
|---|---|---|---|---|---|
| 13 | 4 | 7 | 30 | 90 | accepted |
| 13 | 2,047 | 7 | 30 | 90 | accepted |
| 13 | 2,048 | 7 | 30 | 90 | refused |
| 13 | 4 | 7 | 1 | 1 | accepted |
| 13 | 4 | 7 | 0 | 90 | refused |
| 13 | 4 | 7 | 3,660 | 3,660 | accepted |
| 13 | 4 | 7 | 3,661 | 90 | refused |
| 13 | 4 | 7 | 30 | 0 | refused |
| 13 | 4 | 7 | 30 | 3,661 | refused |
| 13 | 4 | 7 | 30 | 10 | accepted |
| 13 | 4 | 40 | 30 | 90 | accepted |
| 13 | 4 | 0 | 30 | 90 | refused |
| 7 | 4 | 7 | 0 | 0 | accepted |
| 25 | 4 | 7 | 30 | 90 | refused |

In version 7 the two new values are no parameters, and a program that is handed them reads neither.

## X5: a run that changes from version 4 to version 5

Run: `R = 5`, `DAYS = 60`. Version 4 applies the stream up to the CHECKPOINT of 3 Jan 00:00, version 5 from there on.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 2 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, estimate | dead-lettered, reason 11 |
| 3 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 10,000, extending number 0 | dead-lettered, reason 11 |

| After the TICK | Slot | `legs` | `request_amount` | `clearing_amount` | `reversed_amount` | `first_number` | `first_day` | `state` | `hold` | `posted` | `flags` | `settled_s` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 Jan 00:00 | 9 | 1 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 3 Jan 10:00 | 9 | 1 | 30,000 | 0 | 0 | 0 | 0 | 1 `OPEN` | 30,000 | 0 | 0 | 122,400 | 0 | 30,000 | 20,000 |
| 9 Jan 00:00 | 9 | 1 | 30,000 | 0 | 0 | 0 | 0 | 4 `EXPIRED` | 0 | 0 | 0 | 777,600 | 0 | 0 | 50,000 |

Neither side of the change knows a mark, so no estimate can be open across it. Version 4 writes the first two dead letters and version 5 the other two.

What a program does when it is asked to apply a version, by `NC-GYM-CARD-RULES-SWITCH-037`:

| `R` of the manifest | Asked to apply | Outcome |
|---|---|---|
| 13 | nothing asked | applies 13 |
| 13 | 13 | applies 13 |
| 13 | 7 | refuses |
| 13 | 5 | refuses |
| 7 | 13 | refuses |
| 5 | 13 | refuses |

## J1: the network answers an extension for 0

Run: `R = 13`, `STANDIN_TIMER_MS = 2,000`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 15,000, estimate | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 0, extending number 0, `answer_ms` 9,000 | approved, emitted |
| 20 Jan 12:10 | `ADVICE`: slot 10, 0 | dropped |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 15,000 | dropped |

| After the TICK | State |
|---|---|
| 20 Jan 10:00 | AUTH 1: `standin_sum` 0, `standin_count` 1, `open_to_buy` 35,000; APPROVAL 9: `state` 1, `settled_s` 122,400; APPROVAL 10: `state` 0, `response` 6, `legs` 193 |
| 20 Jan 13:00 | APPROVAL 9: `state` 1, `request_amount` 15,000, `first_day` 2, `settled_s` 1,774,800; APPROVAL 10: `state` 6, `legs` 197, `flags` 0, `settled_s` 1,774,800 |
| 22 Jan 13:00 | APPROVAL 9: `state` 2, `posted` 15,000, `flags` 0; LEDGER 3: `confirmed_holds` 0; AUTH 1: `open_to_buy` 35,000 |

The network counts the request and adds nothing. Its approval waits for the advice, as every approval of the network does, and the term of the estimate starts again in the step that takes the advice, second `20 × 86,400 + 13 × 3,600 = 1,774,800`. The advice has the amount of the request, 0 (`LIFE-217`).

## J2: a hold raised by a virtual card gives back what is not used

Run: `R = 20`, the four ceilings and `ENTRY_POINTS` 0.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL`: slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate, by the virtual card, typed | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 3,000, extending number 0, by the virtual card, typed | approved, emitted |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 9,000 | dropped |

| After the TICK | State |
|---|---|
| 1 Jan 10:00 | AUTH 1: `card_left` 40,000; APPROVAL 9: `hold` 10,000 |
| 20 Jan 10:00 | AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold` 0 |
| 22 Jan 13:00 | AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold` 0 |

Both requests take their amount from the card when they are approved. The join moves 3,000 from the use of the one to that of the other, which changes nothing: `(3,000 − 0) + (10,000 − 13,000) = 0` (`ENTRY-029`). The claim uses 9,000 of 13,000, so 4,000 come back.

## J3: a hold of a virtual card raised without the card

Run: `R = 20`, the four ceilings and `ENTRY_POINTS` 0.

| Record at | Record | Outcome at intake |
|---|---|---|
| 31 Dec 23:10 | `CREDENTIAL`: slot 1, issue of the virtual card, kind 4, `last_month` 3, limit 50,000 | dropped |
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 10,000, estimate, by the virtual card, typed | approved, emitted |
| 20 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 10, 3,000, extending number 0 | approved, emitted |
| 22 Jan 12:10 | `CLEARING`, `part` 0, `more` 0: slot 9, 9,000 | dropped |

| After the TICK | State |
|---|---|
| 1 Jan 10:00 | AUTH 1: `card_left` 40,000; APPROVAL 9: `hold` 10,000 |
| 20 Jan 10:00 | AUTH 1: `card_left` 37,000; APPROVAL 9: `hold` 13,000; APPROVAL 10: `state` 6, `hold` 0 |
| 22 Jan 13:00 | AUTH 1: `card_left` 41,000; APPROVAL 9: `state` 2, `posted` 9,000, `hold` 0 |

The second request takes nothing from the card at intake. The hold that it raises is that of a marked approval, so the step that joins it takes the 3,000: `10,000 − 13,000 = −3,000`. The table after each step is that of J2, but for the mark of slot 10.
