MERGE

# Findings (1 to 5 written before reading `out/gate-27-dec/MUTANTS.md`, which changed none of them)

No BLOCKING finding.

1. Not blocking. The test `the_real_cargo_builds_into_the_copy_whatever_its_configuration_says` is weaker when the
   test run itself has `CARGO_TARGET_DIR` set: the cargo under test inherits it, and dropping `.env("CARGO_TARGET_DIR", ..)`
   is then not seen by this test. `cargo_is_called_in_the_copy_..` still catches it.
   Shown by plant M8 with `CARGO_TARGET_DIR=$PWD/target/t1991 cargo +1.99.1 test -p nc-gym-card --test proof-evidence -- mutants::`.
2. Not blocking. No test holds that `rerun.sh` stops when its directory cannot be removed: `rm -rf "$build" || true` (R4)
   passes every test on both toolchains. The code is right (`set -e`; toy probe c: exit 1, nothing measured).
3. Not blocking. No test holds that the removal does not follow a symbolic link: `forget_builds` over
   `target.canonicalize()` (M10) passes every test. The code is right (std removes the link itself; probes below).
4. Not blocking. "The target directory" in 674 is `$CARGO_TARGET_DIR`, else `./target`. A `build.target-dir` in a
   configuration file is not followed, and the line does not say so: `rerun.sh` then builds in `./target/rerun` (toy probe e).
   Safe, and better than before, when the script would have run whatever lay in `./target/release`.
5. Not blocking. With a `build.target` triple configured `rerun.sh` ends with 127, no such file (toy probe f). It is loud,
   and the handover says so; neither design nor script does.
6. Not blocking. Two `rerun.sh` at once: the second removes the first one's directory during its build or before its
   `exec`. By reading only. The handover names it; it fails loudly or runs a build of the same tree.

Scripts and logs named below: `/home/julian/Projects/nanocrick-mutants-inspect/target/logs/`.

# The six questions

1. **Design and lines: right.** Current intent, no cargo-internal path as mechanism. `cargo clean -p` is turned down for
   true reasons (exit 0 when it finds nothing; a list of packages) and its advantage, the kept dependencies, is stated.
   Only finding 4 is an imprecision.
2. **Code: no way found for a stale build to answer, nor for the removal to leave the copy.**
   - The suite removes `<scratch>/copy/target`, a path of its own making; it takes nothing from the environment or a
     configuration. The copying skips `target` and follows links, so it makes no link there.
   - Temporary tests over `run_mutants` (`probe.rs`): the copy's `target` a link to a directory outside, and a link deep in it:
     links gone, outside files intact. A read-only directory in it: M-ONE and M-TWO broken, exit 1.
   - Real suite with `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` naming directories outside: `attack mutants --case
     M-PAY-EQUAL-IS-MISSED` (`e2e.sh`): killed, exit 0; both outside directories never made; the checksum over path, size and time of
     every file in the user's `target` (but `target/tmp` and my logs) the same before and after; copy removed.
   - A killed suite leaves its copy in `target/tmp`; the next one discards it before copying (by reading: `Scratch::prepare`,
     `copy_workspace`).
   - `rerun.sh`, real cargo, small workspace, both toolchains (`rr.sh`, `rr.log`): `target/rerun` a link outside (link gone,
     outside intact); `target` a link; unremovable (exit 1, nothing measured); `CARGO_TARGET_DIR` relative with a space, empty, with a
     trailing slash; `target-dir` and `build-dir` in configurations in and above the workspace and `CARGO_BUILD_TARGET_DIR`; triple;
     compile error (exit 101, old program not run); other programs in `target` kept. Files dated an hour ahead: always the new engine.
   - Real `rerun.sh --runs 3 --max-load 100` in a throwaway clone at 9b1ac1fd: exit 0, revision `9b1ac1fd5a2e+` and
     rustc 1.101.0 in its RESULTS.md (the `+` is from my untracked target directories). Not in any worktree.
3. **Tests: each changed line has one that fails when broken**, on both toolchains; plants below.
4. **Gate at 9b1ac1fd, 1.101.0: exit 0**, 35 targets, 2481 passed, 0 failed, 17 ignored (`gate.log`). `proof-evidence` on 1.99.1:
   114 passed, 0 failed, 3 ignored (`e1991.log`). The named real-cargo test passes in both.
5. **BREAKS.md: true where tried.** B-096's command at f37b083 fails on 1.101.0 with the fates it states and passes on 1.99.1.
   B-097's steps: 1.101.0 exit 0 with nothing compiled, 1.99.1 exit 101 at the error; with another `CARD_YEAR_REVISION`, 1.101.0
   compiles `nc-gym-card` alone, over a broken engine source. 1.100.0 is cited as documentation, which does say so
   (`cargo/reference/build-cache.html`). B-017 and B-051 are right. The ids and lines 1150 to 1153 are on no other local or
   fetched branch.
6. **Boundaries held.** `git diff --stat f37b083 9b1ac1fd -- crates conformance AGENTS.md CLAUDE.md` is empty.

# Plants (`plants.py`, `plants.log`), each on 1.101.0 and 1.99.1, over `mutants::` and `evidence::rerun_sh`

| Plant | Result |
|---|---|
| M1 `forget_builds` does nothing; M2 its old body; M3 removes only `target/debug` | caught, both |
| M4 no removal in `put_back`; M9 none after applying | caught, both |
| M5, M6 a failed removal ignored after applying, after putting back | caught, both |
| M7 no `CARGO_BUILD_BUILD_DIR`; M8 no `CARGO_TARGET_DIR` | caught, both (M8 by one test instead of two in the 1.99.1 run, finding 1) |
| M10 removal follows a link | **not caught**, both (finding 3) |
| R1 no `rm`; R2 no `CARGO_BUILD_BUILD_DIR`; R3 `rm` of the whole target; R5 runs `target/release`; R6 only `.fingerprint` | caught, both |
| R4 a failed `rm` ignored | **not caught**, both (finding 2) |

M1, M4 to M8, R1 to R3 repeat plants of the handover, with the results it gives.

# A side effect of this inspection on the machine

At 11:02:56 on 28 December my first end-to-end run installed the component `rust-src` into the `stable` toolchain. I had set
`CARGO` to the toolchain's own binary, past rustup's proxy, so `rustc` obeyed `rust-toolchain.toml` in registry crates (proc-macro2,
quote, thiserror), which ask for it. That run ended "does not compile" (`e2e.log`), a fault of my set-up and not of the lane; without
the override it passed. The compiler is unchanged (1.101.0). Not undone, since another agent uses the toolchain:
`rustup component remove rust-src` undoes it.

# Not checked

- The other 51 mutants of the real list, and any mutant of it on 1.99.1.
- The whole card-year gate on 1.99.1 (only `proof-evidence`); the whole-workspace gate.
- Any cargo 1.100; a real step of the wall clock (file dates stood in for it), so also B-096's "by hand, with one step of the clock".
- B-017's WSL2 clock figures and B-051's reproduction at `1d54da5`.
- The handover's measurements of cost, and its proposal for `AGENTS.md`.
- A suite killed with SIGKILL, and two `rerun.sh` at once: by reading only.

Worktree clean at 9b1ac1fd; no plant was committed.
