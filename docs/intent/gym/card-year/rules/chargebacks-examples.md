# rules — Worked Examples of Chargebacks

Specs: `chargebacks-specs.md`. Design: `chargebacks-design.md`. Every value follows from the requirement lines; no example adds a rule.

| Examples | Show |
|---|---|
| RB1 to RB3 | an order for a dispute: silence, an answer on the last day, an answer one window later |
| RB4 to RB12 | want of approval: silence, an answer, a part taken again; what the due day asks for, with grace and the minimum to the cent; the last day before, on and after the due day |
| RB13, RB14 | the last day to send, on both sides |
| RB15 to RB19 | missing TICKs across a last day, an order that waits, a restart with an exchange in flight |
| RB20 | an exchange that three due tests meet |
| RB21 to RB32 | what can be contested, to the cent: tips, stand-in, late claims and good standing, a part after the final one, the term of an approval, a reversal |
| RB33 to RB36 | answers and orders that do not fit, two grounds for one purchase, money that is held already |
| RB37 to RB42 | a purchase that is both contested and disputed, in six orders |
| RB43 to RB46 | the new part of a credit, and a later claim that looks back |
| RB47 to RB51 | records, one place, bytes, the comparison with version 11, run parameters |
| RB52 to RB56 | an answer above its order beside another exchange; a denied claim after a partial answer; a claim after a part has come back; two amounts held on one due day; a chargeback for a dispute on a due day |
| RB57 to RB61 | a withdrawn claim made again; a late part on a due day after a missed one; two parts of one cycle in one credit; a purchase reversed in full and claimed; an order one cent above each bound |
| RB62 to RB67 | a chargeback beside two claims about one part, open together or one after the other; a claim above what an open chargeback leaves; a claim made and credited after a due day whose step it is in; a withdrawn claim that was credited in full; a credit before the cut of a statement on whose due day the purchase is contested |

`chargebacks-refunds-examples.md` and `chargebacks-acquirers-examples.md` have the examples in which a merchant refund or a bank's position is part of the case.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 23`, `A = 2`, `N = 8`, `I = 4`, `D = 8`, `H = 16`, `HOLD_DAYS = 7`, `SEND_DAYS = 60`, `ANSWER_DAYS = 30`, `TIP_PERCENT = 30`, `START_DAY = 21,184` (1 January 2028), `DAYS = 61`, late fees 3,000 (first) and 4,100 (repeat).
- A TICK stands at 00:00 of every day from 2 January to the end of the range, with a CHECKPOINT after it. All times are UTC.
- Account 0 is opened at the start of the range with cycle day 1, the *limit* that "Run" names, 99,999,999 without one, and the *rate* that it names. At 7,300, which is 73%, 500 cent-days cost one cent. Account 1 is not opened.
- "Purchase `n` of `x`" is a request for `x` (`AUTH_DECIDE`, `AUTH_RECORD`) and its `CLEARING` as part 0 and final, all at the time named. "Request" is the two records alone, "no record" leaves the `AUTH_RECORD` out, and "declined" sends the request to another issuer. "Part `k` of purchase `n`" is a `CLEARING` with `more` 1, and with "the last" one with `more` 0. A part without a request before it is of a purchase that nobody asked for. "Reversal of request `n`, `x`" is a `REVERSAL` that names the total `x`.
- "Chargeback `k`" and "answer `k`" are a `CHARGEBACK` and a `SECOND_PRESENTMENT` for place `k` of account 0. "Dispute `j`" is `reason` 1 with the DISPUTE slot `j` of the account, "no approval" is `reason` 2. Claims, verdicts and payments are written as in `disputes-examples.md`.

**How to read the tables.** Amounts are cents. "S`c`" is `statement(0, c)`; *interest* is not a field, it is `interest_sum × rate / 3,650,000`, truncated. `flags` of a statement is `PAST_DUE` + 2 × `NO_GRACE` + 4 × `IN_DISPUTE`; of a purchase `NO_APPROVAL` + 2 × `OVER_CLEARED` + 4 × `AFTER_END` + 64 × `FINAL_COMPLETE`. `marks` is `ANSWER_LATE` + 2 × `ANSWER_ABOVE` + 4 × `ANSWER_ELSEWHERE` + 8 × `AFTER_TEST`. *Left out* names, in the order of the three places, what a due test left out and the statement it was left out of. Days are written as dates; "—" is 0 in a place where no day was set. With these dates S0 is cut on 2 January and due on 24 January, S1 on 2 and 24 February, S2 on 2 and 24 March. "At the end" is after the last record.

## RB1: a dispute, recovered in silence

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, dispute 0 |
| 10 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

After the TICK at 6 Jan 00:00, chargeback 0: `state` 1, `answer_by` 34, `ended_day` 0.

The order is applied on 5 January, day 4 of the range, so the last day for an answer is day `4 + 30 = 34`, 4 February. The step that closes that day ends the exchange. The merchant's side has given up 60,000 and the cardholder has 60,000 from the dispute: `60,000 − 60,000 = 0` are credited. For the account nothing happens after 4 January.

## RB2: the same, answered on the last day

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, dispute 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 4 Feb 23:59 | answer 0: purchase 0, 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The step of 5 February 00:00 takes the answer before it closes 4 February. The cardholder keeps the credit, and the issuer bears 60,000.

## RB3: one window later

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, dispute 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 5 Feb 00:01 | answer 0: purchase 0, 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 1 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The exchange ended in the step before. The answer gets a mark and moves nothing.

## RB4: a purchase that nobody asked for, contested in silence

Run: rate 0.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0, 60,000 of S1 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 0 | 60,000 | 0 | 65 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `cycle_late_fee` 0, `grace` 0, `interest_sum` 0.

After the TICK at 25 Jan 00:00, LEDGER: `posted_balance` 60,000, `past_due` 0, `cycle_late_fee` 0, `grace` 0.

On 24 January the exchange is open and all 60,000 stood on S0: `0 + min(60,000, 60,000) − 0 = 60,000` are left out, and S0 asks for 0. On 4 February `60,000 − 0 = 60,000` are credited, all of it old. On 24 February the credit is what S1 is lower by: `60,000 + min(0, 0) − 0 = 60,000`.

## RB5: the same, answered before the due day

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 20 Jan 12:00 | answer 0: purchase 0, 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 62,500 | 3,125 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 60,000 | 0 | 0 | 4 Feb | 20 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 62,500, `past_due` 0, `grace` 1, `interest_sum` 812,500.

The exchange has ended on 24 January, so S0 asks for all of it again, and nobody paid: the fee is the minimum, 2,500. S1 asks for `625 + 2,500 = 3,125`. The sum is `13 × 62,500` from 2 to 14 February.

## RB6: a part of it taken again

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 20 Jan 12:00 | answer 0: purchase 0, 25,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 27,500 | 2,775 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 35,000 | 0 | 4 Feb | 20 Jan | 1 | 0 | 35,000 of S0 |

LEDGER at the end: `posted_balance` 27,500, `past_due` 0, `grace` 1, `interest_sum` 357,500.

`60,000 − 25,000 = 35,000` are given up and credited. S0 asks for `60,000 − 35,000 = 25,000`, so for 2,500, and the fee is 2,500. The new balance is `60,000 − 35,000 + 2,500 = 27,500`, its minimum `275 + 2,500 = 2,775`, the sum `13 × 27,500`.

## RB7: paid what nobody questions

Run: rate 7,300, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

S0 asks for `100,000 − 60,000 = 40,000` and gets it. Grace stays, and no interest is charged on any day.

## RB8: one cent less

Run: rate 7,300, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 39,999 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 39,999 | 0 | 3,720 | 63,721 | 4,357 | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 3,721, `past_due` 0, `grace` 1, `interest_sum` 168,373.

The minimum is met and the 40,000 are not, so grace is lost. The contested amount was owed on every day and bears interest: `60,001 × 23 = 1,380,023` for the days from the cut, `60,001 × 8 = 480,008` to 1 February, together `1,380,023 + 480,008 = 1,860,031`, which is 3,720. The credit of 4 February leaves `63,721 − 60,000 = 3,721`: the interest stays. The running sum is `2 × 63,721 + 11 × 3,721 = 168,373`, for the day of the credit is already without it.

## RB9: a minimum of what is left

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 1,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 61,000 | 0 | 0 | 0 | 61,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 1,000 | 0 | 62,000 | 2,500 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 2,000, `past_due` 0, `grace` 1, `interest_sum` 146,000.

