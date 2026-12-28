# For the inspector: `cc/mutants-clean`

Worktree `/home/julian/Projects/nanocrick-mutants-clean`, base `f37b083`. The four commits in the table were written
by reading only. A second agent then ran them; what it ran and saw is under *Results of the run*, and it corrected
one test and `BREAKS.md` in two commits on top. Up to *Commands, in order* the text is the first agent's.

| Phase | Commit | What changed |
|---|---|---|
| A design, lines | `22839760` | `proof-design.md` §11.2 (new paragraph *Each mutant is built from nothing*), §12.2 (`rerun.sh`), two Decisions rows. `proof-specs.md`: new 1150, 1151, 1152 (mutants), 1153 (`rerun.sh`); 674 and 841 reworded |
| B failing tests | `60f0be6f` | `tests/proof-evidence/mutants.rs`, `tests/proof-evidence/evidence.rs` |
| C code | `1a8b22c7` | `src/proof/mutants.rs` (`forget_builds`, `ProcessCargo::command`), `rerun.sh`, markers to `[x]` |
| BREAKS | `775f8e72` | B-096, B-097 new; B-017, B-051 corrected |
| B, correction | `e406dc96` | `rerun.sh` with a configuration file that names another `build-dir` |
| BREAKS, correction | `9b1ac1fd` | the cargo releases B-096 and B-097 cite |

B-051, B-096 and B-097 name commit `1a8b22c`. If C is amended, those three places follow.

## What the repair is

- Mutants: the copy's `target` is removed whole after a mutant is applied and after the source is put back. Each cargo call
  gets that directory as `CARGO_TARGET_DIR` and as `CARGO_BUILD_BUILD_DIR`.
- `rerun.sh`: builds in `<target>/rerun`, removed whole first, both variables set for the build, and runs the program there.

## Forks settled

1. **Whole directory, not `cargo clean -p`** (the diagnosis proposed the latter). Cargo's own documentation (installed with
   the toolchain, `cargo/reference/build-cache.html`) calls the layout of the build directory internal and subject to
   change, and says that it changed in 1.100.0. Removing a directory we own needs no knowledge of it, no new cargo call, no
   new method on the `Cargo` trait, no lock file and no network, and a failure is an I/O error. `clean -p` ends with 0
   when it finds nothing (command 7 confirms it), so a step without effect would again be silent.
   **Price: the dependency tree is compiled for each of the 52 mutants, about 4.5 s each** (*The fork*, below). If the price is too high, the way
   back is one function, one trait method and the scripted cargos.
2. **`CARGO_BUILD_BUILD_DIR` is pinned.** Without it a `build.build-dir` of the user's puts the intermediate output out of
   reach. A cargo that does not know the variable ignores it.
3. **`rerun.sh` gets its own directory** instead of `cargo clean --release` or `rm -rf target/release`: the workspace's other
   release programs stay, and if the build makes no program there is none to run. Price: disk for one more release tree.
4. **No check that cargo says "Compiling nc-gym-card".** It would hold for any mechanism, but it rests on text for people and
   every scripted cargo would have to print it. The real-cargo tests notice a cargo for which the removal stops working.
5. **841 reworded, not a new line,** for the removal after the source was put back.
6. **Ids start at 1150:** `claude/fix-export` uses up to 1140.

## Claims of the diagnosis, checked against the code

- `forget_builds` and line 22 of `rerun.sh` name the old path, and a missing directory was silent: true, by reading.
- The gate's failure: seen by me in `out/gate-27-dec/1-workspace.log`, line 3013 on.
- The table of toolchains was not repeated by me. B-096 and B-097 cite it ("by hand", "over a throwaway crate").
- `rerun.sh`'s removal is **not** what makes the program carry the revision: that is `option_env!`, which cargo follows. What
  it lost is the rebuild of the engine under that revision. B-097 says so (by reading).
- B-017: the script it speaks of is not in the repository. Its mitigation by fingerprints is void from 1.100 on; the entry
  now says that a plain `cargo test` is not protected.

