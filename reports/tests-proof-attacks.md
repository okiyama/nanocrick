# Inspection of the failing tests of lane `proof-attacks`

Worktree `~/projects/nanocrick-cy-proof-attacks`, uncommitted tests over `05b877b`. The group "Engine attacks" and design §10 are the same text there and in `nanocrick-card-year`.

## Counts
- 55 requirement lines in scope, all 55 cited. PROOF-333 is cited only by an ignored test (waits for proof-core, proof-kill). 332, 334, 335, 336, 507 have running tests, but only of helpers (`changed`, `rounds`).
- 66 tests: 57 fail now (54 on `todo!()`, 3 on an assertion over the empty `ASSERTIONS`, `CASES`, `ROUNDS`), 9 ignored, each naming its lanes. 0 pass, 0 compile errors.
- Trial: I implemented everything that runs in one process. 56 of 57 tests passed at once; the 57th refuses a correct reading (B6). After bending that check, 57 of 57 pass in about 16 s, and the source scan passes.
- **Of 31 deliberately wrong versions, 25 pass all 57 tests, 6 are caught.** The process parts (N11, `CardYear`, `engine()`) could not run; findings on them (B5, B7, NB3 to NB5) are by reading.
- 7 blocking, 9 non-blocking, 4 forks.

The table of assertions, the floors, the seam `Sides` and the idea of `Tampered` are sound. The weakness is one: the tests believe `Check.holds` and never look at the directory the case prepared, and `Tampered` varies too few facts.

## BLOCKING

**B1. No test sees what a case did to the directory (304, 305, 307, 312, 318, 497, 501, and 306, 498 in part).** The edits are tested as functions; nothing ties a case to its edit. All tests pass when:
- `n1` also shifts the CHECKPOINT times: `start` then says `CARD-E-IMAGE-FOREIGN` from the barrier-time check, not from the run tag. This is the refusal for the wrong reason; "differs … only in amounts" (304) is not held.
- `n1` changes amounts after the cursor only ("on both sides of the cursor").
- `n2-zero-*` zeroes one record ("replaced by zeros of the same length"); `n2-flip-*` overwrites 64 bytes ("one bit").
- `n3-*-cleared` uses the resealed CRC.
- `n5-older` and `n5-newer` delete the same image, or **delete nothing** ("When the older or the newer … is deleted"): an attack that did not run passes.

*Fix:* one test with a `Sides` wrapper that keeps a copy at `run_to` and compares it with the directory when `raw` and `guarded` are entered. Per case: the ingress equals the `edit::` function's output; for N2 exactly one bit, or zeros over `[0, offset*128)`, with the offset read from the newest image's header; for N5 which image is gone, by header epoch; for N7 the length is below the offset; for N4 both images are gone. It answers dispatch question (c) from the files.

**B2. The fact a raw line names can be left out (309, 310, 326, 327).** `a_raw_run_that_is_wrong_in_the_one_fact…` only empties the DLQ. These pass:
- 310 as "some dead letter exists". The line says "every later CHECKPOINT dead-lettered with reason 9". This is B-004: an engine fixed to dead-letter the forged CHECKPOINT and commit the later ones would still satisfy 310, so 310 would not call the entry stale.
- 309 without "reason 4", or without "to commit the later ones".
- 326 without "reason 11".
- 327 as "the run returned success": "`ticks_ignored` 1" is in no test.

*Fix:* rows that change `dlq_reason` of the dead letters, drop one of several, set `epochs_committed` one lower (309), and set `ticks_ignored` to 0 or 2 in the newest image.

**B3. Exit codes are not pinned (306, 307, 318, 503, 504: "exit 0"; 304, 314, 316, 319, 322, 324, 340: "exit 65"; 312, 313, 329: "exit 1").** Three wrong versions that ignore the exit code pass. For N2 it matters most: if `run` one day refused the damaged sink, the digest would still differ, 306 would hold, and "not protected at resume" (§13.2) would be stale unnoticed.
*Fix:* `after_guarded` rows: exit 65 with a code for N2, N5, N9; exit 0 and 1 with the right code for each of `REFUSALS`; exit 0 with the right failed check for N3, N10.

