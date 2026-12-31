# rules — Worked Examples of an Account That Changes During the Year

Specs: `account-changes-specs.md`. Design: `account-changes-design.md`. N1 to N22 show the numbers of the changes, O1 to O3 accounts that are not open, L1 to L23 the credit limit, L24 to L29 what a cut leaves for a payout, R1 to R14 the request limit, X1 and X2 bounds. Every value follows from the requirement lines; no example adds a rule.

**The run of every example**, unless its line "Run" says otherwise:

- `R = 24`, `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `N = 4`, `I = 4`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `Q = 8`.
- One TICK at each full hour from `START_NS` to `END_NS`, with a CHECKPOINT after each one at 00:00. A record stands after every TICK stamped at or before the time "At" and before the next, and its own timestamp is that time.
- Every request goes to the issuer that holds the account. The legs of a purchase have the same time and amount, and its clearing is part 0 and final unless the record says otherwise.

**How an example starts.** Its line "Starts" names one of these:

- *nothing*: no record.
- *open*: an `ACCOUNT_OPEN` for slot 1 on 31 December 2027 at 12:00, with a limit of 100,000 and the cycle day 28 unless another is named.
- *owes 60,000*: as *open*, and a purchase of 60,000 in the first APPROVAL slot on 1 January at 09:30, cleared at once.
- *owes 60,000 and holds 20,000*: as before, and a purchase of 20,000 in the second APPROVAL slot on 1 January at 09:40, approved and not cleared.

**Slots.** With the values above: AUTH 1 and 2, LEDGER 3 and 4, STATEMENT 5 and 6, APPROVAL 7 to 10 and 11 to 14, CHANGE 15 to 22 for account 0 and 23 to 30 for account 1. Change number `j` of account 0 therefore has slot `15 + j`. With `N = 14`: APPROVAL 7 to 20 and 21 to 34, CHANGE 35 to 42 and 43 to 50. With `DAYS = 60`: STATEMENT 5 to 8, APPROVAL 9 to 12 and 13 to 16, CHANGE 17 to 24 and 25 to 32.

**How to read the tables.** Times are UTC, amounts cents. "Dropped" means accepted without output. The columns after "Outcome" show account 0 after the TICK that ends the record's window; where several records stand in one window, the last row has them. A row with a dash for its record shows the account after the TICK at that time. `open_to_buy` is what is left of the limit. The second table shows CHANGE slots at the end of the run. States: 0 waiting, 1 applied, 2 overtaken, 3 refused. Kinds: 1 credit limit, 2 request limit.

**Asked for a payout.** No rule of versions 1 to 7 pays a credit balance out. A line that begins with "Asked after the TICK of" says what a payout of the whole credit would come to in the table that this TICK leaves: the `payout_limit` of `CHANGE-070`, the `credit`, the `room`, which is the payout limit less the balance less the holds, and what is `paid`, the lesser of credit and room and never less than 0. Nothing is changed by the question.

## N1: two changes in order

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 50,000 | 60,000 | 0 | −10,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 20,000 | approved, emitted | 90,000 | 60,000 | 20,000 | 10,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 90,000 | 1 | 21,187 | 50,000 | 0 |

At the end, slot 15 has `change_s` 297,000.

`50,000 − 60,000 = −10,000`, then `90,000 − 60,000 = 30,000`. The day is that in which the window ends: 3 January is `21,184 + 2`. The second of the record counts from 31 December 00:00: `3 × 86,400 + 10.5 × 3,600 = 297,000`.

## N2: the same two in the wrong order

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 20,000 | approved, emitted | 90,000 | 60,000 | 20,000 | 10,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 2 | 21,187 | 0 | 0 |
| 16 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |

At the end, slot 15 has `next_request` 0.

Change 0 comes after change 1 of its kind and is overtaken. If the last record won, the limit would be 50,000 for the rest of the year and the purchase would be declined.

## N3: the wrong order inside one window

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 2 | 21,186 | 0 | 0 |
| 16 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |

One step finds both. Only the highest of a kind is applied, so 50,000 was never in force and change 1 replaces the 100,000 of the opening.

## N4: a change that never arrives

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 20,000 | approved, emitted | 90,000 | 60,000 | 20,000 | 10,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 20,000 | declined, code 2 | 90,000 | 60,000 | 20,000 | 10,000 |

At the end, slot 15 is empty.

One place before change 1 is empty, and two may be. Change 1 does not wait for change 0. If it did, the limit would stay at 100,000 and the second purchase would be approved: `100,000 − 60,000 − 20,000 = 20,000`.

## N5: an old change repeated

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 50,000 | 60,000 | 0 | −10,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 90,000 | 1 | 21,187 | 50,000 | 0 |

The third record finds its place taken, with the same kind and value. Nothing changes, not even the stored second.
At the end, slot 15 has `change_s` 297,000.

## N6: one number, two contents

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 50,000 | 60,000 | 0 | −10,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, request limit 90,000 | dead letter, reason 11 | 90,000 | 60,000 | 0 | 30,000 |
| 6 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, request limit 5 | dropped | 90,000 | 60,000 | 0 | 30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 3 | 1 | 50,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 3 | 1 | 90,000 | 1 | 21,187 | 50,000 | 0 |

At the end, slot 1 has `request_limit` 0.

The first record of a place holds. A later one with another value (slot 15) or another kind (slot 16) has no effect but bit 1 of `legs`, also when the change has long been applied. The record of 5 January is no contradiction but a malformed one, since no request limit is above 65,535. It leaves no mark.

## N7: a restart between the two

Starts: owes 60,000. The process ends after the CHECKPOINT of 4 Jan 00:00.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 2 | 21,187 | 0 | 0 |
| 16 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |

The new process has the table alone. Slot 16 says that change 1 is applied, so change 0 is overtaken as in N2.

## N8: two places empty

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 18, credit limit 80,000 | dropped | 80,000 | 60,000 | 0 | 20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 18 | 1 | 1 | 80,000 | 1 | 21,187 | 90,000 | 0 |

Between the numbers 0 and 3 the places of 1 and 2 are empty. Two are allowed.

## N9: three places empty

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 19, credit limit 80,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 85,000 | dropped | 85,000 | 60,000 | 0 | 25,000 |
| 6 Jan 10:30 | `ACCOUNT_CHANGE`: slot 19, credit limit 80,000 | dropped | 85,000 | 60,000 | 0 | 25,000 |
| 7 Jan 10:30 | `ACCOUNT_CHANGE`: slot 20, credit limit 75,000 | dropped | 75,000 | 60,000 | 0 | 15,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 85,000 | 1 | 21,188 | 90,000 | 0 |
| 19 | 1 | 1 | 80,000 | 3 | 21,187 | 0 | 0 |
| 20 | 1 | 1 | 75,000 | 1 | 21,190 | 85,000 | 0 |

Change 4 comes while 1, 2 and 3 are missing and is refused. The arrival of change 1 leaves only two empty places before it, and it stays refused all the same, also when it is sent again. Change 5 has the places 2 and 3 empty before it; that of the refused change 4 is not empty. So it is applied.

## N10: the gap filled in the same window

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 19, credit limit 80,000 | dropped | | | | |
| 4 Jan 10:40 | `ACCOUNT_CHANGE`: slot 16, credit limit 85,000 | dropped | 80,000 | 60,000 | 0 | 20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 85,000 | 2 | 21,187 | 0 | 0 |
| 19 | 1 | 1 | 80,000 | 1 | 21,187 | 90,000 | 0 |

The step takes the new changes in ascending number, whatever their order in the window. Change 1 passes, and then only two places before change 4 are empty. N9 and N10 have the same three records and differ by a TICK between two of them.

## N11: the first change of all has a number too high

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 18, credit limit 90,000 | dropped | 100,000 | 60,000 | 0 | 40,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 50,000 | 60,000 | 0 | −10,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 55,000 | dropped | 55,000 | 60,000 | 0 | −5,000 |
| 6 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 65,000 | dropped | 65,000 | 60,000 | 0 | 5,000 |
| 7 Jan 10:30 | `ACCOUNT_CHANGE`: slot 19, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 1 | 21,187 | 100,000 | 0 |
| 16 | 1 | 1 | 55,000 | 1 | 21,188 | 50,000 | 0 |
| 17 | 1 | 1 | 65,000 | 1 | 21,189 | 55,000 | 0 |
| 18 | 1 | 1 | 90,000 | 3 | 21,186 | 0 | 0 |
| 19 | 1 | 1 | 90,000 | 1 | 21,190 | 65,000 | 0 |

Before the first change all places below it count, so change 3 has three empty ones before it. This is the price of the bound: a change meant by the issuer is lost because it ran ahead of three others. The issuer sends its value again under the next number, 4.

## N12: the first change of all has the number 2

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 80,000 | dropped | 80,000 | 60,000 | 0 | 20,000 |

At the end, slot 15 is empty.
At the end, slot 16 is empty.

Two places are empty, the greatest number allowed.

## N13: two kinds interleaved

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` | `request_limit` |
|---|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 | 0 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, request limit 3 | dropped | 90,000 | 60,000 | 0 | 30,000 | 3 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 90,000 | 60,000 | 0 | 30,000 | 3 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 2 | 21,188 | 0 | 0 |
| 16 | 1 | 2 | 3 | 1 | 21,187 | 0 | 0 |
| 17 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |

