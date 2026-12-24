# Blind reading: proof-specs.md, sections 1 to 3 (PROOF-001 to 246)

Read: that file only, lines 1 to 309. "Notice" is my guess at how likely an implementer is to see the fork unaided.

**Counts.** 246 lines read. **34 forks**: 12 in commands/run directory/digest/`run` checks, 12 in the kill schedule and
kill runs, 10 in topology/invariants/oracle. Three of them (F1, F2, F13) are lines that contradict each other or leave a
value undefined where the result is directly visible. Line numbers below drop the prefix `NC-GYM-CARD-PROOF-`.

## A. Commands, run directory, digest, checks of `run`

**F1. 194 and 195 against 045.** "their stdout shall differ in no line but `start`" / "print the number of epochs whose image was checked".
- Build 1 prints the epochs this process checked. Build 2 carries the count over from earlier lives (needs a record that no line describes).
- Input: `run --check-invariants`, SIGKILL from outside after epoch 5 of 14, same command again. Build 1 prints 9 or 10 of 14 and exits 2, breaking 045; an uninterrupted run prints 14 and exits 0. 196 pools lives only for a kill run. A rerun on a finished directory has the same trouble.
- Notice: low, until a resumed run exits 2.

**F2. 004 and 005: `generate` and `run` pick different directories.** "`card-year run` shall include the manifest's mutation lines in the hash".
- Build 1 follows the words: only `run` includes mutation lines. Build 2 uses one function for both commands.
- Input: `generate --fixture hostile`, then `run --fixture hostile`. Build 1 generates a second copy in another directory; build 2 runs the first.
- Notice: medium. Also open: whether the hashed lines carry newlines, whether the version comes first or last, and how it is written; each changes `<h>`.

**F3. 058 against 023 and 048: `--fresh` and a refusal together.**
- (a) `epochs.tsv` starts `format 2`, `run --fresh`: build 1 exits 65, every file unchanged; build 2 removes the file (058) and runs.
- (b) `run --fresh` with world parameters that differ from the manifest: build 1 removes savepoints and sinks, then exits 65; build 2 refuses first. 048 protects only ingress and manifest, so both satisfy it, and build 1 destroys a finished run.
- Notice: low for (b), which is the harmful one.

**F4. 022, 023, 027: a torn first line.** `epochs.tsv` is empty or holds `form` or `format 1` without newline after a kill during creation.
- Build 1: not `format 1`, exit 65. Build 2: partial line, remove it and write `format 1` again. Build 3: remove it and append without a format line (022 speaks only of creation).
- Notice: medium. A first line that is no `format` line at all is also not covered.

**F5. 024, 028, 078: does a fresh start write a `life` line?** "When a restore ends".
- Build 1 writes `life 0`, epoch 0, offset 0 on a fresh start. Build 2 writes none, because nothing was restored.
- Input: fresh run, killed after epoch 1, resumed. Build 1 numbers the lives 0 and 1; build 2 numbers both 0.
- Notice: medium.

**F6. 024 and 026: order and life number at a restore.** Build 1 writes the `life` line, then the missing epoch line with the new life number. Build 2 writes the epoch line first, or with the number of the life that committed it.
- Input: kill between commit close and the append. The bytes of `epochs.tsv` differ. Notice: low; harm small (070, 111 and 239 ignore the life number).

**F7. 029 and 033: when does exit 74 happen?** Build 1 stops at the first failed append or copy. Build 2 finishes the stream, writes `export.bin` and `digest.txt`, then exits 74.
- Input: `images/` not writable, `--keep-images all`. Build 1 leaves one epoch installed, build 2 all. Notice: low.

**F8. Exit code when two conditions hold.** 192/193 say continue and exit 1; 033 says 74; 016 implies an engine code.
- Input: invariant violated at epoch 3, image copy fails (or engine error) at epoch 5. Build 1 exits 1, build 2 exits 74 or the engine's code. 014 covers only "after the engine returned success"; 015 ranks 2 below 1 but nothing ranks 74.
- Notice: low.

