# O6: the oracle of rules version 6 — state

**Version 6 is committed on `cc/v6-oracle`: head `9df4fb09`** (worktree `~/projects/nanocrick-v6-oracle`, clean; `cc/v6` at `a3964d8f` is merged in). G6 can merge it. The whole oracle suite at this head, in a slot, debug: 17 programs, 474 tests, 0 failed (`logs/green.log`). **Stopped here for context**: the work list of `LINES-BY-LANE.md` (170 lines of evidence, 5 held lines, PROOF-207 again) is not begun; see "Next step".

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

`Params` has no `Default`; every literal needs the four fields. **`nc-gym-card` (`gym/card-year/src`, not mine, not opened) does not compile against this oracle until its `Params` literals get them.** `Model::new` accepts `rules_version` 1 to 6; it judges the four after `HOLD_DAYS`, in the order above, and the number of slots last.

## Commits

`8996f5bb` interface · `dcf7bdc1` merge of `cc/v6` · `29191cc1` tests alone · `d3ff90b7` three test corrections · `deae5b55` plan · `9505555d` record and legs · `dc91864c` settle · `f7f317d8` `from_table` · `9df4fb09` drawn streams spread over the days.

## Runs (logs under `NOTES/out/v6/O6/logs/`)

- Red, tests alone (`29191cc1`): `red-tests-alone.log`, 92 of 96 fail; 83 panics say "rules_version is 6, none of 1, 2, 3, 4 and 5". Green before any rule: S43, `a_rules_version_above_6_is_refused_by_name`, and the two tests of versions below 6.
- First run of the rules: `green-0-three-test-mistakes.log`, 471 passed, 3 failed, all three mistakes of tests (`d3ff90b7`). All 69 examples green at this first run.
- `green-1-a-reach-threshold.log` (`f7f317d8`): 473 passed, 1 failed (a count in my drawn test).
- `green.log` (`9df4fb09`): 474 passed, 0 failed. New tests: 84 in `standin`, 12 in `standin_lines`; old: 378, names unchanged.
- Plants (`plants.txt`, `plants/NAME.log`, `plant-diffs/`): 74 plants, 74 red, 0 silent.
- `final-exclusive.log` (`final-run.sh`): the suite with the machine alone from a clean build, head `9df4fb09`, tree clean, 2027-01-02 00:40: 474 passed, 0 failed (18 programs with the doc-tests), exit 0, clock log `back 0`.

Commands: build `nice -n 10 cargo test -p nc-gym-card-oracle --no-run` (with `CARGO_BUILD_JOBS=4`); run what is built in a slot `~/projects/slot.sh timeout 570 NOTES/out/v6/O6/run-built.sh ~/projects/nanocrick-v6-oracle NOTES/out/v6/O6/logs/x` (needs `target/g/READY` or `target/plants/READY`); plants `bash NOTES/out/v6/O6/plants.sh ~/projects/nanocrick-v6-oracle [NAME…]`; marks `bash NOTES/out/v6/O6/gen_marks.sh`; page `~/projects/light.sh python3 NOTES/out/v6/O6/gen_standin.py REPO` and `count_page.py REPO`.

## Lines

- Done, each with a test and a red plant (`MARKS.txt`, 87 rows for 77 lines): STANDIN-001 to 005, 008 to 024, 026 to 075; PROOF-597, 1353, 1354, 1355, 1377.
- Open: STANDIN-025 (bytes and CRCs compared in `s45_known_bytes`, no plant); STANDIN-076 to 085 (no test); PROOF-1065, 1067, 1205, 206 (held by O6 in `LINES-BY-LANE.md`, not read); PROOF-207 to prove again; the 170 lines of section 4 with O6 in the column "oracle" (LIMIT 36, SETTLE 34, WIRE 27, LIFE 26, STMT 25, AUTH 12, INV 10): the oracle's tests of versions 1 to 5 pass at this head, but none of them was shown at `R` = 6 and none has a plant.
- Not the oracle's: STANDIN-006, 007, 086 to 091.

