MERGE

Inspection of rules version 3 in the checker (`check`, V1 to V25), the reports and the command line of the card year (`gym/card-year/`). Branch `cc/v3-check`, commits `53a390c8`, `b3b57077`, `fc2f1f37`, `4efdd490` on `52b06114`; everything that needs fixtures was run on the merged tree `365beae2`. I wrote none of it. All runs were in clones of my own, under `/tmp/claude-1000/s/932045526554/scratchpad/l4a-inspect-VTz7` (called D below; it does not outlive a cleanup of /tmp). Paths of source files are relative to `gym/card-year/`.

I found no fault in the checker, the reports or the command line. There are gaps in the tests and four stale sentences; none blocks.

## What I ran and saw

1. **Scope.** `git diff 52b06114..4efdd490` over fixtures, `oracle/src`, wire, ops, settle, world, `crates`, conformance: 0 bytes. 15 files changed.
2. **Versions 1 and 2.** `run` (plain, and with `--check-invariants`), `report statements|decisions|summary`, `check` (directory, and two images with `--previous`) and `compare` over `golden`, `hostile`, `payments`, `hostile-payments`, with builds of `52b06114`, `4efdd490` and `365beae2`: standard output, standard error and exit codes are equal byte for byte.
3. **Whole leg.** `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` at `365beae2`, 18:47 to 19:10 on 29 December: 2,850 passed, 0 failed, 17 ignored, 38 targets. The kernel log has no suspend from 18:30 on, so none falls in any counted run.
4. **End to end, release build.** `fees`, `hostile-fees` and `--world fees` with seeds 1 to 5: `run --check-invariants`, `check` and `compare --epochs all` exit 0 with 0 violations. The checker of `52b06114` reports 542 violations over the same `fees` run, so the change is needed.
5. **Independent derivation.** A Python model that shares no code with the crate replays `ingress.bin`. Images equal byte for byte: `fees` 366 of 366, `hostile-fees` 364 of 364, `hostile-payments` 65 of 65. Lines of `report statements` equal as text: 576 of 576, 552 of 552, 73 of 73. For `fees` it finds 208 fees on statements, 531,032 cents, plus 5,800 open, 536,832 charged, as the run prints.
6. **Checker against the text.** The same model evaluates the invariants. Over 24,200 images of `fees` and `hostile-fees` with changed fields, the checker and the model report the same violations by invariant and account: 0 differ, and V24 and V25 are each violated thousands of times. Over 5,000 changed images of versions 1 and 2: 0 differ, and in the 50 images also given to the checker of `52b06114` it prints the same bytes.
7. **Random streams.** 400 streams (320 of version 3), 80,647 images made by the oracle, 2,682 payments taken out of turn, 2,414 lost: no false violation.
8. **Worked examples.** The streams of rules-design 10.3 and 10.4, and three of my own (24 cycles twice, and a statement closed on 28 December and cut on 3 January): 45 directories, `run --check-invariants`, `check`, `compare` exit 0. The model agrees with every line of my three. The stated values in `tests/version-3/mod.rs` for F0 to F22 and T1 to T12 agree with the page, compared by eye.
9. **The same error in pipeline and oracle.** In every row `compare` exits 0, so only the checker can see it.

   | Error in both | `check` |
   |---|---|
   | seven behind is credited | V22 over `hostile-fees` and over T13 |
   | three behind is not credited | V22 over `hostile-fees` and over T14 |
   | fee one cent low | V24 and V25 over `fees` and `hostile-fees` |

10. **V22 uses the stream alone.** With the oracle alone wrong (three errors) `check` still exits 0 with 0 violations while `compare` exits 1. `src/proof/check.rs` uses nothing of the oracle, ops or settle, and `src/proof/check/tests.rs:1004` enforces it.
11. **Command line.** About 60 command lines: bad versions, bad amounts, duplicate and missing values, fee flags below version 3, flags beside `--fixture`, a directory with another stream. Every exit code is the designed one.
12. **Default directory names.** The hash computed by hand for five fixtures equals the name that `generate` gives.
13. **Other commands at version 3.** `mutate` on a `fees` stream (three doubled messages, two lost legs), then `run --check-invariants`, `check`, `compare`, `export`, and `check` of one image alone: exit 0, 0 violations. `check-stream` refuses that stream (W16), as it must with legs lost.
14. **Markers.** 40 lines went to `[x]`; each is named by at least one test. PROOF-1063, 1064 and 1175 are still `[ ]`, rightly.

## The author's nine attack points

