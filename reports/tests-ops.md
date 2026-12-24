# Inspection of the failing tests, lane `ops`

Subject: `gym/card-year/tests/ops.rs` and `tests/ops/*.rs` in `~/projects/nanocrick-cy-ops` (branch `cc/cy-ops`, uncommitted, base `4639f95`).

## Counts
- 90 tests. Default run: 2 fail, 88 ignored (`needs lane wire`), 0 pass. It compiles.
- With `--ignored`: all 88 fail, every one on the `todo!()` of `RunConstants::new` (`src/wire/plan.rs:164`). None reaches a stub of `ops` yet.
- Lines in scope: OPS 37 of 37, AUTH 48 of 48, WIRE-068 to -087 20 of 20, WIRE-088 to -097 and -100 11 of 11 are cited. No cited id is unknown. Every line but OPS-029 and OPS-031 has only ignored tests, all waiting for `wire`.
- WIRE-098, -099 (encoder) and -122 (file form) are uncited. They are not decided by an operator's verdict; right to leave out.
- BLOCKING: 1. NON-BLOCKING: 6. New forks: 0.

## BLOCKING
1. **WIRE-077 has no test that fails when its check is missing** (`a_payment_leg_whose_account_slot_is_no_auth_slot_is_rejected`).
   - Line: "whose `account_slot` ... is not an AUTH slot (`1 ..= A`), then the card year shall dead-letter it".
   - The test changes `account_slot` alone and leaves `approval_slot` at 108. Every such record is also refused by the block check (WIRE-079) and, for `AUTH_DECIDE`, by WIRE-080. The second half of the WIRE-071 test has the same weakness (domain and `account_slot` change together, `approval_slot` stays 108).
   - Wrong implementation that passes all 90 tests: `engine-design.md` §3.1 taken literally, "the block of account `a = account_slot − 1` starts at `approval(a, 0)`, and the leg is well addressed when `approval_slot` lies in the `N` slots from there", with no range check on `account_slot`.
   - Records it accepts in the small world, all of which pass the host checks:
     - `AUTH_DECIDE`, `domain_id = account_slot = 6`, `approval_slot` 221: a decision written into a LEDGER slot.
     - `AUTH_DECIDE`, `domain_id = account_slot = 0`, `approval_slot` 0 to 20: a decision written into WORLD.
     - `AUTH_RECORD`/`CLEARING`, `account_slot = 0`, `domain_id = approval_slot` 0 to 20: a leg written into WORLD, AUTH, LEDGER or STATEMENT.
     - With 32-bit wrapping also `account_slot = 2^29 + 3`, `approval_slot = domain_id = 108`.
   - Smallest fix: one more test that moves the fields together. For kinds 2, 3 and 4, for `account_slot` in `0 ..= 221` plus `2^29 + 3` and `u32::MAX`, for `approval_slot` in `0 ..= 260`, set `domain_id` to the field it must equal. Accept exactly when `1 <= account_slot <= 5`, `21 <= approval_slot <= 220` and `(approval_slot − 21) / 40 = account_slot − 1`; otherwise reject. Cite WIRE-071, -072, -077, -078, -079. It also closes finding 1 below.
   - The finished `wire` module's `request_in_block` does check `account < A`, so an `edge.rs` built on it is safe. The tests do not require its use.

