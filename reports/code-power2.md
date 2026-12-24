12 lines in scope (PROOF-291, 343, 349, 491, 770 to 777): 11 as written, 1 differs (PROOF-773), 0 not found. BLOCKING 4, NON-BLOCKING 7, FORK 2. 10 shown by plants, 1 (N7) by reading; suspected 0.

Commit `625261e`, part `power2`. Every plant is a switch in one build of my copy (`~/projects/card-year-run/scratch/code-power2/`), turned on by the variable
`PLANT`. All switches are in `plants.diff`; apply it to the commit to repeat a run. Outputs are in `runs/` (`<suite>-<plant>.txt`, `release-…`, `test-…`).
Commands: `PLANT=<name> card-year attack power|sim --scale fast|release`, and the test binary of `--test proof-sim` with the same variable (112 tests run, 2 ignored).
Plants ran in a dev build with `opt-level=1`; the unmodified suites ran in a release build and also passed in the dev build. The sources in the copy are restored to the commit. `long` was not run.

**Answer.** On the unmodified engine I found no wrong restart. The named holes of the last round are closed: I reproduced the author's numbers (552 / 1,211 and 66 / 141 failed cases, 12 of 12 refusals).
But two broken engines still pass both suites at `fast` and `release` (B1, B2), and two broken harnesses pass them as well as all 112 tests (B3, B4).

## BLOCKING

**B1. `power` cuts the power only in a pipeline of one stage. Shown.** `power.rs:436` (`let before = PARTITIONS[0]`), also `:291`, `:318`; PROOF-349, design §6.4, §13.2.
Other partitions occur only in the restart after a cut and in the run that prepares a restarted one; neither is cut. Neither §6.4 nor §13.2 says so. Design §14, X5, names "in one topology" as a way for a pass to mean nothing.
- Plant `no-dlq-sync-multi` (`exec.rs`, `flush_sync`: with more than one stage the DLQ is not synced at a commit): `power` 4,161 and 8,181 passed, 0 failed; `sim` 323 and 1,469 passed, 0 failed.
- Plant `no-egress-sync-multi`: `power` passes at `fast`. `sim` fails 2 cases, those in a run directory, because `run` misses the sync call in its count of epochs.
- With the cut runs in `2,1` instead (switch `x-cut-multi`) the same plants fail 552 and 3,204 cases. The unmodified engine then passes all 4,161 cases, in 4 runs of 4, so the number of calls is stable there.
- Elsewhere: one test of `nanocrick-core` (`checkpoint_syncs_egress_and_dlq_before_writing_the_target_savepoint`) catches the DLQ plant. One of the 112 tests fails too, but on the length of a tail, not on a restart.
- `run` uses one stage by default, so the default topology is the one that is attacked.

Smallest fix: cut in `2,1` as well, or choose the partition by the number of the cut. Otherwise a row in §13.2.

**B2. From the second commit after a restart on, no power cut falls, and a broken engine passes everything I ran. Shown.** `power.rs:324`; PROOF-349, design "Decisions & Alternatives", row "Which restarted runs lose power".
- Plant `no-dlq-sync-restarted-later` (after a restore, every commit but the first skips the DLQ sync): `power` and `sim` pass at `fast` and `release`, all 112 tests pass, all tests of `nanocrick-core` pass.
- With the truncation at `:324` switched off (`x-cut-whole-restart`) `power` fails 461 cases on this plant, the first with `NC-E-SINK-SHORT`. The unmodified engine then passes all 5,701 cases.

The scope is stated in PROOF-349, so the code follows its line. The decision's reason, "a run after its first commit does what a first run does", is the assumption the plant breaks, and §13.2 does not list it.
Smallest fix: cut the restarted runs to their end (1,540 more cases at `fast`). Otherwise a row in §13.2.

**B3. The guard "DLQ content lost" is met without one lost dead letter. Shown.** `power.rs:93` and `:94` (`LOSSES`), PROOF-776.
The restore truncates the tail in both sinks. A cut that forgets this truncation counts as "content lost" for the sink, whether or not a pushed record was ever at stake.
- Plant `m-dlq-durable` (the model makes each push to `dlq.bin` durable at once): `power` passes with 4,161 cases, and all 112 tests pass.
- The same model with an engine that never syncs the DLQ (`m-dlq-durable,no-dlq-sync`): `power` passes at `fast` (3,942 cases) and `release` (7,752). This is the defect claim 1 is about.
- `m-sinks-durable` (both sinks) also passes the suite; there two tests of the model notice.

