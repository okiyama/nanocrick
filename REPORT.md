# The card year: report of the night of 23 to 24 December 2026

Start 21:26:52 CST, end 06:55 CST (Windows host clock). The work is on the branch `cc/card-year` of
`~/projects/nanocrick` (worktree `~/projects/nanocrick-card-year`, head `18e4c5e`), pushed to GitHub.
`main` on ext4 was moved to the same head by fast-forward at 05:32, after the full gate of AGENTS.md was green
from a clean build with nothing else running. It is not pushed: GitHub's `main` is still `58b6b62`.

## In short

**About a third of the year you described is built, and that third was attacked all night.** One process on
nanocrick takes a seeded stream of 1,000 synthetic US credit card accounts through all of 2028: accounts are
opened, purchases are authorized by an issuer decision, held, cleared and posted, a statement is cut every month,
and cardholders pay, with a minimum due and a past-due mark. An independent oracle, written from the rules text by
agents that never saw the pipeline, predicts every byte of its output, and the same digest comes out when the
process is killed a hundred times on the way.

**Not built:** stand-in processing, reversals and expiry, interest and fees, disputes, tokens and virtual card
numbers, wallets, terminals, checkout and acquirers. The network step only checks routing. Seven of the ten areas
of the landing order have not started.

**Found on the way: 71 breaks**, each in `gym/card-year/BREAKS.md` with its seed or command and its fix.
Twelve are in the engine. None of those is fixed, because I changed no engine file; the card year works around
ten of them, and a command or a test shows each. Forty-nine are in my own attack suites, nine in the card year,
one in the oracle.

- The worst engine finding: **a savepoint image whose header says epoch 0 is resumed at whatever record its header
  names, with no barrier check. The bare engine skipped a record and exited with success** (B-012).
- The most useful finding about my own work: **attack suites that could not fail.** Zero-context inspectors planted
  defects and found, among others, a kill suite that passed with every output record corrupted, a topology matrix
  that could have run one topology in every cell, storage-fault suites that passed with a restart that lost dead
  letters, and a mutants command whose verdict was decided by code its tests never called. Each was fixed, and two
  more zero-context agents then planted the defects again: 36 of 41 findings were closed, all ten blocking ones
  among them; the two that were not got a test in a last round, and three could only be judged by reading
  (section 4).

## 1. What works, and how each sentence was checked

Lines marked *(mine)* I ran myself; the others come from the agent that built or inspected the part, and say so.
The frozen head is `92e99d8` (04:31): every recorded attack run and every measurement is of it. The final head
`18e4c5e` adds the results file, one test that was switched on and one row of a design table; the gate ran there.

- **One command runs the card year and prints a digest; a second runs it under a seeded kill schedule and prints
  the same digest.** *(mine)* From the repository root:
  ```
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --dir target/card-year/year
  cargo run --release -p nc-gym-card --bin card-year -- run --world year --kill-seed 7 --dir target/card-year/year
  ```
  At the frozen head the first took 165 seconds and the second, killed 25 times at seeded points in
  changing topologies, 211 seconds, both through `cargo run` on eight cores with tests running beside them
  (alone on the machine the year takes 59 seconds, section 5). Both print
  `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`. `check` then found 367 of 367 savepoints
  clean, and `compare` found the last savepoint and both output files equal to the oracle's. The five-minute path in `gym/card-year/README.md` does the same for January (digest
  `fd486ba3…193c`; the run itself takes a second), then `check`, `compare` and two reports; I followed it as
  written.
- **The year: 2028, 1,000 accounts, with payments.** 766,032 records, 367 savepoints, 8,785 settlement steps.
  252,812 authorization requests: 239,448 approved (94.7 %), 12,671 declined for lack of credit, 693 beyond the
  sixteen answers an account can log in one hour, which count as declined (a house rule). 12,000 statements;
  15.35 million dollars of payments credited; 1,679 minimum payments missed. *(mine: `report summary`)*
