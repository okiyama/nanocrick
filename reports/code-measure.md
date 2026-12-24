**Counts.** 30 lines in scope (383–400, 402, 517–521, 670–675): 29 as written, 1 differs (398), 0 not found. BLOCKING 2, NON-BLOCKING 9, FORK 1. Shown 7 (B1, B2, N1–N5), suspected or by reading 5 (N6–N9, F1).

Commit `1d54da5`. Copy, scripts and the section of my run: `~/projects/card-year-run/scratch/code-measure/` (`recompute.py`, `raw-dump.patch`, `raw/`, `inspect/R.md`, `gym/card-year/tests/inspect-revision.rs`). `target/` is deleted; `recompute.py` needs the slice stream generated again under `target/card-year/measure/stream-slice/`.

**Verdict on the arithmetic: sound.** I recomputed every percentile, maximum, count, rate, CPU cost and recovery time of one real slice run in Python from raw instants and the ingress and egress bytes. All agree to the last printed digit. No published duration comes from `Instant`, `SystemTime` or a sleep. The two blocking findings concern which program the numbers belong to.

## BLOCKING

**B1. `rerun.sh` can measure an engine built from older sources than the revision it prints.** `gym/card-year/rerun.sh:13`; proof-design §12.2, line 674. Shown.
- The script removes only the fingerprints `nc-gym-card-*`. The engine that is measured is in `nanocrick-core` (with `nanocrick`, `nanocrick-abi`, `nanocrick-dst`, `nanocrick-datagen`, `nc-conformance`), and those stay. The clock fault that the script's own comment describes therefore still applies to the engine.
- The script does what line 674 says, but the promise of §12.2 ("always built from the sources that the revision names") is false.
- Test: after a finished release build I appended `compile_error!("THE ENGINE SOURCE CHANGED");` to `crates/nanocrick-core/src/lib.rs`, dated the file 10 hours back, and ran the script's two lines (`rm -rf target/*/.fingerprint/nc-gym-card-*`, `cargo build --release -p nc-gym-card`). Output: `Compiling nc-gym-card-oracle`, `Compiling nc-gym-card`, `Finished`, exit 0. Control, same source with a current date: `error: THE ENGINE SOURCE CHANGED`.
- Smallest fix: remove the fingerprints of every workspace package (`nanocrick*`, `nc-*`), and widen line 674 to match.

**B2. The revision in the section is that of the working tree when `measure` runs, not of the program measured.** `measure/platform.rs:37-46`, called at `bench.rs:84`; line 398 ("the source revision"). Shown.
- `git rev-parse HEAD` is read at run time and nothing ties it to the binary. After a checkout or commit without a rebuild, `target/release/card-year measure` publishes the old program's numbers under the new commit, without a `+` if the tree is clean.
- `rerun.sh` narrows this but does not close it: the revision is read only after the wait for the lock (up to 600 s by default), so a commit made during the wait is the one named.
- Test: one built binary of `inspect-revision.rs`, run before and after `git commit --allow-empty` with no rebuild, printed `3a430d49cfd9+`, then `e056720ce4d4+`.
- Smallest fix: compile the revision in (for example an `option_env!` that `rerun.sh` sets), and refuse or mark when it is absent or differs from HEAD.

## NON-BLOCKING, most important first

**N1. The batch-1 latencies are service times, and the text does not say so (coordinated omission).** `section.rs:94-107`. Shown.
- At batch 1 the next record is pulled only after a settlement call or commit has ended, so no sample contains a wait for one.
- In my run commits took 12.10 s and settlement calls 3.58 s of the 16.40 s between the first and last instant: about 95 %. A request arriving then would wait, by up to the P3 maximum. (Busy machine: the share is not a result; the mechanism is.)
- The batch-1 table has no note, and the default-batch note calls the batch-1 figure "the decision itself". People will quote it as the answer time.
- Fix: a sentence above both batch-1 tables: "Service time: a replay offers no record while a commit or settlement call runs; a live request arriving then would also wait for it (P3)."

**N2. The sentence on the default batch leaves out one wait.** `section.rs:60-63`; line 675 asks for this wording. Shown.
- It says an answer waits for settlement calls and commits *ahead of it*. It also waits for the settlement call of the TICK *behind* it: the terminal stage runs `on_tick` before it flushes that batch (`nanocrick-core/src/pipeline/exec.rs`, `Terminal::handle`).
- In the raw instants every one of the 745 `Settled` events is directly followed by the push, and all 20,734 answers have a TICK as their next boundary.
- Fix: add "and for the settlement call of the TICK that follows it", in line 675 and in the text.

**N3. "The decision itself is the figure at batch 1" can point at two tables.** Shown by the run.
- Without files p50 was 0.300 µs, with files at batch 1 it was 1.600 µs; the second includes the write to `egress.bin`. Neither includes a `sync`: an answer is written, not durable, until the next commit, and the text does not say so.

**N4. Several tables do not define their number.** Shown by the section's text.
- P2 without files, P2 at batch 1, P3 and P4 give no from-event and to-event. Only the default-batch table does.
- The answer tables count approvals only (20,734 of 30,131 authorizations); the batch-1 table does not say so.
- "Default topology" (P1, P4, P5) is never spelled out.

**N5. No test holds the real runs to the raw clock.** `measure/tests.rs:401-412`. Shown.
- I timed P1 in `Native::whole` with a second `clock_gettime` wrapper in `probe.rs` that reads clock 1. All 82 tests of the measure and scan modules passed. The test only asks that the text `monotonic_raw_ns()` occurs somewhere in `native.rs`.
- Fix: assert that `probe.rs` holds exactly one `clock_gettime` declaration and call.