**F9. 030, 031 and 015: selected epochs that this run does not install.**
- Input: `--keep-images 99` with 14 epochs; or `--keep-images all` on a run resumed at epoch 5 whose epochs 1 to 4 were never kept. Build 1 exits 0. Build 2 exits 2 ("could not carry out something it was asked to do"). Build 3 exits 64 for 99.
- Related (032, "has no copy"): a kill during the copy leaves a short `epoch-5.img`. Build 1 sees a copy and keeps the short file; build 2 copies through a temporary name. Notice: low.

**F10. 034, 035, 037, 054: does "completes" include a run with a failed check?**
- Build 1 always writes `export.bin`, `digest.txt` and the `digest` line and then exits 1. Build 2 writes them only on success. 054 also does not say whether failed checks go to stdout (then inside `digest.txt`) or stderr.
- Input: any run whose verdict is not a pass. Notice: medium. For a kill run, 034/035 do not say whether the run directory itself gets these files; 113 deletes the two directories that hold them.

**F11. 046, 048 and 004: a directory that already holds something else.**
- (a) `generate --dir X` for seed 2 where X holds the stream of seed 1 with savepoints: build 1 overwrites the ingress, build 2 exits 65. Only `run` has a rule.
- (b) `run --dir X`, X with `ingress.bin` or `sp.a` but no manifest: build 1 generates over it, build 2 refuses.
- (c) `run --dir X --fixture golden`, X holding a mutated copy of `golden`: the parameters are equal, so build 1 runs the mutated stream; build 2 compares mutation lines too and exits 65.
- Notice: medium for (a), low for (c).

**F12. 009: `export DIR` "shall write the `savepoint export`".** Build 1 writes it to stdout; build 2 to `DIR/export.bin`. Exit code with no valid image is not stated. Notice: high, but each would simply choose.

## B. Kill schedule and kill runs

**F13. 087, 088, 089, 096, 153: is the kill before or after the call?** "its instant shall be call `d2 mod 16`".
- Build 1 kills on entry, the call not made. Build 2 makes the call, then kills. Only `tick` (092) and torn writes say which.
- Input: untorn `commit` kill on the header `write_at` of an in-place commit, or on the creation rename. Build 1 leaves survivor `e-1`, build 2 leaves `e`; every later plan of the schedule then differs through `s`. In `barriers`, build 1 never tests "call done, next not begun" after the last call, build 2 never tests before call 0.
- Notice: medium. Each build is consistent with itself, so no check exposes it.

**F14. 084 and 085: `k` "kills left".** Build 1 counts the kill being planned, build 2 does not.
- Input: `E`=100, `s`=40, fifth from last kill, `d1`=22. Build 1: `w`=120/6=20, target 43. Build 2: `w`=120/5=24, target 63.
- 085 uses `w` for life 0 without saying `s`=0 and `R`=`E`. Notice: medium; harm: the same seed gives another schedule.

**F15. 101, 108, 124: tails and topology of life 0 and of the finishing life.**
- "When the kill-run parent starts a life" covers both by its words. Build 1 appends tails before life 0 (creating both sinks before any record) and gives the finishing life the drawn topology and tails. Build 2 gives life 0 none and finishes with default topology and no tail, as 124 does for explicit plans.
- Input: any `--kill-seed` run; the first and last lines of the kill list differ. Notice: medium.

**F16. 101: bytes from `SplitMix64::new(d10)`.** Build 1 takes 8 little-endian bytes per draw as one running stream. Build 2 starts a new draw for the DLQ tail. Build 3 takes one byte per draw.
- Input: `d8 mod 512`=5, `d9 mod 512`=5. The DLQ tail differs. Notice: medium; harm small, since restore cuts the tail off.

**F17. 100: "its ownership verification from `d7`".** Build 1: remainder 0 is off. Build 2: remainder 0 is on (165 and 166 list "on and off"). Input: `d7`=0. Notice: high that it is open; still a coin toss.

**F18. 090 and 093: position `p` at the start of a pull.** "cut short at `p` the pull that would cross `p`, and kill at the next pull".
- Input: `s` = target - 1 and `d2 mod length`=0, so the first pull of the life starts at `p`. Build 1 returns zero records and kills at the following pull. Build 2 kills at once. If an empty pull means end of input to the engine, build 1's life ends without its kill (127).
- Notice: low until a seed hits it; likely hit within 25 kills on a short stream.

