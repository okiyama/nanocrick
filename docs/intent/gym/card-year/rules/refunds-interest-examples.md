# rules — Worked Examples of Refunds Together with Interest

Design: `refunds-design.md` §11. **These examples wait for interest (rules version 8) to stand under version 9.** The rules of interest are not on this tree. The examples show what `refunds-design.md` §11 asks of them, by the interest rules as they are written for version 8: the day's addition, the test of the full balance, the unpaid part and the division at the close. No requirement line cites this file, and no run of version 9 without interest gives these values. When both versions stand on one tree, the lines of interest have to say what `refunds-design.md` §11 asks, and these examples become examples of theirs.

**The run of every example** is that of `refunds-examples.md`, with `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` 0 and an annual rate of 36.50% for account 0. At that rate 1,000 cent-days cost one cent: *interest* is `interest_sum × 3,650 / 3,650,000`, truncated.

**The days.** `statement(0, 0)` is cut on 2 January and due on 24 January, 23 days. The cycle ends on 1 February: 8 days from 25 January. A day adds the balance at its end. In a cycle that is free of interest so far it adds the new purchases less the new parts of their refunds, and the sum is dropped when grace is kept.

**How to read the tables.** "S`c`" is `statement(0, c)`. *Refunds* is the sum of the refunds credited in the cycle; it is no field. The minimum is that of version 8, `new_balance / 100` plus late fee and interest, at least 2,500 and at most the balance. `NO_GRACE` is the mark that the statement before was not paid in full.

## RI1: a part comes back and the rest is paid

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 20,000 for slot 9 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 40,000 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 40,000 | 20,000 | 0 | 0 | 0 | 0 | 0 |

Left of the statement are `60,000 − 20,000 = 40,000`, and 40,000 are paid by the due day. The full balance is paid: grace is kept. Compared with the `new_balance` of 60,000 the test would fail, and somebody who owes nothing would pay interest.

## RI2: a new purchase comes back and the same 40,000 are paid

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 20,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 20,000 for slot 10 | dropped |
| 15 Jan 10:20 | `PAYMENT`: number 0, 40,000 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 20,000 | 40,000 | 20,000 | 720,000 | 720 | 20,720 | 2,500 | 1 |

The refund is new, so 60,000 are left and 40,000 do not reach them: grace is lost on 24 January. The unpaid part is `60,000 − 40,000 = 20,000` on the 23 days from 2 to 24 January, 460,000. The returned purchase was owed on 5 to 9 January, `20,000 × 5 = 100,000`: from 10 January on `20,000 − 20,000 = 0` are added. From 25 January to 1 February the balance is `60,000 + 20,000 − 20,000 − 40,000 = 20,000` on 8 days, 160,000. The sum is `460,000 + 100,000 + 160,000 = 720,000`.

## RI3: all of it comes back

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for slot 9 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 |

Nothing is left and nothing is paid. The test passes with `0 >= 0`.

## RI4: a refund that names no purchase

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 60,000 for no purchase | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 60,000 | 0 | 60,000 | 0 | 0 | 60,000 | 2,500 | 0 |

As for the minimum (RF8), the refund is old and covers the statement. Grace is kept, and the sum of the free cycle, `60,000 × 28 = 1,680,000` for 5 January to 1 February, is dropped. Whoever returned the new purchase without a link keeps grace for one more cycle without a payment.

## RI5: 2,000 are left

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 58,000 for slot 9 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 0 | 58,000 | 62,000 | 62 | 2,062 | 2,062 | 1 |

Left are 2,000 and nothing is paid. `2,000 × 23 = 46,000` up to the due day and `2,000 × 8 = 16,000` after it. The 58,000 cost nothing, on no day, like a payment made before grace ends. The minimum was missed as well, and the late fee is 0 in these runs.

## RI6: a refund in a charged cycle

Run: `R = 9` with interest. `DAYS = 91`.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 11, 60,000 | approved, emitted |
| 10 Feb 10:20 | `REFUND`: slot 19, 60,000 for slot 11 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 0 | 0 | 1,860,000 | 1,860 | 61,860 | 2,500 | 1 |
| S2 | 0 | 0 | 60,000 | 533,940 | 533 | 2,393 | 2,393 | 1 |

The first statement is not paid: `60,000 × 31 = 1,860,000`. The second cycle, 2 February to 1 March, is charged from its start: `61,860 × 8 = 494,880` up to 9 February, and `1,860 × 21 = 39,060` from the day of the refund on. The interest is 533.94, truncated. The 1,860 that the returned purchase had cost stay. On 24 February 1,860 are left and not paid.

## RI7: a refund one day before its purchase

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 10:20 | `REFUND`: slot 17, 10,000 for slot 10 | dropped |
| 6 Jan 09:20 | purchase: slot 10, 10,000 | approved, emitted |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 10,000 | 0 | 10,000 | 1,820,000 | 1,820 | 61,820 | 2,500 | 1 |

