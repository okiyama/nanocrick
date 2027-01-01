
## Worked by hand against the new lines

- **RI3.** 60,000 were posted in cycle 0, so on 10 January `L = 0`, `E = 60,000` and the new part is 0 (REFUND-039). Left `60,000 − 60,000 = 0`. The test: `0 > 0` is false, so not failed (REFUND-088). Grace is kept, the sum is dropped, `new_balance = 60,000 − 60,000 = 0`. As the example.
- **RI11.** On 10, 11 and 12 January `cycle_purchases` 50,000, `n` 20,000, `u = min(20,000, 20,000 − 20,000) = 0`: 30,000 a day (REFUND-085, -086). 5 to 24 January: `30,000 × 20 = 600,000`. Unpaid part `60,000 × 23 = 1,380,000` (REFUND-089). 25 January to 1 February `90,000 × 8 = 720,000` (REFUND-084). Sum 2,700,000, interest 2,700, `new_balance = 60,000 + 50,000 + 2,700 − 20,000 = 92,700`, minimum `927 + 2,700 = 3,627`. As the example.
- **RI12.** S1: `60,000 × 31 = 1,860,000`, 1,860. The next cycle is charged; on 10, 11 and 12 February `u = min(20,000, 20,000 − 20,000) = 0` and the balance `61,860 + 20,000 − 20,000`. `61,860 × 29 = 1,793,940`, 1,793; `new_balance = 61,860 + 20,000 + 1,793 − 20,000 = 63,653`, minimum 2,500. As the example.

`join/9a-model.py` (mine, outside the tree) has the table rules of REFUND-084 to -089 and, written apart, the count of *The recount with refunds*. On 1,200 random streams of one account, with late steps, parts, refunds and payments, the two agree everywhere.

## Forks

1. **`flags` in `refunds-examples.md`.** Taken: the head says that the tables give bit 0 alone, and no number changes. Other: the true byte in each of the statement lines (3 for 1, some 2 for 0); this needs a model of version 9 with interest.
2. **New parts in the recount (VI5).** Taken: worked out from the ingress, because `interest-design.md` §8.1 takes from the table only what other invariants judge, and VR3 bounds `new_part` from above only. Other: read from the REFUND slot. Consequence of the choice, for the proof leaf: some wrong programs of `refunds-design.md` §9 are no longer unseen by a checker that has the ingress. §9 now says "every invariant read from tables alone".
3. **INTEREST-035 and -036** name `new_balance` and stay "8 or higher": what they say is true at 9 too, and REFUND-088 and -091 add what is new. Other: end them at 8.
4. **INTEREST-029 and -030** cite INTEREST-020 and -021 and stay "8 or higher"; the header of `interest-specs.md` says that a citation means the counterpart from 9 on. Other: end them at 8 with two more lines.

## Found, and to be known by others

- **`refunds_interest.py` reads `u` otherwise after a cycle close inside a step.** It takes the refunds of the cycle that is open when the day is processed. After the close that finds none, and the whole fresh amount is left out. Decision 2 and the Words of `refunds-specs.md` (the current cycle of a step is that before any close of the step) give one value for the whole step, and REFUND-086 says so. In numbers: a charged account owes 60,000; one late step posts 20,000, credits their refund, closes the cycle and then further days. Each further day counts 60,000 (and the interest) by the rule, and 20,000 less by the program. No example shows it; RI1 to RI12 are the same by both. An example for it is worth adding. The program was not changed.

## Numbers that wait for a model

None in `rules/`.

## Errors found and left

- `rules-design.md` §3.2: the table of record kinds has no row for 11 `REFUND`; the text points to `refunds-design.md`.
- `rules-design.md` §4.1: "AUTH, APPROVAL and, in version 2, LEDGER are the kinds a record can address" leaves out REFUND.
- `rules-design.md` §6.5 and §6.6 describe the due test and the cap by `minimum_due` with no word that version 9 asks for the required amount (`refunds-design.md` §7.4).
- `interest-design.md` §15: the list of lines that end at version 7 lacks LIFE-040 and LIFE-070.
- `approval-life-examples.md` X2 said that `R = 7` is refused, untrue since version 7 landed; corrected to 10 here (decision 13).
