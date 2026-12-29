FIT TO BUILD ON

Closure check of `cc/v4-text` at `929f68be` against `1b6ad50c` (five commits). Only the points asked were checked. No stated value is wrong, no contradiction is left that a stream can reach, and no rule has to be guessed. The author's models and `check.py` were not opened. Paths are below `docs/intent/gym/card-year/`.

## 1. The findings of INSPECT.md

| Finding | State |
|---|---|
| B1 `SETTLE-057` | **closed**: "only as a SETTLE or STMT line or, where `R` is 4 or higher, a LIFE line states" |
| M1 the step's second or the day's end | **closed**: `approval-life-design.md` §5 decides it in words; HR-L2 and row R7 now say the step stands at or after the end of the term; L31, a mutant and `PROOF-1236` hold it |
| M2 two holds of one account in one step | **closed** by L31 and its mutant |
| M3 what the invariants miss | **closed**: all my cases stand in the table of §6 |
| M4 the look at an approval that is due but not noted | **closed**: it is skipped "in every byte", in engine §4.1 and `SETTLE-087` |
| M5 "4 or higher" | **closed**: the 16 lines, `PROOF-206`, and `RUN-206`, which I had missed (see small point 1) |
| `PROOF-1217` cited | **closed**; no new line outside facet LIFE is uncited, and LIFE is cited by the table of §10 |
| W6 for kind 46; byte 51; "is expected to add less" | **closed** |
| README on the versions followed; step 4 or 5 in world §8.3 | open, older than this branch |

**The sentence that the look is no visit** (head of the section in `engine-specs.md`) changes no meaning. It speaks of `R` 4 and higher only. `SETTLE-070` and `-086` ("visit exactly the approvals ...") are true at version 4 only with it, and the design said it before. The full scan and its triggers stay as they were.

## 2. L31 and L32

Every stated value is right, by hand and by the model (L31 69 values, L32 81, no difference, no invariant violated). All 34 examples: 1,271 values, 0 differ. Versions 1 to 3: 2,956 of 2,956. Vectors: 240 of 240.

By hand, L31: confirmed 2 x 86,400 + 36,000 = 208,800; term ends at 813,600; the step is 9 x 86,400 + 43,200 = 820,800, past it; the closed day ended at 777,600, before it. 50,000 - 40,000 = 10,000 open-to-buy, then 50,000.
By hand, L32: slot 7 has no record leg on 1 January, so it stays `PENDING` without a hold, and the reconciliation counts one break (30,000 in the window against 20,000 recorded). Confirmed on 3 January at 295,200. On 9 January slot 8 is 655,200 old and ends, slot 7 is 482,400 old. On 10 January slot 7 is 568,800 old and stays; on 11 January it is 655,200 old and ends at 950,400.

| Wrong program | After 9 Jan 12:00 in L31 | Told apart |
|---|---|---|
| end of the closed day | both `OPEN`, 208,800, holds 40,000 | yes, and by L31 alone |
| one expiry per account and step | slot 8 still `OPEN`, holds 10,000 | yes, and by L31 alone |
| `settled_s` at midnight | both `EXPIRED` with 777,600 | yes; L10 too, and V29 speaks on L31 |

## 3. Planted misreadings

**None passes every example any more.** My 31 were rerun over the 34 examples and, for the invariants, over 300 random streams each; three more were added. "Examples" are those where a stated value differs at the barrier that `PROOF-1209` asks for.

The eight:

| Misreading | Named example catches it | The text says the invariants miss it |
|---|---|---|
| a hold ends at any step | L1, L25: yes | yes |
| expiry before posting | L4: yes (L6, L9 too) | yes |
| a late clearing keeps `settled_s` | L5: yes | yes |
| a late clearing without `OVER_CLEARED` | L7: yes (L27 too) | yes |
| `settled_s` is the end of the term | L1: yes | yes |
| the end of the closed day | L31: yes, alone | yes |
| a late clearing not counted | L5: yes | yes |
| `settled_s` is midnight | L10, L31: yes | yes, "only where that midnight lies before the end of the term", which is exact |

The other 23, each heard by an invariant:

