# Notes for every payments lane (state of the side branch at 01:30)

Your worktree starts at `cc/card-year-pay` 29dc0dd. It holds:
- the **skeleton** of rules version 2 (every signature the designs declare; version 1 behaves as before);
- the **oracle's version 2, complete** (`gym/card-year/oracle/`, 165 tests pass): the reference model is real, not a stub;
- tonight's version-1 fixes of the proof part.

## From the skeleton's author
1. `src/ops` has no `todo!()` (a test of the operator declarations refuses stubs): the operators reject or drop a
   PAYMENT for now. Tests of version 2 behaviour there fail on their assertions.
2. `reserved_is_zero()` takes no version and judges version 1 for LEDGER and STATEMENT. Use `reserved(kind, 2)`
   where version 2 is meant.
3. `Rules::of(2)` panics until lane `world-params` writes the defaults. Until then build the payment settings by
   hand in your tests.
4. `year()` keeps its version-1 values until lane `world-params` re-tunes it.
5. The version-2 bodies of the `wire` module (PAYMENT codec, the new slot fields) are `todo!()` until lane `wire`
   lands. Write your tests against the signatures; I merge each lane into the side branch as it finishes and tell
   you when to `git merge --no-edit cc/card-year-pay`.

## Machine: disk and CPU are the limits tonight
- Run only your own test targets (`cargo test -p nc-gym-card --test <yours>` or `--lib <your module path>`), never
  the whole crate or the workspace. For the reply of STOP 2 also run `--test proof-matrix` once: it holds the
  committed goldens and the four pinned texts of version 1, the guard of "version 1 keeps every byte".
- `export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0;` and one cargo command at a time, as the lane page says.
- No release build, unless your dispatch names a release-scale test, and then only that test.
- After the test run you report, `rm -rf target/tmp` (test scratch; it is rebuilt on the next run).

## Things that are not yours to fix
- `tiers::a_failed_round_of_two_processes_started_at_once_is_marked_not_replayable` is ignored here; its fix is on
  another branch.
- A fix round is changing version-1 code in parallel, on another branch, at these places: `src/world/mutate.rs`
  (how the base stream is read: one read instead of two), `src/world/edited.rs` (the same), `src/world/check.rs`
  (property W16 gains one equation; a stale `FORK:` comment goes), and new tests for WORLD-235, 236 and 237 in
  `tests/world-params.rs`, `tests/world-gen.rs` and `tests/world-mutate.rs`. If one of these files is yours, keep
  away from those places; you merge that round when I tell you.
