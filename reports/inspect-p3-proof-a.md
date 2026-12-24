# Inspection: proof-specs.md sections 1 to 3 (`NC-GYM-CARD-PROOF-001` to `-246`)

Files as read 2026-12-23 22:31 to 22:35. `proof-specs.md` and `proof-design.md` dated 22:29:43, `engine-design.md` 22:27, `world-design.md` 22:24.
`rules/rules-specs.md` exists and changed at 22:32:29, during this inspection; only its facet table and `rules-design.md` were used.
Nothing was built or run. Engine statements come from reading `crates/` and `conformance/runner/`.

**Counts.** 246 lines inspected. 9 BLOCKING, 23 NON-BLOCKING, 8 FORKS (F1 to F3 are blocking for the byte-derivable schedule). Line numbers below are the last three digits of the ids.

## BLOCKING

**B1. No line says whether the planned call is performed before the kill.** 072, 073, 087, 088, 089.
"its instant shall be call `d2 mod 16` of the target epoch's commit". Design §5.2 step 1: "at the planned call it performs the call". Only torn writes (076), sink records (077), ticks (092) and pulls (090) have a line.
Why: at the `rename` of a creation, or the whole header write in place, the survivor is `g` if the call is performed and `g-1` if not. Two implementers predict different survivors and print different lists.
Fix: "When a life reaches a planned `commit` or `restore` call that is not torn, the probe shall complete that call and then kill." Say the same, or the opposite, for the call that `after` lands on.

**B2. No line states the survivor a plan predicts, nor which call installs an epoch.** 130, 098.
130 compares the disk with "the epoch the plan predicts as survivor". The rule is only in the design: the Survivor column of §5.3 and "installing call" in §5.2. 043, 055 and 066 also use "installs"/"installed" without a definition.
Why: 130 is the central check of the leaf. A parent that takes the "prediction" from the images satisfies the text and compares the disk with itself.
Fix: one line per outcome (`commit`: `g` once the rename, or the complete in-place header write, was performed, else `g-1`; `restore`: `s`; `source`, `egress`, `dlq`, `tick`: `g-1`; `source` at END_OF_STREAM: `E`), and "the parent shall compute the predicted survivor without reading the images after the kill".

**B3. The torn-header rule is wrong for a creation commit.** 098.
"count its epoch as installed only when the first 128 bytes of the file equal the first 128 bytes of the new header" is not limited to a commit in place. In a creation commit the header goes to `sp.x.tmp` (`savepoint.rs`, `commit_create`), and the rename comes two calls later. Design §6.1 says so: "A torn creation header is in a temporary file, which restore deletes".
Why: 155 and 156 tear at 128 bytes, and 154 at 2,048 and 4,095, for epochs 1 and 2, which are creations. The rule predicts `g`; the disk holds `g-1`; 130 fails on a correct engine at every scale. A seeded kill at `g = 2` with cut 128 does the same.
Fix: scope 098 to "the header write of a commit in place"; add "a torn header of a creation commit shall leave its epoch not installed".

**B4. Taken literally, 079 makes commit calls 0 and 1 impossible to hit.** 079 against 087 and 153.
"shall take an egress `sync` as the opening of a commit only when a DLQ `sync` and then a storage call follow it". To kill at call 0 (egress `sync`) or 1 (DLQ `sync`) the probe must know it is in a commit before the storage call exists.
Why: a probe built and tested to 079 can never land `commit:g:0` or `:1`. One that guesses can take the END_OF_STREAM sync for a commit. 2 of 16 commit draws, and two calls of every epoch in 153, are affected.
Fix: keep 079 for what the probe records; add "a kill at commit call 0 or 1 is located by the ordinal of the egress `sync` in the life, and does not land when that `sync` is the one at END_OF_STREAM".

**B5. `attack kills` contains an assertion that can never be evaluated, and the specs then require the suite to fail.** 133 (and "or at 0 for survivor 0" in 134) with 085, 086, 142, 143, 150 to 152.
085 gives life 0 a target of at least 2, so epoch 1 always survives (design §5.3 says this). The suite runs only seeded schedules. The survivor-0 check is therefore evaluated 0 times, while 143 demands a floor of at least 1 for "every assertion of every suite" and 142 fails the suite below it.
Why: one implementer gets a suite that always fails; another folds the check into 130 and never notices it does not run.
Fix: have `attack kills` also run a fixed `--kill-at` plan with a kill in epoch 1, or state that the survivor-0 assertions belong to `barriers` only.

