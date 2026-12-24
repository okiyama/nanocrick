# Inspection B: failing tests of lane `oracle-year`, `cc/m-oracle-year` at `e900288`

**Counts.** 11 lines in scope (925 to 934, 524). 20 new tests: 17 in `compare/worlds/tests.rs`, 1 in `compare/payments/tests.rs`, 2 in `tests/proof-compare.rs`.
Now: 18 fail, 2 are ignored (`scale_release`, `scale_long`), 0 pass, 0 compile errors.
BLOCKING 2. NON-BLOCKING 12. FORKS 3. Earlier B1 to B6: all closed. Storage move: no change of behaviour.

**How I checked.** Besides reading and running, I exported the commit to a scratch directory and wrote a throwaway implementation there. All 17 `worlds` tests passed at the first complete version, so none contradicts another and all can be met. I then put defects into it; "passes" below means I ran it, unless it says "by reading". Nothing in the worktree was changed.

## BLOCKING

**B1. Nothing holds that the suite uses the new comparison.** 926 and 929 to 932 speak of "a case of `card-year attack oracle`". Their tests call `compare_world`, `run_world`, `SecondRun::start` and `required_savepoints` directly. No test of the default run fails if `oracle()` never calls `world_cases`, or if `run_case` never calls `run_world`.
- Ran: `oracle()` extended by `world_cases`, `run_case` left as it is (one run, every image kept, no required number, no header comparison between runs). `scale_release_january_under_another_seed_agrees_with_the_oracle_at_its_32_savepoints` **passes**, and prints the same "32 epochs compared".
- By reading: the set's own `slice` at `long` (235), which 926 to 932 also cover, has no test of its path at all. Only `year` at `long` might notice, by running out of memory.
- So the defect tests of 934 can all be green while the suite does not have the ability they show.
- Smallest fix: let the function that runs a case take the assembly (`run_case_with(context, case, &dyn Assembly)`; `run_case` passes `CardYearPipeline`). Then
  - fast: for `slice` (All), `slice-seed-9001`, `year`, `year-seed-<n>`, an assembly that records `Which` and then returns an error. The case has to end with that error, which shows it came through `run_world`. It costs only the generation of the stream; if `year` is too slow in a debug build, keep `slice` in the fast tier and put `year` under `scale_release`;
  - `scale_release`: `slice-seed-9001` through `oracle` with `Timestamp` in the second run alone has to fail with the epoch;
  - the required number: assert that `run_case` passes what `required_savepoints` gives (a `NoCommit` in both runs has to name "compared 31", "required 32").

**B2. 930 is tested on a helper, not on the case.** "While a case ... compares every barrier ..., it shall hold at any time at most one savepoint image". The only test, `the_second_run_stands_still_until_the_next_image_is_asked_for`, drives `SecondRun` alone. It holds that the run waits. It does not hold that the case drops an image after comparing it, that the first run keeps none, or that `compare_world` uses `SecondRun`.
- Ran: a `compare_world` whose first run keeps every image file. All 17 tests pass, and so does the release test.
- The lane names the first run as untested. The gap is wider: images of the second run kept after their comparison pass too (by reading).
- Fix: next section.

## What a test of "the first run keeps no image" looks like

**(a) A gauge, in the fast tier (preferred).** Everything that copies an image out of a `SimWorld` goes through one function in `worlds.rs` that returns the image inside a guard. The guard adds one to a counter when made and subtracts one when dropped, and the counter remembers its peak and its total per `Which`. `compare_world` takes the gauge, or returns it to the test. Over `short`:
- total of `First` is 0, total of `Second` is 9;
- peak over the whole case is 1, and the value after it is 0.
The first run reads its 128 header bytes under the world's lock (`world.lock().files.get(path)`) and does not call `SimWorld::file`, which clones the whole file.
It must be shown to fail: a test-only variant that keeps the guards has to give a peak of 9.
Weak point: code that copies bytes past the function is not counted. (b) covers that.

**(b) Peak memory of the program, `scale_release`.** Run the built binary for `--scale release --case slice-seed-9001` as a child with a bounded address space (`prlimit --as`, as `tests/proof-core/pipeline.rs` line 545 already does with `--fsize`) and require exit 0. In my throwaway version the test process peaked at 207 MB, and at 725 MB with the images of the first run kept, so a bound between them separates the two. `--as` counts mapped and not resident memory: choose the bound from the finished program. This one also catches B1.

## NON-BLOCKING

