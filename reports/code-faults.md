84 lines in scope: 81 as written, 3 differ (PROOF-140, PROOF-275, PROOF-458), 0 not found. BLOCKING 2, NON-BLOCKING 11, FORK 2. Shown 11, suspected 2.

Commit `84745a5`, part `fault suites`. My tests: `~/projects/card-year-run/scratch/code-faults/gym/card-year/tests/inspect-faults.rs`
(`cargo test --release -p nc-gym-card --test inspect-faults`: 3 pass, 2 fail; the 2 failures are findings B1 and N3).
The plants are in `plants.py` and `plants2.py` in the scratch copy, switched by the variable `PLANT`; outputs are in `runs/`. The source there is
restored to the commit. All suite runs used a release build. `long` was not run. Many lines I judged by reading, not by a test of my own.

**Answer to the question.** The faults do happen on the unmodified code, and I found no wrong restart in it. But yes, the sentences can be true while a
restart is wrong. I planted one that skips the sync of the dead letters in the first commit after a restart. `barriers`, `sim` and `power` all pass it at
`fast` and `release`, and after a second power cut it ends with wrong dead letters and no error. The causes are B1 and B2.

## Runs on the unmodified code

| Suite | `fast` | `release` |
|---|---|---|
| `barriers` | 331 cases, exit 0, 83 s | 2,443 cases, exit 0, 318 s |
| `sim` | 323 cases, exit 0, about 5 s | 1,469 cases, exit 0, 7 s, 282 MB |
| `power` | 1,684 cases, exit 0, about 3 s | 3,274 cases, exit 0, 5 s, 181 MB |

These counts are the ones reported tonight. The machine was loaded, so the times are rough.

## BLOCKING

**B1. At `fast` and `release`, `power` and `barriers` run over a stream without one dead letter. Shown.** `power.rs:97`, `barriers.rs:117`;
PROOF-342, PROOF-160, PROOF-161. `short` has 0 dead letters, `hostile-short` has 22 (test `the_stream_of_power_at_fast_and_release_has_dead_letters`).
For the DLQ, `outputs-equal`, the digest and the header's DLQ offset therefore compare empty with empty. Design §14, X6, promises `hostile` streams "in
every suite that touches the DLQ".
- Plant "no commit syncs the DLQ": `power` and `sim` pass at `fast` and `release`, `barriers` at `fast`. The suite's own sweep over `hostile-short` (my
  test) finds it at once: 514 failures in 460 cases, first `NC-E-SINK-SHORT`.
- Plant "a restart does not cut the DLQ": `power` and `barriers` pass at `fast`; `sim` catches it, because it appends garbage to the DLQ.
- Outside these suites, one test of `nanocrick-core` and one of `proof-sim.rs` notice the first plant.

The code does what the lines say; the lines are too narrow. Smallest fix: run `power` over `hostile-short` from `fast` on (505 cases, seconds), and attack
one epoch of `hostile-short` in `barriers`.

**B2. The power is never cut in a life that recovers, at any scale. Shown.** `power.rs:161` and `:295`; PROOF-349, design §6.4 and §13.2.
Every cut falls in a first run from record 0. So no cut meets the restore, the cutting of the sinks, or the commit that rewrites a file after a restart.
- Plant "the first commit after a restart does not sync the DLQ": all three suites pass at `fast` and `release`, the sweep over `hostile-short` passes
  (505 cases, 0 failures), and all 158 tests of `nanocrick-core` pass.
- My test `a_power_cut_in_a_restarted_life_is_survived` cuts a second time. With the plant, 13 of 2,240 cases fail, the first with "finished with other
  dlq": silent wrong output. Without the plant all 2,240 pass.

`sim` does catch a missing sync of an *image* after a restart, by its operation log; that log holds no sink syncs. §13 does not name the gap.
Smallest fix: cut the restore and first commit of a run restarted from epoch 1 and from the middle epoch, as PROOF-283 does for `sim`.

## NON-BLOCKING

**N1. A shorter case list passes. Shown.** `sim/tally.rs:82`, `power.rs:161`, `barriers.rs:135`, `scale.rs`. "Planned" is counted from the cases that ran, and
the floors are half of the usual count. These all passed as suites:

| Dropped | Suite result | Do the committed tests of the plan notice? |
|---|---|---|
| 3 of every 5 crashes | `sim` passes, `fast` and `release` | yes |
| All torn writes but one per stream | `sim` passes at `fast` | yes |
| Both refusing rows of the run-directory flips (PROOF-492) | `sim` passes at `fast`: 2 of 4, floor 2 | **no** |
| Every cut in the second half of the run | `power` passes, `fast` and `release` | yes |
| Epoch 6 (first statement), or epoch 9 (last) | `barriers` passes at `fast` | yes, by the test of the epoch list; I ran it with a larger drop |
| Epochs 7 to 9 | `barriers` passes at `release`, 1,525 cases | as above |

`barriers` does check itself inside an epoch it attacks: each commit call, each tear, each restore call.
Fix: compare the counts with the baseline (crashes = operations in the log, cuts = calls), and require 4 run-directory flips.

