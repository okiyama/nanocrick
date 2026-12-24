# Inspection of the failing tests of lane `proof-measure`

Worktree `~/projects/nanocrick-cy-proof-measure`, 05b877b plus uncommitted tests and stubs. Nothing there was changed.
The group "Measurements" and design §12.2/§12.3 are the same text there as in `~/projects/nanocrick-card-year`.

## Counts
- Requirement lines in scope: 19 (398 and 399, shared with `proof-evidence`, are tested here too). Without any test: 0. Tested only by ignored tests: 0.
- Tests: 44. Library 41: 40 fail, 1 ignored (`proof-kill`). `tests/proof-measure.rs` 3: all ignored (`proof-core`, `proof-kill`, `proof-evidence`). None passes, no compile error.
- 39 of the failures are the `todo!()` of the function under test, 1 is an assertion ("today reads no calendar clock").
- The source scan passes (23 of 23).
- **5 BLOCKING, 14 non-blocking, 6 forks.**

"Survives" below is by reading the tests. I wrote no implementation and ran no wrong version.

## BLOCKING

**B1. The section gets two headings, and the next rewrite leaves old numbers in the file (PROOF-400).**
`the_section_declares_the_platform_...` requires `render` to start with `"## Measurements\n"`, and `Bench::write` hands that text on. In lane `proof-evidence`, `write_measurements` is documented as taking "the text below the heading `## Measurements`, which this function writes itself", and its test passes text without a heading and requires one in the file. Both lanes can be green and the file then holds the heading twice. In that lane any `## ` line ends the section, so the second run replaces only the empty first section; the old tables stay below it.
Fix: the coordinator picks one owner of the heading (smallest: `render` starts below it, and its test says so). Extend `every_measurement_is_made_...`: start from a file with an *Attack runs* section, measure or write twice, require one `## Measurements` and the other bytes unchanged.
The same lane also has its own `Platform`, `Table`, `measurements()` and `revision()`. One of the two sets should go.

**B2. P1 and P5 can time a run that did no work (PROOF-389, PROOF-396).** Quoted: "over the wall time of whole processes that read and write files".
`card-year run` on a finished directory resumes at the last epoch, processes almost nothing and prints the **same digest**. A `timed(Whole)` that reuses the directory of the untimed run, or one directory for its three runs, therefore passes the digest check and every test, and reports a throughput far too high. The opposite error survives too: a directory without a stream makes `run` generate it inside the timed process. (P2(b) and P3 are safe: a run without pushes is an error in `answer_latencies`. P4 is safe through `Recovery::of`.)
Fix: a pure check with a unit test, for example over the text of `epochs.tsv`: exactly one `life` line, resumed at epoch 0 and offset 0, else an error and no sample. The integration test asserts it for each whole run, and that `ingress.manifest` was there before the start.

**B3. Nothing pins that the conditions written are those of the run (PROOF-398, PROOF-399, PROOF-386).** Quoted: "the lock file, the load bound and the highest load seen", "under the command that produced it".
`render` is tested over a hand-made `Report`. How `bench::run` fills the `Report` is not tested: tests over the scripted bench look at the table rows only. These survive: `highest_load: 0`; never calling `Gate::observe`; `max_load: 100` whatever `--max-load` said; a command text without `--max-load 4.00` or `--runs 5`; the default lock path; a debug build shown as release in the scripted path.
Fix: one scripted run with `--max-load 4.00 --runs 5`, a known lock and loads that peak after a timed run. Assert on `bench.written`: bound 4.00, that peak, the lock path, the digest, the stream facts, every field of `platform()`, and a command line that holds each flag given.

**B4. "at batch size 1 and at the default batch size" is not observed (PROOF-391).**
`answer_values(_, true)` only selects the row names. A bench that runs both kinds at the default batch, or both at 1, passes everything, the integration test included. P2(a) has the guard (a pull of several records is an error); P2(b) has none.
Fix: for `BatchOfOne`, an error when a `Pulled` has `records > 1`; for `DefaultBatch`, an error when none has. One unit test each.

**B5. The only test of PROOF-517 cannot fail on it.** It is `assert_eq!(super::STREAM, "slice")`, a constant compared with itself. A `measure()` that passes `"short"` to `measure_fixture` survives (the section would say `short`, so it is wrong but not hidden).
Fix: a check on the text of `measure.rs`, as the clock test already does: the body of `measure` calls `measure_fixture(STREAM, ...)`.