- **The independent oracle agrees.** *(mine)* January: every slot at each of the 32 savepoints and both output
  files over their whole length. The year: every slot at the savepoints of the twelve month ends and both output
  files over their whole length. 48 small cases at the edges of the payment rules, each computed by hand in the
  design, by the pipeline and by the oracle *(the suite's author; an inspector recomputed the hand table)*.
- **Kills.** *(mine)* `attack kills`, recorded in `RESULTS.md` at the frozen head at all three scales: 12 cases with 184 kills
  (`fast`), 98 cases with 2,265 kills (`release`), 421 cases with 10,667 kills (`long`: 3,602 inside a commit,
  2,406 inside a restore, 2,281 at the source, 1,086 in a settlement step, 1,069 at the egress sink, 223 at the
  dead-letter sink). Every kill landed, the predicted savepoint survived every time, and every killed run ends in
  the digest of its uninterrupted reference. The `long` scale holds the year under one schedule of 100 kills.
  `attack barriers` kills at every storage call of selected commits and tears their writes: 2,749 cases at
  `release`, each with a second kill during the recovery. At its largest scale it ran once, after the gate and
  unrecorded: 21,477 cases (2,172 kills inside a commit, 19,302 torn writes, a second kill inside every
  restore), every digest equal to the reference, 44 minutes on sixteen cores. The year was also killed 4 times
  from outside, at moments nobody chose (an earlier head): same digest, the invariants hold, equal to the oracle.
- **Storage faults and power loss, on simulated storage.** *(mine for the counts; the plants by an inspector and a
  verifier)* `attack sim`, 1,469 cases at `release`: a crash after every storage operation, torn writes and headers,
  flipped bits in either image or both, stalled sinks. Each ends in the right output or, with no valid savepoint
  left, in a refusal. `attack power`, 11,261 cases: the power is cut after every storage call of an uninterrupted
  run and of two restarted runs, in four stage partitions in turn, on storage that forgets unsynced writes and
  names. Both suites now fail under each defect that an inspector had got past them. At their largest scale
  both ran once, after the gate and unrecorded: `sim` 5,031 cases, `power` 73,533 cases with 53,592 power cuts,
  all passed.
- **Real sync calls.** *(mine)* A test binary that takes the place of `fdatasync` and `fsync` records which file
  each call names: over two lives of a run the sequence is exactly the directory, then for each commit the egress
  file, the dead-letter file and the image, the directory again after each new image name, and both sinks at the
  end. With a file sink that never syncs, that test fails; the engine's own 164 tests still pass.
- **Invariants at every commit.** *(mine)* January 32 of 32 and the year 367 of 367 savepoints, 23 invariants; the
  output names the ones it could not evaluate at a given savepoint.
- **Topology.** *(mine)* `attack matrix`, 378 cells at `release`: stage partition, batch size, ring size and ownership checks, in
  memory and as processes, change no byte of the output; each cell also asserts the topology it ran with.
  `attack determinism`: 8 cases, one of them in three stages.
- **Rules version 1 kept every byte when payments landed.** *(mine)* The year as it was before the payments work,
  run by the new code, has the same manifest and the same digest (`1083f38d…9321`, 783,880 records).
- **The attack suites were attacked.** 52 planted defects in the source, each killed by the test that names it
  *(mine: `attack mutants` at the final head, 25 minutes, after the gate; its author had run it once at an older
  head)*. Twenty zero-context code inspections, each with plants of its own, after
  inspections of every design, every requirements file and every test file (89 reports in all), and at the end the
  two verifiers named above.
- **Tests.** At the final head, in the gate from a clean build: `cargo test -p nc-gym-card -p nc-gym-card-oracle` 2,270
  passed, 0 failed, 9 ignored; the whole workspace 2,891 passed, 0 failed, 13 ignored, the card year's among them
  *(mine)*. The nine that are off by default are helpers of other tests, the suites and scales that take too
  long in a debug build, and two checks of the whole year (section 4). Each of the 1,669 requirement lines is cited by a test.
- **A first look at growth** *(mine; a probe on a loaded machine, outside the repository)*: January with 10,000
  accounts and with 100,000 accounts (6.5 million records, a 1.66 GB state table) each ran once, held the
  invariants, equalled the oracle at the last savepoint and kept its digest under 12 seeded kills.
- **`main` has it, on this machine only.** It was moved by fast-forward to `18e4c5e` at 05:32. The gate ran at that head from a clean build with
  nothing else running (`scratch/gate-final/summary.txt`): `cargo test --workspace` 2,891 passed, 0 failed, 13
  ignored; `cargo test -p nc-cli --features fault-inject` 42 passed, 0 failed, 1 ignored; the quickstart example;
  the card year's two packages 2,270 passed, 0 failed, 9 ignored; `cargo publish --workspace --dry-run`. I did not
  push `main`, because that is the one step that cannot be taken back, and AGENTS.md keeps it for you. The Windows
  checkout's `main` reference was moved the way AGENTS.md describes; its working tree stays on `argon/phase2`.
  The old head is `58b6b62`.

## 2. What does not work, was not built, or is weaker than it sounds

- **Seven of ten areas are not started** (landing order, `docs/intent/gym/card-year/card-year-design.md` §6):
  stand-in, the life of an approval (reversal, clearing in parts, expiry), interest and fees under Regulation Z,
  a rule added mid-year, disputes, tokens and virtual card numbers, the front of the path (wallet, terminal,
  checkout, acquirer). Area 3 is half done: the year runs for 1,000 accounts; growth was only probed.
- **Sources.** Regulation Z was read at the publisher and governs statement dates, the due date and what a
  payment does. ISO 20022 supplies message names only. The EMVCo, W3C and network documents are registered and
  unused, because their areas are not built. Three fetches failed with 403 and were not retried. Everything else
  is a house rule, labelled as ours in `rules-design.md` §11.
- **The year runs at an eighth of January's rate, and I know why.** 4,304 authorizations per second for the year
  against 33,405 for January, whole process with files. After any settlement step the engine rewrites and
  rehashes the whole table at the next savepoint (B-047), and the card year's table holds the approval slots of
  the whole period, so the pause for a savepoint grows with the period: 17.6 ms in January, 163 ms in the year,
  whose 367 savepoints are about its whole run of 59 seconds. A decision itself takes 0.2 µs. The numbers are in
  section 5.
- **Eight breaks are open:**
  - B-003 (engine): damage to output that was already committed is not noticed at resume. Only the digest and
    `compare` show it.
  - B-047 (engine): any tick handler makes the next commit rewrite and rehash the whole table. A cost, not a wrong
    result.
  - B-013: a program that swaps the stream or the images while `start` checks them gets past the checks.
  - B-021: `start` called without expected values accepts forged sink offsets (`card-year run` always gives them).
  - B-033: `attack kills` passes with a wrong prediction for a kill at the rename that installs a savepoint;
    `attack barriers` catches it.
  - B-018: the scan that forbids allocation in an operator misses a call with explicit type arguments.
  - B-019: the oracle's refusal of an oversized table names the wrong parameters.
  - B-037: the stream checker does not find every wrong count in a manifest.
- **Storage faults were never tried on a table with payments in it.** Section 4 lists the rest of what nobody
  attacked.

## 3. What broke (all of it is in `gym/card-year/BREAKS.md`)

71 entries: 48 fixed, 13 mitigated (the card year guards against it; the cause stays), 8 open, 2 seen once and
not reproduced.

### In the engine (not fixed; no engine file was changed tonight)

Each of the first nine is shown by
`cargo run --release -p nc-gym-card --bin card-year -- attack engine --case <case>`.

| Break | Case | What the card year does about it |
|---|---|---|
| B-012 An image with epoch 0 resumes at any record without a barrier check: a record is skipped, exit 0 | `n13-moved` | refuses such an image |
| B-001 Two processes on one savepoint base corrupt both outputs, and both can exit 0 | `n11-overlap-raw` | a lock on the run directory |
| B-002 A run resumed on a different stream is accepted | `n1` | binds stream and images to a manifest |
| B-003 Damage to committed output is not noticed at resume | `n2-flip-egress` | **open**: only the digest and the oracle show it |
| B-004 One CHECKPOINT with a far-forward epoch stops every later commit, exit 0 | `n3-middle-resealed` | checks the last committed epoch |
| B-006 With both images gone a run starts over and empties committed output, exit 0 | `n4-whole` | harmless for a bound stream |
| B-007 A record whose CRC flag is cleared is accepted with any content | `n9-amount` | generated records all carry a CRC |
| B-008 An END_OF_STREAM in the middle ends the run with exit 0 | `n10` | checks where the run stopped |
| B-009 An image committed before the first TICK carries nothing that ties it to its stream | `n12` | refuses an untagged image |
| B-010 After a power cut a sink's directory entry can be lost while the image survives | suite `power` | creates and syncs both sinks first |
| B-047 Any tick handler makes the next commit rewrite the whole table; no engine test pins the rule | a spike, in the entry | **open**: a cost, not a wrong result |
| B-063 A file sink whose `sync` does nothing passes every engine test | `tests/sync-calls.rs` | a test of its own that watches the system calls |

### In my own attack suites (49), the card year (9) and the oracle (1)

The pattern that matters: a suite that passes is worth nothing until someone has shown that it can fail.

- **B-032** The kill suite passed with every egress record corrupted. **B-026** The first commit after a restart
  was not compared with the image the run resumed from.
- **B-041 to B-044, B-069 to B-071** The storage-fault suites: their stream had no dead letter to lose; power was
  never cut in a run that was recovering; a suite with its list of cases cut short still passed; a fault counted
  as landed when the injector had merely decided on it; power was cut only in one-stage pipelines and only up to
  the first commit after a restart; a lost record, a flipped bit and a torn write were counted without looking at
  the files. All fixed, and all planted again by a verifier.
- **B-054** The topology matrix could pass having run one topology in every cell.
- **B-058** The verdict of `attack mutants` came from code that no test called: planted "a broken mutant counts as
  killed" passed 85 tests and made the command exit 0.
- **B-025, B-027, B-028** `--check-invariants` counted savepoints as checked that it had skipped; `check` silently
  used the older savepoint when the newer one was damaged; an image that names no barrier lost three invariants
  and still passed.
- **B-051, B-052** The measurement script could publish numbers of an engine built from older sources than the
  revision printed beside them.
- **B-067** Cases of `attack oracle` passed without having compared a table.
- In the card year itself: `start` aborted on an oversized image and panicked on a source that claims too many
  records (B-020, fixed); a run started without expected values passes with forged sink offsets (B-021, open).

## 4. What was never attacked

A claim nobody tried to break does not count as holding. The complete list is the table in
`docs/intent/gym/card-year/proof/proof-design.md` §13.2; these are the ones I would not want you to assume.

**Payments (rules version 2) got fewer attacks than the January slice.**
- The storage-fault suites (`sim`, `power`, `barriers`) run over streams of rules version 1 only. No torn write,
  bit flip or power cut was tried on a table that holds payment fields.
- `attack engine` and `attack external` do the same: version 1 streams only.
- The floors on where kills land are per suite, not per rules version, so a `kills` run could in principle pass
  with all its version-2 kills landing in one place.
- One kill is aimed at the commit that holds an uncredited payment (case `P2-uncredited`). No kill is aimed at its
  restore, and none at the case of a payment that arrives on the due day (P21).

**Storage and power.**
- Power loss exists only as a model (simulated storage that forgets what was not synced). No real power cut, no
  drive that acknowledges a sync it did not make, no real file system's ordering of directory changes.
- A second power cut during the recovery from a first one. Each storage call of a run loses power in one of four
  stage partitions (chosen by the call's number), not in all four; that the partitions make the same calls is
  checked by method and path, not by offset, length or bytes.
- Of the fault suites only `power` sees an engine that skips the sync of the dead letters when the pipeline has
  several stages, or in the later commits of a restarted run; `sim` passes with both. Three of its counts are held
  by one test each rather than by the suite.
- A model of power loss that is too kind in one respect (a sync of one file makes all durable; image writes
  durable at once) passes `attack power`; only the model's own tests catch it. A stall of a sink counts by what
  the stall reports about itself.
- Whether a `sync` reaches the disk is beyond every kill suite, because the kernel keeps what a killed process
  wrote. One test now watches the real `fdatasync` and `fsync` calls of a run (`tests/sync-calls.rs`); what the
  drive does with them is not attacked. The engine's own tests pass with a file sink that never syncs.
- The fault suites ran at their largest scale once each, after the gate, and are not recorded in `RESULTS.md`:
  `barriers` 21,477 cases (44 minutes on sixteen cores; a first try on eight cores was stopped after 27 minutes),
  `sim` 5,031, `power` 73,533, all passed. Nobody inspected those three runs. The exhaustive barrier kills run in
  the default one-stage topology only.
- A flip that reaches the comparison of the Merkle root itself was never made: every flip is caught earlier, by a
  chunk hash or the header CRC.
- A sink or savepoint file that reports a full disk, a short write or a failed sync while the process lives on.
- Another program changing the run's files while a command runs (B-013 is the one known case).
- The lock on the run directory was tried on ext4 only.
- Damage to committed output is not noticed at resume (B-003, open): only the digest and the oracle show it.

**The oracle and the invariants.**
- The year is compared with the oracle at the savepoints of the twelve month ends and over both output files,
  not at each of the 367 savepoints. January is compared at every savepoint. The kill runs of the year are
  compared at the last savepoint only.
- The reference run that the year's kill schedule compares against is itself not compared with the oracle inside
  that suite (the killed run is).
- The oracle shares three things with the pipeline: the SHA-256 crate, the derivation of the run tag, and (in the
  invariant checker, not the oracle) the minimum-payment constants of the wire module.
- `attack oracle` compares runs over sinks in memory; file sinks are covered by `compare DIR` and the goldens.
- The 23 invariants cannot see a statement cut a day late, a due date a month late, a swapped decline code, the
  purchase count, or a credit limit exceeded on a short stream. The oracle comparison sees all of these.
  `window_base` and `window_next` are bounded by no invariant.
- The fixtures never exercise invariant V22, nor the case in which V21 is skipped at an unclean barrier.
- The simulation's judge and the `invariants` suite do not say which invariants they could not evaluate.

**Topology and determinism.**
- The topology a run really used is noted beside the card year's calls of the engine's builder, not read back
  from the engine. With a builder call removed and the note kept the matrix passes; three tests of the run
  assembly fail. That the engine obeys its builder is covered by the engine's unit tests, not by the matrix.
- `determinism` repeats runs in the default topology, and in three stages over one stream only
  (`hostile-short`). A matrix cell in memory has no time limit.

**The attack harness itself.**
- The children of an `attack` that is killed live on and can write into the scratch paths of the next run. The
  time limit of a mutant can be outlasted by a child in another process group (the code is in
  `conformance/runner`, outside the card year).
- A panic outside the cases of a suite (for example while `matrix` prepares a stream) ends `attack` with exit 101
  and no report. A panic inside a case is a failed case in every suite.
- The floors of `attack external` are far below what it does (4, 4 and 1 for 40 kills).
- The result file of `measure` is replaced without a lock against `attack --record`.
- The answers to tonight's last code inspections were checked once, by two zero-context verifiers that planted
  the inspectors' defects again (`reports/verify-fixes.md`, `reports/verify-power.md`): of 41 findings 36 are
  closed, all ten blocking ones among them, 3 were judged by reading only, and 2 were not closed. Those two got a
  test and a new case at 04:30; I repeated one of the two plants myself, and nobody else looked at that last round.
  The verifiers ran the suites at scale `fast` only, and nobody checked the verifiers.
- Four guards that turn a panicking case into a failed one have no test (the processes of `matrix`,
  `determinism`, `engine`, `invariants`). The test that `determinism` runs through the thread pool reads the source
  text and can be satisfied wrongly.
- The mutants list holds 52 planted defects, all killed at the final head. It is a sample: two defects that
  inspectors planted by hand are not in it.
- Guards of older fixes were not each confirmed to fail without their fix.

**World and scale.**
- One population: 1,000 accounts, one seed. The digests in the README are of that seed.
- Growth was probed, not attacked: January with 10,000 and with 100,000 accounts ran once each, held the
  invariants, equalled the oracle at the last savepoint and kept its digest under 12 seeded kills (section 5).
  The year was not run above 1,000 accounts, and no run was made at a size where memory or time runs out.
- WORLD-307 and WORLD-308 (the year approves 90 to 97 % of requests; every month holds a decline for funds) are
  held only by two tests that are ignored by default; they passed tonight (25 minutes in a debug build).
- The order of checks for a PAYMENT that names an unopened account (WORLD-227) has no test. A payment retried with
  a new timestamp and an old number is not generated.
- No test holds the year's digest (the run is too long for `cargo test`): `RESULTS.md` states it and the kill
  schedule of the `long` scale compares against it.
- The claims that the operators and the tick handler do not allocate rest on a scan of the source text (plus an
  inspector's counting allocator, once), not on a test in the gate.

**Numbers.** Anything not in `RESULTS.md` was taken on a loaded machine and is labelled so in this report.


## 5. Numbers

All of it is in `gym/card-year/RESULTS.md`, written by `bash gym/card-year/rerun.sh` (January, three runs) and
`bash gym/card-year/rerun.sh --world year --runs 1` (the year, one run); the script rebuilds the release binary
from the committed tree first. Platform: WSL2 (kernel 6.18.58.1) on the reference box, i5-12600K, ext4, release
build, revision `92e99d80f76d`. Nothing else was running. A timed run starts only when the one-minute load average
is at most 1.00; at the ends of timed runs it was at most 1.00 for January and 1.97 for the year, which is the
run's own threads. The load average of WSL does not see the Windows host. Every timed run reproduced its digest.
Durations are by the one clock of this machine that keeps the host's time (section 7).

| | January 2028, median of 3 runs (lowest to highest) | The year 2028, 1 run |
|---|---|---|
| Authorizations per second, whole process with files | 33,405 (29,262 to 33,932) | 4,304 |
| Records per second | 90,862 (79,593 to 92,295) | 13,044 |
| Wall time of the run | 902.0 ms (888.0 ms to 1.03 s) | 58.73 s |
| Decision in memory (validation, three operators, terminal stage), median | 0.2 µs | 0.2 µs |
| The same, 99th percentile | 0.3 µs (0.3 µs to 0.4 µs) | 1.3 µs |
| The same, 99.9th percentile | 1.1 µs (0.8 µs to 1.2 µs) | 5.0 µs |
| With files, batch of one: approved request read to its answer written, median | 1.0 µs (0.9 µs to 1.0 µs) | 2.3 µs |
| The same, 99th percentile | 8.2 µs (8.2 µs to 11.0 µs) | 21.2 µs |
| The same, 99.9th percentile | 118.2 µs (115.0 µs to 119.4 µs) | 53.7 µs |
| The same, slowest | 204.7 µs (157.3 µs to 212.4 µs) | 380.7 µs |
| With files, default batch: approved request read to its answer written, median | 21.3 ms (21.2 ms to 21.5 ms) | 169.5 ms |
| The same, 99th percentile | 48.3 ms (48.1 ms to 50.2 ms) | 430.7 ms |
| Pause for one savepoint, median | 17.6 ms (17.5 ms to 17.7 ms) | 162.9 ms |
| Pause for one savepoint, longest | 22.5 ms (22.3 ms to 31.0 ms) | 696.3 ms |
| One settlement step, median | 144.6 µs (144.5 µs to 144.6 µs) | 287.7 µs |
| One settlement step, longest | 3.1 ms (3.1 ms to 3.2 ms) | 30.8 ms |
| Restart after a kill: to the first record read | 47.1 ms (44.3 ms to 48.4 ms) | 346.7 ms |
| Restart after a kill: back at the record of the kill | 56.0 ms (52.2 ms to 57.8 ms) | 377.4 ms |
| CPU time per 1,000 authorizations, user | 17 ms (15 ms to 19 ms) | 133 ms |
| CPU time per 1,000 authorizations, system | 7 ms (6 ms to 10 ms) | 50 ms |

What the table says:

- **A decision is fast and stays fast.** A request passes validation, the three operators and the terminal stage
  in 0.2 µs at the median, and in 1.1 µs (January) or 5.0 µs (the year) at the 99.9th percentile, in memory. With
  files and a batch of one, the answer to an approved request is written to the output file 1.0 µs (2.3 µs in the
  year) after the request was read at the median and 118 µs (54 µs) at the 99.9th percentile. Written is not
  synced: an answer is durable at the next savepoint.
- **The savepoints set the throughput, not the decisions.** Whole process, files read and written: 33,405
  authorizations per second for January and 4,304 for the year. The year is slower per request because its table
  is eight times larger (132 MB against 16.6 MB) and every savepoint rewrites and rehashes all of it: any
  settlement step marks the whole table as changed (B-047). One savepoint takes 163 ms at the median and there are
  367 of them, which is about the whole run of 59 seconds; in January 32 savepoints of 17.6 ms are about 60 % of
  0.9 seconds. A settlement step itself takes 0.29 ms at the median. This is the first thing to change if
  the year is to grow, in the engine (rewrite only what changed) or in the card year (whose table holds the
  approval slots of the whole period); it is a cost, not a wrong result.
- **With the default batch an answer waits for its batch:** 21 ms at the median in January and 170 ms in the
  year. In a replay one pull brings up to 4,096 records that share its instant, so an answer waits for every
  settlement step and savepoint ahead of it in its pull. That is a property of the batch in a replay, not what a
  cardholder would wait; a batch of one is the setting for latency.
- **Restart after a kill:** from the start of the new process, 47 ms (January) and 347 ms (the year) until the
  first record is read again, most of it reading and verifying the image; 56 ms and 377 ms until the run is back
  at the record where it was killed.
- **Cost.** The year takes 184 ms of CPU time per 1,000 authorizations (133 ms user, 50 ms system), with all that
  the year does around them: clearing, posting, statements, payments and 367 savepoints. January takes 24 ms. At
  $0.05 for one CPU-hour, which is my assumption for a rented core and not a measurement, that is $0.0000026 per
  1,000 authorizations, about 780,000 times below the $2 that `MISSION.md` keeps as a yardstick. It is the compute
  of one process on one box and nothing else: no network, no second site, no key storage, no people. It says
  that the engine is not what would make a transaction expensive, and no more than that.

Not in `RESULTS.md`: the first look at growth, a probe on a loaded machine and outside the repository
(`tools/scale-probe.sh`, outputs in `scratch/scale/`). It is January with the year's rules and payments.

| Accounts | Records | Run | Peak memory of the run | Under 12 seeded kills |
|---|---|---|---|---|
| 10,000 | 652,778 | 7.0 s | 482 MB | 47 s, same digest |
| 100,000 | 6,544,635 (state table 1.66 GB) | 125.6 s | 4.76 GB | 540 s, same digest, 6.9 GB |

Both held the invariants at all 32 savepoints and equalled the oracle at the last one and over both output files.
The times of the two commands of section 1 for the year (165 and 211 seconds) were taken through `cargo run` on
eight cores while tests ran beside them; the 59 seconds above are the measured figure.


## 6. Decisions I made for you

All 446 are in `~/projects/card-year-run/DECISIONS.md`, grouped, each with what was turned down and where it
is recorded. 131 of them settled a requirement line that could be read two ways; those are marked `[reading]`
there and stand in the Decisions tables of the design documents. I preferred the reading that is cheaper to take
back; where a ruling took the stricter one instead, its entry says what was turned down. The ones you are most
likely to want to reverse:

1. **Payments were built before the network's stand-in answers and before reversals and expiry, which do not exist yet.** Turned down: your handoff's order, because without payments four requests in five of the year are declined. (card-year-design.md §10, "What follows the slice")
2. **Interest, late fees, disputes, tokens and settlement between banks are not built; an account has one balance and pays no interest.** Turned down: the whole account area at once, too much for one night. (rules-design.md §12; RULINGS.md 23:50)
3. **`main` was moved on this machine once the gate was green on a quiet machine, and was not pushed to GitHub; the two card-year branches were pushed regularly.** Turned down: pushing nothing (AGENTS.md), because your kickoff asked for regular pushes; pushing `main`, because it cannot be taken back; leaving `main` behind a green gate. (RULINGS.md 02:35, 05:00)
4. **Payments were built on a branch of their own and joined the main card-year branch at 04:23, once runs without payments kept every byte, the year with payments equalled the oracle with and without kills, and all tests passed from a forced rebuild.** Turned down: no payments tonight, which leaves a year in which nobody pays. (RULINGS.md 00:45, 03:30, 04:20)
5. **The engine was not changed, although attacks found real weaknesses in it; they are written down as requests.** Turned down: fixing them overnight, because the engine belongs to other work. (decisions/intake-and-settlement.md, gate G1)
6. **The settlement step visits only approvals that a record touched since the last step; this fits the engine's rule on what such a step may depend on (NC-CORE-RT-083) only in its looser reading, which is yours to confirm.** Turned down: the strict reading, "for every possible table", which would undo the speed-up. (RULINGS.md 03:10)
7. **Approvals are decided at once, but holds, postings, payments and statements wait for a settlement step every virtual hour.** Turned down: feeding results back into the stream or changing the engine, which one savepoint could not cover or the engine rule forbids. (decisions/intake-and-settlement.md; rules-design.md §11, HR-25)
8. **Another program that swaps the input or savepoint files while a run is starting is not caught; this is a stated limit.** Turned down: tonight's possible fixes, such as an own storage layer under the engine. (RULINGS.md 00:05; proof-design.md §13.2)
9. **Damage to output that was already committed is not noticed when a run resumes, only by the digest or `compare` afterwards.** Turned down: a running hash beside the savepoint, a second truth with crash gaps of its own. (proof-design.md, decision "Altered committed sinks (N2)")
10. **Simulated disk faults, power loss and the exhaustive kills were never run on a stream with payments.** Turned down: adding them tonight, because those suites were still being repaired. (RULINGS.md 02:20; proof-design.md §13.2)
11. **The year with payments is killed 100 times in one schedule, and only its last savepoint is compared with the independent model.** Turned down: 300 kills and every savepoint, because each restart reads the whole table. (proof-design.md, decision "`year` under kills")
12. **The year is measured with one run, labelled as such; the January slice gets at least three.** Turned down: three runs of the year, about two hours on a quiet machine. (RULINGS.md 01:40; proof-design.md, decision "Runs behind a number over the year")
13. **No claim is made about growth: 10,000 and 100,000 accounts are only tried for January, outside the repository.** Turned down: a year at 10,000 accounts, about 480 GB of writes. (RULINGS.md 03:20)
14. **The year's customers were tuned so that 90 to 97% of requests are approved, with credit limits of $3,000 to $40,000 instead of your $500 to $25,000.** Turned down: the slice's customers, 49% approved even with payments. (world-design.md §12, "Population of the year")
15. **The issuer's decision checks only open account, right issuer and credit left; your three fraud operators, card blocking and verification are not in it.** Turned down: no alternative was logged for the fraud operators. (rules-design.md §11, HR-8)
16. **There are no card numbers: a request carries an issuer number.** Turned down: 16-digit numbers with a check digit, because January needs only one routing decision; they come with tokens. (rules-design.md §15, "Routing")
17. **Minimum payment: the greater of $25 and 1% of the balance, never above the balance; a missed amount is not added to the next one.** Turned down: adding it, because it is still in the balance. (rules-design.md §15, "Minimum payment formula")
18. **A missed minimum only sets a mark, which a late payment does not clear before the next statement.** Turned down: clearing it, because the mark says what was true on the due day. (rules-design.md §15, "A payment after the due day")
19. **A payment counts as on time until the end of the UTC due day.** Turned down: 17:00, the earliest the regulation allows, because the day boundary already exists. (rules-design.md §15, "Cut-off")
20. **The due day is the closing day plus 23 for closing days 1 to 5, otherwise the closing day minus 5 in the next month.** Turned down: a fixed number of days, because the due day would move from month to month. (rules-design.md §15, "Due date")
21. **Paying too much is credited in full, frees credit above the limit at once and is not refunded.** Turned down: rejecting it or capping the credit, because the regulation asks for the credit. (rules-design.md §15, "Payment above the balance")
22. **If two payments arrive in reversed order, the one with the lower number is silently ignored.** Turned down: remembering each recent number, because the account has no room for it. (rules-design.md §15, "Telling payments apart")
23. **The ISO 20022 schemas and the Mastercard rules refused automated download, so the rules rest on your handoff's summary of them and on house rules.** Turned down: copies on document-sharing sites, which your rules exclude. (CHECKPOINTS.md 21:55; card-year-design.md §8)
24. **For payments, the design and the requirements of each part were inspected in one stop, by fresh agents standing in for you as you had arranged.** Turned down: separate stops, as in the first half of the night; the logs give no reason. (RULINGS.md 00:20)
25. **Every requirement line is marked done (`[x]`) when a test of the gate cites it and passes; two lines on the year (its approval rate, declines in every month) are marked done although only tests that are off by default check them.** Turned down: leaving those two open, because the behaviour was shown tonight; marking only what an inspector saw twice. (RULINGS.md 03:20, 03:30)
26. **The fixes that answered the last inspections got one more check by fresh agents that planted the defects again, and the two findings they found unanswered were fixed half an hour before the freeze.** Turned down: saying only that the fixes were unchecked; leaving the two findings open. (RULINGS.md 03:47, 04:20)
27. **One test that still carried the mark of waiting for the generator was switched on after the freeze, so the final head is the frozen one plus that line, one row of a design table and the results file.** Turned down: leaving the mark for you; measuring again at the final head. (RULINGS.md 04:45)

## 7. For you to look at yourself

- **A check I cannot make for you.** The LID skill keeps a list of judgments that some models miss at some
  settings. It has no row for the model and effort this session ran at, and its rule for that case is to tell you
  once: please check the card year's mechanisms against the HLD's tenets and goals yourself, and look for decisions
  that a cold reader would question and that have no record. The three places where I see tension with the HLD are
  written down in `docs/intent/gym/card-year/card-year-design.md` §9: every commit after a settlement step rewrites
  the whole table (B-047), approval slots are allocated in advance for the whole period, and the longest attack
  tier does not fit in `cargo test`. The inspectors ran on the same model family as the authors, so they share
  whatever blind spot there is.
- **A fork in an engine requirement, which is yours.** `NC-CORE-RT-083` says what a tick handler's writes may
  depend on. Read as "for every table" the settlement step that visits only touched approvals breaks it; read as
  "for the tables its stream produces" it holds. The card year took the second reading. The line belongs to the
  engine, not to the card year. Undo with `git revert -m 1 3cd39ef`; a settlement step then visits every approval
  slot again (256,000 in January, 2,048,000 in the year) instead of those a record touched since the last step
  (2,269 on average in January).
- **Eleven engine findings and one engine test gap**, none fixed, because I changed no engine file. Section 3
  gives a command for each. Whether each is a bug or a contract the host must keep is your decision; the card year
  works around ten of them in `gym/card-year/src/run/`.
- **One engine test fails on a busy machine:** `nc-conformance --test crash`,
  `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason`, failed once at a load of 77 to 130 and passes
  alone (3 of 3) and in the final gate. It sets a one-second limit.
- **The clock of this WSL machine.** The adjusted monotonic clock ran 10 % fast all night against the Windows
  clock, and the wall clock was stepped back every 40 seconds or so. `CLOCK_MONOTONIC_RAW` agrees with the host.
  `measure` reads the raw clock and prints both. Every other duration printed tonight (cargo's "finished in",
  suite times) is about 10 % long, time limits fired about 9 % early, and Git and cargo, which compare file times,
  were each fooled at least once (B-017, B-051, B-062).
- **Disk.** The WSL image on C: grew from 134.6 GB to 197.5 GB tonight, 20 GB of that in half an hour around
  03:00, when five worktrees were built at once; it has not grown since 03:13. C: has 89.7 GB free (136 at the
  start). The image does not shrink when files are deleted. Of my worktrees only `~/projects/nanocrick-card-year` is left, with a release build of 139 MB; every
  other worktree of the night is removed with its `target`. The files in the image now take 111 GB, so about
  86 GB can go back to C: by compacting. Compacting it is yours to do from Windows (AGENTS.md names
  `C:\Users\Julian\cc.ps1 -Clean`). The only thing I ran on the Windows side was `cmd.exe /c echo %TIME%`,
  to read the host clock.
- **What went to GitHub.** The branches `cc/card-year` and `cc/card-year-pay`, through a remote named `github`
  that I added to `~/projects/nanocrick`. `main` was not pushed. AGENTS.md says nothing is pushed to GitHub without
  you; I read your "push to GitHub regularly" as the instruction for tonight and kept it to the two work branches.
- **Branches of mine.** 77 lane branches (`cc/cy-*`, `cc/pay-*`) are all merged into `cc/card-year`. My logs name
  them, so I left them; every tip is a parent of a merge commit, and this removes the names:
  `cd ~/projects/nanocrick-card-year && git branch --merged cc/card-year --list 'cc/cy-*' 'cc/pay-*' | xargs git branch -d`.
  `cc/spike-tick-dirty` is not merged and should stay as long as B-047 is open: it holds the spike that entry cites.
- **Things of yours that I left alone:** the handoff files and the modified `README.md` in the Windows checkout
  (`BRIEF.md`, `MISSION.md`, `README_OLD.md` and the rest are still untracked there); `RELEASE.md`, whose list of
  gates does not name the card year; a stray directory `gym/fraud-velocity/--out` on `main`; the untracked
  directory `ants-run/` of 5 December in the worktree `~/projects/nanocrick-main`; your other worktrees and
  branches.
- **Sources I could not read:** three fetches returned 403 and were not retried (pages of iso20022.org, one
  Mastercard PDF, iso.org). The Gemini report in the handoff folder was read in part. No member-only document was
  used. The registry is `docs/intent/gym/card-year/card-year-design.md` §8: every source with title, version, link
  and a grade (opened and verified, or only reported), and the SHA-256 of each Regulation Z file. Those files are
  outside the repository in `~/projects/card-year-sources/regz/`. If you download the ISO 20022 and Mastercard
  documents in a browser, that folder is the place for them; `gym/card-year/third-party/` is git-ignored for
  copies inside the tree.
- **A question the work raised:** settlement, statements and the due-date check all run in one TICK handler that
  walks state. That was enough for one month and one year. Interest, disputes and expiry will each want their own
  schedule; whether the engine should offer timers or windows as a library, or whether handlers stay the only
  mechanism, is worth deciding before area 5.
- **The shared scratch folder.** Subagents and I shared `/tmp/claude-1000/s/284837932927/scratchpad/`; I emptied
  it at the end (1.4 GB of inspectors' copies).

## 8. Where everything is

**In the repository** (`~/projects/nanocrick`, branch `cc/card-year`, head `18e4c5e`, and `main` at the same
commit; worktree `~/projects/nanocrick-card-year`):

| What | Where |
|---|---|
| The five-minute path | `gym/card-year/README.md`; the root `README.md` has a short section that points to it |
| Every break, with seed or command, and its fix | `gym/card-year/BREAKS.md` (71 entries) |
| Measured numbers, with platform and clocks | `gym/card-year/RESULTS.md`; re-measure with `bash gym/card-year/rerun.sh` |
| Design: what the card year is, the landing order, tensions with the HLD | `docs/intent/gym/card-year/card-year-design.md` |
| The rules (what a purchase, a statement, a payment do), sources, house rules | `docs/intent/gym/card-year/rules/` |
| How the rules sit on the engine (operators, settlement step, slots) | `docs/intent/gym/card-year/engine/` |
| The generator and its parameters | `docs/intent/gym/card-year/world/` |
| The attacks, what each can and cannot see (§13.2) | `docs/intent/gym/card-year/proof/` |
| Code | `gym/card-year/src/` (`wire`, `ops`, `settle`, `run`, `world`, `proof`), oracle in `gym/card-year/oracle/` |
| The list of planted defects | `gym/card-year/mutants/mutants.txt` |

**Commands** (from the repository root; `card-year` stands for
`cargo run --release -p nc-gym-card --bin card-year --`):

```
card-year run --world year --dir target/card-year/year                  # the year, about a minute
card-year run --world year --dir target/card-year/year --kill-seed 7    # the same under 25 seeded kills
card-year run --dir target/card-year/demo                               # January, about a second
card-year check target/card-year/demo                                   # the invariants over the last image
card-year compare target/card-year/demo --epochs all                    # against the independent oracle
card-year report statements target/card-year/demo --account 7           # one account's statements
card-year attack all --scale fast                                       # nine attack suites, a few minutes
card-year attack engine --case n13-moved                                # one engine finding, shown
cargo test -p nc-gym-card -p nc-gym-card-oracle                         # the card year's part of the gate
bash gym/card-year/rerun.sh                                             # measure January again (quiet machine)
bash gym/card-year/rerun.sh --world year --runs 1                       # measure the year again
```

A `run` in a directory that already holds a finished run resumes at its end and prints the digest at once; add
`--fresh` or use a new directory to run again. I left no run directory behind, so each command above starts from
nothing.

**Outside the repository** (`~/projects/card-year-run/`, not in git, safe to delete once read):

| What | Where |
|---|---|
| This report | `REPORT.md` |
| Every decision, grouped, with what was turned down | `DECISIONS.md` |
| The hourly log | `CHECKPOINTS.md` |
| Rulings as they were made, with reasons | `RULINGS.md` |
| The reports of the zero-context inspectors (specs, tests, code) | `reports/` |
| The briefs the agents were given | `briefs/` |
| Outputs of the runs this report quotes | `scratch/`: `record/` (the recorded suites and the year at the frozen head), `pay-full8.out` (all tests), `gate-final/` (the gate), `last/` (the planted defects and the largest scales, run after the gate), `measure-*.out`, `attack-long-kills.out`, `readme-walk/`, `year12/`, `scale/` (the growth probe), `extkill-year-31.out` |
| My helper scripts (clock, disk, gate, probes) | `tools/` |
| The Regulation Z texts as fetched from eCFR (third-party, not in git) | `~/projects/card-year-sources/regz/` |

The handoff folder `~/projects/card-year-handoff/` is as you left it.
