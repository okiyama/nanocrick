# rules — Worked Examples of Payments Completed

Specs: `payments-specs.md`. Design: `payments-design.md`. Every value follows from the requirement lines; no example adds a rule.

| Examples | Show |
|---|---|
| P1 to P8 | a payment that comes back: in its cycle, after one, two and three closes, on the 60th and the 61st day |
| P9 to P11 | missing TICKs across a close, a statement that is never tested |
| P12 to P16 | other money beside the returned payment |
| P17 to P28 | the minimum payment and the late fee |
| P29 to P34 | money beyond what was owed |
| P35 to P45 | places: refused payments, returns that fit nothing, records |
| P46 to P49 | a year of bad cheques |
| P50 | a restart |
| P51 to P55 | what was missing already, an account in credit, a step in the middle of a day, a payment of the due day, two returns in one step |
| P56 to P58 | who has the added interest, an account opened late, a payment that arrives days after its time stamp |
| P59 to P62 | a fee six and seven statements back, a great sum of refused payments, two returns that each add interest |

**The run of every example**, unless its line "Run" says otherwise:

- `R = 15`, `A = 2`, `N = 4`, `I = 4`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`, `HOLD_DAYS = 7`, `START_DAY = 21,184` (1 January 2028), `PLACES` the least that is allowed, `2 × C + 51`, and `LATE_FEE_FIRST` and `LATE_FEE_REPEAT` 0. "Late fees 3,000 and 4,100" sets the two.
- A TICK and a CHECKPOINT stand at 00:00 of every day from `START_NS` to `END_NS`, unless "No TICK" names a gap or "comes at" another time for one. All times are UTC, and a record stamped at the time of a TICK stands after it.
- Account 0 is opened at 23:00 on the day before the range, with limit 1,000,000, cycle day 1 and the rate 3,650, 36.50%, at which 1,000 cent-days cost one cent. "Opened `t`" names another time for account 0. Account 1 is opened at 23:00 on the day before the range and has no movement.
- Purchases: "`x` at `t`" is a request for `x` and its full clearing, both stamped `t`; "request `x` at `t`" is the request alone. Every request reads the chip (`entry_mode` 1), is neither an estimate nor an extending request, and every clearing has `part` 0 and `more` 0. They take the numbers 0, 1, 2, … as they are named.
- Payments: "`m`: `x` at `t`" is a `PAYMENT` of `x` to account 0 with `payment_number` `m`, stamped `t`. "Back `t`" is the `PAYMENT_RETURN` that names this payment, stamped `t`, and a second "back" a second one. "Arrives `t`" puts the payment into the stream at `t` with its own earlier stamp, and "again `t`" puts the same record there once more. "Return of `m`: `x` of `s`, at `t`" is a `PAYMENT_RETURN` at `t` for number `m`, amount `x` and a payment stamped `s`.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`, with its closing day; `cut_day` is the day after it unless the row names another. *Interest* is no field: it is `interest_sum × rate / 3,650,000`, truncated. `flags` is `PAST_DUE` + 2 × `NO_GRACE`. A statement whose fields are all as on an account without movement has no row. LEDGER, AUTH, "payment `m`" and "approval `n`" are slots of account 0. With the ordinary dates, cycle 1 has the 31 days from 2 January to 1 February, cycle 2 the 29 days to 1 March, cycle 3 the 31 days to 1 April, and the due days are the 24th of each month. Of a truncated division the remainder is not shown.

## P1: back before the due day

