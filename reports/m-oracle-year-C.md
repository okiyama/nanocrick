Lines: 17 in scope (925 to 934, 1045 to 1048, 524, and 235, 738 where the diff touches them): 16 as written, 1 (933) depends on the reading (F1), 0 not found. BLOCKING 0, NON-BLOCKING 3, FORK 1. Shown 1 (F1), by reading 3.

# Inspection C: code of lane `oracle-year`, `cc/m-oracle-year` at `e163cb9`

## BLOCKING

None found.

**The two blocking findings of inspection B**
- **B1 (the suite need not use the new comparison): closed.** `run_case` is `run_case_with(.., &CardYearPipeline)`, and every case with a required number goes to `run_world`. Shown: with that branch disabled, `a_case_of_the_suite_over_january_runs_the_comparison_of_this_file` fails. For `slice` and `year` under their own seeds the same check is `scale_release` (I did not run it).
- **B2 (930 tested on a helper): closed.** `compare_gauged` counts images in the function that runs the case: 0 of the first run, 9 of the second, peak 1. Its stated blind spot is real: a copy made past `Held::take` is not counted (I planted one of each image of the first run, and the fast tier passed). The release test under `prlimit --as=900000000` is there for that; I ran neither that test nor the plant against it.

## FORK

**F1. 933, a case that compared everything and then ended with an error prints no count.** `worlds.rs`, `compare_gauged`: `subject.finish()?` drops the comparison `c`.
- (a) "each case that came to its comparison" includes it, so the line is missing. (b) A case that ends with an error has no result to print. The code takes (b).
- Shown by `insp::an_error_after_the_last_commit`: the second run fails after its last commit; 9 images were taken and compared; the report has `notes []` and one failure, `NC-E-IO: late: late error`. The case does fail, so nothing false is reported.
- Smallest change for (a): carry the count in the error's text. For (b): say so in 933.

## NON-BLOCKING

- **N1. An error of the second run hides where the runs part.** `World::take`, branch `None`: `self.ended()?` returns the error before `OneRun` is made, so the epoch the second run did not reach is not named. By reading. The case fails. 1045 can be read to want the epoch here too.
- **N2. The comment in `World::take` "Both committed an epoch that is no barrier" also covers an epoch the second run commits twice**, whose second image would be dropped unread. By reading not reachable: the engine refuses a CHECKPOINT whose id is not above the last committed one (`crates/nanocrick-core/src/validate.rs:76`). A word in the comment is enough.
- **N3. I found no record of the lane's own year runs.** See "The lane's claim".

## What I tried against the dispatch's list

| Suspicion | Result |
|---|---|
| A mismatch at one savepoint that heals | Shown caught. A TICK handler flips a byte of the last statement slot at the TICK before a savepoint and puts it back at the next. Planted in `short` at each of its 9 savepoints, in both runs, the first alone and the second alone: each of the 27 cases fails at that epoch. This changes the live table, so the image carries it with a valid root; I did not edit image files |
| Stops at the first savepoint | No. `golden` gives 32 and `payments` 67, each equal to the oracle's own barrier list, id by id |
| Skipped or wrong epoch under a full count | By reading: the epoch comes from the image's header; the whole header must equal the first run's; its ingress offset must be the barrier's position plus one. An epoch missing in one run is `OneRun`, in both the required number |
| Printed count taken from the plan | No. It is the length of `compared`, entered per epoch. Shown: with `compared = required` in the final check, two tests fail |
| Image overwritten before it is read | By reading: it is copied under the memory's lock inside the commit's own call, and the run then waits. The test that the run waits passes. My mutant without the wait gave no usable result (one run repeated the previous mutant's failures and looks stale, two timed out) |
| Both sides from one source | No. Tables, sinks, offsets and barriers come from the oracle crate, the images from the engine. The slot count and the names of slots come from the shared id plan, as before this lane |
| Header comparison or the run-out of the second run removed | Shown: tests fail for each |

**In release**, through the binary: `--scale release --case slice-seed-9001` passes, "32 epochs compared"; `payments-seed-9002` passes, "67 epochs compared". The scratch directory holds the stream only.

## The lane's claim (367 savepoints, three seeds)

**Not confirmed here.** I did not run the year, as told. I searched the reports, the logs and the run directory's notes and found no output of `year`, `year-seed-9001` or `year-seed-9002` from this suite. What I can say: the code would fail a year that compared any other number than 367, and the path it takes is the one tested above. Keep the output of the three runs beside the claim.

## Not checked

The year; the ignored tests of the lane; `slice` under its own seed and seeds 9002 and 9003; memory with three year cases on the pool at once; the source scan (I searched `worlds.rs` and `handover.rs` for `unsafe`, hash maps, clocks and `f64`: none).

House rules and annotations: nothing to report in the changed files. My tests: `gym/card-year/src/proof/compare/worlds/tests/insp.rs` in the scratch copy; mutants and output: `insp-run.sh`, `insp-run.out`, `rel.out` there.
Command: `slot.sh cargo test -p nc-gym-card --lib compare::worlds -- insp --nocapture`.