## Tests, and the plant that makes each assertion fail

| Test | Plant |
|---|---|
| `no_build_of_the_copy_outlives_…` (no cargo needed): both mutants killed, for four places | `forget_builds` returns `Ok(())` at once: M-ONE survives. The old body: passes the first place, fails at the second |
| same: the program is gone afterwards | leave out `forget_builds` in `put_back` only |
| `a_target_directory_that_cannot_be_removed_…`, case `none`: M-ONE broken, naming the target directory | ignore the result of `forget_builds` after applying (`let _ =`) |
| same, both cases: M-TWO broken, naming M-ONE and the target directory; nothing run on TWO | ignore the result in `put_back` |
| same, case `ONE`: M-ONE stays killed | in `run_mutants`, on `Err((trial, why))` push `untried` instead of `trial` |
| same: the source is put back | in `put_back`, call `forget_builds` before writing the source |
| `cargo_is_called_in_the_copy_…`: eight times the copy's `target` | drop either `.env(…)` in `command` |
| `the_real_cargo_builds_into_the_copy_…`: no `elsewhere` | drop `CARGO_BUILD_BUILD_DIR` (`elsewhere/build` appears) or `CARGO_TARGET_DIR` |
| `the_real_cargo_builds_each_mutant_…` (unchanged but for its `@spec`) | `forget_builds` returns `Ok(())` |
| `rerun_sh_builds_…`: "measured by the second" | drop `rm -rf "$build"` |
| same: `intermediate` does not exist | drop `CARGO_BUILD_BUILD_DIR=$build` |
| same: the user's programs are kept | `rm -rf "${CARGO_TARGET_DIR:-target}"` |
| same: release, package, revision, compiler, working directory, `--results`, `RESULTS.md` untouched | as before this branch; the assertions were moved into the loop |
| `rerun_sh_measures_the_engine_…` (real cargo): `engine 2` | drop `rm -rf "$build"` |

The old test of `rerun.sh` made `.fingerprint` directories itself and required them gone; those assertions are replaced.

## Where to look hardest

- Does anything in the fast tier need something that an earlier build left in the copy's `target`? I found nothing.
- Tests inside the copy inherit both variables. The new and changed tests set or remove them.
- Two `rerun.sh` at once: the second removes the first one's program. Before, it replaced it. Not new, not repaired.
- With a `build.target` triple in the user's configuration `rerun.sh` finds no program and stops. Before, it could run an
  older one.
- Read §11.2 and §12.2 cold.

## Commands, in order

In the worktree, `export PATH="$HOME/.cargo/bin:$PATH"`, logs under `target/`.

1. Old code, new tests, 1.101: `git checkout --detach 60f0be6f`, then
   `cargo test -p nc-gym-card --test proof-evidence -- mutants:: evidence::`
   Expected to fail, and only these seven: `no_build_of_the_copy_outlives_…`, `a_target_directory_that_cannot_be_removed_…`,
   `cargo_is_called_in_the_copy_…`, `the_real_cargo_builds_into_the_copy_…`, `the_real_cargo_builds_each_mutant_…`,
   `rerun_sh_builds_…`, `rerun_sh_measures_the_engine_…`.
2. The same on 1.99.1: `CARGO_TARGET_DIR=$PWD/target/t1991 cargo +1.99.1 test -p nc-gym-card --test proof-evidence -- mutants:: evidence::`
   Expected: five of the seven fail; `the_real_cargo_builds_each_mutant_…` and `rerun_sh_measures_the_engine_…` pass.
3. `git checkout cc/mutants-clean`, then command 1's test line: all pass.
4. The real-cargo test alone, 1.101:
   `cargo test -p nc-gym-card --test proof-evidence mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`
