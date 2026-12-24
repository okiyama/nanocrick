# Check that the answers to tonight's code inspections really close the findings (you have no context, on purpose)

You are a zero-context verifier. You have not seen how this code was written or what its authors said about their
fixes. Read what is on the page and try it.

The card year is a new gym leaf (`gym/card-year/`, crate `nc-gym-card`, binary `card-year`) of the Rust repository
`nanocrick`, a small stream engine with crash-safe savepoints. Its first selling point is resilience, and its rule
is: **a claim nobody tried to break does not count as holding.** Its attack suites (`card-year attack kills |
barriers | sim | power | matrix | invariants | oracle | determinism | engine | external | mutants`, code under
`gym/card-year/src/proof/`, tests under `gym/card-year/tests/proof-*`) are the evidence for that claim.

Earlier tonight zero-context inspectors read those suites, planted defects, and reported findings: suites that
passed although the thing they guard was broken. The authors then changed the code and added tests. **Nobody has
checked those answers.** That is your task: for each finding, decide whether it is closed *as the code stands now*.

## Where things are

- The findings: `~/projects/card-year-run/reports/` — read these five, and nothing else in that directory:
  `code-matrix.md`, `code-barriers2.md`, `code-engine-attacks.md`, `code-pay-suites.md`, `code-pay-settle-index.md`.
  Every finding marked BLOCKING, and each numbered non-blocking finding (N1, N2, …) that describes a check which
  could pass wrongly, is in scope. Skip findings that are only about wording of documents.
- The code as it stands: worktree `~/projects/nanocrick-card-year-pay`, commit `6b6158d`. **Read only.** Never edit,
  build, test or run git commands that change anything inside it. `git -C ~/projects/nanocrick-card-year-pay log`,
  `show` and `diff` are fine; the answers lie in the range `c94af8b..6b6158d`.
- The list of breaks: `gym/card-year/BREAKS.md` there (entries B-048 to B-068 describe these findings and name a
  guard for each). Documents: `docs/intent/gym/card-year/proof/proof-design.md` and `proof-specs.md`.
- Your own copy, the only place where you edit, build and run:
  `mkdir -p ~/projects/card-year-run/scratch/verify-fixes && cd ~/projects/nanocrick-card-year-pay && git archive 6b6158d | tar -x -C ~/projects/card-year-run/scratch/verify-fixes`
  Before every cargo command: `export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0;`
  Run only single test files or single tests: `cargo test -p nc-gym-card --test <file> <filter>` or `--lib <filter>`.
  Never the whole package, never `--release`, never `card-year attack mutants` or `attack external`, never a suite
  at `--scale release` or `--scale long`. Never work under `/mnt/c`. Open no other directory under
  `~/projects/card-year-run/scratch/`.

## What to do, for each finding in scope

1. Read the finding and the defect its inspector planted (or the wrong behaviour it showed).
2. Find the code and the tests as they are now. Decide by reading whether the wrong pass is still possible.
3. **Try it.** In your copy, plant the defect the finding describes (or the nearest equivalent the present code
   allows; keep the plant minimal, one or two lines), then run the test file that ought to notice. Save the
   original first (`cp f f.orig`) and put it back before the next plant; check with `diff` that it is back.
   - If a test fails **because of the plant** (read the message; a compile error or an unrelated failure does not
     count): the finding is **closed**. Name the test.
   - If everything passes: **not closed**. Say exactly what still passes wrongly.
   - If the fix made the defect impossible to plant (the code path is gone, a type forbids it): **closed by
     construction**; say why in one sentence.
4. Where the answer is a new refusal or a new exit code, run the command itself in your copy and quote its
   decisive output line and exit status.
5. If, while reading an answer, you see that the new test could itself pass wrongly (it asserts on a constant, it
   compares a value with itself, it is `#[ignore]`d, its floor can be met without the thing happening), say so and
   show it with a plant.

Order: `code-matrix.md` first, then `code-barriers2.md`, `code-engine-attacks.md`, `code-pay-suites.md`,
`code-pay-settle-index.md`. Within a report, BLOCKING findings before the others.

## Limits

- The machine is shared and loaded; builds are slow. **Your report is due at 04:40 CST** by the host clock: run
  `~/projects/card-year-run/tools/now.sh` to read it (the machine's own clocks run fast; trust only this script).
  Check it after every plant. At 04:35 stop planting, put the last file back and write the report with what you
  have; list every finding you did not reach as *not reached*. A finding judged by reading alone is reported as
  *read only*, never as closed.
- Do not fix anything. Do not commit. Do not push. Do not message other agents.
- When you are done, delete `~/projects/card-year-run/scratch/verify-fixes/target` (keep the rest).
- If a finding or a requirement line can be read two ways, do not pick one silently: report it as a question.

## Report

Write `~/projects/card-year-run/reports/verify-fixes.md`: one table row per finding — report and finding id; the
plant (file, line, the edit in a few words); the command; the decisive output line; verdict (*closed*, *closed by
construction*, *not closed*, *read only*, *not reached*). Below the table, for each *not closed*: what passes
wrongly and the smallest change you believe would close it. Then anything from step 5.

Your final message (at most 150 words): counts per verdict, each *not closed* in one line, and the path of the
report.
