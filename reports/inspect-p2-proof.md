# Inspection: proof-design.md (`NC-GYM-CARD-PROOF`), Phase 2

Document: `~/projects/nanocrick-card-year/docs/intent/gym/card-year/proof/proof-design.md`, working tree on 58b6b62 (untracked file).
Nothing was built or run. Figures marked "estimate" are my arithmetic from the default parameters of `world-design.md`.

Totals: 13 BLOCKING, 20 NON-BLOCKING, 8 forks.

## A. Blocking findings

**1. BLOCKING, §5 and §6: the stream each attack runs over is not named, and on a well-formed stream every DLQ attack is empty.**
Evidence: §5 never says which fixture the seeded kills use. §6 says "the card-year pipeline"; only §6.4 names `golden-cut`. World §4.5 makes generation fail if any record of a well-formed stream is dead-lettered, so `golden`, `golden-cut` and `slice` have an empty DLQ. On those streams:
- the `dlq` kill class always falls back to `source` (§5.3), so no DLQ write is ever torn;
- the DLQ garbage tail always sits on a committed offset of 0, so restore cuts to 0 exactly as a fresh start does;
- a DLQ stall "fires" on an empty push (`Terminal::flush` pushes both sinks every time, `exec.rs:452`), and §6.5 counts it as fired;
- the DLQ halves of N2 and N7 cannot be built.

A bug that restores the DLQ to the wrong non-zero offset passes §5 and §6. §8 runs "the killed run of one schedule" without naming a stream either.
Fix: name the stream of every suite in one table; run seeded kills, the stall sweep, N2 and N7 over `hostile` as well; require at least one landed `dlq` kill with a non-zero committed DLQ offset.

**2. BLOCKING, §5.3, §13.1 R1/R2, principle 2: fallbacks and `after` hide what was attacked, and no per-class count is required for the seeded kills.**
Evidence: principle 2 demands planned and fired counts per kind, neither zero. §5.5 checks only "kills landed equals `N`". `dlq`, `egress` and `tick` may all have become `source`, `restore` becomes `commit` in life 0, and indexes past the end become `after`. By my count from the code a commit has 11 calls (creation, or in place from the cache) or 13 (first commit after a restart), and a restore with both images has 17, so 3 to 5 of 16 commit draws and 3 of 20 restore draws land at one place. The probe's kill count cannot show any of this. Conversely, one run with small `N` cannot meet principle 2 per class.
Fix: the kill list records the drawn class and the class actually hit; the suite (not a single `run`) sums landed kills per actual class, per commit kind and per `after`, and fails when a class is zero.

**3. BLOCKING, §2.1, §5.1 step 3, §5.5: a kill between the installing call and the close of the commit leaves an epoch that no life ever records.**
Evidence: `epochs.tsv` has "one line per committed epoch, appended by the probe". A commit "closes" at the `sync_dir` or the second `sync_data`. If the kill lands on the rename or the header write, epoch `g` is installed (survivor `g`), but its close was never reached. The next life restores `g` and commits `g+1`, so nobody writes the line for `g`, copies its image (`--keep-images`) or checks its invariants (`--check-invariants`). §5.1 step 3 compares "each line of `epochs.tsv`" with the reference: read strictly, a correct engine fails; read loosely, the barrier most worth checking is skipped silently. The `epochs.tsv` guard of §2.2 (N4) has the same hole after a kill in epoch 1.
Fix: at the end of every restore the probe appends the restored epoch's line (from its header) if absent, and does the image copy and invariant check for it; §5.1 step 3 requires exactly `E` distinct epochs in both files.

**4. BLOCKING, §5.7: no recovery check is specified for external kills, so W1 passes there.**
Evidence: §5.7 requires only that the planned number of kills landed. Checks 1 and 2 of §5.5 cannot apply, because there is no planned instant and no predicted survivor, and the document does not say which checks do. A run that replays from record 0 every time gives the right digest and passes. This is the only suite that kills inside operators, settlement and hashing. Kills may also all land before the first commit; `conformance/runner/src/crash.rs` counts that case separately for this reason.
Fix: state that the parent reads the survivor from the images after each external kill and applies checks 3, 4 and 5 of §5.5 to it, and that at least one kill per run must land after the first commit.