After the TICK at 25 Jan 00:00, LEDGER: `past_due` 1, `cycle_late_fee` 1,000, `grace` 2.

S0 asks for 1,000, and the minimum is no more than that. The fee is at most the minimum that was missed. S1 has `620 + 1,000`, less than 2,500. The sum is `2 × 62,000 + 11 × 2,000`.

## RB10: contested only after the due day

Run: rate 0.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 26 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 62,500 | 3,125 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 2,500 | 0 | 5,000 | 2,550 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 25 Feb | 25 Feb | 2 | 8 | 60,000 of S1 |

LEDGER at the end: `posted_balance` 5,000, `past_due` 0, `grace` 1, `interest_sum` 0.

Nothing was open on 24 January: the fee is 2,500, and no rule of this version takes it back. S1 asks for `62,500 − 60,000 = 2,500` on 24 February and nobody pays: a second miss, but the fee is at most those 2,500. The exchange ends on 25 February, after the test of S1, so the credit has the mark `AFTER_TEST`. S2 is `62,500 + 2,500 − 60,000 = 5,000`, with a minimum of `50 + 2,500`.

## RB11: the last day is the due day

Run: rate 7,300, `DAYS = 45`, `ANSWER_DAYS = 19`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 24 Jan | 24 Jan | 1 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The exchange ends first on 24 January and the test of S0 comes after it. The credit is in time for it, as a payment of that day is.

## RB12: the last day is the day after it

Run: rate 7,300, `DAYS = 45`, `ANSWER_DAYS = 20`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 25 Jan | 25 Jan | 1 | 8 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The amount is open at the test and comes back a day later. The cardholder stands where RB11 has him: a day of the merchant's silence decides nothing about grace.

## RB13: the last day to send, after a dispute

Run: rate 0, `DAYS = 90`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Jan 12:00 | claim 1: purchase 1, 40,000, not as agreed, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 4 Jan 12:00 | verdict 1: upheld 40,000 |
| 4 Mar 23:59 | chargeback 0: purchase 0, 60,000, dispute 0 |
| 5 Mar 00:01 | chargeback 1: purchase 1, 40,000, dispute 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |
| 1 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 3 Apr | — | 0 | 0 | 0 |
| 1 | 6 `REFUSED_LATE` | 40,000 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Both credits are of 4 January, day 3. Day `3 + 60 = 63` is 4 March, over a leap day. The first order is taken by the step that closes 4 March, the second by one whose first day is 5 March. The run ends with the first exchange open.

## RB14: the last day to send, for want of approval

Run: rate 0, `DAYS = 65`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | part 0 of purchase 1, 40,000, the last |
| 1 Mar 23:59 | chargeback 0: purchase 0, 60,000, no approval |
| 2 Mar 00:01 | chargeback 1: purchase 1, 40,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 102,500 | 3,525 | 3 |
| S2 (closes 1 Mar) | 0 | 0 | 3,525 | 0 | 106,025 | 4,585 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 31 Mar | — | 0 | 0 | 0 |
| 1 | 6 `REFUSED_LATE` | 40,000 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 106,025, `past_due` 0, `grace` 1, `interest_sum` 424,100.

Both were posted by the step of 2 January 00:00, which closed 1 January. The second before that step lies on 1 January, day 0, and day 60 is 1 March. The fees are those of a bill that nobody pays: 2,500, then `1,025 + 2,500 = 3,525`; the third minimum is `1,060 + 3,525 = 4,585`. The sum is `4 × 106,025`.

## RB15: an order found behind missing TICKs

Run: rate 0, `DAYS = 70`. No TICK after 4 Mar 00:00 and before 7 Mar 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 6 Mar 12:00 | chargeback 0: purchase 0, 60,000, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 5 Apr | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The step of 7 March closes 4, 5 and 6 March. It is the one that closes the last day for the order, 4 March, so the order is in time whatever its timestamp says. It is applied on the last day of the step, and the answer has 30 days from 6 March.

## RB16: an answer found behind missing TICKs

Run: rate 0, `DAYS = 45`. No TICK after 4 Feb 00:00 and before 7 Feb 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 6 Feb 12:00 | answer 0: purchase 0, 25,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 35,000 | 0 | 4 Feb | 6 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 25,000, `past_due` 0, `grace` 0, `interest_sum` 0.

The step of 7 February closes 4 February, the last day for the answer, and takes the answer first. The exchange ends on the last day of that step.

## RB17: silence behind missing TICKs

Run: rate 7,300, `DAYS = 45`. No TICK after 3 Feb 00:00 and before 7 Feb 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 6,240 | 108,740 | 9,827 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 48,740, `past_due` 0, `grace` 1, `interest_sum` 753,620.

S0 asks for 40,000, its minimum is missed, and the fee is 2,500. The sum of the cycle is `100,000 × 23 + 102,500 × 8 = 3,120,000`, 6,240; S1 is `100,000 + 2,500 + 6,240 = 108,740` and asks for `1,087 + 2,500 + 6,240 = 9,827`. One step closes 3 to 6 February. The exchange ends on the 4th and not on the last day of the step: 2 and 3 February have `108,740 × 2 = 217,480`, 4 to 14 February `48,740 × 11 = 536,140`, together `217,480 + 536,140 = 753,620`.

## RB18: an order waits for a dispute that lapses, over a restart

Run: rate 0, `DAYS = 95`. The process ends after the CHECKPOINT of 10 Jan 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 4 |
| S3 (closes 1 Apr) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 5 `LAPSED` | 60,000 | 60,000 | 0 | 0 | 1 Apr | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 1 May | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

After the TICK at 10 Jan 00:00, chargeback 0: `legs` 1, `amount` 60,000, `state` 0, `answer_by` 0.

The issuer says nothing, and the dispute lapses on 1 April, the end of the second complete cycle. No record comes on that day. The order that has waited since January is applied on the same closed day, after the lapse, and the answer has until day `91 + 30 = 121`, 1 May. A program that looks only at slots with new records would apply it after a restart and not without one.

## RB19: an open exchange over a restart

Run: rate 0. The process ends after the CHECKPOINT of 20 Jan 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0, 60,000 of S1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The values are those of RB4. The last day stands in the slot, so the 30 days do not begin again.

## RB20: three due tests

Run: rate 0, `DAYS = 90`, `ANSWER_DAYS = 50`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 23 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 13 Mar | 13 Mar | 3 | 0 | 60,000 of S0, 60,000 of S1, 60,000 of S2 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Day `22 + 50 = 72` is 13 March. The exchange is open on 24 January and on 24 February, and its credit falls into the cycle that is tested on 24 March. With the longest time for an answer three tests is the most that one exchange can meet.

## RB21: what can be contested, to the cent

Run: rate 0, `DAYS = 10`.

| Time | Record |
|---|---|
| 1 Jan 09:00 | request 0 of 10,000 |
| 1 Jan 12:00 | part 0 of purchase 0, 13,000, the last |
| 1 Jan 09:00 | request 1 of 10,000 |
| 1 Jan 12:00 | part 0 of purchase 1, 13,001, the last |
| 1 Jan 09:00 | request 2 of 10,000 |
| 1 Jan 12:00 | part 0 of purchase 2, 13,001, the last |
| 1 Jan 09:00 | request 3 of 50,000, declined |
| 1 Jan 12:00 | part 0 of purchase 3, 50,000, the last |
| 1 Jan 09:00 | request 4 of 50,000, declined |
| 1 Jan 12:00 | part 0 of purchase 4, 50,000, the last |
| 1 Jan 09:00 | request 5 of 50,000 |
| 1 Jan 09:00 | request 6 of 20,000, no record |
| 1 Jan 12:00 | part 0 of purchase 6, 20,000, the last |
| 1 Jan 09:00 | request 7 of 20,000, no record |
| 1 Jan 12:00 | part 0 of purchase 7, 20,000, the last |
| 4 Jan 12:00 | record of request 7 of 20,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 3,000, no approval |
| 5 Jan 12:00 | chargeback 1: purchase 1, 3,001, no approval |
| 5 Jan 12:00 | chargeback 2: purchase 2, 3,002, no approval |
| 5 Jan 12:00 | chargeback 3: purchase 3, 50,000, no approval |
| 5 Jan 12:00 | chargeback 4: purchase 4, 50,001, no approval |
| 5 Jan 12:00 | chargeback 5: purchase 5, 50,000, no approval |
| 5 Jan 12:00 | chargeback 6: purchase 6, 20,000, no approval |
| 5 Jan 12:00 | chargeback 7: purchase 7, 20,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 179,002 | 0 | 0 | 0 | 179,002 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `REFUSED_NO_RIGHT` | 3,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 3,001 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 2 | 7 `REFUSED_TOO_MUCH` | 3,002 | 0 | 0 | — | — | 0 | 0 | 0 |
| 3 | 1 `OPEN` | 50,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 4 | 7 `REFUSED_TOO_MUCH` | 50,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 5 | 5 `REFUSED_NO_RIGHT` | 50,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 6 | 1 `OPEN` | 20,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 7 | 5 `REFUSED_NO_RIGHT` | 20,000 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 179,002, `grace` 0.

