# Inspection of the failing tests of lane `proof-sim` (`attack sim`, `attack power`)

## Counts
- Tests: 81 (51 in `tests/proof-sim.rs`, 30 in `tests/proof-sim/power.rs`). Now: 0 pass, 78 fail, 3 ignored (each names its lanes), no compile error. The failures I read are `todo!()`.
- Requirement lines in scope: 64 (269-300, 486-494, 342-358, 509-514). All cited, none only by ignored tests. Every cited id exists.
- BLOCKING: 8. NON-BLOCKING: 10. Forks: 5.
- Trial implementation in `scratch/insp-proof-sim/`: 77 of 78 pass; the last cannot pass (B1). With B1 repaired, 78 of 78.
- 24 wrong versions aimed at suspected gaps: **23 pass all 78 tests**. Control group of 8 ordinary mistakes (model, plan, judges): 8 caught. So the parts are well tested; what `run_case` does with them is not.

The pure functions (`judge_*`, `predicted_survivor`, `baseline_gaps`, `landed_gaps`, `allowed_survivors`, the lost-write model) have strong tests. The gap is one level up: no test shows that a *case* uses them on the world it attacked.
Tests named P1 to P9b below exist in the scratch copy (`proposed_…`, at the end of both test files). They pass on the trial implementation and fail on the wrong versions named with them.

## BLOCKING
**B1. `every_stall_over_a_stream_with_dead_letters_…` cannot pass (274, 296).** `short_with_dead_letters` damages every 40th data record but keeps the manifest of `short`, whose kind is well-formed. The checker then rightly reports `recon_breaks: expected 0, found 8` and many `approval_flags`, and the test requires INVARIANTS to hold. The implementer's way out would be to stop checking the three well-formed invariants. Fix: give the stream a manifest with `Derivation::Edited { .. }` and build it with `SweepStream::new` (the run tag changes with the manifest). Verified: passes.

**B2. A sweep passes when a tear was never made (284, 299).** Three wrong versions pass:
 - `landed` is the constant `true` for crashes and tears;
 - no fault is injected for tears of slot and trailer writes;
 - such a tear is a whole write followed by a crash.

 Survivor and outputs are the same in each, so nothing notices. (Injecting no fault at all is caught, by `fresh > 0` only.) Stalls and power cuts have a test for "not landed"; crashes and tears have none. Fix (P2): `Crash { op: 1 << 40 }`, `TornWrite { op: <a slot write>, at: its length }` and `TornWrite { op: 0, .. }` (a remove) must give `faults == [(kind, false)]`. Take `landed` from the world's `counters.crashes` and `counters.torn`.

**B3. The survivor may be read from the image (486: "without reading an image").** `predicted_survivor` is tested well, but a `run_case` that takes the newest valid image as the expected survivor passes everything. RESUME then compares the engine with itself. Fix (P3): copy header 3 over header 1 in the reference's timeline and tear the first in-place header at 8. The prediction becomes 3, the disk holds 2, and the case must break exactly RESUME.

**B4. Only a crash from record 0 is shown to be compared with the reference (271, 288, 289, 296).** `a_crash_judged_against_a_reference_with_one_other_byte…` covers one crash. Versions that compare a tear, a flip or a stall with its own outputs pass. Fix (P1): alter one egress byte of the reference and require `[OUTPUTS]` for one case each of crash from 5, torn write, torn header, flip older, flip newer and stall.

