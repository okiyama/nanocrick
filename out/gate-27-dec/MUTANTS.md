# The failing mutants test at `f37b083` on cargo 1.101

`mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`

## Cause

`forget_builds` (`gym/card-year/src/proof/mutants.rs:524`) makes cargo rebuild by deleting
`target/<profile>/.fingerprint/nc-gym-card-*`. From cargo 1.100.0 that directory does not exist: fingerprints
are in `target/<profile>/build/<package>/<hash>/fingerprint/`. A missing directory reads as "no entries"
(`ErrorKind::NotFound`), so the function deletes nothing and returns `Ok`. Cargo then decides by file times
alone. The test dates every output one hour ahead, so every source written afterwards looks old, nothing is
rebuilt, and the unmutated programs of the baseline answer for every mutant.

`M-NO-TEST` stays broken because no test called `nobody` exists in any build.

## Shown by hand

`mutants-repro.sh TOOLCHAIN [code|both|clean|none] [ahead|true|step]`, beside this file. It builds the tiny
workspace of the test and does the steps of `run_mutants` and `ProcessCargo` with the real cargo, outside the
repository (scratch `/home/julian/Projects/scratch-mutants/`). Fates are in the order M-KILLED, M-SECOND,
M-ELSEWHERE, M-SURVIVES, M-NO-RUST, M-NO-TEST, M-LAST: K killed, E killed elsewhere, S survived, B broken.

| cargo | what is removed | file times | fates |
|---|---|---|---|
| 1.99.1 | `.fingerprint/nc-gym-card-*` (the code) | an hour ahead | K K E S B B K (the test's expectation) |
| 1.100.0 | the code | ahead | S S S S S B S |
| 1.101.0 | the code | ahead | S S S S S B S (the failure, fate for fate) |
| 1.101.0 | the code | left alone | K K E S B B K |
| 1.101.0 | also `build/nc-gym-card{,-oracle}` | ahead | K K E S B B K |
| 1.99.1 | also `build/nc-gym-card{,-oracle}` | ahead | K K E S B B K |
| 1.99.1, 1.101.0 | `cargo clean -p` of both packages | ahead | K K E S B B K |
| 1.99.1 | nothing | ahead | S S S S S B S |

The `code` rows on 1.99.1 and 1.101.0 run the same steps; only the toolchain differs. The nanocrick
worktree's own `target/debug` has `build/nc-gym-card/<hash>/fingerprint` and no `.fingerprint`.

Ruled out: the machine's environment (no `~/.cargo/config*`, no `.cargo/` or `rust-toolchain` in the
worktree, no rustup override, no `CARGO*` or `RUST*` variables in my shell), the file system, `touch`, `find`
and a leftover scratch directory. All rows above ran on this machine and only the toolchain or the removal
changed the outcome.

The pass on the other cloud machine fits: its `out/card-year-next/suite.log` runs test binaries from
`target/debug/deps/`, the layout before 1.100. This laptop's log runs them from `target/debug/build/.../out/`.

## What it means for `card-year attack mutants`

- **While the wall clock only moves forward, the verdicts are right.** Each mutant is written after the last
  build began, so cargo sees it as newer (row "left alone"). The protection is missing, not the normal
  rebuild.
- **If the clock steps back during a run, the verdicts can be wrong, and some of them silently.** A mutant
  written "before" the last build is not built, and the program of an earlier mutant (or the unmutated one)
  answers. A stale unmutated program gives "survived", which is loud. A stale mutant A gives mutant B
  "killed" when B's named test is one A breaks: a false pass with nothing in the output to show it. If B
  names another test, its test passes, the tier fails on A and B is "killed elsewhere", which is loud.
- Shown: `mutants-repro.sh 1.101.0 code step` steps the clock once, after the first build. `M-HARMLESS`
  (3 to 30, which no test sees) is reported **killed**. With `code` on 1.99.1, or `both` on 1.101.0, it is
  reported survived.
- Exposure in the real list: 18 of the 52 mutants share a named test with another, and six pairs of
  neighbours do (for example `M-PAY-DUE-BEFORE-CREDIT`, `M-PAY-EQUAL-IS-MISSED`,
  `M-PAY-MINIMUM-CENT-HIGH`).
- All 52 mutants are in `gym/card-year/src/`, so the two packages are the ones that have to be rebuilt.
- Not run: the real suite over the real workspace (cargo in a nanocrick worktree was out of bounds).

## The same defect in `rerun.sh`

`rerun.sh:22` removes `release/.fingerprint`, which does not exist from 1.100 on. `rerun-repro.sh TOOLCHAIN`
repeats the reproduction of B-051 over a throwaway crate: 1.99.1 stops at the error, 1.100.0 and 1.101.0
exit 0 with stale output. `cargo clean --release` on 1.101.0 compiles the change. Its test
(`tests/proof-evidence/evidence.rs:290`) makes the old directories itself, so it passes on any cargo.

## Outside the card-year code

- B-017 is marked mitigated by scripts removing `target/*/.fingerprint/nc-gym-card-*`. From cargo 1.100 that
  removes nothing. Any session script that still does it is unprotected.
- `AGENTS.md` (Target directory) says to clear stale output with `rm -rf target/release/build/nc-cli-*`. The
  directory is now `build/nc-cli/`, which that pattern does not match. Read from the layout, not run.
