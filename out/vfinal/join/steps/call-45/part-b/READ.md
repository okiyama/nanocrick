# Call 45, part B: eleven drawn runs read record by record (cut short)

The reading was stopped on request before it was finished. Every run was played; what is missing is named under "Not done". Nothing here is committed. All runs: from this folder, `JOINED=~/projects/cy-scratch/call45.Tv4Z/frozen/gym/card-year/third-model/joined` (commit 5cd61a91), `PYTHONDONTWRITEBYTECODE=1`, through `~/projects/light.sh`. Days are days of the run (day 1 is 1 January 2028); `f` is the first day a step found open. "With" is the copy on all records, "without" the built model A on the records without the payments that came back.

## Files

| File | What |
|---|---|
| `steps.py` | one line per TICK of both accounts, with statements, payments, disputes when they change; `neg=1`, `days=` print kept days. Outputs `steps-SEED-COPY.txt` |
| `stages.py` | the comparison return by return: after each step that takes payments back, against the account without the payments taken back so far. Outputs `stages-SEED.txt` |
| `fee.py` | point A: the days of the fee counted by hand rule and compared with every TICK from the return on. Outputs `fee-SEED.txt`. **The three outputs are of the script before its last two edits** (the wording of the rate line, and three printed lines "at the return …"); the edited script parses but was not run again |
| `variant.py`, `variant-*.txt` | a side trial (copy N, below) on the eleven seeds: run |
| `variant_runs.py`, `variant-runs-15-0-*.txt` | the same over 6,000 seeds: **stopped by me before it ended; the two files are fragments without a count and prove nothing** |
| `small_case.py`, `same_tables.py` | written, **never run** |
| `show-SEED.txt` | `d45.py show` of the call's own tool, run from the folder above |

## A. Three runs with a late fee (version 15, fee 3,000): established

Command for each: `python3 fee.py ret SEED 15 3000 R4.G.F`, `python3 stages.py ret SEED 15 3000 R4.G.F X.G.F`, `python3 steps.py ret SEED 15 3000 R4.G.F`.

What the models do, seen in all three: the fee `F` that is charged again is missing on the days `A = max(D + 1, first day of the cycle in which the credit gave it back) ..= r − 1` (`D` the due day whose test charged it, `r` the `returned_day`), and the account is otherwise the one without the payments. With that rule and the truncation, `fee.py` fits every TICK from the step of the return to the end of the run (39, 33 and 27 TICKs; none apart), also after the step that closes the next due day (day 84 in all three). No dispute is credited after the return in any of them. Before the last return every stage is equal (`stages-*.txt`).

| Seed | Figures |
|---|---|
| 4418553 | rate 3,650. `D` 55, credit at `f` 62 (cycle 3, first day 62), `r` 68, `F` 3,000. `A` = 62..67: 18,000 cent-days. First step apart: day 69 00:00 (`f` 68), balance equal 74,271, sum 501,897 against 519,897. Cut of day 92: 2,306 against 2,324 cents: −18 at the end |
| 4418746 | rate 3,650. `D` 55, credit at `f` 58 (cycle 2, days 33..61), `r` 64, `F` 3,000. `A` = 56..63, 8 days: cycle 2 has 18,000 (1,861 against 1,879 cents), cycle 3 has 6,000 and 18 cents × 31 days = 558: 2,158 against 2,165. First step apart: day 66 00:00 (`f` 64), balance −18, sum −6,072. −25 at the end |
| 4418929 | **rate 9,999**, so 1,000 cent-days are not 1 cent. `D` 55, credit at `f` 62 (cycle 3), `r` 80, **`F` 2,500** (the account without the payment gets 500 of the 3,000 back as well). `A` = 62..79: 45,000 cent-days, 4,741 against 4,865 cents. First step apart: day 81 00:00 (`f` 80), balance equal, sum −45,000. −124 at the end |

Lines: `PAY-198` ("a fee that is charged again is no part of it and is owed from the day of the return") and the clause of `PAY-213`. All for the cardholder against the judge's account. `X.G.F` and `W` give the same cents (`show-*.txt`); models A and B are equal.

Against the hypothesis as worded:

1. Not "the days between the give-back and the return". In 4418746 two of the eight days (56, 57) lie before the credit: the credit takes the fee off the closed days of its cycle back to the day after the due day, and the return does not put them back.
2. "Owed from the day of the return on" is exact only in 4418746. In 4418553 and 4418929 the fee's days 56..61 lie in cycle 2, cut before the credit. They stay charged: the credit gave their interest back and the return adds it again (4418553: `interest_credited` 653 against 635, `interest_added` 108 = 90 + 18). An account that owes the fee from day `r` alone would be 18 cents below the models in 4418553. That is `payments-design.md` §8.6 and §19 item 6 (`PAY-196`), not the clause of `PAY-213`. For 4418929 the same 6 days × 2,500 are my arithmetic (about 41 cents), not a run.
3. Only a guess: why the return of 4418929 adds 507 of interest. 165 are the payment's own days in cycle 2 and 342 what the credit had given back more than without the payment (7,046 against 6,704); that about 301 of the 342 are `5,000 × 22` days was worked by hand from `steps-4418929-R4GF.txt`, not shown by a run. The balances after the return are equal, so nothing of it stays.

## B. Five runs judged "another day" under the built reading (fee 0)