**F19. 090: does the interval contain its CHECKPOINT?** *Interval* is defined only in the design. Build 1 counts from after CHECKPOINT `e-1` through CHECKPOINT `e`; build 2 stops before CHECKPOINT `e`.
- Input: interval of 10 records plus CHECKPOINT, `d2`=10. Build 1 kills before the CHECKPOINT is read, build 2 at the first record. Notice: high if the design is at hand.

**F20. 087, 088, 153: which seam calls are counted?** Build 1 counts calls on all four seams from all threads. Build 2 counts only the sink and storage calls of the committing thread.
- Input: partition `1,1,1`; the source thread pulls while the last stage commits. Build 1's call 5 depends on scheduling, so 126 and 123 fail now and then; build 2 is stable. Notice: medium, as a flaky test.
- Same root: 079 recognises a commit only by calls after the egress `sync`, yet index 0 must kill at that `sync`. Build 1 predicts it from the barrier list; build 2 cannot land index 0 at all.

**F21. 118 to 122: the text of a kill list line.** "each line shall start with a `--kill-at` argument".
- Build 1 prints `--kill-at <plan>`, build 2 prints only `<plan>`. The plan's syntax, field order and comment mark are nowhere. For classes that ignore a draw (cut of `restore`, ring of partition `3`), build 1 prints the draw, build 2 prints 0 or `-`. Whether the finishing life has a line, and whether `kills.txt` equals the printed list, is open.
- Input: any kill run. Notice: high.

**F22. 125, 127, 129, 115: what follows a kill that did not land?** Build 1 stops, reports and exits 1. Build 2 runs the remaining lives and exits 1 at the end.
- Input: a `--kill-at` plan for an epoch already passed, followed by two more plans. Build 1 leaves one `life-<j>.tsv`, build 2 four. Notice: medium.

**F23. 106 and 059: the kill directory's name.** `kill-…/` is never spelled out. Build 1 uses the seed only; build 2 seed and number of kills.
- Input: `--kill-seed 7 --kills 5`, which failed and kept its evidence (114), then `--kill-seed 7 --kills 25`. Build 1 deletes the evidence of the first. For `--kill-at` there is no hint of a name. Notice: high that it is missing, low that evidence is lost.

**F24. 104, 105, 112, 113: smaller gaps of the kill run.**
- Fewer than 2 barriers: exit 64, but the barrier list needs the stream. Build 1 generates (046) and leaves it; build 2 leaves no file, as 001 does for other 64s.
- `--partition` or `--batch` with `--kill-seed`: build 1 applies them to `reference/`, build 2 calls them contradictory (64).
- `start` line of the printed summary: build 1 prints the finishing life's resume point, build 2 the reference's `fresh`.
- Exit 2 (195): build 1 removes `reference/` and `killed/` (nothing failed), build 2 keeps them (not a success).
- Notice: low.

## C. Suites, topology, invariants, oracle

**F25. 139: a fault that did not land.** "count it apart from the passed cases". Build 1 fails the suite, build 2 prints it and exits 0 if the floors hold, build 3 exits 2 (015). Input: 1 of 100 kills does not land. Notice: medium.

**F26. 166 and 167: the `fast` matrix.** "batch size 1 and 4096, ring capacity 1 and 1024 and verification on and off for the partitions `2,1` and `1,1,1`".
- Build 1 crosses the axes: 4 + 2×8 = 20 cells. Build 2 varies one axis at a time: 4 + 2×6 = 16. 167 compares with a number the same author computes, so it catches neither.
- Input: `attack matrix` at `fast`. Notice: low. 165 states its 60 cells; 166 should state its number.

**F27. 182, 188 and 015: exit code when an invariant is skipped.** Build 1: `card-year check lone.img` with nothing violated exits 0. Build 2 exits 2, since V14 to V17 "could not" be evaluated. Same question for a barrier that is not clean (176). Notice: medium.

**F28. 183 and 185: which image is "previous"?**
- (a) `check --previous P` where P is three epochs older, or newer: build 1 evaluates V18 anyway, build 2 reports it skipped, build 3 exits 64.
- (b) `check` on a run directory: build 1 uses the other savepoint file as the previous image, build 2 looks only in `images/` and skips V18. Notice: medium.