## NON-BLOCKING
1. **WIRE-072, -078, -079: slots just below the first approval block are never tried with account 0.** The tests for slots 0 to 20 use account 2 only, and the block test starts at slot 21. `(approval_slot − 21) / 40` in `i64`, truncating toward zero (the house's division), gives 0 for slots 0 to 20; `saturating_sub` does the same. Either implementation accepts `account_slot = 1`, `approval_slot = domain_id = 20` and writes a record leg into a STATEMENT slot, and passes all 90 tests. The test proposed above catches both.
2. **OPS-031: yes, the scan can miss an allocation.**
   - It reads three files only. `chain.rs` and any new helper file under `src/ops/` (the lane may add files) are not scanned, and neither is anything called in another module. `wire::record::describe(rec)` returns a `String`; a call to it in `apply` contains none of the 18 words.
   - It misses calls not on the list: `.into()` to an owned type, `.concat()`, `.join()`, `.repeat()`, `PathBuf`, `BinaryHeap`, `LinkedList`, `std::alloc`.
   - The stated reason is right: `unsafe impl GlobalAlloc` may not stand in this package (PROOF-245). A real count is still possible: `crates/nanocrick-core/tests/alloc.rs` does it for the engine, and `#[global_allocator]` on a counting type that another crate exports needs no `unsafe` here. That needs the coordinator.
   - Cheaper: scan every file in `src/ops/` except `chain.rs`, and allow-list the `wire` functions the operators may call.
3. **The `#[ignore]` lines must go when `wire` is merged.** Otherwise the lane is green with 88 tests skipped. Run the suite once after the merge and before any code of `ops`, so that each test is seen to fail on an `ops` stub. That has not been shown for any of the 88.
4. **The two tests that fail now fail on a guard** ("edge.rs is a stub, so scanning it proves nothing"), not on the behaviour. The guard is honest and the reason acceptable.
5. **WIRE-087 is cited on the wrong test.** `the_dead_letters_hold_...` looks only at the dead letters. What shows "nothing to egress" for a rejected record is `egress_holds_each_approved_decision_leg_once_...`. Move the citation.
6. **`what_is_left_is_an_exact_difference_...` still says "Assumes the reading of `OPS-037`".** The coordinator has ruled, so the comment can state the rule. AUTH-029 ("as signed 64-bit integers") still disagrees with WIRE-117 for `open_to_buy` near `i64::MIN`; the line should be reworded.

## Forks
None new. On the three that were ruled:
- (1) Exact credit comparison: the tests follow it (`decided` computes in `i128`; `i64::MIN` with holds 701 and `u32::MAX` declines).
- (2) `ACCOUNT_OPEN` on status 2 to 255: no test pins it. I checked every test that opens an account on a random slot: they set status 0 or 1 first, or compare only the byte mask.
- (3) Direct calls with legs `card.edge` would reject: only no panic, masks and a legal verdict are required.
- Related, not a fork: OPS-017's test expects code 3 for an `AUTH_DECIDE` on status 2 or 255. AUTH-026 speaks of status 0 only, but `rules-design.md` §5.3 has the test as `status = 1`, which settles it.

## Recomputed, and right
With a Python model written from the two design documents (`scratch/tests-ops/model.py`, `check.py`, `mut.py`), not from the tests' helper `decided`:
- **Worlds.** Small: approvals from 21, 221 slots, `OPEN_NS` 1,830,211,200 s, `END_NS` 1,835,481,600 s, 61 days = 5,270,400 s. Slice: `approval(41, 7)` = 13,504, issuer of 41 = 2. Wide: 4,294,901,761 slots, last id 4,294,901,760. START_DAY 60,000 with 3,660 days: 2134-04-11 to 2144-04-17, 121 months.
- **Known answer.** CRC `0x981BC068`; egress CRC `0x09C70499`, bytes `99 04 c7 09`.
- **Offsets.** Every record and slot offset and width in `support.rs`, against §3.1, §3.2, §4.3 and §4.6; masks and scratch bytes against `engine-design.md` §3; verdict values against the engine.
- **AUTH-048 masks.** All four `allowed` values, and that each `reachable` bit is reached with seed 48.
- **Credit decision.** All 15 rows of the bounds test, among them `2^32 + 5 − u32::MAX` = 6 and 1,699,999,983 − 1,599,999,984 = 99,999,999.
- **Log and counters.** `0x4021`, `0x4321`, `0x304021`, `0x1000000000004021`, `0x121`; entry 15 is request 25 and request 26 is beyond the log; `window_next` in every row; the 16-bit differences for `window_base` 65,530 (request 0 gives 6, 5 gives 11, 9 gives 15, 10 gives 16).
- **Wraps.** `i64::MAX − 9 + 50,000` = `i64::MIN + 49,990`; `2^32 − 10 + 30` = 20.
- **Legs.** Repeated, late, orphaned, reordered and beyond-the-log legs, row by row against §5.1 to §5.5.
- **Hand-made stream.** Two egress records (messages 2 and 8), four dead letters in order 5, 6, 9, 10 with reasons 11, 4, 11, 11 and indexes 0, 0xFF, 0, 0, and the final table.
- **Thresholds.** Every "enough cases were exercised" assertion is met by a correct implementation with the seeds given. Seed 8: 6,214 passed, 13,786 rejected. Seed 17: 48,091 / 1,902 / 2,514 / 4,480 / 3,013. Seed 31: least 202. Seeds 10 to 19: 262 to 358 approvals, no duplicate, at least 266 surplus offers.
- **Reference `card.edge`** agrees with all 5,005 address cases of `edge.rs`.

## Other checks
- **Hostile inputs:** good apart from the address gaps above. Scratch values 0 to 255, all 65,536 categories and issuers, each single bit of the zero bytes, extreme slots and ids are tried.
- **Independence:** no clock, network or order dependence. Pipeline tests write under `CARGO_TARGET_TMPDIR/ops/<name>`, one directory per test.
- **House rules:** no forbidden identifier, no floating point, no `unsafe`, no real name, no performance number. Every file starts with `// lane: ops`.
- **Pipeline shapes:** every batch size, ring capacity and partition used passes the engine's `build()` checks.

## Where I looked hardest, and what I did not check
- Hardest: the address checks of `card.edge`, by running wrong versions of it in the model against the test inputs; the decision table; the reachability of the random tests' thresholds.
- No test was run against a real implementation. The dispatch allows cargo only in the lane's worktree, where `wire` is still a stub, so all of this rests on reading and on the Python model.
- The wrong versions I ran were of `card.edge` only. For `card.network` and `card.issuer` I judged by reading what each test would let through.
- Not checked: how the engine's ownership verification works inside, run time in a debug build, a release build (OPS-030 names both; the tests run in whichever profile is used).
- Nothing under `gym/card-year/oracle/` was opened, nor any scratch directory but `scratch/tests-ops/`.
