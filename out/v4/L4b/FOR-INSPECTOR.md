# L4b, part 1: the fixtures and the comparison at rules version 4

Branch `cc/v4-compare`, worktree `/home/julian/Projects/nanocrick-v4b`, from `feaac24e` to `8d207d21`, not pushed. `crates/` and `conformance/` are untouched. No break was found; the next free number is still B-108.

| Commit | What |
|---|---|
| `bda0a307` | failing tests: the three fixtures, their floors, the cases of `attack oracle` |
| `83b803b5` | the code for them |
| `93ffaf43` | `EdgeStream` gets the field `hold_days` and `with_hold_days`; nothing reads it yet. The next tests need it to compile |
| `688cc8dd` | failing tests: a stream of version 4, `compare`, the oracle's last statement |
| `5427dd62` | the code for them |
| `80f9446d` | two tests of V26 from the inspection of L4a, green at once |
| `205b1237` | V11 and V18 at version 2, the digest over dead letters, green at once |
| `dc6b9454` | 13 markers, two texts repaired, `proof-design.md` §9.1, one item of the README |
| `8d207d21` | the pinned number of cases of the fast tier, 98 to 100; my omission, found by the leg |

## Before this part

- No fixture of version 4. `attack oracle` had no case over a version 4 stream.
- `EdgeStream` had no term: `constants` passed 0, which version 4 refuses; the manifest got the default amounts, term and share; `with_late_fees` set version 3 whatever the stream had; `CardYear::pipeline` asked for `report statements` at version 3 alone.
- `predict.rs`, `compare.rs`, `compare_cmd.rs` and the oracle were right already and lacked only tests.

`payments.rs` has two version tests left on purpose: `table_difference` names fields by `rules_version().max(2)`, since versions 1 and 2 are compared with each other, and the cases of versions 1 to 3 state their version.

The condition on `check::not_followed` that the plan asks for was **not** written: `--check-invariants` is always passed and always judged, as the brief says. F0 at version 4 has 92 of 92 barriers judged and no violation.

## The lines

Thirteen closed: PROOF-1067, 1068, 1177, 1205, 1206, 1216 to 1222, 1234. Open lines: 37 before, 24 after, all in `proof-specs.md`.

Red runs: `logs/red1.log` (10 failed), `logs/red2.log` (7 failed). Green: `logs/green1.log`, `logs/green2.log`. Plants: `plants4.py`, `logs/plants4.log`, one build of a clone with the code of `5427dd62`, 18 tests green before and after, 35 rows, all red. The plant is chosen by a variable that the started `card-year` inherits, so the program has it too.

`fx::` is `tests/proof-matrix/expiry.rs`, `cmp::` is `tests/proof-compare.rs`, `lib::` is `src/proof/compare/tests.rs`.

