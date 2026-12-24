# Blind reading: `proof-specs.md`, sections 4, 5 and 6 (PROOF-247 to PROOF-416)

Read: that one file, all of it; sections 1 to 3 as context only. No other document, no source.

**Counts.** 170 lines read. 32 forks: 13 serious (S), 19 smaller (M). 4 lines or groups blocked on another document.
"Notice" is my guess at how likely an implementer is to see that there was a choice.

## Serious forks

**S1. 139, 142, 299, 358, 415, 015: exit code when a fault did not land.** "shall count it apart from the passed cases".
Only `sim` (299) and `power` (358) say that landed != planned fails the suite.
- Build 1: in `barriers` and `engine` an unlanded fault is printed, and the suite exits 0 if all floors are met.
- Build 2: it exits 1 like `sim`. Build 3: it exits 2, because 015 says "could not carry out something it was asked to do".
- Input: `attack engine` with one 335 round that did not overlap, everything else green. Notice: medium.

**S2. 357: what "fail" means.** "require at least one restart to fail" (model whose `sync_data` makes nothing durable).
- Build 1: a restart returns an engine error. Build 2: a restart breaks one of the suite's requirements, e.g. 351.
- Input: every unsynced effect lost after commit 3 closed. The restart finds no image, starts at 0 and finishes with correct outputs. Build 1 counts no failure, build 2 counts one. If all cuts look like this, the suite is red in one build and green in the other.
- Also open: does the model weaken only `sync_data`, or the sink `sync` too? 344 names them separately. Notice: low.

**S3. 345: unit of loss.** "each unsynced length change and each unsynced 4 KiB page of a write on its own".
- Build 1: the choice is per (write, page), so an older unsynced write can survive while a later one to the same page is lost.
- Build 2: the choice is per dirty page of the file; the page is either its last synced or its latest content.
- Input: two sink appends of 128 bytes into one page with no sync between. Build 1 can keep only the second; build 2 cannot.
- Undefined combinations: page kept but its length change lost (dropped, or does it extend the file?); length kept but page lost (zeros?); several length changes, truncate then append, lost separately. Notice: medium.

**S4. 346: lost creation with kept rename.** "each creation, rename and removal ... on its own".
- Build 1: independent coins; a kept rename of a lost creation still yields the new name.
- Build 2: a rename whose source was lost is a no-op, so the target name keeps its old file or is absent.
- Input: cut after the rename and before `sync_dir`, creation lost, rename kept. The survivor is `g` or `g-1`. 352 allows both, so the difference stays hidden, but coverage differs. Notice: medium.

**S5. 330 with 325: comparing a run that failed.** 325 requires the raw run over a cut ingress to fail with `NC-E-INPUT-TRUNCATED`; 330 requires the oracle to agree "on every byte of egress and DLQ" for that same run.
- Build 1: compare the whole sink files left on disk. Build 2: compare only up to the last committed offsets.
- Input: `short` cut inside its last record, with egress pushed after the last commit and not flushed when the error returned. Build 1 is red, build 2 green. Also unstated: whether the oracle is given the partial record. Notice: medium.

**S6. 304, 319, 316: which guard the attack is meant to hit.** "resumed over an edited stream", "under a manifest with another `approvals_per_account`".
- Build 1: write the edited ingress and a matching new manifest (kind `edited`); the refusal comes from the run tag.
- Build 2: edit only the ingress, or only the manifest; any earlier ingress/manifest consistency check refuses with 65.
- Both are green, but build 2 never exercises the run-tag guard. In 316 two causes also apply: ingress not matching the manifest, and 055. No line requires the cause of the 65 to be checked.
- Input: a mutant that removes the run-tag check. Build 1 kills it, build 2 lets it survive. Notice: low.

**S7. 339 to 341 with 051 and 067: the stream that commits before its first TICK.**
- Build 1: insert an extra CHECKPOINT into `short`. The barrier list is then longer than the base's `records_checkpoint`, 067 forces exit 1, and 051 passes a wrong last epoch.
- Build 2: move or renumber so the count stays equal, or recount `records_checkpoint` in the edited manifest; exit 0.
- 341 says only "require it to finish with the slots, egress and DLQ the oracle predicts" and gives no exit code.
- Input: 341 in build 1 exits 1 with correct bytes. A suite that asserts exit 0 is red; one that asserts bytes only is green. Notice: medium.