## NON-BLOCKING, in order of weight (N1 to N5 are worth fixing before the code)

- **N1. A timed run that ends in an error (PROOF-385).** `Scripted::timed` never returns `Err`. A `run` that skips failed runs survives: with `--runs 5` and one failure it writes a table from 4 runs. Add: `Err` in run `i` ends the command with that error, nothing written, lock free. By reading also: the real `Whole` and `Recovery` runs must refuse a child whose exit code is not 0; no test makes one fail.
- **N2. CPU time may be 0 or cumulative (PROOF-396).** The integration test accepts 0 in both `cpu_` rows, so ticks that are never read survive. `children_ticks` counts all children since the start; a bench that forgets to subtract the reading before the run survives as well. Require the sum of the two maxima to be above 0, and test the difference of two readings as a function.
- **N3. Rounding of CPU time is not pinned.** 5,000 authorizations divide the example exactly, so `ticks * 10_000 / a * 1_000` passes too. With 150 ticks and 23,000 authorizations it gives 65,000 us instead of 65,217. Add that case.
- **N4. Statement calls with several accounts (PROOF-394).** The test has one account. A version that looks only at the first ACCOUNT_OPEN survives and files most statement calls of `slice` under "no statement cut". Add a second account with another cycle day.
- **N5. The lock file may be truncated (question c).** Nothing checks that existing content of the `--lock` file survives. With `File::create`, `--lock RESULTS.md` empties the results file, also when the command then exits 2. Put bytes in the lock file and require them after `Gate::lock`; also refuse `--lock` equal to `--results` (64).
- **N6. The raw clock (PROOF-388).** A `monotonic_raw_ns` that reads `CLOCK_MONOTONIC` passes every test here, and I found no test of it in the worktree of `proof-kill`. The only check in `bench.rs` is that the name occurs; an unused import satisfies it. Add a check on the text of `probe.rs` for the constant.
- **N7. The lock between runs (PROOF-387).** `is_locked` is asserted inside `timed` only, so a lock taken anew for each run survives. Assert it in `load` as well, from the first timed run on.
- **N8. `Platform::read` has no unit test.** Only "debug build" is checked, in an ignored test. A relative or symlinked run directory must be made absolute before `file_system`; spaces in `/proc/mounts` are written `\040`.
- **N9. The start instant of P4 (PROOF-395).** `started_ns` read after the spawn survives. It cannot be tested well; say it in the doc comment of the real bench.
- **N10. Stream facts of the real bench.** The integration test does not compare the "Stream" line with the manifest (`requests`, record count). All P1 and P5 rates depend on them.
- **N11. END_OF_STREAM sync.** The engine syncs egress once more at the end. If the probe of `proof-kill` records `CommitOpened` there, `commit_pauses` fails every real run, as its test demands. Tell that lane; its skeleton does not say.
- **N12. A `--results` path that cannot be written** is found only after all runs. Check the directory first; no test does.
- **N13. No sample count in the tables.** Below 1,000 samples p99.9 is the maximum. A reader cannot tell. A column or a line would do; no requirement asks for it.
- **N14. `today_is_the_utc_day_...` starts the program `date`** and so depends on the clock (check 6). It reads before and after, so midnight does not break it.

## The dispatch's questions

**(a) Arithmetic.** All expected values are right (list below). Rates: truncation is pinned for `per_second`, the 64-bit overflow of `count * 10^9` too; CPU time is not (N3). A quotient above 64 bits needs more than 1.8 * 10^10 records in 1 ns; not pinned, not reachable. Zero samples, a duration of 0 ns in a rate, 0 authorizations, an instant before the start, and fewer than 3 runs are errors and tested. A percentile of samples that are 0 ns is 0 and legal. An empty list of statement calls fails the whole command; `slice` (cycle days 1 to 28, 31 days) does not reach that.

**(b) Honesty.**
| Case | Caught? |
|---|---|
| Digest differs | Yes, for each of the 15 runs, nothing written |
| Fewer than three runs | Yes, 0, 1 and 2 give exit 64 before anything is touched |
| Load above the bound | Start of each run: yes. The bound and the highest load in the file: no (B3) |
| A run that failed | No (N1) |
| A run that did no work, same digest | No (B2) |
| Batch size other than the label | No (B4) |
| Debug passed off as release | Rendering: yes. From the real build: only the ignored integration test |