5. The gate line: `cargo test -p nc-gym-card -p nc-gym-card-oracle`
6. New code on 1.99.1: command 2's test line: all pass.
7. The price for each mutant, and what `clean -p` does when it finds nothing:
   ```
   export CARGO_TARGET_DIR=$PWD/target/cost
   time cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run      # as now, for each mutant
   cargo clean -p nc-gym-card -p nc-gym-card-oracle; echo $?
   cargo clean -p nc-gym-card -p nc-gym-card-oracle; echo $?          # nothing left to find
   time cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run      # with the dependencies kept
   unset CARGO_TARGET_DIR; rm -rf target/cost
   ```
8. One mutant of the real list:
   `cargo run --release -p nc-gym-card --bin card-year -- attack mutants --case M-PAY-EQUAL-IS-MISSED` (killed, exit 0).

`rerun.sh` itself is not in the list: it rewrites `RESULTS.md` with this machine's numbers.

## Results of the run (27 and 28 December, second agent)

Logs under `target/logs/` of the worktree. Cargo 1.101.0 (`stable`) and 1.99.1.

| Command | Commit | Cargo | Ended | Log |
|---|---|---|---|---|
| 1 | `60f0be6f` | 1.101.0 | exactly the seven failed, 61 passed, 2 ignored: as required | `1-run.log` |
| 2 | `60f0be6f` | 1.99.1 | exactly the five failed, 63 passed, 2 ignored: as required | `2-run.log` |
| 3 | `775f8e72` | 1.101.0 | 68 passed, 0 failed, 2 ignored | `3-run.log` |
| 4 | `775f8e72` | 1.101.0 | passed | `4-run.log` |
| 5 | `775f8e72` | 1.101.0 | exit 0: 2,481 passed, 0 failed, 17 ignored, 35 targets, 746 s | `5-run.log` |
| 6 | `775f8e72` | 1.99.1 | 68 passed, 0 failed, 2 ignored | `6-run.log` |
| 7 | `775f8e72` | both | measured, below | `cost2-*.log`, `clean-p-*.log` |
| 8 | `775f8e72` | 1.101.0 | `M-PAY-EQUAL-IS-MISSED killed`, exit 0, 875 s | `8-run.log` |

**Repeated.** Command 8 was cut off once by the end of the coordinator's session and once stopped because the laptop had been
suspended during it (27 December 20:34 to 28 December 08:04). The run in the table is a whole one of 28 December. All
measurements in the next section are of that day too; the logs say "suspended 0 s". Commands 1 to 4 and 6 ran before, each in 2 to
3 seconds, with no suspension in them.

**Each failure of commands 1 and 2, read:** `no_build_…` passes the old place of the fingerprints and fails at the second place
(both mutants survive); `a_target_directory_…` both mutants killed, nothing noticed; `cargo_is_called_…` every second line empty,
the variable that was not set; `the_real_cargo_builds_into_…` `elsewhere` exists; `rerun_sh_builds_…` "measured by the first" at the
second build; on 1.101.0 only, `rerun_sh_measures_…` prints `engine 1`, and `the_real_cargo_builds_each_mutant_…` gives the fates of
the gate.

**The diagnosis's scripts, run again** (`repro.log`): the same fates as its table for 1.99.1 and 1.101.0, the false "killed" of
`M-HARMLESS` after one step of the clock included. 1.100.0 is not installed and was not run.

## The fork: whole directory or `cargo clean -p`

What the runner does for `M-PAY-EQUAL-IS-MISSED`, by hand in a copy of the sources (`cost2.sh`): remove, build both packages, run
the named test, remove. Means of three rounds, seconds; the machine was shared, so rounds differ (range of the build in brackets).