Purchase 0 was claimed 30% above its approval: `3,000 × 100 = 10,000 × 30` is not more, so nothing can be contested. One cent more and the whole excess can, 3,001. Purchases 3 and 4 were declined: all of the 50,000. Purchase 5 is approved and not claimed yet, so nothing is posted. The record of request 6 was lost: 20,000, and the issuer, who may be wrong here, cannot know it. That of request 7 came before the order: nothing, although `NO_APPROVAL` stays on the slot.

## RB22: a stand-in approval

Run: rate 0, `DAYS = 10`.

| Time | Record |
|---|---|
| 1 Jan 09:00 | request 0 of 20,000, no record |
| 1 Jan 12:00 | part 0 of purchase 0, 20,000, the last |
| 1 Jan 09:00 | request 1 of 20,000, no record |
| 1 Jan 12:00 | part 0 of purchase 1, 20,000, the last |
| 4 Jan 12:00 | report of a stand-in approval of request 0 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 20,000, no approval |
| 5 Jan 12:00 | chargeback 1: purchase 1, 20,000, no approval |
| 6 Jan 12:00 | report of a stand-in approval of request 1 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 40,000 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `REFUSED_NO_RIGHT` | 20,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 20,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 40,000, `grace` 0.

The report sets bit 2 of `legs`. The record that carries it belongs to version 6; here the bit is set in the table between two records. The issuer answers for what the network approved in its place, so the first order finds no right, although the record with the approved amount has not come. The second was judged before the report came and stays: the merchant's bank has 30 days to say so.

## RB23: a late claim that the account cannot honour

Run: rate 0, limit 50,499, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 5 Jan 12:00 | request 1 of 18,000 |
| 5 Feb 12:00 | part 0 of purchase 1, 18,000, the last |
| 6 Feb 12:00 | chargeback 0: purchase 1, 18,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 32,500 | 2,825 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 18,000 | 0 | 0 | 7 Mar | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 18,000 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 0, `grace` 1, `interest_sum` 602,500.

After the TICK at 5 Feb 00:00, AUTH: `open_to_buy` 17,999.

The hold of the request ended on 13 January. On 5 February the ledger's mark is clear, for S1 has been cut and not tested. The last test was that of S0, and it failed: S1 carries `PAST_DUE`. `50,499 − 32,500 = 17,999` are free, one cent too few. Both conditions fail, and the claim can be contested in full. The sum is `3 × 32,500 + 10 × 50,500`.

## RB24: one cent more room

Run: rate 0, limit 50,500, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 5 Jan 12:00 | request 1 of 18,000 |
| 5 Feb 12:00 | part 0 of purchase 1, 18,000, the last |
| 6 Feb 12:00 | chargeback 0: purchase 1, 18,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 32,500 | 2,825 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `REFUSED_NO_RIGHT` | 18,000 | 0 | 0 | — | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 0 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 0, `grace` 1, `interest_sum` 602,500.

After the TICK at 5 Feb 00:00, AUTH: `open_to_buy` 18,000.

The claim fits into what is free, so the issuer has to take it.

## RB25: before the next cut

Run: rate 0, limit 50,499, `DAYS = 30`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 5 Jan 12:00 | request 1 of 18,000 |
| 28 Jan 12:00 | part 0 of purchase 1, 18,000, the last |
| 29 Jan 12:00 | chargeback 0: purchase 1, 18,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 18,000 | 0 | 0 | 28 Feb | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 18,000 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 1, `cycle_late_fee` 2,500, `grace` 2, `interest_sum` 939,000.

Here the ledger has the mark, and S0, the last statement, has none of its own. The sum is `23 × 30,000 = 690,000` for the unpaid statement, `3 × 32,500 = 97,500` for 25 to 27 January and `3 × 50,500 = 151,500` for 28 to 30 January.

## RB26: good standing is enough

Run: rate 0, limit 50,000, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 3 Jan 12:00 | payment of 2,500 |
| 5 Jan 12:00 | request 1 of 18,000 |
| 20 Jan 12:00 | purchase 2 of 5,000 |
| 28 Jan 12:00 | part 0 of purchase 1, 18,000, the last |
| 29 Jan 12:00 | chargeback 0: purchase 1, 18,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 23,000 | 2,500 | 0 | 0 | 50,500 | 2,500 | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `REFUSED_NO_RIGHT` | 18,000 | 0 | 0 | — | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 0 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 0, `grace` 1, `interest_sum` 656,500.

After the TICK at 28 Jan 00:00, AUTH: `open_to_buy` 17,500.

The account met its minimum. The claim comes long after the hold and takes the balance over the limit, and the issuer has to accept it all the same. The sum is `13 × 50,500`.

## RB27: a part in time and a part too late

Run: rate 0, limit 52,499, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 5 Jan 12:00 | request 1 of 20,000 |
| 6 Jan 12:00 | part 0 of purchase 1, 2,000 |
| 28 Jan 12:00 | part 1 of purchase 1, 18,000, the last |
| 29 Jan 12:00 | chargeback 0: purchase 1, 18,001, no approval |
| 29 Jan 12:00 | chargeback 1: purchase 1, 18,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 20,000 | 0 | 2,500 | 0 | 52,500 | 3,025 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 7 `REFUSED_TOO_MUCH` | 18,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 18,000 | 0 | 0 | 28 Feb | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 20,000 | 18,000 | 68 |

LEDGER at the end: `posted_balance` 52,500, `past_due` 0, `grace` 1, `interest_sum` 682,500.

Only the part that came late counts: 18,000 of the 20,000. `52,499 − 34,500 = 17,999` were free. An order that asks for a cent more is refused as a whole and lowers nothing; the right one follows in another place. The sum is `13 × 52,500`.

## RB28: late and too much

Run: rate 0, `DAYS = 30`.

| Time | Record |
|---|---|
| 5 Jan 12:00 | request 0 of 30,000 |
| 20 Jan 12:00 | part 0 of purchase 0, 40,000, the last |
| 21 Jan 12:00 | chargeback 0: purchase 0, 40,000, no approval |
| 21 Jan 12:00 | chargeback 1: purchase 0, 10,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 7 `REFUSED_TOO_MUCH` | 40,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 10,000 | 0 | 0 | 20 Feb | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 0 | 40,000 | 0 | 70 |

LEDGER at the end: `posted_balance` 40,000, `past_due` 0, `grace` 0, `interest_sum` 440,000.

The account has no statement that asked for anything, so it is in good standing and the lateness is no ground. The excess of 10,000 is more than 30% of 30,000 and is one. The sum is that of a free cycle: `11 × 40,000` for 20 to 30 January.

## RB29: a part after the final one

Run: rate 0, `DAYS = 10`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | request 0 of 30,000 |
| 2 Jan 12:00 | part 0 of purchase 0, 12,000, the last |
| 3 Jan 12:00 | part 1 of purchase 0, 10,000 |
| 1 Jan 12:00 | request 1 of 30,000 |
| 2 Jan 12:00 | part 1 of purchase 1, 12,000, the last |
| 3 Jan 12:00 | part 0 of purchase 1, 10,000 |
| 1 Jan 12:00 | request 2 of 30,000 |
| 2 Jan 12:00 | part 1 of purchase 2, 12,000, the last |
| 3 Jan 12:00 | part 0 of purchase 2, 10,000 |
| 4 Jan 12:00 | part 2 of purchase 2, 5,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 10,000, no approval |
| 5 Jan 12:00 | chargeback 1: purchase 1, 10,000, no approval |
| 5 Jan 12:00 | chargeback 2: purchase 2, 5,001, no approval |
| 5 Jan 12:00 | chargeback 3: purchase 2, 5,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 10,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 1 | 5 `REFUSED_NO_RIGHT` | 10,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 2 | 7 `REFUSED_TOO_MUCH` | 5,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 3 | 1 `OPEN` | 5,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 0 | 22,000 | 10,000 | 68 |
| 1 | 22,000 | 0 | 68 |
| 2 | 27,000 | 5,000 | 68 |

