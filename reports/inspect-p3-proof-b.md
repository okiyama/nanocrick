# Inspection: proof EARS specs, sections 4 to 6 (`NC-GYM-CARD-PROOF-247` to `416`)

Files as read on 2026-12-23, 22:30 to 22:36: `proof-specs.md` and `proof-design.md` (both 22:29:43), `engine-design.md` (22:27), `world-design.md` (22:24), `rules-design.md` (22:32:29), `engine-probes.md`. Nothing was run; findings about engine and simulator behaviour come from reading `crates/` and the probe report and logs. IDs are shortened to their number.

## Counts
- Lines inspected: 170. Format, prefix, uniqueness: no defect. Measured performance numbers: none. Real institutions: none.
- BLOCKING: 14. NON-BLOCKING: 24. FORKS: 9.
- Lines contradicted by the probe report: 305 (under one of its readings), 355 (over the stream 342 fixes). The other raw outcomes that the report covers agree with it.

## BLOCKING

**B1. 355 cannot be met over `short` with one cut per case.** "it shall require at least one power cut after which the restart fails with `NC-E-SINK-SHORT`".
- The refusal needs a committed sink offset above 0 (`restore.rs`, `prepare_sinks`: `len < off`). `short` is well formed, so epoch 1 commits only the openings: both offsets are 0, and a lost sink counts as 0 records.
- The sinks exist from the restore on (`FileSink::truncate` creates the file). The `sync_dir` that closes epoch 1 therefore makes their names durable, before any later commit counts a record.
- The probes agree. E9e found 0 failures with the sinks beside the savepoint on the control-heavy stream, whose first CHECKPOINT follows a TICK at the start, and 3 on the plain stream, which has data before its first CHECKPOINT.
- Consequence: the fast tier is red for ever, or the model is bent until it passes (for example by creating a sink at its first non-empty push, which the engine does not do). Two cuts in one case could reach the refusal; neither design nor specs plan that.
- Fix, design §6.4 and 355 to 356: run this control through `assemble` over an edited `short` without its first CHECKPOINT, and require in the line that the first commit has a non-zero egress offset.

**B2. 272: "the expected survivor" is defined nowhere in sections 4 to 6.** The design defines it only for torn headers (§6.1), and that rule has no line for the sweeps (098 is about the kill schedule).
- An implementation may read the survivor from the images after the crash, for example with `scenario::export`. That uses the engine's own `validate_bytes`, so the check compares the engine with itself and a lost epoch passes.
- Fix: one line that derives it from the operation log. The survivor is `g` when the crash applied the rename, or the whole header write, of the commit of `g`; for a torn in-place header write it is `g` when the first 128 bytes on disk equal the new header; otherwise `g - 1`. Add "never taken from the images".

**B3. 271, 274, 353, 367 (also 289, 296): "When a … run finishes …".** A restart that returns an error or panics after the right `seek` finishes nothing, so no line fails it. Only 275 (hang) and 290 (expected refusal) cover runs that do not finish. The floors of 142 and 143 may be as low as 1 and do not catch a single such case.
- Fix: "If a run restarted after a fault that left a valid image, or no image, does not reach END_OF_STREAM, then the suite shall fail", for `sim`, `power` and `external`.

**B4. 299, 358, 292: a sweep can omit fault kinds, or plan no fault.**
- 299 says "a kind of fault" without a list. With the kinds {crash, tear, flip, stall}, a sweep that flips only headers in the newer image, or stalls only one sink, has no zero count. Design §6.5 lists crashes, torn writes, torn headers, flips per region and image, detected flips, stalls per sink, power cuts.
- 292 asks for six regions and 288 to 290 say "When a bit is flipped in …". No line requires region × row of the §6.2 table, nor the row "only `g` is valid".
- 358 passes with 0 planned and 0 landed. Only the generic floors stand behind it.
- Fix: put the §6.5 list into 299; make 292 "in each of the six regions, for each of: older of two, newer of two, both of two, the only one"; add "is 0 or" to 358.

