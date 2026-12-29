# L1: the merge of rules version 3 (late fee) onto the card-year line

Worktree `/home/julian/Projects/nanocrick-v3`, branch `cc/v3`, from `ef62be98`. Nothing pushed.

## Commits

| Commit | What |
|---|---|
| `4cf2009f` | merge of `origin/claude/a6-oracle` (`237f4ec6`) |
| `6eacd91d` | merge of `origin/cc/m-a6-pipe` (`075b00bb`; `PLAN.md` writes `075b00b5`, which names no commit) |
| `973f8a7e` | glue |
| `8dad35e3` | tests of an unknown version use 4 |
| `0d7ec770` | silent errors, comments included |
| `b5b6ad75` | the printed texts of version 2 and their test |

Head: `b5b6ad75`.
Hunks: `hunks.md`. Silent errors: `silent-errors.md`. Red tests: `red-tests.txt`. Inspector: `FOR-INSPECTOR.md`.

## A. Texts of version 2

Made before any merge by a release binary built at `ef62be98`, which knows versions 1 and 2 alone; twice, with the same bytes; kept in `texts-ef62be98/`. The same binary gives `golden`'s committed texts but for the line `judged` in `check`, as PROOF-638 says.
Committed as `gym/card-year/fixtures/payments/`. The merged program prints them byte for byte. One byte changed in each of the four texts, and one in `texts-from.txt` to a letter that is no hex digit, turns `a_run_of_payments_and_the_reports_over_it_print_the_committed_texts` red each time; a sixth file in the directory turns the test of PROOF-639 red (log `target/l1-texts.log`). No test can tell whether `texts-from.txt` names the right commit.
PROOF-638, 656 and 1097 are `[x]`. PROOF-639 stays `[ ]`: its half on version 3 is held only by the list of directories, because no fixture of version 3 exists.

## D. Glue and tests of an unknown version

`glue.patch` fits. One departure, `src/world/model.rs` passes 0 and 0 (`hunks.md`, departure 4).
Tests that used 3 as the unknown version use 4. Renamed, since the name said that versions 1 and 2 are all, or that only version 2 has payments:

| File | Was | Is |
|---|---|---|
| `src/world/mutate/tests/payments.rs` | `a_base_of_a_rules_version_other_than_1_and_2_is_refused_with_65` | `a_base_of_a_rules_version_other_than_1_2_and_3_is_refused_with_65` |
| `tests/proof-core/versions.rs` | `a_rules_version_that_is_neither_1_nor_2_is_a_usage_error_about_that_flag` | `a_rules_version_that_is_none_of_1_2_and_3_is_a_usage_error_about_that_flag` |
| `tests/run-assemble.rs` | `a_rules_version_that_is_neither_1_nor_2_gives_the_manifest_error` | `a_rules_version_that_is_none_of_1_2_and_3_gives_the_manifest_error` |
| `tests/world-params/pay.rs` | `a_payment_setting_at_any_version_but_2_is_exit_64_names_the_setting_and_changes_nothing` | `a_payment_setting_at_any_version_but_2_and_3_is_exit_64_names_the_setting_and_changes_nothing` |
| `tests/world-params/pay.rs` | `the_parameter_lines_end_with_the_payment_settings_at_version_2_and_without_them_at_any_other` | `the_parameter_lines_end_with_the_payment_settings_at_version_2_and_without_them_at_version_1_and_an_unknown_one` |
| `tests/world-check/payments.rs` | `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2` | `a_payment_is_a_record_of_no_known_kind_at_every_version_but_2_and_3` |

For PROOF-639, `no_fixture_of_version_two_has_anything_committed` became `only_golden_and_hostile_have_goldens_and_of_the_later_versions_only_payments_has_texts`.

## E. What was shown

Whole leg at `b5b6ad75`, under the machine lock, 03:19:52 to 03:37:20, no suspend in the kernel log (`target/l1-leg.log`, copy `card-year-leg.log` here):
2,531 passed, 69 failed, 17 ignored. Of these the oracle: 203 passed, 0 failed. At `ef62be98`: 2,519 passed, 0 failed, 17 ignored.

- **By name** (script, against `out/land-fix-export/close/card-year.log`): of the 2,519, 2,483 pass under the same name, 7 pass renamed by me, 1 passes renamed by `cc/m-a6-pipe` (`a_rules_version_of_1_or_2_…` to `…_1_to_3_…`). 28 are red under their name, or under the name the branch gave them (`code_5_is_a_payment_at_version_2_…`).
- **Those 28 are the exception to "every old test still passes".** The branch extended each to version 3, whose code does not exist: 22 `payments::` tests of `tests/settle.rs`, 6 of `tests/wire.rs`. With the test files `tests/settle.rs`, `tests/settle/` and `tests/wire.rs` of `ef62be98`, given only the two new fields of `RunParams`, the merged program passes 90 of 90 and 78 of 79 (scratch copy of the tree). The one is `a_rules_version_of_1_or_2_is_accepted_and_every_other_is_refused`, which wants 3 refused. So versions 1 and 2 behave as before.
- **Red**: 69 = 28 old, 41 new. All in `tests/settle.rs` (58) and `tests/wire.rs` (11); names, reasons and panics in `red-tests.txt`.
- **Pins**: `world-gen`, `world-mutate`, `world-params`, `proof-matrix`, `proof-core` green. `git diff ef62be98 HEAD` over `crates`, `conformance`, `fixtures/golden` and `fixtures/hostile` is empty.
- **Requirement ids**: 2,030 lines, 2,030 ids, none twice (script).
- **Version 4**: `890e3197`, `7a92de0f`, `1fcc25b0` are not ancestors; no "version 4" in `docs/intent/gym/card-year`.

## Forks, with the reading I took

1. **An overtaken payment and the late fee a statement should name.** Decided for version 3, folded in by L2. Until then the rules say "Version 3 is to credit it … These rules do not hold that yet", and `decisions/regulation-z-gaps.md` says the same. L2 removes these sentences: rules §6.4, §6.5; decision, Context.
2. **The number of the version that brings interest.** The branch said 4; the accepted order gives 4 to expiry. The text names no number. Recommendation: keep it so until that version is designed.
3. **The two notices (90 FR 57890, 91 FR 80837)** that the text of `rules-cite-fixes` cites are left out, because the source registry does not list them. Recommendation: add them to the registry when somebody has opened them.
4. **Version 2 tests that also hold version 3.** `cc/m-a6-pipe` changed the harness in `tests/settle.rs` so that every step at version 2 is repeated at version 3 with both amounts 0. The older `payments::` tests of `settle` are therefore red under their old names until `Settlement` knows version 3. I left the harness as it is; in their form of `ef62be98` they pass (E). Alternative: take the version 3 halves out until then.

## Not verified

- The other gates (workspace, `nanocrick-dst`, `conformance`, `fraud-velocity`, `zoo`) did not run: no file of theirs changed.
- The attack suites at `release` and `long`, and the ignored tests, did not run.
- I read the merged documents by search and by the places the merge touched, not from end to end. A sentence that is wrong about three versions without naming a version can remain.
- No source of Regulation Z was opened here; the readings are those of `1fcc25b0`.
- `docs/lid/workflow.md` is missing in the worktree; I worked from the summary in `AGENTS.md` and the beginning of the copy in the canonical clone.
