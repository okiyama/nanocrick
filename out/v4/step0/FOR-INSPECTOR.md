# Step 0 of version 4's proof work: the second merge of version 3

Branch `cc/v4-v3b`, worktree `/home/julian/Projects/nanocrick-v4`, from `cc/v4` at `2ff7e1d0`. Nothing was pushed.

| Commit | What it is |
|---|---|
| `548cf420` | The merge of `cc/v3` at `e1e45c60` (merge base `80e9dedc`, 8 commits). It holds the resolutions and nothing else |
| `5b469583` | One comment in `src/proof/scale.rs`: the floors of `kills` count "the rules versions 1 to 3" and no longer "all rules versions" |

No file under `crates/`, `conformance/` or `gym/card-year/fixtures/` differs from either side. Outside the two conflicted files the merge
changes `cc/v4` by exactly the lines that the 8 commits changed on `cc/v3` (the two differences were compared line by line).

## The conflicts

Git reported two, both of them foreseen by the plan.

| File | Which side, and why | Judgement |
|---|---|---|
| `docs/intent/gym/card-year/proof/proof-specs.md` | Merged by requirement id with `specs_merge.py` (the script of the first merge with the new base and sides; `decisions.py` is empty). Texts: `cc/v4`, which alone changed any. Markers: `cc/v3` changed 17 and `cc/v4` 43, none of them the same line, so each line has the marker of the side that changed it | None |
| `gym/card-year/BREAKS.md` | Both entries B-105 stay. Version 3 keeps B-105 and B-106; the entry of version 4 follows as B-107. Everything else is the text of `cc/v3` | The number, as the coordinator decided |

`proof-specs.md` differs from `cc/v4` in the markers of the 17 lines and in nothing else. No id is lost or stands twice; `logs/specs-check.txt` and
`logs/specs-report.txt` are the script's output. Open lines: 147, of which `proof-specs.md` 116, `rules-specs.md` 25, `approval-life-specs.md` 4, `engine-specs.md` 2, as
the plan expects.

## The renumbered break

"`run --fresh` and `compare` removed files and then refused a manifest of rules version 4" was B-105 and is B-107. A search for `B-105`, `B-106` and
`B-107` over the whole tree finds the three headings and nothing else: no test, comment, design page or other entry cites the number, so only the
heading moved. Outside the repository, `out/v4/TODO.md` and `out/v4/L4.md` still say B-105 for it in places; `cc/v5-join` has it as B-105 too.

## The 17 lines

All 17 are `[x]`, each on a plant of my own at `5b469583` that turned a test red (`logs/plants.log`; the plants are in `plants.py`, taken from version 3's lane
with rows added). The names below are those of the log. 29 plants were made and all were caught; beside them six mutants of the list, see below.

| Line (PROOF-…) | Plant seen red |
|---|---|
| 269 | 269a `attack errors` builds a pipeline itself; 269c the same under another name |
| 378 | 378a the entry of one check of `run` covers another word |
| 412 | 412d the test of `determinism` is ignored; 412e that of `errors` |
| 1086 | 1086a one kill left out; 1086b a TICK kill aimed at the CHECKPOINT; 1086e only the first kill after a commit is judged |
| 1087 | 1087a the killed run is not kept; 1087b its comparison is not owed |
| 1088 | 1088a the values are read after the outputs are gone; 1088b the fee, 1088c the balance is not looked at |
| 1089 | 1089 the comparison with the oracle finds nothing; 1088b, 1088c |
| 1090 | 1090 `matrix` leaves `fees` out |
| 1091 | 1091a a differing export is not a failure |
| 1092 | 1092 `determinism` leaves `fees` out; 1092b its case `fees` runs `payments` |
| 1093 | 1093a the digests are not compared |
| 1094 | 1094a a mutant is missing; 1094b one names another case |
| 1095 | 1095 the mutant with a memory names the case without a kill |
| 1096 | 1096 that mutant has no silent test. The mutant itself: `F0-aimed` fails on it, F0 without a kill passes |
| 1099 | 1099a F0 is counted at version 2; 1099b version 3 has no lines |
| 1189 | 1189a a mutant is missing |
| 1190 | 1190b the mutant of `card.network` has no silent test. The mutant itself: T8 fails on it, T8 without a stop passes |

