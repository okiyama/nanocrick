# Breaks

Every break found while attacking the card year, the engine under it, the rules text, the oracle or
the harness itself. Newest last; nothing is deleted. The format and the meaning of each status are in
`docs/intent/gym/card-year/proof/proof-design.md` §12.1. A flaky failure is a break and gets an entry.

Entries B-001 to B-005 come from the reconnaissance probes that were run against the unmodified
engine (revision `58b6b62`, WSL2, ext4) before the card year had any code. That probe crate is a
throwaway and is not in the repository; where an entry says so, its reproduction is a description
until the suite `card-year attack engine` exists and replaces it with a command.

## B-001 Two processes on one savepoint base corrupt egress and dead letters, and both can exit 0

- Class: engine
- Status: open (guard designed: `start` takes an exclusive lock on `<run directory>/lock`, engine-design.md §5.4; not yet implemented)
- Claim: R1, in part (two processes cannot run one directory at once)
- Found by: reconnaissance probe `e9-two`, seed 7, engine `58b6b62`
- Reproduce: not yet a repository command. Stream of 1,001 records with a CHECKPOINT every 100.
  Process 1 is paused before record 550 (epoch 5 durable). Process 2 resumes from epoch 5 and is
  killed at record 850 (epoch 8 durable). Process 1 continues to the end and exits 0. A third run
  exits 0.
- What happened: expected, a second process is refused. Observed, final egress has the right length
  (462 records) but only 396 distinct records: 66 duplicated and 66 missing; the state is correct.
  Started together 100 times, 92 rounds left egress and dead letters permanently wrong, and a third
  run alone exited 0 without repairing them. With process 2 allowed to finish, both exit 0 and
  egress holds 660 records instead of 462 until the next run truncates it.
- Root cause: `FileSink` appends with `O_APPEND` but commits its own private record count
  (`crates/nanocrick-core/src/pipeline/io.rs`); nothing in `savepoint.rs` or `pipeline/exec.rs`
  takes a lock. No engine requirement covers two processes.
- Fix: none in the engine tonight. An application lock (exclusive, non-blocking `flock` held until
  exit) was tried in the probe: 100 of 100 simultaneous starts gave one exit 0, one refusal and
  output equal to the reference.
- Guard: none yet (planned: engine attack N11).

## B-002 A run resumed on a different stream is accepted and exits 0

- Class: engine
- Status: open (guard designed: the manifest's digest is written into the WORLD slot as `RUN_TAG`
  and compared by `check_images` before a run, engine-design.md §5.2; not yet implemented)
- Claim: R1
- Found by: reconnaissance probe `e1`, seed 7 (stream A seed 7, stream B seed 8), engine `58b6b62`
- Reproduce: not yet a repository command. Run stream A to epoch 5 (record offset 500), stop, put
  stream B of the same length and CHECKPOINT positions in its place, run again.
- What happened: expected, a refusal. Observed, exit 0 with 501 records read and 5 epochs
  committed; egress, dead letters and state equal neither stream's reference, and equal exactly the
  reference of "first half of A, second half of B". The savepoint header held the barrier
  timestamp 499007 and B's barrier record had 499008: the evidence was present and not compared.
  Changing one amount inside the committed prefix of A is ignored the same way.
- Root cause: `crates/nanocrick-core/src/restore.rs` (`check_ingress`, `is_committed_barrier`)
  compares only the position and epoch of the committed CHECKPOINT. This is what requirement
  `NC-CORE-STATE-036` says; no requirement asks for the stream's identity.
- Fix: none in the engine tonight.
- Guard: none yet (planned: engine attack N1).

## B-003 Damage to committed egress or dead letters is not noticed at resume

- Class: engine
- Status: open (the card year does not guard the resume either; its digest and the comparison with
  the oracle show the damage afterwards, proof-design.md §13.2)
- Claim: none that holds: this is listed as known to be false
- Found by: reconnaissance probe `e2`, seed 7, engine `58b6b62`
- Reproduce: not yet a repository command. Stop a run after a commit, flip one bit in the committed
  part of `egress.bin` (or `dlq.bin`), or overwrite the file with zeros of the same length, run again.
- What happened: expected, a refusal or a repair. Observed, exit 0 and the damage stays in the
  final file. Only a file shorter than the committed length is refused (`NC-E-SINK-SHORT`, exit 65).
  A reader can find a flipped egress record by its own CRC, but not a dead letter: no dead-letter
  record passes its own CRC, because bytes 45 to 47 are rewritten after the CRC was computed
  (`NC-CORE-ABI-031`).
- Root cause: `restore.rs` (`prepare_sinks`) compares lengths only, as `NC-CORE-STATE-037` says.
- Fix: none.
- Guard: none yet (planned: engine attack N2, which is expected to keep failing and says so).

## B-004 One CHECKPOINT with a far-forward epoch stops every later commit, and the run exits 0

- Class: engine
- Status: open (guards designed: every record of a generated stream carries a CRC, and `start`
  compares the last committed epoch with the expected value and fails the run on a mismatch,
  engine-design.md §5.5; not yet implemented)
- Claim: R1, R2
- Found by: reconnaissance probe `e3`, seed 7, engine `58b6b62`
- Reproduce: not yet a repository command. In a stream of 1,001 records with ten CHECKPOINTs,
  rewrite the `sequence_id` of the fifth (record 499) to 2^63 and either clear the CRC flag or
  recompute the CRC over the new id. Run.
- What happened: expected, the record is refused or the run fails. Observed, exit 0; epoch 2^63
  commits, CHECKPOINTs 6 to 10 are dead-lettered with reason 9, and nothing commits again: after
  1,000 further records with epochs 11 to 20 the durable offset is still 500. Outputs stay correct;
  what is lost is durability, silently. With a stale CRC the damaged record is dead-lettered with
  reason 4 and the run commits normally from epoch 6: a CRC protects against corruption, not
  against a producer that writes a wrong id.
- Root cause: `crates/nanocrick-core/src/validate.rs`: the only epoch check is
  `sequence_id <= last_committed_epoch`. As `NC-CORE-ABI-026` says; nothing limits a forward jump.
- Fix: none in the engine tonight.
- Guard: none yet (planned: engine attack N3).

## B-005 The probe harness reported passes for cases that never happened

- Class: harness
- Status: fixed in the probe; carried into the design as a rule (proof-design.md §1.3: every suite
  reports planned, landed and evaluated counts, and an assertion below its floor fails)
- Claim: every claim the harness is used for
- Found by: reading the probe's logs against its own counts
- Reproduce: not applicable (the first build of the two-process probe is gone).
- What happened: the first build of the two-process probe ran 40 rounds and compared output only
  when both processes exited 0, which never happened, so it reported 0 wrong out of 0 compared as a
  pass. The corrected probe found 92 wrong in 100. Separately, the first kill sweep counted planned
  kills that did not land (the process ended first) among its passes.
- Root cause: a check guarded by a condition, with no count of how often the condition held.
- Fix: the counts above; a suite that plans a fault and does not see it land fails.
- Guard: none yet (planned: the tests of "What every suite reports", PROOF-138 to PROOF-144).

## Surviving mutants

None recorded: the mutant suite has not been run.
