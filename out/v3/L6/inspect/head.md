MERGE `cc/card-year-v3` at `84593f62`, once the full gate at `068c789d` has passed. Every check of mine agrees with the pages, and I found no defect in the program. At 12:49 on 31 December the gate had just begun its first leg, so it has shown nothing yet.

# Inspection of rules version 3 of the card year (late fees)

Branch `cc/v3-close` at `068c789d`, to go into `cc/card-year` at `9a6985a7`. I wrote none of it. All work was done in clones of my own under `/tmp/claude-1000/s/932045526554/scratchpad/insp/`. Scripts and logs are in `/home/julian/Projects/nanocrick-notes/out/v3/L6/inspect/`.

**How I know a thing** is marked in three ways. *Read*: I read the text or the code. *Script*: a program of mine compared it. *Run*: a program of the card year was run. All my runs were one turn under the machine lock, 31 December, 12:46:26 to 12:49:08, load 14.9 falling to 2.8. The last suspend ended at 11:15 that day, and the count of suspend lines in the kernel log was 18 at the start and at the end. No test failed without a plant, so none had to be repeated for load. The log is `inspect/turn1.log`.

## What has to be true before the merge

**1. The gate has to pass.** `gate-068c789d/summary.txt` held only its heading at 12:49. My runs cover chosen tests, not the whole suite. Read its last lines before merging.

**2. Merge `cc/card-year-v3`, not `cc/v3-close`.** Merging `068c789d` into `9a6985a7` conflicts in `gym/card-year/README.md` and `RESULTS.md`, and taking one side loses 22 recorded runs or leaves false sentences (script: a trial merge in my clone). The coordinator has since resolved this on `cc/card-year-v3`: `8e652a0e` has exactly those two parents, and `84593f62` adds one sentence. I compared it with the resolution I had made myself beforehand. They differ in wording and in that sentence only: all 44 rows are there, and both sentences I had named are right. From `068c789d` it differs in the two pages alone, so the gate's result carries over, except for tests that read those pages. Those passed at `84593f62`: `proof-core`, `proof-evidence`, `proof-matrix` and `proof-measure`, 476 passed, 0 failed (read: `logs/merge/turn3.log`). On my own resolution I ran the README digest test, the evidence tests and the `BREAKS.md` tests: 27 passed, 0 failed.

## Not blocking

| # | Where | What is wrong | How I know | Smallest change |
|---|---|---|---|---|
| 1 | `tests/proof-core/fees.rs:253`, `report_prints_the_statements_of_f0_and_f22_…` | It is the only test that names RULES-STMT-103, and it stays green when the words `late fee up to` are left out where nothing is due. The behaviour is guarded: two other tests of the file turn red (lines 364 and 472). The name stands at the wrong test | Run: plant STMT-103 | Name RULES-STMT-103 at the test around line 364 too |
| 2 | `rules-design.md` §6.4 and §13 | 12 CFR 1026.7(b)(6)(iii) asks that fees be grouped under the heading "Fees" and itemized, with totals that use the term "Fees". The printed line has `late fee` and `fees this year`. The text cites the clause for the two totals and does not name the form among what is left out | Read, against the eCFR | One sentence in "What it leaves out" |
| 3 | `tests/settle/overtaken.rs:322` | RULES-SETTLE-093 is named by a test function in the oracle only; in the pipeline it stands in a comment of a table of cases | Read | None needed; whoever counts lines by script should know it |
| 4 | `RESULTS.md`, *Runs of rules version 3* | **Closed.** January at version 3 had not been compared with the oracle. The coordinator ran it and `84593f62` says so. I ran it too: digest `110d6ff5…`, 32 savepoints and both output files equal, 0 violations | Run | None |