**B5. The invariants need not be evaluated on the final image (274).** A `run_case` that hands the judge a made-up clean `CheckReport` passes. Fix (P4): run cases over the damaged stream *with* the well-formed manifest (today's mistake in B1) and require INVARIANTS to be broken.

**B6. "The suite shall fail" is tested nowhere (489, 298, 299, 358, 513, 355, 357).** `baseline_gaps`, `stall_reach_gaps`, `landed_gaps`, `first_commit_gap` and `control_gaps` are tested as functions; no test shows that anything calls them. A `reference()` that ignores the baseline's gaps passes (run). By reading: a `sim()` or `power()` that drops the other gap lists passes too, since their only tests are ignored and assert a pass. Fix:
 - P7: `reference()` over `short` cut to two CHECKPOINTs must be an error naming "in place".
 - One pure function per suite that turns results, baseline and stalls into the `failures` handed to `report`, with one test per gap.

**B7. A stall need not hold anything, and the run may ignore its settings (270, 294, 295, 493).** Three wrong versions pass: a sink that notes a stall and does not wait; a runner that always uses partition `3`; a runner that ignores batch and ring size. `CaseResult::partitions` is what the case says about itself. Fix (P5): over stalls at every 20th egress record of `short`, length 64, the most records handed out must be 0 in partition `3` and above 0 in `2,1`. The ignored suite test would catch some of these, after the implementation is done.

**B8. `attack power`: the case need not use its cut's subset, its allowed epochs, its preparation or its control.** All four pass:
 - The sweep keeps everything whatever the case says (350). Fix (P8): cut at the first `rename`; `Keep::Nothing` must give `fresh == 1`, `Keep::Everything` `resumed == 1`.
 - Any epoch is allowed as survivor (351, 352). Fix (P9b): replace the first egress sync in `uncut.calls` by an `Exists`, cut at the last call of commit 3, require `[SURVIVOR]`.
 - The sweep never calls `prepare` (354); only `prepare` itself is tested, and over `short` its absence changes no result. Fix: one function makes the model of a variant; test that both names are durable for `Sweep` and absent for `NamesNotSynced`.
 - `broke` is the constant `true` for `SyncsIgnored` (357), so a harness error would also count as proof that the model can fail. Fix (P6): in that control, no case with `Keep::Everything` may be `broke`.

## NON-BLOCKING
1. **The first control hangs on one lucky draw (355).** Only the cut at the first `rename` can lose a sink's name and keep the savepoint: 1 of 94 calls, 3 seeded cases, chance 1/4 each. My sweep had 1 `NC-E-SINK-SHORT` in 470 cases. Of 12 other seed derivations, 6 gave none, which fails the test and the suite. The implementer will have to fish for a seed. Better: at that cut enumerate the subsets, or draw more seeds in this control.
2. **Cuts with nothing to lose are counted as landed.** At 56 of the 105 calls no effect is pending, so the five cases are identical. Suggest printing the number of cuts with something at stake, with a floor of 1.
3. **SINKS_KEPT can compare a run with itself (291):** `before` read after the restart passes. Fix: expect the reference's sinks cut at the offsets of the stopped epoch, then alter the reference.
4. A flip of the older image made on a copy, with the world left intact, passes (288, 300). Fix: judge the bytes read from the world again just before the restart.
5. ORDER judged on the first run only passes (273). Fix: judge inside the one function that runs.
6. The power restart may use the first run's partition while reporting another (270). Fix: let the runner record the partition it hands to `assemble`.
7. The stall's note may always say "by its length": the sweep test checks only that the id occurs (297). Stall ids without the partition collide across partitions; uniqueness is tested within one (295).
8. Truncating an existing file at `open` may be durable at once in the model; no test (345). The engine does this only to a leftover `.tmp`, which restore has removed.
9. **Timing.** In `1,1,1` over `short` the most records handed out in a stall was 64, 39 and 30 in three runs of the same code: `nc_dst::io::stall` gives up after 10,000 idle polls, which depends on the scheduler. The 64 of line 298 and the printed ending can therefore vary between runs. `2,1` gave 64 each time.
10. The loop `a_case_that_leaves_out_one_of_its_checks…` says "each check of both sweeps" but lacks SURVIVOR and SHORT_OR_RIGHT. Add the two names.

## Forks
- **458 / 143, floors.** (a) The floor of every assertion is the number of cases that had to make it (the tests; a check nobody requires has floor 0 and vanishes). (b) REFUSED, RESUME, SINKS_KEPT and FLIP_REJECTED have a condition, so they need rows in `FLOORS`, at least 1 at every scale.
- **349, "every storage call … of a run".** (a) The calls of `create_sinks` are preparation and are not cut (the tests). (b) `start` makes them in every run, so they are cut too.
- **489, "no creation commit".** (a) One suffices (requirement text, tests). (b) Both creation commits must be in the log (a reading of the design's "both creation commits and commits in place").
- **352, "inside the commit".** (a) From the egress sync on (the tests; design §5.2 agrees). (b) From the first storage call; then a cut at either sink sync allows `g-1` only, which is stricter.
- **280, stalls over `hostile` at `long`.** Neither line nor test names the partitions: (a) all four, (b) three.

## The dispatcher's questions
- **(a)** Yes, in each of the three ways: B2, B3, B4, B5, B7, B8. A flip on a byte nobody reads is excluded: the flip test checks region, single bit and rejection for all 24 pairs.
- **(b)** The four conditions are tested one by one on `baseline_gaps`, each alone and by name. That a sweep stops on them is not (B6).
- **(c)** In the unit tests yes: from renames and header writes in the log, and from the bytes of old and new header. In the cases it is not enforced (B3).
- **(d)** Yes, well pinned: exact sets of outcomes for page pieces, length changes, order, names, a synced file without a synced name, `start_writeback`. Two controls exist; both need strengthening (B8, N1).
- **(e)** Ten checks are in the loop. The two others are pinned by `made_checks`, which requires them evaluated, holding and in `required` for every case of their sweep. Dropping either fails.
- **(f)** Below; all right.

## Recomputed and found right
- `short`: 1,358 records, 9 CHECKPOINTs, 9 epochs; first commit at offset 26 with 0 egress; without its first CHECKPOINT 8 epochs, the first with egress.
- Restore of one image 6 storage calls (2 `remove`, `open`, `len`, `read_at`, failed `open`) + creation 9 = 15; of two images 8 + rewrite 11 = 19. Counted in `savepoint.rs` and measured.
- Middle epoch 5; survivors of the flip rows 5, 4, none, none; 10 syncs per sink; stall places; tear lengths (17 + 1 at `fast`, 129 + 1 from `release`); 24 flip kinds; the subset counts of the model tests.
- Cases over `short`: 265, 707, 995 at the three scales; each scale contains the smaller.
- The source scan accepts the lane's tests (run in the scratch copy). No dependence on order, clock or network; scratch lies under `target/`.

## Where I looked hardest, and what I did not check
Hardest: what `run_case` of both suites can get wrong unseen; the lost-write model; the survivor rules against `savepoint.rs`.
Not checked: the three ignored tests, `run_directory_case`, and `sim()` and `power()` as wholes (their lanes are not merged); any stream but `short` and its two edits; the scales `release` and `long` beyond their plans and the 34 restarted crashes; whether `dense-hostile` reaches 64 records for both sinks.
The wrong versions were chosen by me where I suspected a gap, so 23 of 24 is not a rate for arbitrary mistakes. The fixes of N1 to N10, the `prepare` fix in B8 and the second fix in B6 were not tried.
No engine finding: over `short`, every crash, tear, flip and power cut at `fast` ended as required.
The scratch copy remains without its `target/`; `muts.sh` there reruns the wrong versions after a build.
