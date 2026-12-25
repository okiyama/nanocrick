# FORKS: rules version 4 (interest), model A

Written from `interest-specs.md` and `rules-specs.md` alone, before the examples file was opened. `python3 forks_demo.py` runs each input under both readings; the numbers below are its output. "Taken" is what `model.py` does.

Common input "A": A = 2, START_DAY = 21,184 (2028-01-01), N = 4, hourly TICKs, cycle day 1, rate 2,499, 310,000 cents bought and cleared on 1 January 15:15, nothing paid.

## Places where the text allows two outcomes

| # | Lines | Reading 1 (taken) | Reading 2 | Input on which they differ |
|---|---|---|---|---|
| F1 | `WIRE-083` against `WIRE-153` | A rate above 10,000 is dead-lettered (11, 0) | It is accepted: `WIRE-083` has no condition on `R`, is not in the table of lines that give way, lists every condition of acceptance, and asks zero only of "bytes that must be zero", which 66 to 67 no longer are | `ACCOUNT_OPEN` with rate 10,001: (11, 0) and `status` 0, or accepted and `status` 1. The two lines contradict each other. `WIRE-083` belongs in the table |
| F2 | `INV-048` (V30), "the payments of `y` credited by the end of day `d`" | A payment credited by the TICK at midnight after `d` counts for `d` (the day the step closes) | It counts for `d + 1`, the day of the TICK's timestamp. The closing definition of the line covers posting days only | A, and 1,000 paid on 28 January 23:30: `interest_sum` of statement 1 is 9,629,000; reading 2 asks 9,630,000 and reports a violation in a correct run |
| F3 | `SETTLE-093`, `u` on days after a cycle close of the same step | `u` stays the sum of all approvals the step posted, on every closed day but one that ends at `S` | Once a cycle has closed, the clearings are in the statement's `new_balance` (`STMT-035`) and no longer left out | A, no TICK from 1 February 13:00 until 4 February 01:00, 50,000 cleared on 1 February 13:00: `LEDGER.interest_sum` 639,190 (2 x 319,595) or 739,190 (2 x 369,595). The letter of the line gives reading 1 |
| F4 | `STMT-111`, a close with `grace` 0 | The sum is set to 0 although no interest was taken from it | "after the interest of the cycle has been taken from it" does not apply, so the sum stays | Rate 10,000; 100,000 bought on 1 January, 50,000 on 10 January, 100,000 paid on 20 January, then nothing: statement 2 `interest_sum` 1,465,000 or 2,715,000. `INV-048` excludes reading 2 |
| F5 | `STMT-121`, the date by which the new balance must be paid "to avoid interest on it" | `due_day` is shown on every statement | It is shown only where it is true, on statements without `NO_GRACE` | A, 319,595 (all of statement 1, which has `NO_GRACE`) paid on 10 February, before its `due_day` 24 February: 2,556,760 cent days, 1,750 cents of interest are still charged. The line promises something the rules do not keep |
| F6 | `SETTLE-098` against `INV-048`: days of the reach back | `due_day + 1 - cut_day` | `due_day - closing_day` | Cycle day 28, 1,000 cleared on 5 January, no TICK from 29 January 00:00 until 1 February 00:00: 23 days or 26; statement 1 `interest_sum` 33,000 or 36,000. They agree whenever `cut_day = closing_day + 1`. Not a contradiction if a well-formed stream excludes such a gap, which neither specs file says |
| F7 | `SETTLE-093`, `-094`: closed days before an account was opened | `status` is read at the step, so every day the step closes counts | Days before the `ACCOUNT_OPEN` do not count | 1,000 cleared on 1 January to an account opened 5 January 12:00, no TICK between 3 and 6 January 00:00: 3,000 or 1,000. `STMT-008` says this for the cycle close; no line says it for the addition |
| F8 | `SETTLE-093`: a payment inside a step of several days | It lowers every day the step closes, also those before its timestamp | Only days from its timestamp on, as `u` does for clearings | A, 100,000 paid on 9 February 12:00, no TICK between 5 and 10 February 00:00: 2,056,760 or 2,456,760 on 10 February. The letter gives reading 1; the asymmetry with clearings is stated nowhere |

F1 is an outright contradiction and F2 and F5 need a change of wording. F3, F4, F7 and F8 are decided by the letter or by another line; one more sentence would close each.

## Clear in the text, but easy to get wrong

- `NO_GRACE` ends without a payment: when a charged account's statement is cut so late that it is never tested (`SETTLE-103`), `STMT-112` sets `grace` to 0 at the next close.
- The full-balance test uses `new_balance`, the due test `minimum_due`. Paying the minimum alone gives `flags` 2, no late fee, and interest.
- `interest_sum` of the ledger grows during a cycle that is not charged, by the purchases of the cycle, and is thrown away at its close.
- The late fee is charged before the full-balance test but does not enter the reach back; it enters the balance from the next day.
