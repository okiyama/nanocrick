# DISAGREEMENTS: model A against `interest-examples.md`

`python3 score.py <interest-examples.md>`: 47 examples, 47 equal, 0 not equal, 1,600 values compared (every table cell, every ledger snapshot, `previous_balance`, `closing_day`, `cut_day`, the tables of E39, E45 and E46, the record of E41, the texts of E25 and E47; `model.py` was not changed after the examples were opened). The prose under "Shows" was not scored. A check of the scorer: 40 single expected values raised by 1, one at a time, were all reported.

There is no misreading, no fork and no wrong value to report for any example. What remains lies between the lines of the text, or between a line and an example that agrees with the other lines.

## 1. `STMT-121` and E47 promise what the rules do not keep (error in the text)

`STMT-121` shows `due_day` as the date by which the balance must be paid "to avoid interest on it". On a statement with `NO_GRACE` the next cycle is charged from its first day whatever is paid.

- E10: S1 (`flags` 3) is 30,930, due 24 February, paid in full on 10 February. S2 still charges 30,930 x 8 = 247,440 cent-days on it, 247 of its 352 cents.
- E47 shows "the date to avoid interest 24 December 2028" for S2 of E25, which has `flags` 3. No payment by that date avoids it, except one credited on the first day of the cycle.

The line needs a condition (`NO_GRACE` 0) or another wording for the charged case. FORKS F5.

## 2. `WIRE-083` contradicts `WIRE-153` (gap in the table of lines that give way)

`WIRE-083` holds for every `R`, lists the conditions of acceptance and ends "shall accept it and not dead-letter it". An opening with rate 10,001 meets all of them at `R = 4`; `WIRE-153` and E39 dead-letter it. E39 is right by the newer line. `WIRE-083` is missing from the table in `interest-specs.md`. FORKS F1.

## 3. `INV-048` (V30) does not say on which day a payment is credited (fork)

Under the reading "day of the TICK's timestamp" a payment credited by a midnight TICK counts one day late, and V30 reports a violation in a correct run: A of FORKS, 1,000 paid 28 January 23:30, `interest_sum` 9,629,000 against 9,630,000. `SETTLE-093` lowers the balance of the day the step closes, so the definition at the end of the line, which covers posting days, must cover payments too. FORKS F2.

## 4. V30 fails on the examples with missing TICKs

Not a contradiction only if those streams are not well formed, which `rules-design.md` §9 decides and which I did not read. Neither specs file says it, and no example says so.

| Example | `interest_sum` by the rules and the example | By V30 | Why |
|---|---|---|---|
| E28 S2 | 201,970 | 471,970 | the step of 15 February credits the 30,000 to all ten days it closes, V30 to the last only: 30,000 x 9 |
| E29 S2 | 196,970 | 471,970 | the same 270,000, and the purchase of 5,000 on one day less |
| E33 S1 | 900,000 | 930,000 | `SETTLE-098` counts from `cut_day` (22 days), V30 from `closing_day` (23) |
| E37 S2 | 900,970 | 1,012,970 | `u` keeps the 4,000 out of 28 days after S1, whose `new_balance` contains them: 4,000 x 28 |

## Which forks the examples settle

F1 by E39, F3 by E37 (the other reading gives S2 1,012,970), F4 by 39 examples, F6 for the rule by E33, F8 by E28 and E29: each time the reading the model took. F2 and F7 are touched by no example. A case for F7 (cleared before the opening, opened in a step of several days) is worth adding.