**F29. 177 and 178: "is a control record".** Build 1 decides by the record's kind. Build 2 requires that it also passes host validation.
- Input: a TICK with a wrong CRC between the last good TICK and the CHECKPOINT of a mutated fixture. Build 1: clean, V14 to V16 evaluated. Build 2: not clean, skipped; the counts of 180 differ. Notice: low.

**F30. 212 against 208 and 217: outcome of a push after END_OF_STREAM.** Only the slots are fixed. Build 1 returns an empty outcome; build 2 returns the normal outcome (egress or dead letter); build 3 an error.
- Input: a valid authorization after END_OF_STREAM. Build 2's expected egress in `compare` has one record more than a sink of an engine that stops there. Notice: medium.

**F31. 220: "the last epoch" of an unfinished run.** Build 1 takes the last barrier of the stream; the image is missing, so it makes one again (222), finds no line to check (223), then reports the short sinks: exit 1. Build 2 takes the newest installed epoch, finds it correct, then compares whole sinks (219) or only up to that epoch: exit 1 or 0.
- Input: a run killed after epoch 5 of 14, then `compare`. Notice: medium.

**F32. 222, 223 and 230: a damaged image.** "When one byte of a slot … of a finished run is changed, `compare` shall report that slot".
- Build 1 loads only valid images: the changed `sp.a` fails its root, counts as not kept, is made again, matches: exit 0. Build 2 reads the slot bytes unverified and reports the slot. The file to change (`sp.*`, `images/`, `export.bin`) is not named; a build that reads `sp.*` never sees a change in `export.bin`.
- Notice: high for the test's own file, low for the others.

**F33. 228: "the latest ingress records addressed to that slot, at most eight".** Build 1 looks back from the CHECKPOINT of the differing epoch, build 2 from the end of the ingress. Order (oldest or newest first) is open too.
- Input: a difference at epoch 3 of 14. Build 2 prints records that cannot have caused it. Notice: medium.

**F34. 070: when are the `epochs.tsv` lines compared?** Build 1 at the start, exiting 1 before any work. Build 2 at the end, after installing epochs and writing `export.bin`. Input: a file with two conflicting lines for epoch 3 and a stream that is not finished. Notice: low.

## Terms used but not defined, values needed but not stated
- From the design's §1.1: *barrier list*, *epoch*, *interval*, *life*, *survivor*; which seam call makes an epoch survive (081 defines "closed", not "installed"; after a creation rename without `sync_dir` they differ).
- Formats: the separator in `digest <hex>`; labels and order of all other stdout lines (037 to 042), and whether zero counts appear; "record count" of the export (041); separators, line tag and root encoding in `epochs.tsv`; `life-<j>.tsv`; the syntax of `--keep-images LIST` and `--epochs`.
- `kills` suite: number of schedules, seeds and kills per stream (150, 151); floors in the "table of scale constants" (142); "half its length" of an odd write (154).
- How a restart ends a pause: the name of the file the parent creates (075).
- Exit code when an engine error ends `run` (016), and for `check`, `report` or `export` on an unreadable image.
- Lines blocked by the missing documents: 004, 005, 216 (manifest lines, run tag); 007 (property ids); 010, 011, 042 (codes, states, flags); 082, 101 (`SplitMix64`, `splitmix64_once`); 078 to 081, 087 to 089 (call sequences of commit and restore); 116 (`time_limit()`); 174 to 186 (V1 to V18); 206 to 214 (types of `Model`, slot layout, CRC).
- Checked and sound: the digest preamble is 28 characters plus newline, 29 bytes (036); the 60 cells of 165 add up.

## What I would have had to ask before starting
1. Does a kill at call `n` strike before or after that call, which calls count, and does `k` include the kill being planned?
2. Which plan do life 0 and the finishing life of a seeded run get, and what exactly is the text of a `--kill-at` plan?
3. What is the order of the checks and exit codes when several hold (`--fresh` with a refusal, 74 with 1, skipped with 2), and what may a refusal already have removed?
