# Inspection of step 2 of version 4 (the joining), `a58113c7..8c05b6cb`

**Verdict: MERGE.** No blocking finding, no break of the program (B-108 stays free), no line to reopen.

Done in my own clone with five worktrees of it, 31 December, 22:06 to 22:48. Scratch: `/tmp/claude-1000/s/932045526554/scratchpad/insp-step2-z9gS` (plants: `apply.py`; runs: `A.sh`, `A1.sh`, `C.sh`, `E.sh` and their `.log`). Every run of tests or of `card-year` was under the machine lock. 18 suspend lines before and after each turn, the last of them from 11:15.

## Blocking

None.

## Not blocking

1. **Three commits of tests alone are green at once** (`aaa2d979`, `19d7b3c6`, `f8547ae5`). By the brief that is a finding. The author says so in each commit message, and the reason holds: between `63705ad6` and the head no program code changes, so the behaviour was there before. My plants turn each of the tests red. No change asked.
2. **`version_4::at_version_5_check_and_run_refuse_the_manifest_and_judge_nothing` names the wrong line.** It is annotated PROOF-188 (an invariant that could not be evaluated is named as skipped). What it asserts is PROOF-666 (exit 65, `CARD-E-MANIFEST`, the version in the message, nothing on stdout). PROOF-188 has other tests, so its marker does not hang on this one. Smallest change: `@spec NC-GYM-CARD-PROOF-666` on that test.
3. **"Only it names" holds among the 33 worked examples, not in the whole suite.** The author's `grid` ran the 33 ids alone. With my defects for L21 and L29 the case `L1-versions-3-4` fails too, and with the one for L21 also `hostile-fees`; with the one for L14 also `expiry` and `hostile-expiry`. Only L9 is alone in the suite. This makes the suite stronger, not weaker; the sentence in `FOR-INSPECTOR.md` is narrower than it reads.
4. **A failure of the silent half of the 1233 test does not say which row.** `ends(&o, 0)` panics before the assertion that carries "row n, example", so the message shows only the epoch. Smallest change: put the assertion with `{what}` first.
5. **A comment in `tests/proof-matrix/expiry.rs`, over the test of PROOF-678, is wrong:** "The two mutated streams have dead letters". `hostile-expiry` has 26, `hostile-expiry-clearing_after_expiry` has 0. The sentence is older than this lane.

## 1. The commits

| Commit | Seen |
|---|---|
| `a58113c7` | number 1237 becomes 676 in five places, nothing else; no citation of 1237 is left under `gym` or `docs` |
| `adfc99ee` tests | red: 6 of 6. `[0, 0, 0]` for `[0, 1, 1]`; the list of cases without the two fixtures; 7 cases for 9; (6, 1) for (8, 1); the two `version_4` tests stop because the suite does not have the case. All for the stated reason |
| `dbb9d6fc` code | the same 6 green |
| `cff144e2` tests | red: 1 of 1, at the new assertion on the usage text |
| `c8008415` code | green |
| `63705ad6` | removes a field; read only, and the head, which contains it, compiles |
| `aaa2d979`, `19d7b3c6`, `f8547ae5` tests | green at once (finding 1). Seen green at the head's code, not at each commit; the program code is the same |
| `8c05b6cb` docs | markers, two lines, README, two annotations |

## 2. The lines

Each plant is mine and was red; the tests were green without a plant before and after.

| Line | Plant | Red |
|---|---|---|
| 1203 | `HOSTILE-FROM-RELEASE`: `hostile-expiry` missing at `fast`. `EXPIRY-TWICE`: `expiry` in its place | `every_scale_covers_…` |
| 1203 | `LATE-SWAPPED`: another fixture in the place of the third | `release_and_long_add_…`: `[0, 0, 0]` |
| 1203 | `LAST-BARRIER`: the last barrier of a version 4 stream is not judged | the suite test, and `…evaluates_v1_to_v30…`: V1 at 70 of 71 |
| 1203 | `HOSTILE-NO-30`: V30 never evaluated in a stream that is not well formed | both: 0 of 69 |
| 1203 | `NO-PREVIOUS`: no earlier image at version 4, so V18, V23, V29 and V30 are unreachable | both: V18 at 0 of 70 |
| 1203 | `FLOORS-NONE`: no floor for V26 to V30 | the suite test |
| 1203 | `EXPIRIES-EMPTY`: V26 to V28 said to be evaluated, but not computed | `a_wrong_mark_in_one_image_…` |
| 1233 | 17 plants in the program and 2 in the test, section 3 | the silence test |
| 678 | `BOTH-LATER`: pipeline and oracle end a hold one second later, both alike | the digest test, all three digests. The two programs agree in all 135 cases of `attack oracle`; there the stated values of L2, L19, L22 and L30 see it |
| 678, 679 | `DRAW-47`: the mutation draws its targets under another number | the hash test; the digests of the two mutated fixtures, `expiry` unchanged |
| 190 | `ONLY-KEPT`: a commit is judged only when its image is kept. `SWALLOW`: a violation is not recorded | `the_invariants_judge_the_image_…` |
| 188 (see finding 2) | `MUTE-VERSION`: the refusal does not name the version | `at_version_5_…` |
| 575 | `USAGE-OLD`: the old text | the usage test |

PROOF-678 and 679 are EARS of the "If …, then" kind in the form of PROOF-756 and 757, one behaviour each: 678 the digests of the three runs, 679 the ingress hash of one stream. By script over all `*-specs.md`: 2,817 ids, none twice. 679 is the highest number used in the range up to 683; 677 and 680 to 683 are not used. Every PROOF number cited under `gym` or `docs` has a line.