The refund is old, because nothing was posted. Left are 50,000, `50,000 × 23 = 1,150,000`. The purchase counts from 6 January, `10,000 × 19 = 190,000`, with nothing taken off. From 25 January on 60,000 are owed on 8 days, 480,000. The minimum is `618 + 1,820 = 2,438`, so 2,500.

## RI8: a step that closes two days

Run: `R = 9` with interest. No TICK after 24 Jan 12:00 and before 26 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 20,000 | approved, emitted |
| 26 Jan 05:20 | `REFUND`: slot 17, 20,000 for slot 10 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 20,000 | 0 | 20,000 | 2,240,000 | 2,240 | 62,240 | 2,862 | 1 |

The step of 26 January credits the refund and then closes 24 and 25 January, so it counts on both. 5 to 23 January: `20,000 × 19 = 380,000`. 24 January: `20,000 − 20,000 = 0`. The test finds 60,000 left: `60,000 × 23 = 1,380,000`. 25 January to 1 February: `60,000 × 8 = 480,000`. The minimum is `622 + 2,240 = 2,862`.

## RI9: an old part larger than what is left

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 30,000 | approved, emitted |
| 10 Jan 10:20 | `REFUND`: slot 17, 70,000 for slot 11 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 30,000 | 0 | 70,000 | 0 | 0 | 20,000 | 2,500 | 0 |

Nothing was posted for slot 11. Left is 0 and not `60,000 − 70,000 = −10,000`. The 10,000 above it are taken off no purchase of the free cycle. That changes nothing: the statement is covered, grace is kept, and the sum is dropped.

## RI10: the first of two parcels comes back

Run: `R = 9` with interest.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | `AUTH_DECIDE`, then `AUTH_RECORD`: slot 9, 30,000 | approved, emitted |
| 1 Jan 12:20 | `CLEARING`, `part` 0, `more` 1: slot 9, 12,000 | dropped |
| 3 Jan 12:20 | `CLEARING`, `part` 1, `more` 0: slot 9, 18,000 | dropped |
| 10 Jan 10:20 | `REFUND`: slot 17, 12,000 for slot 9 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 12,000 | 0 | 0 | 0 | 0 | 12,000 | 2,500 | 0 |
| S1 | 18,000 | 0 | 12,000 | 0 | 0 | 18,000 | 2,500 | 0 |

The oldest money goes back first, so nothing is left of the statement and grace is kept. With the newest first 12,000 would be left, and the cycle would cost interest on them and on the second parcel.

## RI11: a purchase and its refund in one late step, in a free cycle

Run: `R = 9` with interest. No TICK after 10 Jan 12:00 and before 13 Jan 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 9, 60,000 | approved, emitted |
| 5 Jan 12:20 | purchase: slot 10, 30,000 | approved, emitted |
| 12 Jan 12:20 | purchase: slot 11, 20,000 | approved, emitted |
| 12 Jan 15:20 | `REFUND`: slot 17, 20,000 for slot 11 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 50,000 | 0 | 20,000 | 2,700,000 | 2,700 | 92,700 | 3,627 | 1 |

The step of 13 January posts the 20,000, credits their refund and closes 10, 11 and 12 January. The fresh amount is owed on none of these days, and all of it came back at once, so nothing of it is left to leave out: `50,000 − 20,000 = 30,000` on each. Taken off twice it would be 10,000. From 5 to 24 January `30,000 × 20 = 600,000`. The statement is not paid: `60,000 × 23 = 1,380,000`. From 25 January to 1 February `90,000 × 8 = 720,000`. The minimum is `927 + 2,700 = 3,627`.

## RI12: the same in a charged cycle

Run: `R = 9` with interest. `DAYS = 91`. No TICK after 10 Feb 12:00 and before 13 Feb 06:00.

| Record at | Record | Outcome at intake |
|---|---|---|
| 1 Jan 09:30 | purchase: slot 11, 60,000 | approved, emitted |
| 12 Feb 12:20 | purchase: slot 12, 20,000 | approved, emitted |
| 12 Feb 15:20 | `REFUND`: slot 19, 20,000 for slot 12 | dropped |

| Statement | `purchases` | `payments` | *refunds* | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `NO_GRACE` |
|---|---|---|---|---|---|---|---|---|
| S0 | 60,000 | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 | 0 | 0 | 0 | 1,860,000 | 1,860 | 61,860 | 2,500 | 1 |
| S2 | 20,000 | 0 | 20,000 | 1,793,940 | 1,793 | 63,653 | 2,500 | 1 |

Here a day adds the balance, which the step has raised by the purchase and lowered by the refund: `61,860 + 20,000 − 20,000 = 61,860` on each closed day, as on every other of the 29 days of the cycle. `61,860 × 29 = 1,793,940`. Without the fresh amount as well it would be 41,860 on three of them.