**B5. The base path `/sim/sp` has no line, and two checks go silent without it.** Design §6 requires `/sim` as run directory.
- With another base, `scenario::outputs` returns an empty export (`unwrap_or_default`), so 271 compares empty with empty.
- `order_violations` recognises in-place commits only at `/sim/sp.a` and `/sim/sp.b`, so that half of 273 examines nothing.
- Fix: a line that fixes the base, and "If the fault-free run of a sweep has an empty egress or no valid image, or its log holds no creation commit or no in-place commit, then the sweep shall fail".

**B6. 300: a flip in the older image counts as "detected" without being detected.** The engine reads both images, so the flipped one is read. It restores the newer one whether or not it notices the damage, and 288 asks for nothing more.
- Fix: in 288 and 300, count such a flip as detected only when `savepoint::validate_bytes` rejects the flipped image before the restart; or leave older-image flips out of 300.

**B7. 304, 319, 322, 324, 340 (also 314, 316): exit 65 from the wrong check passes.** Start steps 4, 5, 6 and 7, the lost-image guard, `NC-E-INPUT-MISMATCH`, `NC-E-SINK-SHORT` and `NC-E-SAVEPOINT-INVALID` all give 65.
- No line says the altered streams carry a manifest from `manifest_for_edited` with base counts (design §10, second paragraph). If a test edits only `ingress.bin`, step 5 (length and hash) refuses every one of them, and the run-tag check (304), the end-of-stream check (322, 324) and the untagged-image check (340) never run.
- 312, 313 and 329 require exit 1 and would fail in that setup, so the omission shows there and not in the 65 lines.
- Fix: a line "`card-year attack engine` shall give every altered stream a manifest of kind `edited` with the base's record counts"; and in each 65 line name the refusing check: 304 run tag, 319 (see F4), 322 and 324 end of stream, 314 and 316 missing images, 340 untagged image. The engine leaf must then expose which check refused. Its specs fix the order (RUN-045), but I found no line that requires the refusal to identify the check.

**B8. 305: "the outputs of the first stream before the cursor and of the second after it".** Read as two files joined at the cursor, this is contradicted by E1: the result "equals oracle(first half of A + second half of B) exactly" and differs from both single-stream results. After the cursor the second stream meets the first one's balances.
- Fix: "with the slots, egress and DLQ the oracle predicts for the records of the first stream before the cursor followed by those of the second from the cursor on, under the second manifest's run tag, and different from both streams' own outputs". Say that amounts change on both sides of the cursor (design N1); 304 and 305 say only "other amounts".

**B9. 326, 327: neither line says which run.** Design N9 requires the outcome of the raw run and of `card-year run`. 330 gives the oracle comparison for the raw run only, and no line gives the guarded exit code.
- Fix: split each into raw and guarded. By the design's rules the guarded runs exit 0, since the last epoch is unchanged and the sink counts come from the oracle.

**B10. 332, 333: a paused `card-year run` process has no interface.** The probe can pause (075), but no flag, plan form or `life` argument starts a pause; `PLAN` (§5.4) has none, 001 rejects unknown flags, and the usage text may hide only `life` (013). The parent also needs a name for the file that ends the pause.
- Fix: define one internal way in the design (class `pause` in the plan, or an environment variable read by `run`) and cite it here.

**B11. 318: a run that ignored the remaining image passes.** Deleting one image and replaying from record 0 gives the same digest. This is X1 of design §14, and N5 is listed as evidence for R2.
- Fix: also require the `start` line to name the epoch and offset of the remaining image, and that the life before was killed with two valid images on disk.

**B12. A failed suite has no exit code.** 142, 298, 299, 300, 358, 362 and 366 say "the suite shall fail" or "the run shall fail". 415 gives exit 1 only "If one case of a suite fails". A count that is zero is not a case. The guards against empty passes could print a failure and exit 0.
- Fix: 415 becomes "If a case of a suite fails or the suite itself fails, then `card-year attack` shall exit 1".

**B13. 269 to 275: is `power` a "simulator sweep"?** Design §6 covers both suites under that name and applies the common rules to "each sweep". Section 6 of the specs restates only the output rule (353). Under the narrow reading `power` need not use `assemble`, change topology, check the commit order or evaluate the invariants, and has no hang limit.
- Fix: name `card-year attack sim` and `card-year attack power` in each line that holds for both.