| Line | Test | Red before the code because | Plants seen red |
|---|---|---|---|
| PROOF-1216 | `fx::expiry_is_the_set_of_the_world_leaf_with_nothing_changed` | no such name | PARAMS |
| PROOF-1217 | `fx::hostile_expiry_applies_every_kind_of_version_four_once_…` | no such name | KIND-MISSING, SEED-2 |
| PROOF-1218 | `fx::the_kind_that_only_version_four_has_gets_a_fixture_…` | no such name | COUNT-2, SEED-2, OTHER-KIND |
| PROOF-1219 | `fx::hostile_expiry_has_an_expired_approval_that_was_cleared_after_its_end_…` | no such name | KIND-MISSING; NO-MARK (settlement leaves `AFTER_END` out) |
| PROOF-1220 | `fx::the_fixture_of_the_clearings_after_an_expiry_…` | no such name | OTHER-KIND, NO-MARK |
| PROOF-1221 | `lib::every_scale_compares_every_barrier_of_the_two_streams_with_expiries_…`, `cmp::the_oracle_agrees_…_of_the_streams_with_expiries` | no case | CASE-MISSING, CASE-LAST, NO-MARK |
| PROOF-1222 | the same two | no case | LATE-MISSING |
| PROOF-1234 | `cmp::a_run_with_a_term_of_its_own_agrees_…`, and the older test in `predict/tests.rs` | the manifest had the term 7: `EXPIRED` at epoch 10 already | TERM-DEFAULT, both |
| PROOF-1068 | `cmp::a_run_of_version_4_with_fee_amounts_of_its_own_agrees_…` | the manifest had 3,000 and 4,100 | FIRST-DEFAULT, REPEAT-DEFAULT |
| PROOF-1177 | `lib::the_six_bytes_of_the_open_window_are_the_same_two_fields_at_version_4`, `cmp::an_owed_bit_turned_over_in_a_kept_image_of_version_4_…` | **green at once** | FIELDS-OF-2, OWED-FIRST, both tests |
| PROOF-1067 | `late_fee.rs`, `at_version_4_the_last_statement_asks_for_the_late_fee_as_well` | **green at once** | NO-FEE |
| PROOF-1205 | `approval_life.rs`, `at_version_4_a_term_outside_1_to_3_660_days_is_refused_by_name` (there before) | **green at once** | TERM-0, TERM-3661, TERM-16-BITS, TERM-NAME |
| PROOF-1206 | `approval_life.rs`, `at_versions_1_to_3_the_term_changes_nothing_whatever_it_holds` (there before) | **green at once** | TERM-JUDGED-AT-3, TERM-USED-AT-3: this line is about versions 1 to 3 |

PROOF-1065 stays `[x]`; since its text changed, two plants at version 4 against its test there: AMOUNTS-FREE, TERM-FIRST, both red.

**In part, stays open:** PROOF-1208. Tests that cite it hold the writing of a stream of version 4: its amounts, its term, the share 0, the run constants, and that the case is checked and its statements printed.

**A table difference named by the fields of version 2** (plant 27 of an earlier inspection): `a_difference_between_two_runs_of_version_3_is_named_by_the_fields_of_version_3` reads the failure message of the case T8 of `attack oracle` as well; a second test does the same at version 4 on two tables, without the suite, since no case of version 4 exists yet. Plants NAMED-BY-2-AT-3 and NAMED-BY-2, both red.

## The fixtures against the pins

| | `expiry` | `hostile-expiry` | `hostile-expiry-clearing_after_expiry` |
|---|---|---|---|
| SHA-256 of `ingress.bin` | `c7bbd2d9…`, the pin | `b4f41615…`, the pin | `3f637b08…`, no pin |
| approvals expired | 174 | 223 | 177 |
| cleared after the end | 0 | 1 (approval 1798) | 3 (399, 1030, 5902) |

Both pins are whole literals in `fx::`. **Both floors hold under seed 1**, so no seed changed.

## First run

`logs/first-run.log`, release build at `dc6b9454`, `first-run.sh`, all from the command line.

| | `expiry` | `hostile-expiry` | the third |
|---|---|---|---|
| `run --fixture … --check-invariants` | 71 of 71 epochs, exit 0 | 70 of 70, exit 0 | 71 of 71, exit 0 |
| `compare --epochs all` | 71 compared, no difference | 70 compared, no difference | 71 compared, no difference |
| digest | `1ee4b27c60f50b1c…`, as before | `a83e48a471598377…`, as before | `4f4c0a5d87d378e9…`, new, held by no test |

`attack oracle --scale fast` passes with the two new cases; the third passes as a single case at `release`.

## The item on `HOLD_DAYS` and `RUN_TAG` both 0

`rules-design.md` §2.1 says that a run is refused and gives no order of names, so neither program is wrong. PROOF-1205 promised a name whatever the parameters before it were, which the oracle does not keep when `RUN_TAG` is 0 too. It now asks that `A`, `START_DAY`, `DAYS`, `N`, `I` and `RUN_TAG` be accepted, and PROOF-1065 the same. `proof-design.md` §9.1 gives both orders. No code changed. The oracle's order is held by `at_version_4_every_other_parameter_is_judged_as_at_version_3`, the pipeline's by ENGINE-RUN-207.

