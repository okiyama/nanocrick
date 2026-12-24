# Inspection of the failing tests: lane `settle`

Worktree `~/projects/nanocrick-cy-settle`, branch `cc/cy-settle`, file `gym/card-year/tests/settle.rs` (uncommitted, 1,665 lines).

## Counts

- Requirement lines in scope: 108 (TICK 17, SETTLE 58, STMT 33). Cited by at least one test: 108. Cited ids that do not exist: 0.
- Tests: 49. In the worktree now: 2 passed, 0 failed, 47 ignored (46 wait for lane `wire`, 1 for `wire` and `ops`). It compiles.
- BLOCKING: 0. NON-BLOCKING: 7. Forks: 0 new (the four reported ones are ruled; the tests agree with the rulings).
- Tests with a wrong expected value: 0.

## How this was checked

The ignored tests cannot run in the worktree, so I ran the unchanged test file elsewhere: in `~/projects/card-year-run/scratch/tests-settle/c`, with a stand-in for `wire`, a one-operator stand-in for the intake chain, and a settlement step I wrote from `rules-design.md` §6 with its own calendar and byte offsets. No file of the worktree was changed, and nothing under `oracle/` or another scratch directory was opened.

| Handler | Result of the 49 tests |
|---|---|
| my reading of the rules, debug and release | 49 pass |
| handler that panics with `todo!()` | 47 fail, 2 pass (the source scans) |
| handler that does nothing | 47 fail, 2 pass (the source scans) |
| 54 single wrong variants, one at a time, debug build | 46 caught, 8 survive: N1 (2), N4 (2), N5 (1) and three that no stream can show (after N5) |

So fixtures, field access and expected values hold together, and each of the 47 fails when the behaviour is missing. The real `wire` and `ops` code has not been run against these tests; that comes with the merge.

## BLOCKING

None.

## NON-BLOCKING

**N1. The release half of TICK-011 and TICK-012 is not tested by the lane's command.** The lines say "shall panic, in debug and release builds alike". A handler that checks either bound with `debug_assert!` passes all 49 tests under `cargo test -p nc-gym-card --test settle`. In a release build the same tests catch it (window bound: 2 fail; statement bound: 3 fail). Smallest fix: add `debug_assert`, `debug_assert_eq` and `debug_assert_ne` to a source scan of the handler, or make `cargo test --release ... --test settle` part of the merge gate. The gate is the stronger one; the suite passes in release with a correct handler.

**N2. TICK-013 (no allocation): yes, the scan can miss an allocation.** `the_source_of_the_handler_names_nothing_that_allocates` looks for 14 words in `settlement.rs` alone. Shown by running it:
- It reads one file. My stand-in handler calls a helper in another file that uses `Vec`, `vec!` and `collect`, and the scan passes. The lane may add files beside its own, and functions of `wire` that build a `String` (`describe`, `format_date`) are not seen either.
- It misses calls inside `settlement.rs` too. `StateTable::new(state.slot_count())` with a `load`, and `state.as_bytes().repeat(2)`, both pass. The first is a likely shortcut for TICK-014: copy the table, then restore it on a panic.
- By reading only, not run: `clone` of an owning value, `concat`, `join`, `sort` (stable), `into`, `BinaryHeap`, `LinkedList`, `Cow`, `PathBuf`.

`engine-design.md` §9 says "The lines on allocation are tested with a counting allocator", so the line stays partly tested until that exists. It needs `unsafe impl GlobalAlloc`, which the house rules allow only in `src/proof/probe.rs`: a decision for the coordinator. Until then, scan every file under `src/settle/` and add `StateTable`+`new`, `repeat`, `clone`, `concat`, `join`, `sort`, `into` to the words.

**N3. TICK-008 and TICK-009 have the same one-file hole.** `the_source_of_the_handler_names_no_clock_and_no_io` passed while the helper file read an environment variable, and it passes when `settlement.rs` itself calls `nanocrick::cadence::MonotonicClock::new()`: the scan compares whole words, so `clock` does not match `MonotonicClock`. Fix: scan every file under `src/settle/`; add `cadence` and `MonotonicClock`.

