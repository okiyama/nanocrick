# For the inspector of lane `oracle-year`

Branch `claude/oracle-year`, from `origin/cc/m-oracle-year` `e163cb9` with `origin/cc/card-year` `71529fc` merged in.
Head and test results: `REPORT.md`. Earlier inspections: `../run-notes/reports/m-oracle-year-A.md`, `-B.md`, `-C.md`.

## Stop A: design and requirement lines (inspected at `af3a82e`)

| Finding | Closed by |
|---|---|
| B1 sinks and header not required | `PROOF-926`, `931` |
| B2 only slots shown able to fail | `PROOF-934` and the table of defects in design §9.2 |
| B3 memory not bounded | `PROOF-930`: images held, the one being compared included |
| B4 "floor" against `--case` | "required number"; `PROOF-524` names 932 |
| B5 929 could not be met | reworded to the case's scratch directory, generator's temporary files allowed |
| B6 defect usually invisible | table says "at the TICK of 00:00 UTC directly before a CHECKPOINT"; §13.2 has the row for state between savepoints |

## Stop B: failing tests (inspected at `e900288`)

| Finding | Closed by |
|---|---|
| B1 suite need not use the comparison | `run_case_with(.., assembly)`; `a_case_of_the_suite_over_january_runs_the_comparison_of_this_file` |
| B2 930 tested on a helper | the gauge: `a_case_copies_no_image_of_the_first_run_and_holds_one_of_the_second_at_a_time`; release test under a bounded address space |

## Stop C: code (inspected at `e163cb9`: nothing blocking)

What changed since that inspection:

1. The merge of the card-year line. Two textual conflicts, both in `proof-design.md`: the claim table (both rows kept, R11 from the lane) and row `X13`, which both sides had added. The one about a long stream's savepoints is `X14`; nothing refers to either number.
2. Fork F1 and non-blocking N1 of the third inspection (a run that ends with an error). Reading taken: the error alone is the case's report. `PROOF-933` and `1045` reworded, §9.2 and a Decisions row say so, and one test holds it.
3. N2: a comment in `World::take`.
4. N3 (no saved output of the year): the run is in this folder; see `REPORT.md`.
5. A row for the run that ends with an error in the table of defects of design §9.2 (`ec4e531`); its test cites `PROOF-934`.

## Assertions, and the defective subject that makes each fail

All in `gym/card-year/src/proof/compare/worlds/tests.rs`; the subjects are `Doctored` pipelines.

| Assertion of the suite | Defective subject |
|---|---|
| Every slot equals the oracle's at every barrier | `Defect::Settlement`: one byte of a cut statement, wrong at one savepoint only; in both runs, and in the first alone (header) |
| Both sinks equal over their whole length | `Defect::Record` on egress and on the dead letters |
| Header of the image equals that of the first run | `Defect::Timestamp` in the second run alone |
| Barrier timestamp and offsets equal the oracle's | `Defect::Timestamp` and `Defect::Offset` in both runs |
| Both runs commit the same epochs | `Defect::NoCommit` in one run, first or second |
| The required number of savepoints | `Defect::NoCommit` in both runs; a required number one higher and one lower |
| The image is valid | `Defect::Invalid` |
| An error or panic of a run fails the case (never seen to fail: no defect was planted in the suite itself) | `Defect::Source` in the middle and after the last commit, in either run; `Defect::Panic` |
| One image at a time | a reader that keeps its images: the gauge then shows nine |