**5. BLOCKING, §2 `--kill-at`, principle 3: a plan does not replay the kill it names.**
Evidence: `PLAN` is `class:epoch:index:tear`. A seeded life also has a partition, batch size, ring capacity, ownership verification and two garbage tails (`d4` to `d9`). `TOPOLOGY` flags apply to the whole command, not per life, and the garbage cannot be given at all. So a break that needs one life's topology or tail does not reproduce from "explicit kills … to replay a single break". Whether `index` and `tear` are the raw draws or the resolved call and byte is also open (fork F3).
Fix: extend `PLAN` with the optional topology and the two tail lengths plus a fill seed, and have the kill list print each kill in exactly that syntax.

**6. BLOCKING, §7, §6.3, §13.1 R3: large batches and large rings are never exercised, so R3 can pass while false.**
Evidence: with a tick handler, a valid TICK ends the sub-batch and stage 0 waits for its acknowledgement (`exec.rs:366`, `:623`). The world has one TICK per hour. Estimate for `golden`: 40 accounts × 31 days × about 0.985 requests ≈ 1,220 requests, about 6 leg records per window on average and a few dozen at most. No sub-batch comes near 4,096 and no ring of 1,024 ever fills. The same holds for `slice` with 1,000 accounts: about 150 records per window, roughly twice that at the peak hour. Batch 4,096 differs from batch 64 only in how far the source reads ahead. The 100,000-record stall can never advance that far: stage 0 blocks at the next TICK, and the stall ends as `Saturated` (`io.rs`, 10,000 polls) or `Exhausted`, yet counts as fired.
Fix: add one dense well-formed fixture (parameters only, for example a longer settlement period with more accounts and bursts) whose largest window exceeds 4,096 records, assert that in a test, and run the matrix's extreme cells and the stalls over it. Otherwise narrow R3 to the window sizes reached and add a row to §13.2.

**7. BLOCKING, §6.3: "the last push of a run" is not a fixed push.**
Evidence: §5.4 says the number of `push` calls "varies between identical multi-stage runs", and `sim-design.md` §4 says the same. `SlowSink.at_push` is a push number (`world.rs`, `SlowSink`). A number taken from a baseline may never occur in a multi-stage run, so the stall does not fire and §6.5 fails at random; or it is not the last push.
Fix: draw `at_push` from `1 ..= (TICKs + CHECKPOINTs + 1)`, the number of pushes every topology must make, and say "a late push" instead of "the last".

**8. BLOCKING, §5.5 with §5.6: the checks cannot hold for kills in epoch 1.**
Evidence: §5.6 kills at every call of the commit of epoch 1 and says "the checks of §5.5 apply to each kill". Before the rename the survivor is 0: there is no surviving header (check 3), and no life resumes above record 0, which the final check requires ("at least one life resumed above record 0"). A correct engine fails, or the implementer weakens the check for all cases.
Fix: for survivor 0, check 3 becomes "neither image exists" and check 4 "sought 0"; the "resumed above record 0" check applies only when some survivor was at least 1.

**9. BLOCKING, §13.1 R2 against §10 N2: the claim is stated as attacked and holding while N2 shows it false.**
Evidence: R2 says "storage faults never corrupt silently" and cites N2. N2's required outcome is that `run` finishes; the engine checks only sink lengths (`restore.rs:59`), and without a reference digest or a `compare` nothing reports the damage. That is silent corruption of a committed sink. The second half, "never lose a committed epoch while a valid image remains", also conflicts with §6.2 row 2, where flipping the newer image loses committed epoch `g`, which is then recomputed (fork F7).
Fix: restrict R2 to the savepoint pair, reword its second half as "resumes from the newest valid image", move N2 out of its attack list, and add to §13.2 "damage to committed egress or DLQ is noticed at resume: not so; only the digest or `compare` shows it".

**10. BLOCKING, §2.1 `DIR` default: the directory is named by a value known only after generation.**
Evidence: `DIR` defaults to the first 16 hex digits of the stream identity, which is the SHA-256 of the manifest, which contains `ingress_sha256` (world §6). `card-year run` without `--dir` cannot find an existing directory, and so cannot resume, without generating the whole stream elsewhere first. Two implementers would resolve this differently.
Fix: name the default directory by the SHA-256 of the canonical parameter lines plus `generator_version` (or the fixture name).

**11. BLOCKING, §2.1/§2.2 against world §5.4: an ingress that does not match its manifest.**
Evidence: proof §2.2 refuses with exit 65. World §5.4 says a stream whose parameters, generator version, length or SHA-256 differ "is generated again". For `card-year run --dir D` with other `WORLD` flags, or with a damaged ingress, one design refuses and the other overwrites the ingress of a run in progress.
Fix: say in §2.2 that `run` regenerates only when the directory has no manifest, refuses (65) when the ingress or the requested parameters disagree with the manifest, and that regeneration on mismatch belongs to `generate` alone.