Run: `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 22 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 |
| S2 (1 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 3 |

After the TICK at 23 Jan 00:00, LEDGER: `posted_balance` 30,000, `cycle_payments` 30,000, `returned_interest` 0, `interest_sum` 0, `grace` 0, `past_due` 0.

After the TICK at 23 Jan 00:00, payment 0: `legs` 3, `amount` 30,000, `state` 2, `marks` 0, `credited_cycle` 1, `credited_day` 21,203, `returned_cycle` 1, `returned_day` 21,205, `held` 0, `interest_added` 0, `fee_charged` 0.

The payment stays in the cycle's `payments`, where it was received, and is in the balance again. On 24 January nothing of it stands: `30,000 × 23 = 690,000` from the cut to the due day and `30,000 × 8 = 240,000` after it. This is the account that never paid: `30,930 × 29 = 896,970`.

## P2: back after the due day, with a late fee

Run: late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 28 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 2,500 | 942,500 | 942 | 33,442 | 3,776 | 3 |
| S2 (1 Mar) | 0 | 0 | 3,776 | 992,474 | 992 | 38,210 | 5,150 | 3 |

After the TICK at 28 Jan 00:00, LEDGER: `posted_balance` 0, `interest_sum` 0, `grace` 0, `past_due` 0, `cycle_late_fee` 0.

After the TICK at 29 Jan 00:00, LEDGER: `posted_balance` 32,500, `interest_sum` 812,500, `grace` 2, `past_due` 1, `cycle_late_fee` 2,500, `returned_interest` 0.

After the TICK at 29 Jan 00:00, payment 0: `state` 2, `marks` 2, `fee_charged` 2,500, `interest_added` 0.

Both tests of 24 January had been passed and are made again. The minimum of 2,500 is missed, and the fee is no more than the minimum: 2,500. It is owed from 28 January. The sum is formed anew: `30,000 × 23 = 690,000`, `30,000 × 3 = 90,000` for 25 to 27 January, and from there on `32,500 × 5 = 162,500`. In S2 the fee is `3,776`, the minimum, below 4,100: `33,442 × 23 = 769,166`, `37,218 × 6 = 223,308`.

## P3: back after one close

Run: `DAYS = 61` (`C = 3`). Purchases: 300,000 at 1 Jan 12:00. Payments: 0: 300,000 at 20 Jan 12:00, back 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 300,000 | 0 | 0 | 0 | 0 | 300,000 | 3,000 | 0 |
| S1 (1 Feb) | 0 | 300,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (1 Mar) | 0 | 0 | 0 | 8,969,700 | 8,969 | 318,269 | 21,451 | 2 |

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 0, `interest_sum` 0, `grace` 0.

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 309,300, `returned_interest` 9,300, `interest_sum` 1,237,200, `grace` 1, `past_due` 0, `cycle_payments` 0.

After the TICK at 6 Feb 00:00, payment 0: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 2, `interest_added` 9,300, `fee_charged` 0.

S1 was cut with a balance of 0 and stays as it is. Its cycle should have cost `300,000 × 31 = 9,300,000` cent-days, 9,300; that is added now and stands on S2: `300,000 + 9,300 + 8,969 = 318,269`. The cycle to 1 March began charged, so the days since 2 February count with the whole balance: `309,300 × 4 = 1,237,200` at 6 February and `309,300 × 29 = 8,969,700` at the close. The minimum of S2 is `3,182 + 8,969 + 9,300 = 21,451`: what a return adds is asked for like the interest of the cycle.

## P4: back after two closes

Run: late fees 3,000 and 4,100, `DAYS = 92` (`C = 4`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 5 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 986,606 | 986 | 32,812 | 3,140 | 2 |

After the TICK at 6 Mar 00:00, LEDGER: `posted_balance` 31,826, `returned_interest` 1,826, `interest_sum` 127,304, `grace` 1, `cycle_late_fee` 0.

After the TICK at 6 Mar 00:00, payment 0: `state` 2, `marks` 0, `returned_cycle` 3, `interest_added` 1,826, `fee_charged` 0.

Two closed cycles are charged, each with a division of its own and the first one's interest in the second one's balance: `30,000 × 31 = 930,000`, 930, and `30,930 × 29 = 896,970`, 896. The cycles are those of P1. The 1,826 fall into the cycle of S3 and into its minimum: `328 + 986 + 1,826 = 3,140`. The missed minimum is two cycles old and brings neither a mark nor a fee.

## P5: back after three closes, on the longest span there is

Run: `START_DAY = 21,519` (1 December 2028), cycle day 28, `DAYS = 149` (`C = 5`). Purchases: 30,000 at 2 Dec 12:00. Payments: 0: 30,000 at 28 Jan 12:00, back 29 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (28 Dec) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (28 Jan) | 0 | 30,000 | 0 | 900,000 | 900 | 900 | 900 | 3 |
| S2 (28 Feb) | 0 | 0 | 0 | 27,900 | 27 | 927 | 927 | 3 |
| S3 (28 Mar) | 0 | 0 | 0 | 25,956 | 25 | 952 | 952 | 3 |
| S4 (28 Apr) | 0 | 0 | 0 | 1,016,180 | 1,016 | 33,796 | 3,181 | 3 |

After the TICK at 30 Mar 00:00, LEDGER: `posted_balance` 32,780, `returned_interest` 1,828, `interest_sum` 32,780, `grace` 1.

After the TICK at 30 Mar 00:00, payment 0: `state` 2, `credited_cycle` 1, `returned_cycle` 4, `interest_added` 1,828.

The credit counts on 28 January, a closing day, and the return on 29 March, the 60th day after it. February 2029 has 28 days, so three closes lie between. The due day is the 23rd. Cycle 1 without the payment: `30,000 × 26 = 780,000` from 29 December to 23 January and `30,000 × 5 = 150,000`: 930, of which 900 were charged. Cycle 2: `30,930 × 31 = 958,830`, 958 instead of 27. Cycle 3: `31,888 × 28 = 892,864`, 892 instead of 25. `30 + 931 + 867 = 1,828`. The judgement reads all four kept statements, S0 to S3, and the figures of the 60 days.

## P6: back on the 60th day

Run: `DAYS = 92` (`C = 4`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 18 Jan 12:00, arrives 20 Jan 12:00, back 20 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 986,606 | 986 | 32,812 | 3,140 | 2 |

After the TICK at 21 Mar 00:00, payment 0: `state` 2, `marks` 0, `returned_day` 21,263, `interest_added` 1,826.

The cheque was sent on 18 January and arrived on the 20th. The days count from its credit: `21,263 − 21,203 = 60`. S3 is that of P4: the day of the return makes no difference to what is owed.

## P7: back on the 61st day

Run: `DAYS = 92` (`C = 4`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 21 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 22 Mar 00:00, payment 0: `legs` 3, `state` 1, `marks` 1, `returned_day` 0, `returns_refused` 0, `interest_added` 0.

After the TICK at 22 Mar 00:00, LEDGER: `posted_balance` 0, `returned_interest` 0, `grace` 0.

The return is refused. The payment stays credited, and the mark `TOO_LATE` says that it was asked back.

## P8: replaced on the day it comes back

Run: late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 3 Jan 12:00, back 3 Feb 12:00; 1: 30,000 at 3 Feb 13:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (1 Mar) | 0 | 30,000 | 2,500 | 126,970 | 126 | 3,556 | 3,556 | 2 |

After the TICK at 4 Feb 00:00, LEDGER: `posted_balance` 3,430, `returned_interest` 930, `cycle_late_fee` 2,500, `interest_sum` 34,360, `grace` 1, `past_due` 0.

After the TICK at 4 Feb 00:00, payment 0: `state` 2, `marks` 2, `interest_added` 930, `fee_charged` 2,500.

After the TICK at 4 Feb 00:00, payment 1: `state` 1, `held` 0, `credited_cycle` 2.

The step takes the first cheque back before it credits the second. So the second meets a debt of 30,000, and nothing of it is held. The first cycle costs its 930, 2 February bears `30,000 + 930 = 30,930`, and the 28 days from 3 February bear the 930 and the fee: `3,430 × 28 = 96,040`. The parts of the minimum of S2 are `35 + 2,500 + 126 + 930 = 3,591`, more than is owed, so the minimum is the balance.

## P9: paid and back while TICKs are missing across the close

Run: `DAYS = 92` (`C = 4`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 5 Feb 12:00. No TICK after 31 Jan 00:00 and before 10 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb, cut 10 Feb) | 0 | 30,000 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 |
| S2 (1 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 986,606 | 986 | 32,812 | 2,500 | 3 |

After the TICK at 10 Feb 00:00, payment 0: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 1, `returned_day` 21,214, `interest_added` 0.

The step of 10 February takes the payment back before it closes 31 January, its first day. So S1 is cut with the debt in it, 9 days after its closing day. Its due day is 24 March, after the next close, and it is never tested: S2 has no mark, and the cycle after S2 begins without one. That cycle is charged by the test of S2, and costs the same: `31,826 × 23 + 31,826 × 8 = 986,606`.

## P10: the same, back after the late cut

Run: `DAYS = 92` (`C = 4`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 15 Feb 12:00. No TICK after 31 Jan 00:00 and before 10 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb, cut 10 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (1 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 0 |
| S3 (1 Apr) | 0 | 0 | 0 | 986,606 | 986 | 32,812 | 2,500 | 3 |

After the TICK at 16 Feb 00:00, LEDGER: `posted_balance` 30,930, `returned_interest` 930, `interest_sum` 433,020, `grace` 1.

`30,930 × 14 = 433,020` for 2 to 15 February. After the close of 1 March the account is that of P9.

## P11: a test that was never made is not made again

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 10 Jan 12:00, back 3 Feb 12:00. No TICK after 1 Jan 00:00 and before 5 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan, cut 5 Jan) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S1 (1 Feb) | 0 | 4,000 | 0 | 0 | 0 | 396,000 | 3,960 | 0 |
| S2 (1 Mar) | 0 | 0 | 3,000 | 11,618,000 | 0 | 403,000 | 7,030 | 3 |

After the TICK at 4 Feb 00:00, payment 0: `state` 2, `marks` 0, `fee_charged` 0.

After the TICK at 4 Feb 00:00, LEDGER: `posted_balance` 400,000, `cycle_late_fee` 0, `grace` 0.

S0 is due on 24 February, when S1 is the last statement. Its test was never made, so the return makes none: no mark, no fee. The fee of S2 is that of S1, whose 3,960 were not paid. At a rate of 0 the sum is kept and costs nothing: `400,000 × 23 = 9,200,000` and `403,000 × 6 = 2,418,000`.

## P12: the next statement is not paid

Run: rate 2,400, `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00; 50,000 at 10 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 3 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 50,000 | 30,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 0 | 0 | 2,359,643 | 1,551 | 82,918 | 3,747 | 3 |

After the TICK at 4 Feb 00:00, payment 0: `interest_added` 1,367.

Without the payment the cycle to 1 February costs `30,000 × 23 = 690,000`, for the purchase `50,000 × 15 = 750,000` from 10 to 24 January, and `80,000 × 8 = 640,000`. The sum is `690,000 + 750,000 + 640,000 = 2,080,000`, which costs 1,367. The purchase was in grace only through the cheque. The next one begins charged: `81,367 × 29 = 2,359,643`. The minimum of S2 is `829 + 1,551 + 1,367 = 3,747`.

