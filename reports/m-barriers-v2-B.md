# Inspection B (tests): `cc/m-barriers-v2` at `c31d00e` (documents `4d04e5a`)

**Counts.** 15 new lines and 4 reworded in scope; every one is cited by at least one test. **2 blocking, 7 non-blocking, 2 forks.** Ids below are `NC-GYM-CARD-PROOF-n`.
**Run.** `--lib proof::barriers`: 41 passed, 25 failed, 0 ignored. All 25 failures are tests of `tests/parts.rs` and `tests/situations.rs`; the panics I listed are `todo!()` of the new stubs. The 41 that pass are not among the new files' tests. In the target `proof-barriers` I ran three of the lane's tests: all fail, one on `todo!()`, one on "no fixture is named P2", one on the missing `topology` line. I did not run the whole suite test (890 and others). No compile error.
Findings marked (read) come from reading the code; I built no wrong implementation to confirm them.

## BLOCKING

**T1. The floor test skips its own assertion for four of the six groups (read).** `tests/parts.rs`, `each_rules_version_and_each_partition_has_a_floor_and_a_run_below_it_fails_by_name` (899; 1106, last row of the table).
- The `retain` closure lowers `left` for every case it keeps, also for those outside the group. The cases of `Part::Base` come first and use `left` up. For `rules version 2`, `partition 2,1`, `1,2` and `1,1,1`, `found` is then 0, and `if found == stay` skips the comparison without a word, unless the floor is 1.
- Wrong implementation that passes: floors above 1 for every group, judged only for `rules version 1` and `partition 3`. The counts and floors are shown in the report, and falling below one fails nothing. No other test asks for a floor failure of those groups.
- *Fix:* lower `left` only when `belongs` is true, and replace the `if` by `assert_eq!(found, stay, "{name}")`.

**T2. Nothing tests the two links between a real life and the partition that is noted, so a suite that never changes the topology can still pass (read).** Lines 1108 and 1109. The tests over the model fill `Seen.topology` themselves, so they show only what the suite does with a note it is given.
- *Link 1, `life.rs`.* 1109: "with the values of the options that it passes to `start`"; §5.6: "and not from its plan". `a_life_with_a_number_names_the_topology_it_passes_on…` compares the line with the plan's text only. A life that prints `args.plan.topology` and calls `start` with the default topology passes. §5.6 leans on the tests of `run::assemble`, but those begin at `Options`, behind this link.
- *Link 2, `CardYear::kill` and `finish`.* 1108: "wrote no topology to standard error". No test gives `CardYear` a life whose stderr lacks the line or names another partition. An implementation that sets `Seen.topology` from the plan it was handed passes every test, the real suite included.
- With either defect all lives may run in `3` and `attack barriers` passes. That is finding B2 of the first inspection, moved one step down.
- *Fix 1:* `start` already returns `Outcome.topology`, the topology the builder was given. Build the line from the `Options` value in one function and test, for the four partitions, that it equals the `Outcome.topology` of a `start` with those same `Options`.
- *Fix 2:* read the line in a function from the stderr text to `Option<PlanTopology>`, with tests for: missing, another partition, malformed, and present in the stderr of a killed life. Add one test of `CardYear` over a stand-in binary that names the partition `3` whatever it is told.

## The five blocking findings of inspection A

- **B1** (nobody shows that the assertions can fail): closed in the documents by 1106, 1107 and the table; in the tests, all but the last row (T1).
- **B2** (nothing observes the partition): closed in the documents by 1108 and 1109; **not closed in the tests** (T2).
- **B3** (a floor of 0): closed. 899 says "at least 1", and the test asks for it at every scale and group.
- **B4** (false row of §13.2): closed. The rows now say which pairs `fast` attacks, which epochs are never attacked, and which kills the other epochs meet.
- **B5** (restore from an image with an uncredited payment): closed by 1105, a test at every scale, and a test that fails without call 0, 8 or 16.

## The table of defective subjects, row by row