**B14. 345, 346, 350: the lost-write model is under-specified.**
- 350 forces only "all lost" and "all kept". The seeded subsets (3, 8, 64 per cut; design §3) have no line, and the cases that matter, a kept rename with a lost creation, exist only in mixed subsets.
- 346 keeps or loses creation and rename independently but does not say what a kept rename of a lost creation gives. The design does: the file has its new name.
- 345 omits "applied in issue order".
- Fix: a line per scale with the number of mixed subsets, and one line for each of the two rules.

## NON-BLOCKING

1. **`short` and `hostile-short` are never compared with the oracle as a whole.** They carry `kills`, `barriers`, `sim`, `power`, `engine` and `determinism`, but 231 to 236 leave them out, and the baselines of those suites are the engine's own. The gap is in the design table too. Fix: add both to 231.
2. **Raw outcomes in design §10 without a line:** N2 (success, damage stays), N3 at the last CHECKPOINT, N5, N7, right outputs in N3, exit 0 of every process in N11(a), counted result of N11(b). The design says "The raw expectation is asserted too".
3. **328** "without reading any later record". `Ingress::next` pulls up to `batch_size` records at once, so later records are read at the source seam. E9c observed `records_in`. Say "with `records_in` ending at the inserted END_OF_STREAM". Design N10 also places it directly after a CHECKPOINT.
4. **363** is unconditional; a life killed again before its restore ends resumes nowhere. Use the condition of 134, "completes its restore".
5. **364** omits the header's ingress offset, which check 3 of §5.5 includes and §5.7 applies to `external`.
6. **360** has no bound for the delay. Design: within the measured duration of an uninterrupted run.
7. **331** needs egress records between the two commits, otherwise nothing is duplicated and the content is right. Add that condition.
8. **335, 337.** "Overlap" is judged by process lifetimes, but a second process that reaches `command.lock` after the first has exited runs normally and exits 0. On a loaded machine that is a false failure. Judge by whether the lock was held at the attempt. The number of rounds is not given.
9. **247 to 249** fix every parameter, and so the default seed. Design §3 says a fixture that misses the floor changes its parameters or seed. State that each fixture has a constant seed, chosen to meet 254 to 264.
10. **252, 253** omit "under a constant mutation seed", which 250 and 251 have.
11. **265** gives no paths. Design: `fixtures/golden/` and `fixtures/hostile/`, with `ingress.sha256`, `egress.sha256`, `dlq.sha256`, `export.sha256`, `digest`.
12. **267** gives no exit code for the refusal, and `--write-golden` is missing from the command table of design §2.
13. **275** has no time limit value or source; `scenario::HANG_LIMIT` exists.
14. **293** accepts exit 65 or the right digest whichever image was flipped. The table fixes the outcome per row, so a run that wrongly refuses with one good image left passes. No line makes a suite perform it.
15. **294** "the first, the middle or the last" is met by always choosing the first. Say each of the three, and define "middle".
16. **298** needs a batch size and ring capacity. With the default batch the source may already have handed out the window before the stall starts, and `STALL_IDLE_POLLS` can end it as saturated.
17. **323** "whose last window has an approval": what matters is an approval after the last remaining CHECKPOINT. In `short` that is a whole day, not one window.
18. **341** gives no exit code and does not say how the stream is made. A moved and an inserted CHECKPOINT give different barrier lists, which 067 compares with the manifest.
19. **374, 375** leave out *Killed elsewhere* (§11.2): the named test passes, the fast tier fails. No listing, no exit code (F7).
20. **382** passes when the checker evaluated nothing on that mutant. Require an evaluated count above 0 and a stream that holds both decline codes.
21. **378** "each settlement rule", "each check that `card-year run` makes itself" cannot be counted. Point to rules §6.1 to §6.4 and to 055 and 066 to 070.
22. **383 to 396** name no stream (design P1: `slice`), and 391 says "the same percentiles". **398** omits the clock, the lock, the load bound and the highest load seen. **386** has no default bound.
23. **397** depends on rules that do not exist, so no test can fail today. **409** describes upkeep over time that no test observes. **404** checks that the test exists, not that it was seen to fail.
24. **416** exempts only `external`, while 338 calls the simultaneous starts not replayable too. The time limits of design §15 (5 min, 15 min, 2 h) have no line; if that is deliberate, the design should say so.