The unmodified model does lose pushed records (that is why claim 1's plant fails); the guard just does not prove it. Smallest fix: count a sink as lost only if a record that a push wrote is missing.

**B4. A flip in a run directory counts as landed before anything is written to the directory. Shown.** `sim.rs:367`, written back at `:372`; PROOF-773, PROOF-293, PROOF-299.
"Landed" is what happened in a simulator world that holds copies. For the rows `older` and `newer` the command has to exit 0 with the baseline's digest, which it also does when no bit is flipped.
- Plant `s-dir-not-written` (the flipped file is not written back for these two rows): `sim` passes at `fast` and `release` with "1 planned, 1 landed" for both, and all 112 tests pass.

PROOF-773 wants the suite to fail when it did not flip bits in the directory for each row; it fails only when the case is missing. The rows `both` and `only` need the flip to pass.
Smallest fix: after the write, read the file back and require that `validate_bytes` rejects it.

## NON-BLOCKING

**N1. The "baseline" for the case counts is the list the cases are made from. Shown.** `power.rs:209` and `:210`, `sim/cases.rs:243`; PROOF-771, PROOF-772. A shorter list of cases is caught, a shorter list of calls or operations is not. These pass as suites; in each case one or two of the 112 tests notice:

| Plant | Suite result |
|---|---|
| `p-calls-60`: the last 40 % of the calls of the first run dropped | `power` passes, 2,849 cases |
| `p-restart-cut-before-commit`: restarted runs cut only up to the first commit | `power` passes, 3,776 cases, also with the engine of claim 2 (`no-dlq-sync-restarted`) |
| `p-restart-both-from-1`: no run from the middle epoch | `power` passes, 4,156 cases |
| `s-log-60`: the last 40 % of the log of `short` dropped | `sim` passes, 241 cases |

Fix: require in the suite that the calls of the first run hold every epoch's commit and those of a restarted run exactly one.

**N2. Other models that are too kind pass the suite. Shown.** A sync of one file syncs all (`m-sync-all-files`; passes also with an engine that never syncs the DLQ), image writes durable at once (`m-image-writes-durable`;
passes also with an engine that skips the sync before the rename), `start_writeback` durable, truncation durable. Each is caught by at least one test of the model. All cuts of a kind made harmless at once are caught, see the table.

**N3. The condition PROOF-291 adds is checked nowhere. Shown.** With `append_tails` adding nothing (`s-no-tails`) the suite and all 112 tests pass. With a refusal that empties the DLQ on top, `sim` still passes; with the tails it fails 12 cases.
In `power` the tail can vanish as well (`append_durable` returns silently when the name is missing, `model.rs`); one test notices. Fix: require both sinks non-empty in `judge_refusal`.

**N4. 91 of the 156 tears at `fast` leave a file equal to one that was not torn. Shown.** 59 equal the whole write, 32 the file before it. Found by running a tear that writes all (97 cases fail) and one that writes nothing (124 fail).
They count as landed under PROOF-774. The other 65 are real tears. Fix: print the number of real ones, with a floor.

**N5. Stalls. Shown.** The loosened check can still fail (claim 10): a stall that returns at once fails the suite, in `nc_dst::io::stall` and in `hold`. Two limits remain.
`handed_out` is what the stall itself reports: one that holds nothing and reports its length passes the suite (3 tests catch it). And only the best stall per sink and length counts: in my first run 33 of 54 stalls saw no record handed out.
The verdict depends on scheduling. In six runs at a load of about 70 each sink had 4 to 9 stalls of 64 records or more, and a run on one core passed; I could not make it fail.

**N6. The sync at the end of the stream is attacked by neither suite. Shown.** With `no-final-sync` both pass; one test that counts calls notices. No harm today, since `start` refuses a stream with records after its last CHECKPOINT. A row in §13.2 would do.

**N7. Two of the claims as given to me are wider than the code.** The tails are not unsynced: they are durable (`append_durable`), and what is unsynced is their truncation. PROOF-349 says it rightly.
There is no one lock for both suites: each has its own, `attack-<suite>.lock`, as PROOF-749 says.

## FORK

**F1. PROOF-774, "counts the tear as landed only if the file then holds the first `k` bytes … and past them the bytes it held before".** Reading 1: the bytes match, even if they equal the whole or the untouched file. Reading 2: the file is visibly torn.
The code took reading 1; its comment at `sim.rs:231` and design §6.1 ("when the file shows it") read like 2. N4 is the consequence.

**F2. PROOF-349, "an uninterrupted run".** Reading 1: one run, in any one topology. Reading 2: a run in each topology the engine offers. The code took reading 1, with one stage. B1 is the consequence.

## The claims

| Claim | Result |
|---|---|
| 1 | Holds for one stage: 552 / 1,211. Fails for several: B1 |
| 2 | Holds up to the first commit: 66 / 141. Not after it: B2. Wording: N7 |
| 3 | Holds for lists of cases (by reading and the tests). The baseline itself can shrink: N1 |
| 4 | Holds for the named plants. Not for the DLQ guard (B3) or the flips in a directory (B4); null tears count (N4) |
| 5 | Holds, by reading and by the tests |
| 6 | Holds: a refusal that empties the sinks fails 12 of 12. It rests on the tails for the DLQ: N3 |
| 7 | Holds: a planted panic in `power` gives 41 failed cases and a report. The time limit I checked by its test only |
| 8 | One lock per suite: N7 |
| 9 | Counts confirmed at `fast` and `release` for both suites; `long` not run |
| 10 | Can still fail: N5 |

## Planted defects (`fast`; failed cases, or passed)

| Defect | `power` | `sim` |
|---|---|---|
| Restart does not truncate egress | 2,567 | 242 |
| Restart does not truncate the DLQ | 1,390 | 195 |
| A fresh start does not truncate the sinks | 90 | 19 |
| Commit does not sync egress | 3,204 | 2 |
| Commit does not sync the DLQ | 552 | **passed** (as in the last round) |
| First commit after a restart: no egress sync / no DLQ sync | 355 / 66 | 2 / **passed** |
| Later commits after a restart: no DLQ sync | **passed** | **passed** |
| Several stages: no egress sync / no DLQ sync | **passed** / **passed** | 2 / **passed** |
| Sinks synced after the commit instead of before | 306 | 2 |
| Restore takes the older of two valid images | 1,342 | 57 |
| Creation: no sync before the rename / no `sync_dir` | 501 / 1,293 | 317 / 314 |
| Commit in place: no closing sync / none after a restart | 610 / 41 | 314 / 174 |
| No check for a short sink | 2 | **passed** |
| No sync at the end of the stream | **passed** | **passed** |
| Judge accepts a prefix of egress and DLQ | **passed**; 2 tests catch it | **passed**; the same tests |
| Judge accepts any survivor | **passed**; 2 tests catch it | not applicable |
| Cut "nothing kept" keeps all | 558 | not applicable |
| Mixed cuts keep all | suite fails, 0 cases (PROOF-776) | not applicable |
| File sync or rename makes names durable | suite fails, 0 cases (first control) | not applicable |
| Mixed cases of a cut all alike | **passed**; 1 test catches it | not applicable |
| Tear writes all / nothing | not applicable | 97 / 124 |
| Stall returns at once / only the first record of a sink is stalled | not applicable | suite fails, 0 cases (PROOF-777) |
| Stall holds nothing and reports its length | not applicable | **passed**; 3 tests catch it |

A judge that accepts too much cannot show on a sound engine, so there the tests are the right place.

## The tests of the lines

The tests of PROOF-349, 770 (restarted runs), 772, 775, 777 and 491 state expectations of their own, and those my plants touched failed. Three are weaker than their line: PROOF-773 is tested on made-up results, never on a file (B4);
PROOF-776 on a hand-made loss, not on what the loss came from (B3); PROOF-291's new condition not at all (N3).

## Where I looked hardest, and what I did not check

Hardest: which runs are cut and in which topology, what `LOSSES` really counts, where each "landed" comes from. Not checked: `long`; the engine under a hang; `barriers` and the other suites on these plants;
a case that panics in `sim`; the author's own four plants on the lists of cases; house rules beyond what I read. I did not open `gym/card-year/oracle/src/`.
My plants that skip a sink's sync ask the sink for its length instead, so `run`, which counts sync calls, can notice them; that explains the "2" in the `sim` column. A real sink whose `sync` does nothing is the row already in §13.2.
