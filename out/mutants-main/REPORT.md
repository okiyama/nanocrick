# The mutants repair on `main`: `cc/mutants-main`

Worktree `/home/julian/Projects/nanocrick-mutants-main`, base `36f6cafd`, head `d913e994`. Not pushed, not merged.

## Commits

| On `main` | On the line | What |
|---|---|---|
| `e2182644` | `22839760` | design text; lines 1150 to 1153 new, 674 and 841 revised, all `[ ]` |
| `4ed50e42` | `60f0be6f` | failing tests |
| `a7e4c071` | `e406dc96` | `rerun.sh` test: a configuration file that names a `build-dir` |
| `d913e994` | `1a8b22c7` | `mutants.rs`, `rerun.sh`; the six lines `[x]` |

`e406dc96` is placed before the code (on the line it came after), so that all tests precede it. Messages are unchanged.
Not ported, as briefed: `775f8e72`, `9b1ac1fd` (BREAKS.md). No test on `main` asks for an entry, and the ported text
does not mention B-096 or B-097.

## Differences from the line

The added and removed lines of each commit equal those of its original (compared with `cmp`). One conflict, in
`proof-design.md` §12.2: the line has a paragraph "Several writers" before the `rerun.sh` paragraph, about a lock `main`
does not have. It was left out; the `rerun.sh` paragraph is the line's, word for word.

Around the port, `src/proof/mutants.rs` differs from the line in one import only: `run_limited` comes from
`nc_conformance::cell` on `main` and from `rundir::process` on the line. That was so before.

**Merging the line later.** `git merge-tree` of `d913e994` with `cc/card-year` (`40f5ece7`) gives one conflict, at the
"Several writers" paragraph: take the line's side.

**Stale on `main` until the line lands.** `BREAKS.md` B-051 (Fix) says that `rerun.sh` removes every fingerprint of the
release profile, and B-017 gives the removal of `.fingerprint/nc-gym-card-*` as its mitigation. The line corrects both,
in `775f8e72`, with references to B-096 and B-097.

## Runs

Under the machine lock. No suspend between 23:25 and 23:55 on 28 December. Logs in the worktree's `target/logs/`.

| Run | State | cargo | Passed / failed / ignored | Log |
|---|---|---|---|---|
| `proof-evidence` | tests, no code (`a7e4c071`) | 1.101.0 | 106 / 7 / 3 | `before-code-1.101.log` |
| `proof-evidence` | `d913e994` | 1.101.0 | 113 / 0 / 3 | `after-1.101.log` |
| `proof-evidence` | `d913e994` | 1.99.1 | 113 / 0 / 3 | `after-1.99.log` |
| `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `d913e994` | 1.101.0 | 2,274 / 0 / 9 | `leg-1.101.log` |

The seven failures before the code:

- `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`: the mutants that should be killed survive.
- `mutants::no_build_of_the_copy_outlives_the_mutant_it_was_made_with_wherever_cargo_keeps_it`: passes the place of cargo
  1.99, fails at `debug/build/nc-gym-card/0a/fingerprint`.
- `mutants::a_target_directory_that_cannot_be_removed_breaks_the_mutant_applied_or_those_that_remain`: no removal, no error.
- `mutants::cargo_is_called_in_the_copy_with_the_named_test_alone_or_with_the_whole_fast_tier`: `CARGO_BUILD_BUILD_DIR` empty.
- `mutants::the_real_cargo_builds_into_the_copy_whatever_its_configuration_says`: output goes to the configured directory.
- `evidence::rerun_sh_builds_in_release_mode_and_writes_the_measurements_of_results_md`: the second build is not measured.
- `evidence::rerun_sh_measures_the_engine_as_it_is_when_every_file_time_calls_the_old_build_current`: intermediate output
  goes where the configuration says. It stops there, in the first round, so this run does not show the stale engine.

The two `evidence::rerun_sh_*` tests cover `rerun.sh`. The second runs the script with the real cargo over a small workspace.

The sibling's 2,268 passed and 1 failed (`out/first-commit/gate/7-card-year.log`), compared by test name: the failure now
passes, four tests are new here, and one test in `main` is not on that branch. 2,268 + 1 + 4 + 1 = 2,274.

The 1.99.1 run used `--target-dir target/t1991`, not `CARGO_TARGET_DIR`, which would weaken one test (INSPECT.md, finding 1).

## Not verified

- The full card-year leg on 1.99.1, and the other legs of the gate. The diff touches only `gym/card-year/` and its
  design tree.
- cargo 1.100.
- The real `attack mutants` and a real `rerun.sh` measurement on this branch. The inspection ran both on the line.
- The inspection's plants were not repeated here.
