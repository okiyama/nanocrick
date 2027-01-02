# O6: the oracle of rules version 6 — state

**Head `eddd4645` on `cc/v6-oracle`** (worktree `~/projects/nanocrick-v6-oracle`, clean; `cc/v6` at `a3964d8f` is merged in; `9df4fb09`, which the world lane merged, is an ancestor, and nothing under it was rewritten). Not pushed. The whole oracle suite at this head: 704 tests, 0 failed, in a slot and with the machine alone from a clean build. The late work list is done; `FOR-INSPECTOR.md` says what to doubt. The second agent did not stop for context.

## Signatures (fixed; for the world lane G6 and the comparison lane X6)

```rust
pub struct Params {
    pub accounts: u32, pub start_day: u32, pub days: u32, pub approvals: u32, pub issuers: u32,
    pub rules_version: u32, pub run_tag: u64,
    pub late_fee_first: u32, pub late_fee_repeat: u32, pub hold_days: u32,
    pub standin_timer_ms: u32,   // STANDIN_TIMER_MS;   not read at R <= 5
    pub standin_max_amount: u32, // STANDIN_MAX_AMOUNT; not read at R <= 5
    pub standin_day_sum: u32,    // STANDIN_DAY_SUM;    not read at R <= 5
    pub standin_day_count: u32,  // STANDIN_DAY_COUNT;  not read at R <= 5
}
impl Model {
    /// For tests alone (proof-design §9.1): goes on from the bytes `slots()` gave after the accepted
    /// CHECKPOINT whose `sequence_id` is `epoch`. Err: parameters `new` refuses; a length other than slot_count × 64.
    pub fn from_table(params: &Params, slots: &[u8], epoch: u64) -> Result<Model, String>;
}
```

`Params` has no `Default`; every literal needs the four fields. **`nc-gym-card` (`gym/card-year/src`, not mine, not opened) does not compile against this oracle until its `Params` literals get them.** `Model::new` accepts `rules_version` 1 to 6; it judges the four after `HOLD_DAYS`, in the order above, and the number of slots last. The three commits after `9df4fb09` change tests only: no public item and no rule.

## Commits

`8996f5bb` interface · `dcf7bdc1` merge of `cc/v6` · `29191cc1` tests alone · `d3ff90b7` three test corrections · `deae5b55` plan · `9505555d` record and legs · `dc91864c` settle · `f7f317d8` `from_table` · `9df4fb09` drawn streams spread over the days · `d07ba746` the unit tests of the earlier lines run again at 6 · `bc5cd27c` the tests through the interface run again at 6 · `eddd4645` the relations at a barrier (STANDIN-076 to 085).

## Runs (logs under `NOTES/out/v6/O6/logs/`)

First agent:
- Red, tests alone (`29191cc1`): `red-tests-alone.log`, 92 of 96 fail. First run of the rules: `green-0-three-test-mistakes.log`, 471 passed, 3 failed, all three mistakes of tests (`d3ff90b7`). `green.log` (`9df4fb09`): 474 passed.
- Plants (`plants.txt`, `plants/NAME.log`, `plant-diffs/`): 74 plants, 74 red, 0 silent. `final-exclusive.log`: 474 passed, exit 0.

Second agent:
- `commits/summary.txt` and `commits/<commit>.log`: `deae5b55`, `9505555d`, `dc91864c` each built in a scratch clone with an empty target and run in a slot: all build; 388/86, 424/50, 460/14 passed/failed; every failure is a test of version 6 in `standin` or `standin_lines` whose rule a later commit brings; the 378 old tests pass at each. The two commits below the head were checked the same way (`logs/commits/summary.txt`; the first three are in `summary-first-three.txt`): `d07ba746` 545 passed, 0 failed; `bc5cd27c` 702 passed, 0 failed.
- `late/wave1/`: first run of the 265 twins (701 passed, 40 failed, all twins) and of 166 plants, before the three `runs_at_6` places. `late/wave2/`: 704 passed, 0 failed; 19 plants against every test of version 6.
- `late/baseline.log`, `late/barriers.out`, `late/plants/NAME.log` (head `eddd4645`, built by `late/build-wave.sh` into `~/projects/cy-scratch/o6p.g9Zr`): 704 tests, 0 failed; 169 plants: 167 red, none silent; the two canaries leave every twin green.
- `final-exclusive-2.log` (`late/final-run2.sh`): the suite with the machine alone from `cargo clean`, head `eddd4645`, tree clean: 704 passed, 0 failed, 18 programs with the doc-tests, exit 0, alone from 03:34:56 to 03:35:34 on 2 January, clock log `back 0` before and after.