- **N1. 926, offsets: no test of the new path.** The line names "the ingress, egress and dead-letter offsets". `Stamping` changes the timestamp only. `compare_with` checks offsets and has its own tests (739), so this holds while `compare_world` uses it. Fix: let `Stamping` also change one offset, in both runs, expecting `Difference::Offset`.
- **N2. 931 for the first run alone.** What the header comparison is for (images stand for the run whose outputs are compared) is tested with one field, a timestamp in the second run. A comparison of only the timestamps passes. Fix: `Settlement` with `Some(Which::First)`. I ran it: the comparison reports `StateRoot` at epoch 7.
- **N3. 932 and the epoch neither run commits.** `an_epoch_that_neither_run_commits_fails_the_case` cites 932 and asserts neither number. A version that says only "not committed: epochs 9" passes (ran). See F1.
- **N4. The clause added to 524 has no citing test.** The test that cites 524 checks unique ids and an empty fast scale. The clause is exercised by `another_number_of_savepoints_than_required_...` (through `single_case = true` in `failed`), which cites 932 and 934 only. Move the citation.
- **N5. 929 looks at two instants.** `Watching` lists the directory when each run is put together, and the test lists it at the end. A file created and removed during a run or a comparison is missed. The type `WorldSeams` fixes sinks and storage in memory, which covers most of it. Listing the directory inside `on_tick` or at each commit closes the rest.
- **N6. 933 leaves two counts open.** `calendar` and `golden-versions` need only be above 0. `golden-versions` can be pinned under either reading of F2: 32 or 64. The comment "61 days and the start" is wrong: 61 CHECKPOINTs are 60 days and the start.
- **N7. 933 for the other cases** has worked since before this lane (`judge` writes "N epochs compared"). Only the payment half is new, and that is what the failing test covers.
- **N8. 925, 927: the rules version is not asserted.** `year()` is version 2 and `slice()` version 1 today. One assertion each on the parameters.
- **N9. "The longest cases are handed out first" is not what the test sees.** It looks at the order inside `world_cases`. If `oracle()` appends that list after the fixtures, `year` is handed out last and the test passes. No line requires the order; the design states it.
- **N10. An invalid image** "fails the case" by the design of §9.2. No defect in the tests makes one. A `Stamping` that leaves `header_crc32` old would.
- **N11. A sleep of 50 ms** in the test of 930. It cannot fail a correct program. A run that does not wait but is slow could pass on a loaded machine; nine rounds make that unlikely.
- **N12. Time of the long tier.** In my throwaway version `year` had not finished when I stopped it after about nine minutes, on a shared machine, one thread busy. I did not look for the cause, and it may be mine. Three such cases stand beside the kills over `year`, so run `year` alone early in the implementation.

## FORKS

- **F1. An epoch that neither run commits (932).** (a) It is a missing epoch and no difference (so 471: "has no `epoch` line ... and finds no difference"). Then 932 applies and both numbers must be named. (b) It is a finding of its own, the case names the epoch, and the number is left out. The test accepts both.
- **F2. What a case of two runs prints (933).** "the number of savepoints whose slots it compared": (a) the sum of both runs, 122 for `P0-versions` and `P1-and-P2`; (b) the savepoints of one stream, 61, or one number per run. The test fixes (a) and says so in a comment. The line does not.
- **F3. A rejected case (933).** It runs the pipeline twice, with and without the rejected record. The test fixes 61, the count of the run that is compared with the oracle in the case's judgement. By reading, the other run has a comparison too, whose result the case does not judge. Counting it gives 122.

## Coverage

| Line | Tests that exercise it | Judgement |
|---|---|---|
| 925 | case list; `scale_long` over `year`, own seed (ignored) | good; the two further seeds are run by no test, only by the suite |
| 926 | sound pipeline; changed record; timestamp in both runs | function good; suite B1; offsets N1 |
| 927 | case list; `scale_release` over one seed (ignored) | good |
| 928 | case list, subset of the ten seeds | good |
| 929 | directory of a case | function good; suite B1; N5 |
| 930 | second run waits | B2 |
| 931 | header of the second run; epoch in one run only, at 1, 5 and 9, both ways | function good; suite B1; N2 |
| 932 | 8 and 10 required of 9; table of numbers | function good; suite B1; N3 |
| 933 | every payment case; a comparison that ended early | good; N6 |
| 934 | every row of the table in §9.2 | good, on the function the line names |
| 524 | see N4 | exercised, cited in the wrong place |

## Earlier blocking findings

- **B1** closed: 926 requires both sinks, the three offsets and the timestamp.
- **B2** closed: 934 with the table of §9.2 has a row for slots, each sink, the header, an epoch in one run, and the number.
- **B3** closed in the line: 930 counts images held, the one being compared included. Its test is B2 above.
- **B4** closed: 524 names 932; §9.2 and X13 say "required number", and §9.2 says it is no floor.
- **B5** closed: 929 is about the case's scratch directory and allows the generator's temporary files.
- **B6** closed: the table says "at the TICK of 00:00 UTC directly before a CHECKPOINT"; §13.2 has the row for the state between savepoints.

## The move to `compare/handover.rs`

No behaviour changed. I compared both versions line by line: the same two instants count as the close of a commit, the pending header is cleared before the callback in both, and the wanted set, the stop flag, the channel and the errors are the same. The one difference is that the file handle for the header is closed before the image is read. The seven tests of `compare_cmd` and all 72 default tests of `proof-compare` pass, those of the run made again among them. The path test for in-place headers (`sp.a`, `sp.b`) also fits the simulator's base `/sim/sp`.

## Recomputed or confirmed

- `short`: 9 savepoints; first statement by epoch 6, so epoch 7 is a valid middle. The wrong byte is found at slot 49, `purchases`, 72900 against 72901; offset 8, width 8 as in the wire layout.
- 367 and 32: days of the range plus one (366, 31). 32 seen in the release run; 367 not seen in a run (N12).
- 61: CHECKPOINTs of a payment case, held by an older test.
- `slice` with seed 9001 generates and agrees with the oracle at 32 savepoints, through the old path and through mine.
- Every failure now is a `todo!()` of the lane, except that of 933, an assertion: `P0` has no line.
- No older assertion was removed or changed. No clock, floating point, hash map, real name or measured number in the new tests. Directories are separate per test, under `target/`.

## Where I looked hardest, and what I did not check

Hardest: whether the tests bind the suite or only its parts, and whether each defect is visible where the test expects it.
Not checked: the two further seeds of `year` and seeds 9002 and up of `slice`; `year` to its end; the suite at `release` or `long` as a whole; the source scan of 242 to 245 (I searched by eye). I did not clear cargo's fingerprints before the runs in the worktree; the failing set matches the source, so they were not stale.
