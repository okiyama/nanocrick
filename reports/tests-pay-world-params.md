# Test inspection: payments lane `world-params`

Worktree `~/projects/nanocrick-pay-world-params`, working tree against `29dc0dd`. Ids are `NC-GYM-CARD-WORLD-<n>`.

## Counts
- Requirement lines in scope: 34 (002, 004, 005, 235; 238 to 244; 303 to 309; 091, 096, 216, 217, 219; 273 to 280;
  313; 085, 088). With a test that can fail: 33. Without one for its new words: 1 (235).
- Only test ignored: 277 (waits for lane world-gen), 307 and 308 (scale `release`), 309 (ruled: moves to the default tier).
- Run (once, no `--ignored`): 60 passed, 24 failed, 5 ignored, as the author reported. 23 fail on a `todo!()` of the
  parameters or the manifest, 1 (`year`) on its assertion. No compile error.
- Existing tests changed: 1 test, 1 helper. Pinned version-1 values changed: 0.
- BLOCKING: 1. NON-BLOCKING: 5. Forks: 0 new.

## BLOCKING
1. **WORLD-235: the reworded part has no test, in this lane or in the other round.** The line now says "the first
   broken rule in this order: **the rules version**; each parameter's own range, **in the order of the parameter lines**;
   the rules that join two parameters ...; the limit on `slot_count`". The author left it to the other round. That
   round's test exists (`of_two_broken_rules_the_first_in_the_order_of_the_design_decides_the_refusal`, in
   `~/projects/nanocrick-card-year-pay/gym/card-year/tests/world-params.rs:1217`), but it starts every case from
   `WorldParams::slice()`, and its table `BROKEN_RULES` ends its own ranges with `prompt_max_s`. It contains no rules
   version and no payment setting.
   Wrong implementations that pass everything: `validate` judges an unknown rules version last; the payment settings are
   judged before `accounts`, after the joined rules or after `slot_count`; the seven are judged among themselves in
   another order. The skeleton's `validate` has the first two right today; the order of the seven is the lane's to write
   (`PaymentParams::validate`).
   Smallest fix, one test in `pay.rs` (each case breaks two rules; the message names the first and not the second):
   - `Rules::of(3)` with `accounts = 0`: names `rules_version`, not `accounts`;
   - version 2, `prompt_max_s = 0` with `payer_classes` empty: names `prompt_max_s`;
   - version 2, each payment setting broken together with the next one in line order: names the earlier;
   - version 2, `payment_edge_permille = 1001` with `(cycle_day_min, cycle_day_max) = (6, 5)`: names the setting;
   - version 2, `payment_edge_permille = 1001` with `accounts = 65537, approvals_per_account = 65532`: names the setting.

## NON-BLOCKING
1. **A test of another lane breaks when this lane lands.** `tests/proof-core/args.rs:382` turns every line of
   `WorldParams::year().lines()` into a flag over `slice` and expects `year`. With `year` at version 2 those flags include
   the payment settings, and `--rules-version 2` is missing, so `set` refuses them with 64 (WORLD-244). The copy in the
   worktree of `proof-core` is still unchanged, and neither `tests-affected.md` nor that lane's dispatch names it.
   It needs `--rules-version 2` in the line. That is not this lane's file.
2. **`--rules-version`** stands in this lane's dispatch under "what you build", but no line in its scope speaks of the
   flag (PROOF-575 to 577 and 646 do, in lane proof-core) and it has no test here. Right, as long as both lanes know it.
3. **WORLD-275 and 277 at version 2 rest on one ignored test**
   (`a_generated_version_2_manifest_counts_the_payments_written_and_those_beyond_the_range`). Somebody has to remove
   the `#[ignore]` when world-gen is merged. Until then nothing shows that `generate` writes `rules_version = 2`.
4. **WORLD-303 says "every value of type `Manifest` that the public interface can build".** The test tries odd
   parameters and three derivations, not a hostile string: `Derivation::Edited.label` and the kind names are public
   `String`s, and a label `"x\npayments = 1"` puts such a line into a version 1 text. The writer prints strings as they
   are. Probably not meant by the line; worth a word there rather than a test.
5. **WORLD-241:** the settings that must survive differ from the defaults in two of seven fields. An implementation
   that renews only `payer_classes` would pass. Unlikely; other values in all seven fields would close it.

## Version 1 keeps every byte (check 9)
- The diff touches two files: `tests/world-params.rs` (19 lines added, 4 removed) and the new `tests/world-params/pay.rs`.
- `the_set_year_...` (WORLD-002): new name and values. The line was reworded and the dispatch allows it. The assertion is
  still equality of the whole struct.
- Helper `class`: code 5 is now `Payment`, before `Other`. Its user at version 1,
  `a_generated_manifest_counts_the_records_...`, compares with the literals `payment: 0` and `other: 0`, so a kind-5
  record in a version 1 stream still fails it. Not weakened.