LEDGER at the end: `posted_balance` 71,000, `grace` 0.

Purchase 0: with its final part the numbers are complete, so whatever comes later was sent later. Purchase 1: the final part has number 1 and number 0 is missing, so it was on its way, and is let pass; the step that posts it completes the numbers. Purchase 2 shows that a third part is then one too many. All seven parts are within what was approved.

## RB30: a full term after the end

Run: rate 0, limit 50,499, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 20 Jan 12:00 | request 1 of 18,000 |
| 22 Jan 12:00 | part 1 of purchase 1, 8,000, the last |
| 30 Jan 12:00 | part 0 of purchase 1, 10,000 |
| 31 Jan 12:00 | chargeback 0: purchase 1, 10,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 18,000 | 0 | 2,500 | 0 | 50,500 | 3,005 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 10,000 | 0 | 0 | 1 Mar | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 10,000 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 0, `grace` 1, `interest_sum` 656,500.

The final part ended the approval in the step of 23 January 00:00. The step that posts the other begins at 30 January 00:00, exactly 7 days later: the term is over. `50,499 − 40,500 = 9,999` were free, and S0 had been missed.

## RB31: a day less

Run: rate 0, limit 50,499, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 20 Jan 12:00 | request 1 of 18,000 |
| 22 Jan 12:00 | part 1 of purchase 1, 8,000, the last |
| 29 Jan 12:00 | part 0 of purchase 1, 10,000 |
| 31 Jan 12:00 | chargeback 0: purchase 1, 10,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 18,000 | 0 | 2,500 | 0 | 50,500 | 3,005 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 `REFUSED_NO_RIGHT` | 10,000 | 0 | 0 | — | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 18,000 | 0 | 68 |

LEDGER at the end: `posted_balance` 50,500, `past_due` 0, `grace` 1, `interest_sum` 656,500.

Its hold is gone, but the approval still protects the merchant: the part is not late.

## RB32: taken back by the merchant, and claimed all the same

Run: rate 0, `DAYS = 10`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 3 Jan 12:00 | reversal of request 0, 20,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 20,001, no approval |
| 5 Jan 12:00 | chargeback 1: purchase 0, 20,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 7 `REFUSED_TOO_MUCH` | 20,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 1 | 1 `OPEN` | 20,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 60,000, `grace` 0.

`60,000 − 20,000 = 40,000` are still approved. The excess of 20,000 is more than 30% of that, `40,000 / 100 × 30 = 12,000`.

## RB33: answers that do not fit

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 20,000, the last |
| 1 Jan 12:00 | part 0 of purchase 1, 20,000, the last |
| 1 Jan 12:00 | part 0 of purchase 2, 20,000, the last |
| 1 Jan 12:00 | part 0 of purchase 3, 20,000, the last |
| 4 Jan 12:00 | answer 0: purchase 0, 20,000 |
| 6 Jan 12:00 | chargeback 0: purchase 0, 20,000, no approval |
| 6 Jan 12:00 | chargeback 1: purchase 1, 20,000, no approval |
| 6 Jan 12:00 | chargeback 2: purchase 2, 20,000, no approval |
| 6 Jan 12:00 | chargeback 3: purchase 3, 20,000, no approval |
| 7 Jan 12:00 | answer 1: purchase 0, 20,000 |
| 8 Jan 12:00 | answer 1: purchase 1, 20,000 |
| 10 Jan 12:00 | answer 2: purchase 2, 30,000 |
| 10 Jan 12:00 | answer 3: purchase 3, 1 |
| 10 Jan 12:00 | answer 4: purchase 3, 20,000 |
| 12 Jan 12:00 | payment of 40,001 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 80,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,001 | 0 | 0 | 20,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 20,000 | 0 | 0 | 5 Feb | 6 Jan | 1 | 0 | 0 |
| 1 | 2 `UNANSWERED` | 20,000 | 20,000 | 0 | 5 Feb | 5 Feb | 2 | 4 | 20,000 of S0 |
| 2 | 3 `ANSWERED` | 20,000 | 0 | 0 | 5 Feb | 10 Jan | 1 | 2 | 0 |
| 3 | 4 `ANSWERED_PART` | 20,000 | 19,999 | 0 | 5 Feb | 10 Jan | 1 | 0 | 19,999 of S0 |
| 4 | 0 | 0 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Chargeback 0 meets an answer that was there before it and ends in the step that applies it. The answer to chargeback 1 names another purchase and takes the only place for one; the right one after it is lost, and the exchange ends in silence. An answer of 30,000 counts as 20,000. One cent taken again leaves 19,999 given up. Answer 4 has no chargeback. S0 asks for `80,000 − 20,000 − 19,999 = 40,001`.

## RB34: orders for a dispute

Run: rate 0, `DAYS = 20`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 1 Jan 12:00 | purchase 1 of 20,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Jan 12:00 | claim 1: purchase 1, 20,000, not as agreed, posted 1 Jan, statement 0 |
| 3 Jan 12:00 | chargeback 0: purchase 0, 45,000, dispute 0 |
| 6 Jan 12:00 | verdict 0: upheld 45,000 |
| 6 Jan 12:00 | verdict 1: denied 20,000 |
| 8 Jan 12:00 | chargeback 1: purchase 0, 1, dispute 0 |
| 8 Jan 12:00 | chargeback 2: purchase 1, 20,000, dispute 1 |
| 8 Jan 12:00 | chargeback 3: purchase 1, 20,000, dispute 0 |
| 10 Jan 12:00 | answer 0: purchase 0, 45,000 |
| 12 Jan 12:00 | chargeback 4: purchase 0, 1, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 80,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 60,000 | 45,000 | 0 | 0 | 6 Jan | 1 |
| 1 | 4 `DENIED` | 20,000 | 0 | 0 | 0 | — | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 45,000 | 0 | 0 | 5 Feb | 10 Jan | 1 | 0 | 0 |
| 1 | 7 `REFUSED_TOO_MUCH` | 1 | 0 | 0 | — | — | 0 | 0 | 0 |
| 2 | 5 `REFUSED_NO_RIGHT` | 20,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 3 | 5 `REFUSED_NO_RIGHT` | 20,000 | 0 | 0 | — | — | 0 | 0 | 0 |
| 4 | 7 `REFUSED_TOO_MUCH` | 1 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 35,000, `grace` 0.

After the TICK at 6 Jan 00:00, chargeback 0: `legs` 1, `state` 0.

Order 0 waits three days for the verdict and is applied in the step that takes it, on 6 January. Its 45,000 are all that the dispute credited, so no further cent can be charged back for it, before the answer or after it: what the merchant's side has taken again is closed. A denied claim and a dispute about another purchase give no right.

## RB35: two grounds for one purchase

Run: rate 0, `DAYS = 20`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 40,000, dispute 0 |
| 6 Jan 12:00 | chargeback 1: purchase 0, 20,001, no approval |
| 6 Jan 12:00 | chargeback 2: purchase 0, 20,000, no approval |
| 7 Jan 12:00 | chargeback 3: purchase 0, 1, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 40,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 1 | 7 `REFUSED_TOO_MUCH` | 20,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 2 | 1 `OPEN` | 20,000 | 0 | 0 | 5 Feb | — | 0 | 0 | 0 |
| 3 | 7 `REFUSED_TOO_MUCH` | 1 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `grace` 0.

All chargebacks of a purchase together are at most what was posted: `60,000 − 40,000 = 20,000`.

## RB36: money that is held already

Run: rate 0, `DAYS = 20`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 3 Jan 12:00 | chargeback 0: purchase 0, 30,000, no approval |
| 3 Jan 12:00 | claim 0: purchase 0, 30,000, unauthorized, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: upheld 30,000 |
| 5 Jan 12:00 | chargeback 1: purchase 0, 30,000, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 30,000 | 30,000 | 0 | 0 | 4 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 30,000 | 0 | 0 | 2 Feb | — | 0 | 0 | 0 |
| 1 | 7 `REFUSED_TOO_MUCH` | 30,000 | 0 | 0 | — | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 30,000, `grace` 0.

