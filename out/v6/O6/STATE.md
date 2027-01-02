# O6: the oracle of rules version 6 — state

**Version 6 is committed on `cc/v6-oracle`: head `9df4fb09`** (worktree `~/projects/nanocrick-v6-oracle`; `cc/v6` at `a3964d8f` is merged in). G6 can merge it. Last run of the whole oracle suite (head `f7f317d8`, slot, debug): 473 of 474 tests green, the one red a count of my own test that said a drawn stream had not reached enough stand-in approvals (99 found, 300 asked); `9df4fb09` changes that test only and its run is queued.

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

## Commands

- Build: `CARGO_BUILD_JOBS=4 cargo test -p nc-gym-card-oracle --no-run` (free).
- Run what is built, in a slot: `~/projects/slot.sh timeout 570 NOTES/out/v6/O6/run-built.sh ~/projects/nanocrick-v6-oracle NOTES/out/v6/O6/logs/x`. It runs `target/red` (the tests alone: the head with the sources stashed) into `logs/red-tests-alone.log`, `target/g` (version 6) into `logs/green.log`, and `target/plants/*` into `logs/plants/NAME.log` and `logs/plants.txt`. Two such runs are queued since 22:55 and 22:58; about 25 runs wait for the three slots.
- Plants: `bash NOTES/out/v6/O6/plants.sh ~/projects/nanocrick-v6-oracle [NAME…]` builds 69 plants into `target/plants/` (built; 1.1 GB, remove after they ran).
- Page: `~/projects/light.sh python3 NOTES/out/v6/O6/gen_standin.py REPO`, then `count_page.py REPO`: "the page and examples.rs agree" (535 records, 2,282 unlisted TICKs, 697 cells, 113 egress, 2 resumptions).

## Lines

Nothing is proved until `logs/green.log` and `logs/plants.txt` exist. Aimed at: STANDIN-001 to 005, 008 to 024, 026 to 075 (025: the printed bytes and their CRC only), PROOF-597, 1353, 1354, 1355, 1377. Not the oracle's: STANDIN-006, 007 (manifest), 086 to 091 (checker). Open, no test of mine: STANDIN-076 to 085 (VS4 to VS6 and the version-6 forms of V8, V10, V11, V28 at barriers).

## Decisions

- Order of refusal of the four parameters: after `HOLD_DAYS`, in the order of `stand-in-design.md` §2 (proof-design §9.1 says "the order of the table" of rules-design §2.1, where the four are not).
- `from_table` refuses parameters that `new` refuses and a table of another length. No line says so (candidate for PROOF-1380; not written: the design page is not mine).
- The old tests' "version nobody knows" is 25 where it was 6 (five places, names unchanged), as row X2 of `approval-life-examples.md` has it.

## Breaks

- O-1, examples page, S64: the text says request 1 "needs `standin_sum`" after the resumption; it is 30,001 > `STANDIN_MAX_AMOUNT` 20,000 and is declined whatever the sum. The loss shows in the state row only. (S41 does hold.)

## Said because the brief asks

- `pgrep -af light.sh` printed other lanes' command lines, among them a fragment of a third-model check and names of `src/` paths. `git show 2af7f04b` showed one changed line of `gym/card-year/src/proof/compare/payments/tests/expiry.rs` (a list of version and term pairs). The merge's stat named `third-model/stand-in/standin_docs.py`. None held a rule of version 6.
- Small inline `python3` edits of my own files ran outside `light.sh`.

## Files beyond my own

The 17 oracle files of versions 1 to 5 whose `Params` literals got four `standin_*: 0` lines; of these `tests/approval_life.rs`, `tests/late_fee.rs`, `tests/payments.rs` and `src/state_tests.rs` also take 25 as the unknown version.

## Next step

`grep -c FAILED NOTES/out/v6/O6/logs/red-tests-alone.log`, then read `logs/green.log`; fix; commit the sources (plan; record and legs; settle; lib); `plants.sh` again and a slot run; `MARKS.txt`, `FOR-INSPECTOR.md`; the exclusive clean run.

## Not verified

Everything that needs a run: no test of this branch has run since the interface was added.