The numbers are one series for both kinds, and "overtaken" is judged for each kind. Change 1 comes behind change 2 and is applied, because change 2 is of the other kind. Change 0 is overtaken by change 2.

## N14: one wrong high number

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 22, credit limit 1 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 80,000 | dropped | 80,000 | 60,000 | 0 | 20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 80,000 | 1 | 21,188 | 90,000 | 0 |
| 22 | 1 | 1 | 1 | 3 | 21,187 | 0 | 0 |

Six places before change 7 are empty. Without the bound a limit of 1 cent would hold for the rest of the run: 7 is the last number, and nothing could overtake it.

## N15: three records that pin a limit low

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 1 | dropped | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 20, credit limit 1 | dropped | | | | |
| 3 Jan 10:50 | `ACCOUNT_CHANGE`: slot 22, credit limit 1 | dropped | 1 | 60,000 | 0 | −59,999 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | | | | |
| 4 Jan 10:40 | `ACCOUNT_CHANGE`: slot 21, credit limit 90,000 | dropped | 1 | 60,000 | 0 | −59,999 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 100 | declined, code 2 | 1 | 60,000 | 0 | −59,999 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 2 | 21,187 | 0 | 0 |
| 17 | 1 | 1 | 1 | 2 | 21,186 | 0 | 0 |
| 20 | 1 | 1 | 1 | 2 | 21,186 | 0 | 0 |
| 21 | 1 | 1 | 90,000 | 2 | 21,187 | 0 | 0 |
| 22 | 1 | 1 | 1 | 1 | 21,186 | 100,000 | 0 |

The numbers 2, 5 and 7 each have two empty places or fewer before them. Whoever can send records in the issuer's name needs three to use up the numbers, and one window is enough. The issuer's own changes come too late for the rest of the run.

## N16: one record that silences a change to come

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 100,000 | dropped | 100,000 | 60,000 | 0 | 40,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 40,000 | dropped | 100,000 | 60,000 | 0 | 40,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 40,000 | approved, emitted | 100,000 | 60,000 | 40,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 3 | 1 | 100,000 | 1 | 21,186 | 100,000 | 0 |

The first record sets the value that is in force already. It is applied like any other and uses the place. The issuer's cut to 40,000 then has no effect, and bit 1 of `legs` is its only trace. The issuer has to send it again as change 1.

## N17: a limit pushed to the top

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 99,999,999 | dropped | 99,999,999 | 60,000 | 0 | 99,939,999 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 99,939,999 | approved, emitted | 99,999,999 | 60,000 | 99,939,999 | 0 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 100,000 | dropped | 100,000 | 60,000 | 99,939,999 | −99,899,999 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 99,999,999 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 100,000 | 1 | 21,188 | 99,999,999 | 99,939,999 |

One record is enough to lend up to 999,999.99 dollars on one account until the issuer sends the next number. `100,000 − 60,000 − 99,939,999 = −99,899,999`. What was approved stays approved.

## N18: all places used