**B4. "Both sinks unchanged" and "every file unchanged" are tested with the DLQ and an image only (304, 314, 316, 319, 321, 340, 498, 502).** These pass: a comparison that ignores egress; one that ignores ingress, manifest and `epochs.tsv`; 502 without looking at the DLQ; 498 that for the DLQ never reads the file. So `n2-*-dlq` need not show half of B-003.
*Fix:* loop the touch over egress and DLQ, and for the "every file" lines over ingress, manifest and `epochs.tsv`; run the 502 row over both sinks; run `n2_fails_when_the_raw_run_repaired_the_sink` for the DLQ too.

**B5. The suite's own judges can be hollow (305, 330, 341; 332, 333, 334; 336).** By reading.
- `CardYear::oracle` returning `Ok(None)` passes everything, ignored tests included: every disagreement is injected through `StandIn`. The stand-in's own comment says it looks at the newest image only, so "every slot at every barrier and … every byte" (330) is tested nowhere.
- `pair::overlap` for `Runs` and `Lives` may return constant `holds: true`; only `Raw` has a judge (`judge_raw`) with failing inputs. For 334 nothing asks that the 75 came "from the lock of `start`".
- `pair::together` may set `right: true` without a following run.

*Fix:* (1) an ignored test that gives `CardYear::oracle` a finished directory with one changed slot byte at a middle barrier, one egress byte, one DLQ byte, and requires `Some` each time; (2) a pure `judge_refused(case, pairing, exit, code, changed, first_digest, reference)` with failing inputs, as for `judge_raw`; (3) the same for the outputs of a round.

**B6. `a_raw_run_that_is_wrong_in_the_one_fact…`, row `n4-trimmed`, rejects a correct 317.** The line: "without the egress records committed before". The row's `whole_egress` writes *ingress* records as egress. The engine's egress records differ from them in bytes 22 (`status_flag`) and 40 to 43 (CRC): all 419 of 419 in `short`. A check that compares committed records byte for byte finds them gone, holds, and fails this test. The implementer would have to weaken the check to ids or lengths.
*Fix:* take the egress of an undisturbed raw run, as `n1_fails_when_the_mixed_run…` does.

**B7. The suite can pass with an attack that did not run (506, 507, 303).** By reading.
- Raw rounds: `report` is tested with all three pairings only, and the command's test asks for `not replayable`, which the guarded pairings print anyway. `engine()` that never starts two raw processes, or plans 0 rounds, passes.
- `missing` counts per assertion, not per case: `n3-middle-resealed` run twice and `-cleared` never meets every floor. 17 of the 45 assertions have a floor above 1.
- `report.faults.values().all(…)` in the suite's test is true of an empty map.

*Fix:* in the suite's test require `cases_passed == CASES.len()`, `cases_failed == 0`, non-empty `faults`, and the raw line with a number above 0; test that `report` fails when a pairing is absent, or when a case of `CASES` has no check although the total meets the floor.