1. Numbers 6 and 5, and the cap before the floor: as the text (`src/proof/check.rs:370`, `449`, `454`, `476`). 2, 3. Late-fee and overtaken-payment derivations: runs 5, 6, 7 and 9. 4. A payment behind the END_OF_STREAM counts at no version (`src/proof/check.rs:752`); a plant there is caught. 5. The year is that of the closing day (`src/proof/report_cmd.rs:117`): right by run 8, but no test of the lane covers it (C01 below). 6. Versions 1 and 2: runs 2 and 6. 7. Stated case values: run 8. 8. The cases do take their tables from the oracle, as the author says; runs 5 and 6 do not. 9. Markers: run 14.

## Plants

65 plants of my own, one at a time: 27 in the checker at version 3, 20 on versions 1 and 2, 18 in the reports, the counts of a run, the directory name and the command line. First against `proof-check`, `proof-core` and the `proof::` tests of the library: 55 caught, 10 survived. The survivors then ran against the whole library and `proof-check`, `proof-core`, `proof-attacks`, `proof-compare`, `proof-kill`, `proof-barriers`, `proof-evidence` (1,493 tests).

A04, A10 and A19 ran there singly, the other seven together in one build. No test failed in any of these four runs, so all ten survive.

| Survivor | Place | What it means |
|---|---|---|
| A10 look back of five cycles from cycle 13 on | `check.rs:460` | no test stream is long enough |
| A15 V25 silent when an account claims more closed cycles than exist | `check.rs`, `late_fees` | no test of V25 on such a table |
| A19 a payment out of turn above 32,000 cents is not taken | `check.rs:731` | the test streams overtake small payments only |
| A26 no floor for V24 and V25 in the suite `invariants` | `check.rs`, near 956 | that suite has no version 3 stream yet (PROOF-1063 is open) |
| A27 V24 and V25 not judged at unclean barriers | `check.rs`, `late_fees` | no test has a wrong fee at an unclean barrier |
| C01 year of the day of the cut | `report_cmd.rs:117` | no test has a cut in the year after the closing |
| C03 the total restarts after twelve statements | `report_cmd.rs` | no test has a year total that crosses statement 12 inside a year |
| D02 version line behind the mutations in the hashed name | `rundir.rs:80` | no test names a mutated version 3 directory |
| D06 `--rules-version 3` beside `--fixture` accepted | command line | no test gives this pair; the real program refuses it (exit 64) |
| A04 V3 counts a fee only beside the PAST_DUE mark | `check.rs`, V3 | in a right table a fee always has the mark; without it other invariants report |

In each of these places the unplanted code is right by the runs above or by reading; the gap is in the tests. Worth adding first: C01, A10, A27, A19.

## Findings, none blocking

1. `README.md:179` is false once this is merged. False: that `check`, `run --check-invariants` and `report` do not follow version 3, and that `--world` and `--rules-version` know no version 3 stream. Still true: of the attack suites only `oracle` runs streams of version 3. Text that is true at `365beae2`, for the part from "The program follows" to the end of the line:

   > The program follows the rules versions 1 and 2, and version 3, which adds the late fee and credits overtaken payments, in part. The generator, the pipeline, the oracle and the commands `generate`, `mutate`, `run`, `check`, `compare`, `export` and `report` follow it. `--world fees`, `--rules-version 3` beside another set, and the fixtures `fees` and `hostile-fees` make streams of version 3; `--late-fee-first` and `--late-fee-repeat` set the amounts of the fee. Of the attack suites only `oracle` runs streams of version 3, and it does not evaluate the account invariants over them.

2. `src/proof/compare/payments.rs:606`: `CHECKED_UP_TO` is 2 and its comment calls that the highest version the checker judges. The checker now judges 3. Raise it in the joining step, with streams of version 3 in the suite `invariants` (`src/proof/check.rs:785` has none).
3. `tests/version-3/mod.rs:3` and `:388` say T1 to T12 and fifteen streams; the page at `365beae2` has seventeen, with T13 and T14. I ran both by hand (runs 8 and 9).
4. The ten test gaps in the table above.

## Not verified

- The survivors were not run against `proof-matrix`, `proof-errors`, `proof-measure`, `proof-schedule`, `proof-sim`, the world, ops and settle targets or the package `nc-gym-card-oracle`; one of those may catch one.
- I ran the plants for versions 2 and 3; I did not break every one of the 40 marked lines one by one at every version it names.
- The 17 ignored tests, and the attack suites at the scales `release` and `long`.
- While reading line 179 of the README I also printed that line from the lane's worktree once. It differs from `365beae2`; nothing here rests on it.