Run: `Q = 2`. Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 80,000 | dropped | 80,000 | 60,000 | 0 | 20,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, `account_slot` 1, credit limit 70,000 | dead letter, reason 11 | 80,000 | 60,000 | 0 | 20,000 |
| 5 Jan 11:30 | `ACCOUNT_CHANGE`: slot 19, `account_slot` 2, credit limit 70,000 | dead letter, reason 8 | 80,000 | 60,000 | 0 | 20,000 |

At the end, slot 17 is empty.

Account 0 has the slots 15 and 16, account 1 the slots 17 and 18, and `slot_count` is 19. A third change of account 0 names the first place of account 1 and does not belong to it. A third change of account 1, the last account, names a slot behind the table. Both stand in the dead letters.

## N19: a run without places

Run: `Q = 0`. Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dead letter, reason 8 | 100,000 | 60,000 | 0 | 40,000 |
| 3 Jan 11:30 | `ACCOUNT_CHANGE`: slot 1, credit limit 90,000 | dead letter, reason 11 | 100,000 | 60,000 | 0 | 40,000 |

## N20: three changes lost in a row

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 19, credit limit 80,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 20, credit limit 75,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 6 Jan 10:30 | `ACCOUNT_CHANGE`: slot 21, credit limit 70,000 | dropped | 90,000 | 60,000 | 0 | 30,000 |
| 7 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 85,000 | dropped | 85,000 | 60,000 | 0 | 25,000 |
| 8 Jan 10:30 | `ACCOUNT_CHANGE`: slot 22, credit limit 65,000 | dropped | 65,000 | 60,000 | 0 | 5,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 1 | 85,000 | 1 | 21,190 | 90,000 | 0 |
| 19 | 1 | 1 | 80,000 | 3 | 21,187 | 0 | 0 |
| 20 | 1 | 1 | 75,000 | 3 | 21,188 | 0 | 0 |
| 21 | 1 | 1 | 70,000 | 3 | 21,189 | 0 | 0 |
| 22 | 1 | 1 | 65,000 | 1 | 21,191 | 85,000 | 0 |

The changes 1, 2 and 3 are lost. Each later one finds the same three places empty and is refused, until the issuer repeats one of the three. Then the places 2 and 3 are the only empty ones before change 7.

## N21: both kinds in one window

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` | `request_limit` |
|---|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 90,000 | dropped | | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 16, request limit 3 | dropped | 90,000 | 60,000 | 0 | 30,000 | 3 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 90,000 | 1 | 21,186 | 100,000 | 0 |
| 16 | 1 | 2 | 3 | 1 | 21,186 | 0 | 0 |

One step applies the highest change of each kind, so both changes hold. Change 1 does not overtake change 0, which is of the other kind.

## N22: one number and one value under two kinds

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` | `request_limit` |
|---|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 65,000 | dropped | | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, request limit 65,000 | dropped | 65,000 | 60,000 | 0 | 5,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 3 | 1 | 65,000 | 1 | 21,186 | 100,000 | 0 |

The value is the same, the kind is not. That is a second content for the number 0, so the first record stands and bit 1 of `legs` is set.

## O1: a change before the opening

Starts: nothing.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 0 | 0 | 0 | 0 |
| 3 Jan 10:30 | `ACCOUNT_OPEN`: slot 1, limit 100,000, cycle day 28 | dropped | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 60,000 | approved, emitted | 50,000 | 0 | 60,000 | −10,000 |
| 4 Jan 10:30 | `ACCOUNT_OPEN`: slot 1, limit 100,000, cycle day 28 | dropped | 50,000 | 0 | 60,000 | −10,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 1 | 21,186 | 100,000 | 60,000 |

After the TICK of 2 Jan 11:00, slot 15 has `state` 0, `day` 0.

The change waits in its place through every step that finds the account not open. The first step after the opening applies it. Until then the limit of the opening decides, so the purchase of 60,000 is approved. The second opening changes nothing.

## O2: changes that wait together

Starts: nothing.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `ACCOUNT_CHANGE`: slot 18, credit limit 80,000 | dropped | 0 | 0 | 0 | 0 |
| 2 Jan 12:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 70,000 | dropped | 0 | 0 | 0 | 0 |
| 3 Jan 10:30 | `ACCOUNT_OPEN`: slot 1, limit 100,000, cycle day 28 | dropped | 80,000 | 0 | 0 | 80,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 17 | 1 | 1 | 70,000 | 2 | 21,186 | 0 | 0 |
| 18 | 1 | 1 | 80,000 | 1 | 21,186 | 100,000 | 0 |

No step refuses a change of an account that is not open. The step of 3 January 11:00 judges both at once: change 2 has two empty places before it, and change 3 none after change 2. On an open account the step of 2 January 11:00 would have refused change 3 (N11).

## O3: both records for a request limit before the opening

Starts: nothing.

| At | Record | Outcome | `credit_limit` | `request_limit` | `cycle_requests` | `limit_next` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `LIMIT_SET`: slot 1, 5 | dropped | | | | |
| 2 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, request limit 8 | dropped | 0 | 5 | 0 | 0 |
| 3 Jan 10:30 | `ACCOUNT_OPEN`: slot 1, limit 100,000, cycle day 28 | dropped | 100,000 | 8 | 0 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 2 | 8 | 1 | 21,186 | 5 | 0 |

A `LIMIT_SET` acts when it is read, on an account that is not open too. A numbered change waits for the opening.

## L1: a limit lowered, still above the debt

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 0 | 10,000 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 10,001 | declined, code 2 | 70,000 | 60,000 | 0 | 10,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted | 70,000 | 60,000 | 10,000 | 0 |
| 4 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 1 | declined, code 2 | 70,000 | 60,000 | 10,000 | 0 |

`70,000 − 60,000 = 10,000`. Exactly that much can be spent, and not a cent more.

## L2: lowered below the debt, then a payment

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 40,000 | dropped | 40,000 | 60,000 | 0 | −20,000 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 1 | declined, code 2 | 40,000 | 60,000 | 0 | −20,000 |
| 5 Jan 10:30 | `PAYMENT`: slot 3, number 0, 30,000 | dropped | 40,000 | 30,000 | 0 | 10,000 |
| 6 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted | 40,000 | 30,000 | 10,000 | 0 |

The first 20,000 of the payment bring the account back to its limit, and the other 10,000 can be spent.

