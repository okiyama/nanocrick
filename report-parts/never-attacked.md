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