**N4. Ruling 2 (SETTLE-017, -018) is not exercised.** Two wrong handlers pass everything:
- one that sums only over request numbers below `window_next` (the design's wording) and not over all 16 log entries;
- one that, for a request number at or beyond `N`, reads the slot found there, which is the next account's approval. Only the read past the end of the table, for the last account, is caught (random-table test).

No stream reaches either case, because intake raises `window_next` whenever it writes a log entry. Smallest fix, one hand-built table with two accounts and `N = 4`: account 0 with `window_base` 2, `window_next` 3, log entries 0 and 1 `APPROVED`, both records present, `holds_window` equal to the sum of both: no break. Then add an `APPROVED` entry 2 (request 4, beyond `N`) and give account 1's approval 0 a record with an amount: still no break, and that slot unchanged by the window close.

**N5. Ruling 3 (codes 5 to 14 are treated like 2, 3, 4 and 15) is not exercised.** A handler that leaves such an approval `PENDING` passes. Fix: let `every_other_code_declines_without_a_hold` loop over `2..=15`.

The other three survivors differ from the rules only on tables no stream can leave, and need no test: writing a response only when it is still 0; writing responses for log entries at or beyond `window_next`; adding `request_amount` without looking at `legs` bit 0 (the amount is then 0).

**N6. Two tests pass before the implementation exists**: the two source scans. Each first asserts that the source contains `impl TickHandler for Settlement`, so they do not scan nothing, but they say nothing until the handler is written. Acceptable for lines about source text.

**N7. Stale comment.** The doc comment of `more_statements_than_slots_panics_also_when_the_step_closes_no_cycle` still calls TICK-012 a "Fork". It is ruled: the test asserts the ruling. `engine-design.md` §4.3 ("for every account whose cycle closes at this step") still says otherwise and should follow the requirement line.

## Coverage

Every line has a test that exercises it. Lines that rest on one ignored test which also waits for `ops`: SETTLE-011, SETTLE-052, SETTLE-054 (all in `the_worked_example_as_a_stream_through_the_engine_...`). They concern intake and egress, so a table filled by hand cannot show them. All other SETTLE and STMT lines, and TICK-001 to -007, -010 to -012 and -014 to -017, wait for `wire` only.

The rulings: (1) TICK-012 tested as ruled, also without a cycle close, and with a check that the table is unchanged after the panic. (2) see N4. (3) see N5. (4) `clearing_amount = 0` has no test of its own, as ruled; the random tables may contain it and assert only panics and touched bytes.

## Recomputed and found right

- Worked example: settled seconds 122,400 and 144,000; `START_NS` 1,830,297,600,000,000,000; log `0x21`; open-to-buy 20,000; statement of 30,000 with closing day 21,184, cut day 21,185, due day 21,207; `windows_settled` 25. Same values by hand-filled table and by stream.
- All 17 cases of the due-day table, and the due days of the other statement tests, recomputed with Python's `datetime`: including cuts on 29 and 31 January, 6 to 10 February, 29 February and December 2028 into 2029.
- Year 2028, every cycle day 1 to 28: 12 closes each; the gap from closing to due day takes the values 23, 24, 25 and 26 and no other.
- Closed days: the nine cases of `a_step_closes_exactly_the_days_...`, including one nanosecond before and at midnight and the whole range in one step.
- Statement sums 390/3/390 and 15/2/405, ledger remainder 19/2/424; three cycles cut by one step with 500 on the first and 0 on the others.
- Window at 65,530 with `N` = 65,535: a handler that computes `window_base + 16` in 16 bits fails this test. The 2^32 sum of two recorded amounts likewise.
- Wrapping: `i64`, `u32` and `u16` fields at their limits, including the open-to-buy.

## Wrong handlers the tests do catch (selection)

`>=` for `>` on the last timestamp; signed compare; `END_NS` excluded; tag kept when foreign or not written on an ignored TICK; post before confirm; posting only for open accounts; only approvals below `window_next` scanned; a declined approval posted again; partial release of a hold; both flags set; `settled_s` counted from `START_NS`; days in descending order; purchases on the last of several statements; cycles closed before the postings; open-to-buy before the postings; cut day taken as closing day + 1; due day from the closing day or one day late; previous balance derived from the ledger; no statement for a zero balance; bounds checked after the first write; one recon break per step in place of one per account; state remembered between calls.

## Hostile inputs, independence, house rules

- 600 random tables with a fixed seed: arbitrary amounts, balances, legs, states, damaged windows, any `u64` as last or current timestamp. The test demands at least 30 each of ignored, settled and refused TICKs, so it cannot go empty. It checks panics and touched bytes, not values; the exact-table tests check those.
- No test uses a file, the clock, the network or another test's result. The whole suite takes under 2 seconds in a debug build.
- No floating point, forbidden collection or `unsafe`, no real name, no performance number. Names say what is tested. Annotations sit on the tests themselves.

## Looked hardest, not checked

Hardest: order of the rules within one step, statement and due-day arithmetic, bounds and wrap, the two scans. Not checked: behaviour with the real `wire` and `ops` code; extreme run parameters (`START_DAY` 1 or 60,000, `DAYS` 3,660), which no settle test uses; cost at full scale.