**12. BLOCKING, §1 Terms, §2.2 check 2, §5.5: epoch ordinal and `sequence_id` are used as one number, and they differ on `hostile`.**
Evidence: epoch `g` is "the state committed by the `g`-th CHECKPOINT that commits". With `corrupt_checkpoint` applied, later commits have `sequence_id > g`. The header stores the `sequence_id` (`CommitHeader.epoch_id`), and `savepoint::verify` returns that. §5.5 compares it with a predicted ordinal, `B(survivor)` indexes by ordinal, check 5 expects `survivor + 1`, and `epochs_committed = E - r` needs an ordinal `r`. On `hostile` these are wrong unless converted, and finding 1 needs `hostile` in the kill suites. TICK positions have the same problem: `corrupt_tick` records must not be counted by the `tick` class, because they never reach the handler.
Fix: one sentence in Terms: "the parent and the probe map a header's `epoch_id` to `g` by the list of valid CHECKPOINTs of the ingress"; and count valid TICKs only.

**13. BLOCKING, §15: the fast tier as designed is not shown to fit, and by its counts it does not on one thread.**
Evidence (counts from the text, `m` operators; per-run debug cost unknown):
- matrix: `2 streams × 6 × (3·(2^(m-1) − 1) + 1)` runs: 552 for `m = 5`, 1,128 for `m = 6`, 4,584 for `m = 8`;
- stalls: `3 lengths × 2 sinks × 3 places × 2 rings × 2^(m-1)`: 1,152 for `m = 6`;
- §6.1 over all of `golden` (32 epochs): roughly 350 crash runs, 380 torn writes and 390 torn headers, each with a restart, so about 2,200 runs;
- power: about 100 cut points × several subsets × 2;
- §5.6 `Fast`: about 400 kills × 3 lives, about 1,200 processes with real `fdatasync`s, plus the seeded runs at 27 lives per seed.

That is some 6,000 to 7,000 pipeline runs, in a debug build with unoptimised SHA-256 (the workspace sets no `opt-level` for dependencies) and about 745 settlement steps each. Cargo runs test binaries one after another, and §15 puts one file per suite with each suite one library function, so by default one thread does it all. Five minutes would need well under 50 ms per run.
Plainly: not as written.
Fix: state that each suite runs its cases on a pool of threads (or is split into many `#[test]`s), and move to the release tier: the full matrix (keep in Fast every partition at the default batch and ring, plus the batch, ring and verify extremes on two partitions), §6.1 over all of `golden` (keep `golden-cut`), and the stalls on every composition (keep three).

## B. Non-blocking findings

14. **§5.3, many kills.** When `N ≥ E - 1`, `w` is 1 from the start, so every target is `s + 1`, the first commit after a restart, which is always the full rewrite. "The `slice` world under hundreds of kills" (`E = 32`) therefore never kills a seeded commit in the steady-state form, in place from the leaf cache. §5.6 does cover it. Fix: use `w = clamp(…, min(2, R), R)`, or say so in §5.3.

15. **§6, §8, §13.2: partial dirty tracking is never exercised.** Every interval contains a TICK, and the engine marks the whole table dirty after each handled one (`exec.rs:539`), so every commit writes every page. A bug in `D`/`DA`/`DB` or in partial leaf updates cannot show in this suite. Fix: a row in §13.2; the engine's own tests own that path.

16. **§5.2, a partial sink record.** `Sink::push` takes whole records, so "the first `d3 mod 128` bytes" cannot go through the wrapped `FileSink`. Fix: say the probe appends those bytes through its own append handle on the file.

17. **§5.2, a commit that never closes.** The egress `sync` also happens at END_OF_STREAM (`exec.rs:494`, via `flush_sync`) and at the end of input, with no commit after it. "A commit opens at the `sync` of egress before it" is then ambiguous for the probe and for P3. Fix: "the final sync at END_OF_STREAM opens none; an opening without an `exists` call after the DLQ sync is discarded".

18. **§5.2, the call listed for `after`.** Which call comes next after a commit closes is a race between stage 0 and the terminal stage. The survivor is unaffected. §5.4 promises identical kill lists, so the list must print only `after`, not the call. Say so.