Commands (second agent; all under `NOTES/out/v6/O6/late/`): twins `perl gen_at6.pl REPO/gym/card-year/oracle candidates.tsv exclude.tsv`; plants and suite `build-wave.sh REPO` (needs a new empty directory named in `plants-dir.txt`; builds only); run them `~/projects/slot.sh timeout 570 slot-job.sh REPO`, or `drive.sh REPO` until all have run; marks `perl gen_marks2.pl > rows` and `assemble-marks.sh`; a commit by itself `commits.sh COMMIT…`. First agent's commands: see `run-built.sh`, `plants.sh`, `gen_marks.sh`, `gen_standin.py`, `count_page.py`.

## Lines

- First part of `MARKS.txt` (87 rows, 77 lines): STANDIN-001 to 005, 008 to 024, 026 to 075; PROOF-597, 1353, 1354, 1355, 1377.
- Second part (209 rows): the 170 owed lines, PROOF-1065, 1067, 1205, 206, PROOF-207 (proved again: yes), STANDIN-025, STANDIN-076 to 085.
- Of the 170: 165 held by an old test run at 6 with a red plant; 2 (SETTLE-049, LIMIT-015) by a test of version 6 that cites them now; 3 (SETTLE-009, 057, 058) are not lines of version 6 and go to J6a. None by reading alone.
- Not the oracle's: STANDIN-006, 007, 086 to 091 (manifest, checker); STANDIN-025 binds the encoder (G6); the oracle's CRC and its tests' encoder have a plant each.

## Decisions

- The four parameters are refused after `HOLD_DAYS`, in the order of `stand-in-design.md` §2, slots last (U-1 of `FOR-INSPECTOR.md`; not settled beyond what was built).
- `from_table` refuses parameters that `new` refuses and a table of another length; proof-design §9.1 has no sentence for it, so PROOF-1380 and 1381 are proposed in `FOR-INSPECTOR.md` (U-2) and not written. No commit touches the proof leaf.
- The old tests' "version nobody knows" is 25 where it was 6 (five places, names unchanged), as row X2 of `approval-life-examples.md` has it.
- An old line is shown at 6 by running its old test at 6 (`at_version_6`), not by a new test; 37 old tests that pin what a later version changed have no twin (`late/exclude.tsv`).

## Breaks

- O-1, examples page, S64: written as a full entry in `FOR-INSPECTOR.md`, with the sentence proposed. Not in `BREAKS.md` (the number and the rules leaf are not mine).

## Said because the brief asks

- By accident, first agent: `pgrep -af light.sh` printed other lanes' command lines; `git show 2af7f04b` printed one changed line of `gym/card-year/src/proof/compare/payments/tests/expiry.rs`; the merge's stat named `third-model/stand-in/standin_docs.py`. Second agent: `pgrep -af slot.sh` and `pgrep -af flock` printed other lanes' command lines (two test names of `nc-gym-card`, `--world expiry`, scratch paths). None held a rule.
- Never more than two runs of this lane waited or ran at once. The second agent ran no Python. One command of the second agent was refused by the harness (a script with `rm -rf` of its own new scratch directory); it was rewritten without the deletion, which was not needed.
- `nc-gym-card` does not compile against this oracle until its `Params` literals name the four fields.

## Files beyond my own

The 17 oracle files of versions 1 to 5: four `standin_*: 0` lines in their `Params` literals (first agent); `new_model` for `Model::new`, a module `version_6` at the end, and three places with `runs_at_6()` (second agent). All under `gym/card-year/oracle/`; nothing outside it in any commit.

## Left on disk

`~/projects/cy-scratch/o6p.g9Zr` (244 MB: the logs and diffs of the plants, whose programs were deleted as each had run, and `suite/`, the build of the head that the slot run used), `~/projects/cy-scratch/o6c.Hwx4` (226 MB) and `~/projects/cy-scratch/o6c.S7gY` (the clones of the commit checks). All three are mine and can go; I did not delete them, because the harness refused a deletion under that directory once.

## Not verified

- The 37 old tests without a twin were classified by their first failing assertion only.
- The first agent's 74 plants were not run again at `eddd4645` (no rule changed).
- No plant reaches VS5's own assertion before VS6's.
- Nothing was run against `nc-gym-card`; no whole card-year leg.