**S8. 285 to 287 with 098 and 272: expected survivor after a torn header write.** 098 counts the epoch as installed when the first 128 bytes match, but is written for "the kill schedule".
- Build 1: the sweep applies 098 to every header write. Build 2: it does not for a creation commit, because the file is not yet renamed; the survivor is the older epoch whatever the tear length.
- Input: creation commit torn at 128 or 4,095 bytes. Expected survivor new (build 1) or old (build 2). No line in section 5 states the expected survivor for tears of 0, 128 or 4,095 bytes.
- Build 3 reads the "expected survivor" from the images after the fault, which makes 272 nearly self-fulfilling. Notice: medium.

**S9. 282, 283: crash "at" an operation.** "crash once at every storage operation".
- Build 1: the operation does not take effect. Build 2: it takes effect and the crash follows.
- Input: crash at the creation rename. Survivor `g-1` or `g`. Section 6 says "after every storage call" (349), so the two words may or may not mean different things. Whether reads and opens count as storage operations also changes the planned count. Notice: high.

**S10. 361, 362: what follows a kill that found the life ended.** "shall draw another kill in its place".
- The ended life has normally finished the stream, so its directory is complete.
- Build 1: keep the directory and start another life; it has nothing left to do and ends at once, so later kills miss too and the suite can run into the ten-times limit.
- Build 2: discard the directory and restart the run from record 0; earlier landed kills of that run are kept or dropped, unstated.
- Input: `hostile`, 10 kills planned, third delay longer than the remaining run. Notice: medium.

**S11. 335 to 337: "overlap".** "are started at once on one directory and overlap".
- Build 1: overlap means the process lifetimes intersect. Build 2: it means the lock was contended.
- Input: B starts while A is alive but reaches `command.lock` just after A released it. Both exit 0. Build 1 is red (335), build 2 counts not landed. Under load this makes build 1 flaky.
- Also unstated: number of rounds, and whether a round that did not land is repeated. Notice: medium.

**S12. 386, 387: "shall start no timed run".**
- Build 1: wait until the load falls or the lock is free. Build 2: exit at once, with 2 (by 015) or 75 (as 020 does for a held lock).
- Input: `measure --lock F` while another process holds `F`: a hang, 2 or 75. The defaults without `--max-load` or `--lock` are not given either. Notice: high.

**S13. 401: the evidence line.** "one line with date, revision, build profile, command, and the counts planned, landed, evaluated, passed and failed".
- No separator, labels, date format or time zone.
- "evaluated" is a count per assertion in 140 but one number here: a sum over assertions, the minimum, or the number of cases with any evaluated assertion.
- "planned" and "landed" for suites without faults (`matrix`, `oracle`, `determinism`): 0, `-`, or the case count.
- `attack all --record`: one line per suite or one in total; command as typed or per suite.
- Input: `attack oracle --record`. Any two builds write different lines. Notice: high for the format, low for "evaluated".

## Smaller forks

**M1. 250, 251: order of mutations.** "every mutation kind ... applied twice". Kind by kind (a,a,b,b) or in rounds (a,b,a,b); one seed for all or one per application. The bytes of `hostile` and its committed SHA-256 differ. For 252 and 253 no line says that the seed is constant.

**M2. 267 with 168: `--write-golden` and disagreeing cells.** "shall write the goldens only if the oracle agrees". Build 1 writes when the oracle agrees with one reference run. Build 2 also requires all cells to agree with each other. Input: a defect only at ring capacity 1. Build 1 writes and then fails or passes, unstated. Unstated too: whether 168 still compares with the old goldens in this run.

**M3. 266: ingress changed.** Either report only the ingress and skip the pipeline comparison, or report the ingress and still list the egress, DLQ and export mismatches. Input: a generator change.

**M4. 270: "another topology".** Another partition, or any change of partition, batch, ring or verification. Input: a restart at `2,1` with only the batch size changed; legal in one build.

**M5. 288 to 292, 300: which images get flips in which regions.** Build 1 flips all six regions in the older, the newer and every image. Build 2 covers each region once overall. 300 compares detected with applied "at a restore that reads the flipped image": whether a restore that takes the newer image also "reads" the older one decides if those flips count. Bits per region and the epoch attacked are unstated.

**M6. 293: owner and outcome.** The line names no suite, so it is either an `attack sim` case or a separate test. "finish with the digest" does not say exit 0.