19. **§1 principle 5, §1.1, §5.2: "five seams".** They are Source, Sink, Storage, Operator and TickHandler; §5.2 wraps no Operator. P2(a) and P4 need one. Fix: list the operator wrapper, and say it is present only under `measure`.

20. **§5.5 check 2: the survivor's content.** Only its epoch and ingress offset are checked at the kill. Adding "its `state_root` and sink offsets equal the reference's line for that epoch" costs nothing and closes most of finding 3.

21. **§9, `compare` re-running to obtain images.** Images made by a second run are not the images of the run being compared. Fix: require each re-made image's `state_root` to equal the finished run's `epochs.tsv` line.

22. **§2 `--check-invariants` on a finished or resumed directory** checks only epochs committed by this life; on a finished run that is none, and it exits 0. Fix: print "images checked: n of E", and use the existing exit 2 when `n < E`.

23. **§3 `golden-cut`.** "Every stream comes from the world leaf's `generate` or `mutate`" contradicts a stream this leaf cuts. `run` needs a manifest, `E` comes from it, and the manifest's `kind` has only two values. Fix: say who writes the manifest, that `slot_count` stays `golden`'s, and which counts change.

24. **§10 N3, N9 "a manifest made to match".** Match in which fields? For N3 the guard works only if `records_checkpoint` keeps its old value while the ingress hash and `kind` are updated (fork F8).

25. **§3 coverage floor.** Not said what happens when `golden` misses the floor. Fix: "the fixture's parameters change, never the floor".