## NON-BLOCKING
- **NB1. 308** passes for any record number inside the right sink: the wrong answers tried are `None`, 2^40 and the other sink. Add the damaged index plus and minus 1.
- **NB2. "Stale" is required only when the raw run returns an error** (and in `judge_raw`). A version that stays silent when a fixed engine *succeeds* passes. Ask for `stale` and the entry in the tests of N1's first egress, N2's repair and N3's rows too.
- **NB3. A round `[Some(70), Some(0)]` or `[None, Some(0)]`** is "not landed" and made again; an engine error or a hang under contention leaves no trace. 335 and 337 allow it (fork 2). At least print the exits of rounds that did not land.
- **NB4. `Overlap.landed`** has no test of how it is computed. It should come from signal 9, the evidence file, and the two header offsets.
- **NB5. `n11_two_raw_lives_leave_egress_with_records_twice_and_others_missing`** asserts neither; see fork 1.
- **NB6. `raw_run` may ignore its `wrappers`** (wrong version passes): the only test uses `NoWrappers`. Then the probe, `paused` and the kill never act in raw lives that use it. Pass a counting wrapper.
- **NB7. 497** may compare with the first stream alone ("either stream"). Add the second stream's egress as a tamper.
- **NB8. World-mutate is merged in `cc/card-year`** (`4f7338a`): after a merge the `describe` test can run, and the stand-in for `hostile-short` can give way to the real one. The stand-in puts a dead letter before every TICK; the real stream need not have one in the committed part at the epoch chosen. The case should require a non-empty committed DLQ.
- **NB9. `every_altered_stream_is_described…`** leaves out three of the six N3 cases.

House rules: ids exist, names say what is tested, no clock, float or hash map. Scratch is under `CARGO_TARGET_TMPDIR`, one directory per test; no dependence on order found.

## The dispatch's questions
- **(a)** An engine that *refuses* is noticed in every raw half, and for B-002, B-003 and B-004 the message must say stale. An engine that silently does right is noticed for N1 and N2 egress (seen) and N11 (`judge_raw`), not reliably for N2 DLQ (B4) and N3 (B2). "Nothing happened" is possible for N5 (B1).
- **(b)** Another code name is caught in all 9 refusals. The same code from an earlier check is not (B1, N1). A change made by the refusal is caught for the DLQ and images only (B4).
- **(c)** Not proven from files by any test. Indirectly: damage appended behind the committed part was caught, because restore cuts it off; N7's `NC-E-SINK-SHORT` can only come from below the offset.
- **(d)** A real N11(a) cannot pass without overlap: a 75 needs a held lock, and raw processes run one after the other leave the reference egress, which fails 331. N11(b) counts a round only with a 75. All of it rests on `overlap` and `together` reporting honestly (B5).
- **(e)** Yes: B7, and N5 with nothing deleted (B1). A skipped *assertion* is caught by the floors.
- **(f)** Caught: sinks compared where every file is required; N1 by digest alone; damage in the uncommitted tail; 498 as "success" for both sinks; 498 as "digest differs"; middle and last CHECKPOINT swapped. The 25 that pass are in B1 to B4, NB1, NB2, NB6, NB7 and fork 3.

## Forks
1. **331, "the reference's length and other content".** Reading 1: any other bytes. Reading 2 (design §10, B-001, the lane brief): some records twice and others missing. The tests take 1; one flipped bit would then count as the break.
2. **337, "neither … exits 75 … count the round as not landed".** Reading 1: whatever else the two did. Reading 2: only when both exited 0, and any other exit fails the suite. The tests feed only two exits of 0.
3. **317, "without the egress records committed before".** Reading 1: none of them is left. Reading 2: egress is not complete. A version that only compares lengths passes.
4. **506, how many raw rounds.** No line gives a number, and `ROUNDS` says "for each guarded pairing". Reading 1: 20 as well. Reading 2: any number, 0 included.

## Recomputed and found right
All 45 floors against the 24 in-process cases and N11 (330: 11 cases; 311: 4; 335 and 336: 40; 505: two processes that end); sides of the assertions; 2^63; 20 landed, 30 started, 30 evaluations of 336 in the round test; 200 starts at ten times 20; code names and exits against engine-design §5.6; the `start` and `digest` lines against proof-design §4; the case ids against the table of §10; edits of N3, N8, N9, N10, N12 against §10.

## Where I looked, and what I did not check
Hardest: what each `Tampered` row can and cannot tell apart, by trial. Not checked: anything that needs a second process, the probe or the command line; the real `hostile-short`; run time of the whole suite. Trial source (no `target/`): `~/projects/card-year-run/scratch/insp-proof-attacks/repo`, wrong versions switched by the variable `TRIAL`, results in `../mut.log`.