**N2. "Landed" is the injector's decision, not its effect. Shown.** A torn write outside the header that writes everything is counted as landed and passes `sim`
(`fast`, `release`) and `barriers` (`fast`). The survivor is the same either way, and nobody looks at the file. Stalls of 1 and 100,000 records that do not
stall pass too. In `power`, "nothing kept", "mixed" and "names lost" can each be switched off alone and the suite passes; tests of the model catch
those three, and a test of `nc-dst` catches the torn write. Nothing I ran catches the stalls. Fix: compare the file's bytes after a tear; count effects really lost per kind.

**N3. More than half of the power cuts have nothing to lose, and none ever has an unsynced sink record. Shown.** 295 of 560 cuts at `fast`, 590 of 1,120 at
`release` (the notes print the other half). A cut falls only after a storage call or a sink sync, and the first such call after a push is the sync that covers it.
The only sink effects at stake are the two creations at the start (test `some_cut_of_the_sweep_has_unsynced_egress_at_stake`). My test with cuts between two pushes
of egress passes in all 452 cases, so I found no defect. Fix: cut after a push as well, or say so in §13.

**N4. The real sync calls are attacked by nothing here. Shown.** With `FileSink::sync` making no `fdatasync`, `sim` and `power` pass at `fast`, and so do all 158 tests of
`nanocrick-core`. With `FsStorage` disabled too, `barriers` passes as well (one core test catches the `FsStorage` half). `power` replaces both adapters by its own.
§13.2 says only that a model is attacked. Fix: a row in §13, and a test of `FileSink::sync` like the one `FsStorage` has.

**N5. A restore that does not compare the Merkle root passes all I ran. Shown** for `sim` and `power` at `fast` and `release`; I did not run `barriers` on it. One flipped
bit is always stopped earlier, by the header CRC or by a leaf. Without the leaf comparison, `sim` fails (4 cases). A core test covers the root.
Say in §6.2 that the flips do not reach the root check, or add a forged header with a good CRC.

**N6. `sinks-unchanged` cannot see a cut in the row `only` over `short`. Shown.** After epoch 1 both sinks are empty. Of the 96 evaluations at `release`, 24 are of this kind,
6 of 12 at `fast`. The plant "a refusal empties the sinks" is caught by the other rows. Fix: refuse at an epoch with records.

**N7. `barriers` prints evaluations as cases. Shown.** `barriers.rs:709`, `:713`; PROOF-140, PROOF-458. "kill landed: evaluated in 659 cases, floor 659" in a run of 331 cases.
The check is stricter than the line asks; the text is wrong.

**N8. `power` can end in a panic instead of a report. Shown.** `sim/runner.rs:313` (`offset_of`) indexes past the timeline. With an engine that skips `sync_dir` the
command ends with 101 and prints no report; PROOF-415 and PROOF-416 want 1 and the case. It does not pass, so no harm to the verdict.

**N9. One run of `sim` has no time limit. Suspected, from reading.** `sim.rs:288` calls `start` directly before the flip in a run directory; PROOF-275 wants the limit on every run.

**N10. The same suite started twice in one directory. Shown.** They remove each other's files. `barriers`: the first failed 131 of 204 cases, the second passed.
`sim` and `power`: one ended with 74. I saw false failures, no false pass. Different suites use different directories. Fix: a lock.

**N11. At `long`, `barriers` can lose everything that `long` adds. Suspected, from reading.** `scale.rs:84` to `:88` carry the floors of `release`, which half of
`short` already meets. Until `long` has run, these are unproven: every epoch of `golden` and `hostile`, every kill of this suite with a dead letter on disk, and the full product
of commit and restore calls (PROOF-162, PROOF-163).

## FORK

**F1. PROOF-349, "every storage call and every sink sync of a run".** Reading 1: of an uninterrupted run. Reading 2: of a restarted one as well. The code took reading 1; B2 is the consequence.

**F2. PROOF-352, "inside the commit of epoch `g`".** PROOF-079 makes the egress sync call 0 of the commit, so a cut there may leave `g-1` or `g`. The code (`allowed_survivors`)
takes the commit to begin at its first storage call and demands `g-1`. That is the stricter reading.

## The questions

**(a) Do the faults land?** Crashes, header tears, flips and whole cuts: a no-op is caught (table below). Not caught by the suites: N2. No suite injects a *failed sync* or
any storage error that the process survives. `sim` has crashes, torn writes, flips and stalls only; the dispatch's list is wider than the suite. §13 says this for sinks, not for storage.
`barriers` against the earlier finding: a wrong prediction for `rename` fails both rename kills there are at `fast`, and one for torn headers in place fails 102 cases.

**(b) What each check compares.** "Baseline" is an undisturbed run of the same engine, so an error in both runs passes.