| Cargo | Way | remove | build | crates built | test | remove | one mutant | 52 mutants |
|---|---|---|---|---|---|---|---|---|
| 1.101.0 | whole directory (as built) | 0.2 | 34.6 (33.2 to 35.8) | 37 | 0.5 | 0.3 | **35.5** | **30.8 min** |
| 1.101.0 | `cargo clean -p` of the two | 0.3 | 29.9 (29.1 to 30.8) | 2 | 0.5 | 0.3 | **31.0** | **26.9 min** |
| 1.101.0 | Cargo's records of the two by path | 0.0 | 30.5 (29.9 to 31.4) | 2 | 0.5 | 0.2 | 31.2 | 27.1 min |
| 1.99.1 | whole directory | 0.3 | 37.6 (33.3 to 40.5) | 37 | 0.5 | 0.3 | 38.6 | 33.5 min |
| 1.99.1 | `cargo clean -p` | 0.3 | 30.0 (27.8 to 33.9) | 2 | 0.5 | 0.3 | 31.1 | 27.0 min |
| 1.99.1 | Cargo's records by path (the code before) | 0.0 | 30.3 (28.2 to 34.2) | 2 | 0.5 | 0.0 | 30.8 | 26.7 min |

- The 35 dependencies cost about 4.5 s of a mutant's 35 on 1.101.0 (about 4 minutes over the list); 30 s go to the two packages,
  whichever way.
- Not in the totals: the baseline, about 14 minutes either way (command 8: 875 s, of which one mutant is about 35). The totals are 52
  times one mutant whose test takes half a second. Other named tests take longer, two mutants have a second test, and the whole list
  was not run.

What `cargo clean -p nc-gym-card -p nc-gym-card-oracle` does (`clean-p.sh`, over the small workspace), the same on both:

| Situation | Exit | Says |
|---|---|---|
| Both built | 0 | `Removed 109 files` (1.101.0), `Removed 102 files` (1.99.1) |
| Nothing built, or cleaned already | 0 | `Removed 0 files` |
| No target directory | 0 | `Removed 0 files` |
| Built in the release profile only | 0 | `Removed 0 files`; the release output stays |
| A name that is no package, alone or beside a real one | 101 | `did not match any packages`; nothing is removed |

After it, with every build dated an hour ahead, a source changed since was built again, also with `build.build-dir` elsewhere. Without
it the old program answered. So it has the property that matters on both, and it is silent (exit 0) when it finds nothing, as fork 1
assumed.

**What `clean -p` would need changed:** §11.2 (the paragraph *Each mutant is built from nothing*) and its Decisions row; 1150, 1152 and
841 reworded; a method on the `Cargo` trait, with `ProcessCargo` and the three scripted Cargos of the tests; `no_build_…` and
`a_target_directory_…` rewritten around that method; a decision whether `Removed 0 files` is an error, which means reading Cargo's
text. The pinned variables (1151) and `rerun.sh` stay. **Whole directory:** nothing.

**Recommendation:** keep the whole directory. It costs about 4 minutes in 45 and needs neither a list of packages nor Cargo's text.

## Plants, run

`target/logs/plants.py` applies each to the clean tree, runs `mutants::` and `evidence::rerun_sh`, and restores with
`git checkout -- .`. No plant was committed. All 17 were caught, on 1.101.0. The number is the line of the assertion that failed.

| Plant | Failed |
|---|---|
| 1 `forget_builds` does nothing | `no_build_…` 939, `a_target_directory_…` 959, `the_real_cargo_builds_each_mutant_…` 1090 |
| 2 no removal after putting back | `no_build_…` 940 (the program is still there), `a_target_directory_…` 963, `the_real_cargo_builds_each_mutant_…` 1093 |
| 3 failed removal ignored after applying | `a_target_directory_…` 959 (case `none`) |
| 4 failed removal ignored after putting back | `a_target_directory_…` 963 |
| 5 the judged mutant listed as untried | `a_target_directory_…` 961 (case `ONE`), `no_mutant_is_tried_on_a_copy_…` 892 |
| 6 removal before the source is put back | `a_target_directory_…` 966 |
| 7 `CARGO_TARGET_DIR` not set | `cargo_is_called_…` 1029, `the_real_cargo_builds_into_…` 1104 |
| 8 `CARGO_BUILD_BUILD_DIR` not set | the same two |
| 9 `rerun.sh`: directory not removed | `rerun_sh_builds_…` 324 ("measured by the first"), `rerun_sh_measures_…` 354 (`engine 1`) |
| 10 `rerun.sh`: `CARGO_BUILD_BUILD_DIR` not set | `rerun_sh_builds_…` 315 (no program to run), `rerun_sh_measures_…` 355 |
| 11 `rerun.sh`: whole target directory removed | `rerun_sh_builds_…` 326 |
| 12 to 17 `rerun.sh`: no `--release`; another package; revision; compiler; working directory; no `--results` | `rerun_sh_builds_…` 318, 318, 321, 321, 323, 322 |