26. **§2.1 run directory gaps.** Not specified: exit code when `lock` is held (wait or refuse); `kill-<K>/` that already exists (replace, resume or refuse); the directory name for `--kill-at`, which has no `K`; where the identity recorded beside the savepoint lives (world §6 says a run records one; the file table has none); where the `life` number comes from in a plain resumed run; a failed append to `epochs.tsv` or a failed image copy on a full disk (the engine's own failure is `NC-E-IO`, 74); a directory written by an older version of this layout; a kill of the parent itself between lives. Fix: one line each; a `format` line in `epochs.tsv` answers the version case.

27. **§5.1 time limit.** `run_limited` takes the limit as an argument; `NC_CONFORMANCE_TIMEOUT_S` is read by `time_limit()`, default 900 s (`cell.rs:87`). One hung child outlasts the 5-minute tier. Fix: name `time_limit()` and set a shorter limit for the fast tier.

28. **§6.1/§6.4: torn and unsynced together.** The power model splits writes at 4 KiB only, so a header page is kept or lost whole. State it as a limit of the model.

29. **§11.1 source scan.** The test's own list and planted sample contain the forbidden identifiers in string literals, and only line comments are removed, so scanning "every `.rs` file" rejects the scanner. Fix: exempt that file by name, with its reason.

30. **§11.2.** Say whether a mutant that hangs until the limit counts as killed.

31. **§14 ids.** `W1` to `W10` collide with the well-formed properties `W1` to `W15` of world §7, and §16 item 5 cites "W1 and W2" bare. Fix: rename to `V1` to `V10`.

32. **§16 item 5 is half true.** `nc-conformance crash` does fail when a named fault point does not kill (`crash.rs`, "fault point not exposed"). It passes on W2 only in the random loop, where a run that exits before the kill counts as passed. It checks no resume offset (W1). Fix: narrow the sentence to the random loop for W2.

33. **Form.** §13.2 "Every run so far is on one WSL2 machine" reports history, and the heading "Attacked" states as done what is planned. Fix: "The suites run on one platform", and "13.1 Attacked by this suite". §1 and §5 speak of "the year" while R11 says no suite runs the `year` set: write "the stream". No status-marked requirement lines and no measured performance numbers were found. The Decisions table gives rationale and rejected alternatives.

## C. Ways a suite can stay green while its claim is false, beyond §14

| Suite | The bug that stays green | Finding |
|---|---|---|
| §5 | DLQ restored to a wrong non-zero offset; a class that always falls back | 1, 2 |
| §5 | A wrong state at an epoch installed but not closed when killed (caught only if it changes the final digest) | 3, 20 |
| §5.7 | Recovery that replays from record 0 | 4 |
| §6 | A partial-page or partial-leaf commit error | 15 |
| §6.3, §7 | Any fault that needs a sub-batch above a few dozen records or a full ring of 1,024 | 6 |
| §8 | `--check-invariants` over a finished directory checks nothing | 22 |
| §9 | `compare` over images re-made by another run | 21 |
| §10 | Sink damage at resume, reported by nothing in `run` | 9 |

Asked about and found sound:
- **Kills in a multi-stage pipeline while other threads run.** Between the planned call and the flag, other stages can only pull, push uncommitted records or finish a call in flight. No commit can be open on another thread, because stage 0 is waiting. The survivor is unaffected.
- **Predicting the survivor.** The parent's prediction and the engine's validator are independent, except that the probe itself decides whether a torn header was complete, which is reasonable.
- **A wrong answer shared by the reference and the killed run.** §5 alone cannot see it; the goldens "through the binary" (§7) and the oracle (§9) can, for the fixtures they cover.

## D. Forks (both readings; not chosen)

- **F1** (§2.2, world §5.4): an ingress that disagrees with its manifest is *refused with 65*, or *generated again*.
- **F2** (§5.3): the garbage before a restart is drawn from the generator of *the life just killed*, or of *the life about to start*.
- **F3** (§2, §5.3): `PLAN`'s index and tear are *the raw draws `d2`, `d3`*, or *the resolved call and byte the list prints*.
- **F4** (§2.1): an epoch installed but not closed when killed has *no `epochs.tsv` line*, or *a line written by the next life*.
- **F5** (§1 Terms): `records_checkpoint` of a mutated manifest *still counts* corrupted CHECKPOINTs (the formula for `E` assumes so), or *counts only what still parses as one*, since a flipped status bit changes the record's kind.
- **F6** (§5.3 `tick`): "the TICKs of interval `g`" are *all TICK records*, or *only those that pass validation*.
- **F7** (§13.1 R2): "never lose a committed epoch" means *the newest committed epoch is always the one restored*, or *some valid committed epoch is restored and the rest recomputed*.
- **F8** (§10 N3, N9): "manifest made to match" means *only the hash and length*, or *every count as well*; under the second, N3(a) is no longer detected.

## E. Engine claims checked

Paths are relative to `~/projects/nanocrick-card-year`; `core/` is `crates/nanocrick-core/src/`.

| Claim (section) | Verdict |
|---|---|
| Restore order: stale temporary files, both images, ingress check, both sink truncations, then `restore_sidecar` once (§5.2, §5.3) | CONFIRMED: `core/savepoint.rs:827`, `core/pipeline/exec.rs:699-701` |
| Restore runs before any stage thread starts (§5.4) | CONFIRMED: `exec.rs`, `run` |
| The terminal stage makes every call of a commit while stage 0 waits (§5.4) | CONFIRMED: `exec.rs:461-524`, `:610`. Stage 0's `sidecar_offset` call (`:380`) comes before it hands the barrier on |
| Stage 0 pulls again only when all records are handed on and all barriers acknowledged (§5.4) | CONFIRMED: `exec.rs:330`, `:610`; the same for handled TICKs, `:623` |
| Commit call order depends only on the state and the files (`NC-CORE-STATE-066`) (§5.4) | CONFIRMED: `state-specs.md`; the spec also names `D`, `DA`, `DB` and the leaf caches |
| Egress is synced before the DLQ, both before the store's calls (§5.3) | CONFIRMED: `exec.rs:467`, `:514` |
| Commit closes at `sync_dir` after the rename, or at `sync_data` after a 4,096-byte header write at offset 0 (§5.2) | CONFIRMED: `core/savepoint.rs:959-961`, `:1038` and the sync after it. The egress `sync` also occurs with no commit at END_OF_STREAM (finding 17) |
| The first commit after a restart rewrites its target in full, later ones write from the cache (§5.6) | CONFIRMED: `core/savepoint.rs:881`, `:974-982`; if the target file is missing it is a creation commit |
| Epochs 1 and 2 are the creation commits (§5.6) | CONFIRMED for a run from a fresh start: `commit`, `commit_create` |
| A handled TICK makes the next commits write the whole table (§12.3) | CONFIRMED: `exec.rs:539`, `core/savepoint.rs:908` |
| `push` counts vary between identical multi-stage runs (§5.4) | CONFIRMED: `ring.rs` `recv_batch`; `sim-design.md` §4 |
| Neither image present: fresh start, both sinks cut to zero (§2.2, N4) | CONFIRMED: `select` in `core/savepoint.rs:518`, `core/restore.rs:63` |
| One image missing: the other is restored (N5) | CONFIRMED: `select` |
| Both invalid, or the only one invalid: `NC-E-SAVEPOINT-INVALID`, sinks unchanged (§6.2) | CONFIRMED: `select`; the sinks are touched only afterwards |
| Bits in all six regions are detected (§6.2) | CONFIRMED: `validate_with` in `core/savepoint.rs` |
| Restore compares only the CHECKPOINT before the cursor (N1) | CONFIRMED: `core/restore.rs:11`, `:43` |
| Only sink lengths are checked at resume (N2); short sink: `NC-E-SINK-SHORT`, neither sink cut (N7) | CONFIRMED: `core/restore.rs:59-63` |
| A huge `sequence_id`: stale CRC dead-letters it; a resealed one commits and later CHECKPOINTs are dead-lettered (N3) | CONFIRMED: `core/validate.rs`, CRC check, then `BARRIER_REGRESSION` |
| Other `slot_count` or profile: `NC-E-SAVEPOINT-CONFIG` (N6) | CONFIRMED: `open_migrating_with`; exit 78. The guarded column names no exit code |
| Cut ingress: `NC-E-INPUT-TRUNCATED`; records after the last CHECKPOINT reach egress and not the export (N8) | CONFIRMED: `core/pipeline/io.rs` `FileSource::pull`, `exec.rs:551` |
| Cleared CRC flag skips the check (N9) | CONFIRMED: `crc_ok` in `core/validate.rs` |
| `last_epoch`, `epochs_committed`, `records_in` and the four-way sum (§2.2) | CONFIRMED: `report` and `Terminal::handle` in `exec.rs` |
| The engine never syncs a sink's directory (§2.1) | CONFIRMED: the only directory syncs are at `core/savepoint.rs:478` (used by export) and `:770` (the storage seam) |
| Exit codes 64, 65, 66, 70, 74, 78 (§2) | CONFIRMED: `core/lib.rs:36-45` |
| Debug builds panic on access outside an operator's mask (§7) | CONFIRMED for the `SlotRef` accessors: `core/pipeline/mod.rs:158`, `:212`; the panic surfaces as `NC-E-OPERATOR-TRAP`. `as_ptr` is unchecked |
| `savepoint::verify` (§5.5) | CONFIRMED: `core/savepoint.rs:399`; a missing file is an error, not "epoch 0" |
| `nc_conformance::cell::run_limited`: own process group, killed at the limit (§5.1) | CONFIRMED: `conformance/runner/src/cell.rs:125`; the environment variable is read by `time_limit()`, `:87` |
| `run_once` is tied to the reference layout, profile and partitions (§6) | CONFIRMED: `crates/nanocrick-dst/src/scenario.rs:29`, `:150-151` |
| `begin_run`, `predicted_epochs`, `export`, `outputs`, `order_violations`, `flip_bit`, `append_garbage` are public (§6) | CONFIRMED: `world.rs:367` (a method), the rest free functions in `stream.rs:195`, `scenario.rs:127`, `:223`, `:269`, `case.rs:190`, `:222`. `export` assumes the base path `/sim/sp`; `predicted_epochs` fixes the fraud layout, harmless because it reads only control records |
| `last_seek` (§6) | CONFIRMED: `world.rs:249` |
| `SimStorage` keeps every completed write (§6.4) | CONFIRMED: `crates/nanocrick-dst/src/storage.rs`, type documentation |
| `nanocrick-dst` brings in `proptest` (Decisions) | CONFIRMED: its `Cargo.toml` |
| `fault-inject` points need a special build and cover only the commit (Decisions) | CONFIRMED: `core/savepoint.rs`, `fault` |
| `nc-conformance crash` passes on W1 and W2 today (§16) | FALSE in part: W2 only in its random loop (finding 32) |
| Merkle size: `golden` has two chunks (§3) | COULD NOT VERIFY: my estimate is about 1,340 slots, above 1,024, but `H` depends on the draws. The document has a test for it |

## F. Coverage of this inspection

I looked hardest at the kill schedule (§5) against `exec.rs`, `savepoint.rs` and `restore.rs`, and at whether each fixture can feed the attack that uses it. I did not check the claims that rest on the unwritten `rules/` and `engine/` leaves (egress count equals approvals, the outcome of unsealed records, the binding file), and I did not check the measurement method of §12.3 beyond its engine statements. No timing was measured: finding 13 rests on counts, and the number of operators `m` is not fixed in any document I read.

Disclosure on independence: while looking for debug-build timings I opened excerpts of `~/projects/card-year-run/probes/logs/` and `logs/baseline-gate.log`, which are not on the upstream list. No finding or verdict above rests on them. I did not open `briefs/` or `recon/` beyond their file sizes.