The revision is read from git at run time, not from the binary. A binary built before the last commit is reported under the newer revision. `rerun.sh` builds first, which covers the intended use.

**(c) Writing when it should refuse.** Wrong digest, busy load, held lock and too few runs all leave `bench.written` empty, and the ignored process test compares the file for the held lock. The damage I found is B1 and N5.

**(d) Clocks by another route.** One: the program `date` in the test of `today` (N14). `/proc/self/stat` gives CPU ticks, not time of day. `tests.rs` splits the identifiers with `concat!` to get past the scan, but only to search source text; it reads no clock. The exemption covers `measure.rs` alone, so `measure/*.rs` stay scanned. No stub reads a clock.

## Forks
- **F1. `--wait` (PROOF-520).** Per wait (`gate.rs`: "every call waits up to `wait_s` seconds of its own", so 15 runs may wait 15 times, and the lock once more), or one budget for the command. No test tells them apart.
- **F2. Median of an even number of runs (PROOF-385).** Lower middle value (tested, marked FORK), or the mean of the two.
- **F3. "The middle epoch" of an even `E` (PROOF-395).** The lower (tested, marked FORK), or the upper.
- **F4. `+` in the revision (PROOF-398).** `platform.rs`: any changed working tree. `evidence.rs` in lane `proof-evidence`: a change of `RESULTS.md` alone does not count. One file would hold both.
- **F5. "Highest load seen" (PROOF-398).** Every reading, waits and ends of runs included (tested), or only the readings at which a run started.
- **F6. "The time" and "the duration" in P3 (PROOF-393, PROOF-394).** p50 and maximum per run (tested), or the whole P2 set with p99 and p99.9. The lines name no statistic.

## Coverage
| Lines | Tests | Judgement |
|---|---|---|
| 383, 384, 387, 520 | scripted bench, gate, process test | good; N7 |
| 385, 518, 519 | `stats`, `*_values`, rows of the section | good; N1 |
| 386 | gate, scripted loads | good for the start of a run; B3 for what is written |
| 388 | text check, ignored monotony test | weak; N6 |
| 389, 396 | `per_second`, `whole_values`, ignored real run | arithmetic good; B2, N2, N3 |
| 390, 392 | `decision_latencies`, run in memory over `short`, clock cost | good |
| 391 | `answer_latencies`, `answer_values` | arithmetic good; B4 |
| 393, 394, 395 | `commit_pauses`, `settlement_pauses`, `recovery_kill`, `Recovery` | good; N4, N9, N11 |
| 397 | a line that says P6 is not measured | right while the rules define no stand-in |
| 517 | constant | B5 |
| 398, 399 (shared) | `render` | B3 |

## Recomputed and found right
- Percentiles: 1..1000 gives 500, 990, 999, 1000; 10..110 gives 60, 110, 110 (ranks 6, 11, 11); `[7,3]` 3; `[7]` 7; `[5,1,5,5]` 5; 1..2000 gives 1000, 1980, 1998, 2000; the P3 lists give 20, 6, 80.
- Spreads: 20/10/30, 2/1/9, 20/10/40; the scripted runs 2000, 1001, 3002.
- Rates: 1; 1,000,000; 10^10 (product 10^20 is above 2^64); 2,500 and 10,000 per second; CPU 300,000 and 50,000 us.
- Latencies 7, 11; 40, 90, 800; 30, 30, 70 (`Pushed.records` is the total the sink holds, as `probe.rs` says); pauses 75, 30; recovery 400, 600.
- Kill positions `3g - 1`: 14, 47, 2 for epochs 5, 16, 1. 21,184 is 2028-01-01; cycle day 3 is closed by the step at the start of the 4th (rules §6.4).
- Clock cost 25,000 and 25,500 ps; fields 16 and 17 of `/proc/<pid>/stat`; load 2.97 is 297.

## Where I looked hardest, and what I did not check
Hardest: what a wrong bench can write with a matching digest, and the seam to lane `proof-evidence`. Not checked: that the tests can all be satisfied together (no implementation written); the ignored tests in action; whether the engine's in-memory run is available to `run_without_files`; how long three runs of each kind over `slice` take.