| Row | Would its check catch it? |
|---|---|
| Digest and epoch lines | Yes, by reading: `compare` makes both checks, and the checks before it (finished, resumed at, first epoch) look at ids, offsets and record counts, not at payment fields. `spoil` writes at the offsets of the rules leaf (32, 38, 48, 56) and asserts that a slot changed. The control `Defect::None` has to pass. Not run to the end, since the suite is a stub |
| Every attack was made | Yes: each attack of parts 1 to 4 is taken out of plan and results together, at `fast` and `release` |
| Situations present | Yes, for every pair and scale |
| Recovery from the attacked image | Yes, but see N1 and F1 |
| Every restore call | Yes for one lost call; see N2 |
| Header cut at 64 | Yes, in all three partitions |
| Partition of each life | Yes over the model; not over a real life (T2) |
| Floors | Only for `rules version 1` and `partition 3`, unless the floor is 1 (T1) |

**Could a suite that never reaches a payment slot pass?** No. The real-suite test asks for epochs 25, 12, 66 and 58 by stream, the situations test pins the epochs from real images, and the 1107 test asserts that its defect touched a slot.
**Could one that never changes the topology pass?** Yes (T2).
**Is a count taken from what ran?** For whole kills, yes, in code older than this lane: `drive` fills `planned` from the results of the counting-up, so "planned" in 898 cannot exceed what was attempted. A commit call left out is caught apart from that, by `commit_calls_missed`. For kills that did not land the 898 test does tell planned from landed. The number of restore calls is measured on `short`, apart from the attacks of 1105.

## NON-BLOCKING

- **N1.** The test of 893 never asks that the failure name the partition, though it covers partitions through P2 only at `fast`. Add the partition to `names(...)` for `Part::Partition`.
- **N2.** 1105 is tested with one call missing, never with all 17 missing for one stream. A check that walks only over the streams it found kills for would pass. Add that case.
- **N3.** A floor of 1 satisfies every test, while the table speaks of a run that "lacks most cases". Pin the floors, or a share of the planned count.
- **N4.** 1109 is tested for lives that run the whole directory. A numbered life with `--stop-at-epoch` or `--raw` takes another path in `life.rs` and is not tested. "Before it calls `start`" is shown only by a kill at restore call 0.
- **N5.** The real-suite test names no epoch for `calendar`; the other four streams have one.
- **N6.** The defects of 1107 are planted in the file before the last life, not in a recovery. That is a fair stand-in, but the second killed life always loads a sound image. The doc comment of `Recovery` says so; §5.6 does not.
- **N7.** The situations test on slots tries no `payments_window` with all 48 bits set, and no `posted_balance` at the ends of `i64`.

## FORKS

- **F1. 893, "had its finishing life resume from the image of that epoch".** (a) The survivor predicted for the last kill; (b) the offset at which the finishing life did resume (`CaseResult.resumed`). The test changes only `last.survivor` and so excludes (b): a suite that counts by (b) would fail it. They agree while the check "resumed at" holds for each case.
- **F2. 1106, "name the assertion of the row".** (a) The constant's text for every row; (b) any message that identifies it. The tests take (a) for LOADED, RESTORED, PARTITION, the digest and the epoch lines, and (b) for lost attacks, missing situations and missing tears.

## Recomputed and found right

- Attacked positions of the model for all five version-2 streams at `fast` and above it, from the table `having`.
- The counts for partition `2,1` in the 898 test: 7 chains, 12 + 3 × (14 + 13) = 93 whole kills, 6 + 3 × (9 + 12) = 69 torn writes, 4 × 7 = 28 torn headers.
- P2 at 25 and 56, P21 at 12, 25 and 56, and `calendar` ending at 120 of 123 agree with the first inspection.
- The table of streams and situations in the test equals that of §5.6.

## Where I looked hardest, and what I did not check

Hardest: `tests/parts.rs`, the path from `life.rs` to `Seen`, and the order of checks before `compare`. Not checked: the epochs pinned for `payments` and `hostile-payments` (they need the implementation); the remaining tests of the target `proof-barriers`; running times; whether ids 1105 to 1109 are free on other branches.