## FORKS

- **F1. 269 to 275, "simulator sweep".** (a) `attack sim` only; (b) `attack power` as well. Differ on: a power-cut restart that finishes with equal outputs and a broken invariant. See B13.
- **F2. Design §3, "3 subsets per cut".** (a) Including "all lost" and "all kept", so one mixed; (b) three mixed besides those two. Differ on: the number of cases planned at `fast`.
- **F3. 357, "a model whose `sync_data` makes nothing durable".** (a) Storage `sync_data` only; (b) sink `sync` too. And "fail": (a) the restart returns an error, as E9e saw (`NC-E-SAVEPOINT-INVALID`); (b) wrong outputs count as well. Differ on: a restart that succeeds with a short sink.
- **F4. 319, 320, "a manifest with another `approvals_per_account`".** (a) One field edited, refused at start step 4 because the slot plan no longer matches; (b) a stream generated with another `N`, refused at step 7. Differ on: which guard is tested.
- **F5. 283, "a restarted run".** (a) One restart from one chosen epoch; (b) restarts that find one image and two images. Differ on: crash points while the second image is created.
- **F6. 295.** (a) Three lengths on two sinks, each at one of the three positions; (b) the full product with position and partition. Differ on: 6 or 18 stalls per partition.
- **F7. 374, a mutant only the fast tier kills.** (a) Exit 0, listed as killed; (b) exit 1, because the entry's expectation is wrong. Differ on: any such mutant.
- **F8. 359.** (a) `attack external` runs at every scale; (b) only at `long`, as in the design's table. Differ on: `card-year attack external` without `--scale`, which 411 makes `release`.
- **F9. 387, lock held by another process.** (a) `measure` waits; (b) it gives up, with exit 2 under 015. Differ on: a lock that is never released.

## Checked and found right
- **Raw lines against the report:** 309 to 311 (E3), 315 and 317 (E5), 323 (E8), 331 (E9a), and 328 apart from its wording (E9c). 320, 325 and 339 are not in the report; the engine source supports 320 and 325, and nothing I read contradicts 339.
- **330 for a cut last record:** the engine flushes both sinks before it reports `NC-E-INPUT-TRUNCATED`, so the comparison is possible.
- **Guarded lines against `start` and `run`:** 306, 307, 312, 313, 321, 322, 324, 329, 332 and 334 follow from engine-design §5.4 to §5.6 and lines 055 and 066 to 070, given edited manifests with base counts (B7).
- **Fixtures:** parameter and mutation names agree with world-design §2 and §8.3. `golden` has 6,217 slots and `short` 1,609, both above 1,024 and not multiples of 64. `short` has 9 epochs, and a statement can first appear at epoch 6.
- **Public API:** `SimWorld::begin_run`, `predicted_epochs`, `export`, `outputs`, `order_violations`, `flip_bit`, `append_garbage` and `io::stall` are public, and `Partition` lacks `1,2` as the design says. A tear at 0 to 128 and at 4,095 bytes lands on a 4,096-byte header write.
- **Build order.** With stubs: 247 to 253, 344 to 348, 370 to 377, 398 to 406. These need the finished world leaf and oracle: 254 to 264, 267, 330, 341. All suites need the finished `assemble`, and the guarded lines of 302 to 341 the finished `start`.

## Where I looked hardest, and what I did not check
- Hardest: engine attacks against the probe report and `restore.rs`, `savepoint.rs`, `exec.rs`; the lost-write controls; every path by which a sweep passes without a check.
- Not checked: whether the default seed meets the coverage floor, whether every mutation kind finds enough targets in `short`, run times against the tier limits, and sections 1 to 3 except where cited. I ran nothing, so B1 rests on the source and on the pattern in the E9e log.
