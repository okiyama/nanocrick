# Lane L3a, the oracle at rules version 3: notes

Worktree `/home/julian/Projects/nanocrick-v3-oracle`, branch `cc/v3-oracle`, base `17de83e3`, with `cc/v3` at `01bd6217` merged in. Only `gym/card-year/oracle/**` is edited. SETTLE-092 no longer names `payment_next`; the tests that hold that field across a step now cite SETTLE-063 for it, and no expected value changed.

## Findings against the text, and the readings taken

1. **Width at which `payments_window` wraps at version 3.** No line says it for this field by name. WIRE-021 (a stored result wraps at the width of its field) with WIRE-148 (43 bits) gives a wrap at 2^43 that does not touch `payments_owed`. That is the reading taken. No stream reaches it: 65,535 payments of 99,999,999 cents are 6,553,499,934,465, below 2^43. The test calls the function on a table made by hand.
2. **Payment case P11.** The rules leaf does not contain it. The only line of the proof leaf open to this lane says "T12 has the payments of P11 (§9.3) under version 3". T12 is therefore taken as the version 3 twin of P11. P11's own version 2 values were not read and not compared; the version 2 run of T12's stream expects 2,500 credited, from AUTH-053's rule and T12's text.
3. **T8's "stopped and resumed".** The oracle has no savepoint and no restart. T8 is tested without the stop: every value, and the eight stated bytes at the checkpoint.
4. **N2 is settled by the text, not by code.** PROOF-1065 now says the refusal names the run parameter `LATE_FEE_FIRST` or `LATE_FEE_REPEAT`, and the first of them when both are out of range. `src/plan.rs` already did that. Only the test was tightened.
5. **The handoff calls the streams of `tests/late_fee.rs` "random payment numbers".** They number the payments of an account in order, with repeats, so the narrower condition of WIRE-145 and 146 already held. The tests now assert it.

## Step C: what changed in existing tests, and the sentence behind it

| Test | Change | Sentence |
|---|---|---|
| `tests/late_fee.rs`, `a_payment_is_judged_at_version_3_as_at_version_2_and_taken_up_to_five_numbers_late` (renamed) | 5, 3, 4 give 111 and not 1; 2, 1, 7 give 111 and not 101; owed numbers expected in bits 43 to 47 | AUTH-051 now speaks of R = 2 alone; AUTH-053 "where R is 2"; AUTH-055 to 057, 073 |
| the same file, the two comparisons of versions 2 and 3 on pseudo-random years | each payment asserted to have a number not above `payment_next`; expected values unchanged | the condition added to WIRE-145 and WIRE-146 |
| `src/settle/tests/late_fee.rs`, `random_table` | `payment_next` is 2, as payments in order leave it; comment says so; expected values unchanged | the same |

## Step D

`grep` for `print`, `write!`, `std::io` and `std::fs` in `oracle/src` outside tests: no hit. The oracle prints no text, and no line on the statement text asks it for a value. Nothing was needed.

## Results

Logs: `/home/julian/Projects/nanocrick-v3-oracle/target/l3a/` (`red.log`, `debug.log`, `release.log`, `plant-*.log`). All under the machine lock.

- **Red** (new tests, code of the base): 207 passed, 31 failed. 30 failed because owed numbers were missing or credited as money. The 31st, V19 to V23 at version 2, held every invariant and failed on its own coverage count (351 overtaken payments, 500 asked for). It was given more streams; the count stayed.
- **Green** at `16b76b08`: 238 passed, 0 failed, in debug and in release (203 at the base).
- **A failure after the code was committed.** `ad8cd5da` was committed before the pseudo-random years had been seen green. The first run then showed V21 violated at the last barrier of some streams. A probe showed that the last TICK of those streams was ignored and data records stood after the last effective one, so the barrier is not clean and INV-019 forbids the claim. It happened at version 2 too. The test was wrong and `16b76b08` corrects it; the code did not change.
- **Versions 1 and 2 unchanged.** A harness runs the oracle of `17de83e3` beside the new one, compares the outcome of every record and the table after every control record and at the end. 400 seeds at each version: 800 streams, 1,771,864 records, 506,883 tables, all equal. The fixture streams golden and hostile (version 1), payments and hostile-payments (version 2): equal. The generated golden and hostile streams have the digests committed in the repository. The payments fixture has no committed digest of its stream in the files looked at.
- The fixture streams were generated with the pipeline's `card-year` program, built for that alone; its source was not read.

## Plants

(control and 16 plants, second round; the first round's control was a stale build and is void)