The old body of `forget_builds` is command 1: the first place passes, the second fails. Plants 9 and 10 were repeated on the test as
corrected; their lines are those of the head.

## Where the blind commits were wrong

1. **B (`60f0be6f`), corrected by `e406dc96`.** 674 says "or Cargo's configuration files", C marked it `[x]`, and no test ran
   `rerun.sh` with such a file. `rerun_sh_measures_…` now has a `build-dir` in
   `.cargo/config.toml` and requires it unused. With the script of `f37b083` it fails on both cargos, at the head it passes on both.
   So command 2 with today's tests would show six failures and not five.
2. **`775f8e72`, corrected by `9b1ac1fd`.** B-096 and B-097 cited cargo 1.100.0, and B-096 a toolchain name `+1.101.0`. Nothing in this
   lane ran 1.100.0. The entries now name 1.99.1 and 1.101.0 and give 1.100.0 as what Cargo's documentation says
   (`cargo/reference/build-cache.html`). B-097 was "over a throwaway crate"; it is now shown over the sources of `f37b083`
   (`b097.log`, `b097-same-revision.log`), its claim about the revision included.
   "Passes with 1.99.1" in B-096 was seen at `60f0be6f`, where the code is that of `f37b083` and the test differs in its `@spec` only.
3. **The plant table above, one line.** Dropping `CARGO_BUILD_BUILD_DIR` from `rerun.sh` does not reach the assertion that
   `intermediate` does not exist: the scripted cargo finds its old build there and makes no program, so line 315 fails first. The
   assertion is harmless and no plant shows it alone.

The design, the requirement lines and the code (A, C) stand as written. The markers of 674, 841 and 1150 to 1153 and the status `fixed`
of B-096 and B-097 are true: a test holds each, seen to pass here.

## The final head

`9b1ac1fd`, clean tree. `cargo test -p nc-gym-card -p nc-gym-card-oracle` on 1.101.0: exit 0, 2481 passed, 0 failed, 17 ignored, 35 targets, 950 s
(`9-head-1.101.log`). `cargo +1.99.1 test -p nc-gym-card --test proof-evidence`: exit 0, 114 passed, 0 failed, 3 ignored
(`9-head-1.99.log`). Command 8 and the measurements were made at `775f8e72`; the code has not changed since.

Not run: the whole list of 52 mutants; `rerun.sh` over this workspace (it rewrites `RESULTS.md`); any cargo 1.100; the two card-year
packages' whole suite on 1.99.1.

## For Julian: `AGENTS.md`, *Target directory*

`rm -rf target/release/build/nc-cli-*` is there because a target directory shared by several worktrees keeps the C operators that
`nc-cli`'s build script compiled in another worktree. Tried with two copies of the sources over one target directory, the second with
a C file that does not compile (`nc-cli.sh`, `nc-cli.log`):

- Without a removal the second copy builds with exit 0 on both cargos, so it uses the first one's C code. The hazard is real.
- 1.99.1: the directories are `build/nc-cli-<hash>`; after the advised command the C error appears.
- 1.101.0: they are `build/nc-cli/<hash>`; the pattern matches nothing, `rm -rf` says nothing, and the build ends with 0 and the
  other worktree's C code.
- `cargo clean --release -p nc-cli` makes the C error appear on both.

Proposed for the sentence: "check the build log, not the binary's presence, and clear stale output with
`cargo clean --release -p nc-cli`." `AGENTS.md` is not edited.