## L3: lowered below debt and hold together

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 4 Jan 10:30 | `CLEARING`: slot 8, 20,000 | dropped | 70,000 | 80,000 | 0 | −10,000 |
| 5 Jan 10:30 | `PAYMENT`: slot 3, number 0, 15,000 | dropped | 70,000 | 65,000 | 0 | 5,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 70,000 | 1 | 21,186 | 100,000 | 20,000 |

At the end, slot 8 has `state` 2, `flags` 0, `posted` 20,000.

The approval stands and is charged in full. No fee is added: 60,000 and 20,000 make 80,000.

## L4: a clearing above the hold

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 4 Jan 10:30 | `CLEARING`: slot 8, 25,000 | dropped | 70,000 | 85,000 | 0 | −15,000 |

At the end, slot 8 has `state` 2, `flags` 2, `posted` 25,000.

The 5,000 above the approval are posted and flagged as at every limit.

## L5: a clearing after the hold has ended

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 9 Jan 00:00 | — | — | 70,000 | 60,000 | 0 | 10,000 |
| 9 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 10,000 | approved, emitted | 70,000 | 60,000 | 10,000 | 0 |
| 10 Jan 10:30 | `CLEARING`: slot 8, 20,000 | dropped | 70,000 | 80,000 | 10,000 | −20,000 |

At the end, slot 8 has `state` 4, `flags` 4, `posted` 20,000.

The hold was confirmed on 1 January at 10:00 and expires with the first day closed after seven days, at 00:00 on the 9th. The credit it held is spent again before the clearing comes, and the account ends 20,000 above its limit, without a fee.

## L6: clearing in two parts

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 4 Jan 10:30 | `CLEARING`: slot 8, `part` 0, `more` 1, 5,000 | dropped | 70,000 | 65,000 | 15,000 | −10,000 |
| 5 Jan 10:30 | `CLEARING`: slot 8, `part` 1, `more` 0, 5,000 | dropped | 70,000 | 70,000 | 0 | 0 |

A part moves its amount from hold to debt, and what is left does not change. The final part gives back the 10,000 that the merchant did not use.

## L7: a part of the approval taken back

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 4 Jan 10:30 | `REVERSAL`: slot 8, 15,000 | dropped | 70,000 | 60,000 | 5,000 | 5,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 5,001 | declined, code 2 | 70,000 | 60,000 | 5,000 | 5,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 5,000 | approved, emitted | 70,000 | 60,000 | 10,000 | 0 |

The credit comes back against the limit in force, not against the one under which it was approved. Of the 15,000 released, 10,000 only bring the account back to its limit.

## L8: all of it taken back, and still above the limit

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 50,000 | 60,000 | 20,000 | −30,000 |
| 4 Jan 10:30 | `REVERSAL`: slot 8, 20,000 | dropped | 50,000 | 60,000 | 0 | −10,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 1 | declined, code 2 | 50,000 | 60,000 | 0 | −10,000 |

At the end, slot 8 has `state` 5.

## L9: a cut, a restart and a request in one window

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | | | | |
| 3 Jan 10:35 | `CHECKPOINT` | the process ends | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 30,000 | approved, emitted | 70,000 | 60,000 | 30,000 | −20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 70,000 | 1 | 21,186 | 100,000 | 30,000 |

At the end, slot 15 has `next_request` 2.

The change is stored and not in force. The request is decided under the old limit: `100,000 − 60,000 = 40,000`. The table at the CHECKPOINT holds the change in state 0, and the new process applies it at 11:00.

## L10: the same window in the other order

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 30,000 | approved, emitted | | | | |
| 3 Jan 10:35 | `CHECKPOINT` | the process ends | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 30,000 | −20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 70,000 | 1 | 21,186 | 100,000 | 30,000 |

At the end, slot 15 has `next_request` 2.

L9 and L10 end alike. Inside a window the order of a change and a request makes no difference.

## L11: a raise and a request that needs it

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 150,000 | dropped | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 50,000 | declined, code 2 | 150,000 | 60,000 | 0 | 90,000 |
| 3 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 50,000 | approved, emitted | 150,000 | 60,000 | 50,000 | 40,000 |

In the window of the change only 40,000 are left. The decline is final. The cardholder asks again after the step and is approved.

## L12: a limit of 0

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 0 | dropped | 0 | 60,000 | 0 | −60,000 |
| 4 Jan 10:30 | `PAYMENT`: slot 3, number 0, 60,000 | dropped | 0 | 0 | 0 | 0 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 1 | declined, code 2 | 0 | 0 | 0 | 0 |

The account stays open and lends nothing. The answer is the code for insufficient credit, not that for an account that is not open.

## L13: a limit of 0 and a credit balance

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 5,000 | dropped | 100,000 | −5,000 | 0 | 105,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 0 | dropped | 0 | −5,000 | 0 | 5,000 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 5,000 | approved, emitted | 0 | −5,000 | 5,000 | 0 |
| 5 Jan 10:30 | `CLEARING`: slot 7, 5,000 | dropped | 0 | 0 | 0 | 0 |

The cardholder can still spend the money that is the cardholder's own.

## L14: lowered to the cent

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 80,000 | dropped | 80,000 | 60,000 | 20,000 | 0 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 79,999 | dropped | 79,999 | 60,000 | 20,000 | −1 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 80,000 | 1 | 21,186 | 100,000 | 20,000 |
| 16 | 1 | 1 | 79,999 | 1 | 21,187 | 80,000 | 20,000 |

## L15: lowered and raised again

Starts: owes 60,000 and holds 20,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 20,000 | −10,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 90,000 | dropped | 90,000 | 60,000 | 20,000 | 10,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 70,000 | 1 | 21,186 | 100,000 | 20,000 |
| 16 | 1 | 1 | 90,000 | 1 | 21,187 | 70,000 | 20,000 |

At the end, slot 15 has `next_request` 2.
At the end, slot 16 has `next_request` 2.

## L16: above the limit over two statements