The dispute credited 30,000 and 30,000 of the purchase have not been charged back. But the issuer already holds 30,000 for it: `30,000 − 30,000 = 0` are out of its pocket.

## RB37: contested, then disputed; silence, then upheld

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 10 Feb 12:00 | verdict 0: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 60,000.

On 24 January the same 60,000 are open twice, and come off once: `0 + min(max(60,000, 60,000), 60,000) − 60,000 = 0` is left out beside the dispute, and S0 asks for 40,000. When the exchange ends, all that is left is in dispute and `min(60,000 − 0, 60,000 − 60,000) = 0` are credited. The dispute gives the money, once.

## RB38: the same, denied

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 10 Feb 12:00 | verdict 0: denied 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

After the TICK at 11 Feb 00:00, dispute 0: `verdict` 2, `state` 2.

The issuer finds no error, but the merchant's side has given the money up and nobody has it yet: `min(60,000, 60,000 − 0) = 60,000`. The slot keeps the verdict, 2, beside the credit.

## RB39: a claim for a part of it

Run: rate 0.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 20,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 10 Feb 12:00 | verdict 0: denied 20,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 4 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 20,000 | 20,000 | 0 | 0 | 10 Feb | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 40,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 40,000 of S0, 40,000 of S1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

After the TICK at 6 Feb 00:00, LEDGER: `posted_balance` 20,000.

On 24 January the greater of the two open amounts comes off, 60,000, of which the dispute takes 20,000 and this area the rest. In silence `60,000 − 20,000 = 40,000` are credited, and the end of the dispute gives the other 20,000. On 24 February the dispute counts for S1 and has credited all it holds: `40,000 + min(0, 0) − 0`.

## RB40: credited by the dispute, partly taken again

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 40,000, unauthorized, posted 1 Jan, statement 0 |
| 9 Jan 12:00 | verdict 0: upheld 40,000 |
| 10 Jan 12:00 | payment of 40,000 |
| 20 Jan 12:00 | answer 0: purchase 0, 25,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 20,000 | 2,500 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 9 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 0 | 0 | 4 Feb | 20 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 20,000, `past_due` 0, `grace` 1, `interest_sum` 260,000.

`60,000 − 25,000 = 35,000` are given up, less than the 40,000 that the cardholder has. Of the purchase 20,000 are still owed, S0 asked for `100,000 − 40,000 = 60,000`, and 40,000 do not pay that. The issuer bears `40,000 − 35,000 = 5,000`. The sum is `13 × 20,000`.

## RB41: denied first, contested after

Run: rate 0.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: denied 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 0 |
| S2 (closes 1 Mar) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | — | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S1 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The denied claim still counts for S0, and holds the 60,000 back alone. For S1 it counts no more, and the credit of 4 February comes off.

## RB42: denied, then partly given up

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | verdict 0: denied 60,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 10 Jan 12:00 | payment of 40,000 |
| 20 Jan 12:00 | answer 0: purchase 0, 25,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 25,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 60,000 | 0 | 0 | 0 | — | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 35,000 | 0 | 4 Feb | 20 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 25,000, `past_due` 0, `grace` 0, `interest_sum` 0.

On 24 January 35,000 of the purchase have come back and 25,000 are left of it, all of them still held back by the claim: `35,000 + min(60,000, 25,000) − 60,000 = 0`. S0 asks for `100,000 − 60,000 = 40,000`.

## RB43: bought and credited in one cycle

Run: rate 7,300, `DAYS = 45`, `ANSWER_DAYS = 7`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 10 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 11 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 12 Jan 12:00 | payment of 39,999 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 40,000 | 0 | 0 | 0 | 40,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 60,000 | 39,999 | 0 | 960 | 961 | 961 | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 60,000 | 18 Jan | 18 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 961, `past_due` 0, `grace` 1, `interest_sum` 12,493.

S0 never asked for the 60,000, so the credit takes nothing off it: 40,000 were due, and a cent is missing. The purchase stood in the sum of the free cycle for 10 to 17 January, `8 × 60,000 = 480,000`, and no longer from the day of its credit. With `1 × 23` for the unpaid cent and `1 × 8` to the cut the sum is `480,000 + 23 + 8 = 480,031`, 960 of interest. The running sum is `13 × 961`.

## RB44: an old part and a new part

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 1 Jan 12:00 | part 0 of purchase 0, 30,000 |
| 10 Jan 12:00 | part 1 of purchase 0, 20,000, the last |
| 11 Jan 12:00 | chargeback 0: purchase 0, 50,000, no approval |
| 12 Jan 12:00 | payment of 40,000 |
| 15 Jan 12:00 | answer 0: purchase 0, 15,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 70,000 | 0 | 0 | 0 | 70,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 20,000 | 40,000 | 0 | 0 | 15,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 50,000 | 35,000 | 5,000 | 10 Feb | 15 Jan | 1 | 0 | 30,000 of S0 |

LEDGER at the end: `posted_balance` 15,000, `past_due` 0, `grace` 0, `interest_sum` 0.

35,000 come back, the oldest money first: 30,000 of S0 and 5,000 of what was bought since. S0 asks for `70,000 − 30,000 = 40,000`.

## RB45: open, and only partly on the statement

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 1 Jan 12:00 | part 0 of purchase 0, 40,000 |
| 10 Jan 12:00 | part 1 of purchase 0, 20,000, the last |
| 11 Jan 12:00 | chargeback 0: purchase 0, 50,000, no approval |
| 12 Jan 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 80,000 | 0 | 0 | 0 | 80,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 20,000 | 40,000 | 0 | 0 | 60,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 50,000 | 50,000 | 0 | 10 Feb | 10 Feb | 2 | 0 | 40,000 of S0 |

LEDGER at the end: `posted_balance` 10,000, `past_due` 0, `grace` 0, `interest_sum` 0.

50,000 are contested and 40,000 of the purchase stood on S0: that much is left out, and S0 asks for the other 40,000. By 10 February all of the purchase has stood on a statement, so nothing of the credit is new.

## RB46: disputed after the due day

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 26 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 28 Jan 12:00 | verdict 0: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 2,500 | 0 | 42,500 | 2,925 | 3 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 28 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 42,500, `past_due` 0, `grace` 1, `interest_sum` 552,500.

The test of S0 left the 60,000 out and asked for 40,000. The credit of 28 January judges S0 again, and the same 60,000 are not taken off a second time: the disputes now take 60,000 off, so `60,000 − (60,000 − 0) = 0` of what the test left out still counts beside them. S0 still asks for 40,000, the minimum was missed all the same, and no fee comes back. The sum is `13 × 42,500`.

## RB47: records

Every row changes a well-formed record for account 0 and computes its CRC again. "Refused" is a dead letter with reason 11 at operator 0, "beyond the table" one with reason 8 at operator 255. The unchanged records stand in RB49. Bytes 8 to 15 are the time in nanoseconds: a record is taken from one day before the range, 31 December 2027 at 00:00, up to the last nanosecond before its end, 2 March 2028 at 00:00. With these parameters the APPROVAL slots are 11 to 18 for account 0 and 19 to 26 for account 1, the DISPUTE slots 27 to 34 and 35 to 42, the CHARGEBACK slots 43 to 58 and 59 to 74.