## Decisions

- The four parameters are refused after `HOLD_DAYS`, in the order of `stand-in-design.md` §2, slots last (proof-design §9.1 names the table of rules-design §2.1, where they are not).
- `from_table` refuses parameters that `new` refuses and a table of another length; no line says so (candidate for PROOF-1380, not written).
- The old tests' "version nobody knows" is 25 where it was 6 (five places, names unchanged), as row X2 of `approval-life-examples.md` has it.

## Breaks

- O-1, examples page, S64: the sentence says request 1 "needs `standin_sum`" after the resumption; it is 30,001 > `STANDIN_MAX_AMOUNT` 20,000 and is declined whatever the sum. The table is right.

## Said because the brief asks

- By accident: `pgrep -af light.sh` printed other lanes' command lines (a fragment of a third-model check, names of `src/` paths); `git show 2af7f04b` printed one changed line of `gym/card-year/src/proof/compare/payments/tests/expiry.rs`; the merge's stat named `third-model/stand-in/standin_docs.py`. None held a rule of version 6.
- Small inline `python3` edits of my own files ran outside `light.sh`. Three slot runs of mine waited one after another, never more than two at once.
- `nc-gym-card` does not compile against this oracle until its `Params` literals name the four fields.

## Files beyond my own

The 17 oracle files of versions 1 to 5 whose `Params` literals got four `standin_*: 0` lines; of these `tests/approval_life.rs`, `tests/late_fee.rs`, `tests/payments.rs` and `src/state_tests.rs` also take 25 as the unknown version.

## Next step

The work list: `bash NOTES/out/v6/lines_by_lane_check.sh --lane O6`, read sections 3, 4, 6 and 9 of `LINES-BY-LANE.md`; for each owed line find the oracle's test of versions 1 to 5 that defends it, run it at `R` = 6 (most tests take the version from one `Params` literal or a loop `1..=5`), add a plant to `plants.sh` and a row to `MARKS.txt` with "proved again" where the line names no version.

## Not verified

- The three source commits `deae5b55`, `9505555d`, `dc91864c` were not built one by one.
- `MARKS.txt` marks no row as "proved again": PROOF-207 and the owed lines are not done.
- Nothing was run against `nc-gym-card`.

## Second agent (from 2 January, 00:43): in progress — read this first if I stopped without rewriting this page

Uncommitted in the worktree (builds; not yet run green):
- `oracle/tests/at_six/mod.rs` and `oracle/src/at_six.rs` (test code only): `at_version_6(test)` runs an old test with every
  model of versions 1 to 5 made at version 6 (`HOLD_DAYS` 3,660 and fees 0 where the old version had none, the four
  stand-in parameters at their defaults). Old test files: `Model::new(` became `new_model(`, `Plan::derive(` became
  `derive(`, `apply_tick`/`last_statement` of the unit tests take `at_6(&params)`. Outside `at_version_6` nothing changes.
- A module `version_6` at the end of each old test file, written by `late/gen_at6.pl` from `late/candidates.tsv`
  (every old test that cites an owed or held line: 265) minus `late/exclude.tsv` (tests that cannot pass at 6, with reasons).
Scripts under `NOTES/out/v6/O6/late/`: `spec_map.pl` (test -> cited ids), `gen_at6.pl`, `plant-lib.sh` + a plant list
(`plants-late.sh`) + `run-plants2.sh` (build plants free, run in a slot), `commits.sh` (item 5), `run-bins.sh`.
Plan: run the twins -> exclude the ones that fail for a reason of the text -> canary plant (a model below version 6
panics: every twin must stay green) -> one plant per owed line, red in a twin that cites it -> MARKS.
Found so far: RULES-SETTLE-009, 057 and 058 say "R is 3 or lower" / "4 or lower": they ask nothing at version 6
(LINES-BY-LANE lists them as open-ended); their forms for 6 are LIFE-009, STANDIN-072 and LIFE-026.