Run: `DAYS = 60`. Starts: owes 60,000, cycle day 10.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 17, credit limit 40,000 | dropped | 40,000 | 60,000 | 0 | −20,000 |
| 11 Jan 00:00 | — | — | 40,000 | 60,000 | 0 | −20,000 |
| 6 Feb 00:00 | — | — | 40,000 | 62,500 | 0 | −22,500 |

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 60,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.
`statement(0, 1)`, slot 6: `previous_balance` 60,000, `purchases` 0, `purchase_count` 0, `payments` 0, `late_fee` 2,500, `new_balance` 62,500, `closing_day` 21,224 (10 Feb), `cut_day` 21,225 (11 Feb), `due_day` 21,248 (5 Mar), `minimum_due` 3,125, `flags` 1.

Neither statement says anything of the limit, and both are those of an account whose limit was never touched. The minimum follows from the balance: `max(2,500, 600)`, then `max(2,500, 625 + 2,500)`. The one fee is the late fee for the missed minimum, the lesser of 3,000 and 2,500.

## L17: a change in the step that closes a cycle

Starts: owes 60,000, cycle day 10.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 10 Jan 23:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 40,000 | dropped | | | | |
| 10 Jan 23:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 10,000 | approved, emitted | 40,000 | 60,000 | 10,000 | −30,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 40,000 | 1 | 21,193 | 100,000 | 10,000 |

At the end, slot 15 has `next_request` 2.

`statement(0, 0)`, slot 5: `previous_balance` 0, `purchases` 60,000, `purchase_count` 1, `payments` 0, `late_fee` 0, `new_balance` 60,000, `closing_day` 21,193 (10 Jan), `cut_day` 21,194 (11 Jan), `due_day` 21,219 (5 Feb), `minimum_due` 2,500, `flags` 0.

The window ends at 00:00 on the 11th, so it ends on the 10th, and that is the stored day.

## L18: a payment and a cut in one window

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 40,000 | dropped | | | | |
| 3 Jan 10:40 | `PAYMENT`: slot 3, number 0, 30,000 | dropped | 40,000 | 30,000 | 0 | 10,000 |

## L19: a declined purchase that is cleared all the same

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | 70,000 | 60,000 | 0 | 10,000 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 20,000 | declined, code 2 | 70,000 | 60,000 | 0 | 10,000 |
| 5 Jan 10:30 | `CLEARING`: slot 8, 20,000 | dropped | 70,000 | 80,000 | 0 | −10,000 |

At the end, slot 8 has `state` 3, `flags` 1, `posted` 20,000.

## L20: the ends of the range

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit −1 | dead letter, reason 11 | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 15, credit limit 100,000,000 | dead letter, reason 11 | 100,000 | 60,000 | 0 | 40,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 0 | dropped | 0 | 60,000 | 0 | −60,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 99,999,999 | dropped | 99,999,999 | 60,000 | 0 | 99,939,999 |

A dead letter leaves its place empty, so the number can be used again.

## L21: a cut while the account is in credit and has a hold

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 5,000 | dropped | 100,000 | −5,000 | 0 | 105,000 |
| 2 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 20,000 | approved, emitted | 100,000 | −5,000 | 20,000 | 85,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 10,000 | dropped | 10,000 | −5,000 | 20,000 | −5,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 10,000 | 1 | 21,186 | 100,000 | 20,000 |

At the end, slot 15 has `next_request` 1.

Asked after the TICK of 3 Jan 11:00: `payout_limit` 30,000, `credit` 5,000, `room` 15,000, `paid` 5,000.

`10,000 + 5,000 − 20,000 = −5,000` is left, and by that alone a payout would be 0. The hold is older than the cut, so it counts beside the new limit: `10,000 + 20,000 = 30,000`, which is below the 100,000 of before. `30,000 + 5,000 − 20,000 = 15,000` is the room, and the 5,000 are paid in full.

## L22: a cut to 0 with a large credit and a large hold

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 5,000,000 | dropped | 100,000 | −5,000,000 | 0 | 5,100,000 |
| 2 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 5,000,000 | approved, emitted | 100,000 | −5,000,000 | 5,000,000 | 100,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 0 | dropped | 0 | −5,000,000 | 5,000,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 0 | 1 | 21,186 | 100,000 | 5,000,000 |

At the end, slot 15 has `next_request` 1.

Asked after the TICK of 3 Jan 11:00: `payout_limit` 100,000, `credit` 5,000,000, `room` 100,000, `paid` 100,000.

The hold alone would allow `0 + 5,000,000`, but no payout goes beyond the greatest limit of the account, 100,000. The room is `100,000 + 5,000,000 − 5,000,000 = 100,000`. So much would have been paid a minute before the cut.

## L23: a TICK that is ignored

Starts: owes 60,000.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 70,000 | dropped | | | | |
| 3 Jan 10:35 | `TICK`, stamped 3 Jan 09:00 | ignored | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 30,000 | approved, emitted | 70,000 | 60,000 | 30,000 | −20,000 |

A TICK that does not advance the time settles nothing and puts no change into force. Otherwise the request would meet 10,000 and be declined.

## L24: a hold from before the cut is gone, and a new one is there

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 60,000 | approved, emitted | 100,000 | 0 | 60,000 | 40,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 10,000 | dropped | 10,000 | 0 | 60,000 | −50,000 |
| 4 Jan 10:30 | `REVERSAL`: slot 7, 60,000 | dropped | 10,000 | 0 | 0 | 10,000 |
| 5 Jan 10:30 | `PAYMENT`: slot 3, number 0, 50,000 | dropped | 10,000 | −50,000 | 0 | 60,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 60,000 | approved, emitted | 10,000 | −50,000 | 60,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 10,000 | 1 | 21,186 | 100,000 | 60,000 | 1 |

Asked after the TICK of 3 Jan 11:00: `payout_limit` 70,000, `credit` 0, `room` 10,000, `paid` 0.
Asked after the TICK of 5 Jan 11:00: `payout_limit` 10,000, `credit` 50,000, `room` 60,000, `paid` 50,000.
Asked after the TICK of 5 Jan 12:00: `payout_limit` 10,000, `credit` 50,000, `room` 0, `paid` 0.

At the cut one request had been made, number 0, so `next_request` is 1. The new purchase is number 1. It is as large as the old hold, and the sums alone take one for the other: `60,000` held now, `60,000` held at the cut. By its number it is a request from after the cut and has to fit the limit of 10,000 together with the credit, which it does to the cent. A payout of 50,000 would leave 60,000 owed under a limit of 10,000 once it is charged.