**M7. 294, 295: number of stalls.** Full product (2 sinks x 3 lengths x 3 records x partitions), or each length with one chosen record. Planned counts are 54 or 18 at three partitions.

**M8. 298: "all 64 records".** Build 1 counts only the 64-record stall that ended by its length. Build 2 counts any stall during which at least 64 records were handed out, so a 100,000 stall ended by the input counts. Input: every 64 stall ends as "pipeline full". Batch and ring sizes are not fixed for stalls; at ring capacity 1 and batch 1, build 1 cannot pass.

**M9. 297: "the pipeline was full".** Detected by a timeout without a pull, or by counting records in flight. A slow machine prints a different reason under the first.

**M10. 299 for stalls: "landed".** The stall began, or it lasted its full length. Input: a 100,000 stall in partition `3`. Under the second reading it never lands and the suite always fails.

**M11. 326, 327: raw or guarded.** Neither is named; other lines always name one. If guarded, no exit code is given.

**M12. 330: "a stream with a cleared CRC flag".** Only the streams of 326 and 327, or also the 2^63 CHECKPOINT with its flag cleared (310).

**M13. 331 to 334: how a process is paused "after a commit".** 075 gives a planned pause for a life. For a plain `card-year run` (332, 333) it is either a hidden flag or variable, or `SIGSTOP`. The pause falls before or after the line is appended to `epochs.tsv`.

**M14. 350, 358: number of cases per cut.** All-lost and all-kept only, or plus N seeded mixtures; N is unstated. Whether the variant runs of 355 to 357 are in the planned count is also unstated.

**M15. 374, 375: a mutant the named test misses and the fast tier catches.** Listed as killed with exit 0, or flagged because the named test is wrong. A hang in the fast tier is not covered by 372 or 373. After a broken or survived mutant, go on or stop.

**M16. 409: who edits `BREAKS.md`.** `attack mutants` writes the section itself, or a person does and a test checks it. Under 403, does a listed surviving mutant need all nine fields?

**M17. 385, 390, 391: statistics.** Percentiles per run and then median/min/max of three, or percentiles of the pooled samples. 390 starts at "the return of the pull"; 391 says "from the pull", entry or return. 391 names no partition.

**M18. 398 to 400: what happens to `FILE`.** Rewrite everything but *Attack runs*, or replace only the measured tables and keep hand-written text. If `FILE` does not exist, is an empty *Attack runs* section created, and does 401 create it?

**M19. 416 with 338: reproducing a two-process round.** 416 exempts only `external`, yet 338 calls these `engine` rounds `not replayable`. Print a command anyway, or none.

## Lines that need another document (not forks)
- 273 needs the commit-order rules (engine). 274 needs the invariants (rules).
- 282 and 284 need the simulator's meaning of a crash: whether completed but unsynced writes survive it.
- 321, 322 and 324 need the mapping from engine errors to exit codes, and which check gives 65 rather than a failed verdict (1). 317 needs to know that the engine accepts a first epoch above 1.
- 247 to 253 need the parameter set `slice`, the mutation kinds, and whether "cycle days 5 to 7" is inclusive (world).

## Terms used without a definition, values never stated
- Terms: "scale constants" table (142, 143; no contents given), "fast tier" on a mutant (374: `cargo test` of 412, or `attack all --scale fast`), "expected survivor" (272), "cursor" (305, 316), "edited" manifest and whether it recounts `records_checkpoint`, "case" (unit of 139, 415, 416).
- Values: mutation seeds; kills per `external` run, the delay range and its zero point; time limits of a simulator run (275) and of a mutant's test (372); two-process rounds; seeded cuts per call; epochs for bit flips and the restarted run of 283; rounding of "half its length" for odd lengths; streams used by P1 to P5 and the kill point of P4; flags that select one case for 416; the path of `RESULTS.md` when run from another directory.

## What I would have had to ask before starting
1. When a planned fault does not land, or evidence is thin, in a suite other than `sim` and `power`: is that exit 0, 1 or 2?
2. For each fault point (crash at a call, torn header by commit kind and length, lost page/length/name), which epoch must survive, and does "restart fails" mean an engine error or a broken requirement?
3. How are the attacked directories built (edited ingress with or without a new manifest, recounted or not), and must a refusal be checked for its cause as well as its 65?