**N6. "Highest load seen" cannot tell a wait from a run.** `gate.rs:70-90`. By reading.
- Waiting at load 40 and then measuring on a quiet machine prints the same as starting at 0.9 and rising to 40 during the run. A run is sampled only at its end, so a burst early in a run of minutes can go unseen.
- Fix: keep and print the highest load at the ends of runs separately.

**N7. What the platform lines leave out.** By reading.
- On WSL2 the memory is the VM's, not the machine's, and the load average does not see the Windows host. A busy host passes the bound of 1.00 unnoticed. One sentence would do.
- Date, core count, rules and generator version, compiler version and profile overrides (`RUSTFLAGS`, `CARGO_PROFILE_RELEASE_*`) are not recorded. No line asks for them.
- A WSL2 kernel whose release name lacks "WSL2" would be declared native Linux.

**N8. The median of an even number of runs is the lower middle one.** `stats.rs:211`. The text says "median" only; `--runs 2` or `4` favours the smaller value.

**N9. The write of the results file is atomic but not guarded.** `evidence.rs:132-139, 236-253`; suspected.
- It writes beside the file, syncs and renames, but does not sync the directory. It reads, edits and replaces without a lock, so a row appended by `attack --record` in that instant would be lost (line 400). The window is milliseconds; I did not try to hit it.

## FORK

**F1. Line 398, "the source revision".** Reading 1: of the sources the measured program was built from. Reading 2: of the working tree at the time of the command. The code took 2. I count it as B2 because §12.2 states reading 1.

## The published numbers, one by one

Every instant is `CLOCK_MONOTONIC_RAW`. "Same" means my recomputation gave the printed digits.

| Number | From, to | Check |
|---|---|---|
| P1 authorizations/s, records/s, wall | before spawning `card-year run` to after its exit; counts are all `AUTH_DECIDE` legs and all records; truncated | same: 2051, 5579, 14689653.500 µs |
| P2 decision p50, p99, p99.9, max | return of the pull to the call of the next; one stage, no ring, sinks in memory | same: 0.300, 1.300, 10.600, 912.600 µs, n 30131 |
| P2 answer, batch 1 | return of the pull to the return of the egress push; file write included, no sync | same: 1.600, 158.100, 620.600, 210671.700 µs, n 20734 |
| P2 answer, default batch | the same, plus the waits of N2 | same: 352258.600, 1279647.600, 1293435.600, 1293435.600 µs |
| P3 commit | before the egress `sync` to after the closing sync | same: 320873.300, 702324.800 µs, n 32 |
| P3 settlement, other and cutting | around `on_tick` | same: 4157.300, 22350.500 µs, n 717; 4259.000, 15230.600 µs, n 28 |
| P4 first pull, pull at the kill | before spawning to the call of the pull; kill at record 41648, the middle CHECKPOINT | same: 182644.100, 282085.000 µs |
| P5 user, system | children's ticks of 10 ms from `/proc/self/stat` | same: 141.382, 15.598 ms |
| Clock cost, clock step | 100,000 readings in a row, before or beside the runs | read only: 29.702 ns, 100 ns |

- Percentiles use rank `n·p` rounded up, for each run, then median, minimum and maximum over the runs, as lines 518 and 519 say.
- CPU time does not share the 10 % error: a busy child's CPU time over raw time was at most 0.985, while `CLOCK_MONOTONIC` over raw was 1.100.
- With a step of 100 ns, the decision p50 is three steps. The step is printed, but its meaning for that number is not.

## The other questions of the dispatch

- **Clocks.** `SystemTime` occurs once, in `today()`, used only for `attack --record`. The one sleep paces the wait for lock and load; the wait's length is judged on the raw clock.
- **Runs that must not be published.** A failed process, failed end check, differing digest, resumed run, wrong batch size, missing key, lock timeout and load timeout all end before the only write, which is the last step. A killed `measure` therefore leaves the file as it was. Above `--max-load` it waits, then exits 2.
- **The lock** covers the untimed run and all timed runs. A second lock on the scratch directory stops two commands with different `--lock` files.
- **Stream identity.** Name, counts and digest are printed. A stream made with other parameters or another generator or rules version is not accepted as found.
- **Dirty tree and debug build** are marked (`+`, `debug build` at every table), not refused.
- **Slice and year.** `--runs 1` over `slice` is a usage error (64), as line 385 wants; the year accepts it. A single run is labelled "1 run", and the text adds that the spread then shows no variation. No line of the text applies to the slice only.
- **Planted defects.** Percentile rank one too high: 6 tests fail. Rank rounded down: 4 fail. P1 timed with `Instant`: the source scan fails. P1 timed with clock 1 through the probe: nothing fails (N5).

## Where I looked, and what I did not check

- Looked hardest at the path from instants to printed digits, the engine's flush order, and what ties the binary to the revision.
- **Departure from the dispatch:** `--runs 1` is refused over `slice`, so in my copy only I lowered the minimum to 1 and added a dump of the raw instants. The arithmetic and text code were unchanged. The load was 57 at the start and at most 75.63 seen, so the values above mean nothing as performance.
- Not run: `--world year` (forbidden), `rerun.sh` as a whole (its build lines only), a kill of `measure` itself, and concurrent writers of the results file.