**B6. `attack barriers` is not required to make the recovery checks, nor to fail when kills do not land.** 153 to 164 with 127 to 137.
127 to 137 bind "the kill-run parent", defined in the header as "the process of `card-year run --kill-seed` or `--kill-at`". The suite is neither. Design §5.6: "The five checks of §5.5 apply to each kill". 139 only counts a miss "apart from the passed cases"; 129 is about `card-year run`; the lines that fail a suite on planned != landed exist only for `sim` (299) and `power` (358).
Why: a recovery that replays from record 0 after every kill passes 164, whose digest and epoch lines are equal. That is X1 of design §14, in the exhaustive suite. A suite in which half the kills missed also passes.
Fix: "After each kill of `card-year attack barriers` the suite shall make the checks of 127, 128 and 130 to 135", and "If the landed count of a kind of kill in `attack kills` or `attack barriers` differs from the planned count, the suite shall fail".

**B7. The floor of an unconditional assertion is lost.** 142, 143.
Design §1.3: "An assertion without a condition has the number of cases as its floor." The specs ask only for "a floor of at least 1".
Why: the survivor check could run after 1 of 500 kills and the suite would pass. This is the weakness §1.3 exists to prevent.
Fix: add "The floor of an assertion without a condition shall be the number of cases the suite ran."

**B8. `compare` can pass on an epoch the compared run never committed.** 222, 223.
When an image is missing, `compare` makes one with a second run and fails only if its `state_root` "differs from the compared run's line in `epochs.tsv`". When there is no such line there is nothing to differ from. The epoch is then checked on the image of the second run: an engine run is compared with the oracle, but not the run that was asked about.
Design §9.2 is stricter: such an image "is used only when its `state_root` equals the line". Reachable with `--epochs all`, or on a run that stopped early, whose last epoch `E` is in neither image. The sinks catch some of these cases, not a commit that was silently left out.
Fix: "If `epochs.tsv` of the compared run has no line for a requested epoch, `card-year compare` shall exit 1 and name the epoch."

**B9. Two leaves disagree on the use of `requests_expected_approved`.** 050 against world-design §1 and §6.3.
050 passes it to `start` as the expected number of egress records. World §6.3: "no harness takes them as the expected result of a run"; world §1: the generator's expectation is "never used as the expected result of a run".
Fix: change the two world sentences (the proof Decisions table gives the reason: the count came from the oracle), or take the number from the oracle in 050.

## NON-BLOCKING

**Checks that might not run, or that compare a thing with itself**
- **N1. 073, 128: evidence can be an echo.** A child that copies its plan into `life-<j>.tsv` "names the planned instant". Require the evidence to hold what was observed (call name, ordinal, file, offset, bytes written, epochs closed in this life) and the parent to compare it with the plan. A probe that kills at the wrong call with the same survivor is otherwise invisible.
- **N2. 098 with 130.** For a torn header in place, the probe reads the file back to decide the prediction, and 130 then reads the same file. The parent can predict it from the older image's header, the new header and the cut.
- **N3. 089 with 128.** A plan with index 14 lands as `after`. Read literally, the evidence does not "name the planned instant" and the kill did not land. State that `after` satisfies any index past the end.
- **N4. 089, 148: `after` hides a probe that ends the phase too early.** Such a probe reports most kills as `after`, and 147 and 148 need one kill each. From the source, a commit has 11 calls (creation, or in place from the cache) or 13 (first after a restart); a restore with two images has 17 including `restore_sidecar`. A test over one real commit of each kind should assert the ordered call names.
- **N5. 070 can hardly be evaluated in a kill run.** A closed epoch is never committed again there, so no epoch gets two lines. The case arises when the newer image is lost (N5 of design §10, 318). Add a test with two differing lines.
- **N6. 242, 245, 246: the scan can pass over nothing.** No line requires that a file was scanned. 246 plants identifiers, but neither a floating-point literal nor `unsafe`. Require that named files of both packages were scanned, and plant both.
- **N7. 167.** "The number computed from its axes" comes from the same table as the loops. Pin 60 cells (165) and 20 cells (166; my count, 4 + 2 × 8) in the test.
- **N8. 169.** The reference cell (partition `3`, defaults) is itself in the matrix and equals itself. Exclude it from the evaluated count.
- **N9. 150 to 152: no number of schedules or kills** at `fast` and `release`, and nothing for the "more seeds" of `long` (design §3). Name the scale table and a minimum.