**269, 378 and 412 name no version, so they claim version 4 too.** They hold there. 269: `sim`, `power` and `errors` have one way to a pipeline whatever the
manifest says, and `cc/v4` changed none of their files. 378 names §5.6 and §6.1 to §6.6 of `rules-design.md` and the checks of `proof-design.md` §2.2; version 4 has its rule in
`approval-life-design.md`, and changed §2.2 in nothing, so it adds nothing to the list that this line asks for (the expiry mutants are PROOF-1231). 412
names ten suites and a scale. The other 14 speak of F0, `fees` or entries of the list.

Two further plants: the floor of the resumed lives set back to its old value, and a look back that reaches seven cycles from cycle 13 on *at version 4 alone*. Both are caught.

`cc/v4` changed the settlement step, so six of the entries were applied to it: `M-FEE-AFTER-CLOSE`, `M-FEE-CLEARED-AFTER-THE-STEP`, `M-FEE-DUE-TESTS-FIRST`, `M-FEE-AT-VERSION-2`,
`M-FEE-MEMORY` and `M-OWED-MEMORY`. The named case fails on each. "MISSED" in the two rows `silent` of the log is what is asked there: the case without a restart passes.

## Version 3's attack lane read at version 4

What would pass in silence over a stream of version 4, or leave it out. No suite runs such a stream today, so none of these hides anything now. Each has an
open line of a later lane, whose tests come first there, so nothing was changed here.

| Place | What happens at version 4 | For |
|---|---|---|
| `note_versions` in `src/proof/kills.rs` | It prints lines for the versions 2 and 3 only (`for noted in [2, 3]`). Kills over a version 4 stream are in the sums and on no line of their own, and no test fails | Step 3, PROOF-1225 |
| `unlisted` and `rows` in `tests/proof-evidence/mutants.rs` | They look at ids that begin with `M-PAY-`, `M-FEE-` and `M-OWED-`. A missing expiry mutant, or one that names another case, is noticed by nothing. `REQUIRED` in `src/proof/mutants.rs` has no word for the expiry either | Step 3, PROOF-1231 |
| `killer` in the same file | A case that begins neither with `T` nor with `P` is taken for a fee case. An `L` row would look for `fee_case_l…`: red, not silent | Step 3 |
| `the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed`, same file, run by hand | It picks entries by those prefixes, so expiry mutants are not among those it runs | Step 3 |
| `attack invariants --case`, `judge_images` in `src/proof/check.rs` | No floors, so nothing evaluated passes. With floors, V26 to V30 have none | L4a and step 2 |
| `pipeline` in `src/proof/compare/payments.rs:750` | It asks for `report statements` where the version is exactly 3. A version 4 case without stated lines or totals would be judged without its report; one with them fails. Today neither gets so far: `constants` gives a term of 0, which is refused | L4b |
| `write` in the same file | It writes the case's fee amounts at version 3 only. A version 4 case gets the default amounts without a word; amounts that are the default hide it | L4b |
| `tests/version-3/mod.rs`, `tests/proof-check/overtaken.rs` | Streams of version 3 alone. The new distances (18, 258, 32,770) say nothing about the checker at version 4 | L4a |

These are bounded or right at version 4 already:

- `tests/settle/fees.rs`: the look back in the second year and at statement 120 is applied at version 4 as well, because `tick` of `tests/settle.rs` holds version 4
  against version 3 at each TICK. A plant that errs at version 4 alone shows it (below).
- `tests/alloc.rs`: the twelve streams have versions 1 to 3 and the test says which. `a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing` of `cc/v4` covers the expiry by calls of the handler.
- `last_values` in `kills.rs` reads the fields by the layout of version 3, and only for F0.
- `tests/proof-kill.rs`, `tests/proof-matrix.rs`, `kills/tests.rs`: lists of streams and cases are compared whole, and a version 4 stream added to a suite turns them red. `assert_both_ran` takes any fixture.
- `tests/proof-evidence/tiers.rs` and the scan in `tests/proof-sim.rs` read sources and depend on no version.