| Check | Compared with | A wrong pipeline that passes it |
|---|---|---|
| `restart-finishes`, `no-hang` | the stop reason; a limit of 120 s | any that ends |
| `outputs-equal` | bytes of the baseline | an error in both runs; DLQ errors over `short` (B1) |
| `invariants` | the rules' invariants on the final image | one with right bytes and wrong syncs. After `outputs-equal` it adds little, since the bytes are the baseline's |
| `resume-offset` | the simulator's last `seek` against a prediction from the log | one that seeks right and then drops a record (`outputs-equal` catches it) |
| `commit-order` | the storage log against the order in `nc-dst` | one that skips a sink sync |
| `refused` | the code `NC-E-SAVEPOINT-INVALID` | one that also changes the sinks (`sinks-unchanged` catches it) |
| `sinks-unchanged` | the baseline cut at the stop | N6 |
| `flip-rejected` | `validate_bytes`, the engine's own | a restore with another check than `validate_bytes` (`resume-offset` and `refused` catch it) |
| `command-exit` | exit code, and the simulator baseline's digest for real files | one whose refusal changes the sinks |
| `survivor-allowed` | the calls of an uncut run | one that skips the first image sync (`commit-order` catches it) |
| `control-short-or-right` | the refusal, or the baseline | one that always refuses with that code |
| the five of `barriers` | the reference run and the stream's CHECKPOINTs | see `code-kill.md`; no missing sync shows |

**(c) The model of a power cut.** It keeps what was synced and draws separately for each unsynced page piece, length change, creation, rename and removal. A file's sync does not save its name.
Not represented, and in §13: a drive that lies about a sync, a real file system's order, a torn page together with lost writes. Not represented, and **not** in §13: a cut in a recovery (B2),
a cut with unsynced sink records (N3), the real adapters (N4), a sync that returns an error, and files outside the seams (`epochs.tsv`, `export.bin`, `digest.txt`).

**(d) Floors.** Every conditional check of the three suites has a row above 0 at each scale. A shorter list can pass: N1. For `long`: N11.

**(e) Determinism.** Five runs each at `fast`. `power`: five identical outputs, the control's 1 short sink included. `sim`: all counts and verdicts identical; only stall lines differ, 17 to 21 of 54
against the first run, in how the stall ended and how many records were handed out. The verdict does read these numbers (PROOF-298, at least 64 records once per sink). In the five runs 5 to 10 stalls per
sink reached 64, and three runs on one core passed too, so I could not make it fail. In the first run 34 of 54 stalls saw no record handed out, 18 of them in the partition `3`, where the source cannot run on.
`barriers` was run twice with identical output.

**(f) Leftovers.** After a pass `target/tmp/attack-<suite>` stays: 3 MB for `barriers`, 7 MB for `sim`, 1 MB for `power`. After a failure `barriers` keeps each failed case (88 MB for 295). The next start removes it.

## Planted defects (`fast` unless noted)

| Defect | `sim` | `power` | `barriers` |
|---|---|---|---|
| Restart one record late (seek) | caught, 235 cases | caught | caught |
| Restart one record late (right seek, one record dropped) | caught, 235 | caught | caught, 295 |
| Restore accepts a wrong Merkle tree (leaves and root) | caught, 8 | **passed** | **passed** |
| Root comparison alone removed | **passed** | **passed** | not run |
| In-place commit: no sync of the image before the header | caught (`commit-order`) | **passed**, see below | **passed** |
| In-place commit: no sync after the header | caught | caught, 263 | reference run failed |
| Creation: no sync before the rename | caught | caught, 165 | **passed** |
| Creation: no `sync_dir` | caught | panic, N8 | not run |
| No egress sync | caught by 2 real-file cases | caught, 608 | not run |
| No DLQ sync | **passed** | **passed** | **passed** |
| My own: no DLQ sync in the first commit after a restart | **passed** | **passed** | **passed** |
| Two damaged images taken for a fresh start | caught, 14 | passed | passed |
| Refusal empties the sinks | caught, 6 | passed | not run |
| Torn write writes all, header too / body only | caught, 39 / **passed** | n/a | caught, 96 (header only) / **passed** |
| Crash does not stop the run | caught, 85 | n/a | see `code-kill.md` |
| Flip flips nothing | caught, 26 | n/a | n/a |
| Stall does not stall: all / all but length 64 | caught / **passed** | n/a | n/a |
| Cut loses nothing: all / one kind of loss | n/a | caught by a control / **passed** | n/a |
| Wrong prediction for `rename` / for torn headers in place | not run | n/a | caught, 2 / caught, 102 |

`power` passes the missing first sync for a sound reason: a header over lost slots fails the Merkle check and the older image takes over. With that sync *and* the Merkle check
gone, `power` fails 15 cases. That `barriers` sees no missing sync is as the design says: the page cache survives `kill -9`.
My first form of the two DLQ plants asked the sink for its length, a call no commit makes, and `barriers` flagged that call; the table shows the corrected form.

## Where I looked hardest, and what I did not check

Hardest: how a landed count comes about in each suite, `power/model.rs`, `allowed_survivors`, and which bytes are at stake at each cut.
Not checked: `long`; a debug build; a hang in action; the other suites (`kills`, `engine`, `matrix`) on my plants; `sweep` over `hostile-short` with the 64 mixed cases of `long`; house rules beyond a
search of these files for clocks, hash maps, floats and `unsafe` (none found). PROOF-514 is the one line in scope without an `@spec` in `src`.