| Name in the model | Meaning | Examples | Invariants |
|---|---|---|---|
| a day early | term one day short | 21, L1 first | V29 |
| becomes DECLINED | expiry writes state 3 | 25, L1 first | V10, V18 |
| day numbers | days counted, not seconds | 17, L1 first | V29 |
| equality stands | ends after equality, not at it | L2 L19 L22 L30 | V26 |
| expires undecided legs too | an approval without its record leg expires | L15 | V28, V11 |
| expiry keeps settled_s | not written | 21, L1 first | V29 |
| from the request | term runs from the request | L23 | V29 |
| hold kept in slot | `hold` not zeroed | 25, L1 first | V1, V8, V28 |
| hold not released from ledger | `confirmed_holds` kept | 25, L1 first | V1 |
| late becomes CLEARED | state 2 after a late clearing | 8, L5 first | V18, V27 |
| late clearing capped | posted up to the approval | L7 L27 | V9, V11 |
| late clearing not posted | dropped | 8, L5 first | V16 |
| late releases again | hold taken off twice, at the clearing | 8, L5 first | V1 |
| late with NO_APPROVAL | bit 0 set | 8, L5 first | V28, V11 |
| late without AFTER_END | bit 2 missing | 8, L5 first | V27 |
| never | nothing expires | 25, L1 first | V26 |
| one a step | one hold per account and step | L31 | V26, not on L31 |
| one step a day late | term one day long | 23, L1 first | V26 |
| open_to_buy before the expiry | the release is left out of the step's pass | 20, L1 first | V14 |
| real nanoseconds | age not taken in stored seconds | L22 L26 | V26, V29 |
| released twice | hold taken off twice, at the expiry | 25, L1 first | V1 |
| renew once | the term starts again once | 24, L1 first | V30 |
| seven always | the parameter is ignored | L20 L29 L30 | V26, V29 |

Added now: one hold per step in the whole table (L31; V26 in the streams); the look stops at the account's first hold within its term (L32 alone; V26); an expiry counts as a purchase (23 examples, L1 first; no invariant, as §6 says).

## 4. Proof lines

- `PROOF-1207`: right, 33 = L1 to L32 and X1. With `PROOF-1208` to `-1210` it makes a builder run every example against the oracle and hold each program by itself to the stated values. That alone catches the eight.
- `PROOF-1213` is not changed by these commits. It covers the new streams: L31 and L32 have more than five epochs.
- `PROOF-1233`: EARS, cited, testable. I ran all eight rows of the table in `proof-design.md` §8: the "Right" values are the model's, no invariant speaks at any barrier, and the named slots differ. In the L31 rows AUTH slot 1 and LEDGER slot 3 differ as well, so `compare` prints slot 1 in detail and names 7 and 8 only in its line "slots differing at this epoch: 4 (1, 3, 7, 8)". That line is what the test has to read.
- `PROOF-1236`: EARS, cited, testable, right. `PROOF-1209` and `-1210` ask for the same values already; it repeats them on purpose.
- The six mutants each fail in the case that the table names. For `settled_s` at the end of the term there is no mutant; the stated values of L1 and the first row of the table in §8 cover it.

## 5. Versions 1 to 3

Unchanged. Of the lines of `0df5b169` only `SETTLE-057` and `PROOF-206` were touched by these commits, both in a clause for `R` 4 or higher. Now 131 lines are new and 109 changed. No marker changed, no id is doubled or gone, and every full id cited by a design exists.

## New, small, not blocking

1. **"4 or higher" says too much in a few lines, and that was my list.** `ENGINE-OPS-055` promises for every later version that the three operators write what they write at `R` = 3. The request limit (version 5) and stand-in (6) will change that. `PROOF-1194` ("the last entry") and `PROOF-1196` (statement lines as at version 3) are alike. No version 4 program is affected; the area that changes it must bound these lines, as this branch bounded others.
2. **`SETTLE-087` applies "in a build without debug assertions"**, and the gate `cargo test -p nc-gym-card` builds with them. The builder needs a run with `--release`, or the line stays without a test.
3. `ENGINE-TICK-031` (like `-001`, which is `[x]`) lacks the premise of `ENGINE-TICK-005`, that only the operators changed the table. Read literally it asks for a posting that `SETTLE-087` forbids, in a state that only a defect of the index produces. `SETTLE-087` is the more specific line. Adding the premise to `-031` would end it.

## Not verified

No Rust built or run. `expiry`, its floor and `hostile-expiry` not generated. The changes to `check.py` and the author's own table of 31 were not checked. The rest of the text was not read again.

Harness: `out/v4/text-inspect/model/` (`unnoticed_v4.py` and `barrier_catch_v4.py` are new).