Commands: `python3 stages.py ret SEED R 0 R4.G.F X.G.F`, `python3 steps.py ret SEED R 0 R4.G.F`, `python3 d45.py show ret SEED R 0 R4.G.F X.G.F W` (folder above). `X.G.F` has the same kind, cents and marks as `R4.G.F` in all five; tables were not compared byte for byte (`same_tables.py` not run).

| Seed | Established |
|---|---|
| 4415750, v15 | **The late step (PB19).** Claim 0 (20,000 of purchase 0, stamped day 42 11:30, `opened_on` 42) is taken by the step of day 43 00:00 (`f` 41), which closes due day 41 behind it: `SET_ASIDE` 1 in both. Payment 0 (40,000 of day 44) comes back at `f` 47; the test of day 41 turns; the claim is judged by its day: 0. With 0, without 1. First apart: day 48 00:00, balance +33, sum +10,033. **+191 at the end, against the cardholder.** Rate 2,400 |
| 4412815, v15 | **A credit later in the claim's cycle ended its interest.** Claim 1 (15,000 of purchase 2, `opened_on` 33, cycle 2) found interest running: 0 in both. The 60,000 of claim 0 are credited by the same step (day 35 00:00, `f` 33) after it; cycle 2 no longer begins charged. Payment 1 (60,000 of day 55) comes back at `f` 57; the test of day 55 turns; the claim is judged again and set to 1. With 1, without 0. First apart: day 58 00:00, sum −30,000. **−1,212 at the end, for the cardholder.** Rate 9,999 |
| 4413449, v15 | Same kind. Claim 2 (5,000 of purchase 1, `opened_on` 54, cycle 2): 0 in both. Credit of 30,000 at `f` 55. Payment 0 (60,000 of day 60) comes back at `f` 72. With 1, without 0. First apart: day 73 00:00, balance −20, sum −55,220. **−122, for the cardholder.** Rate 2,400 |
| 4432599, v21 | Same kind. Claim 1 (30,000 of purchase 1, `opened_on` 52, cycle 2, withdrawn day 60): 0 in both. Credit of 15,000 at `f` 61. Payment 2 (15,000 of day 58) comes back at `f` 88. With 1, without 0. First apart: day 89 00:00, balance −240 (30,000 × days 52..59), sum −6,480. **−247, for the cardholder.** Rate 3,650 |
| 4430493, v16 | **Not of this kind in cents.** Under `R4.G.F` and `X.G.F` it is `same`: 0 apart at every TICK of all four stages. The marks differ (both claims 1 against 0, from day 62 00:00) without effect, since both claims are credited in full. The −89 under `W` are B-148: `W.F` and `R4.F` are `same`, `W.G` and `R4.G` −89 (`show-4430493-copies.txt`); `purchases(33)` is −30,000 (`steps-4430493-R4G-neg.txt`), 840,000 against 870,000 cent-days at the return of `f` 60. Rate 9,999 |

Not PB20 as the example has it: in 4412815, 4413449 and 4432599 the claim found interest running with the payment and without it, and it is the judging again that sets it aside. In each the claim's day is not after the due day of its cycle, and the step changed only the test, not the beginning. The clause of `PAY-213` ("a credit given later in the cycle of the claim ended … its interest") covers them; none is a break of the line.

**Side trial, a guess beyond these seeds.** Copy N = `R4.G.F` that judges a claim again for a turned test only when `due_day < opened_on` (`variant.py`). On the eleven seeds: 4412815, 4413449 and 4432599 become `same` with equal marks, 4430493 keeps `same` and its marks become equal, the other seven keep every table (`variant-*.txt`). Not played on any example, not on model B, and the wider run was stopped.

## C. Three runs to put to their kind (fee 0): established

Command: `python3 d45.py show ret SEED R 0 W R4 R4.F R4.G R4.G.F X.G.F` (folder above), `python3 stages.py ret SEED R 0 R4.G.F R4.G X.G.F`.

| Seed | `R4.G.F` | `R4.G` | Kind |
|---|---|---|---|
| 4416618, v15 | same (4 stages, 0 apart) | wrong −16 | **B-148**, the late-cut form. Purchase 2 (30,000, day 33 09:30) is put on statement 1 by the step of day 33 12:00 (`f` 32); claim 3 names statement 2; 15,000 found wrong: `purchases(33)` = −15,000. First apart at the return of `f` 59 (day 60 00:00): 1,505,000 against 1,520,000. −15 at the cut of day 61, −16 at the end. `steps-4416618-R4G-neg.txt` |
| 4431491, v19 | same | wrong −8 | **B-148**, same form: `purchases(33)` = −7,500 (`steps-4431491-R4G-days.txt`). First apart at the return of `f` 56 (day 57 00:00): 107,500 against 115,000; 107 against 115 cents |
| 4431588, v19 | same | **same** | **Not B-148: B-149.** `W`, `R4` and `R4.F` are wrong −489, every copy with `G` is same. Under `R4`: at the return of `f` 54 the claim of day 36 keeps `SET_ASIDE` 1, sum −285,000 (15,000 × days 36..54). `stages-4431588.txt`. In its first stage (days 51..54) the marks differ, 1 against 0, with 0 apart |

## Not done

- No smallest case was played (`small_case.py` is written for the kind of 4412815 and was never run).
- `same_tables.py` never run; `fee.py` not run again after its last edits.
- The side trial over 6,000 seeds has no result.
- Nothing was entered in `BREAKS.md`; no break number was taken.