| Record | Changed | Outcome |
|---|---|---|
| chargeback | bytes 8 to 15 = 1,830,211,199,999,999,999 | refused |
| chargeback | bytes 8 to 15 = 1,830,211,200,000,000,000 | accepted |
| chargeback | bytes 8 to 15 = 1,835,567,999,999,999,999 | accepted |
| chargeback | bytes 8 to 15 = 1,835,568,000,000,000,000 | refused |
| chargeback | bytes 16 to 19 = 58 | accepted |
| chargeback | bytes 16 to 19 = 59 | refused |
| chargeback | bytes 16 to 19 = 42 | refused |
| chargeback | bytes 16 to 19 = 75 | beyond the table |
| chargeback | bytes 16 to 19 = 74, bytes 64 to 67 = 2, bytes 68 to 71 = 26, bytes 72 to 75 = 42 | accepted |
| chargeback | bytes 20 to 21 = 9 | refused |
| chargeback | bytes 20 to 21 = 20 | refused |
| chargeback | bytes 24 to 31 = 0 | refused |
| chargeback | bytes 24 to 31 = 99,999,999 | accepted |
| chargeback | bytes 24 to 31 = 100,000,000 | refused |
| chargeback | bytes 32 to 39 = 1 | refused |
| chargeback | bytes 64 to 67 = 2 | refused |
| chargeback | bytes 68 to 71 = 10 | refused |
| chargeback | bytes 68 to 71 = 18 | accepted |
| chargeback | bytes 68 to 71 = 19 | refused |
| chargeback | bytes 72 to 75 = 26 | refused |
| chargeback | bytes 72 to 75 = 34 | accepted |
| chargeback | bytes 72 to 75 = 35 | refused |
| chargeback | byte 76 = 0 | refused |
| chargeback | byte 76 = 3 | refused |
| chargeback | byte 76 = 2 | refused |
| chargeback | byte 76 = 2, bytes 72 to 75 = 0 | accepted |
| chargeback | byte 77 = 1 | refused |
| chargeback | byte 127 = 1 | refused |
| answer | bytes 8 to 15 = 1,830,211,199,999,999,999 | refused |
| answer | bytes 8 to 15 = 1,830,211,200,000,000,000 | accepted |
| answer | bytes 8 to 15 = 1,835,567,999,999,999,999 | accepted |
| answer | bytes 8 to 15 = 1,835,568,000,000,000,000 | refused |
| answer | bytes 16 to 19 = 58 | accepted |
| answer | bytes 16 to 19 = 59 | refused |
| answer | bytes 16 to 19 = 75 | beyond the table |
| answer | bytes 24 to 31 = 0 | refused |
| answer | bytes 24 to 31 = 100,000,000 | refused |
| answer | bytes 64 to 67 = 2 | refused |
| answer | bytes 68 to 71 = 18 | accepted |
| answer | bytes 68 to 71 = 19 | refused |
| answer | byte 72 = 1 | refused |
| answer | byte 127 = 1 | refused |

## RB48: a place holds one order and one answer

The records reach place 0 of account 0 in one window, before any TICK. Purchases are given by their number.

| Records | `legs` | `amount` | purchase | `answer_amount` | purchase of the answer |
|---|---|---|---|---|---|
| chargeback of 60,000 for purchase 1 | 1 | 60,000 | 1 | 0 | — |
| chargeback of 60,000 for purchase 1, then chargeback of 60,000 for purchase 1 | 1 | 60,000 | 1 | 0 | — |
| chargeback of 60,000 for purchase 1, then chargeback of 50,000 for purchase 2 | 1 | 60,000 | 1 | 0 | — |
| answer of 60,000 for purchase 1 | 2 | 0 | — | 60,000 | 1 |
| answer of 60,000 for purchase 1, then chargeback of 60,000 for purchase 1 | 3 | 60,000 | 1 | 60,000 | 1 |
| chargeback of 60,000 for purchase 1, then answer of 25,000 for purchase 1, then answer of 60,000 for purchase 2 | 3 | 60,000 | 1 | 25,000 | 1 |

## RB49: two records byte by byte

A `CHARGEBACK` of 60,000 for purchase 0 and dispute 0 of account 0, in place 0, sent on 10 January at 12:00. Bytes 80 to 127 are zero. `record_crc32 = 0x2A1145C4`.

```
00000000000000000080aead7b706919
2b000000120001a060ea000000000000
0000000000000000c445112a01000000
00000000000000000000000000000000
010000000b0000001b00000001000000
```

The `SECOND_PRESENTMENT` of 60,000 that answers it, at the same time. `record_crc32 = 0x4DA0E881`.

```
00000000000000000080aead7b706919
2b000000130001a060ea000000000000
000000000000000081e8a04d01000000
00000000000000000000000000000000
010000000b0000000000000000000000
```

## RB50: the same stream beside version 11

Take the stream of RB4 without its order. At version 23 the slot of purchase 0 has `last_cycle_posted` 60,000, which is `0xEA60`, and `FINAL_COMPLETE`, and the statement and the ledger are those of version 11. So bytes 32, 33 and 50 of its slot differ, and no other byte of the table does.

The table has 43 slots at version 11 and 75 at version 23, and the last 32 are zero. Egress and dead letters are equal.

## RB51: run parameters

| Parameter | Value | Outcome |
|---|---|---|
| `H` | 0 | accepted |
| `H` | 65,535 | accepted |
| `H` | 65,536 | refused |
| `SEND_DAYS` | 0 | refused |
| `SEND_DAYS` | 1 | accepted |
| `SEND_DAYS` | 366 | accepted |
| `SEND_DAYS` | 367 | refused |
| `ANSWER_DAYS` | 0 | refused |
| `ANSWER_DAYS` | 1 | accepted |
| `ANSWER_DAYS` | 50 | accepted |
| `ANSWER_DAYS` | 51 | refused |
| `TIP_PERCENT` | 0 | accepted |
| `TIP_PERCENT` | 100 | accepted |
| `TIP_PERCENT` | 101 | refused |

## RB52: an answer for more than its order, beside another exchange

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 6 Jan 12:00 | chargeback 0: purchase 0, 20,000, no approval |
| 6 Jan 12:00 | chargeback 1: purchase 0, 40,000, no approval |
| 8 Jan 12:00 | answer 0: purchase 0, 30,000 |
| 12 Jan 12:00 | payment of 20,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 20,000 | 0 | 0 | 40,000 | 2,500 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 20,000 | 0 | 0 | 5 Feb | 8 Jan | 1 | 2 | 0 |
| 1 | 2 `UNANSWERED` | 40,000 | 40,000 | 0 | 5 Feb | 5 Feb | 2 | 0 | 40,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Answer 0 takes the 20,000 of its order and not the 30,000 that it names, so nothing is given up there. The silence on chargeback 1 gives up `20,000 − 20,000 + 40,000 = 40,000`, and all of it is credited. A program that counts the 30,000 gives up `20,000 − 30,000 + 40,000 = 30,000`, and the cardholder goes on owing `40,000 − 30,000 = 10,000` that the merchant's side has let go. S0 asks for `60,000 − 40,000 = 20,000`.

## RB53: contested and disputed; partly answered, then denied

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 40,000 |
| 12 Jan 12:00 | answer 0: purchase 0, 25,000 |
| 10 Feb 12:00 | verdict 0: denied 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 40,000 | 0 | 0 | 60,000 | 2,500 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 60,000 | 35,000 | 0 | 0 | 10 Feb | 2 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 0 | 0 | 4 Feb | 12 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 25,000, `past_due` 0, `grace` 0, `interest_sum` 0.

The answer ends the exchange with 35,000 given up. All of the purchase is in the open dispute, so nobody is credited yet: `60,000 − 60,000 = 0`. The issuer finds no error on 10 February and still credits what the merchant's side has let go, `min(60,000, 35,000 − 0) = 35,000`, and no more. The 25,000 that the answer took again stay with the cardholder.

## RB54: claimed after a part has come back in silence

Run: rate 0, `DAYS = 45`, `ANSWER_DAYS = 7`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 40,000, no approval |
| 15 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 20 Jan 12:00 | verdict 0: upheld 60,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 20,000 | 20,000 | 0 | 0 | 20 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 40,000 | 40,000 | 0 | 12 Jan | 12 Jan | 1 | 0 | 40,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Silence credits 40,000 on 12 January. What is left of the purchase on 15 January is `60,000 − 40,000 = 20,000`, so the claim of 60,000 is taken for 20,000, and the verdict credits those. The cardholder has 60,000 back for a purchase of 60,000. On the due day nothing is left to ask for: `60,000 − 40,000 − 20,000 = 0`. The due test stores the 40,000 that this exchange has taken off S0.

## RB55: contested and disputed in part, both open on the due day

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 30,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 20,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 15,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 15,000 | 0 | 0 | 45,000 | 2,500 | 6 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 20,000 | 0 | 0 | 0 | — | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 30,000 | 30,000 | 0 | 4 Feb | 4 Feb | 2 | 0 | 10,000 of S0 |

LEDGER at the end: `posted_balance` 15,000, `past_due` 0, `grace` 1, `interest_sum` 50,000.