## L25: an old hold and a new one

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 40,000 | dropped | 100,000 | −40,000 | 0 | 140,000 |
| 2 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 20,000 | approved, emitted | 100,000 | −40,000 | 20,000 | 120,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 10,000 | dropped | 10,000 | −40,000 | 20,000 | 30,000 |
| 4 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 30,000 | approved, emitted | 10,000 | −40,000 | 50,000 | 0 |
| 5 Jan 10:30 | `REVERSAL`: slot 7, 20,000 | dropped | 10,000 | −40,000 | 30,000 | 20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 10,000 | 1 | 21,186 | 100,000 | 20,000 | 1 |

Asked after the TICK of 3 Jan 11:00: `payout_limit` 30,000, `credit` 40,000, `room` 50,000, `paid` 40,000.
Asked after the TICK of 4 Jan 11:00: `payout_limit` 30,000, `credit` 40,000, `room` 20,000, `paid` 20,000.
Asked after the TICK of 5 Jan 11:00: `payout_limit` 10,000, `credit` 40,000, `room` 20,000, `paid` 20,000.

The new purchase of 30,000 uses the limit of 10,000 and 20,000 of the credit, and those 20,000 stay until it is charged. The old one keeps nothing back while it is open, and its reversal frees nothing for a payout: `10,000 + 40,000 − 30,000 = 20,000`, as before it.

## L26: an old hold is charged in part after a cut to 0

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 30,000 | dropped | 100,000 | −30,000 | 0 | 130,000 |
| 2 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 50,000 | approved, emitted | 100,000 | −30,000 | 50,000 | 80,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 0 | dropped | 0 | −30,000 | 50,000 | −20,000 |
| 4 Jan 10:30 | `CLEARING`: slot 7, `part` 0, `more` 1, 20,000 | dropped | 0 | −10,000 | 30,000 | −20,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 0 | 1 | 21,186 | 100,000 | 50,000 | 1 |

Asked after the TICK of 3 Jan 11:00: `payout_limit` 50,000, `credit` 30,000, `room` 30,000, `paid` 30,000.
Asked after the TICK of 4 Jan 11:00: `payout_limit` 30,000, `credit` 10,000, `room` 10,000, `paid` 10,000.

What is charged has become a debit and lowers the credit. What is still open, 30,000, counts beside the limit of 0.

## L27: two cuts

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 80,000 | approved, emitted | 100,000 | 0 | 80,000 | 20,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dropped | 50,000 | 0 | 80,000 | −30,000 |
| 4 Jan 10:30 | `PAYMENT`: slot 3, number 0, 60,000 | dropped | 50,000 | −60,000 | 80,000 | 30,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 30,000 | approved, emitted | 50,000 | −60,000 | 110,000 | 0 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 10,000 | dropped | 10,000 | −60,000 | 110,000 | −40,000 |
| 6 Jan 10:30 | `REVERSAL`: slot 7, 80,000 | dropped | 10,000 | −60,000 | 30,000 | 40,000 |
| 6 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 40,000 | approved, emitted | 10,000 | −60,000 | 70,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 50,000 | 1 | 21,186 | 100,000 | 80,000 | 1 |
| 16 | 1 | 1 | 10,000 | 1 | 21,188 | 50,000 | 110,000 | 2 |

Asked after the TICK of 4 Jan 12:00: `payout_limit` 100,000, `credit` 60,000, `room` 50,000, `paid` 50,000.
Asked after the TICK of 5 Jan 11:00: `payout_limit` 100,000, `credit` 60,000, `room` 50,000, `paid` 50,000.
Asked after the TICK of 6 Jan 11:00: `payout_limit` 40,000, `credit` 60,000, `room` 70,000, `paid` 60,000.
Asked after the TICK of 6 Jan 12:00: `payout_limit` 40,000, `credit` 60,000, `room` 30,000, `paid` 30,000.

After both cuts three amounts are compared. All holds stay within the greatest limit, 100,000. Those from after the first cut stay within 50,000, the greatest since, beside the 80,000 from before it: `50,000 + 80,000 = 130,000`. Those from after the second stay within 10,000, beside the 110,000 from before it: `10,000 + 110,000 = 120,000`. The least is 100,000, as before the second cut, so that cut keeps nothing back. Of the two cuts by themselves the first would allow `10,000 + 80,000 = 90,000`, and the second 50,000, the limit before it. With the greater of the two only 40,000 would be paid.

On 6 January the 80,000 are gone. The purchase of 30,000 is from before the second cut: `50,000 + 0` and `10,000 + 30,000`, so 40,000. The new purchase of 40,000 is under the limit of 10,000, and 30,000 of the credit stay for it.

## L28: a cut and a raise

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 20,000 | dropped | 100,000 | −20,000 | 0 | 120,000 |
| 2 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 60,000 | approved, emitted | 100,000 | −20,000 | 60,000 | 60,000 |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 10,000 | dropped | 10,000 | −20,000 | 60,000 | −30,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 16, credit limit 50,000 | dropped | 50,000 | −20,000 | 60,000 | 10,000 |
| 5 Jan 10:30 | `PAYMENT`: slot 3, number 1, 40,000 | dropped | 50,000 | −60,000 | 60,000 | 50,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 50,000 | approved, emitted | 50,000 | −60,000 | 110,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 10,000 | 1 | 21,186 | 100,000 | 60,000 | 1 |
| 16 | 1 | 1 | 50,000 | 1 | 21,187 | 10,000 | 60,000 | 1 |

Asked after the TICK of 3 Jan 11:00: `payout_limit` 70,000, `credit` 20,000, `room` 30,000, `paid` 20,000.
Asked after the TICK of 4 Jan 11:00: `payout_limit` 100,000, `credit` 20,000, `room` 60,000, `paid` 20,000.
Asked after the TICK of 5 Jan 12:00: `payout_limit` 100,000, `credit` 60,000, `room` 50,000, `paid` 50,000.

The raise ends the 10,000 for new purchases too: since the cut the greatest limit is 50,000. The old hold of 60,000 beside it would make 110,000, and the greatest limit of all, 100,000, is less. The result is that of one cut from 100,000 to 50,000.

## L29: the record of a request comes after the cut