## The findings of the inspection of L4a

`plants4b.py`, `logs/plants4b.log`, the inspector's edits in my own clone: 6 rows, all red; 5 tests green before and after.

| Finding | Done |
|---|---|
| 1, 2: V26 | the two tests, as given; V26-WITH-PREV, WF-MUTE and V26-HEADER run again by me, red |
| 3: V11 and V18 at version 2 | the two tests ask version 2 as well; V11-AT-2 and V18-AT-2 red |
| 4: the digest over dead letters | `fx::a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_…`; DIGEST-DLQ red |
| 5, 6, 7 | listed below |

### For step 2

- **PROOF-1203 and 1233 stay open.** PROOF-1204 was listed for step 2 and is done in part 2.
- **`expiry_stream(id)`** in `src/proof/compare/payments/expiry.rs` gives the stream of L1 to L32 and X1 by name, for `L26-aimed` and for the examples step 2 needs.
- **The output at a version the checker does not follow (finding 6).** No accepted manifest reaches it, so only the text of `not_followed(5)` is held. Version 5 needs the two whole tests of `check` and `run --check-invariants` again. No plant survives at versions 1 to 4.
- **The usage text (finding 7)** says "need version 4" of the hold settings, where the lines beside it say "or higher". For version 5.
- **PROOF-190:** DISK-FLIP together with LIVE survives over the version 4 streams of the tests. It needs a test that damages the committed file under the probe, more than a few lines.

## The whole leg

**At `dc6b9454` the leg had one failure, and it was mine; no whole leg ran at the final head.**