On 24 January the dispute holds 20,000 and the chargeback contests 30,000 of the same purchase. The larger of the two is left out, not their sum: the dispute takes off 20,000, this exchange `max(20,000, 30,000) − 20,000 = 10,000`, and S0 asks for `60,000 − 30,000 = 30,000`. The payment of 15,000 covers the minimum and is half of that, so the grace is lost. Silence on 4 February gives up 30,000. Outside the dispute there are `60,000 − 20,000 = 40,000`, so the cardholder is credited all 30,000 and owes `45,000 − 30,000 = 15,000`. Interest runs on what is not in the open dispute, on 2 and 3 February `(45,000 − 20,000) × 2 = 50,000`, and from 4 February on nothing, `max(0, 15,000 − 20,000) = 0`.

## RB56: a chargeback for a dispute leaves nothing out

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 60,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 30,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | verdict 0: upheld 30,000 |
| 11 Jan 12:00 | chargeback 0: purchase 0, 30,000, dispute 0 |
| 12 Jan 12:00 | payment of 10,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 0 | 20,000 | 2,500 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 30,000 | 30,000 | 0 | 0 | 10 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 30,000 | 0 | 0 | 10 Feb | 10 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 20,000, `past_due` 0, `grace` 1, `interest_sum` 260,000.

The verdict has credited 30,000, and S0 asks for the other `60,000 − 30,000 = 30,000` on 24 January although the exchange is open that day. The cardholder has no quarrel about them. The payment of 10,000 covers the minimum and not that, so the grace is lost, and 2 to 14 February bear interest on 20,000: `20,000 × 13 = 260,000`. Silence gives the issuer the 30,000 that it has credited, and nobody is credited again.

## RB57: a claim that was withdrawn, made again

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Jan 12:00 | payment of 10,000 |
| 12 Jan 12:00 | answer 0: purchase 0, 25,000 |
| 16 Jan 12:00 | verdict 0: withdrawn 60,000 |
| 10 Feb 12:00 | claim 1: purchase 0, 25,000, unauthorized, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 10,000 | 0 | 0 | 55,000 | 2,500 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 3 `CREDITED_PART` | 60,000 | 35,000 | 0 | 0 | 16 Jan | 1 |
| 1 | 1 `OPEN` | 25,000 | 0 | 0 | 0 | — | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 0 | 0 | 4 Feb | 12 Jan | 1 | 0 | 0 |

LEDGER at the end: `posted_balance` 55,000, `past_due` 0, `grace` 1, `interest_sum` 715,000.

The answer leaves `60,000 − 25,000 = 35,000` given up, and the withdrawal credits them. The claim is withdrawn all the same, so it bars nothing: claim 1 is for the same part and the same reason and is opened for what is left, `60,000 − 35,000 = 25,000`. Nothing is set aside for claim 0 after its end, also not the 25,000 that it did not credit. S0 asks on 24 January for the other 40,000; the payment of 10,000 covers the minimum and not that, so the grace is lost. S1 bears interest on `100,000 − 35,000 − 10,000 = 55,000` for the 23 days from its cut to the due day and the 8 days after it, and 2 to 14 February give `55,000 × 13 = 715,000`. Claim 1 finds an account without grace, and its amount goes on bearing interest.

## RB58: a late part on the due day after a missed one

Run: rate 0, limit 100,000, `DAYS = 56`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | purchase 0 of 30,000 |
| 5 Jan 12:00 | request 1 of 60,000 |
| 20 Jan 12:00 | purchase 2 of 20,000 |
| 10 Feb 12:00 | payment of 5,000 |
| 24 Feb 12:00 | part 0 of purchase 1, 60,000, the last |
| 25 Feb 12:00 | chargeback 0: purchase 1, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 30,000 | 0 | 0 | 0 | 30,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 20,000 | 0 | 2,500 | 0 | 52,500 | 3,025 | 3 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 26 Mar | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 1 | 60,000 | 60,000 | 68 |

LEDGER at the end: `posted_balance` 107,500, `past_due` 0, `grace` 3, `interest_sum` 1,300,000.

S0 was missed on 24 January, and S1 carries the mark. The step that takes the late part in begins on 24 February, the due day of S1. That day is not closed yet, so the last due test before the step is still that of S0: the account is not in good standing, although the payment of 5,000 covers what S1 asks for and the mark of the ledger is clear. Free are `100,000 − 47,500 = 52,500`, less than 60,000, so nothing is covered and the order is applied. A program that reads the ledger's mark on the due day itself finds a clean account and no right.

## RB59: two parts of one cycle, given back with an older one

Run: rate 0, `DAYS = 45`, `ANSWER_DAYS = 7`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 10,000 |
| 3 Jan 12:00 | part 1 of purchase 0, 20,000 |
| 4 Jan 12:00 | part 2 of purchase 0, 30,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 10,000 | 0 | 0 | 0 | 10,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 50,000 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 60,000 | 50,000 | 12 Jan | 12 Jan | 1 | 0 | 10,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Two steps have posted to the purchase in the cycle of S1, and `last_cycle_posted` is their sum, `20,000 + 30,000 = 50,000`. So 10,000 of the purchase are old, and the credit of 60,000 has a new part of `60,000 − 10,000 = 50,000`. A program that keeps the last posting alone says 30,000, and takes 30,000 off S0 where only 10,000 stand.

## RB60: reversed in full, and claimed all the same

Run: rate 0, `DAYS = 10`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | request 0 of 60,000 |
| 2 Jan 12:00 | reversal of request 0, 60,000 |
| 4 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |

| Purchase | `posted` | `not_covered` | `flags` |
|---|---|---|---|
| 0 | 60,000 | 0 | 70 |

LEDGER at the end: `posted_balance` 60,000, `grace` 0, `interest_sum` 420,000.

Nothing of the approval is left after the reversal, so all of the posting is above it and can be taken back. It is not late: the approval ended two days before. `flags` is `AFTER_END` + `OVER_CLEARED`, as on every reversed approval with a posting, and `FINAL_COMPLETE`: `4 + 2 + 64 = 70`. The sum of the free days is `60,000 × 7` for 4 to 10 January.

## RB61: each bound by itself

Run: rate 0, `DAYS = 20`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | request 1 of 60,000 |
| 1 Jan 13:00 | part 0 of purchase 1, 100,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 40,000, no approval |
| 5 Jan 12:00 | chargeback 1: purchase 1, 20,000, no approval |
| 6 Jan 12:00 | chargeback 2: purchase 1, 20,001, no approval |
| 7 Jan 12:00 | chargeback 3: purchase 1, 20,000, no approval |
| 8 Jan 12:00 | answer 0: purchase 0, 40,000 |
| 10 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 12 Jan 12:00 | verdict 0: upheld 60,000 |
| 14 Jan 12:00 | chargeback 4: purchase 0, 20,001, dispute 0 |
| 15 Jan 12:00 | chargeback 5: purchase 0, 20,000, dispute 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 160,000 | 0 | 0 | 0 | 160,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 12 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 3 `ANSWERED` | 40,000 | 0 | 0 | 4 Feb | 8 Jan | 1 | 0 | 0 |
| 1 | 1 `OPEN` | 20,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 0 |
| 2 | 7 `REFUSED_TOO_MUCH` | 20,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 3 | 1 `OPEN` | 20,000 | 0 | 0 | 6 Feb | — | 0 | 0 | 0 |
| 4 | 7 `REFUSED_TOO_MUCH` | 20,001 | 0 | 0 | — | — | 0 | 0 | 0 |
| 5 | 1 `OPEN` | 20,000 | 0 | 0 | 14 Feb | — | 0 | 0 | 0 |

LEDGER at the end: `posted_balance` 100,000, `past_due` 0, `grace` 0, `interest_sum` 0.

Of purchase 1 the excess can be contested, `100,000 − 60,000 = 40,000`. The first order holds 20,000 of it, so 20,000 are left, although `100,000 − 20,000 = 80,000` of the purchase are in no exchange. Of purchase 0 the bank has taken 40,000 back for good. The dispute credits 60,000 and nothing is held for it, but all orders for a purchase are together at most what was posted: `60,000 − 40,000 = 20,000`. The other 40,000 stay with the issuer.

## RB62: a chargeback beside two claims that were open together