Starts: open.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `PAYMENT`: slot 3, number 0, 50,000 | dropped | 100,000 | −50,000 | 0 | 150,000 |
| 3 Jan 10:20 | `AUTH_DECIDE`: slot 7, 60,000 | approved, emitted | | | | |
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 10,000 | dropped | 10,000 | −50,000 | 0 | 60,000 |
| 4 Jan 10:30 | `AUTH_RECORD`: slot 7, 60,000 | dropped | 10,000 | −50,000 | 60,000 | 0 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` | `next_request` |
|---|---|---|---|---|---|---|---|---|
| 15 | 1 | 1 | 10,000 | 1 | 21,186 | 100,000 | 0 | 1 |

At the end, slot 0 has `recon_breaks` 1.

Asked after the TICK of 4 Jan 11:00: `payout_limit` 10,000, `credit` 50,000, `room` 0, `paid` 0.

The request is from before the cut, but it held nothing then: `held_before` is 0, and no more than that counts beside the new limit. A stream in which the two records of a request stand in one window has no such case; here the step of 3 January counts a break.

## R1: a request limit lowered below the count

Run: `N = 14`. Starts: open, cycle day 10.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 10 | dropped | 10 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 13, 1,000 | approved, emitted | 10 | 7 | 7 | 93,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 5 | dropped | 5 | 7 | 7 | 93,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 14, 1,000 | declined, code 5 | 5 | 7 | 8 | 93,000 |
| 11 Jan 00:00 | — | — | 5 | 0 | 8 | 100,000 |
| 11 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 15 to 19, 1,000 | approved, emitted | 5 | 5 | 13 | 95,000 |
| 11 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 20, 1,000 | declined, code 5 | 5 | 5 | 14 | 95,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 35 | 1 | 2 | 5 | 1 | 21,187 | 10 | 0 |

At the end, slot 35 has `next_request` 0.

The change leaves the count at 7, above the limit of 5. Requests are declined until the cycle closes, and then five are free. The seven holds expire at the same midnight.

## R2: lowered and raised in one cycle

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 10 | dropped | 10 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 13, 1,000 | approved, emitted | 10 | 7 | 7 | 93,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 5 | dropped | 5 | 7 | 7 | 93,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 14, 1,000 | declined, code 5 | 5 | 7 | 8 | 93,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 36, request limit 10 | dropped | 10 | 7 | 8 | 93,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 15 to 17, 1,000 | approved, emitted | 10 | 10 | 11 | 90,000 |
| 5 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 18, 1,000 | declined, code 5 | 10 | 10 | 12 | 90,000 |

`10 − 7 = 3` more. The declined request in between was not counted.

## R3: a limit removed, and the old record again

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 3 | dropped | 3 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 9, 1,000 | approved, emitted | 3 | 3 | 3 | 97,000 |
| 3 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 1,000 | declined, code 5 | 3 | 3 | 4 | 97,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 65,535 | dropped | 65,535 | 3 | 4 | 97,000 |
| 5 Jan 10:30 | `LIMIT_SET`: slot 1, 3 | dropped | 65,535 | 3 | 4 | 97,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 11 to 12, 1,000 | approved, emitted | 65,535 | 3 | 4 | 95,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 35 | 1 | 2 | 65,535 | 1 | 21,187 | 3 | 0 |

If "removed" were stored as 0, the repeated `LIMIT_SET` would bring the limit of 3 back.

## R4: a first limit by a numbered change

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 8, 1,000 | approved, emitted | 0 | 0 | 0 | 98,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 3 | dropped | 3 | 0 | 0 | 98,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 9 to 11, 1,000 | approved, emitted | 3 | 3 | 5 | 95,000 |
| 4 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 1,000 | declined, code 5 | 3 | 3 | 6 | 95,000 |

The two requests from before the limit do not count, as with a `LIMIT_SET`.

## R5: a `LIMIT_SET` after a numbered change

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 8 | dropped | 8 | 0 | 0 | 100,000 |
| 4 Jan 10:30 | `LIMIT_SET`: slot 1, 3 | dropped | 8 | 0 | 0 | 100,000 |

A `LIMIT_SET` sets a limit only where there is none.

## R6: both records in one window

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 8 | dropped | | | | |
| 3 Jan 10:35 | `LIMIT_SET`: slot 1, 3 | dropped | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 9, 1,000 | approved, emitted | | | | |
| 3 Jan 10:45 | `LIMIT_SET`: slot 1, 5 | dropped | | | | |
| 3 Jan 10:50 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 1,000 | declined, code 5 | 8 | 3 | 4 | 97,000 |

| Slot | `legs` | `kind` | `value` | `state` | `day` | `old_value` | `held_before` |
|---|---|---|---|---|---|---|---|
| 35 | 1 | 2 | 8 | 1 | 21,186 | 3 | 0 |

The `LIMIT_SET` of 3 holds at once and declines the fourth request. The numbered change holds from the end of the window on and replaces it.

## R7: the greatest limit before version 24

Run: `R = 7`, `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 65,535 | dropped | 65,535 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 1,000 | approved, emitted | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 1,000 | declined, code 5 | 65,535 | 1 | 2 | 99,000 |

In versions 5 and 7, 65,535 is a limit like any other. The request with number 0 is overtaken by that with number 1 and declined, although `65,535 − 1 = 65,534` requests are left.

## R8: the same records at version 24

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 65,535 | dropped | 65,535 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 8, 1,000 | approved, emitted | | | | |
| 3 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 7, 1,000 | approved, emitted | 65,535 | 0 | 0 | 98,000 |

The value means "no limit" now, whichever record wrote it. Nothing is counted.

## R9: a request overtaken after the removal

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 10 | dropped | 10 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 1,000 | approved, emitted | 10 | 1 | 3 | 99,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 65,535 | dropped | 65,535 | 1 | 3 | 99,000 |
| 5 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 1,000 | approved, emitted | 65,535 | 1 | 3 | 98,000 |

The numbers 0 and 1 are lower than the highest tested one. A cardholder without a limit is not declined for the order in which two requests came.

## R10: a new limit after a removal, in the same cycle

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 10 | dropped | 10 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 13, 1,000 | approved, emitted | 10 | 7 | 7 | 93,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 65,535 | dropped | 65,535 | 7 | 7 | 93,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 14 to 16, 1,000 | approved, emitted | 65,535 | 7 | 7 | 90,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 36, request limit 9 | dropped | 9 | 7 | 7 | 90,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 17 to 18, 1,000 | approved, emitted | 9 | 9 | 12 | 88,000 |
| 5 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 19, 1,000 | declined, code 5 | 9 | 9 | 13 | 88,000 |

