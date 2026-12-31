DO NOT MERGE YET (interim, 30 December 2026). I found no defect in the program. The merge itself needs a repair by hand, and my runs and the full gate have not come through the machine lock.

# Inspection of rules version 3 of the card year (late fees)

Branch `cc/v3-close` at `068c789d`, to go into `cc/card-year` at `9a6985a7`. I wrote none of it. All work was done in clones of my own under `/tmp/claude-1000/s/932045526554/scratchpad/insp/`. Scripts and logs are in `/home/julian/Projects/nanocrick-notes/out/v3/L6/inspect/`.

**How I know a thing** is marked in three ways. *Read*: I read the text or the code. *Script*: a program of mine compared it. *Run*: a program of the card year was run. Up to now nothing of mine is marked *run*: every test and every `card-year` run needs the machine lock, and my turn, queued at 20:57, had 17 others before it at 21:15.

## Blocking

**1. The merge does not go through by itself, and one obvious way of resolving it leaves false sentences.** (Script: `git merge-tree`, and a trial merge in a clone.)

- *Where:* `gym/card-year/README.md`, the paragraph *What was run* and its table; `gym/card-year/RESULTS.md`, the section *Attack runs*. No other file conflicts.
- *Why:* the branch left `cc/card-year` at `2381b558`. Two later commits there (`f8818aa6`, `9a6985a7`) added 22 rows of attack runs at `2381b558f7d5`, with a table row and a paragraph in the README. The branch has none of them.
- *What is wrong if the branch's side is taken:* 22 recorded runs disappear. If only the rows are kept, two sentences of the README are false: "they come from three revisions" (it is four), and "At the two older revisions … the engine overwrites a savepoint image in place" (the engine of `2381b558f7d5` is the one here).
- *Smallest change:* apply `inspect/merge-resolution-on-068c789d.patch`. It is my proposed resolution, as a difference from `068c789d`: it brings back the 22 rows beside the branch's own and puts the two sentences right.

**2. The gate has to pass before the merge.** At 21:15 `gate-068c789d/` held a build log and no `summary.txt`; the gate was waiting for the lock. The gate will have run on `068c789d`, not on the merge result, which differs from it only in the two pages. One test reads the README of the tree: `a_run_of_slice_of_payments_and_of_fees_prints_the_digests_the_readme_shows` in `tests/proof-matrix.rs`. None that I found reads `RESULTS.md` of the tree. That one test has to run once on the merge result; it is in my queued turn, on my resolution.

## Not blocking

| # | Where | What is wrong | How I know | Smallest change |
|---|---|---|---|---|
| 1 | `tests/proof-core/fees.rs`, `report_prints_the_statements_of_f0_and_f22_…` | It is the only test that names RULES-STMT-103. The line also promises the words `late fee up to` on a statement that asks for no payment, and this test has no such statement. Another test of the same file, for PROOF-1170, prints such statements, so the behaviour looks guarded; the name stands at the wrong test | Read; my plant STMT-103 decides | Name RULES-STMT-103 at that other test too |
| 2 | `rules-design.md` §6.4 and §13 | 12 CFR 1026.7(b)(6)(iii) asks that fees be grouped under the heading "Fees" and itemized, with totals that use the term "Fees". The printed line has `late fee` and `fees this year`. The text cites the clause for the two totals and does not name the form among what is left out | Read, against the eCFR | One sentence in "What it leaves out" |
| 3 | `tests/settle/overtaken.rs:322` | RULES-SETTLE-093 is named by a test function in the oracle only; in the pipeline it stands in a comment of a table of cases | Read | None needed; whoever counts lines by script should know it |
| 4 | `RESULTS.md`, *Runs of rules version 3*; `README.md`, *Rules version 3* | The digest `110d6ff5…` of January at version 3 stands in both pages, and I found no log in `out/v3` in which that run was compared with the oracle: no suite has the stream, and the closing lane ran it (numbers 21 and 22 of its list) without a `compare`. The pages say such a thing of the year only | Read: its 30 commands and logs; a search of `out/v3` | One `card-year compare DIR --epochs all` over that run, and a word on it in `RESULTS.md`. It takes seconds and is in my queued turn |