## The runs

One hold of the machine lock on 31 December, 12:19 to 12:43, at `5b469583` on a clean tree, after a build. The last suspend ended at 11:15:08, before it; the count of
suspend lines in `journalctl -b` is 18 before and after every run. `turn.sh` is the script, `logs/turn.txt` its record.

| Run | Log | Result | Time | Load at the start |
|---|---|---|---|---|
| `cargo test -p nc-gym-card --no-fail-fast --lib --test proof-kill --test proof-evidence --test proof-compare --test proof-check --test alloc --test settle` | `focus-1.log` | 1,398 passed, 0 failed, 10 ignored | 206 s | 13.5 |
| `cargo test -p nc-gym-card --no-fail-fast --test proof-matrix --test proof-sim`, the tests about what the merge touched | `focus-2.log` | 47 passed, 0 failed | 27 s | 7.6 |
| Plants and six mutants | `plants.log` | as above | 227 s | 6.2 |
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `leg.log` | **3,079 passed, 0 failed, 18 ignored** | 983 s | 4.4 |
| `cargo test --release -p nc-gym-card --test settle` | `settle-release.log` | 203 passed, 0 failed | 1 s | 3.4 |

**The count.** `cc/v4` has 3,084 tests (3,067 passed, 17 ignored) and `cc/v3` at `e1e45c60` has 2,900 (2,882 and 18); 2,841 names are on both. The merged tree has 3,097 (3,079 and 18):
3,084 + 2,900 - 2,841 = 3,143 names, less 46. Of the 46, 39 are on `cc/v3` alone and `cc/v4` had renamed or replaced them, and 7 are on `cc/v4` alone and `cc/v3` had renamed them. The merge base
has all 46. In short, `cc/v4` gains the 13 tests that the 8 commits add, 12 that run and one that is ignored. No name is new and none of either side is missing otherwise (`logs/names.txt`).

`cargo fmt --check` ends with 1, with differences in files all over the workspace, `crates/` and `zoo/` included: the repository is not kept in that form.
`cargo clippy -p nc-gym-card -p nc-gym-card-oracle --all-targets` ends with 101: 1 error and a list of warnings. The error is
`reversed_empty_ranges` at `src/proof/compare/payments/tests.rs:514` (`_ => 1..=0`, an empty range on purpose), a file that this merge does not
change. Neither is a leg of the gate. Logs: `logs/fmt.log`, `logs/clippy.log`.

## For the three next lanes

- **Start from `5b469583`.** The leg log to compare test names with is `logs/leg.log`; `names.py` compares three logs by program and name.
- **L4a.** `BREAKS.md` ends at B-107, so the next is B-108. The line that B-107 needs (its guard stays green without the fix) is still to be written. The rows above.
- **L4b.** `worked.rs` has new helpers in its tests: `renumber`, which puts any number in the place of a printed one, and the check of a line's end. `tests/proof-compare.rs` shows how a run that judged one barrier too few is made to fail (`checked-one-fewer`). Use both for the expiry cases.
- **Step 3.** The rows above. `fee_plans`, `Schedule::Fees`, `judge_killed` and `assertion::FEES` are the pattern for `L26-aimed`; `judge_killed` reads the last values only for `Schedule::Fees`. The scan of PROOF-412 takes 7 to 8 s under load.
- **Closing.** In `proof-design.md` §13.1 and §13.2 the rows on allocation still speak of seven streams of versions 1 and 2, and call the late fee "Not attacked"; `cc/v3-close` corrects those (`415448f5`). It cannot know the row "`Settlement` allocates no heap memory while it looks for holds at their end: Not attacked", which `tests/alloc.rs` has a test for on `cc/v4`.

## Not verified

- No attack suite ran from the command line, at any scale. The tests of the leg run the ten suites at `fast`.
- `attack mutants` did not run. Of the 90 entries, six were applied by hand; for the others only the test that each fragment occurs once in its file ran.
- The 18 ignored tests.
- The other legs of the gate.
- `cc/v3-close` was not merged or tried.