**Scope**
- **N10. "`card-year run` shall" is used for things a life must do.** The lives run as `card-year life`. 022 to 033, 050 to 053, 066 to 070, 190 and 191 do not say they apply to a life. 111 needs the epoch lines, and 136 is weak unless the finishing life passes expected values. Fix in the header: "lines about `card-year run` that concern `epochs.tsv`, images, expected values and checks hold for each life too", with exceptions named.
- **N11. 002 against 047 and 048.** 002: with no world flag `run` "shall use the world parameter set `slice`". 047: with a manifest present it uses the manifest's stream. An implementer who fills in the default first makes `run --dir D` over `golden` exit 65. Add to 002 "and the run directory has no manifest".
- **N12. 055 against 061.** 055 has no "Where `--fresh` is not given". Read literally, the guard refuses the `--fresh` that 056 recommends.
- **N13. 071 against 074, 076, 077, 090.** "forward every … call … unchanged" is universal; cut pulls, torn writes and blocked calls are exceptions. Add "except at a planned kill or pause". Name `start_writeback`, `restore_sidecar` and `sidecar_offset`: they are provided trait methods, so a wrapper that forgets them compiles and silently does nothing.
- **N14. 090 when no pull crosses `p`.** If a life resumes exactly at `p`, or a pull ends there, there is nothing to cut short. Say "the probe shall kill at the first pull after the restore that would start at `p`, having cut short any pull that would cross it".
- **N15. 084, 085 read alone.** "`k` kills left" does not say that it includes the kill being planned (design: `k = M - j`). 085 uses `w` without defining it; `R = E` and `k = M` there. Division truncates; say so.

**Coverage: in the design, without a line**
- **N16. §5.4:** the `PLAN` grammar, the word `after` as an accepted index, the meaning of `index` and `cut` per class, `finish`, the hexadecimal fill seed. 118 and 119 name fields, not syntax.
- **N17. §5.1:** `reference/` uses the default topology (105 does not say so). §2.1: the directory names `kill-<K>/` and `kill-at/`. §2.3: the directory sync after a `--fresh` removal, and holding `lock` until `start` is called.
- **N18. §4:** the labels and order of the printed lines, the `stream` line, and which run's `start` line a kill run prints (112 says only "the summary").
- **N19. §9.1:** `Model::slot_count`; the outcome "with nothing set" for a record after END_OF_STREAM (212 covers only the slots); the types of `Params`, `DeadLetter` and `Outcome`, on which the world leaf also builds. Cite §9.1 in 206 to 213.
- **N20. §11.1:** "One kill schedule run twice gives the same kill list" belongs to `attack determinism`; 126 states the behaviour and no suite line runs it. §8: the killed run of 200 is over `hostile-short`; the line names no stream.
- **N21. 009:** neither spec nor design says where `export` writes without `--out`, or the exit code when the directory holds no valid image.

**Wording**
- **N22. 036:** "the 29 ASCII bytes `nanocrick card-year digest 1` plus newline" reads as 29 bytes and then a newline. The text has 28 characters; 29 includes the newline.
- **N23. 023, 027:** a kill can leave `epochs.tsv` empty or with a cut first line. After 027 removes the partial line there is no `format` line at all, and no line says what follows. Suggest: treat an empty file as newly created.

## FORKS (both readings stated, none chosen)