Run: rate 0, `DAYS = 59`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 20,000, unauthorized, posted 1 Jan, statement 0 |
| 4 Jan 12:00 | claim 1: purchase 0, 15,000, not as agreed, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | verdict 0: denied 20,000 |
| 12 Jan 12:00 | answer 0: purchase 0, 40,000 |
| 20 Jan 12:00 | payment of 45,000 |
| 28 Jan 12:00 | verdict 1: upheld 15,000 |
| 10 Feb 12:00 | payment of 20,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 45,000 | 0 | 0 | 20,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 20,000 | 0 | 0 | 0 | — | 1 |
| 1 | 2 `CREDITED` | 15,000 | 15,000 | 0 | 0 | 28 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 20,000 | 0 | 4 Feb | 12 Jan | 1 | 0 | 20,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

Both claims are about the same part, and claim 1 was made while claim 0 was open, so on the due day both leave out what they were for: `20,000 + 15,000 = 35,000`, although claim 0 was denied on 8 January. The merchant's side takes 40,000 and gives up 20,000, and no more than 15,000 of the purchase are in dispute, so all 20,000 are credited. They lie beside the 35,000 in the 60,000 of the purchase, and S0 asks for `100,000 − 35,000 − 20,000 = 45,000`. That is paid. The verdict credits 15,000 more, and the balance is `100,000 − 20,000 − 45,000 − 15,000 = 20,000`, which the second payment covers.

## RB63: the same, with the second claim made after the first was denied

Run: rate 0, `DAYS = 59`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 1 Jan 12:00 | purchase 1 of 40,000 |
| 3 Jan 12:00 | claim 0: purchase 0, 20,000, unauthorized, posted 1 Jan, statement 0 |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | verdict 0: denied 20,000 |
| 9 Jan 12:00 | claim 1: purchase 0, 15,000, not as agreed, posted 1 Jan, statement 0 |
| 12 Jan 12:00 | answer 0: purchase 0, 40,000 |
| 20 Jan 12:00 | payment of 45,000 |
| 28 Jan 12:00 | verdict 1: upheld 15,000 |
| 10 Feb 12:00 | payment of 20,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 100,000 | 0 | 0 | 0 | 100,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 45,000 | 0 | 0 | 20,000 | 2,500 | 2 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 4 `DENIED` | 20,000 | 0 | 0 | 0 | — | 1 |
| 1 | 2 `CREDITED` | 15,000 | 15,000 | 0 | 0 | 28 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 4 `ANSWERED_PART` | 60,000 | 20,000 | 0 | 4 Feb | 12 Jan | 1 | 0 | 20,000 of S0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 1, `interest_sum` 120,000.

Claim 1 was made when claim 0 had ended, so the two never stood for the same money together. They leave out the greater of the two and not the sum, 20,000. S0 asks for `100,000 − 20,000 − 20,000 = 60,000`, the payment is 15,000 short of that, and the grace is lost. Claim 0 was for `20,000 − 15,000 = 5,000` more than claim 1, and these stay set aside after the verdict, so every day of January bears `15,000`: before the verdict `100,000 − 20,000 − 45,000 − 20,000`, after it `100,000 − 20,000 − 45,000 − 15,000 − 5,000`. The 8 days from 2 to 9 February give `15,000 × 8 = 120,000`, and from the 10th on nothing is owed.

## RB64: claimed above what an open chargeback leaves

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 20,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 50,000, unauthorized, posted 1 Jan, statement 0 |
| 12 Jan 12:00 | verdict 0: upheld 50,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 10,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 50,000 | 50,000 | 0 | 0 | 12 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 20,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 10,000 of S0 |

LEDGER at the end: `posted_balance` 10,000, `past_due` 0, `grace` 0, `interest_sum` 0.

An open chargeback takes nothing from what the cardholder can claim. Nothing has come back yet and nothing is in dispute, so 60,000 are left, and the claim is opened for all of its 50,000 and not for `60,000 − 20,000 = 40,000`. The verdict credits them. On the due day 10,000 of the purchase are still owed, and the open chargeback leaves out no more than that: S0 asks for nothing. The silence on 4 February gives 20,000 up. The cardholder has 50,000 already, so nothing more is credited, and the 20,000 are the issuer's.

## RB65: claimed and credited after the due day, in the step that closes it

Run: rate 0, `DAYS = 33`. No TICK after 24 Jan 00:00 and before 28 Jan 00:00.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 26 Jan 12:00 | claim 0: purchase 0, 40,000, unauthorized, posted 1 Jan, statement 0 |
| 27 Jan 12:00 | verdict 0: upheld 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 20,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 27 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 4 Feb | — | 0 | 0 | 60,000 of S0 |

LEDGER at the end: `posted_balance` 20,000, `past_due` 0, `grace` 0, `interest_sum` 0.

The step that closes 24 January has credited the claim before it makes the due test. The claim was made after the due day, so it does not count for S0, and the 40,000 are added again to the 20,000 that are left: the whole purchase stood on S0 and was contested on its due day, and 60,000 are left out. S0 is seen with the credit, which takes 40,000 off by itself, so 20,000 of what was left out still count. S0 asks for `60,000 − 40,000 − 20,000 = 0`. A program that does not add the credit again leaves out 20,000 only, all of which the credit covers, asks for 20,000 and marks the account past due.

## RB66: withdrawn, credited in full, and claimed again

Run: rate 0, `DAYS = 45`.

| Time | Record |
|---|---|
| 1 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 5 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 8 Jan 12:00 | claim 0: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |
| 10 Feb 12:00 | verdict 0: withdrawn 60,000 |
| 12 Feb 12:00 | claim 1: purchase 0, 60,000, unauthorized, posted 1 Jan, statement 0 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 60,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |
| S1 (closes 1 Feb) | 0 | 0 | 0 | 0 | 60,000 | 2,500 | 4 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 60,000 | 60,000 | 0 | 0 | 10 Feb | 2 |
| 1 | 11 `REFUSED_NOTHING_LEFT` | 0 | 0 | 0 | 0 | — | 0 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 2 `UNANSWERED` | 60,000 | 0 | 0 | 4 Feb | 4 Feb | 2 | 0 | 0 |

LEDGER at the end: `posted_balance` 0, `past_due` 0, `grace` 0, `interest_sum` 0.

The silence gives 60,000 up while the claim still holds them, so the exchange credits nothing. The withdrawal then credits all of the claim, which ends in state 2 and not in 6. It was withdrawn all the same and does not stand in the way of claim 1. But nothing of the purchase is left, and that is why claim 1 is refused: 11 and not 9.

## RB67: credited before the cut, contested on the due day

Run: rate 0, `DAYS = 58`.

| Time | Record |
|---|---|
| 3 Jan 12:00 | part 0 of purchase 0, 60,000, the last |
| 3 Jan 12:00 | purchase 1 of 40,000 |
| 5 Jan 12:00 | claim 0: purchase 0, 40,000, unauthorized, posted 3 Jan, statement 1 |
| 10 Jan 12:00 | verdict 0: upheld 40,000 |
| 31 Jan 12:00 | chargeback 0: purchase 0, 60,000, no approval |
| 20 Feb 12:00 | payment of 40,000 |

| Statement | `purchases` | `payments` | `late_fee` | *interest* | `new_balance` | `minimum_due` | `flags` |
|---|---|---|---|---|---|---|---|
| S0 (closes 1 Jan) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 (closes 1 Feb) | 100,000 | 0 | 0 | 0 | 60,000 | 2,500 | 0 |

| Dispute | `state` | `disputed` | `credited` | `fee_credited` | `interest_credited` | `credited_on` | `closed_cycle` |
|---|---|---|---|---|---|---|---|
| 0 | 2 `CREDITED` | 40,000 | 40,000 | 0 | 0 | 10 Jan | 1 |

| Chargeback | `state` | `amount` | `credited` | `new_part` | `answer_by` | `ended_day` | `ended_cycle` | `marks` | *left out* |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1 `OPEN` | 60,000 | 0 | 0 | 1 Mar | — | 0 | 0 | 20,000 of S1 |

LEDGER at the end: `posted_balance` 20,000, `past_due` 0, `grace` 0, `interest_sum` 0.

The credit came before the cut of S1, so S1 never had those 40,000 in its balance, and they are not added again: only 20,000 of the purchase stand on it. The open chargeback is for 60,000 and leaves out 20,000. S1 asks for `60,000 − 20,000 = 40,000`, which is paid. A program that adds the credit again leaves out 60,000 and asks for nothing, purchase 1 included.