The three requests made without a limit are not counted. `9 − 7 = 2` are left.

## R11: a repeated leg from the time without a limit

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 10 | dropped | 10 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 13, 1,000 | approved, emitted | 10 | 7 | 7 | 93,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 65,535 | dropped | 65,535 | 7 | 7 | 93,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 14 to 16, 1,000 | approved, emitted | 65,535 | 7 | 7 | 90,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 36, request limit 9 | dropped | 9 | 7 | 7 | 90,000 |
| 5 Jan 11:30 | `AUTH_DECIDE`: slot 14, 1,000 | dropped | 9 | 8 | 8 | 90,000 |
| 5 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 17, 1,000 | approved, emitted | 9 | 9 | 11 | 89,000 |
| 5 Jan 13:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 18, 1,000 | declined, code 5 | 9 | 9 | 12 | 89,000 |

The request with number 7 was not tested while there was no limit, so its repeated leg counts now. It gets no second answer. Version 5 does the same with a leg from before a first `LIMIT_SET`.

## R12: a raise in the window of a request

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 2 | dropped | 2 | 0 | 0 | 100,000 |
| 3 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 8, 1,000 | approved, emitted | 2 | 2 | 2 | 98,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 4 | dropped | | | | |
| 4 Jan 10:40 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 9, 1,000 | declined, code 5 | 4 | 2 | 3 | 98,000 |
| 4 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 10 to 11, 1,000 | approved, emitted | 4 | 4 | 5 | 96,000 |
| 4 Jan 12:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 12, 1,000 | declined, code 5 | 4 | 4 | 6 | 96,000 |

## R13: a change in the step that closes a cycle

Run: `N = 14`. Starts: open, cycle day 10.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 09:30 | `LIMIT_SET`: slot 1, 5 | dropped | 5 | 0 | 0 | 100,000 |
| 9 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slots 7 to 9, 1,000 | approved, emitted | 5 | 3 | 3 | 97,000 |
| 10 Jan 23:30 | `ACCOUNT_CHANGE`: slot 35, request limit 1 | dropped | 1 | 0 | 3 | 97,000 |
| 11 Jan 10:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 10, 1,000 | approved, emitted | 1 | 1 | 4 | 96,000 |
| 11 Jan 11:30 | `AUTH_DECIDE`, `AUTH_RECORD`: slot 11, 1,000 | declined, code 5 | 1 | 1 | 5 | 96,000 |

The step first closes the cycle, which sets the count to 0, and then applies the change.

## R14: the ends of the range

Run: `N = 14`. Starts: open.

| At | Record | Outcome | `request_limit` | `cycle_requests` | `limit_next` | `open_to_buy` |
|---|---|---|---|---|---|---|
| 3 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 0 | dead letter, reason 11 | | | | |
| 3 Jan 10:40 | `ACCOUNT_CHANGE`: slot 35, request limit 65,536 | dead letter, reason 11 | | | | |
| 3 Jan 10:45 | `ACCOUNT_CHANGE`: slot 35, `payload[5]` 1, request limit 7 | dead letter, reason 11 | | | | |
| 3 Jan 10:50 | `ACCOUNT_CHANGE`: slot 35, kind 3 with the value 5 | dead letter, reason 11 | 0 | 0 | 0 | 100,000 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 35, request limit 1 | dropped | 1 | 0 | 0 | 100,000 |
| 5 Jan 10:30 | `ACCOUNT_CHANGE`: slot 36, request limit 65,535 | dropped | 65,535 | 0 | 0 | 100,000 |

## X1: parameters

`A = 2`, `DAYS = 31` and the other values as above, except where the table names them.

| `R` | `A` | `N` | `Q` | Outcome |
|---|---|---|---|---|
| 24 | 2 | 4 | 0 | accepted |
| 24 | 2 | 4 | 8 | accepted |
| 24 | 2 | 2,047 | 255 | accepted |
| 24 | 2 | 4 | 256 | refused |
| 24 | 2 | 4 | −1 | refused |
| 24 | 2 | 2,048 | 8 | refused |
| 24 | 2 | 0 | 8 | refused |
| 24 | 16,582,885 | 1 | 255 | accepted |
| 24 | 16,582,886 | 1 | 255 | refused |
| 23 | 2 | 4 | 8 | refused |
| 8 | 2 | 4 | 8 | refused |
| 6 | 2 | 4 | 8 | refused |
| 25 | 2 | 4 | 8 | refused |

With `C = 1`, `N = 1` and `Q = 255` an account has `2 + 1 + 1 + 255 = 259` slots. `1 + 16,582,885 × 259 = 4,294,967,216`, and the greatest `slot_count` is 4,294,967,295. One account more makes 4,294,967,475.

## X2: numbered changes in a run that changes from version 4 to version 5

Run: `R = 5`. Starts: owes 60,000. Version 4 applies the stream up to the CHECKPOINT of 3 Jan 00:00, version 5 after it.

| At | Record | Outcome | `credit_limit` | `posted_balance` | `confirmed_holds` | `open_to_buy` | `request_limit` |
|---|---|---|---|---|---|---|---|
| 2 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, credit limit 50,000 | dead letter, reason 8 | | | | | |
| 2 Jan 10:40 | `ACCOUNT_CHANGE`: slot 1, credit limit 50,000 | dead letter, reason 11 | 100,000 | 60,000 | 0 | 40,000 | 0 |
| 4 Jan 10:30 | `ACCOUNT_CHANGE`: slot 15, request limit 5 | dead letter, reason 8 | | | | | |
| 4 Jan 10:40 | `ACCOUNT_CHANGE`: slot 1, request limit 5 | dead letter, reason 11 | 100,000 | 60,000 | 0 | 40,000 | 0 |
| 5 Jan 10:30 | `LIMIT_SET`: slot 1, 5 | dropped | 100,000 | 60,000 | 0 | 40,000 | 5 |

Neither version has CHANGE slots or knows the record kind. The table of such a run ends with slot 14. A run that names version 24 has version 24 from its first record.