- `SLICE_MANIFEST`, `slice_literal`, the digest of `slice` and the slot count of `year` are untouched. The sets `short`,
  `golden`, `dense` and `hostile` are built in `src/proof/fixtures.rs` from `slice()`, not from `year()`; neither that
  file nor any test or golden that pins them is in the diff. `slice()` is pinned field by field (WORLD-001).
- Apart from the two in `pay.rs`, every other use of `WorldParams::year()` in a test is in `world-params.rs` (validate,
  slot count) or `proof-core/args.rs`. Only line 382 of the latter is affected.

## Both sides of the switch (check 10)
| Line | Fails when missing at 2 | Fails when present at 1 |
|---|---|---|
| 273 | `a_version_2_manifest_is_...`, `the_parameter_lines_end_with_...` | the same second test (versions 1 and 3), `every_manifest_value_...`, the printed manifest |
| 276 | `a_version_2_manifest_is_...`, `a_payment_record_is_counted_...` | `every_manifest_value_...` with payment counts that are not 0, the printed manifest |
| 277 | ignored (see above); the places and names of the lines by `a_version_2_manifest_is_...` | `a_generated_manifest_of_version_1_...`, `every_manifest_value_...` |

219, 278, 279, 085, 088 and 217 are tested on both sides too. No line lacks its version-1 side.

## The nine tests that already pass: can each fail?
All nine can. None is empty or compares a value with itself.
- 241: fails if 2 always sets `Rules::of(2)` (but see NON-BLOCKING 5). 242: fails if the settings stay or a parameter moves.
- 243: starts from versions 1, 2 and 3; fails if 0, 3, 4 or the maximum is taken as `Unknown`, or if the value changes
  before the refusal.
- 244: versions 1, 0 and 3, all seven names, with a good, an empty and a malformed value; fails if `set` switches the
  version, ignores the setting, or omits the name.
- 278: versions 0, 1, 3 and the maximum, each of the ten lines alone at its version 2 place, and all ten; fails for a
  reader that treats them as optional.
- 280: six numbers, among them 257 and 258 (a cut to 8 bits), read back byte for byte. Kinds well-formed and edited
  only; a mutated one cannot exist, since version 3 has no kinds (217).
- 305: `validate`, `generate` and `generate_with`, exit, name, no directory made. It does not see the order (BLOCKING 1).
- 313: every refusal of the version 1 table that has a text, and `slot_count`; fails for a reader that skips the
  ranges for a version it does not know.
- 275, version 1 half: fails for a wrong number or any of the ten lines.

## Recomputed and found right
- `year` against design §2.1: end 21,549 (2028-12-31), `N` 2,048, the three limit bands, the three activity classes, payer
  weights 65, 6, 10, 2, 10, 3, 4 (sum 100), the other six settings at the defaults of §2.4, version 2; slot count
  1 + 1,000 * (2 + 12 + 2,048) = 2,062,001.
- `payments` against §2.4: all thirteen changes; 21,249 is 2028-03-06; 66 days. Typed in the test, not taken from code.
- The defaults, their seven lines and the places of the ten lines against §6.1. The version 2 text is typed in as the
  printed manifest plus typed lines, so it is pinned byte for byte, for all three kinds; it is not built by the writer.
- Every bound of §2.4 on both sides: 1 to 7 rows, distinct behaviours, weights 1 to 1,000,000, 1 to 22 lead weights,
  1 to 31, 0 to 120, 1 to 99,999,999, 0 to 1,000 twice.
- One-byte test of the version 2 lines: with a parser of my own, a right reader accepts 408 texts and refuses 9,945, so the
  closing assertion (`> 50`, ten times as many refused) holds.
- Overflow test: 4,294,967,331 = 2^32 + 35; 18,446,744,073,709,551,617 = 2^64 + 1, which cuts to an acceptable 1.
- 277: closing days 5 January, February, March; due 30 January, 1 March (leap year), 30 March; range to 10 March.
  3 accounts * 2 statements * 2 halves = 12 written, 3 * 1 * 2 = 6 beyond.
- 309, by my own SplitMix64 (checked by its value for 0): full 664, minimum 61, part 83, short 25, late 110, stop 12, over 45.
  The test's key and draw follow §3.1, so it will pass in the default tier.
- 307: both bounds inclusive, integer arithmetic, both numbers from the file. 308: window ends at each TICK, first 16,
  before 26 December, no clearing names the slot, all twelve months; it reads the stream alone.
- 217 at version 2: `payment_flood` after `drop_leg` is table order; the refused case is consistent but for the order.

## Forks
None new. The ruling on 309 was applied.

## Where I looked hardest, and what I did not check
- Hardest: the values of the two sets, the ten manifest lines, the nine passing tests, 235, and the diff of old tests.
- Not checked: whether the year really gives 90 to 97 percent (307) and a decline in each month (308), which needs the
  release run; the ignored tests were read, not run. `--test proof-matrix` was not run (not this lane's target now).
- House rules: no floating point, clock, hash map, brand name or performance number in the new file; scratch directories
  have names of their own under the target directory; cited ids exist.