## P13: the next statement is paid in full with good money

Run: rate 2,400, `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00; 50,000 at 10 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 3 Feb 12:00; 1: 50,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 50,000 | 30,000 | 0 | 0 | 0 | 50,000 | 2,500 | 0 |
| S2 (1 Mar) | 0 | 50,000 | 0 | 1,809,643 | 1,189 | 32,556 | 2,881 | 2 |

After the TICK at 4 Feb 00:00, payment 0: `interest_added` 1,367.

S1 said that 50,000 by 24 February keep its purchases free of interest, and 50,000 came. The cycle is charged all the same: S0 turned out unpaid, so it began charged, as after any unpaid statement: `81,367 × 18 = 1,464,606` and `31,367 × 11 = 345,037`. An account that never paid S0 has the same figures. The kinder reading of `payments-design.md` §8.4 would spare the 50,000 their 18 days in February: `1,809,643 − 900,000 = 909,643` cent-days, 598.

## P14: a purchase that was in grace anyway

Run: `DAYS = 92` (`C = 4`). Purchases: 30,000 at 5 Feb 12:00. Payments: 0: 30,000 at 10 Feb 12:00, back 3 Mar 12:00; 1: 30,000 at 20 Mar 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S2 (1 Mar) | 30,000 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 (1 Apr) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 4 Mar 00:00, LEDGER: `posted_balance` 30,000, `returned_interest` 0, `interest_sum` 0, `grace` 0.

Nothing was owed on S1. Without the payment the purchase would stand on S2 and be due on 24 March, and it is paid by then. So the return costs nothing.

## P15: a late payment comes back

Run: `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 28 Jan 12:00, back 10 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 780,000 | 780 | 780 | 780 | 3 |
| S2 (1 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 3 |

After the TICK at 11 Feb 00:00, payment 0: `state` 2, `marks` 0, `interest_added` 150.

The cycle was charged `30,000 × 23 + 30,000 × 3 = 780,000` before the payment came. What was charged too little is the rest: `930 − 780 = 150`. The payment was late, so no test of the minimum depended on it.

## P16: good money beside it had paid the statement

Run: late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 10 Jan 12:00; 1: 30,000 at 20 Jan 12:00, back 3 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 60,000 | 0 | 0 | 0 | −30,000 | 0 | 0 |

After the TICK at 3 Feb 00:00, AUTH: `open_to_buy` 1,000,000.

After the TICK at 4 Feb 00:00, AUTH: `open_to_buy` 1,000,000.

After the TICK at 4 Feb 00:00, LEDGER: `posted_balance` 0, `returned_interest` 0, `cycle_late_fee` 0, `grace` 0.

After the TICK at 4 Feb 00:00, payment 1: `state` 2, `held` 30,000, `marks` 0, `interest_added` 0.

The second payment met no debt and was held whole. The room for purchases is the limit before the return and after it.

## P17: two payments, and the first comes back

Run: late fees 3,000 and 4,100, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 10,000 at 10 Jan 12:00, back 27 Jan 12:00; 1: 20,000 at 20 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 310,000 | 310 | 10,310 | 2,500 | 2 |

After the TICK at 28 Jan 00:00, payment 0: `state` 2, `marks` 0, `fee_charged` 0.

What still stands in time, 20,000, meets the minimum: no fee and no `PAST_DUE`. The statement is not paid in full, and 10,000 are missing: `10,000 × 23 + 10,000 × 8 = 310,000`.

## P18: exactly the minimum still stands

Run: late fees 3,000 and 4,100, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 2,500 at 10 Jan 12:00; 1: 27,500 at 20 Jan 12:00, back 27 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 852,500 | 852 | 28,352 | 2,500 | 2 |

`27,500 × 31 = 852,500`.

## P19: one cent less than the minimum

Run: late fees 3,000 and 4,100, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 2,499 at 10 Jan 12:00; 1: 27,501 at 20 Jan 12:00, back 27 Jan 12:00; 2: 5,000 at 27 Jan 13:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 35,000 | 2,500 | 837,531 | 837 | 25,838 | 3,595 | 3 |

After the TICK at 28 Jan 00:00, payment 1: `state` 2, `marks` 2, `fee_charged` 2,500.

The 5,000 came after the due day and do not help the test: 2,499 stood in time. `27,501 × 25 = 687,525` for the time from the cut to 26 January. From the 27th on the account owes `27,501 − 5,000 + 2,500 = 25,001`, for 6 days: `25,001 × 6 = 150,006`.

## P20: two payments of one statement come back together

Run: late fees 3,000 and 4,100, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 10,000 at 10 Jan 12:00, back 27 Jan 13:00; 1: 20,000 at 20 Jan 12:00, back 27 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 2,500 | 945,000 | 945 | 33,445 | 3,779 | 3 |

After the TICK at 28 Jan 00:00, payment 0: `state` 2, `marks` 2, `fee_charged` 2,500.

After the TICK at 28 Jan 00:00, payment 1: `state` 2, `marks` 0, `fee_charged` 0.

One test, one mark and one fee, on the lower number, whichever return came first: `30,000 × 25 + 32,500 × 6 = 945,000`.

## P21: a fee for the minimum of the month before

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 20 Jan 12:00, back 4 Feb 12:00; 1: 12,000 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 400,000 | 0 | 0 | 0 | 0 | 400,000 | 4,000 | 0 |
| S1 (1 Feb) | 0 | 4,000 | 0 | 12,276,000 | 0 | 396,000 | 3,960 | 2 |
| S2 (1 Mar) | 0 | 12,000 | 3,000 | 11,549,000 | 0 | 391,000 | 6,910 | 2 |

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 403,000, `cycle_late_fee` 3,000, `past_due` 0, `cycle_payments` 0.

After the TICK at 5 Feb 00:00, payment 0: `state` 2, `marks` 2, `fee_charged` 3,000.

The fee stands on S2 without `PAST_DUE`, because the minimum of S1 was paid. The slot of the payment names what it is for.

## P22: the fee is no more than the minimum that is due last

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 290,000 at 1 Jan 12:00. Payments: 0: 100,000 at 20 Jan 12:00, back 26 Feb 12:00; 1: 2,500 at 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 290,000 | 0 | 0 | 0 | 0 | 290,000 | 2,900 | 0 |
| S1 (1 Feb) | 0 | 100,000 | 0 | 5,890,000 | 0 | 190,000 | 2,500 | 2 |
| S2 (1 Mar) | 0 | 2,500 | 2,500 | 8,395,000 | 0 | 290,000 | 5,400 | 2 |

After the TICK at 27 Feb 00:00, payment 0: `marks` 2, `fee_charged` 2,500.

The minimum missed was 2,900. The one due immediately before the return was 2,500, and the lesser is the limit. The sum is that of an account that never had the 100,000: `290,000 × 18 = 5,220,000` for 2 to 19 February, `287,500 × 6 = 1,725,000`, and with the fee `290,000 × 5 = 1,450,000` to 1 March. That is `8,395,000`, and 26 February, the day of the return, is the first of the five.

## P23: the same, back before the second due day

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 290,000 at 1 Jan 12:00. Payments: 0: 100,000 at 20 Jan 12:00, back 4 Feb 12:00; 1: 2,500 at 20 Feb 12:00.

After the TICK at 5 Feb 00:00, payment 0: `marks` 2, `fee_charged` 2,900.

The 2,500 are not due yet, so 2,900 is the limit.

## P24: one fee in a cycle, the due test first

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 20 Jan 12:00, back 26 Feb 12:00.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 399,000, `cycle_late_fee` 3,000, `past_due` 1.

After the TICK at 27 Feb 00:00, LEDGER: `posted_balance` 403,000, `cycle_late_fee` 3,000, `past_due` 1.

After the TICK at 27 Feb 00:00, payment 0: `state` 2, `marks` 2, `fee_charged` 0.

The minimum of S0 is recorded as missed, and its fee is given up.

## P25: one fee in a cycle, the return first

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 20 Jan 12:00, back 4 Feb 12:00.

After the TICK at 5 Feb 00:00, LEDGER: `posted_balance` 403,000, `cycle_late_fee` 3,000, `past_due` 0.

After the TICK at 25 Feb 00:00, LEDGER: `posted_balance` 403,000, `cycle_late_fee` 3,000, `past_due` 1.

After the TICK at 5 Feb 00:00, payment 0: `state` 2, `marks` 2, `fee_charged` 3,000.

## P26: the higher fee of a repeat

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 92` (`C = 4`). Purchases: 600,000 at 1 Jan 12:00. Payments: 0: 9,030 at 20 Feb 12:00, back 5 Mar 12:00.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_late_fee` 3,000, `past_due` 1.

After the TICK at 6 Mar 00:00, LEDGER: `posted_balance` 607,100, `cycle_late_fee` 4,100, `past_due` 0.

After the TICK at 6 Mar 00:00, payment 0: `marks` 2, `fee_charged` 4,100, `credited_cycle` 2, `returned_cycle` 3.

S1 carries the fee of January and asks for `6,030 + 3,000 = 9,030`. The return falls into cycle 3, and one of the six statements before that cycle has a fee.

## P27: a return charges a fee to a credit balance

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 20 Jan 12:00, back 3 Feb 12:00; 1: 500,000 at 28 Jan 12:00.

After the TICK at 2 Feb 00:00, LEDGER: `posted_balance` −104,000.

After the TICK at 4 Feb 00:00, LEDGER: `posted_balance` −97,000, `cycle_late_fee` 3,000.

After the TICK at 4 Feb 00:00, payment 0: `marks` 2, `fee_charged` 3,000.

The good money came after the due day of S0, whose 4,000 are missed: `−104,000 + 4,000 + 3,000`.

## P28: the same after the next due day

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 61` (`C = 3`). Purchases: 400,000 at 1 Jan 12:00. Payments: 0: 4,000 at 20 Jan 12:00, back 26 Feb 12:00; 1: 500,000 at 28 Jan 12:00.

After the TICK at 27 Feb 00:00, LEDGER: `posted_balance` −100,000, `cycle_late_fee` 0.

After the TICK at 27 Feb 00:00, payment 0: `marks` 2, `fee_charged` 0.

S1 asked for 0 and is due, so the limit of the fee is 0.

## P29: paying ahead

Run: limit 50,000, `DAYS = 64` (`C = 3`). Purchases: request 50,001 at 5 Jan 12:00; request 50,000 at 6 Jan 12:00. Payments: 0: 80,000 at 3 Jan 12:00.

After the TICK at 4 Jan 00:00, AUTH: `open_to_buy` 50,000.

After the TICK at 4 Jan 00:00, payment 0: `state` 1, `held` 80,000, `credited_day` 21,186.

After the TICK at 7 Jan 00:00, approval 0: `response` 2, `state` 3.

After the TICK at 7 Jan 00:00, approval 1: `response` 1, `state` 1.

After the TICK at 3 Mar 00:00, AUTH: `open_to_buy` 50,000.

After the TICK at 4 Mar 00:00, AUTH: `open_to_buy` 130,000.

The account owed nothing, so the whole payment is held: `50,000 + 80,000 − 80,000`. 3 March is the 60th day after 3 January. A return that arrives on it is still accepted, so the room of 3 March leaves the money out and that of 4 March does not.

## P30: only the part beyond what was owed

Run: limit 50,000, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 45,000 at 3 Jan 12:00.

After the TICK at 4 Jan 00:00, LEDGER: `posted_balance` −15,000.

After the TICK at 4 Jan 00:00, payment 0: `held` 15,000.

After the TICK at 4 Jan 00:00, AUTH: `open_to_buy` 50,000.

The 30,000 that were owed give their room back at once.

## P31: an open hold counts as owed

Run: limit 50,000, `DAYS = 32` (`C = 2`). Purchases: request 20,000 at 2 Jan 12:00. Payments: 0: 20,000 at 3 Jan 12:00.

After the TICK at 4 Jan 00:00, payment 0: `held` 0.

After the TICK at 4 Jan 00:00, AUTH: `open_to_buy` 50,000.

After the TICK at 10 Jan 00:00, AUTH: `open_to_buy` 70,000.

The purchase is approved and not posted yet, and the payment is weighed against it. When the hold expires without a clearing, its 20,000 are a credit that was never held. That is part of the one credit limit that a payment can bring (`payments-design.md` §9.3).

## P32: a payment of a million for a limit of 500

Run: limit 50,000, `DAYS = 32` (`C = 2`). Purchases: 50,000 at 1 Jan 12:00; 50,000 at 3 Jan 12:00; request 50,000 at 4 Jan 12:00; request 1 at 5 Jan 12:00. Payments: 0: 99,999,999 at 2 Jan 12:00, back 5 Jan 13:00.

After the TICK at 3 Jan 00:00, LEDGER: `posted_balance` −99,949,999.

After the TICK at 3 Jan 00:00, payment 0: `held` 99,949,999.

After the TICK at 3 Jan 00:00, AUTH: `open_to_buy` 50,000.

After the TICK at 4 Jan 00:00, AUTH: `open_to_buy` 0.

After the TICK at 5 Jan 00:00, approval 2: `response` 2.

After the TICK at 6 Jan 00:00, approval 3: `response` 2.

After the TICK at 6 Jan 00:00, LEDGER: `posted_balance` 100,000.

After the TICK at 6 Jan 00:00, AUTH: `open_to_buy` −50,000.

One bad payment, one limit more: 100,000 are owed. A rule that caps the room at the limit while the payment is young would find the room full again at every step.

## P33: two bad payments of what is owed

Run: limit 50,000, `DAYS = 32` (`C = 2`). Purchases: 50,000 at 1 Jan 12:00; 50,000 at 3 Jan 12:00; 50,000 at 5 Jan 12:00. Payments: 0: 50,000 at 2 Jan 12:00, back 6 Jan 12:00; 1: 50,000 at 4 Jan 12:00, back 6 Jan 13:00.

After the TICK at 6 Jan 00:00, AUTH: `open_to_buy` 0.

After the TICK at 7 Jan 00:00, LEDGER: `posted_balance` 150,000.

Nothing was held, for each payment met a debt. `50,000 × (1 + 2)`: the bound is reached.

## P34: 43 payments of the greatest amount

Run: limit 50,000, `DAYS = 32` (`C = 2`). Purchases: 1,000 at 1 Jan 12:00. Payments: 0: 1,000 at 2 Jan 12:00; 43 of 99,999,999 from number 1 at 3 Jan 12:00.

After the TICK at 4 Jan 00:00, LEDGER: `posted_balance` −4,299,999,957.

After the TICK at 4 Jan 00:00, AUTH: `open_to_buy` 50,000.

After the TICK at 4 Jan 00:00, payment 43: `state` 1, `held` 99,999,999.

After the TICK at 4 Jan 00:00, payment 55: `refused_count` 0.

`C = 2` gives 55 places, and all 43 have one. They are credited, and no room comes from them.

## P35: a used number with another amount

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 2,500 at 10 Jan 12:00; 0: 4,000 at 12 Jan 12:00; 0: 4,000 at 13 Jan 12:00.

After the TICK at 14 Jan 00:00, LEDGER: `posted_balance` 27,500, `cycle_payments` 2,500.

After the TICK at 14 Jan 00:00, payment 0: `amount` 2,500, `state` 1, `refused_count` 2, `refused_sum` 8,000.

The three accepted records bring `2,500 + 8,000 = 10,500`. 2,500 are credited and 8,000 counted as refused, on the slot where they were sent.

## P36: a used number with the same amount, one second later

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 2,500 at 10 Jan 12:00; 0: 2,500 at 10 Jan 12:00:01. Return of 0: 2,500 of 10 Jan 12:00:01, at 12 Jan 12:00.

After the TICK at 13 Jan 00:00, LEDGER: `posted_balance` 27,500.

After the TICK at 13 Jan 00:00, payment 0: `legs` 1, `state` 1, `refused_count` 1, `refused_sum` 2,500, `returns_refused` 1.

The second payment is another one and is refused. When it comes back, its return names its time, fits no payment that was credited, and leaves the first alone.

## P37: the same record again

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 2,500 at 10 Jan 12:00, again 11 Jan 12:00, again 15 Jan 12:00.

After the TICK at 16 Jan 00:00, LEDGER: `posted_balance` 27,500.

After the TICK at 16 Jan 00:00, payment 0: `state` 1, `refused_count` 0, `refused_sum` 0, `credited_day` 21,193.

## P38: numbers behind the last place

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 54: 600 at 10 Jan 12:00; 55: 700 at 10 Jan 12:00; 65,535: 800 at 11 Jan 12:00. Return of 55: 700 of 10 Jan 12:00, at 12 Jan 12:00.

After the TICK at 13 Jan 00:00, LEDGER: `posted_balance` 29,400.

After the TICK at 13 Jan 00:00, payment 54: `state` 1, `amount` 600.

After the TICK at 13 Jan 00:00, payment 55: `legs` 0, `state` 0, `amount` 0, `refused_count` 2, `refused_sum` 1,500, `returns_refused` 1.

54 is the last number with a place of its own. Slot 55 takes every number from 55 on and credits none.

## P39: ten numbers behind

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 10: 1,000 at 10 Jan 12:00; 0: 2,000 at 11 Jan 12:00.

After the TICK at 12 Jan 00:00, LEDGER: `posted_balance` 27,000.

Versions 3 to 14 credit a payment at most five numbers behind the highest, and lose number 0 here.

## P40: the return comes first

Run: `DAYS = 61` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 9 Jan 12:00, arrives 12 Jan 12:00, back 10 Jan 12:00. The process ends after the CHECKPOINTs of 11 Jan 00:00 and 13 Jan 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 |
| S2 (1 Mar) | 0 | 0 | 0 | 896,970 | 896 | 31,826 | 2,500 | 3 |

After the TICK at 11 Jan 00:00, payment 0: `legs` 2, `amount` 30,000, `state` 0.

After the TICK at 13 Jan 00:00, payment 0: `legs` 3, `state` 2, `credited_day` 21,195, `returned_day` 21,195, `held` 0.

The return waits in the place, also over the end of a process, and the step that credits the payment takes it back.

## P41: a return that waits for another payment

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 3,960 at 12 Jan 12:00. Return of 0: 3,960 of 9 Jan 12:00, at 10 Jan 12:00.

After the TICK at 11 Jan 00:00, payment 0: `legs` 2, `amount` 3,960, `state` 0, `returns_refused` 0.

After the TICK at 13 Jan 00:00, payment 0: `legs` 1, `amount` 3,960, `state` 1, `returns_refused` 1.

After the TICK at 13 Jan 00:00, LEDGER: `posted_balance` 26,040.

The amount is the same and the time is not. The payment takes its place, and the return is counted as refused.

## P42: returned twice, and with another amount

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 5,000 at 10 Jan 12:00, back 12 Jan 12:00, back 13 Jan 12:00; 1: 6,000 at 10 Jan 12:00. Return of 1: 5,999 of 10 Jan 12:00, at 14 Jan 12:00.

After the TICK at 15 Jan 00:00, LEDGER: `posted_balance` 24,000.

After the TICK at 15 Jan 00:00, payment 0: `state` 2, `returns_refused` 1.

After the TICK at 15 Jan 00:00, payment 1: `state` 1, `legs` 1, `returns_refused` 1.

## P43: a return under another account's number

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 5,000 at 10 Jan 12:00. Return to account 1 of 0: 5,000 of 10 Jan 12:00, at 12 Jan 12:00.

After the TICK at 13 Jan 00:00, payment 0: `legs` 1, `state` 1, `returns_refused` 0.

After the TICK at 13 Jan 00:00, account 1 payment 0: `legs` 2, `amount` 5,000, `state` 0.

After the TICK at 13 Jan 00:00, LEDGER: `posted_balance` 25,000.

It waits at account 1, where nothing fits it, and stays to be seen there. It moves no money.

## P44: a record of each kind

With `A = 2`, `N = 4`, `DAYS = 32` and so `C = 2` and `PLACES = 55`, slot 31 is the first place of account 0 and slot 87 that of account 1. The payment number 3 of account 0, 2,500, stamped 10 January 12:00 (`1,831,118,400,000,000,000`), `sequence_id` 7, `record_crc32 = 0xDAEE7D52`:

```
07000000 00000000 0080aead 7b706919
22000000 050001a0 c4090000 00000000
00000000 00000000 527deeda 01000000
00000000 00000000 00000000 00000000
01000000 03000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

Its return, stamped 12 January 12:00 (`1,831,291,200,000,000,000`), `sequence_id` 8, `record_crc32 = 0x12A47F8C`:

```
08000000 00000000 00804cd0 a40d6a19
22000000 140001a0 c4090000 00000000
00000000 00000000 8c7fa412 01000000
00000000 00000000 00000000 00000000
01000000 03000000 0080aead 7b706919
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
00000000 00000000 00000000 00000000
```

## P45: records that are dead letters

| Record | Changed |
|---|---|
| PAYMENT | `domain_id` 35, the place of number 4 |
| PAYMENT | `domain_id` 4, a LEDGER slot |
| PAYMENT | `account_slot` 2 |
| PAYMENT | `payment_number` 4 |
| PAYMENT | byte 70 is 1 |
| PAYMENT | byte 72 is 1 |
| PAYMENT | `primary_value` 0 |
| PAYMENT | `primary_value` 100,000,000 |
| RETURN | `domain_id` 35, the place of number 4 |
| RETURN | `account_slot` 0 |
| RETURN | byte 70 is 1 |
| RETURN | byte 80 is 1 |
| RETURN | `secondary_value` 1 |
| RETURN | `primary_value` 0 |

Each differs from the record of P44 in the one place named, its CRC reckoned anew. Each is dead-lettered with `dlq_reason` 11 and `dlq_op_index` 0 and changes no slot. The return with another time in bytes 72 to 79 is no dead letter: it is accepted and counted as refused.

## P46: a year without a payment

Run: rate 2,400, `DAYS = 367` (`C = 13`). Purchases: 30,000 at 1 Jan 12:00. Payments: none.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 0 | 0 | 930,000 | 611 | 30,611 | 2,500 | 3 |
| S2 (1 Mar) | 0 | 0 | 0 | 887,719 | 583 | 31,194 | 2,500 | 3 |
| S3 (1 Apr) | 0 | 0 | 0 | 967,014 | 635 | 31,829 | 2,500 | 3 |
| S4 (1 May) | 0 | 0 | 0 | 954,870 | 627 | 32,456 | 2,500 | 3 |
| S5 (1 Jun) | 0 | 0 | 0 | 1,006,136 | 661 | 33,117 | 2,500 | 3 |
| S6 (1 Jul) | 0 | 0 | 0 | 993,510 | 653 | 33,770 | 2,500 | 3 |
| S7 (1 Aug) | 0 | 0 | 0 | 1,046,870 | 688 | 34,458 | 2,500 | 3 |
| S8 (1 Sep) | 0 | 0 | 0 | 1,068,198 | 702 | 35,160 | 2,500 | 3 |
| S9 (1 Oct) | 0 | 0 | 0 | 1,054,800 | 693 | 35,853 | 2,500 | 3 |
| S10 (1 Nov) | 0 | 0 | 0 | 1,111,443 | 730 | 36,583 | 2,500 | 3 |
| S11 (1 Dec) | 0 | 0 | 0 | 1,097,490 | 721 | 37,304 | 2,500 | 3 |
| S12 (1 Jan 2029) | 0 | 0 | 0 | 1,156,424 | 760 | 38,064 | 2,500 | 3 |

Charged in all: interest 8,064, late fees 0.

Each cycle from the second on bears the whole balance on each of its days: `30,000 × 31` at 2,400 is 611, `30,611 × 29` is 583, `31,194 × 31` is 635, and so on. The late fees are left out here, to show interest alone. With the fees of `payments-design.md` §7.3 its debt is more than twice as high.

## P47: a bad cheque each month, replaced on the day it comes back

Run: rate 2,400, `DAYS = 367` (`C = 13`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 3 Jan 12:00, back 3 Feb 09:00; 1: 30,611 at 3 Feb 12:00, back 3 Mar 09:00; 2: 31,194 at 3 Mar 12:00, back 3 Apr 09:00; 3: 31,829 at 3 Apr 12:00, back 3 May 09:00; 4: 32,456 at 3 May 12:00, back 3 Jun 09:00; 5: 33,117 at 3 Jun 12:00, back 3 Jul 09:00; 6: 33,770 at 3 Jul 12:00, back 3 Aug 09:00; 7: 34,458 at 3 Aug 12:00, back 3 Sep 09:00; 8: 35,160 at 3 Sep 12:00, back 3 Oct 09:00; 9: 35,853 at 3 Oct 12:00, back 3 Nov 09:00; 10: 36,583 at 3 Nov 12:00, back 3 Dec 09:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (1 Mar) | 0 | 30,611 | 0 | 30,611 | 20 | 20 | 20 | 0 |
| S3 (1 Apr) | 0 | 31,194 | 0 | 31,194 | 20 | 20 | 20 | 0 |
| S4 (1 May) | 0 | 31,829 | 0 | 31,829 | 20 | 20 | 20 | 0 |
| S5 (1 Jun) | 0 | 32,456 | 0 | 32,456 | 21 | 21 | 21 | 0 |
| S6 (1 Jul) | 0 | 33,117 | 0 | 33,117 | 21 | 21 | 21 | 0 |
| S7 (1 Aug) | 0 | 33,770 | 0 | 33,770 | 22 | 22 | 22 | 0 |
| S8 (1 Sep) | 0 | 34,458 | 0 | 34,458 | 22 | 22 | 22 | 0 |
| S9 (1 Oct) | 0 | 35,160 | 0 | 35,160 | 23 | 23 | 23 | 0 |
| S10 (1 Nov) | 0 | 35,853 | 0 | 35,853 | 23 | 23 | 23 | 0 |
| S11 (1 Dec) | 0 | 36,583 | 0 | 36,583 | 24 | 24 | 24 | 0 |
| S12 (1 Jan 2029) | 0 | 0 | 0 | 1,156,424 | 760 | 38,064 | 2,500 | 3 |

After the TICK at 5 Dec 00:00, payment 0: `state` 2, `interest_added` 611.

After the TICK at 5 Dec 00:00, payment 1: `state` 2, `interest_added` 563.

After the TICK at 5 Dec 00:00, payment 2: `state` 2, `interest_added` 615.

After the TICK at 5 Dec 00:00, payment 3: `state` 2, `interest_added` 607.

After the TICK at 5 Dec 00:00, payment 4: `state` 2, `interest_added` 640.

After the TICK at 5 Dec 00:00, payment 5: `state` 2, `interest_added` 632.

After the TICK at 5 Dec 00:00, payment 6: `state` 2, `interest_added` 666.

After the TICK at 5 Dec 00:00, payment 7: `state` 2, `interest_added` 680.

After the TICK at 5 Dec 00:00, payment 8: `state` 2, `interest_added` 670.

After the TICK at 5 Dec 00:00, payment 9: `state` 2, `interest_added` 707.

After the TICK at 5 Dec 00:00, payment 10: `state` 2, `interest_added` 697.

Charged in all: interest 8,064, late fees 0.

Every cheque is for all that is owed, and every statement but the last shows next to nothing. The interest is that of P46 to the cent. It only comes later: on 3 February the 611 of the first cycle, on 3 March 563 of the second cycle's 583, of which only the 20 of 2 February had been charged, and so on.

## P48: a bad cheque each second month

Run: rate 2,400, `DAYS = 367` (`C = 13`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 3 Jan 12:00, back 3 Feb 09:00; 1: 31,194 at 3 Mar 12:00, back 3 Apr 09:00; 2: 32,456 at 3 May 12:00, back 3 Jun 09:00; 3: 33,770 at 3 Jul 12:00, back 3 Aug 09:00; 4: 35,160 at 3 Sep 12:00, back 3 Oct 09:00; 5: 36,583 at 3 Nov 12:00, back 3 Dec 09:00.

After the TICK at 5 Dec 00:00, payment 0: `state` 2, `interest_added` 611.

After the TICK at 5 Dec 00:00, payment 1: `state` 2, `interest_added` 615.

After the TICK at 5 Dec 00:00, payment 2: `state` 2, `interest_added` 640.

After the TICK at 5 Dec 00:00, payment 3: `state` 2, `interest_added` 666.

After the TICK at 5 Dec 00:00, payment 4: `state` 2, `interest_added` 670.

After the TICK at 5 Dec 00:00, payment 5: `state` 2, `interest_added` 697.

Charged in all: interest 8,064, late fees 0.

The cheque of 3 March stands over the close of 1 April and is made good on 3 April with 615, the interest of its cycle but for the 20 that 2 March was charged. No month stays free.

## P49: cheques that come back two closes later

Run: rate 2,400, `DAYS = 367` (`C = 13`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 2 Mar 09:00; 1: 31,194 at 20 Mar 12:00, back 2 May 09:00; 2: 369 at 20 Apr 12:00, back 2 Jun 09:00; 3: 32,084 at 20 May 12:00, back 2 Jul 09:00; 4: 759 at 20 Jun 12:00, back 2 Aug 09:00; 5: 33,005 at 20 Jul 12:00, back 2 Sep 09:00; 6: 1,171 at 20 Aug 12:00, back 2 Oct 09:00; 7: 33,979 at 20 Sep 12:00, back 2 Nov 09:00; 8: 1,606 at 20 Oct 12:00, back 2 Dec 09:00.

After the TICK at 5 Dec 00:00, payment 0: `state` 2, `interest_added` 1,194.

After the TICK at 5 Dec 00:00, payment 1: `state` 2, `interest_added` 890.

After the TICK at 5 Dec 00:00, payment 2: `state` 2, `interest_added` 11.

After the TICK at 5 Dec 00:00, payment 3: `state` 2, `interest_added` 913.

After the TICK at 5 Dec 00:00, payment 4: `state` 2, `interest_added` 22.

After the TICK at 5 Dec 00:00, payment 5: `state` 2, `interest_added` 961.

After the TICK at 5 Dec 00:00, payment 6: `state` 2, `interest_added` 33.

After the TICK at 5 Dec 00:00, payment 7: `state` 2, `interest_added` 966.

After the TICK at 5 Dec 00:00, payment 8: `state` 2, `interest_added` 45.

Charged in all: interest 8,064, late fees 0.

The first cheque comes back on 2 March and brings both cycles at once: `611 + 583 = 1,194`. The next one is written for what is owed on 20 March, the last on 20 October for what the cheque before it left open.

## P50: a restart between the credit and the return

Run: `DAYS = 61` (`C = 3`). Purchases: 300,000 at 1 Jan 12:00. Payments: 0: 300,000 at 20 Jan 12:00, back 5 Feb 12:00. The process ends after the CHECKPOINTs of 26 Jan 00:00 and 6 Feb 00:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 300,000 | 0 | 0 | 0 | 0 | 300,000 | 3,000 | 0 |
| S1 (1 Feb) | 0 | 300,000 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (1 Mar) | 0 | 0 | 0 | 8,969,700 | 8,969 | 318,269 | 21,451 | 2 |

This is P3. Everything that the return needs, the figures of the days and what was missing on S0, is in the table; the table at every CHECKPOINT and the outputs are those of P3.

## P51: something was missing already

Run: `DAYS = 37` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 10,000 at 20 Jan 12:00; 1: 15,000 at 21 Jan 12:00, back 5 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 25,000 | 0 | 155,000 | 155 | 5,155 | 2,500 | 2 |

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 20,620, `returned_interest` 465, `interest_sum` 82,480, `grace` 1.

After the TICK at 6 Feb 00:00, payment 1: `state` 2, `marks` 0, `interest_added` 465.

With both payments 5,000 were missing on the due day: `5,000 × 23 + 5,000 × 8 = 155,000`. Without the second one 20,000 are missing, not the 15,000 that came back: `20,000 × 23 + 20,000 × 8 = 620,000`, and `620 − 155 = 465`. The first payment alone is more than the minimum, so no minimum is missed. The four days from 2 to 5 February bear `20,620 × 4 = 82,480`.

## P52: an account in credit

Run: `DAYS = 37` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 20 Jan 12:00, back 5 Feb 12:00; 1: 10,000 at 21 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 40,000 | 0 | 0 | 0 | −10,000 | 0 | 0 |

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 20,620, `returned_interest` 620, `interest_sum` 82,480, `grace` 1.

After the TICK at 6 Feb 00:00, payment 0: `state` 2, `marks` 0, `interest_added` 620.

The kept balance of each day from 21 January on is −10,000, and the return makes it 20,000. Kept as 0 it would become 30,000. 20,000 were missing on the due day: `20,000 × 23 + 20,000 × 8 = 620,000`, and then `20,620 × 4 = 82,480`.

## P53: a step in the middle of a day

Run: `DAYS = 37` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00; 10,000 at 26 Jan 03:00. Payments: 0: 30,000 at 20 Jan 12:00, back 5 Feb 12:00. The TICK of 26 Jan 00:00 comes at 26 Jan 06:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 10,000 | 30,000 | 0 | 0 | 0 | 10,000 | 2,500 | 0 |

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 41,000, `returned_interest` 1,000, `interest_sum` 164,000, `grace` 1.

After the TICK at 6 Feb 00:00, payment 0: `state` 2, `marks` 2, `interest_added` 1,000.

The step of 06:00 closes 25 January and posts a purchase of the 26th. The kept balance of the 25th leaves it out: `30,000 × 23 + 30,000 + 40,000 × 7 = 1,000,000`. From 2 to 5 February `41,000 × 4 = 164,000`.

## P54: replaced on the due day

Run: `DAYS = 32` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 30,000 at 10 Jan 12:00, back 12 Jan 12:00; 1: 30,000 at 24 Jan 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 60,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 25 Jan 00:00, payment 1: `state` 1, `held` 0, `credited_day` 21,207.

The credit counts on 24 January, the last day on which it is in time. The account has paid S0 in full by good money and keeps its grace.

## P55: two returns in one step, and one brings the interest

Run: `DAYS = 37` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 1: 30,000 at 20 Jan 12:00, back 5 Feb 12:00; 0: 5,000 at 5 Feb 12:00, back 5 Feb 13:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 30,930, `cycle_payments` 5,000, `returned_interest` 930, `interest_sum` 123,720, `grace` 1.

After the TICK at 6 Feb 00:00, payment 0: `state` 2, `marks` 0, `credited_cycle` 2, `returned_cycle` 2, `held` 0, `interest_added` 0.

After the TICK at 6 Feb 00:00, payment 1: `state` 2, `marks` 2, `credited_cycle` 1, `returned_cycle` 2, `interest_added` 930.

`30,000 × 31 = 930,000` for the cycle to 1 February, and `30,930 × 4 = 123,720` since. Payment 0 has the lower number, but it came and went in one step and cost nothing. The interest stands on payment 1.

## P56: the lowest number has the added interest, not the payment credited first

Run: `DAYS = 65` (`C = 3`). Purchases: 30,000 at 1 Jan 12:00. Payments: 1: 1,000 at 3 Feb 12:00, back 5 Mar 12:00; 0: 29,000 at 10 Feb 12:00, back 5 Mar 13:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 |
| S2 (1 Mar) | 0 | 30,000 | 0 | 259,970 | 259 | 1,189 | 1,189 | 2 |

After the TICK at 6 Mar 00:00, LEDGER: `posted_balance` 31,826, `returned_interest` 637, `interest_sum` 127,304, `grace` 1, `past_due` 0.

After the TICK at 6 Mar 00:00, payment 0: `state` 2, `marks` 2, `credited_day` 21,224, `credited_cycle` 2, `returned_cycle` 3, `interest_added` 637.

After the TICK at 6 Mar 00:00, payment 1: `state` 2, `marks` 0, `credited_day` 21,217, `credited_cycle` 2, `returned_cycle` 3, `interest_added` 0.

S2 had `30,930 + 29,930 × 7 + 930 × 21 = 259,970`. Without the two payments it has `30,930 × 29 = 896,970`, 896, and 896 less 259 is 637. Payment 1 was credited a week earlier, and payment 0 has the lower number. From 2 to 5 March `31,826 × 4 = 127,304`.

## P57: an account opened late in the run

Run: opened 10 Apr 12:00, `DAYS = 109` (`C = 4`). Purchases: 30,000 at 15 Apr 12:00. Payments: 0: 10,000 at 16 Apr 12:00, back 18 Apr 12:00.

After the TICK at 18 Apr 00:00, LEDGER: `posted_balance` 20,000, `interest_sum` 90,000, `grace` 0, `cycles_closed` 0.

After the TICK at 19 Apr 00:00, LEDGER: `posted_balance` 30,000, `interest_sum` 120,000, `grace` 0, `returned_interest` 0.

The first cycle of the account has 109 days up to 18 April, and HISTORY has 92. The purchase is in the kept `purchases` of 15 to 18 April: `30,000 × 4 = 120,000`. The slots of 14, 15 and 16 January hold 15, 16 and 17 April by then. A program that adds up the whole cycle from 1 January counts these three days twice and has `30,000 × 7 = 210,000`.

## P58: the day of the credit counts, not that of the time stamp

Run: `DAYS = 51` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 10,000 at 5 Feb 12:00, arrives 12 Feb 12:00, back 20 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 0 | 0 | 930,000 | 930 | 30,930 | 2,500 | 3 |

After the TICK at 20 Feb 00:00, LEDGER: `posted_balance` 20,930, `interest_sum` 476,740.

After the TICK at 21 Feb 00:00, LEDGER: `posted_balance` 30,930, `interest_sum` 587,670, `returned_interest` 0, `grace` 1.

After the TICK at 21 Feb 00:00, payment 0: `state` 2, `credited_day` 21,226, `returned_day` 21,234, `interest_added` 0.

The payment lowered the days from 12 February on: `30,930 × 10 + 20,930 × 8 = 476,740`. The return raises the same days: `30,930 × 19 = 587,670`. Raised from 5 February on, the days would give `587,670 + 10,000 × 7 = 657,670`.

## P59: a fee six statements back makes the higher amount, one seven back does not

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 426` (`C = 15`). Purchases: 600,000 at 1 Jan 12:00. Payments: 0: 10,000 at 10 Feb 12:00; 1: 10,000 at 10 Mar 12:00; 2: 10,000 at 10 Apr 12:00; 3: 10,000 at 10 May 12:00; 4: 10,000 at 10 Jun 12:00; 5: 10,000 at 10 Jul 12:00, back 26 Jul 12:00; 6: 10,000 at 10 Aug 12:00; 7: 10,000 at 10 Sep 12:00; 8: 10,000 at 10 Oct 12:00; 9: 10,000 at 10 Nov 12:00; 10: 10,000 at 10 Dec 12:00; 11: 10,000 at 10 Jan 2029 12:00.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 603,000, `cycle_late_fee` 3,000, `past_due` 1, `cycles_closed` 1.

After the TICK at 27 Jul 00:00, LEDGER: `posted_balance` 557,100, `cycle_late_fee` 4,100, `past_due` 1, `cycles_closed` 7.

After the TICK at 27 Jul 00:00, payment 5: `state` 2, `marks` 2, `fee_charged` 4,100.

After the TICK at 25 Feb 2029 00:00, LEDGER: `posted_balance` 500,100, `cycle_late_fee` 3,000, `past_due` 1, `cycles_closed` 14.

The first fee stands on S1. In July seven statements are cut, and S1 is the sixth from the end: the return brings the higher amount, on S7. In February 2029 fourteen are cut, and S7 is the seventh from the end: the due test brings the first amount. Between them each payment is at least the minimum: `603,000 / 100 + 3,000 = 9,030` in February and `557,100 / 100 + 4,100 = 9,671` in August, the two highest. The limits are higher than the fees: `600,000 / 100 = 6,000`, `553,000 / 100 = 5,530` and `497,100 / 100 = 4,971`.

## P60: the same, with the due test in July and the return in February

Run: rate 0, late fees 3,000 and 4,100, `DAYS = 426` (`C = 15`). Purchases: 600,000 at 1 Jan 12:00. Payments: 0: 10,000 at 10 Feb 12:00; 1: 10,000 at 10 Mar 12:00; 2: 10,000 at 10 Apr 12:00; 3: 10,000 at 10 May 12:00; 4: 10,000 at 10 Jun 12:00; 5: 10,000 at 10 Aug 12:00; 6: 10,000 at 10 Sep 12:00; 7: 10,000 at 10 Oct 12:00; 8: 10,000 at 10 Nov 12:00; 9: 10,000 at 10 Dec 12:00; 10: 10,000 at 10 Jan 2029 12:00; 11: 10,000 at 10 Feb 2029 12:00, back 26 Feb 2029 12:00.

After the TICK at 25 Jul 00:00, LEDGER: `posted_balance` 557,100, `cycle_late_fee` 4,100, `past_due` 1, `cycles_closed` 7.

After the TICK at 26 Feb 2029 00:00, LEDGER: `posted_balance` 487,100, `cycle_late_fee` 0, `past_due` 0.

After the TICK at 27 Feb 2029 00:00, LEDGER: `posted_balance` 500,100, `cycle_late_fee` 3,000, `past_due` 1, `cycles_closed` 14.

After the TICK at 27 Feb 2029 00:00, payment 11: `state` 2, `marks` 2, `fee_charged` 3,000.

The two tests read the same six statements, whichever of them finds the minimum unpaid.

## P61: a sum of refused payments above 32 bits

Run: rate 0, `DAYS = 32` (`C = 2`). Purchases: 1,000 at 1 Jan 12:00. Payments: 0: 1,000 at 2 Jan 12:00; 43 of 99,999,999 from number 55 at 3 Jan 12:00.

After the TICK at 4 Jan 00:00, payment 55: `refused_count` 43, `refused_sum` 4,299,999,957, `state` 0, `legs` 0.

After the TICK at 4 Jan 00:00, LEDGER: `posted_balance` 0, `cycle_payments` 1,000.

`PLACES` is 55, so the numbers 55 to 97 have the last place in common. `43 × 99,999,999 = 4,299,999,957` is above `2^32`.

## P62: two returns in one cycle, and each adds its interest

Run: `DAYS = 39` (`C = 2`). Purchases: 30,000 at 1 Jan 12:00. Payments: 0: 10,000 at 20 Jan 12:00, back 5 Feb 12:00; 1: 20,000 at 21 Jan 12:00, back 8 Feb 12:00.

| Statement | `purchases` | `payments` | `late_fee` | `interest_sum` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|---|
| S0 (1 Jan) | 30,000 | 0 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (1 Feb) | 0 | 30,000 | 0 | 0 | 0 | 0 | 0 | 0 |

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 10,310, `returned_interest` 310, `interest_sum` 41,240, `grace` 1.

After the TICK at 9 Feb 00:00, LEDGER: `posted_balance` 30,930, `returned_interest` 930, `interest_sum` 216,510, `grace` 1.

After the TICK at 9 Feb 00:00, payment 0: `state` 2, `marks` 0, `interest_added` 310.

After the TICK at 9 Feb 00:00, payment 1: `state` 2, `marks` 2, `interest_added` 620.

The first return leaves 10,000 missing: `10,000 × 23 + 10,000 × 8 = 310,000`. The second makes it 30,000: `30,000 × 31 = 930,000`, 930, of which 310 are charged already. `30,930 × 7 = 216,510` from 2 to 8 February.
