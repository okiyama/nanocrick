# For the inspector: interest, rules version 4

**Commit** `c81e1c9` on `claude/sk-interest` (base `origin/cc/m-a6`, draft merged in `de07173`).

**Files**, all in `docs/intent/gym/card-year/rules/`:
- `interest-design.md`
- `interest-specs.md`: 65 lines, WIRE-148 to 162, AUTH-055 to 056, SETTLE-092 to 106, STMT-102 to 121, INV-039 to 051, and a table of the version 3 lines that give way
- `interest-examples.md`: E1 to E47. Withhold it from the model writers; they need `interest-specs.md` and `rules-specs.md`

`rules-design.md` and `rules-specs.md` are not edited.

## Provisional answers (design §8)

1. Grace period, lost at the due day, regained with the next cycle (G1).
2. Purchases cost interest from the posting day while a balance is carried.
3. One balance, one rate. **Consequence: payment allocation (1026.53) has nothing to order and no requirement line of its own** (design §5).
4. Minimum payment gains the interest in full.
5. Rate 0 to 10,000 on the opening record; the bands belong to the generator.
6. Interest truncated once per statement, no remainder carried.

## Forks settled here

| Fork | Taken | Other reading |
|---|---|---|
| **Departs from the draft's wording.** Purchase posted by a step that closes days but does not stand at midnight | Owed on none of the closed days (its window ends on a later day) | Draft: owed on the last closed day. Only E29 tells them apart |
| Fee and balance on the due day | The day's balance is added before the tests, so the fee is owed from the next day | Fee owed on the due day |
| Sum of a free cycle | Accumulates on LEDGER, dropped at the close; the statement shows 0 | Not kept |
| Rate of 0 | Sums and marks are kept | No sums |
| Name of the method | "average daily balance (including new purchases)" also when grace is lost after part payment, on 1026.60(g)'s opening sentence | The draft expects a sentence of explanation |
| Balance shown on a statement | Sum of daily balances, so no third division | Average, which would truncate |
| Year to date of interest | By the closing day of the statement, like fees | By the day |

## Look here first

- `SETTLE-093`, `SETTLE-094`: the term `u`.
- `SETTLE-098`: day count `due_day + 1 − cut_day`, once, only when the cycle was free.
- `STMT-102`: the one division. `STMT-115`: the other.
- `INV-048` (V30) is the only invariant that finds a wrong positive sum.

## Collisions with sibling areas

- Ids continue version 3 in every area's draft, so WIRE-148 and up may be used by others too, and so may V26 and up and HR-37 and up.
- Disputes wants one bit of `STATEMENT.flags`; bit 1 is taken here.
- The mid-year rule wants bytes `40..48`; on LEDGER they are `interest_sum`.