| Run | Head | Result |
|---|---|---|
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` (`logs/leg.log`, 22 min) | `dc6b9454` | 3,144 passed, **1 failed**, 18 ignored, exit 101 |
| `cargo test --release -p nc-gym-card --test settle` (`logs/settle-release.log`) | `dc6b9454` | 203 passed, exit 0 |
| all of `proof-compare` again (`logs/compare-again.log`) | `8d207d21` | 134 passed, 0 failed, 3 ignored |

The failure: `the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier` had the number of cases, 98, written in it, and there are 100 since `83b803b5`. The suite itself passed. The test therefore fails at every commit from `83b803b5` to `dc6b9454`, and my focused runs did not have it. `8d207d21` corrects the number and asks for the two new names; it changes two lines of that one test file, so no other program of the leg is touched.

Names against L4a's last leg (`names.py`): 3,140 before, 3,163 now, none gone, 23 new, no other result changed. Suspends 18 before and after each run, load 8 to 20.

## Decided by the author

- **All three fixtures are in `NAMES`**, so `--fixture` and the usage text know the third too: a failing case of `attack oracle` can then be run by hand.
- **PROOF-1221 and 1222 are done here**, since they are the comparison of these fixtures.
- **`with_late_fees` raises a lower version and leaves 4.** The order of the two calls must not matter.
- **`hold_days` is 0 below version 4**, as in every manifest of those versions.
- **The new field came in a neutral commit**, so that the failing tests compile and fail for their own reason.
- **The README** said that no attack suite uses a stream with expiries. That became false here, so this lane changed it.
- **Queued runs used clones**, so that waiting for the lock did not stop the editing. The first run and the leg used the worktree at a clean head.

## Part 2

### The leg at `8d207d21`, before any change

| Run | Head | Result |
|---|---|---|
| the leg of part 1 (`logs/leg.log`) | `dc6b9454` | 3,144 passed, 1 failed, 18 ignored |
| the same command (`logs/leg2.log`, 20 min) | `8d207d21` | **3,145 passed, 0 failed, 18 ignored** |

3,163 names in both, none gone, none new; the one other result is the count of cases that `8d207d21` corrects. The release settlement was not run at `8d207d21`, only at `dc6b9454` (203) and at the final head.

### `image judged`

`5f8639de`: a sentence in `proof-design.md` §8, the line PROOF-676, a test of its own. PROOF-197 is not reworded. Evidence: JUDGED-NO-FLOOR (the plant of the inspection, run again) and JUDGED-ALWAYS, both red.

**The number.** `5f8639de` gave the line 1237, which other branches use with another meaning; `a58113c7` makes it 676, from the numbers set aside for lines added on built branches. `logs/plants5b.log` still prints 1237. The line stands between PROOF-200 and -201, beside the lines of the suite `invariants`. No check of the order of the numbers was found in the repository, and none objected.

### The 33 streams

| Commit | What |
|---|---|
| `8c3d526a` | names only, nothing runs |
| `4fad1c19` | the failing tests: 58 red (`logs/red4.log`), the X2 test green at once |
| `5c5d1889` | the code: 155 of 155 in the same run (`logs/green4.log`) |
| `36287426` | the lines marked, the README |
| `72e79e73`, `9be97e59` | the digests of the fixtures; a warning in a test |

**Finding or break: none.** Pipeline and oracle agree on all 33 streams, and each gives every value the page states. The first green run had L20 refused, and that was the harness: a hand-written stream took the five delays of a clearing from `slice`, and the world leaf refuses a term below their number (WORLD-376, -385). The stream now states no more delays than its term has days, and §9.5 says so.

**Values.** The page's constants are in `expiries.rs`; the tests read the page itself and hold the constants to it. **The constants were generated from the page by `gen_expiries.py`, not typed**; it reads the page and neither program. `../step2/regenerate.sh REPO` writes them anew and fails on a difference.

| | Values |
|---|---|
| counted by the text inspector | 1,271 |
| of these outcomes at intake (61), slot numbers of statements (4), rows of X2 (7) | 72 |
| values of slots | 1,199 |
| of these standing only between two barriers, so in no image | 60 |
| of these stated by another row of the same barrier as well | 125 |
| asked for once each | 1,014 |
| asked for at their barriers, with statements at every barrier from the cut on and six values stated in sentences | 2,231 |

Left out and why:

- **60 between two barriers:** L2 5, L4 8, L9 8, L10 5, L25 24, L31 10. No image has them. The design leaves them to the unit tests of settlement; this lane did not check that those tests hold each of the 60.
- **61 outcomes at intake:** no slot values. The sinks are compared between the two programs, not with the page. `oracle/tests/approval_life.rs` holds the outcomes of the oracle.
- **X2's 7** are held by PROOF-1212, the 4 slot numbers by where the statement is read.
- L31 has 67 cells and L32 has 78 without the outcomes, against the upper bounds of 69 and 81.

### The plants

`plants5.py`, 43 rows at version 4 (`logs/plants5b.log`), all red, all 25 tests green without a plant before and after. The plants reach `card-year` too.

| Line | Plants |
|---|---|
| 1204 | UNSOUND-MUTE, V18-OLD |
| 1207 | STREAM-GONE, COUNT-NOT-ASKED, L21-AT-4 |
| 1208 | AGREE-MUTE, NO-MARK, L31-MIDNIGHT |
| 1209 | PIPE-MUTE, VALUE-GONE, ONE-VALUE-GONE, FIRST-ROW, CUT-ONLY |
| 1210 | ORACLE-MUTE, ORACLE-MIDNIGHT |
| 1211 | HOLD-FREE, NO-REQUIRED |
| 1212 | PIPE-ANY-TERM, PIPE-TERM-AT-3, ORACLE-ANY-TERM, ORACLE-TERM-AT-3 |
| 1213 | STOP-4, L30-STOP-3, RESUMED-MUTE, FORGETS |
| 1214 | MIN-7, SHORT-TERM, F0-IS-F8, EQUAL-PIPE |
| 1215 | EQUAL-PIPE, EQUAL-ORACLE |
| 1236 | CLOSED-DAY, SETTLED-MIDNIGHT, LAST-HOLD, ORACLE-CLOSED-DAY, ORACLE-MIDNIGHT, L31-ROWS-GONE |
| 676 | JUDGED-NO-FLOOR, JUDGED-ALWAYS |

SETTLED-MIDNIGHT (the pipeline writes midnight in place of the second of the step) leaves the digests of all three fixtures as they are (`logs/plants5d.log`): each step of theirs that closes a day stands at midnight. Among the streams of the suite only the worked examples tell the two apart.

**The pins of the fixtures** (`72e79e73`; `logs/plants5e.log`), green without a plant before and after:

| Plant | What changes |
|---|---|
| LAST-HOLD (the last hold of two is not ended) | the digests of all three |
| NO-MARK (a clearing after the expiry is not flagged) | the digests of the two mutated fixtures, not that of `expiry` |
| SEED-2 (another seed of the mutations) | the ingress hash of the third fixture and the digests of the two mutated ones |

### `attack oracle` at `release`

In full: 189 cases passed, 0 failed, **20 s** with the optimized program (`logs/oracle-release.log`, load 12 to 14). It reports 33 expiry streams, floor 1, failed 0. The clone stood at `4fad1c19` with the code of `5c5d1889` and the test of the digests as uncommitted changes. The later commits touch tests and documents only.

### The final leg

| Run | Head | Result |
|---|---|---|
| the whole leg (`logs/leg4.log`, 21 min) | `9be97e59` | **3,202 passed, 0 failed, 18 ignored** |
| the release settlement (`logs/settle-release4.log`) | `9be97e59` | 203 passed, exit 0 |
| `proof::check`, the payment, fee and expiry cases, all of `proof-check` (`logs/final6.log`) | `a58113c7` | 282 passed, 0 failed |

Against the leg at `8d207d21`: 3,163 names, now 3,220, none gone, 57 new, no other result changed. Suspends 18 throughout. `a58113c7` changes one number in two documents and three `@spec` comments, so the whole leg was not run again; `final6` has the tests that read those documents.

### Decided by the author in part 2

- **Of two rows before one barrier the later one says what the image shows.** §9.4 decides it that way for the fee cases.
- **A statement is asked for at every barrier from its cut on**, since the page states it for the rest of the run.
- **`F0-versions-3-4` and `L1-versions-3-4`** are cases of their own, so they are not among the 33.

## Not verified

- A whole leg at `a58113c7`: only the runs of `logs/final6.log`.
- `attack oracle` at `long`. The other attack suites as commands, `attack mutants`, the ignored tests, the other legs of the gate.
- That the unit tests of settlement hold each of the 60 values between two barriers.
- The outcomes at intake of the page against the pipeline.
- The third opinion (the Python model) was not used: no value was in dispute.
- The plants ran against the tests named here, not against every test. Plants for PROOF-1206 are at version 3 only, not at 1 and 2.
- One defect at a time was planted, never the same one in both programs.

## Merged (20:17, 31 December, by the coordinator)

The zero-context inspection (`INSPECT.md` beside this page) says MERGE at `a58113c7`: no blocking finding, no break, no line to reopen; its own extraction of the page found 0 differences in 1,199 slot values; all 72 of its plants that changed something turned red, a defect in one program never turning the other's assertion red; the whole leg at the head 3,202 passed, 0 failed, 18 ignored, release settle 203; both correct runs with the stated digests. `cc/v4` is fast-forwarded to `a58113c7` and pushed.

To carry, from that report: the constants were generated from the examples page by the author's `gen_expiries.py`, which this page did not say (they are from neither program, and the inspector's own extraction agrees; the script and the fact belong in this page and in the closing step's account). No program plant of the inspector turned L9, L14, L21 or L29 red: step 3 (attack suites) is to plant against those four. Not verified by anyone: `attack oracle` as a whole at `release` and `long`, the other suites, `attack mutants`, the same defect in both programs at once.