- The reference WSL2 machine, the one whose clock steps back, is on 1.99.1. It loses the protection when it
  updates.

## The merge

Not implicated. `git diff origin/cc/card-year origin/claude/card-year-next` over `src/proof/mutants.rs`
changes only the import of `run_limited`, and `tests/proof-evidence/mutants.rs` does not differ. `71529fc` has
the same `forget_builds` and the same test, so it fails the same way here (by reading; not built).

## Proposed `BREAKS.md` text

The ids are placeholders. The format test wants consecutive numbers, so renumber them (B-096 and B-097 if
nothing lands first).

```
## B-NEW-mutants-1 From cargo 1.100 `attack mutants` no longer makes cargo rebuild, and a mutant can answer for another

- Class: harness
- Status: open
- Claim: every verdict of `card-year attack mutants` on a machine whose wall clock steps back (NC-GYM-CARD-PROOF-372)
- Found by: the workspace gate on native Linux with cargo 1.101.0, revision `f37b083`
- Reproduce: `cargo +1.101.0 test -p nc-gym-card --test proof-evidence mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`
- What happened: expected, `M-KILLED`, `M-SECOND` and `M-LAST` are killed and `M-NO-RUST` does not compile.
  Observed, all of them survived: the programs of the unmutated copy answered for every mutant. The same steps by
  hand pass under cargo 1.99.1 and fail under 1.100.0 and 1.101.0. With one step of the clock after the first
  mutant's build, a second mutant that no test sees, and that names the first one's test, is reported killed.
- Root cause: `forget_builds` removes `target/<profile>/.fingerprint/nc-gym-card-*`. From cargo 1.100 the
  fingerprints are in `target/<profile>/build/<package>/<hash>/fingerprint`. A missing directory counts as empty,
  so nothing is removed and nothing is said, and cargo goes by file times. A `build.build-dir` of the user's moves
  the fingerprints out of the copy's `target` with the same result, on 1.99.1 as well.
- Fix: none yet
- Guard: the test under Reproduce, which fails on cargo 1.100 or later; on an older cargo it passes

## B-NEW-mutants-2 From cargo 1.100 `rerun.sh` can again measure a program built from older sources

- Class: harness
- Status: open
- Claim: every number in `RESULTS.md`, as far as it names the revision it belongs to (NC-GYM-CARD-PROOF-674)
- Found by: following B-NEW-mutants-1 to the other place that removes fingerprints, revision `f37b083`
- Reproduce: after `cargo build --release -p nc-gym-card`: append `compile_error!("THE ENGINE SOURCE CHANGED");` to
  `crates/nanocrick-core/src/lib.rs`, date the file 10 hours back, then
  `rm -rf target/release/.fingerprint && cargo build --release -p nc-gym-card`
- What happened: expected, the build stops at the error. Observed with cargo 1.100.0 and 1.101.0 over a
  throwaway crate, it exits 0 with the older output; with 1.99.1 it stops at the error.
- Root cause: as B-NEW-mutants-1: the script names a directory that cargo no longer has. Its test makes that
  directory itself, so it cannot see this.
- Fix: none yet
- Guard: none
```

The `Reproduce` of the second entry has the steps of B-051; I ran them on a throwaway crate, not on the
nanocrick tree.

## Repair (described, not built)

A lane of its own under LID. All of it is card-year: no engine or conformance change.

**Recommended:** stop depending on cargo's private layout. Give the `Cargo` trait a call that runs
`cargo clean -p nc-gym-card -p nc-gym-card-oracle` in the copy with the copy's target directory, use it where
`forget_builds` is used, and treat a failed clean as an error (the mutant is broken, or the copy could not be
put back). In `rerun.sh`, `cargo clean --release` replaces the `rm -rf`.

- Design: `proof-design.md` §11.2 says that every mutant is built anew whatever the file times say. Change the
  `rerun.sh` paragraph near §12 and its row in Decisions.
- Requirement: a new line in `proof-specs.md` ("when a mutant has been applied or removed, the suite shall
  have cargo build both packages anew whatever the times of their files say"); reword PROOF-674, which names
  `release/.fingerprint`.
- Failing test: the existing real-cargo test already fails on 1.100 and later. For `rerun.sh`, replace the
  fabricated-directory assertion with one a real layout cannot satisfy by accident.
- Code: `mutants.rs` and `rerun.sh`; the scripted `Cargo` doubles in the tests need the new method.

The fork: the smaller alternative keeps `forget_builds` and also removes `<profile>/build/nc-gym-card` and
`build/nc-gym-card-oracle` (verified on 1.99.1 and 1.101.0). It is a few lines and will break silently again at
the next change of layout. It also needs `CARGO_BUILD_BUILD_DIR` set to the copy's target in
`ProcessCargo::command`, or a user's `build.build-dir` defeats it. `cargo clean -p` followed a relocated build
directory in my run (1.101.0).

## Not verified

- The repair against the repository's tests: nothing was built in a nanocrick worktree.
- The real `attack mutants` run under any cargo.
- `71529fc`: by reading only.
- The exact cargo of the cloud machine; its log shows only that it predates 1.100.
- That `cargo clean -p` is harmless to every scripted `cargo` in `tests/proof-evidence/mutants.rs`.