- **F1 (blocking for the schedule). 100, ownership verification "from `d7`, … by remainder".** (a) `d7 mod 2 = 1` means on. (b) The list is on, off as in 165, so remainder 0 means on. Differs for every life: `/v0` or `/v1` in the kill list. Design §5.3 is equally silent.
- **F2 (blocking for the schedule). 101, tail bytes "taken in that order from `SplitMix64::new(d10)`".** The generator yields `u64`s. (a) Eight little-endian bytes per draw, one continuous byte stream, the DLQ going on inside a word. (b) The same, but the DLQ starts at a fresh draw. (c) One byte per draw. Input: tails 311 and 45; (a) and (b) differ from the first DLQ byte, because 311 mod 8 = 7.
- **F3 (blocking for the schedule). 078, 088, 089: is `restore_sidecar` the last call of the restore, or the first after it?** With two images it is call 16 counted from 0. For `d2 mod 20 = 16` the list shows (a) `restore:s:16` or (b) `restore:s:after`. The same question holds for the three `len_records` queries: they are `Source`/`Sink` calls by 071, but an implementer may count only calls that act. Every index from 8 on then shifts.
- **F4. 030, 031, 220, 221, 226: "epoch" in a list or a report.** The header makes *epoch* the ordinal; 030 names files by "epoch id". On `hostile`, where `corrupt_checkpoint` removes CHECKPOINTs, `--keep-images 6` or `--epochs 6` is (a) the sixth barrier or (b) the barrier with `sequence_id` 6.
- **F5. 024, 026, 135: the line written for an epoch the previous life installed.** It carries (a) the number of the restoring life or (b) that of the killed one, and stands (a) before or (b) after the `life` line. A parent that takes 135's "first epoch it commits" from `epochs.tsv` sees the survivor under (a) and fails a correct run. Input: any kill at the `rename`.
- **F6. 004, 005: bytes hashed for the default directory name.** "the manifest's parameter lines and the generator version": (a) the lines `seed` to `prompt_max_s` as written, then the `generator_version` line; (b) with `generator_version` in its manifest place, or as a bare number. Every default directory name differs.
- **F7. 109, 219, 224: `compare` on a run that has not finished.** (a) The short sinks are a difference, exit 1. (b) It could not do what was asked, exit 2 by 015. Input: a directory killed at epoch 3.
- **F8. 150, 160 to 162: do scales add up?** Design §3: "Each scale adds to the one before it". 161 and 162 name one scale each. At `long`, `barriers` runs over (a) `golden` and `hostile` or (b) `short` as well.

## Build order

Needs only the engine crates and a toy chain: 071 to 081, 087 to 101 (given barrier, TICK and sink counts), 118 to 128, 138 to 144, 165 to 167, 242 to 246.
Needs siblings finished:
- engine `start`/`assemble`: 016, 019, 034 to 045, 049 to 070, 105 to 117, 129 to 137, 145 to 164, 168 to 173, 190 to 200, 239 to 241;
- world `generate`, `mutate`, `check`: 003 to 008, 046 to 048, and every line that names a fixture; 237, 238;
- rules layouts: 010 to 012, 042, 174 to 189, 201 to 203, 226;
- the oracle: 052, 053, every kill-run line when run over `hostile` and `hostile-short` (barrier list), 203, 206 to 236. `generate` needs it too, so no fixture exists before the oracle does.

## Checked and found right

- Ids: 416 in the file, all unique, all `[ ]`, one form, right prefix. No measured performance number and no real party in sections 1 to 3.
- `restore_sidecar` is called once, after both truncations (`exec.rs`, `run`), so 078 is feasible. Restore and commit calls are in the order the design gives; the terminal stage makes all commit calls while stage 0 waits for the acknowledgement.
- Kill at a cut pull: stage 0 pulls again only after every earlier barrier is acknowledged, so the survivor `g-1` holds for every partition and batch size. The engine accepts short pulls.
- 081: `sync_dir` after the rename, and the second `sync_data` in place, are the last calls of a commit.
- `splitmix64_once` and `SplitMix64::new` exist in `nanocrick-datagen`. `run_limited` and `time_limit` exist in `nc_conformance::cell`; a timeout is returned as an error, so it is not mistaken for a planned signal 9.
- 165: 6 + 3 × 18 = 60 cells.
- 177 and 178 agree with the effective TICK of rules §6.1 and with "clean" in rules §7, erring only towards skipping. V1 to V18 are grouped as in rules §7.
- 050, 054 and 136 fit the expected values and the verdict of engine §5.5. Lock and exit codes 64, 65, 74 and 75 agree with engine §5.4 and §5.6.
- 048 (exit 65 from `run`) and world §5.4 (exit 64 from `generate`) concern different commands. `run` must not pass on the code of `generate`.
- 415 (section 6) makes a failed case fail its suite, so 231 to 236 need no failure line of their own.

## Where I looked hardest, and what I did not check

Hardest: 071 to 101 and 127 to 164 against `exec.rs`, `savepoint.rs`, `restore.rs` and `io.rs`, and each check for a way to pass without running.
Not checked: whether chosen seeds can meet 146 to 149; that the fixtures give the counts claimed; time budgets; `rules-specs.md` line by line; sections 4 to 6 beyond a reading for lines that support or contradict sections 1 to 3. Call counts (11, 13, 17) are from reading the source, not from a trace.
Independence: I also read the Phase 2 inspection `reports/inspect-p2-proof.md` in full and part of `reports/engine-probes.md`; every finding above was derived again from the current texts.