## 3. The 8 rows of PROOF-1233: held in both directions

One plant per row and direction. `BLIND`: the comparison takes the row's slot for equal at the planted value. `SEE`: the checker reports a violation at the planted values. The row was read from the message, or for `SEE` from the number of run directories made.

| Row | `BLIND` | `SEE` |
|---|---|---|
| 1, L1 | red at row 1 | red at row 1 |
| 2, L4 | red at row 2 | red at row 2 |
| 3, L31, slots 7 and 8 | red at row 3 (slot 8 missing) | red at row 3 |
| 4, L31, slot 8 | red at row 4 | red at row 4 |
| 5, L10 | red at row 5 | red at row 5 |
| 6, L5, `settled_s` | red at row 6 | red at row 6, at the second try: my first condition also fitted row 2 and was red there |
| 7, L7 | red at row 7 | red at row 7 |
| 8, L5, slot 3 | red at row 8 | red at row 8 |

- **"Some difference" would not pass.** In rows 1, 2 and 5 to 8 the blind comparison still ended with exit 1, because the `state_root` is not that of the epoch line. In rows 3 and 4 it still named slot 1 first. The test was red each time, because it asks for the exact list of slots.
- **The files are those that `check` reads.** The test plants into the savepoint pair and the kept copy. With the kept copy alone planted it is red at epoch 31, which `check` reads from the pair; with the pair alone it is red at epoch 9, which then lies unplanted in `images/`.
- `check` evaluated V1 to V30 at the barriers I saw in the output of the failures, so the silence there is not that of a skipped invariant.
- Another test compares the 8 rows in the code with the table of the design, text against text. I compared the planted values with that text by eye: the same.

## 4. L9, L14, L21, L29

My own defects, each in the pipeline and, apart, in the oracle; the whole `attack oracle --scale fast` under each. Without a plant 135 passed.

| Defect | Example that fails on stated values | Cases that fail in any way |
|---|---|---|
| a clearing posted at a step that closes several days gets `AFTER_END` | L9 | L9 |
| a declined request gets a new `settled_s` once the term is over | L14 | L14, L11, L27, `expiry`, `hostile-expiry` |
| at version 3 a hold older than 7 days no longer lowers `open_to_buy` | L21 | L21, `L1-versions-3-4`, `hostile-fees` |
| a term longer than the run is cut to the run less one day | L29 | L29, `L1-versions-3-4` |

The same cases for both programs. The author's claim holds as it was tested (finding 3).

## 5. The part left open

The test is right: `check`, `check IMAGE --manifest`, `run --check-invariants` and `compare` end with 65, name version 5 and print nothing to stdout. The manifest gets a correct hash, so it is the version that is refused and not a damaged file. `FOR-INSPECTOR.md` says plainly that the two whole-output tests cannot exist here and that this test has to give way to them. `proof-design.md` §8 describes the output at a version that is not followed without saying that no command reaches it today; the preamble of `proof-specs.md` excludes versions the program does not follow, so no marker is wrong.

## 6. The runs, release build of a clean clone at `8c05b6cb`

| Run | Result | Time |
|---|---|---|
| `attack oracle`, `fast` | passed, 135 | 5.0 s |
| `attack invariants`, `fast` | passed, 9 | 1.4 s |
| `attack oracle`, `release` | passed, 189 | 10.9 s |
| `attack invariants`, `release` | passed, 56 | 5.5 s |

| Fixture | `run --check-invariants` | `check` | `compare --epochs all` | Digest |
|---|---|---|---|---|
| `expiry` | 71 of 71 | 0 violations | 71, equal | `1ee4b27c60f50b1c…` |
| `hostile-expiry` | 70 of 70 | 0 violations, 67 clean and 3 not | 70, equal | `a83e48a471598377…` |
| `hostile-expiry-clearing_after_expiry` | 71 of 71 | 0 violations, 68 clean and 3 not | 71, equal | `4f4c0a5d87d378e9…` |

All exit 0, each of the nine commands within 0.6 s; load 9 to 11.

**The leg was not run again.** The author's record names `8c05b6cb`, clean, 21:38 to 21:58, with no suspend in it. The tests that the head lists (`cargo test -- --list`, built by me) are the 3,227 names of that log, none more and none fewer: 3,209 passed and 18 ignored. Against `../L4b/logs/leg4.log`: none gone, 7 new.

## 7. Outside the lane

No change under `crates/`, `conformance/`, `Cargo.toml` or `Cargo.lock`. In the program the lane touches the list of cases and the floors in `check.rs`, the usage text, and a removed field. The new floors are bound to version 4; those of versions 1 to 3 read as before. The pinned digests of the lower versions pass in the author's leg; I did not run those tests myself.

## Decided by me

- Commits of tests that are green at once count as not blocking when the message says so and plants turn them red.
- "Only it names" is read as "among the 33 examples", which is how the author measured it.

## Not verified

- The whole leg and the release settlement in my clone; the tests of the digests of versions 1 to 3 in particular.
- `aaa2d979`, `19d7b3c6` and `f8547ae5` each at its own commit.
- The suites at `long`, the other attack suites, the mutants, the ignored tests, the other legs of the gate.
- The author's 32 plants again; I read their logs and ran my own instead.
- My plants ran against the tests named here, not against all.
- My plant turns began at a load of 11 to 15, above the 12 of the rules for failures; the tests without a plant were green in the same turns.
