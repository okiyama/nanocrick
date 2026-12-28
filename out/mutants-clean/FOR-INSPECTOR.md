# For the inspector: `cc/mutants-clean`

Worktree `/home/julian/Projects/nanocrick-mutants-clean`, base `f37b083`. **Nothing here has been compiled or run.** The
machine was not ours; everything below is by reading. `bash -n` accepts `rerun.sh`, and a Python script (not the
repository's own test) found the ids of `BREAKS.md` consecutive, the nine fields present in the four entries touched, and
their guards naming existing tests.

| Phase | Commit | What changed |
|---|---|---|
| A design, lines | `22839760` | `proof-design.md` §11.2 (new paragraph *Each mutant is built from nothing*), §12.2 (`rerun.sh`), two Decisions rows. `proof-specs.md`: new 1150, 1151, 1152 (mutants), 1153 (`rerun.sh`); 674 and 841 reworded |
| B failing tests | `60f0be6f` | `tests/proof-evidence/mutants.rs`, `tests/proof-evidence/evidence.rs` |
| C code | `1a8b22c7` | `src/proof/mutants.rs` (`forget_builds`, `ProcessCargo::command`), `rerun.sh`, markers to `[x]` |
| BREAKS | `775f8e72` | B-096, B-097 new; B-017, B-051 corrected |

B-051, B-096 and B-097 name commit `1a8b22c`. If C is amended, those three places follow. The markers `[x]` in C and the
status `fixed` of B-096 and B-097 are true only once the commands below have passed.

## What the repair is

- Mutants: the copy's `target` is removed whole after a mutant is applied and after the source is put back. Each cargo call
  gets that directory as `CARGO_TARGET_DIR` and as `CARGO_BUILD_BUILD_DIR`.
- `rerun.sh`: builds in `<target>/rerun`, removed whole first, both variables set for the build, and runs the program there.

## Forks settled

1. **Whole directory, not `cargo clean -p`** (the diagnosis proposed the latter). Cargo's own documentation (installed with
   the toolchain, `cargo/reference/build-cache.html`) calls the layout of the build directory internal and subject to
   change, and says that it changed in 1.100.0. Removing a directory we own needs no knowledge of it, no new cargo call, no
   new method on the `Cargo` trait, no lock file and no network, and a failure is an I/O error. `clean -p` ends with 0
   when it finds nothing (**from memory; command 7 checks it**), so a step without effect would again be silent.
   **Price: the dependency tree is compiled for each of the 52 mutants. Not measured; command 7 measures it.** The only figure
   I found is in a test's text: 28 mutants in 1,241 s on a busy machine, about 44 s each. If the price is too high, the way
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
- The configuration-file half of 674 is held only through the mutants' real-cargo test of the same variable.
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

## Results of the run (second agent, 27 December, in progress)

- Command 1, `60f0be6f`, 1.101.0: exactly the seven fail, each at the assertion it was written for. 61 passed, 2 ignored.
- Command 2, `60f0be6f`, 1.99.1: exactly the five fail. 63 passed, 2 ignored.
- Command 3, head `775f8e72`, 1.101.0: 68 passed, 0 failed, 2 ignored. Command 4: passes. Command 6, 1.99.1: 68 passed, 0 failed.
- `cargo clean -p`, 1.101.0 and 1.99.1 alike: exit 0 and "Removed 0 files" with nothing built or no target directory;
  exit 101 for a name that is no package, and then nothing is removed; after it a source older than the last build is built
  again, also with `build.build-dir` elsewhere.
- B-097 reproduced over the real sources of `f37b083`: 1.101.0 exit 0, only `nc-gym-card` compiled, the program carries the new
  revision and the old engine; 1.99.1 stops at the error.
- Command 7, three rounds each on the awake machine (`target/logs/cost2-1.101.log`, `cost2-1.99.log`), removal, build, named
  test, removal: 1.101.0 whole 35.5 s, `clean -p` 31.0 s; 1.99.1 whole 38.7 s, `clean -p` 31.1 s for each mutant.
- Commands 5, 8 and the plants (`target/logs/plants.py`): running.
