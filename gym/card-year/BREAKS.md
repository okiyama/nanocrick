# Breaks

Every break found while attacking the card year, the engine under it, the rules text, the oracle or
the harness itself. Newest last; nothing is deleted. The format and the meaning of each status are in
`docs/intent/gym/card-year/proof/proof-design.md` §12.1. A flaky failure is a break and gets an entry.

Entries B-001 to B-008 and B-010 come from the reconnaissance probes that were run against the unmodified
engine (revision `58b6b62`, WSL2, ext4) before the card year had any code. That probe crate is a
throwaway and is not in the repository. Where a repository command shows an entry, its reproduction is
that command and a line it printed; where none does, the reproduction says so.

## B-001 Two processes on one savepoint base corrupt egress and dead letters, and both can exit 0

- Class: engine
- Status: mitigated (the engine is unchanged; `start` holds an exclusive lock on `<run directory>/lock`
  until it returns, engine-design.md §5.4, `gym/card-year/src/run/lock.rs`)
- Claim: R1, in part (two processes cannot run one directory at once)
- Found by: reconnaissance probe `e9-two`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n11-overlap-raw`
  prints `n11-overlap-raw raw: ok, 3 of 3 checks held, shows B-001 of BREAKS.md`
  What the case does: stream of 1,358 records with 9 CHECKPOINTs. Process 1 is paused right after epoch 4
  (record 370). Process 2 resumes from epoch 4 and is killed after it committed epoch 6 (record 803).
  Process 1 continues to the end and exits 0. A third run exits 0. Final egress has the right length (419
  records) with 141 of them duplicated and 141 missing. Two processes started at once are no reproduction:
  at `ce2c246` 20 of 20 such rounds went right, twice, and one earlier run had 1 wrong round of 20. The
  probe's 92 of 100 was another program with other timing. The probe: stream of 1,001 records with a
  CHECKPOINT every 100, process 1 paused before record 550 (epoch 5 durable), process 2 killed at record 850
  (epoch 8 durable).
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
- Guard: `gym/card-year/tests/run-start.rs`: `a_lock_held_by_another_process_refuses_lock_dir_and_start_until_that_process_dies`,
  `start_on_a_locked_directory_is_refused_for_the_lock_before_any_other_check`. The attack on real files with two
  whole processes is engine attack N11 of `card-year attack engine`.

## B-002 A run resumed on a different stream is accepted and exits 0

- Class: engine
- Status: mitigated (the engine is unchanged; `start` refuses a stream whose length or SHA-256 is not its
  manifest's, and an image whose run tag is not the manifest's, engine-design.md §5.1 and §5.2)
- Claim: R1
- Found by: reconnaissance probe `e1`, seed 7 (stream A seed 7, stream B seed 8), engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n1`
  prints `n1 raw: ok, 2 of 2 checks held, shows B-002 of BREAKS.md`
  What the case does: run a stream of 1,358 records to epoch 5 (record offset 604), stop, put a stream of
  the same length and CHECKPOINT positions in its place, run again. The second stream differs in the amounts
  of one approved request before the offset and one after it. The bare engine succeeds, and its output is
  that of "first stream before the offset, second after it". The probe: streams of seeds 7 and 8, stopped at
  epoch 5 (record offset 500).
- What happened: expected, a refusal. Observed, exit 0 with 501 records read and 5 epochs
  committed; egress, dead letters and state equal neither stream's reference, and equal exactly the
  reference of "first half of A, second half of B". The savepoint header held the barrier
  timestamp 499007 and B's barrier record had 499008: the evidence was present and not compared.
  Changing one amount inside the committed prefix of A is ignored the same way.
- Root cause: `crates/nanocrick-core/src/restore.rs` (`check_ingress`, `is_committed_barrier`)
  compares only the position and epoch of the committed CHECKPOINT. This is what requirement
  `NC-CORE-STATE-036` says; no requirement asks for the stream's identity.
- Fix: none in the engine tonight.
- Guard: `gym/card-year/src/run/inputs/tests.rs`:
  `a_stream_of_the_right_length_with_one_changed_bit_is_a_mismatch_wherever_the_bit_is`;
  `gym/card-year/src/run/images_tests.rs`: `an_image_with_the_tag_of_another_run_is_foreign`;
  `gym/card-year/tests/run-start.rs`: `a_foreign_image_is_reported_before_a_missing_egress_file`. On real files: engine attack N1.

## B-003 Damage to committed egress or dead letters is not noticed at resume

- Class: engine
- Status: open (`start` refuses a sink that is missing beside a valid image, `CARD-E-SINK-MISSING`, but reads
  no committed sink byte; the digest and the comparison with the oracle show altered bytes after the run,
  proof-design.md §13.2)
- Claim: none that holds: this is listed as known to be false
- Found by: reconnaissance probe `e2`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n2-flip-egress`
  prints `n2-flip-egress raw: ok, 1 of 1 checks held, shows B-003 of BREAKS.md`
  What the case does: stop a run after epoch 5, flip one bit in the middle one of the 222 committed records
  of `egress.bin`, run again; the bare engine succeeds and the damage stays. `n2-flip-dlq` does the same to
  `dlq.bin`; `n2-zero-egress` and `n2-zero-dlq` overwrite the committed part with zeros of the same length.
  All three were run and print the same line under their own names.
- What happened: expected, a refusal or a repair. Observed, exit 0 and the damage stays in the
  final file. Only a file shorter than the committed length is refused (`NC-E-SINK-SHORT`, exit 65).
  A reader can find a flipped egress record by its own CRC, but not a dead letter: no dead-letter
  record passes its own CRC, because bytes 45 to 47 are rewritten after the CRC was computed
  (`NC-CORE-ABI-031`).
- Root cause: `restore.rs` (`prepare_sinks`) compares lengths only, as `NC-CORE-STATE-037` says.
- Fix: none.
- Guard: none (engine attack N2 is expected to keep failing, and says so).

## B-004 One CHECKPOINT with a far-forward epoch stops every later commit, and the run exits 0

- Class: engine
- Status: mitigated (the engine is unchanged; the stream file is bound by its manifest's SHA-256, and `start`
  fails the run when the last committed epoch is not the expected one, engine-design.md §5.5)
- Claim: R1, R2
- Found by: reconnaissance probe `e3`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n3-middle-resealed`
  prints `n3-middle-resealed raw: ok, 3 of 3 checks held, shows B-004 of BREAKS.md`
  What the case does: in a stream of 1,358 records with 9 CHECKPOINTs, rewrite the `sequence_id` of the
  fifth to 2^63 and recompute the CRC over the new id, run, then start again. CHECKPOINTs 6 to 9 are
  dead-lettered with reason 9 and the second start commits nothing. `n3-middle-cleared` clears the CRC flag
  instead and prints the same line under its own name. The probe: 1,001 records with ten CHECKPOINTs, the
  fifth (record 499) rewritten.
- What happened: expected, the record is refused or the run fails. Observed, exit 0; epoch 2^63
  commits, CHECKPOINTs 6 to 10 are dead-lettered with reason 9, and nothing commits again: after
  1,000 further records with epochs 11 to 20 the durable offset is still 500. Outputs stay correct;
  what is lost is durability, silently. With a stale CRC the damaged record is dead-lettered with
  reason 4 and the run commits normally from epoch 6: a CRC protects against corruption, not
  against a producer that writes a wrong id.
- Root cause: `crates/nanocrick-core/src/validate.rs`: the only epoch check is
  `sequence_id <= last_committed_epoch`. As `NC-CORE-ABI-026` says; nothing limits a forward jump.
- Fix: none in the engine tonight.
- Guard: `gym/card-year/tests/run-start.rs`: `a_forged_epoch_far_ahead_does_not_pass_on_the_first_run_or_when_started_again`;
  `gym/card-year/src/run/outcome/tests.rs`:
  `a_last_epoch_forged_far_ahead_of_the_expected_one_fails_the_last_epoch_check`. On real files: engine attack N3.

## B-005 The probe harness reported passes for cases that never happened

- Class: harness
- Status: fixed (the rule is in proof-design.md §1.3: every suite reports planned, landed and evaluated counts,
  a planned fault that did not land fails the suite, an assertion below its floor fails, and an empty report
  never passes)
- Claim: every claim the harness is used for
- Found by: reading the probe's logs against its own counts
- Reproduce: no repository command shows this; the description is of the throwaway probe, and the first
  build of its two-process part is gone.
- What happened: the first build of the two-process probe ran 40 rounds and compared output only
  when both processes exited 0, which never happened, so it reported 0 wrong out of 0 compared as a
  pass. The corrected probe found 92 wrong in 100. Separately, the first kill sweep counted planned
  kills that did not land (the process ended first) among its passes.
- Root cause: a check guarded by a condition, with no count of how often the condition held.
- Fix: the counts above; a suite that plans a fault and does not see it land fails.
- Guard: `gym/card-year/src/proof/suite/tests.rs`:
  `faults_are_counted_planned_and_landed_by_kind_and_one_that_did_not_land_fails_the_suite`,
  `an_assertion_below_its_floor_of_the_scale_fails_the_suite_and_every_count_is_printed`,
  `an_empty_report_never_passes_and_a_single_case_is_spared_the_floors_and_nothing_else`. Before the harness was
  written, 33 deliberately wrong versions of it were held against its first tests and 22 passed; the tests were
  changed until each failed, and the harness's author then caught 12 of 12 wrong versions of the finished code.

## B-006 With both savepoint images gone, a run starts over, empties the committed sinks and exits 0

- Class: engine
- Status: mitigated (for the card year a start over reproduces the same bytes, because the stream file is bound
  by its manifest; a start over on a shortened stream is refused)
- Claim: R2
- Found by: reconnaissance probe `e5`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n4-whole`
  prints `n4-whole raw: ok, 1 of 1 checks held, shows B-006 of BREAKS.md`
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n4-trimmed`
  prints `n4-trimmed raw: ok, 1 of 1 checks held, shows B-006 of BREAKS.md`
  What the cases do: stop a run after epoch 5 (offset 604, 222 egress records committed), delete both image
  files, run the bare engine again. `n4-whole` replays from record 0 and ends with the right output.
  `n4-trimmed` first cuts the 604 committed records off the front of the ingress as well: the run succeeds
  and the 222 committed egress records are gone. The probe: killed at record 770 (epoch 7 durable at offset
  700, 342 egress records committed).
- What happened: expected, a refusal or at least a message. Observed, exit 0 without a message: both sinks cut
  to length 0 and the stream replayed from record 0, with correct output. In the variant, exit 0 with the 342
  committed egress records gone, 132 left and a wrong state. With only the newer image deleted or damaged the
  run falls back to the older one, correctly, and reports the fallback nowhere.
- Root cause: `crates/nanocrick-core/src/savepoint.rs` (`select`) and `restore.rs` (`prepare_sinks`): no image
  means a fresh start, as `NC-CORE-STATE-030` says.
- Fix: none in the engine. In the card year `start` reads the whole ingress against the length and SHA-256 of
  its manifest before a pipeline exists (engine-design.md §5.1).
- Guard: `gym/card-year/src/run/inputs/tests.rs`:
  `a_stream_of_another_length_than_the_manifest_says_is_a_mismatch`. On real files: engine attack N4.

## B-007 A record whose CRC flag is cleared is accepted with any content

- Class: engine
- Status: mitigated (generated streams carry a CRC on every record, the stream checker reports a record without
  one, and `start` binds the stream file to its manifest; a producer that clears the flag is not stopped)
- Claim: R10
- Found by: reconnaissance probe `e4`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n9-amount`
  prints `n9-amount raw: ok, 2 of 2 checks held, shows B-007 of BREAKS.md`
  What the case does: clear bit 0 of `record_flags` and the CRC of an authorization leg, lower its amount by
  1, run. The host accepts the leg, which is the break; the operator `card.edge` then dead-letters it with
  reason 11, where a CRC failure would be reason 4. `n9-tick` does the same to a TICK whose time is moved
  back: it prints the same line under its own name, and the TICK is accepted, ignored and counted. The
  probe: the amount of a data record raised by 5,000,000.
- What happened: expected, a dead letter. Observed, the record is accepted and the run exits 0; the same change
  with the flag kept is dead-lettered with reason 4. Of the 1,024 single-bit flips of a record with a CRC,
  validation accepts one, the flag bit itself, which leaves the content unchanged. Without a CRC it accepts 828
  of 1,024 for a data record and 159 of 1,024 for a CHECKPOINT.
- Root cause: `crates/nanocrick-core/src/validate.rs` (`crc_ok`) checks only flagged records, as
  `NC-CORE-ABI-020` says.
- Fix: none in the engine. In the card year `world::generate` sets the flag and a valid CRC on every record
  (NC-GYM-CARD-WORLD-074), `world::check` reports a record without one as W2 (NC-GYM-CARD-WORLD-112), and
  `start` refuses a stream file that differs from its manifest.
- Guard: `gym/card-year/src/run/inputs/tests.rs`:
  `a_stream_of_the_right_length_with_one_changed_bit_is_a_mismatch_wherever_the_bit_is`. On real files: engine
  attack N9.

## B-008 An END_OF_STREAM in the middle ends the run with exit 0, and the rest is never read

- Class: engine
- Status: mitigated (`start` fails the run unless it stopped at the final END_OF_STREAM and the records read
  add up to the length of the stream, engine-design.md §5.5)
- Claim: R1
- Found by: reconnaissance probe `e9-eos`, seed 7, engine `58b6b62`
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n10`
  prints `n10 raw: ok, 2 of 2 checks held, shows B-008 of BREAKS.md`
  What the case does: insert an END_OF_STREAM directly after the fifth CHECKPOINT (at record 604 of 1,359),
  run; the bare engine succeeds and reads nothing after it. The probe: at record 500 of 1,002.
- What happened: expected, the whole stream is processed or the run fails. Observed, exit 0 after 501 records;
  the other 501 are never read, on a restart either. `records_in` in the engine's report is the only sign.
- Root cause: none in the code: END_OF_STREAM ends a run by design (`docs/intent/libraries/runtime/`, §4).
  Nothing compares what was read with what the file holds.
- Fix: none in the engine. In the card year: the end checks `Stop` and `RecordsRead`, and `start` refuses a
  stream that does not end in CHECKPOINT and END_OF_STREAM.
- Guard: `gym/card-year/tests/run-start.rs`:
  `an_end_of_stream_in_the_middle_leaves_records_unread_and_fails_both_checks_that_show_it`. On real files:
  engine attack N10.

## B-009 An image committed before the first TICK carries no run tag, so nothing ties it to its stream

- Class: engine
- Status: mitigated (`start` refuses such an image, `CARD-E-IMAGE-UNTAGGED`, exit 65)
- Claim: R1
- Found by: review of the guard against B-002 while the engine leaf was designed; no probe was run for it
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n12`
  prints `n12 raw: ok, 1 of 1 checks held, shows B-009 of BREAKS.md`
  What the case does: in a stream whose first CHECKPOINT stands directly before its first TICK, stop after
  that commit (offset 25) and start again; the bare engine resumes from the untagged image and runs to the
  end, on the same stream. This is engine attack N12.
- What happened: expected, a refusal, because nothing in the image says which stream it came from. Observed on the
  bare engine by attack N12: it resumes from the untagged image and runs to the end. N12 does this on the same
  stream, so its output is right; what it shows is that the engine does not object. The run tag is written into
  state at the first accepted TICK, so an image committed before that holds none. That the bare engine would resume
  from such an image on another stream whose barrier fits follows from B-002 and was not run for this case.
- Root cause: as B-002; the card year's tag lives in state, and state is empty before the first TICK.
- Fix: `start` refuses a valid image without a tag (engine-design.md §5.2).
- Guard: `gym/card-year/tests/run-start.rs`: `a_savepoint_committed_before_the_first_tick_is_refused_as_untagged`.

## B-010 After a power cut a sink's directory entry can be lost while the image survives; the restart refuses

- Class: engine
- Status: mitigated (`start` creates both sinks and syncs their directory before the first record,
  engine-design.md §5.4)
- Claim: R2
- Found by: reconnaissance probe `e9-power`, seed 7, engine `58b6b62`: a model of lost writes, not a real power
  cut
- Reproduce: no case of `card-year attack engine` shows this; a control of the suite `power` does, on a
  model of lost writes:
  `cargo run --release -p nc-gym-card --bin card-year -- attack power --scale fast`
  prints `power cut, control: names not synced: 846 cases, 564 of them with an unsynced effect at stake, 2 refused with NC-E-SINK-SHORT, 2 broke a requirement`
  What the control does: it leaves out the preparation (creating both sinks and syncing their directory),
  cuts the power after each storage call of a stream without its first CHECKPOINT, and restarts.
- What happened: expected, a restart after any cut resumes. Observed in the model (unsynced sectors, lengths
  and names lost, kept or half kept by seed, 12 cases per operation index): with the sinks beside the savepoint
  and a plain stream, 3 of 2,136 cases ended in `NC-E-SINK-SHORT`, exit 65; with the sinks in another
  directory, 1,919 of 4,884. No case gave wrong output with exit 0: every failure was a refusal.
- Root cause: `FileSink` never syncs its parent directory (`crates/nanocrick-core/src/pipeline/io.rs`); an
  `strace` of a real run shows no `fsync` on the sinks' directory. The 3 cases fit a cut between the
  savepoint's rename and its directory sync; they were not traced one by one.
- Fix: none in the engine. In the card year `create_sinks` creates both files and syncs the directory once,
  before the engine runs.
- Guard: `gym/card-year/tests/run-start.rs`: `the_directory_is_synced_exactly_once_and_after_both_sinks_exist`.
  The model of lost writes is in the repository (`gym/card-year/src/proof/power/model.rs`) and the suite `power`
  (`card-year attack power`) runs it with the preparation in place and, as a control, without it: `gym/card-year/tests/proof-sim/power.rs`,
  `attack_power_finds_nothing_at_scale_fast_and_counts_the_cuts_of_its_controls_apart`. What that suite does not
  cut is in B-041 and B-042. Not tested on a real power loss.

## B-011 Settlement panicked where the rules say a cycle close is skipped

- Class: card year
- Status: fixed
- Claim: none of R1 to R10: that the pipeline does what the rules text says, which the comparison with the
  oracle checks (proof-design.md §9)
- Found by: reading, while the requirement text was brought in line with the rulings of the test phase;
  revision `f24249b`. No stream reaches the case, so no run and no comparison with the oracle had shown it.
- Reproduce: `cargo test -p nc-gym-card --test settle a_cycle_close_after_the_last_statement_slot` at `f24249b`
  passes with the old expectation (a panic); the rules ask for the opposite.
- What happened: for an account whose `cycles_closed` already equals `C` on a day that closes its cycle, the
  rules skip the close (NC-GYM-CARD-RULES-STMT-010) and the oracle did so; the settlement handler panicked,
  because the engine leaf's requirement asked for a panic whenever the closes due would pass `C`.
- Root cause: two leaves required opposite things, and the ruling made when the handler's tests were inspected
  kept the engine leaf's wording without holding it against the rules.
- Fix: `fbe8169` (handler and tests) and `c827936` (NC-GYM-CARD-ENGINE-TICK-012 and engine-design.md §4.3): the
  close is skipped; the handler panics only for `cycles_closed` above `C`, which no rule can produce.
- Guard: `gym/card-year/tests/settle.rs`:
  `a_cycle_close_after_the_last_statement_slot_is_skipped_and_only_more_statements_than_slots_panic`.

## B-012 An image whose header says epoch 0 resumes at any record, with no barrier check

- Class: engine
- Status: mitigated (`start` refuses a valid image with epoch 0, `CARD-E-IMAGE-FOREIGN`, exit 65,
  NC-GYM-CARD-ENGINE-RUN-155)
- Claim: R2, and the tie of a resume to its stream (B-002)
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`; the engine's code read by the
  coordinator afterwards
- Reproduce:
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n13-epoch`
  prints `n13-epoch raw: ok, 1 of 1 checks held, shows B-012 of BREAKS.md`
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n13-moved`
  prints `n13-moved raw: ok, 1 of 1 checks held, shows B-012 of BREAKS.md`
  What the cases do (engine attack N13): stop a run of 1,358 records after epoch 6 (offset 803), delete the
  older image, set `epoch_id` of the other to 0 and recompute the header CRC, with the state untouched, run
  the bare engine again. `n13-epoch` changes nothing else: the engine resumes at record 803 and ends with the
  right output. `n13-moved` also sets `ingress_record_offset` to 814, directly after the next approved
  request: the engine resumes there and succeeds, and that approval is not in egress, which holds 418 of the 419
  approvals. The inspector's test
  `insp_epoch_zero_header_moved_offset` (kept outside the repository): the same on `start` before its guard,
  with the offset at any of the 13 records whose time the header names.
- What happened: expected, a refusal as for any image that does not belong to this run. Observed, `start`
  returned a passing verdict at all 13 offsets, at 11 of them with output other than the reference; with the
  epoch left at 1 the same forgery is refused with `NC-E-INPUT-MISMATCH` at the 12 wrong offsets. The outcome
  also said `resumed: false` for a restored image.
- Root cause: `check_ingress` (`crates/nanocrick-core/src/restore.rs`) verifies that the record before the
  cursor is the CHECKPOINT of the image's epoch only when `epoch_id > 0`, and does not require offset 0 for
  epoch 0. No run of the engine writes an image with epoch 0 and a later offset. The card year's `judge`
  compared the barrier's time only. The engine's host rejects a CHECKPOINT whose `sequence_id` is not above
  the last committed epoch (`validate.rs`), which is why no run writes one.
- Fix: none in the engine tonight; engine-design.md §8 asks the engine to refuse epoch 0 with a later offset.
  In the card year `b98cb7b`: `judge` calls a valid image with epoch 0 foreign.
- Guard: `gym/card-year/tests/run-start.rs`: `an_image_whose_epoch_is_zero_is_refused_as_foreign_at_every_offset`.

## B-013 A program that exchanges the stream or the images while `start` checks them gets past the checks

- Class: card year
- Status: open (not defended; the start checks hold for a run directory that no other program changes
  while `start` holds its lock)
- Claim: none of R1 to R10; the chain of start checks of engine-design.md §5.2
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`
- Reproduce: not yet a repository command. The inspector's tests `insp_stream_exchanged_between_the_hash_and_the_run`
  and `insp_images_exchanged_between_the_check_and_the_restore` (kept outside the repository). Slow image
  files (two FIFOs) hold `start` between its checks while another program renames a different stream over
  `ingress.bin`, or copies the images and sinks of another run with the same slot count and barrier times
  into the directory.
- What happened: expected, a refusal. Observed, a passing verdict with every expected value given: in the
  first case the egress of the other stream under this manifest's tag; in the second a resume from the other
  run's image and an egress mixed from two streams.
- Root cause: `ingress.bin` is opened by path three times (for the hash, for the image check, by the engine's
  `FileSource`), and the images are read by path once by the checks and again by the engine at the restore.
  Nothing ties the bytes that were checked to the bytes that are run.
- Fix: none. The limit is stated in engine-design.md §5.4, "What the start checks hold for". Closing it needs
  the engine to take open files instead of paths, or a storage layer of the card year's own under the engine.
- Guard: none.

## B-014 The lock is taken on one directory and the run happens in another when a link is turned in between

- Class: card year
- Status: fixed (`start` resolves the run directory once, before the lock, NC-GYM-CARD-ENGINE-RUN-154)
- Claim: R1, in part (two processes cannot run one directory at once, B-001)
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`
- Reproduce: not yet a repository command. The inspector's test `insp_directory_link_turned_during_the_start`
  (kept outside the repository): the run directory is given as a symbolic link, which another program points
  at a second directory, locked the whole time by another holder, while `start` is between its checks.
- What happened: expected, the run stays in the directory it locked. Observed, `start` passed and had written
  `sp.a` in the second directory while that one was locked.
- Root cause: `start` reached every file through the path it was given, resolving it anew each time.
- Fix: `b98cb7b` for `start`; `3e12d23` for `card-year run`, which resolves the path once before it takes
  `command.lock` (NC-GYM-CARD-PROOF-740).
- Guard: `gym/card-year/tests/run-start.rs`:
  `a_link_turned_during_the_start_checks_does_not_lead_the_run_into_another_directory`,
  `a_link_turned_after_the_start_checks_does_not_lead_the_run_into_another_directory`; both failed before the fix.

## B-015 Removing the file `lock` while a run holds it gives the lock a second time

- Class: card year
- Status: fixed (`lock_dir` also locks the directory itself, NC-GYM-CARD-ENGINE-RUN-150 and RUN-151)
- Claim: R1, in part (two processes cannot run one directory at once, B-001)
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`
- Reproduce: not yet a repository command. The inspector's test `insp_lock_file_removed_while_held` (kept
  outside the repository): hold a `DirLock`, remove `<run directory>/lock`, call `lock_dir` again.
- What happened: expected, `CARD-E-LOCKED`. Observed, the second lock was granted, after which B-001 is open
  again. No code of the card year removes the file; a person clearing a directory does.
- Root cause: the lock is an advisory lock on the file `lock`, as NC-GYM-CARD-ENGINE-RUN-102 prescribes; a new
  file of that name is another file, with no lock on it.
- Fix: `b98cb7b`: an exclusive lock on the directory itself beside the one on the file. Tried on ext4 only; a
  file system that cannot lock a directory now refuses every start with `NC-E-IO`.
- Guard: `gym/card-year/tests/run-start.rs`: `a_directory_stays_locked_when_the_file_lock_is_removed_or_replaced`,
  `a_lock_held_by_another_process_outlasts_the_file_lock`; both failed before the fix.

## B-016 A test of `command.lock` failed once: the lock outlived the handle that was dropped

- Class: harness
- Status: fixed (the cause is shown by a program outside the repository; no test holds the race itself)
- Claim: none
- Found by: `cargo test -p nc-gym-card`, test `compare_is_refused_while_another_command_works_on_the_directory`
  of `gym/card-year/tests/proof-compare.rs`, revision `a8c676a`
- Reproduce: no command: the failure needs a moment that cannot be chosen. A stress program (not in the repository) took
  the lock again after the holder had let it go, while other threads were starting processes. The lock was still held
  59 of 20,000 times when the holder had only closed its handle, and 0 times when it had unlocked first.
- What happened: the test holds `command.lock`, sees `compare` refused with exit 75, drops its handle and expects
  the next `compare` to exit 0. Once, that second `compare` did not. It then passed 25 repeats, and no run directory
  was kept. Later the same happened in a second test,
  `a_suite_whose_lock_is_held_is_not_run_and_its_scratch_directory_is_left_alone` of
  `gym/card-year/tests/proof-core/checks.rs`: once in four full runs, and in 2 runs of `proof-core` by an inspector
  under load, exit 2 ("is locked") where 0 is required.
- Root cause: a lock lasts as long as any copy of its handle. A child process that another test of the same binary is
  starting holds a copy until it runs its own program, and the tests closed their handle without unlocking. The card
  year's own locks unlock before they close (`gym/card-year/src/run/lock.rs`), for this reason.
- Fix: `c7a86f3`: the test of `compare` unlocks before it drops the handle. `33c5e86`: the helpers in
  `gym/card-year/tests/proof-core/support.rs` do the same. `34f97e9`: so does the look at the lock in the tests of
  `measure`.
- Guard: none for the race. The two tests that failed run on the changed helpers:
  `compare_is_refused_while_another_command_works_on_the_directory` and
  `a_suite_whose_lock_is_held_is_not_run_and_its_scratch_directory_is_left_alone`.

## B-017 The wall clock of the test machine steps backwards, and cargo then runs stale binaries

- Class: harness
- Status: mitigated (the mutants suite and `rerun.sh` build in a directory they empty first, B-096 and B-097; the
  published durations are taken from the raw monotonic clock. A plain `cargo test` after a step of the clock can still
  run an older build)
- Claim: every claim that rests on a test run
- Found by: the evidence lane, revision `607cb86`: one false failure and one false pass of its own tests
- Reproduce: on this WSL2 machine under load: sample the wall clock against the monotonic clock for 15 seconds.
  One run showed 3 backward steps, the largest of 36 seconds; the kernel log held 844 lines about it.
- What happened: expected, a test run uses the code as it is. Observed, a source file edited shortly after a
  build can carry an older time than the build's output, cargo takes the output for fresh, and the tests run
  against the previous code. `time` also printed a negative duration for a kill run. A later measurement compared the
  guest's clocks with the clock of the Windows host for 274 seconds, at a load of 60 to 94. Per second of the host,
  `CLOCK_MONOTONIC_RAW` advanced 1.00002 s, `CLOCK_MONOTONIC` and `CLOCK_BOOTTIME` 1.0998 s, and the wall clock
  1.0013 s, with a step back about every 40 seconds; it stood about 36 seconds behind the host. So whatever is timed by
  `Instant`, by a sleep or by a time limit reads 10 % long, or ends 10 % early, on this machine at such a load.
- Root cause: WSL2 corrects the guest's clock by stepping it; cargo decides by file times what to rebuild.
- Fix: none possible in the repository for the clock. A verification is safe when it starts without a target directory.
  Removing `target/*/.fingerprint/nc-gym-card-*` before each run, as the verifications of that night did, makes cargo
  build the two crates again up to release 1.99 and removes nothing from 1.100 on, without a word. `card-year measure`
  reads `CLOCK_MONOTONIC_RAW`, and since `2722427` it prints the seconds on both monotonic clocks and their ratio
  (NC-GYM-CARD-PROOF-755). The same fault in `rerun.sh` is B-051, in a test of the revision B-062.
- Guard: none for the clock itself. For the two clocks in the results, in `gym/card-year/src/proof/measure/tests.rs`:
  `the_seconds_on_both_clocks_and_their_ratio_stand_below_the_clock_for_the_whole_measurement`.

## B-018 The scan that forbids allocation in an operator does not see a call with explicit type arguments

- Class: harness
- Status: mitigated (the scan still misses the call; the allocation it hides is caught by counting. A read of the
  environment that does not allocate stays unseen)
- Claim: none of R1 to R10; NC-GYM-CARD-ENGINE-OPS-031 (no operator allocates per record)
- Found by: zero-context inspection of the operators, revision `980cbd5`, with a planted defect
- Reproduce: no command: shown by a plant. Put `let _ = std::env::var_os::<&str>("HOME");` at the top of
  `CardEdge::apply` and run `cargo test --release -p nc-gym-card --test ops`: 92 of 92 passed. The inspector's test
  `chain_equals_model_and_allocates_nothing` (kept outside the repository) failed on the same change.
- What happened: expected, the scan names the unknown call. Observed, it passes, so an operator could allocate, or
  read the environment, for every record unseen.
- Root cause: `called()` in `gym/card-year/tests/ops/declarations.rs` takes the word directly before `(`. In
  `f::<T>(` that is `>`, which gives an empty name, and empty names are dropped.
- Fix: none in the scan. `ffd7c8b` counts allocations instead (`proof-design.md` §11.4): a test binary with a counting
  global allocator runs seven streams in one stage and in three, with verification on and off, and finds 0 allocations
  in every call of the operators and of the settlement handler. The defect of this entry, planted, fails all 28 cases.
- Guard: `gym/card-year/tests/alloc.rs`:
  `no_operator_and_no_tick_of_the_handler_allocates_in_any_case_from_the_first_call_on`; in a release build
  `scale_release_no_operator_and_no_tick_of_the_handler_allocates_in_any_case`.

## B-019 The oracle refuses a table for being too large and names the wrong parameters

- Class: oracle
- Status: open (a wrong message; the refusal is right)
- Claim: none
- Found by: zero-context inspection of the oracle, revision `980cbd5`
- Reproduce: no command: shown by the inspector with `A = 1,000,000` and `N = 4,280`, which is accepted at
  `DAYS = 366` and refused at `DAYS = 397`.
- What happened: expected, the refusal names every parameter that decides the size. Observed,
  `A and N give 4295000001 slots`, although only `DAYS` had changed.
- Root cause: `gym/card-year/oracle/src/plan.rs`: the number of statements per account comes from `DAYS`, and the
  message does not say so.
- Fix: none.
- Guard: none.

## B-020 `start` aborted on an oversized image file, and panicked on a source that claims too many records

- Class: card year
- Status: fixed
- Claim: none of R1 to R10; that `start` ends in a named error and never in an abort or a panic
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`
- Reproduce: no command: shown by the inspector's tests (kept outside the repository). First case: a sparse `sp.b`
  of 1 TiB under `ulimit -v 8000000`. Second case: a wrapped source that answers more records than it was asked for.
- What happened: expected, `NC-E-IO` and the engine's own `NC-E-INPUT-MISMATCH`. Observed, `memory allocation of
  1099511627776 bytes failed` with signal 6, and a panic, `range end index 2 out of range`. Nothing was changed on
  disk. No source of the card year behaves like the second case.
- Root cause: `run/images.rs` allocated a buffer of the length the file states; `run/start/resume.rs` indexed the
  buffer by the count the source returned.
- Fix: `b98cb7b` (NC-GYM-CARD-ENGINE-RUN-156 for the first case).
- Guard: `gym/card-year/src/run/images_tests.rs`:
  `an_image_too_large_for_the_memory_is_an_io_error_whatever_the_other_image_holds`;
  `gym/card-year/src/run/start/resume/tests.rs`: `a_count_beyond_the_buffer_comes_back_unchanged_and_without_a_panic`;
  `gym/card-year/tests/run-start.rs`:
  `a_source_that_answers_with_more_records_than_it_was_asked_for_is_the_engines_to_refuse`.

## B-021 `start` without expected values passes a run whose sinks are one file, or whose sink offset was forged

- Class: card year
- Status: open (`card-year run` always gives the expected values, and its end checks then fail; a program that calls
  `start` without them is not protected)
- Claim: none of R1 to R10
- Found by: zero-context inspection of the start-up guards, revision `980cbd5`
- Reproduce: no command: shown by the inspector's tests (kept outside the repository). (a) `dlq.bin` is a link to
  `egress.bin`. (b) `egress_record_offset` or `dlq_record_offset` in the newest image is set to 0.
- What happened: expected, a refusal. Observed, in (a) a passing verdict with both sinks written into one file; in
  (b) the committed records are cut off, and only the checks `EgressRecords` or `DeadLetters` notice, which are made
  only when the caller gives the expected counts.
- Root cause: the start checks compare neither the identity of the two sink files nor the image's sink offsets with
  anything.
- Fix: none, by decision.
- Guard: none for a caller without expected values.

## B-022 A case of an attack suite that ended with an error ended the suite without a report

- Class: harness
- Status: fixed
- Claim: every claim the attack suites are used for
- Found by: not recorded; ruled on during the night, when the suites were found to differ in it
- Reproduce: no command: held by the tests below.
- What happened: expected, a case that ends with an error is a failed case and the others are still tried. Observed,
  `attack invariants` ended with the exit code of the error, so what its other cases found was not reported, and the
  exit code did not say whether the attack had found something or the program could not run. By the code before the
  fix, `determinism` and `matrix` (when a stream could not be prepared) stopped at the error and did not try the rest.
  It could not turn a failure into a pass.
- Root cause: the suites returned the first error of a case instead of entering it in the report.
- Fix: `c4fc4bc` for `matrix`, `invariants` and `determinism` (NC-GYM-CARD-PROOF-741). The suites `oracle` and
  `engine` have lines of their own for it (PROOF-738 and PROOF-753). It did not reach `external` and `mutants`: B-057.
- Guard: `gym/card-year/tests/proof-check.rs`:
  `a_case_of_the_suite_invariants_that_ends_with_an_error_fails_and_the_others_run`; `gym/card-year/tests/proof-matrix.rs`:
  `a_case_of_determinism_that_ends_with_an_error_fails_and_the_others_run`,
  `a_stream_of_the_matrix_that_ends_with_an_error_fails_its_cases_and_the_others_are_tried`.

## B-023 The test binary `proof-matrix` once gave no result within 595 seconds

- Class: harness
- Status: not reproduced (seen once under load; alone it passed 9 of 9 times, in about 2 seconds each)
- Claim: none
- Found by: the barrier lane's run of `cargo test -p nc-gym-card`, before its merge at `cdd96b4`
- Reproduce: seen once under load, not reproduced.
- What happened: expected, the whole package finishes. Observed, `proof-matrix` had printed no result when the
  lane's limit of 595 seconds for the whole command ran out; the binaries before it had reported about 195 seconds
  together. Later full runs of the package finished.
- Root cause: not known. A hang that depends on timing is possible; so is a starved machine.
- Fix: none.
- Guard: none.

## B-024 A test of stalled sinks failed in 3 of 5 full runs

- Class: harness
- Status: fixed
- Claim: none; the test holds the stall injector of `attack sim`
- Found by: the simulator lane's own runs of the package, before its commit `4c3d947`
- Reproduce: seen in 3 of 5 full runs and in none of 6 runs of the test alone; no command.
- What happened: `a_stall_holds_the_sink_while_the_source_of_a_multi_stage_run_goes_on_and_that_of_one_stage_cannot`
  requires that the source hands out records while a sink stands still. In the failing runs it handed out none.
- Root cause: by the lane's account: the barriers of the stream `short` are close together, so the source often
  already waits at one when the stall begins. The test chose a bad stream; the engine did nothing wrong.
- Fix: `4c3d947`: the test stalls `dense-hostile`, the stream the suite itself uses. The assertion is unchanged. The
  lane counted 5 of 5 passes afterwards.
- Guard: `gym/card-year/tests/proof-sim.rs`:
  `a_stall_holds_the_sink_while_the_source_of_a_multi_stage_run_goes_on_and_that_of_one_stage_cannot`.
- Still open: in the suite, on the inspected revision `84745a5`, 34 of 54 stalls of one run saw no record handed
  out. The suite asks only that a stall of at least 64 records occurs once per sink.

## B-025 `run --check-invariants` counted epochs as checked while it had skipped invariants

- Class: harness
- Status: fixed
- Claim: the sentence "the invariants hold at every commit"
- Found by: zero-context inspection of the judges, revision `e6aaa82`
- Reproduce: at `e6aaa82`:
  `cargo run --release -p nc-gym-card --bin card-year -- run --fixture hostile-short --dir whs --check-invariants`
  printed `checked    8 of 8 epochs` and nothing about skips;
  `cargo run --release -p nc-gym-card --bin card-year -- check whs`
  on the same run names `recon_breaks`, `ticks_ignored` and `approval_flags` as skipped.
- What happened: expected, the output names every invariant that was not evaluated. Observed, it did not, so an epoch
  counted as checked although some invariants had not been looked at. Even in a sound run of a well-formed stream V18
  cannot be evaluated at the first barrier, which has no earlier image.
- Root cause: `gym/card-year/src/proof/probe.rs` kept only the violations of a check and dropped the lists of
  evaluated and skipped invariants.
- Fix: `fc5a524`: a line `skipped` directly after `checked` names each invariant evaluated at fewer epochs, with the
  number (NC-GYM-CARD-PROOF-702).
- Guard: `gym/card-year/tests/proof-kill.rs`:
  `a_checked_run_names_every_invariant_it_evaluated_at_fewer_epochs_than_it_checked_and_a_kill_run_over_all_its_lives`.
- Still open: nothing. A run of January and one of the whole year with the flag have since been made on a program with
  this fix. They printed `checked    32 of 32 epochs` with `skipped    V18 (evaluated at 31)`, and
  `checked    367 of 367 epochs` with `skipped    V18 (evaluated at 366), V23 (evaluated at 366)`.

## B-026 The first commit after a restart was not compared with the image the run resumed from

- Class: harness
- Status: fixed
- Claim: R2, as far as the invariants are its evidence (V18: a statement that was cut never changes)
- Found by: zero-context inspection of the judges, revision `e6aaa82`, with a planted wrong statement
- Reproduce: no command: shown by the inspector's script `v18.py`, which is no longer on disk. It stopped a life at
  epoch 5, marked a statement as cut in that image, sealed the image again and resumed with
  `run --check-invariants --keep-images all`.
- What happened: expected, a violation of V18 at epoch 6. Observed, no violation reported (exit 2, only because 4 of
  9 epochs were checked); `card-year check` on the kept images of epochs 6 and 5 reported 7 violations, all V18.
  The step across a restart, the one the resilience claim is about, was the one not judged.
- Root cause: the probe took the earlier image from its own memory only, and a new process has none.
- Fix: `fc5a524`: the first check of a process takes the latest earlier image from the directory (reworded
  NC-GYM-CARD-PROOF-185).
- Guard: `gym/card-year/tests/proof-kill.rs`:
  `the_first_commit_of_a_life_is_judged_against_the_image_the_life_resumed_from`,
  `an_epoch_checked_at_a_restore_is_judged_against_the_latest_earlier_image_kept_when_the_other_savepoint_file_is_gone`.

## B-027 `check DIR` and `report DIR` silently used the older savepoint when the newer one was damaged

- Class: harness
- Status: fixed
- Claim: every sentence that rests on `card-year check` of a finished run
- Found by: zero-context inspection of the judges, revision `e6aaa82`, with nine kinds of damage planted
- Reproduce: no command: shown by the inspector's script `inval.py`, which is no longer on disk: in a finished run
  without `images/`, empty, cut or lengthen the newer savepoint file, or damage its header CRC, root, a leaf or a slot.
- What happened: expected, the damage is named and the check does not pass. Observed, in all nine cases `check`
  printed `epoch 8` and `violations 0` and exited 0, although `epochs.tsv` records epoch 9; `report summary` printed
  the figures of epoch 8 and named no epoch.
- Root cause: `gym/card-year/src/proof/image.rs` passed over an invalid file without telling its caller.
- Fix: `c771553` for `check` (NC-GYM-CARD-PROOF-720 to 722) and `609551c` for `report` (PROOF-742 to 746). Both name
  each damaged file, and exit 1 when the image judged is older than the last epoch recorded. A file torn by a commit
  that was never recorded, which is what a kill leaves, is named and is no failure.
- Guard: `gym/card-year/tests/proof-check.rs`:
  `a_damaged_newest_savepoint_of_a_finished_run_is_named_and_the_older_one_is_no_pass`,
  `a_savepoint_torn_by_a_commit_that_was_never_recorded_is_named_and_changes_no_exit_code`;
  `gym/card-year/tests/proof-core/pipeline.rs`:
  `a_report_of_an_older_epoch_than_the_last_committed_names_both_and_fails`.

## B-028 An image that names no barrier of its stream lost three invariants and still passed `check`

- Class: harness
- Status: fixed
- Claim: every sentence that rests on `card-year check` of a finished run
- Found by: zero-context inspection of the judges, revision `e6aaa82`, with a planted wrong amount
- Reproduce: no command: shown by the inspector's script `inval.py`, which is no longer on disk: raise
  `open_to_buy` of one account by one cent, add 1 to `ingress_record_offset`, seal the image again.
- What happened: expected, exit 1, as for the wrong amount alone (V14). Observed, exit 0 with the remark that nothing
  says whether the barrier is clean: V14 to V16 were skipped. An epoch id of 2^64-1 passed as well.
- Root cause: `gym/card-year/src/proof/check_cmd.rs` treated a cursor on no barrier as a reason to skip.
- Fix: `c771553` (NC-GYM-CARD-PROOF-723): in a run directory this is a failed check.
- Guard: `gym/card-year/tests/proof-check.rs`:
  `an_image_whose_cursor_or_epoch_names_no_barrier_fails_in_its_directory_and_not_alone`. An image given alone with
  `--manifest` has no stream beside it, and there it is not checked.

## B-029 `compare --epochs all` made every image again when one was missing, and kept them all

- Class: harness
- Status: fixed
- Claim: none; the cost of the comparison with the oracle
- Found by: zero-context inspection of the judges, revision `e6aaa82`
- Reproduce: at `e6aaa82`, `card-year compare DIR --epochs all` on a run of January that lacks one image.
- What happened: expected, the one missing image is made again. Observed, all 32 were: 551 MB in `compare.tmp/`,
  and the command took longer. For the year the same would be 367 images of 132 MB, about 48 GB inside the run
  directory; that figure is calculated, the year was not run this way. A `compare` that was killed also left
  `compare.tmp/` behind, and `run --fresh` did not remove it.
- Root cause: `gym/card-year/src/proof/compare_cmd.rs` asked the second run for every requested epoch and kept each
  image as a file.
- Fix: `0a9f919`: only missing images are taken, each handed over in memory, with at most two on disk; a leftover
  directory is removed at the next start (NC-GYM-CARD-PROOF-730, 731, 733, 734). `609551c`: `--fresh` removes it
  (PROOF-747).
- Guard: `gym/card-year/tests/proof-compare.rs`:
  `the_scratch_directory_never_holds_more_bytes_of_images_than_two_have`,
  `only_the_epochs_without_an_image_are_taken_from_the_second_run`,
  `the_scratch_directory_a_killed_comparison_left_is_removed_also_when_none_is_needed`;
  `gym/card-year/tests/proof-core/pipeline.rs`:
  `a_fresh_run_removes_the_scratch_directory_of_a_comparison_that_was_killed`.

## B-030 `compare` passed a wrong image header and a lost final state, and listed an epoch it had not compared

- Class: harness
- Status: fixed
- Claim: the sentence "equal to the oracle at every barrier"
- Found by: zero-context inspection of the judges, revision `e6aaa82`, with planted changes
- Reproduce: no command: shown by the inspector's scripts `plants.py` and `inval.py`, which are no longer on disk.
- What happened: three things. (a) A kept image sealed again with other offsets and barrier time 0, and an
  `epochs.tsv` with every `header` field zeroed, both gave exit 0. (b) With no `images/` and both savepoint files torn
  or deleted, `compare` made the images again and exited 0 with `epochs compared: 9`, without a word that the run's
  own final state was gone. (c) An epoch whose image could not be read was listed under `epochs compared`; the exit
  code 1 was right. No difference in a slot or a sink passed: the inspector found none in 60 random changes and 9
  defects planted in the pipeline.
- Root cause: `compare` read the slots and the root of an image but not its header, and treated an unusable savepoint
  file like one that was not kept.
- Fix: `0a9f919` (NC-GYM-CARD-PROOF-735, 736 and 739 for the header, 732 for the final state, 737 for the list).
- Guard: `gym/card-year/tests/proof-compare.rs`:
  `a_header_changed_in_a_resealed_image_or_in_epochs_tsv_is_reported_by_epoch_and_field`,
  `a_run_whose_final_state_is_lost_does_not_pass_although_every_image_can_be_made_again`;
  `gym/card-year/src/proof/compare/tests.rs`:
  `an_epoch_whose_image_could_not_be_read_is_not_listed_as_compared`.

## B-031 A kill plan could end the harness in a panic, or ask for four billion processes

- Class: harness
- Status: fixed
- Claim: none; only a plan or a number typed by hand reaches it, no seeded run at the default number of kills does
- Found by: zero-context inspection of the kill harness, revision `d6fd380` (the tail); the number of kills and the
  topology in the fix round after it
- Reproduce: at `d6fd380`:
  `card-year run --kill-at 'finish@3/b1/r1/v0+18446744073709551615,0,0x0000000000000000'`
  ended with `capacity overflow`, exit 101, after the reference run.
- What happened: expected, a usage error before anything is created. Observed, the panic, and a kill directory
  without `kills.txt`. `--kills 4294967295` was accepted and would have started that many processes (not run). A
  topology the options refuse was refused only by the child process, after the reference run.
- Root cause: the grammar of plans allowed every 64-bit length, and the request was not judged as a whole before
  the work began.
- Fix: `0569902` (lines and failing tests in `9fd13d9`): a tail has at most 1,048,576 bytes, a kill run at most
  10,000 kills, `finish` stands only last, and the topology is checked with the plan; anything else is exit 64 before
  a directory exists (NC-GYM-CARD-PROOF-710, 711, 713, 714).
- Guard: `gym/card-year/tests/proof-schedule.rs`:
  `a_kill_run_that_cannot_be_asked_for_exits_64_and_leaves_nothing_behind`,
  `a_kill_run_has_at_most_10_000_kills_and_finish_only_as_its_last_plan`.

## B-032 The kill suite passed with every egress record corrupted

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack kills` is its evidence
- Found by: zero-context inspection of the kill harness, revision `d6fd380`, with a planted defect
- Reproduce: no command: shown by a plant that flips one byte of every record in the engine's `FileSink::push`.
- What happened: expected, a suite fails. Observed, `attack kills`, `attack oracle` and `attack determinism` passed
  at scale `fast`, and `run --kill-seed 7` exited 0 with another digest. `card-year compare DIR` found it (exit 1).
- Root cause: `attack kills` compares a killed run with a reference that the same program wrote, so a defect in both
  is invisible; `attack oracle` runs over sinks in memory and never meets the file sink.
- Fix: `fc5a524`: for one run over each stream the suite compares the reference with the oracle
  (NC-GYM-CARD-PROOF-700). That `attack oracle` says nothing about files is now stated in proof-design.md (`0a9f919`).
- Guard: `gym/card-year/tests/proof-kill.rs`:
  `a_binary_that_corrupts_the_sinks_of_reference_and_killed_run_alike_fails_the_suite_kills`.

## B-033 The kill suite passes with a wrong prediction for a kill at the rename that installs a savepoint

- Class: harness
- Status: open (in `attack kills`; stated in proof-design.md §5.5 since `fc5a524`; the suite `barriers` hits these
  calls)
- Claim: R2, as far as `attack kills` is its evidence
- Found by: zero-context inspection of the kill harness, revision `d6fd380`, with planted wrong predictions
- Reproduce: no command: shown by plants in the harness. The prediction made wrong for `rename`: `attack kills`
  passed at `release`. Wrong for `rename` and for every torn header in place: it passed at `fast`.
- What happened: expected, the suite demands at least one kill at each dangerous call. Observed, kills that landed on
  the `rename`: 0 at `fast`, 0 at `release`, 30 at `long`; torn headers: 0 at `fast`. Nothing said so.
- Root cause: the suite's sums count classes of kills and kinds of commit, not single calls, and a seeded schedule
  meets a given call only by chance.
- Fix: none in the suite. `attack barriers` counts through every call of the commits it attacks. A later inspection
  planted the same two wrong predictions there, and it failed: 2 cases for the `rename`, 102 for torn headers.
- Guard: `attack barriers`, for these calls.

## B-034 The kill suite repeated its draws over every stream, and did not miss a life's own record

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack kills` is its evidence
- Found by: zero-context inspection of the kill harness, revision `d6fd380`; the second part by reading only
- Reproduce: no command. The repeated draws show in the kill lists: `commit:1:7:55` is life 0 on four streams at
  scale `release`.
- What happened: (a) every stream used the seeds from 15 up, so 80 schedules were 20 sets of draws. (b) A life killed
  after its restore must have written its `life` line; when the line was missing and the life had committed nothing,
  the check of the resume offset was left out without a word. The inspector built no run that slipped through.
- Root cause: (a) one range of seeds for all streams; (b) a check made only when its input was there.
- Fix: `fc5a524`: a range of seeds for each stream (NC-GYM-CARD-PROOF-701), and a missing line fails the run
  (PROOF-703).
- Guard: `gym/card-year/src/proof/kills/tests.rs`:
  `no_two_schedules_of_a_scale_share_a_seed_so_that_no_stream_repeats_the_draws_of_another`;
  `gym/card-year/src/proof/parent/tests.rs`:
  `a_life_killed_after_its_restore_that_left_no_life_line_fails_the_run_although_it_committed_nothing`.

## B-035 Two `card-year attack` commands of one suite in one directory destroyed each other's files

- Class: harness
- Status: fixed
- Claim: none; it gave false failures, and no false pass was seen
- Found by: zero-context inspection of the kill harness, revision `d6fd380`, by reading; shown by the test of the fix,
  and again by the inspection of the fault suites at `84745a5`, which did not have the fix yet
- Reproduce: at `84745a5`, start `card-year attack barriers --scale fast` twice in one directory. No command shows it
  on a revision with the fix: the second one is refused.
- What happened: expected, the second command waits or is refused. Observed, it emptied the scratch directory under the
  first: with `barriers` the first failed 131 of 204 cases and the second passed; with `sim` and `power` one of the
  two ended with 74.
- Root cause: `attack` empties `target/tmp/attack-<suite>/` before it starts, and took no lock.
- Fix: `609551c`: an exclusive lock on `target/tmp/attack-<suite>.lock`, taken for every suite before the directory is
  emptied; a second command of the suite runs no case and exits 2 (NC-GYM-CARD-PROOF-748 and 749).
- Guard: `gym/card-year/tests/proof-core/checks.rs`:
  `a_second_attack_in_the_same_directory_leaves_the_first_to_finish`,
  `a_suite_whose_lock_is_held_is_not_run_and_its_scratch_directory_is_left_alone`.

## B-036 `mutate` hashed its base stream and then opened it again

- Class: card year
- Status: fixed
- Claim: R10, as far as mutated streams are its evidence; the tie of a stream to its manifest
- Found by: zero-context inspection of the world part, revision `84745a5`
- Reproduce: no command alone: shown with the inspector's `probe/toctou.c` (kept outside the repository), which puts
  another seed's stream in place of the base just before the second opening, under
  `card-year mutate --from w/tb --dir w/tm --mutation clear_crc_flag:1 --mutation-seed 0000000000000001`.
- What happened: expected, a refusal or a stream made from the base that was hashed. Observed, exit 0 and a manifest
  that names the hash of a base with 1,358 records over a stream of 1,208, made from the other file. It needs another
  program that changes the base during the call.
- Root cause: `gym/card-year/src/world/mutate.rs` opened the file once for its length and hash and once for its
  records. `edited.rs` had the same shape.
- Fix: `f72e913`: one reading, from which length, hash and records are all taken (NC-GYM-CARD-WORLD-320).
- Guard: `gym/card-year/tests/world-mutate.rs`:
  `a_base_stream_replaced_after_mutate_opened_it_changes_nothing_in_what_mutate_writes`,
  `an_edited_stream_replaced_after_it_was_opened_is_described_by_the_bytes_that_were_read`.

## B-037 The design promised that the stream checker finds wrong counts in a manifest, and it does not find all

- Class: card year
- Status: mitigated (a count changed after the manifest was written is refused since B-083 was fixed; a wrong count
  under a recomputed `identity` still passes for `clearings_beyond_range`, which no command compares with anything)
- Claim: none of R1 to R10; the reach of `card-year check-stream`
- Found by: zero-context inspection of the world part, revision `84745a5`, with planted counts
- Reproduce: from the repository root, with a directory `D` that does not exist yet:
  `cargo run --release -p nc-gym-card --bin card-year -- generate --fixture short --dir D`, then
  `sed -i 's/^clearings_beyond_range = 60$/clearings_beyond_range = 61/' D/ingress.manifest`, then
  `sed -i '$d' D/ingress.manifest; echo "identity = $(sha256sum < D/ingress.manifest | cut -d' ' -f1)" >> D/ingress.manifest`, then
  `cargo run --release -p nc-gym-card --bin card-year -- check-stream D`, which says `well formed` and exits 0. Without the
  third command it exits 65 with `CARD-E-MANIFEST`.
  The inspector showed it on `short`, with this count and with `requests_expected_approved` lowered by 1 while
  `requests_expected_declined` was raised by 1.
- What happened: expected, by world-design.md §5.4, the checker names the wrong count. Observed, `well formed`, exit 0,
  both times. `card-year run` finds the wrong split by its number of egress records; nothing finds the other.
- Root cause: the requirement (NC-GYM-CARD-WORLD-129) was narrower than the design's sentence.
- Fix: `f72e913` corrects the design: world-design.md §7.2 lists what the checker does not verify. The checker is
  unchanged, by decision.
- Guard: none.

## B-038 A test failed because it took "no round was made" for a failed round

- Class: harness
- Status: fixed
- Claim: none; NC-GYM-CARD-PROOF-525 (a failed round of two processes is marked `not replayable`)
- Found by: the full run of the package at `84745a5`: 1,592 passed, 1 failed. The test had been ignored until then.
- Reproduce: no command is recorded; the failing test is
  `a_failed_round_of_two_processes_started_at_once_is_marked_not_replayable` of
  `gym/card-year/tests/proof-evidence/tiers.rs`.
- What happened: expected, every line about a failed round carries the mark. Observed, the test also picked up the
  lines `no round of two processes started at once was made`, which speak of rounds that never took place.
- Root cause: the test's filter looked for the words `at once` alone. The suite was right.
- Fix: `d7308ee`: the filter leaves those lines out.
- Guard: `gym/card-year/tests/proof-evidence/tiers.rs`:
  `a_failed_round_of_two_processes_started_at_once_is_marked_not_replayable`.

## B-039 `compare` did not name an uncommitted epoch once an earlier epoch differed

- Class: harness
- Status: fixed
- Claim: none; NC-GYM-CARD-PROOF-561. The command failed all the same, so nothing passed that should not have.
- Found by: the sweep for requirement lines without a test, which wrote one for this line (`e199045`)
- Reproduce: no command: shown by the test below, which was committed as ignored in `e199045`.
- What happened: expected, every requested epoch that the run never committed is named. Observed, with a difference at
  epoch 3 and epoch 7 not committed, only the difference was reported.
- Root cause: `gym/card-year/src/proof/compare.rs` skipped every barrier after the first difference, although naming
  an epoch needs only `epochs.tsv`.
- Fix: `861a389`. As before, no epoch after a difference is compared.
- Guard: `gym/card-year/src/proof/compare/tests.rs`:
  `an_epoch_that_was_not_committed_is_named_also_when_an_earlier_epoch_differs`.

## B-040 A test of the raw clock failed under load: it slept on one clock and measured on another

- Class: harness
- Status: fixed
- Claim: none; the clock is used by `card-year measure` only
- Found by: runs of the package under load by several lanes and the coordinator; one lane then passed it 200 of 200
  times alone
- Reproduce: seen under load, no command.
- What happened: `the_raw_monotonic_clock_advances_and_does_not_go_back` slept 2 ms and required at least 2 ms on the
  raw clock. Under load it sometimes measured less.
- Root cause: a sleep ends by the monotonic clock, which Linux runs up to a tenth faster than the raw one while it
  corrects the time (see B-017, where the tenth is measured), so 2 ms of sleep may be 1.8 ms on the raw clock.
- Fix: `d01c99f`: the test asks for at least 1 ms, and reads the clock 20,000 times to see that it never goes back.
- Guard: `gym/card-year/src/proof/probe/tests.rs`: `the_raw_monotonic_clock_advances_and_does_not_go_back`.

## B-041 The fault suites could not see a lost dead letter: their stream had none

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack power` and `attack barriers` are its evidence
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with planted defects
- Reproduce: no command: shown by the inspector's test `the_stream_of_power_at_fast_and_release_has_dead_letters`
  (kept outside the repository), which fails, and by two defects planted in the engine.
- What happened: expected, an engine that loses dead letters fails these suites. Observed, with an engine that never
  syncs the dead letters, `power` and `sim` passed at `fast` and `release` and `barriers` at `fast`. With a restart that
  does not cut the dead letters, `power` and `barriers` passed at `fast`; `sim` caught that one. On the unmodified
  engine no wrong restart was found.
- Root cause: at `fast` and `release` both suites run only over the stream `short`, which has 0 dead letters, so every
  check of the dead letters compares empty with empty. The requirement lines asked for no more
  (NC-GYM-CARD-PROOF-160, 161 and 342). The suite's own sweep over `hostile-short`, which has 22, finds the first
  defect at once: 514 failures in 460 cases.
- Fix: `barriers`, `f0bd9c4`: at every scale the suite also attacks an epoch of `hostile-short` that has dead letters in
  it and before it, and holds the calls of each commit against the table of proof-design.md §5.3
  (NC-GYM-CARD-PROOF-780 and 782). Planted again, a restart that does not cut the dead letters fails 72 cases, and a
  missing sync of the dead letters fails the suite by that table. `power`, `625261e`: it runs over `hostile-short` at
  every scale (PROOF-343). Planted again at `625261e`, a commit that never syncs the dead letters fails 552 of its cases
  at `fast`. This holds for a pipeline of one stage; for several stages see B-069.
- Guard: `gym/card-year/src/proof/barriers/tests.rs`:
  `at_every_scale_one_epoch_with_dead_letters_before_it_and_in_it_is_attacked`,
  `a_commit_that_leaves_out_the_sync_of_the_dlq_or_a_page_of_its_image_fails_the_suite_although_every_check_holds`;
  `gym/card-year/tests/proof-sim/power.rs`:
  `power_cuts_run_over_a_stream_without_dead_letters_and_over_one_with_some_in_the_first_commit_of_each_restarted_run`.

## B-042 The power was never cut in a run that was recovering from a power cut

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack power` is its evidence
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with a planted defect
- Reproduce: no command: shown by the inspector's test `a_power_cut_in_a_restarted_life_is_survived` (kept outside the
  repository) over an engine whose first commit after a restart does not sync the dead letters.
- What happened: expected, some suite fails. Observed, `sim`, `power` and `barriers` passed at `fast` and `release`, and
  so did all 158 tests of `nanocrick-core`. With a second power cut, 13 of 2,240 cases ended with wrong dead letters
  and no error. On the unmodified engine all 2,240 cases passed: the hole is in the suites, no such defect is known in
  the engine.
- Root cause: every cut of `power` falls in a first run from record 0, at every scale. No cut meets a restore, the
  cutting of the sinks after it, or the first commit of a restarted run.
- Fix: `625261e`: `power` also cuts runs restarted from epoch 1 and from the middle epoch, after every call up to
  the second commit, with a tail in both sinks that no epoch counts (NC-GYM-CARD-PROOF-349), and after every push to a
  sink and every cutting of one (PROOF-770). In `barriers` the planted defect is seen since `f0bd9c4`, as a call that
  is missing in the first commit after a restart; in `power` it fails 66 cases at `fast`. The later commits of a
  restarted run are B-070.
- Guard: `gym/card-year/tests/proof-sim/power.rs`:
  `a_restarted_run_is_cut_from_the_start_over_the_restore_and_the_cutting_of_both_tails_to_the_end_of_the_stream`,
  `a_stream_with_dead_letters_survives_a_power_cut_in_two_restarted_runs_with_records_of_both_sinks_at_stake`.

## B-043 A fault suite whose list of cases was cut short still passed

- Class: harness
- Status: fixed
- Claim: every claim the suites `sim`, `power` and `barriers` are used for
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with planted omissions
- Reproduce: no command: shown by plants in the suites.
- What happened: expected, a suite that leaves out part of its plan fails. Observed, as suites these passed: `sim`
  without 3 of every 5 crashes, `power` without any cut in the second half of the run, `barriers` at `fast` without
  epoch 6 or epoch 9. Tests of the plans notice these. No test noticed `sim` without the two refusals among the flips
  in a run directory (NC-GYM-CARD-PROOF-492). An inspection of the first fix found one more in `barriers`: with a
  shortened list of the lengths at which a write is torn, 297 cases ran instead of 415 and the suite passed; eleven unit
  tests failed.
- Root cause: "planned" was counted from the cases that ran, and the floors are half of the usual counts. The
  shortened list of lengths passed because the judge worked out what was due with the same function that made the
  plan.
- Fix: `barriers`, `f0bd9c4`: the suite works out the epochs, calls and restarts due a second time and fails when one is
  missing (NC-GYM-CARD-PROOF-781, 782, 783 and 787); `a1b4a2d`: the lengths too (PROOF-830). `sim` and `power`,
  `625261e`: the number of different cases must be the one that the run without faults and the scale give
  (PROOF-771, 772 and 773).
- Guard: `gym/card-year/src/proof/barriers/tests.rs`:
  `an_attack_the_scale_asks_for_and_the_plan_lost_fails_the_suite_and_so_does_a_lost_stream`,
  `the_judge_asks_for_the_cuts_of_the_lines_and_not_for_those_of_the_plan`; `gym/card-year/tests/proof-sim.rs`:
  `a_list_of_cases_that_lacks_one_crash_tear_or_flip_or_runs_one_twice_does_not_match_the_run_without_faults`,
  `a_suite_without_one_of_the_four_flips_in_a_run_directory_fails`; `gym/card-year/tests/proof-sim/power.rs`:
  `the_cuts_the_calls_fix_are_those_planned_for_the_first_run_and_both_restarted_ones_and_one_missing_is_a_gap`.
- Still open: in `sim` and `power` the number due is taken from the list of calls that the cases are made from. A
  shorter list of calls passes the suites, by an inspector's plants at `625261e`; tests notice each of them.

## B-044 A fault counted as landed when the injector had decided on it, whether or not it had an effect

- Class: harness
- Status: fixed
- Claim: every claim the suites `sim`, `power` and `barriers` are used for
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with planted injectors that do nothing
- Reproduce: no command: shown by plants in the injectors.
- What happened: expected, a fault without effect is not counted. Observed, a torn write outside the header that in
  fact writes everything counted as landed and passed `sim` (`fast`, `release`) and `barriers` (`fast`). Stalls of 1 and
  100,000 records that do not stall passed too. In `power` each of three kinds of loss could be switched off alone.
  Other tests catch the torn write and the three kinds; nothing the inspector ran catches the stalls. Injectors that do
  nothing at all for crashes, header tears, flips and whole cuts are caught.
- Root cause: the suites do not look at the file, or at what was lost, after the injection.
- Fix: `barriers`, `f0bd9c4`: the file is read after each killed write, and a write that is not torn there has not
  landed (NC-GYM-CARD-PROOF-784 and 786); the planted torn write that writes everything now fails 45 cases. `sim` and
  `power`, `625261e`: a tear counts by what the file holds, a stall by whether the source went on during it, a
  power cut by what it left (PROOF-774 to 777). Where such a count can still be met without an effect is B-071.
- Guard: `gym/card-year/src/proof/barriers/tests.rs`:
  `a_torn_write_is_judged_by_the_bytes_in_the_file_and_not_by_what_the_probe_says`,
  `a_torn_write_whose_file_nobody_read_and_a_write_no_tear_of_which_shows_fail_the_suite`;
  `gym/card-year/tests/proof-sim.rs`: `a_write_that_was_made_whole_or_not_at_all_is_not_torn`,
  `each_sink_needs_a_stall_of_64_records_and_each_of_its_lengths_one_that_let_the_source_go_on_in_a_multi_stage_partition`;
  `gym/card-year/tests/proof-sim/power.rs`:
  `a_cut_that_was_to_keep_nothing_and_kept_something_or_the_reverse_has_not_landed`.

## B-045 `attack power` could end in a panic instead of a report

- Class: harness
- Status: fixed
- Claim: none; the command does not pass, so no verdict is wrong
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with a planted defect
- Reproduce: no command: shown over an engine that skips the sync of the directory (`sync_dir`).
- What happened: expected, exit 1 and the failing case (NC-GYM-CARD-PROOF-415 and 416). Observed, exit 101 and no report.
- Root cause: `offset_of` in `gym/card-year/src/proof/sim/runner.rs` indexes the list of epochs with a number that a
  broken engine can push past its end.
- Fix: `625261e`: a position past the end of the list has no offset, which the judge takes for a failed check, and a
  case of `sim` or `power` that panics is a failed case.
- Guard: `gym/card-year/tests/proof-sim.rs`:
  `a_case_that_panics_or_ends_with_an_error_is_a_failed_case_with_its_reason_and_its_command`.

## B-046 `attack barriers` prints the number of its checks as a number of cases

- Class: harness
- Status: fixed
- Claim: none; the check is stricter than its requirement, only the text is wrong
- Found by: zero-context inspection of the fault suites, revision `84745a5`
- Reproduce: at `84745a5`,
  `cargo run --release -p nc-gym-card --bin card-year -- attack barriers --scale fast`
  prints `kill landed: evaluated in 659 cases, floor 659` for a run of 331 cases.
- What happened: expected, a number of cases not above the cases run. Observed, the number of kills.
- Root cause: `gym/card-year/src/proof/barriers.rs` counts one evaluation for each kill, and a case can hold two.
- Fix: `f0bd9c4`: the report counts the cases in which a check was made (NC-GYM-CARD-PROOF-140 and 458).
- Guard: `gym/card-year/src/proof/barriers/tests.rs`:
  `the_report_counts_planned_and_landed_kills_and_the_cases_in_which_each_check_was_made`.

## B-047 Any tick handler makes the next commit rewrite the whole table, and no engine test pins that rule

- Class: engine
- Status: open (a cost and a gap in the tests; no wrong result)
- Claim: none that is false
- Found by: the settlement inspection at `980cbd5` and the measuring trial (the cost); a throwaway change of the engine
  on the branch `cc/spike-tick-dirty`, never merged (the times and the gap)
- Reproduce: no command. The spike replaced the marking of the whole table by the marking of the pages a handler
  changed, and `cargo test -p nanocrick-core` and `cargo test -p nanocrick-dst` passed without a change to any test.
- What happened: `NC-CORE-RT-027` requires the engine to mark the whole table dirty after each call of a tick handler,
  also when the handler wrote nothing. In the card year a TICK stands before every CHECKPOINT, so each of the year's 367
  commits writes and hashes all 132 MB. In the spike's two pairs of runs, on a busy machine, commits took less time
  with the change, but the whole run showed no gain above the noise, because the settlement handler took most of the
  time. All digests were equal, with and without the change. The handler has since been changed to visit only the
  approvals that its windows and legs name (`722b0b4`); the marking of the whole table is as it was.
- What the tests do hold: that what a handler wrote is in the next commit (the test
  `handler_writes_reach_in_place_commits_and_survive_a_restore` in `crates/nanocrick-core/tests/tick_handler.rs`). What
  no test holds is that the whole table is marked, so the engine can depart from the requirement's wording unnoticed.
- Root cause: `crates/nanocrick-core/src/pipeline/exec.rs` calls `mark_all_dirty()` after the handler, because a
  handler's writes bypass the bitmaps of the stages. This is as designed.
- Fix: none in the engine tonight; engine-design.md §8 of the card year, request 3, asks for marking by page.
- Guard: none.

## B-048 `compare` removed a directory before it refused the run directory

- Class: harness
- Status: fixed
- Claim: none; the rule that a refused command changes nothing (NC-GYM-CARD-PROOF-666)
- Found by: zero-context inspection of the commands for payments, revision `adcf4b2`
- Reproduce: at `adcf4b2`: `card-year run --fixture short --dir x`, set `rules_version = 3` in `x/ingress.manifest`,
  make a file `x/compare.tmp/f`, then `card-year compare x`. It exits 65 with `CARD-E-MANIFEST` and
  `rules_version is 3`, and `x/compare.tmp` is gone.
- What happened: expected, a refusal that leaves every file. Observed, the scratch directory that a killed `compare`
  leaves was removed first. It holds nothing that cannot be made again.
- Root cause: `gym/card-year/src/proof/compare_cmd.rs` removed the directory before it checked its inputs.
- Fix: `5ef3058`: the directory is removed after the checks.
- Guard: `gym/card-year/tests/proof-core/versions.rs`:
  `every_command_refuses_a_run_directory_of_an_unknown_rules_version`.

## B-049 `run --check-invariants` panicked on an earlier image of another run

- Class: harness
- Status: fixed
- Claim: none; no verdict was given
- Found by: zero-context inspection of the checker, revision `adcf4b2`, which suspected it; shown by the checker's
  author
- Reproduce: no command: shown by the test below, on a run directory as a kill leaves it, with a smaller image of
  another run in `images/` and no valid earlier savepoint.
- What happened: expected, a refusal. Observed, the first check of the resumed run took the image from `images/` as the
  state before its own and read past its end, which is a panic.
- Root cause: `latest_before` in `gym/card-year/src/proof/probe.rs` did not ask whether the image belongs to this run.
- Fix: `9f5c7d0`: an earlier image with another slot count, profile or run tag is refused with `CARD-E-IMAGE-FOREIGN`,
  exit 65, and no invariant is evaluated against it (NC-GYM-CARD-PROOF-754).
- Guard: `gym/card-year/tests/proof-check.rs`:
  `run_with_check_invariants_refuses_an_earlier_image_of_another_run_and_judges_nothing_by_it`.

## B-050 `report` and `check` refused a manifest file without a code name

- Class: harness
- Status: fixed
- Claim: none; the refusal itself was right (NC-GYM-CARD-PROOF-666)
- Found by: zero-context inspection of the commands for payments, revision `adcf4b2`
- Reproduce: at `adcf4b2`: take the manifest of a stream of rules version 2, set its `rules_version` to 0, 3 or
  4294967295, and run `card-year check IMAGE --manifest FILE` or a `card-year report` with it. The exit code is 65, no
  code name is printed, and the message speaks of `payer_classes`.
- What happened: expected, `CARD-E-MANIFEST` and the unknown version. Observed, a message about a payment line, which
  sends the reader to the wrong place.
- Root cause: the manifest reader takes the payment lines for lines that do not belong there before anything looks at
  the version, and with `--manifest` its error was passed on as it was.
- Fix: `5ef3058` for `--manifest FILE`, `3561ba6` for the manifest of a run directory: the message names the version,
  whatever line the reader stopped at.
- Guard: `gym/card-year/tests/proof-core/versions.rs`:
  `report_and_check_name_the_unknown_version_of_a_manifest_file_that_has_the_lines_of_version_2`,
  `every_command_names_the_unknown_version_of_a_run_directory_whose_manifest_has_the_lines_of_version_2`.

## B-051 `rerun.sh` could measure an engine built from older sources than the revision it printed

- Class: harness
- Status: fixed
- Claim: every number in `RESULTS.md`, as far as it names the revision it belongs to
- Found by: zero-context inspection of `measure`, revision `1d54da5`, with a planted defect
- Reproduce: at `1d54da5`, after a finished release build: append `compile_error!("THE ENGINE SOURCE CHANGED");` to
  `crates/nanocrick-core/src/lib.rs`, date the file 10 hours back, and run the two lines of the script,
  `rm -rf target/*/.fingerprint/nc-gym-card-*` and `cargo build --release -p nc-gym-card`. The build finishes with
  exit 0. With a current date on the same file it stops at the error.
- What happened: expected, a script that says it always builds from the sources of the revision does so. Observed, the
  engine was taken from the older build. No measurement is known to have been taken this way.
- Root cause: the clock fault of B-017: a source file can carry an older time than the build's output. The script
  removed what cargo knows of the card year's two crates, and not of the engine's.
- Fix: `0efa075` removed every fingerprint of the release profile, which works up to cargo 1.99 and not from 1.100 on
  (B-097). Since `1a8b22c` the script builds in a directory of its own that it removes whole first
  (NC-GYM-CARD-PROOF-674).
- Guard: `gym/card-year/tests/proof-evidence/evidence.rs`:
  `rerun_sh_builds_in_release_mode_and_writes_the_measurements_of_results_md`,
  `rerun_sh_measures_the_engine_as_it_is_when_every_file_time_calls_the_old_build_current`.

## B-052 The revision in a result was the working tree's and not that of the program measured

- Class: harness
- Status: fixed
- Claim: every number in `RESULTS.md`, as far as it names the revision it belongs to
- Found by: zero-context inspection of `measure`, revision `1d54da5`
- Reproduce: no command: shown by a test program of the inspector (kept outside the repository). Built once, it printed
  `3a430d49cfd9+` as the revision and, after `git commit --allow-empty` and no new build, `e056720ce4d4+`.
- What happened: expected, the revision the program was built from. Observed, the one the working tree had when the
  program asked, also after a commit made while it waited for its lock.
- Root cause: `gym/card-year/src/proof/measure/platform.rs` asked `git` at run time, and nothing tied the answer to
  the program.
- Fix: `0efa075`: `rerun.sh` has the revision compiled into the program, and `measure` prints that one. When the program
  carries none, or the working tree is at another commit, the line says so (NC-GYM-CARD-PROOF-398).
- Guard: `gym/card-year/src/proof/measure/tests.rs`:
  `the_revision_is_that_of_the_program_and_a_working_tree_at_another_commit_is_named_beside_it`,
  `a_text_compiled_in_as_the_revision_is_believed_only_in_the_form_of_one`.

## B-053 No test noticed a measurement by the wrong clock

- Class: harness
- Status: fixed
- Claim: the durations in `RESULTS.md`, as far as they are said to be by the raw clock
- Found by: zero-context inspection of `measure`, revision `1d54da5`, with a planted defect
- Reproduce: no command: shown by a plant. One of the measurements was timed by a second call in
  `gym/card-year/src/proof/probe.rs` that reads the adjusted clock; all 82 tests of the modules for measuring and
  scanning passed.
- What happened: expected, a test fails. Observed, none did. The code did read the raw clock; with the other one a
  duration may be a tenth too long (B-017).
- Root cause: the test asked only that the name of the right function occurs somewhere in the source.
- Fix: `6a4ffd6`: a test counts the places at which the program asks the kernel for a clock and reads the adjusted one.
- Guard: `gym/card-year/src/proof/measure/tests.rs`:
  `the_kernel_is_asked_for_a_clock_at_one_place_and_the_adjusted_one_is_read_at_one`.

## B-054 `attack matrix` could pass having run one topology in every cell

- Class: harness
- Status: fixed
- Claim: the sentence "the output is the same in every topology", as far as `attack matrix` is its evidence
- Found by: zero-context inspection of the matrix, revision `1d54da5`, with planted defects
- Reproduce: no command: shown by plants. With a run in memory that ignores partition, batch, ring and verification,
  `cargo test -p nc-gym-card --test proof-matrix` passed 47 of 47. With a `card-year run` that checks these flags and
  then runs the default topology, `proof-matrix`, `proof-core`, `proof-kill` and `run-start` passed 47, 120, 9 and 86
  tests.
- What happened: expected, something notices that the cells are all the same run. Observed, nothing did. By reading,
  the code did pass the topology on, so no wrong result is known. A third plant, a run of several stages that reports
  another table at the first barrier, passed too: the cells compared the outputs and the last table only.
- Root cause: a cell returned hashes and nothing about how it ran, and no test followed a valid topology from the
  command line, or from a cell, to the engine.
- Fix: `263b739`: a run states the topology it ran with, every cell requires its own, with a floor, and the cells
  compare every barrier (NC-GYM-CARD-PROOF-165, 166 and 173; RULES-INV-027).
- Guard: `gym/card-year/tests/proof-matrix.rs`:
  `a_cell_fails_for_another_output_another_barrier_or_any_other_topology_than_its_own`,
  `a_run_in_memory_witnesses_the_topology_it_was_asked_for`.

## B-055 `attack SUITE --case ID --record` entered one case as a pass of the whole suite

- Class: harness
- Status: fixed
- Claim: the rows of "Attack runs" in `RESULTS.md`
- Found by: zero-context inspection of the matrix, revision `1d54da5`
- Reproduce: at `1d54da5`, `card-year attack matrix --scale fast --case dense:2,1/b1/r1/v1 --record` exits 0 and writes
  ``| 2026-12-24 | 3c00c68dd6a6+ | release | `card-year attack matrix --scale fast` | - | - | 1 | 1 | 0 | pass |``.
- What happened: expected, a row stands for the command that ran. Observed, the row names the whole suite, and only its
  counts of 1 hint at the single case, for which no floor applies.
- Root cause: the writer of the row did not look at whether a single case had been asked for.
- Fix: `f3c556c`: `--record` together with `--case` is refused with exit 64 before anything runs
  (NC-GYM-CARD-PROOF-820).
- Guard: `gym/card-year/tests/proof-core/args.rs`: `an_attack_on_one_case_is_not_recorded`.

## B-056 `attack matrix --write-golden` could leave half of the golden files rewritten

- Class: harness
- Status: fixed
- Claim: none; the golden files are under version control, so the damage would be seen there
- Found by: zero-context inspection of the matrix, revision `1d54da5`
- Reproduce: no command: shown by the inspector's test
  `a_write_that_fails_halfway_leaves_every_golden_as_it_was_and_exits_1` (kept outside the repository), in which the
  third file of `hostile` cannot be written. It printed `exit 74, golden is the old one: false`.
- What happened: expected, exit 1 and unchanged files (NC-GYM-CARD-PROOF-480). Observed, exit 74 and a mixture of old
  and new files.
- Root cause: the ten files were written one after another in place.
- Fix: `263b739`: the files are written beside the old ones and renamed when all are there, and a failure leaves
  every old one.
- Guard: `gym/card-year/tests/proof-matrix.rs`:
  `goldens_that_cannot_all_be_written_leave_every_old_one_and_the_command_exits_1`.

## B-057 An error in one case ended `attack external` and `attack mutants` without a report

- Class: harness
- Status: fixed
- Claim: every claim that `attack external` is used for
- Found by: zero-context inspection of the engine attacks and the mutants, revision `1d54da5`
- Reproduce: no command: shown by two tests of the inspector (kept outside the repository). In
  `h_an_error_in_one_run_must_not_end_the_suite` a malformed `epochs.tsv` ended the suite after 1 of 4 runs, with
  exit 65; in `g_an_error_on_one_mutant_must_not_end_the_suite` the suite ended after 2 of 28 mutants, with exit 74.
- What happened: expected, a failed case and the others still tried (NC-GYM-CARD-PROOF-741). Observed, no counts and no
  failed case, although an unreadable file after a kill is what a kill suite is there to find. It could not turn a
  failure into a pass.
- Root cause: that of B-022, in the two suites which its fix did not reach.
- Fix: `81a374b` for `external`: the run fails with the error as its reason and keeps what it had counted, and the
  others are made. `eb35bb1` for `mutants`: such a mutant counts as broken and the next one is tried.
- Guard: `gym/card-year/tests/proof-evidence/external.rs`:
  `a_run_that_an_error_ended_is_a_failed_case_whose_directory_is_kept_and_the_other_runs_are_made`,
  `a_run_whose_evidence_cannot_be_read_after_its_third_kill_fails_with_the_error_and_the_three_kills`; for `mutants`
  `gym/card-year/tests/proof-evidence/mutants.rs`:
  `an_error_or_a_panic_on_one_mutant_makes_it_broken_and_the_next_one_is_tried`.

## B-058 The verdict that `attack mutants` used was not the one its tests held

- Class: harness
- Status: fixed
- Claim: the sentence "no mutant survives"
- Found by: zero-context inspection of the engine attacks and the mutants, revision `1d54da5`, with planted defects
- Reproduce: no command: shown by plants in `mutants_of` (`gym/card-year/src/proof/mutants.rs`). With "a broken mutant
  counts as killed", 85 tests of `proof-evidence` passed and none failed, and the command printed
  `M-ONE broken: its fragment occurs 0 times`, then `suite mutants, scale release: passed`, with exit 0.
- What happened: expected, a test fails. Observed, none did, nor for a mutant killed by another test than its own
  counted as killed, nor for an ignored result of the test that must stay silent. The unchanged program gave the right
  verdict, exit 1.
- Root cause: the verdict was written twice. The tests held a function that the command never called.
- Fix: `eb35bb1`: the command is tested with a broken mutant, one killed elsewhere and one that is not silent.
- Guard: `gym/card-year/tests/proof-evidence/mutants.rs`:
  `attack_mutants_fails_on_a_broken_a_killed_elsewhere_and_a_not_silent_mutant`.

## B-059 Two defects in how `attack external` reads a killed process passed every test

- Class: harness
- Status: fixed
- Claim: every claim that `attack external` is used for
- Found by: zero-context inspection of the engine attacks and the mutants, revision `1d54da5`, with planted defects
- Reproduce: no command: shown by plants in `gym/card-year/src/proof/external.rs`. With damaged images reported as no
  image, and with the exit code of the last life ignored, 85 tests of `proof-evidence` passed.
- What happened: expected, a test of the fast tier fails. Observed, none did. The code was right.
- Root cause: the part that starts and reads real processes was reached only by a test that the fast tier leaves out.
- Fix: `81a374b`: a test for each of the two.
- Guard: `gym/card-year/tests/proof-evidence/external.rs`: `two_damaged_images_on_disk_are_told_from_no_image`,
  `a_last_life_that_exits_1_did_not_finish_whatever_digest_is_on_disk`.

## B-060 This file could name a case that does not exist, and nothing noticed

- Class: harness
- Status: fixed
- Claim: the reproductions in this file
- Found by: zero-context inspection of the engine attacks and the mutants, revision `1d54da5`
- Reproduce: no command: shown on an edited copy of this file. With the case of B-002 replaced by one that does not
  exist, and the entry in its quoted output by one that does not exist either, the checks of this file reported
  nothing.
- What happened: expected, a check fails. Observed, none did; all the cases named here did exist. Four entries, B-006 to
  B-009, were not tied to the case that shows them, so a repaired engine would not have marked them as out of date. The
  reader of "Surviving mutants" also could not read the ids in bold that this file uses.
- Root cause: the checks compared the numbers, fields and attack names, and not the commands.
- Fix: `81a374b`: every case that a reproduction names must exist and show the entry it stands in, and the four entries
  are tied (NC-GYM-CARD-PROOF-825 to 827). `eb35bb1`: the ids in bold are read.
- Guard: `gym/card-year/tests/proof-attacks.rs`:
  `every_case_and_every_entry_that_breaks_md_cites_exists_and_the_case_shows_the_entry_it_stands_in`; for the ids in
  bold `gym/card-year/tests/proof-evidence/evidence.rs`:
  `a_mutant_in_bold_is_a_listed_survivor_unless_its_item_says_that_it_was_killed`.

## B-061 A panic in one case ended the whole `attack` without a report

- Class: harness
- Status: mitigated (a panic outside the cases of a suite, such as one while `matrix` prepares a stream, still ends the
  command with exit 101)
- Claim: none; the command does not pass, so no verdict is wrong
- Found by: zero-context inspection of the matrix, revision `1d54da5`, with a planted panic
- Reproduce: no command: shown by a plant. With one cell that panics, `card-year attack matrix determinism` exited
  101, printed no report and did not run `determinism`.
- What happened: expected, a failed case with the others reported (proof-design.md §1.3). Observed, one bad case hid all
  the others.
- Root cause: `gym/card-year/src/proof/pool.rs` resumed the panic of a case on the caller.
- Fix: `f3c556c` and `aeebdc7` for `oracle` and `invariants` (NC-GYM-CARD-PROOF-821), `a6f6ca8` for `matrix`,
  `determinism`, `engine` and `kills`, `86ede47` for `barriers` and `external`: the case fails with the panic's message
  and the others run. `sim` and `power` do the same since `625261e` (B-045).
- Guard: `gym/card-year/tests/proof-core/files.rs`:
  `a_case_that_panics_is_an_error_with_its_message_and_the_other_cases_keep_their_results`;
  `gym/card-year/src/proof/compare/tests.rs`:
  `a_case_that_panics_is_a_failed_case_with_the_message_and_the_others_are_reported`.

## B-062 A test of the revision fails now and then, because `git status` misses a change

- Class: harness
- Status: mitigated (the test no longer meets it; `revision` itself can still miss such a change, as proof-design.md
  §13.2 says)
- Claim: the mark `+` for a changed working tree in `RESULTS.md`
- Found by: zero-context inspection of the engine attacks and the mutants, revision `1d54da5`: 1 failure in 150 runs
  of the test alone, and 1 in a full run
- Reproduce: no command that fails each time: repeat the test
  `a_revision_is_twelve_digits_with_a_plus_for_a_changed_tree` of `gym/card-year/tests/proof-evidence/evidence.rs`. It
  failed with left `a216e19dc894`, right `a216e19dc894+`.
- What happened: the test changes a file from `1` to `2` and expects the revision to end in `+`. Sometimes `git status`
  reported no change. A result could in the same rare case name a clean revision for a changed tree.
- Root cause: not proven. The likely one: `git` compares size and file times first; the size is the same, and on a
  clock that steps back (B-017) the times can look unchanged.
- Fix: `eb35bb1`: the edit in the test changes the size of the file.
- Guard: none for the case of equal size.

## B-063 A file sink whose `sync` does nothing passes the kill suites and every engine test

- Class: engine
- Status: mitigated (a test of the card year sees the system calls; no test of `nanocrick-core` does; no such defect
  is known in the engine)
- Claim: R2, as far as a loss of power is meant; none that is false
- Found by: zero-context inspection of the second version of `attack barriers`, revision `f0bd9c4`, with planted defects
- Reproduce: no command: shown by plants in the engine. With `FileSink::sync` doing nothing,
  `card-year attack barriers --scale fast` passed 415 of 415 cases and every test of `nanocrick-core` passed. With the
  syncs of `FsStorage` switched off as well, `attack barriers` passed the same 415.
- What happened: expected, some test or suite fails. Observed, none did. `card-year attack power` cannot see it
  either: it puts files of its own model in the place of both adapters.
- Root cause: a kill cannot lose what the kernel holds, synced or not. The suites note that the engine called `sync`,
  and not what the file adapter behind the call does.
- Fix: none in the engine; its own tests still do not see a sync that a file sink leaves out. In the card year `a1b4a2d`
  states what kills cannot show (proof-design.md §5.6 and §13.2), and `d4777d0` adds a test binary that defines
  `fdatasync` and `fsync` itself, notes the file of each call and makes the real one. Over two lives of `hostile-short`
  it requires the whole sequence: the directory, then for each epoch egress, dead letters and image, and the directory
  again after a creation (NC-GYM-CARD-PROOF-831 to 833). With the planted sink that test fails.
- Guard: `gym/card-year/tests/sync-calls.rs`:
  `every_commit_syncs_both_sinks_and_then_its_image_and_the_directory_when_it_gains_a_name`.

## B-064 The debug check of the settlement index looked at the list and not at the visits

- Class: card year
- Status: fixed
- Claim: none that was false; NC-GYM-CARD-ENGINE-SETTLE-076 (a debug build notices an approval that is due and missed)
- Found by: zero-context inspection of the settlement index, revision `722b0b4`, with a planted defect
- Reproduce: no command: shown by a plant. The last approval of each block is listed and not visited. An approval that
  was due was missed at 02:00 and at 03:00 without a panic, and the panic came at 04:00.
- What happened: expected, a panic at the step that misses one. Observed, two steps later, so a miss in the last steps
  of a run would have passed the check. Three tests catch this plant, and the comparison with the oracle would see the
  result. The handler itself missed nothing: the inspector found no state in which an approval is due and not visited.
  With the check compiled in, runs of the whole year at both rules versions showed no difference at any of the 8,785
  TICKs.
- Root cause: the check compared the approvals that are due with the list handed to the step, before the step decides
  which of the list it visits.
- Fix: `95b65ef`: at the end of a step no approval may be left due, but for a posted clearing of 0 cents.
- Guard: `gym/card-year/src/settle/tests.rs`: `a_clearing_that_no_visit_posted_panics_with_its_slot_and_the_tick`,
  `a_record_that_no_visit_confirmed_panics_although_it_has_no_clearing`.

## B-065 The kill aimed at an uncredited payment landed after the payment was credited in memory

- Class: harness
- Status: fixed
- Claim: none that was false; NC-GYM-CARD-PROOF-725 (a kill right after the commit of an image that holds an
  uncredited payment)
- Found by: zero-context inspection of the attack suites of rules version 2, revision `686d8e6`
- Reproduce: at `686d8e6`, `card-year attack kills --scale fast --case P2-uncredited`: the evidence of the first life
  says `phase after` and `call on_tick`, in 3 of 3 runs.
- What happened: expected, the kill comes before the next record. Observed, it came when the next TICK had returned,
  so the life had credited the payment in memory. Nothing of that was on disk, and the restart did begin from the
  uncredited image, so the case tested what it was made for.
- Root cause: with the default batch the records behind the CHECKPOINT had been pulled already, and the first call
  after the commit was the settlement step.
- Fix: `2e7ded1`: the plan pulls one record at a time, and the case fails unless the kill landed on the pull that
  follows the commit.
- Guard: `gym/card-year/src/proof/kills/tests.rs`:
  `a_kill_is_right_after_the_commit_only_when_it_landed_on_the_next_pull_and_not_at_the_settlement_step`.

## B-066 Two rules of `attack kills` could be dropped and nothing noticed

- Class: harness
- Status: fixed
- Claim: none that was false; NC-GYM-CARD-PROOF-664 (the case over the year runs alone) and 143 (the floors)
- Found by: zero-context inspection of the attack suites of rules version 2, revision `686d8e6`: the first by a plant,
  the second by reading
- Reproduce: no command: shown by a plant. With the case over the year run beside the others, all 62 unit tests
  passed, and no suite that the inspector could run holds that case.
- What happened: expected, a test fails when the case over the year shares the machine, and floors of half of what is
  evaluated. Observed, no test did, and the floors were those of rules version 1 alone: at `fast` 72 of 161, so
  version 1 could lose more than half of its checks unseen.
- Root cause: the function that runs a case alone was tested, its use was not. The cases of version 2 add to the same
  sums, and the floors had not been measured again.
- Fix: `2e7ded1`: the test runs the suite's own loop, and the floors count both rules versions. Those for `long` are
  computed, not measured.
- Guard: `gym/card-year/src/proof/kills/tests.rs`:
  `a_case_over_year_runs_when_every_other_has_ended_and_beside_none_and_the_others_run_side_by_side`;
  `gym/card-year/tests/proof-kill.rs`:
  `the_suite_kills_passes_at_scale_fast_with_every_class_commit_kind_and_survivor_0_reached`.

## B-067 Cases of `attack oracle` passed without having compared a table, or without having resumed

- Class: harness
- Status: fixed
- Claim: none that was false; NC-GYM-CARD-PROOF-611 and 616
- Found by: zero-context inspection of the attack suites of rules version 2, revision `686d8e6`, with planted defects
- Reproduce: no command: shown by plants. With every table left out, the cases `golden-versions`, `P0-versions` and
  `P1-and-P2` passed. With `--fresh` on the second run of the case that stops and resumes, P2 passed.
- What happened: expected, a case that compared less than it claims fails. Observed, the three had compared the sinks
  and no slot, and the last one had started over. In a whole run the other payment cases fail when tables are missing.
- Root cause: an image that cannot be read was left out without a word, these cases did not look at the comparison
  with the oracle, and nothing asked at which record the second run began.
- Fix: `837ef44`: an unreadable image is an error of the case, the comparison is judged, and the second run must begin
  at the offset of the stopped one.
- Guard: `gym/card-year/src/proof/compare/payments/tests.rs`:
  `a_case_of_two_runs_fails_when_tables_are_missing_from_both_or_a_run_disagrees_with_the_oracle`;
  `gym/card-year/tests/proof-compare.rs`: `an_image_that_is_missing_or_cannot_be_read_is_an_error_of_the_case`,
  `a_second_run_that_starts_over_is_an_error_of_the_stopped_case`.

## B-068 A test of the engine's crash harness failed once under load

- Class: harness
- Status: not reproduced (seen once, at a load of 77 to 130)
- Claim: none of the card year
- Found by: a rehearsal of the final gate, test `a_crash_run_past_the_time_limit_fails_with_a_timeout_reason` of
  `conformance/runner/tests/crash.rs`
- Reproduce: seen once under load, no command.
- What happened: the test gives every run a limit of 1 second and expects a report of 29 checks that each ran into it.
  Observed, the command ended with exit 1 and the single line `FAIL: timeout after 1 s`. The other 6 tests of the binary
  passed.
- Root cause: not proven. The likely one, by reading: something the command runs before its checks took longer than
  the limit, which this machine's clock also ends a tenth early (B-017).
- Fix: none.
- Guard: none.

## B-069 `attack power` cuts the power only in a pipeline of one stage

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack power` is its evidence for more than one stage
- Found by: zero-context inspection of the second version of `attack sim` and `attack power`, revision `625261e`, with
  planted defects
- Reproduce: no command: shown by a plant in the engine that leaves out the sync of the dead letters when the pipeline
  has more than one stage. `card-year attack power` and `card-year attack sim` passed at `fast` and at `release`.
- What happened: expected, `power` fails. Observed, it passed, and with the sync of egress left out in the same way it
  passed at `fast` too, where `sim` failed 2 cases. One test of `nanocrick-core` catches the first plant. The
  unmodified engine was then cut in the partition `2,1`: all 4,161 cases passed, so no such defect is known.
- Root cause: every run whose power is cut uses the first partition of the list, `3`, which is one stage. Other
  partitions occur only in the restart after a cut and in the run that prepares a restarted one.
- Fix: `34d6661`: the run whose power is cut after its call number `k` is made in the partition with number `k mod 4`
  of `3`, `2,1`, `1,1,1` and `1,2`, and the suite fails when an uncut run makes other calls in one of the four than in
  another (NC-GYM-CARD-PROOF-845 and 846). At `fast` the two plants now fail 1,080 and 2,088 cases.
- Guard: `gym/card-year/tests/proof-sim/power.rs`:
  `short_survives_a_power_cut_after_every_call_whatever_is_kept_of_the_unsynced_effects`,
  `a_run_that_makes_other_calls_in_one_of_the_four_partitions_is_a_gap`.

## B-070 `attack power` cuts no commit of a restarted run after the first

- Class: harness
- Status: fixed
- Claim: R2, as far as `attack power` is its evidence
- Found by: zero-context inspection of the second version of `attack sim` and `attack power`, revision `625261e`, with
  planted defects
- Reproduce: no command: shown by a plant in the engine that leaves out the sync of the dead letters in every commit
  of a restarted run but the first. `card-year attack power` and `card-year attack sim` passed at `fast` and at
  `release`.
- What happened: expected, some suite or test fails. Observed, both suites, all 112 tests of `proof-sim` that ran and
  all tests of `nanocrick-core` passed. The unmodified engine was then cut to the end of its restarted runs: all 5,701
  cases passed, so no such defect is known.
- Root cause: NC-GYM-CARD-PROOF-349 asks for cuts up to the second commit of a restarted run, on the assumption that
  such a run then does what a first run does.
- Fix: `a5811f5`: a restarted run is cut after every call to the end of its stream (NC-GYM-CARD-PROOF-349), and
  `daecc2c`: the suite fails when the calls of an uncut run lack a complete commit for an epoch or the sweep lacks a
  restarted run (PROOF-849). At `fast` the plant now fails 461 cases.
- Guard: `gym/card-year/tests/proof-sim/power.rs`:
  `a_restarted_run_is_cut_from_the_start_over_the_restore_and_the_cutting_of_both_tails_to_the_end_of_the_stream`,
  `calls_that_lack_a_commit_a_restarted_run_or_the_syncs_at_the_end_are_a_gap`.

## B-071 Three counts of `attack sim` and `attack power` could be met by a fault without effect

- Class: harness
- Status: fixed
- Claim: every claim the suites `sim` and `power` are used for
- Found by: zero-context inspection of the second version of `attack sim` and `attack power`, revision `625261e`, with
  planted defects
- Reproduce: no command: shown by plants in the suites. With a model that makes every record of the dead letters
  durable at once, `power` passed. With flipped images that are not written back to the run directory, for the flips
  of the older and of the newer image, `sim` passed and printed `1 planned, 1 landed` for both. All 112 tests of
  `proof-sim` that ran passed each time.
- What happened: expected, a suite whose fault did nothing fails (B-044). Observed, these passed. The first plant also
  hid an engine that never syncs the dead letters. Of the 156 torn writes of `sim` at `fast`, 91 left a file that is
  equal to the whole write or to the file before it, and counted as landed; the other 65 were real tears. The
  unmodified model does lose records.
- Root cause: a sink counts as having lost content also when a cut only undid the cutting of its tail; a flip counts
  as landed before anything is written to the directory; a tear counts when the bytes match, also where old and new
  bytes are equal.
- Fix: `16c15ee`: a sink has lost content only when a record that a `push` of the cut run wrote is missing
  (NC-GYM-CARD-PROOF-776); with the model that makes every dead letter durable the count is 0 and the suite fails.
  `55ffe70`: a flip counts from the image file as read back from the directory, which the engine's validation has to
  reject (PROOF-773); the plant fails 2 cases. `716324e`: a tear counts only in a file that differs from the whole
  write and from the file before it; one without a trace is judged and counted apart, and the suite fails when fewer
  than an eighth of the torn writes or a third of the torn headers show (PROOF-774, 847 and 848). Two limits stay, and
  `proof-design.md` §13.2 states them: a model of power loss that is too kind in one respect passes the suite and is
  caught only by the model's own tests, and a stall counts by what it reports about itself.
- Guard: `gym/card-year/tests/proof-sim.rs`: `a_flip_in_a_run_directory_has_landed_only_if_the_files_there_are_damaged`,
  `a_tear_shows_only_in_a_file_that_is_neither_the_whole_one_nor_the_one_before`,
  `a_tear_without_a_trace_is_judged_and_counted_apart_and_still_fills_the_plan`,
  `a_suite_fails_when_fewer_than_an_eighth_of_the_torn_writes_or_a_third_of_the_torn_headers_show`;
  `gym/card-year/tests/proof-sim/power.rs`: `a_sink_has_lost_a_record_only_if_one_that_a_push_wrote_is_missing`.

## B-072 A kill or a failed sync just before the end of a commit, then a loss of power in the next run, leaves no valid savepoint

- Class: engine
- Status: open (two of its three ways are repaired in the engine; the third, a failed directory sync, is the accepted limit
  of the decision `docs/intent/core/state/decisions/first-commit-after-restore.md`)
- Claim: R2, as far as a loss of power is meant; every claim about `kill -9` alone holds
- Found by: two readers of the engine independently, revision `96926b4`; the third case by the inspector of
  `attack errors` and by the proposal for the engine, independently
- Reproduce: on files in memory that forget at a power cut what was not synced; no machine lost its power
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:failed-directory-sync`
  prints `hostile-short:unsynced-image:failed-directory-sync: shows the accepted limit of B-072 of BREAKS.md`. The directory
  sync of the second creation, that of the second epoch, fails and the run ends with `NC-E-IO`, exit 74. A second run on
  storage that works resumes from the second epoch, and the power is cut after each of its calls.
  The two repaired ways reproduce at `0a9ee75`, where each command prints `shows B-072 of BREAKS.md`; with the repair each
  prints `survives: the engine closes this way into B-072 of BREAKS.md`:
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:failed-sync`
  (the closing `sync_data` of the first commit in place, that of the third epoch, fails) and
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:unsynced-image:kill`
  (a kill after the header write of that commit in place of the failed sync)
- What happened: expected, a committed epoch survives every cut. Observed, `NC-E-SAVEPOINT-INVALID`: neither image is valid,
  and every record since the beginning has to be replayed. In the two repaired ways this followed a
  power cut during the first commit of the second run. After a failed directory sync it follows a cut during the third
  commit of the second run, between its first `sync_data` and its closing one, and in the same way a cut during every second
  commit after that, for as long as the run lasts. The case sees it for the third and the fifth of six commits. One run by hand
  over a stream of 32 epochs, 30 commits cut after each of 524 calls, saw it for every second one up to the twenty-ninth;
  beyond that it follows from the root cause. The loss can outlive the run: when the run ends on the image without a name,
  after an even number of commits or none, the next run loses in the same way, with no new failure. Seen by hand, not by the
  case, across up to four such runs in a row; after an odd number of commits the next run lost nothing at any cut. A run killed
  between those two syncs leaves no valid image on the disk, and a cut loses both until the next run's first commit has
  completed. Before the repair a cut during the first commit led to it too
- Root cause: a restart validates the newest image from the page cache and trusts it, whether or not it ever reached the
  disk. The first commit after it overwrote the older image in place, the only one known to be on the disk. When the
  closing sync had failed, a later sync did not help: the kernel counts the pages of a failed `fsync` as clean.
  What remains: the name of an image whose directory sync failed. The first commit replaces the older image and is safe;
  the second writes in place into the file whose name is not on the disk; the third overwrites the only image that has a
  name there. A later commit writes in place and gives no file a name, so the fifth does as the third did, and so on.
  The name comes back only when a commit replaces that file: the first commit of a next run that restores the other image.
  The engine assumes, of the file systems that `state-design.md` §5.1 names, that a later directory sync brings
  the name to the disk; the files of this suite do not grant that (proof-design.md §6.6)
- Fix: `27c2523` in the engine: an image of unknown content is replaced through a temporary file and a rename and never
  overwritten in place (`state-design.md` §5 step 2 and §5.1). None for a directory sync that no later one covers
- Guard: `crates/nanocrick-core/tests/power_cut.rs`:
  `a_power_cut_after_one_interruption_and_a_restart_leaves_the_last_completed_commit`,
  `a_power_cut_after_two_interruptions_leaves_the_last_completed_commit`;
  `crates/nanocrick-core/tests/commit_form.rs`: `a_target_of_unknown_content_is_replaced_and_a_known_one_written_in_place`;
  `gym/card-year/tests/proof-errors/unsynced.rs`:
  `two_ways_leave_an_image_at_every_cut_and_a_failed_directory_sync_loses_both_at_every_second_commit_from_the_third`. It
  cuts the whole second run, over one stream, and also holds the third way, six commits, as it is there: it turns red when a cut
  of that run loses both images beyond the ones named above, and when one of those no longer does

## B-073 A kill run repeated after its parent was killed failed on the life the first one left behind

- Class: harness
- Status: fixed
- Claim: R1; proof design §2.1, that a parent that was itself killed leaves nothing to clean up
- Found by: red team rt04-signals, rt06-extkill and rt14-concurrent, by hand; reproduced as R1 of `redteam-verify.sh`
- Reproduce: `card-year run --fixture short --dir D --kill-seed 7`, end it with `kill -9` or Ctrl-C while a life runs, and
  start the same command again at once
- What happened: expected, exit 0 with the digest `f689d401...`, or a refusal with 75. Observed, exit 1 or 74 in 5 of 6
  tries, with messages that blame the engine, such as `the survivor must be epoch 0, found 9`. No wrong digest came with
  exit 0.
- Root cause: each life has a process group of its own and did not notice that its parent was gone. The second parent
  removed the kill directory without asking whether a process works in it and made it again; the life reaches its files
  by path and wrote into the new one. Its locks were on the removed files. `attack` emptied its scratch directory in the
  same way.
- Fix: `dc5459d`. A life inherits the open, locked file `life.lock` and holds it from its first moment to its end. A kill run
  takes every `life.lock`, `lock` and `command.lock` below the old directory before it removes it, waits up to 60 seconds,
  and then refuses with `CARD-E-LOCKED` (75). A life ends itself with `SIGKILL` when the pipe on its standard input
  closes, which is when its parent is gone. Every other process of a suite inherits one lock file of the suite, for which
  the next command of that suite waits (NC-GYM-CARD-PROOF-106, 965 to 969, 975, 979). `72373da`: a lock counts only when the
  locked file is still the one at its path, since the lock on a file that was removed and made again keeps nobody out.
- Guard: `a_kill_run_whose_parent_was_killed_waits_for_the_life_left_over_and_then_gives_the_right_digest` in
  `gym/card-year/tests/proof-kill.rs`; `every_lock_file_at_any_depth_is_waited_for_and_then_held` in
  `gym/card-year/src/proof/rundir/process/tests.rs`;
  `a_process_that_outlives_a_killed_attack_keeps_the_next_one_out_until_it_is_gone` in
  `gym/card-year/tests/proof-core/checks.rs`; all seen to fail before the fix, at `2d67537`.
  `a_lock_file_that_was_made_again_during_the_wait_is_waited_for_as_well` in the same `tests.rs`, seen to fail at `0908867`.
  `a_life_that_was_asked_to_watch_its_input_runs_while_it_is_open_and_dies_by_sigkill_once_it_is_closed` in
  `gym/card-year/tests/proof-kill.rs`, seen to fail with the watching thread taken out.

## B-074 A run whose files something else changes while it is alive prints a digest and exits 0

- Class: harness
- Status: mitigated (fixed for a changed length of a sink and for a changed ingress, manifest, directory or export; open for
  changed bytes that keep the length of a sink, which nothing finds)
- Claim: a digest that `card-year run` prints with exit 0 is that of the stream in its directory (NC-GYM-CARD-PROOF-988,
  NC-GYM-CARD-PROOF-989, NC-GYM-CARD-PROOF-992 to NC-GYM-CARD-PROOF-994; NC-GYM-CARD-ENGINE-RUN-165 to
  NC-GYM-CARD-ENGINE-RUN-172, NC-GYM-CARD-ENGINE-RUN-174 to NC-GYM-CARD-ENGINE-RUN-176).
- Found by: the red team, 24 December.
- Reproduce: append ten bytes to `egress.bin` while `card-year run` is stopped by `SIGSTOP`, then let it go on
  (`redteam-verify.sh`, R31).
- What happened: the run went on, printed a wrong digest and exited 0. A second run accepted the directory as well.
  The comparison at the end of a run did not close this: a run that was killed after two more commits never reached it,
  its images counted the ten bytes, and the next plain run printed a wrong digest and exited 0 (inspection of the fix).
- Root cause: the end checks counted whole records, so a part of a record passed, and nothing looked at the ingress, the
  manifest or the directory again after the start checks. A commit counted the records the engine had pushed and never
  looked at the length of the file.
- Fix: `9ea28e7`: before it prints, `run` compares the directory, the ingress, the manifest, the exact length of both sinks and the
  state in `export.bin` with what it found and wrote. A difference ends it with 65 and no digest, and a line `changed`
  in `epochs.tsv` makes every command that reads that file refuse the directory until `run --fresh`.
  `e6ccf89`: `start` compares the length of each sink's file with the records the engine put there at every sync,
  so before every commit and at the end of the stream. A difference ends the run with `CARD-E-CHANGED` before the commit
  writes a byte, so no image counts the damage, and `run` and `life` leave the mark. Found: every other length of a
  sink, at the next commit at the latest. `98ba17e` makes the same comparison before every push (B-093). Not found: bytes of a sink changed without changing its length, a change that
  is put back, and a change made after the last comparison.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `no_image_counts_a_damaged_sink_so_a_run_killed_after_the_damage_resumes_to_the_right_digest`,
  `a_life_whose_newest_image_is_damaged_after_its_last_commit_ends_with_65`,
  `a_file_that_cannot_be_read_at_the_end_exits_74_and_leaves_no_mark`,
  `the_mark_is_written_through_no_link_and_waits_for_no_fifo`,
  `bytes_appended_to_egress_under_a_living_run_or_life_end_it_with_65`,
  `a_file_changed_after_the_digest_was_made_and_before_it_is_printed_costs_the_digest`,
  `a_comparison_made_before_the_files_are_read_would_accept_a_wrong_digest`,
  `an_export_of_another_state_than_the_last_commit_costs_the_digest`, `changed_files_win_over_a_missing_image`,
  `a_directory_put_in_the_place_of_the_runs_own_gets_no_mark`; `gym/card-year/tests/run-start.rs`:
  `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync`,
  `a_sink_of_another_length_ends_the_run_before_the_next_commit_writes_anything`,
  `a_sink_that_grows_after_the_last_commit_is_found_at_the_end_of_the_stream`,
  `every_change_that_is_still_there_is_found_and_named`,
  `the_outcome_counts_what_was_committed_before_the_resume_point_and_what_this_run_wrote`,
  `images_exchanged_after_the_start_checks_end_the_start_with_an_error_and_no_outcome`.

## B-075 `card-year export` quietly exports an older epoch when the newest image is damaged

- Class: harness
- Status: fixed
- Claim: every sentence that rests on an exported state of a finished run
- Found by: a person flipping bits, revision `96926b4`
- Reproduce: `card-year run --fixture short --dir d; card-year export d`, flip bit 0 of byte 5000 of `d/sp.a`,
  `card-year export d`
- What happened: expected, epoch 9 or a refusal. Observed, exit 0 and nothing on standard error; the line on standard output
  says epoch 8, and the correct `export.bin` of epoch 9 has been replaced
- Root cause: B-027 in a third command: it takes the newest image that is valid, not the last epoch the run recorded.
  NC-GYM-CARD-PROOF-009 permitted it. A second way: with the epoch id in the last line of `epochs.tsv` changed from 9 to 1
  and the image of epoch 9 damaged, epoch 8 passed for the last
- Fix: `aa7a6af`: `export` writes the last recorded state, or refuses with `CARD-E-NOT-LAST` (65) and leaves every file as
  it was; `--epoch ID` takes an older image by name (NC-GYM-CARD-PROOF-009, 1000 to 1005, 1016, 1021). `d795b67`: a line
  whose epoch id, offsets or root are not those of its own header is malformed for every reader (NC-GYM-CARD-PROOF-023,
  1022)
- Guard: `gym/card-year/tests/proof-core/files.rs`:
  `export_refuses_an_image_that_is_not_the_last_recorded_state_and_leaves_the_earlier_export`,
  `export_takes_the_image_of_the_greatest_line_wherever_it_stands_and_beside_an_unfinished_life_line`,
  `export_refuses_a_malformed_line_and_passes_over_none`,
  `a_line_whose_epoch_id_offsets_or_root_are_not_those_of_its_header_is_malformed`,
  `a_line_that_differs_from_the_image_in_any_one_header_byte_is_not_its_line`,
  `export_of_an_epoch_by_name_takes_that_image_whatever_is_recorded`

## B-076 `card-year export` destroys files that are not its own

- Class: harness
- Status: mitigated (fixed for every name that the search of `--out` finds; open where a mount or a link of `/proc` makes the
  text of a path lead elsewhere than the system goes, and for a run that neither path leads to, proof-design.md §13.2)
- Claim: none
- Found by: two people attacking from outside, revision `96926b4`
- Reproduce: `card-year run --fixture short --dir d`, then each of: `echo x > notes.tmp; card-year export d --out notes`
  (`notes.tmp` is gone, exit 0); `mkdir y; card-year export d --out y` (74, and `y.tmp` stays); with a second finished run
  `e`, `card-year export d --out e/egress.bin; card-year run --dir e` (exit 0 twice, a wrong digest)
  Ways that the first fix left open, each with `echo precious >` the named file first and `d` a finished run:
  - a link in a directory of the run: `mkdir cold; ln -s ../../cold/f d/images/epoch-1.img; card-year export d --out cold/f`
    (`d` run with `--keep-images 2`), and a link in a directory that a link of the run leads to;
  - a run that the path enters and leaves by `..`: with that link in a second run `e`,
    `card-year export d --out e/../cold/f`;
  - a run in the place of another run's own directory: `mkdir o; cp d/ingress.manifest o/; cp -a d o/images`, then
    `card-year export o/images --out o/images/epoch-1.img`;
  - a link of the run to a directory that holds it: `mkdir s; cp -a d s/run; mkdir -p s/run/images s/run/sub`,
    `ln -s ../../../s s/run/images/up`, then `card-year export s/run --out s/run/sub/kept`.

  Still open, exit 0 and the file replaced: with `mkdir -p cold far/deep/d far/deep/cold` and
  `ln -s ../../cold/f d/images/l`, in `unshare --user --map-root-user --mount sh`:
  `mount --bind d far/deep/d; card-year export far/deep/d --out cold/f`. Without the mount,
  `card-year export d --out cold/f` is refused. The same where `DIR` goes through `/proc`: with `mkdir -p c/run` and an
  absolute link in `d/images` to `cold/f`, in another such namespace `mount --bind d c/run; echo $$ > pid; sleep 20`, and
  outside it `card-year export "/proc/$(cat pid)/root$PWD/c/run" --out cold/f`
- What happened: expected, a refusal or an untouched file. Observed, exit 0 and the file replaced, but for the 74 above
- Root cause: the temporary file is named by adding `.tmp` to the target and is opened whether or not it exists; the target is
  not looked at before. Then: only the names at the top of a run directory were followed, and only those of `DIR`
- Fix: `aa7a6af`: a temporary file of its own, made only where nothing has the name and removed on failure; the target is
  judged before anything is written (NC-GYM-CARD-PROOF-1006 to 1008, 1010, 1023). `d795b67`, `cb1bcd8`, `417abed`,
  `6157d50`: `--out` refuses every name that `DIR`, or a run directory that the path of the file passes, reaches through
  links and directories, and ends with 74 where it cannot see one (NC-GYM-CARD-PROOF-573, 1009, 1140 to 1142)
- Guard: `gym/card-year/tests/proof-core/files.rs`:
  `export_touches_no_file_but_its_target_and_leaves_nothing_after_a_refused_one`,
  `the_temporary_file_takes_the_first_free_name_and_follows_no_link_there`,
  `an_export_that_fails_at_any_step_leaves_no_temporary_file_and_the_earlier_target`,
  `of_two_exports_to_one_file_at_once_the_last_rename_decides_and_the_file_is_whole`,
  `export_replaces_no_file_of_another_run_and_may_write_into_a_run_kept_inside_one`,
  `a_link_inside_a_directory_of_a_run_directory_protects_what_it_leads_to`,
  `export_replaces_no_name_that_a_run_reaches_through_links_and_directories_in_any_order`,
  `export_judges_a_run_for_exactly_the_paths_that_the_system_looks_a_part_up_in_it_for`,
  `export_into_dir_spares_the_run_around_it_where_dir_is_a_directory_of_that_run_by_name`,
  `export_into_dir_is_refused_where_a_link_of_dir_leads_to_a_directory_that_holds_it`,
  `export_ends_with_an_error_where_it_cannot_read_what_a_run_reaches`,
  `export_knows_a_directory_again_at_another_path`

## B-077 A refused command leaves a directory, a lock file, a stream or empty sinks behind

- Class: harness
- Status: fixed
- Claim: a refusal changes no file but a lock file, and one that follows from the command line creates nothing
  (NC-GYM-CARD-PROOF-980, NC-GYM-CARD-PROOF-981, NC-GYM-CARD-PROOF-991, NC-GYM-CARD-ENGINE-RUN-173).
- Found by: the red team, 24 December.
- Reproduce: `card-year run --fixture short --keep-images 99 --dir k`; `card-year run --world payments
  --approvals-per-account 1 --dir c`; `card-year run` on a directory with two empty images and no sinks
  (`redteam-verify.sh`, R5, R27, R12).
- What happened: the first left a whole stream, the second a directory with a lock file, the third two empty sinks.
- Root cause: the epoch ids and the size of the world were judged only by code that ran after the directory was made, and
  the restore's refusals were left to the engine, which runs after the sinks are created.
- Fix: `7e71dc5`, `9ea28e7`: `generate` and `run` ask before they make a directory whether the world can be made and has the epochs to keep.
  `start` makes the restore's refusals itself, with the engine's names and messages, before it calls a wrapper. An
  unknown epoch of a mutated fixture is still refused beside its complete stream: its ids are known only then.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_world_that_cannot_be_made_is_refused_before_a_directory_or_a_lock_file_exists`,
  `a_world_too_large_for_the_oracles_table_exits_70_before_a_directory_exists`,
  `an_epoch_to_keep_that_the_new_stream_cannot_have_is_refused_before_a_directory_exists`,
  `usage_errors_come_before_kinds_kinds_before_locks_and_locks_before_what_the_directory_holds`;
  `gym/card-year/tests/run-start.rs`:
  `what_the_restore_would_refuse_is_refused_before_a_wrapper_is_called_or_a_sink_is_created_or_cut`,
  `a_sink_that_cannot_be_written_is_refused_before_a_wrapper_is_called_and_before_a_short_one`.

## B-078 `run --fresh`, a kill run and `compare` delete files that no command made

- Class: harness
- Status: fixed
- Claim: a command removes only what this program makes (NC-GYM-CARD-PROOF-983, NC-GYM-CARD-PROOF-984,
  NC-GYM-CARD-PROOF-995 to NC-GYM-CARD-PROOF-998).
- Found by: the red team, 24 December, for `--fresh`. The same in a kill run and in `compare` was found later, by the
  inspection of the fix.
- Reproduce: `mkdir -p u/images; echo photo > u/images/holiday.jpg; card-year run --fixture short --dir u --fresh`
  (`redteam-verify.sh`, R7). Later: `kill-1-3/holiday.jpg`, then `card-year run --kill-seed 1 --kills 3`;
  `compare.tmp/holiday.jpg`, then `card-year compare`.
- What happened: exit 0, and the directory was deleted with the photo in it, each time.
- Root cause: `images/`, `compare.tmp/` and the directory of a kill run were removed whole, whatever they held.
- Fix: `9ea28e7`: `--fresh` looks at everything it would remove first. A name that no command makes, or a directory at the name of a
  file, is refused with `CARD-E-FOREIGN-FILE`, and nothing is removed. Without a manifest, anything a run could have left
  is refused with `CARD-E-STREAM-LOST`, with or without `--fresh`. `e6ccf89`: `compare` and a kill run look in the same way
  at `compare.tmp/` and `kill-<K>-<M>/` or `kill-at-<16 hex>/` before they remove them.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_fresh_run_refuses_what_no_command_of_this_program_makes_and_removes_nothing`,
  `a_kill_run_refuses_a_directory_with_something_no_kill_run_makes_and_removes_nothing`,
  `a_kill_run_removes_everything_that_an_earlier_one_can_leave_and_a_link_without_what_it_names`,
  `compare_refuses_a_scratch_directory_with_something_no_command_makes_and_removes_nothing`,
  `compare_removes_every_file_that_a_killed_comparison_can_leave`,
  `a_fresh_run_removes_every_file_that_a_killed_command_can_leave`,
  `a_comparison_killed_early_or_late_never_stands_in_the_way_of_a_fresh_run`,
  `a_fresh_run_removes_a_link_at_the_name_of_a_result_and_leaves_what_it_names`,
  `no_stream_is_made_beside_anything_a_run_left`.

## B-079 `run` hangs on a FIFO and writes through links into files that are not its own

- Class: harness
- Status: fixed
- Claim: a run opens only regular files and writes only files of its own (NC-GYM-CARD-ENGINE-RUN-157 to
  NC-GYM-CARD-ENGINE-RUN-160, NC-GYM-CARD-PROOF-982, NC-GYM-CARD-PROOF-985 to NC-GYM-CARD-PROOF-987,
  NC-GYM-CARD-PROOF-990).
- Found by: the red team, 24 December.
- Reproduce: a FIFO at `epochs.tsv`; `ln ingress.bin digest.txt`; a symbolic link at `digest.txt` to a file outside; then
  `card-year run` (`redteam-verify.sh`, R17, R25, R26).
- What happened: the first run hung, the second destroyed its own ingress and exited 0, the third overwrote the file
  outside.
- Root cause: every file was opened by its name without a look at what stood there, and `digest.txt` was written in place.
- Fix: `7e71dc5`, `9ea28e7`: before a lock is taken, every name that `run` will open is judged: a written file must be regular, no link and
  without a second name, else `CARD-E-FILE-KIND`. `digest.txt` is written beside itself and renamed. The rule holds for
  `run` and `life`; a FIFO at the name of a savepoint file or a kept image can still hold `export`, `check`, `report`
  and `compare`, and one at the name of a sink `compare` (B-103 for `epochs.tsv`). A file exchanged between the look and
  the opening is not noticed.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_file_that_run_writes_must_be_a_plain_file_or_nothing_is_touched`,
  `without_a_manifest_the_files_of_the_stream_to_be_made_are_judged_as_well`,
  `the_directory_of_the_kept_images_and_what_run_opens_in_it_are_judged_when_it_will_be_used`,
  `a_directory_at_the_name_of_a_file_is_an_io_error_before_anything_is_changed`,
  `the_digest_is_written_beside_its_file_and_then_renamed`; `gym/card-year/tests/run-start.rs`:
  `a_lock_file_that_is_no_plain_file_is_refused_and_nothing_is_created_behind_it`,
  `an_input_that_is_no_regular_file_is_refused_without_being_opened`,
  `a_file_a_run_writes_that_is_no_plain_file_is_refused_before_a_wrapper_is_called`.

## B-080 A command whose standard output could not be written exited 0 and told nobody
- Class: card year
- Status: mitigated (fixed for a standard output that is open and refuses writes; open for one that was closed)
- Claim: exit code 0 means that the command did what it was asked
- Found by: red team rt04, break 2 (R22)
- Reproduce: `card-year run --fixture short --dir D 1</dev/null; echo $?` and `card-year run --fixture short --dir D >&-; echo $?`
- What happened: expected 74, as with `/dev/full`; observed 0 with nothing on stdout or stderr. The same for every command.
- Root cause: Rust's standard output reports success when the descriptor refuses a write as not open for writing (EBADF). For a closed descriptor, Rust's runtime opens `/dev/null` for reading and writing in its place before `main`.
- Fix: before it works, every command writes zero bytes through a duplicate of standard output and ends with 74 when that is refused (`src/limits.rs`; proof design §2, *Standard output that cannot be written*). A closed standard output cannot be told from a `/dev/null` that the caller passed, as Python's `subprocess.DEVNULL` does, without code that runs before the runtime. It counts as discarded output, exit 0, and is listed as False in §13.2.
- Guard: `every_command_whose_standard_output_cannot_be_written_ends_with_74_and_touches_no_file` (`tests/limits.rs`). `a_command_whose_output_is_discarded_or_was_closed_ends_as_if_it_were_read` holds what stays.

## B-081 A run that could get no thread panicked with exit code 101
- Class: engine
- Status: mitigated
- Claim: a run that cannot go on ends with a code name and a documented exit code
- Found by: red team rt04, break 3, and rt05, break 1 (R23)
- Reproduce: `(ulimit -u 1; card-year run --fixture short --dir D); echo $?`; without other processes of the user taking part: `(export RUST_MIN_STACK=1000000000; ulimit -v 2500000; card-year run --fixture short --dir D --partition 1,1,1); echo $?`
- What happened: expected a named refusal; observed `thread 'main' panicked at .../std/src/thread/scoped.rs: failed to spawn thread`, exit 101. The next run without the limit gave the reference digest.
- Root cause: `crates/nanocrick-core/src/pipeline/exec.rs` starts its stage threads with `Scope::spawn`, which panics when the system refuses a thread (engine finding below).
- Fix: before a stream is generated, before `--fresh` removes anything and before a pipeline is built, `check_limits` starts as many threads as the run has stages, all alive at once and with the engine's stack size, and refuses with `CARD-E-THREADS`, exit 74 (engine design §5.4). A thread refused between that check and the engine's own start still panics (§13.2).
- Guard: `a_run_that_cannot_have_all_its_threads_at_once_is_refused_and_one_that_can_runs`, `a_fresh_start_whose_memory_or_threads_cannot_be_had_removes_nothing` (`tests/limits.rs`)

### Engine finding for B-081
`run_pipeline` calls `s.spawn` for each stage inside `std::thread::scope`. A refusal (EAGAIN) panics in the calling thread instead of returning an `NcError`. Any program that embeds the engine is affected. Shortest reproduction: the second command above. A remedy in the engine: `std::thread::Builder::spawn_scoped`, as `savepoint.rs` already does for its hashing threads, and an `NcError` once the stages already started have been halted.

## B-082 A run without enough memory aborted with SIGABRT
- Class: card year
- Status: mitigated
- Claim: a run that cannot go on ends with a code name and a documented exit code
- Found by: red team rt05, break 2, and rt09, break 1 (R24)
- Reproduce: `(ulimit -v 400000; card-year run --fixture short --dir D --batch 1048576); echo $?`
- What happened: expected a named refusal; observed `memory allocation of ... bytes failed`, exit 134. Nothing was lost: the next run without the limit gave the reference digest.
- Root cause: Rust aborts the process when an allocation fails, and nothing asked for the memory in a way that can be refused.
- Fix: at the same three places `check_limits` reserves a lower bound of what the run allocates with `Vec::try_reserve_exact`, gives it back, and refuses with `CARD-E-MEMORY`, exit 74, and the number of bytes. The bound is never above what a completing run allocates (held by a test over four settings). A run with more than the bound and less than its need still aborts (§13.2), also after `--fresh` has removed the old results. The first form of the check made some runs abort that had completed without it: it freed one block below 32 MiB, after which glibc keeps later large blocks on the heap (16 accounts, 4,095 approvals, one stage, `ulimit -v` 49000 and 50000: 134 instead of 0). The check reserves small blocks there, and in that world the exit codes equal those of the program without the check at every limit tried from 48000 to 53000 KiB, with one stage and with three.
- Guard: `a_run_whose_memory_cannot_be_had_is_refused_with_the_bytes_it_needs_and_runs_once_the_limit_is_gone`, `the_sum_is_never_above_what_a_completed_run_has_allocated`, `the_check_does_not_change_how_the_allocator_gives_back_later_blocks`, `a_resume_is_checked_like_a_first_start_and_only_after_its_images_and_sinks` (`tests/limits.rs`)
- Image files: one larger than memory aborted `export`, `check`, `report` and `compare` in the same way
  (`truncate -s 2T D/sp.a; card-year export D`). Since `aa7a6af` they check the header page first, take a file of another
  length than it gives for no valid image, and ask for the memory in a way that can be refused (NC-GYM-CARD-PROOF-1018,
  1019): `a_file_of_any_other_length_than_its_header_gives_is_no_image_and_is_not_read`,
  `a_table_that_does_not_fit_in_memory_is_a_named_refusal_and_a_foreign_one_is_foreign_before_that`
  (`tests/proof-core/files.rs`). `run` ends with 74 and `NC-E-IO`, and names the file

## B-083 A digit changed in the manifest before the first run gave the run another digest, and every check passed

- Class: card year
- Status: fixed
- Claim: none of R1 to R14; the promise that a digest names a stream, and the tie of a run to its manifest
- Found by: red team rt03-flips, by hand, with every single-bit flip of one manifest; reproduced as R21 of `redteam-verify.sh`
- Reproduce: `card-year generate --fixture short --dir D; sed -i 's/^clearings_beyond_range = 60$/clearings_beyond_range = 61/' D/ingress.manifest; card-year run --dir D`
- What happened: expected, a refusal. Observed, exit 0 and the digest `ab310008...` instead of `f689d401...` over the
  same `ingress.bin`; `check`, `compare` and `check-stream` passed too. 919 of the 10,536 single-bit flips of the
  manifest did this. After the first commit every flip was refused. `check-stream` and `mutate` refused a damaged
  manifest without a code name.
- Root cause: the run tag is a hash of the manifest, and nothing covered the manifest itself. Lines such as
  `clearings_beyond_range` and `seed` can be compared with nothing else (related: B-037).
- Fix: `abd258e`: the last line of every manifest, `identity`, states the SHA-256 of all bytes before it. The reader compares
  the two before it judges any other line and refuses with 65, `CARD-E-MANIFEST`, in every command (NC-GYM-CARD-WORLD-321
  to 327, 332 to 339, NC-GYM-CARD-ENGINE-RUN-187). The run tag stays the hash of the lines before the last one, so no
  identity, digest or golden changed. A manifest without the line is refused, and its stream has to be generated again
  into another directory.
- Guard: `a_manifest_of_any_kind_and_version_with_any_one_bit_inverted_is_exit_65` in `gym/card-year/tests/world-params.rs`;
  `a_digit_changed_in_the_manifest_before_the_first_run_is_refused_by_every_command_that_reads_the_directory` in
  `gym/card-year/tests/proof-core/manifests.rs`; both seen to fail before the fix, at `e479f4d`.

## B-084 `generate` replaced the stream of a finished run whose manifest was gone

- Class: card year
- Status: fixed
- Claim: none of R1 to R14; "no command replaces a finished stream" (proof design §2.2)
- Found by: red team rt02-rundir, by hand; reproduced as R11 of `redteam-verify.sh`
- Reproduce: `card-year run --fixture short --dir D; rm D/ingress.manifest; card-year generate --dir D --world payments`
- What happened: expected, a refusal, as `run` gives in the same directory. Observed, exit 0 and another `ingress.bin`
  beside the savepoints and outputs of the run, which `run` then refused for good. `mutate --dir D` did the same.
- Root cause: `generate` took a directory without a manifest for one without a run. Only `run` looked for savepoints
  and `epoch` lines (NC-GYM-CARD-PROOF-484).
- Fix: `abd258e`: `generate` and `mutate` refuse with 65, `CARD-E-STREAM-LOST`, a directory without a manifest that holds
  anything `run --fresh` removes, name the entry and change no file but `command.lock`. The target of a mutated fixture
  is judged before its base is written (NC-GYM-CARD-WORLD-328 to 331, 335). `334ea15`: that judgement includes the hash
  of the base, and a manifest that is a directory or a link that leads to no file (dangling, looping, through a file, to
  a directory) counts as none. What `run` itself does beside leftover sinks without savepoint or `epoch` line is not part of this fix.
- Guard: `generate_writes_no_stream_beside_any_result_of_a_run_that_lost_its_manifest`,
  `mutate_writes_no_stream_beside_the_results_of_a_run_and_judges_its_base_first` and
  `a_manifest_that_leads_to_no_file_is_none` in `gym/card-year/tests/proof-core/manifests.rs`; all seen to fail
  before the fix, at `e479f4d`; the last one again, with `the_target_of_a_mutated_fixture_is_judged_before_its_base_is_made`,
  at `aa1ccd3`, before `334ea15`.

## B-085 `card-year check` says "violations 0" about less than it was given

- Class: harness
- Status: fixed
- Claim: every sentence that rests on `card-year check` of a finished run
- Found by: three people attacking from outside, revision `96926b4`
- Reproduce: `card-year run --fixture hostile-short --dir d; rm d/dlq.bin; card-year check d`: exit 0, `violations 0`. The same
  after `rm d/sp.a d/epochs.tsv` in a finished run of `short`, about epoch 8 of 9; with the `epochs.tsv` of another run; and
  with `d/sp.a` damaged and the last LF of `d/epochs.tsv` turned
- What happened: expected, a refusal, or a last line that says what was judged
- Root cause: the command judges one image and says nothing about the outputs or about a later epoch it cannot see
- Fix: `aa7a6af`, `83a8301`, `d795b67`: `check` and `report` take the last recorded state or say why they cannot; `check`
  requires both output files and ends with a line `judged` (NC-GYM-CARD-PROOF-1000, 1002, 1011 to 1015, 1021, 1022, 1024). A
  last image that is gone together with every line of its epoch leaves no trace and is not noticed (proof-design.md §13.2)
- Guard: `gym/card-year/tests/proof-check.rs`:
  `check_and_report_refuse_an_image_that_nothing_shows_to_be_the_last_recorded_state`,
  `check_judges_the_epoch_asked_for_whatever_is_recorded_and_says_which_state_it_judged`,
  `check_requires_both_output_files_and_the_records_the_image_counts`;
  `gym/card-year/tests/proof-core/files.rs`: `images_are_read_again_while_the_evidence_changes_and_five_times_at_most`

## B-086 `attack kills` failed on a loaded machine because a sound life took longer than 60 seconds

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; proof design §15 said that no verdict depends on speed
- Found by: red team rt13-clone, with `attack all --scale fast` on a machine under load
- Reproduce: `card-year attack kills --scale fast --case hostile-payments-seed-616` at a load at which a life needs more than
  60 seconds, for example bound to one core with `taskset -c 15` beside 40 busy loops on that core
- What happened: expected, a pass. Observed, exit 1 with `the reference run ran past its time limit and was killed`, without the
  limit. The same command passed at a lower load.
  After the fix it passes on the starved core with a life of 98 seconds.
- Root cause: a fixed limit on the whole duration of a life, 60 seconds at `fast`, which measures the machine.
- Fix: `dc5459d`. A life of `kills` or `barriers` is stopped only when no file of its run directory changed for its quiet limit
  (300 seconds at `fast`, 900 for the command), counted in looks and not by a clock; the message names the limit and the
  directory (NC-GYM-CARD-PROOF-115 to 117, 665, 970, 971, 978). The processes of the other suites keep a limit on their
  whole duration; §13.2 and §15 say so.
- Guard: `a_life_that_runs_far_past_its_limit_is_left_alone_while_a_file_below_its_directory_changes` and
  `a_life_that_stands_still_is_killed_and_the_message_names_the_limit_and_the_directory` in
  `gym/card-year/src/proof/rundir/process/tests.rs`, both seen to fail before the fix, at `2d67537`.

## B-087 A mistyped `--case` deleted the evidence of the last failure, and suites that ended together lost rows of `RESULTS.md`

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; that a refused command changes nothing, and that `RESULTS.md` lists every recorded run
- Found by: red team rt01-cli and rt14-concurrent, by hand; reproduced as R6 and R30 by the coordinator
- Reproduce: `mkdir -p target/tmp/attack-sim; echo evidence > target/tmp/attack-sim/kept; card-year attack sim --scale fast
  --case nope; ls target/tmp/attack-sim`. For the rows: two `card-year attack SUITE --record` that end within one `fsync`
- What happened: expected, a refusal that removes nothing, and a row for each suite. Observed, exit 64 and `kept` gone; and
  rows missing for suites that exited 0, or exit 74 with `RESULTS.md: No such file or directory`.
- Root cause: `attack` emptied the scratch directory before the suite looked at the case id. The writers of `RESULTS.md` read
  the file, wrote one shared temporary name and renamed it, without a lock.
- Fix: `dc5459d`. With `--case` the older scratch directory is set aside and comes back whenever no case ran. A writer locks the
  directory of the results file from before it reads, for `--record` also from before it works out the revision, until the
  new file is in place; it waits up to 60 seconds, then exits 75 and still prints what it could not record
  (NC-GYM-CARD-PROOF-972 to 974, 976, 977). `72373da`: `NC_CONFORMANCE_TIMEOUT_S` is read before the directory is touched; a
  mistake in it had counted as a failed case and so removed the older evidence.
- Guard: `a_mistyped_case_removes_nothing_of_any_suite` and
  `whatever_moment_a_replay_was_killed_at_the_older_or_the_newer_evidence_is_whole_after_a_refusal` in
  `gym/card-year/tests/proof-core/checks.rs`;
  `rows_and_sections_written_at_the_same_time_are_all_in_the_file_afterwards` in
  `gym/card-year/tests/proof-evidence/evidence.rs`; all seen to fail before the fix, at `2d67537`.
  `a_variable_that_cannot_be_read_refuses_the_command_before_the_evidence_is_touched` in `checks.rs`, seen to fail at `0908867`.

## B-088 Safe Rust reaches undefined behaviour through the engine's state table

- Class: engine
- Status: open (a decision document is proposed on the branch `cc/m-prop-sound-table`)
- Claim: none that is false: by reading, neither the engine nor any program of this repository does what the cases do
- Found by: a reader of `state.rs`, then 27 small programs under miri, revision `96926b4`
- Reproduce: `let t = StateTable::new(4); let b = t.as_bytes(); let x = b[0]; t.write_slot(0, &[1; 64]); let y = b[0];` under
  `cargo +nightly miri test`: undefined behaviour under both of its aliasing models. Compiled for release, `y` is the old byte
- What happened: expected, that such a program does not compile. Data races are reachable from safe code too, one of them by
  an operator of a second stage that reads a field it does not own through `slot.account()`; and `StateTable::new` with nearly
  2^64 slots makes an empty table in a release build
- Root cause: the table hands out a shared slice of its bytes and lets them be written through a shared reference, both as safe
  methods
- Fix: none yet
- Guard: none yet

## B-089 `card-year report summary` ignores `--account`

- Class: harness
- Status: fixed
- Claim: none
- Found by: a person attacking from outside, revision `96926b4`
- Reproduce: `card-year run --fixture short --dir d; card-year report summary d --account 2`: exit 0 and the summary of all
  accounts, without a word
- What happened: expected, a usage error that names the option
- Root cause: options are parsed for all reports together and only some of them are read
- Fix: `aa7a6af`: `--account` beside `summary` is a usage error that names the option (NC-GYM-CARD-PROOF-1020)
- Guard: `gym/card-year/tests/proof-core/args.rs`:
  `a_summary_of_one_account_is_refused_by_the_name_of_the_option_before_a_file_is_read`

## B-090 `attack sim` fails on a loaded machine because no record was handed out during any stall of one length

- Class: harness
- Status: open
- Claim: none of R1 to R14; that a suite fails only for a break or a gap in what it attacked
- Found by: a full run of the package at a load of about 44 on 16 threads, with other suites beside it
- Reproduce: no command makes it happen each time: `card-year attack sim --scale fast` on a machine whose load is several
  times its number of threads. Two of two later runs of the same binary at a load of 49 passed.
- What happened: expected, a pass. Observed, 323 of 323 cases passed, all 27 stalls of the dead letters landed, and the
  suite failed with `stalls of the sink dlq for [64] records in a multi-stage partition: required 1 records handed out
  during one, found at most 0`. Two tests of `gym/card-year/tests/proof-sim.rs` failed with it.
- Root cause: not settled. A stall ends when the source has stopped moving, and by reading, a source that gets no processor
  time looks like one that has stopped. The suite then cannot show that the stall held anything back, and says so.
- Fix: none yet. The failure is one of coverage; it hides no wrong output.
- Guard: none yet.

## B-091 A test of `attack external` failed on a loaded machine because a child had not ended within 3 seconds

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; proof design §15, that no verdict depends on speed
- Found by: lane fix-life, in one run of `proof-evidence` at a load near 100; 41 runs after it passed
- Reproduce: in `a_life_that_ended_before_its_kill_is_told_from_one_that_was_killed` as it is at `89d5985`, put `sleep 4;`
  before a script, for example `sleep 4; exit 0`, and run it
- What happened: expected, `Finished` or `Failed`. Observed, `Killed`. In the run on the loaded machine it was the script that
  ends itself with `SIGSEGV`.
- Root cause: the test gave `kill_life` a fixed delay of 3 seconds and took for granted that a new shell has started and ended by
  then. When it has not, the kill lands and `Killed` is the true answer: the test was wrong, not the suite. No log of the first
  failure shows how far the shell had got, so that it failed in this way is inferred from the planted delay.
- Fix: `72373da`. `kill_after` takes the pause before the kill as a function of the child's number, and `kill_life` passes it the
  delay. The test's pause ends when `/proc/<id>/stat` shows that the child has ended. The test beside it,
  `a_kill_from_outside_ends_the_whole_process_group_of_a_life_with_signal_9`, relied on the same 3 seconds and now waits until
  its script has written the number of its child.
- Guard: `gym/card-year/tests/proof-evidence/external.rs`: `a_life_that_ended_before_its_kill_is_told_from_one_that_was_killed`,
  `a_kill_from_outside_ends_the_whole_process_group_of_a_life_with_signal_9`; both pass with `sleep 4;` planted in every script

## B-092 After a failed directory sync at the first start, the next run can lose both sinks to a power cut

- Class: card year
- Status: fixed
- Claim: R2, as far as a loss of power is meant
- Found by: inspection of `attack errors`, revision `d96a4bd`
- Reproduce: before the fix, with the check `outputs-durable` of `602e7b6`:
  `cargo run --release -p nc-gym-card --bin card-year -- attack errors --case hostile-short:from-0:6:sync-dir:io:works-again:3`
  On files in memory, in which a failed sync leaves its changes clean for good; not seen on a real file system
- What happened: expected, a power cut after the next run leaves its outputs. Observed, `outputs-durable: a power cut at the
  end of the next run loses /sim/egress.bin and /sim/dlq.bin`, while the images that count their records stay; a restart
  would find its sinks missing. Before `602e7b6` the case passed, because only the first run was judged for durability
- Root cause: `create_sinks` created both files and its directory sync failed. The next run found the files, changed no name
  and synced the directory; that sync succeeds and has nothing to write. One more sync at every start does not help, and
  `start` made it already
- Fix: `ca94f8f`: where no image file exists `create_sinks` removes both sinks and creates them anew before it syncs the
  directory (NC-GYM-CARD-ENGINE-RUN-193). Where one exists the sinks are left as they are
- Guard: `gym/card-year/tests/proof-errors/defects.rs`:
  `after_a_failed_directory_sync_of_the_first_start_the_next_run_leaves_sinks_that_a_power_cut_does_not_take`;
  `gym/card-year/tests/run-start.rs`: `without_an_image_file_both_sinks_are_removed_and_created_anew_before_the_directory_is_synced`;
  both seen to fail without the fix;
  `gym/card-year/tests/proof-errors/starts.rs` (NC-GYM-CARD-ENGINE-RUN-194), whose defective subject `KeepsNames` loses both
  sinks as the unrepaired program did

## B-093 A sink cut short under a run that dies before its next commit gives a wrong digest and exit 0

- Class: harness
- Status: mitigated (fixed but for a cut that falls between the comparison and the write of one push, under a run that then
  dies before its next commit)
- Claim: a digest that `card-year run` prints with exit 0 is that of the stream in its directory (NC-GYM-CARD-PROOF-988,
  NC-GYM-CARD-ENGINE-RUN-176).
- Found by: the lane that repaired B-074, 25 December, on its own repair at `34144de`.
- Reproduce: `PLAN='source:5:780:-@3/b16/r4/v0+0,0,0x0000000000000001' TO=28406 shorten.sh <card-year> <scratch directory>`
  (a script of the lane, not in the repository). What it does: a life on the stream `short` is held after epoch 5, whose image counts 222 egress
  records; `egress.bin` is cut to ten bytes less than these; the life goes on and is killed before epoch 6; then
  `card-year run`.
- What happened: expected, a refusal. Observed, exit 0 and digest `6cca17cd...`; the right one is `f689d401...`.
- Root cause: the length was compared at a sync only. The life filled the cut file up again with later records, so at the next
  start it was long enough for the restore, and its records were shifted.
- Fix: `98ba17e`: the length is compared before every push as well, so the file stays short, the life ends with
  `CARD-E-CHANGED`, and a next start that meets no mark refuses with `NC-E-SINK-SHORT`.
- Guard: `gym/card-year/tests/proof-core/directory.rs`:
  `a_sink_cut_below_the_last_image_is_not_filled_up_by_a_life_that_dies_before_its_next_commit`;
  `gym/card-year/tests/run-start.rs`: `a_sink_of_another_length_ends_the_run_at_the_very_next_push_or_sync`.

## B-094 A unit test of the kill run failed on a loaded machine because a killed process was not yet gone

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; that a test fails only for a defect
- Found by: lane fix-life, in its first full run of the unit tests on 25 December, on two cores shared with other builds
- Reproduce: no command makes it happen each time: the unit test
  `a_life_past_its_time_limit_is_killed_with_its_children_and_fails_the_run` as it is at `7207b38`, on a machine with more
  busy processes than cores
- What happened: expected, a pass. Observed, `the life's child outlived it`, with the child in state `R` and the exit code 9
  already entered in its `/proc/<id>/stat`: the kill had reached it.
- Root cause: `SIGKILL` goes to the whole process group at once, but a process dies only when it next gets the processor. The
  test read the child's state once, right after the life itself had been waited for. The suite was right and the test wrong.
- Fix: `905a7bc`. The test looks again for up to 10 seconds. The child sleeps for 600, so one that the kill missed still
  fails the test.
- Guard: `gym/card-year/src/proof/parent/tests.rs`: `a_life_past_its_time_limit_is_killed_with_its_children_and_fails_the_run`

## B-095 After a `--fresh` whose directory sync failed, a power cut can bring back an old savepoint beside new, short sinks

- Class: card year
- Status: open
- Claim: R2, as far as a loss of power is meant
- Found by: checking whether the repair of B-092 is complete, revision `eb186eb`
- Reproduce: `cargo test -p nc-gym-card --test proof-errors -- starts::a_fresh_whose_directory_sync_failed`. The test passes while
  the break exists and turns red when both images are repaired. On files in memory, in which a failed sync leaves its changes clean for good;
  not seen on a real file system
- What happened: expected, a power cut during the next run leaves files that a restart finishes from. Observed, after cuts before the
  second commit is durable, `NC-E-SINK-SHORT`: an image of the old run is the newest valid one and counts more records than the new
  sinks hold. No wrong output is written, and another `--fresh` after the power cut finishes with the right outputs.
  Two more ways lead to the same loss, both shown by an inspector's probes that are not in the repository: the failed
  `--fresh` is followed by a second one that reports success, and then the run (48 of 166 cuts); a `--fresh` is killed before
  its sync and the directory sync of the next plain start fails (48 of 168 cuts, and none of 166 without that failure)
- Root cause: `--fresh` removes the images, its directory sync fails and the command ends. The next run finds no image and starts
  anew, but its directory sync has no removal left to write, only the new names of the sinks; a second `--fresh` finds nothing
  to remove, so its sync has nothing to write either. Only the creation of an image under the same name replaces an old one,
  so the second old image stays on the disk until the second commit
- Fix: none yet
- Guard: the same test holds the first way as it is. It asks for at least one losing cut, so a repair of one image alone
  leaves it green. The other two ways have no test

## B-096 From cargo 1.100 on `attack mutants` did not make cargo build a mutant again, and one could answer for another

- Class: harness
- Status: fixed
- Claim: every verdict of `card-year attack mutants` on a machine whose wall clock steps back (NC-GYM-CARD-PROOF-372)
- Found by: the gate of the workspace on native Linux with cargo 1.101.0, revision `f37b083`
- Reproduce: at `f37b083`:
  `cargo test -p nc-gym-card --test proof-evidence mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another`
  It fails with cargo 1.101.0 and passes with 1.99.1. The same steps by hand, over the small workspace of that test, go
  wrong and right with the same two. Cargo's documentation dates the change to 1.100.0, a release not tried here.
- What happened: expected, `M-KILLED`, `M-SECOND` and `M-LAST` are killed and `M-NO-RUST` does not compile. Observed, all
  of them survived, the last one included: the programs of the unmutated copy answered for every mutant. The test dates
  each build an hour ahead. By hand, with one step of the clock after the first mutant's build, a second mutant that no
  test sees and whose entry names the first one's test was reported killed, with nothing in the output to show it. While
  the clock only moves forward cargo sees that a mutant is newer than the last build, and the verdicts are right.
- Root cause: the suite made cargo build again by removing `target/<profile>/.fingerprint/nc-gym-card-*`. From cargo
  1.100 on the fingerprints are in `target/<profile>/build/<package>/<hash>/fingerprint`. A directory that is not there
  was taken for an empty one, so nothing was removed and nothing said, and cargo went by the file times. A `build-dir` in
  the user's cargo configuration takes the fingerprints out of the copy's `target` with the same effect.
- Fix: `1a8b22c`: the suite removes the copy's target directory whole, has cargo put its intermediate output there as well,
  and takes a removal that fails for an error (NC-GYM-CARD-PROOF-1150 to 1152).
- Guard: `gym/card-year/tests/proof-evidence/mutants.rs`:
  `no_build_of_the_copy_outlives_the_mutant_it_was_made_with_wherever_cargo_keeps_it` and
  `a_target_directory_that_cannot_be_removed_breaks_the_mutant_applied_or_those_that_remain`, which need no cargo;
  `the_real_cargo_builds_each_mutant_and_none_answers_for_another` and
  `the_real_cargo_builds_into_the_copy_whatever_its_configuration_says`, with the cargo that runs the tests.

## B-097 From cargo 1.100 on `rerun.sh` could again measure a program built from older sources

- Class: harness
- Status: fixed
- Claim: every number in `RESULTS.md`, as far as it names the revision it belongs to (NC-GYM-CARD-PROOF-674)
- Found by: following B-096 to the other place that removed fingerprints, revision `f37b083`
- Reproduce: at `f37b083` with cargo 1.101.0, after `cargo build --release -p nc-gym-card`: append
  `compile_error!("THE ENGINE SOURCE CHANGED");` to `crates/nanocrick-core/src/lib.rs`, date the file 10 hours back, and
  run the two lines of the script, `rm -rf target/release/.fingerprint` and `cargo build --release -p nc-gym-card`.
  It ends with 0 and compiles nothing. Cargo 1.99.1 stops at the error.
- What happened: expected, the build stops at the error. Observed, it keeps the older output. The revision compiled into
  the program is a variable that cargo follows. With another `CARD_YEAR_REVISION` at the second build, cargo 1.101.0
  compiled the card year's own crate and nothing else: the program carried the new revision and the older engine, and a
  number would have named sources it was not measured on. No measurement is known to have been taken this way.
- Root cause: as in B-096, the script removed a directory that cargo no longer has. Its test made that directory itself, so
  it could not notice.
- Fix: `1a8b22c`: the script builds in the directory `rerun` of the target directory, intermediate output included, which it
  removes whole first, and runs the program from there (NC-GYM-CARD-PROOF-674, NC-GYM-CARD-PROOF-1153).
- Guard: `gym/card-year/tests/proof-evidence/evidence.rs`:
  `rerun_sh_builds_in_release_mode_and_writes_the_measurements_of_results_md`, whose scripted cargo keeps what it built;
  `rerun_sh_measures_the_engine_as_it_is_when_every_file_time_calls_the_old_build_current`, with the cargo that runs the
  tests.

## B-098 `card-year export --out` writes over temporary files of its own run directory

- Class: harness
- Status: fixed
- Claim: `card-year export` writes no file that the design names for a run directory, except `export.bin`
  (NC-GYM-CARD-PROOF-573)
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `card-year run --fixture short --dir d`, then each of `card-year export d --out d/digest.txt.tmp`,
  `card-year export d --out d/export.bin.tmp`, `card-year export d --out d/ingress.bin.tmp` and
  `card-year export d --out d/ingress.manifest.tmp`
- What happened: expected, exit 64 and no file. Observed, exit 0 each time for `digest.txt.tmp`, `export.bin.tmp`,
  `ingress.bin.tmp` and `ingress.manifest.tmp`, and an export of 114,688 bytes written under the name. `--out d/digest.txt`
  and `--out d/life.lock` are refused with 64
- Root cause: `gym/card-year/src/proof/export_cmd.rs` had a list of its own of the files of a run directory, which lacked these
  four names of proof design §2.1 when `run` began to write two of them. The list of names in
  `export_refuses_to_replace_a_file_of_the_run_directory_and_writes_any_other_name`, the test of the line, lacked them too, and
  `life.lock`, so it passed
- Fix: `aa7a6af` for `export.bin.tmp`. `f29f73c` for the other three: the results are taken from the list that `--fresh`
  removes, so a result added there is refused here (NC-GYM-CARD-PROOF-573, NC-GYM-CARD-PROOF-1009)
- Guard: `gym/card-year/tests/proof-core/files.rs`:
  `export_refuses_every_temporary_name_of_a_run_directory_whether_or_not_a_file_has_it`

## B-099 A kill run made in `killed/` stops every later kill run of the directory around it

- Class: harness
- Status: open
- Claim: none; proof design §5.1 provides for a kill run that a user started in `killed/`
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `card-year run --fixture short --dir d --kill-seed 7 --kills 1`;
  `card-year run --fixture short --dir d/kill-7-1/killed --kill-seed 7 --kills 1`; then the first command again
- What happened: expected, the old directory removed, or a refusal that says why. Observed, exit 65,
  `CARD-E-FOREIGN-FILE: .../d/kill-7-1/killed/kill-7-1: no command of card-year makes this`, although a command of
  card-year made it. An empty `base/` or `compare.tmp/` made in `killed/` by hand is refused the same way. Nothing is
  lost, and removing the directory by hand lets the run go on
- Root cause: `refuse_foreign_kill_run` allows in `reference/` and `killed/` what a `compare.tmp/` may hold and
  `life.lock` (NC-GYM-CARD-PROOF-998), which leaves out the directories that a run makes in its own directory
- Fix: none yet
- Guard: none yet

## B-100 A kill run with an unreadable time variable exits 64 after it has written the stream and its directory

- Class: harness
- Status: open
- Claim: none; a request that is refused should leave nothing behind (proof design §2, which does not name the variables)
- Found by: inspection of the merged tree by reading, then run at `f37b083`
- Reproduce: `CARD_YEAR_WAIT_S=abc card-year run --fixture short --dir new --kill-seed 7 --kills 1`; with another new
  directory, `NC_CONFORMANCE_TIMEOUT_S=abc` in place of `CARD_YEAR_WAIT_S=abc`
- What happened: expected, exit 64 and no directory. Observed, exit 64 both times. With `CARD_YEAR_WAIT_S`,
  `new/` holds `command.lock`, the stream, and `kill-7-1/reference/` and `killed/` with the stream. With
  `NC_CONFORMANCE_TIMEOUT_S`, it holds `command.lock` and the stream. Where the kill directory of an earlier run exists,
  every file in it stays as it was
- Root cause: `drive` in `gym/card-year/src/proof/parent.rs` makes the stream before it reads the time limit of a life,
  and reads `CARD_YEAR_WAIT_S` only where it removes an old directory or starts a life
- Fix: none yet
- Guard: none yet

## B-101 `attack errors` could build its pipeline without `assemble` and no test would notice

- Class: harness
- Status: fixed
- Claim: `attack sim`, `attack power` and `attack errors` build every pipeline with `assemble` (NC-GYM-CARD-PROOF-269)
- Found by: inspection of the merged tree by reading, then by a planted line at `f37b083`
- Reproduce: at `f37b083` add to `gym/card-year/src/proof/errors.rs` a function with `let _ = nanocrick::Pipeline::builder;` and run
  `cargo test -p nc-gym-card --test proof-sim -- both_sweeps_build_their_pipelines_with_assemble_and_in_no_other_way`
- What happened: expected, a failure. Observed, a pass. The same function in `gym/card-year/src/proof/sim.rs` fails the test
- Root cause: the test reads only the files of `attack sim` and `attack power`
- Fix: `a163ae19`: the test reads every file of the three suites and asks that each of them calls `assemble`. The suites
  themselves did so all along
- Guard: `gym/card-year/tests/proof-sim.rs`:
  `the_suites_sim_power_and_errors_build_their_pipelines_with_assemble_and_in_no_other_way`

## B-102 An `export` that was killed inside `killed/` stops every later kill run of the directory around it

- Class: harness
- Status: open
- Claim: none
- Found by: trying the export's temporary file against the foreign-file check of a kill run, at `f29f73c`
- Reproduce: `card-year run --fixture short --dir d --kill-seed 7 --kills 1`;
  `card-year run --fixture short --dir d/kill-7-1/killed`;
  `(ulimit -f 20; card-year export d/kill-7-1/killed)`, which the system ends in the middle of the file (153); then the
  first command again
- What happened: expected, the old directory removed and the kill run made. Observed, exit 65,
  `CARD-E-FOREIGN-FILE: .../d/kill-7-1/killed/card-year-export-<pid>-0.tmp: no command of card-year makes this`, although
  `card-year export` made it. Nothing is lost, and removing the file by hand lets the run go on
- Root cause: `export` writes under a temporary name of its own (NC-GYM-CARD-PROOF-1006), which the names allowed in
  `reference/` and `killed/` (NC-GYM-CARD-PROOF-998) leave out
- Fix: none yet
- Guard: none yet

## B-103 `export` waits for ever on a FIFO named `epochs.tsv` and holds `command.lock`

- Class: harness
- Status: mitigated (fixed for `epochs.tsv`; open for `sp.a`, `sp.b`, the images in `images/` and the sinks of `compare`)
- Claim: none; `run` refuses such a file (NC-GYM-CARD-PROOF-985)
- Found by: inspection, by hand at `47d6d76`
- Reproduce: `card-year run --fixture short --dir d; rm d/epochs.tsv; mkfifo d/epochs.tsv; timeout 5 card-year export d`;
  the same with `check d`, `report summary d` and `compare d`. Still open: the same with `sp.a` in the place of
  `epochs.tsv`, and `compare d` with `egress.bin` or `dlq.bin`
- What happened: expected, a refusal that names the file. Observed, 124 from `timeout` for each of the four commands;
  meanwhile `export` and `compare` hold `command.lock`, so every other command that takes it is refused with 75. Nothing is
  lost, and ending the command frees the directory
- Root cause: only `run` and `life` look at what stands at a name before they open it. The open of a FIFO waits for a writer
- Fix: `1898012`: every command that reads `epochs.tsv` looks at it first and refuses what is no regular file with
  `CARD-E-FILE-KIND` (65), links followed (NC-GYM-CARD-PROOF-1155). The files of images are not looked at
- Guard: `gym/card-year/tests/proof-core/pipeline.rs`:
  `an_epochs_file_that_is_no_regular_file_is_refused_unopened_by_every_command_that_reads_it`

## B-104 A manifest that says `rules_version = 3` and has only the lines of version 1 runs as version 1

- Class: card year
- Status: fixed
- Claim: a version 3 manifest without its payment and late fee lines is refused with 65 (NC-GYM-CARD-WORLD-279,
  NC-GYM-CARD-WORLD-339, NC-GYM-CARD-WORLD-360, NC-GYM-CARD-WORLD-368, NC-GYM-CARD-ENGINE-RUN-035)
- Found by: inspection by reading, then run at `b5b6ad75`
- Reproduce: `card-year generate --fixture short --dir d` (seed `4341524459454152`);
  `sed -i -e 's/^rules_version = 1$/rules_version = 3/' -e '/^identity = /d' d/ingress.manifest`;
  `echo "identity = $(sha256sum < d/ingress.manifest | cut -d' ' -f1)" >> d/ingress.manifest`; `card-year run --dir d`;
  `card-year check d`
- What happened: expected, exit 65 and `CARD-E-MANIFEST` from every command over `d`. Observed, exit 0 from `run` and from
  `check`, which reports 0 violations, and from `report summary d` and `check-stream d`. The run follows version 1. Only
  `compare d` ends with 1: the oracle follows version 3, and the two differ at slot 49 of epoch 9. A manifest with the
  lines of version 2 and `rules_version = 3` was refused with 65
- Root cause: `Rules::of` in `gym/card-year/src/world/params.rs` took 3 for an unknown version, of which the reader asks
  the lines of version 1, while the start of a run had come to accept 3 (`RULES_VERSIONS` in
  `gym/card-year/src/wire/consts.rs`). The refusal of an unknown version there had caught such a manifest before
- Fix: `56785b9d`: `Rules::of(3)` is version 3 with its settings, so the reader asks for the ten payment lines and the two
  late fee lines. The manifest reader alone refuses; nothing of the engine changed
- Guard: `a_manifest_that_says_version_3_with_the_lines_of_version_1_or_2_alone_is_exit_65` and
  `every_command_over_a_directory_whose_manifest_says_version_3_and_lacks_lines_exits_65_and_changes_no_file` in
  `gym/card-year/tests/world-params/fees.rs`

## B-105 Five suites could be left out of `cargo test` and the test that looks for this would pass

- Class: harness
- Status: fixed
- Claim: `cargo test` runs each of the ten suites of the fast tier at the scale `fast` and requires it to pass
  (NC-GYM-CARD-PROOF-412). `decd4093` had closed this hole for a test of one case written `case: Some(`, and for no other form
- Found by: inspection by reading and a copy of the scan, then by a planted line at `96abff4b`
- Reproduce: at `96abff4b` put `#[ignore = "slow"]` under the `#[test]` of `determinism_passes_at_the_fast_scale` in
  `gym/card-year/tests/proof-matrix.rs` and run `cargo test -p nc-gym-card --test proof-evidence`
- What happened: expected, `cargo_test_runs_each_suite_of_the_fast_tier_at_the_scale_fast` fails and names `determinism`.
  Observed, 118 passed and 0 failed. By reading, the same holds for `matrix`, `invariants`, `engine` and `barriers`. All ten suites did
  run and were required to pass; only the test that watches over this was blind
- Root cause: the scan took any running test that calls the suite and has the words `.passed()`. So a test that asserts
  `!report.passed()` stood in for `determinism`, `matrix` and `invariants`, and one whose case is an argument of the
  function `context` for `engine` and `barriers`
- Fix: `d0fade61`: a test counts only when it asserts, as a statement nothing before it can skip, that the report of the
  suite passed, and when the context of that call says the scale `fast` and no case in one of three known forms. Any other form
  counts as missing
- Guard: `gym/card-year/tests/proof-evidence/tiers.rs`:
  `a_suite_is_reported_as_not_run_unless_a_running_test_requires_the_whole_of_it_to_pass_at_the_scale_fast`

## B-106 Under another name `attack errors` could still build its pipeline without `assemble`

- Class: harness
- Status: fixed
- Claim: `attack sim`, `attack power` and `attack errors` build every pipeline with `assemble` (NC-GYM-CARD-PROOF-269), of which
  B-101 says that a test notices when they do not
- Found by: inspection, by a planted function at `96abff4b`
- Reproduce: at `96abff4b` add to `gym/card-year/src/proof/errors.rs` a function with
  `use nanocrick::Pipeline as Line; let _ = Line::builder;` and run `cargo test -p nc-gym-card --test proof-sim`
- What happened: expected, a failure. Observed, a pass. The suites themselves use `assemble` alone
- Root cause: the test looked for four spellings, `Pipeline::builder` among them, and an import can rename the type
- Fix: `d0fade61`: the word `builder` may not stand in the files of the three suites at all, and what they import from the
  crates of the engine is held against a list, without renaming and without `*`. In the rest of the package only
  `gym/card-year/src/run/assemble.rs` may call the builder. A function there that runs a pipeline of `nc_dst` is not seen
- Guard: `gym/card-year/tests/proof-sim.rs`: `a_pipeline_built_in_another_way_is_seen_under_any_name`,
  `the_suites_sim_power_and_errors_build_their_pipelines_with_assemble_and_in_no_other_way`

## B-107 `run --fresh` and `compare` removed files and then refused a manifest of rules version 4

- Class: harness
- Status: fixed
- Claim: `--fresh` refuses before it removes, and a stream that could not run again keeps its old results
  (`docs/intent/gym/card-year/proof/proof-design.md` §2.3; NC-GYM-CARD-PROOF-429)
- Found by: inspection, by hand at `e15b8f15`, for `--fresh`; the same in `compare` by the test of the fix
- Reproduce: at `e15b8f15`: `card-year run --fixture short --dir d; mkdir d/compare.tmp; echo x > d/compare.tmp/epochs.tsv`;
  `sed -i -e 's/^rules_version = 1$/rules_version = 4/' -e '/^identity = /d' d/ingress.manifest`;
  `echo "identity = $(sha256sum < d/ingress.manifest | cut -d' ' -f1)" >> d/ingress.manifest`; `card-year compare d; ls d`;
  `card-year run --dir d --fresh; ls d`
- What happened: expected, exit 65 from both and every file as it was. Observed, exit 65 and
  `CARD-E-MANIFEST: HOLD_DAYS must lie in 1 ..= 3660, got 0` from both, but `compare` had removed `compare.tmp/`, and
  `--fresh` had removed `sp.a`, `sp.b`, `egress.bin`, `dlq.bin`, `export.bin`, `digest.txt` and `epochs.tsv`. A kill run
  refused before it removed the directory of an earlier one. Only a manifest edited by hand, its hash included, gets there
- Root cause: the start of a run had come to accept version 4 (`RULES_VERSIONS` in `gym/card-year/src/wire/consts.rs`),
  while no line of a manifest states the term of a hold, so `run_constants` refuses one. Both commands removed files
  after `check_inputs` had accepted the manifest and before anything asked for the run constants
- Fix: `7401018c`: `check_inputs` derives the run constants and returns their refusal, whatever the parameter. Every
  command that removes something calls it first
- Guard: `gym/card-year/tests/proof-core/versions.rs`:
  `a_command_removes_nothing_before_it_refuses_a_manifest_that_gives_no_run_constants`. At versions 1 to 5 it stays green
  with the fix removed, because `run_constants` refuses no manifest that the reader accepts there, and at version 6,
  because `check_lines` in `gym/card-year/src/run/inputs.rs` refuses an unknown version as well

## B-108 `card-year run` blames the partition for a manifest of a rules version it does not know

- Class: harness
- Status: fixed
- Claim: when the directory holds a stream, `run` obtains the manifest by calling `check_inputs` before it reads it in any
  other way (NC-GYM-CARD-PROOF-540), and the content of a manifest is judged before a partition that does not fit its chain
  (NC-GYM-CARD-ENGINE-RUN-045)
- Found by: inspection, by hand at `45d1614a`
- Reproduce: at `45d1614a`: `card-year run --fixture short --dir d`;
  `sed -i -e 's/^rules_version = 1$/rules_version = 6/' -e '/^identity = /d' d/ingress.manifest`;
  `echo "identity = $(sha256sum < d/ingress.manifest | cut -d' ' -f1)" >> d/ingress.manifest`;
  `card-year run --dir d --partition 1,1,1`; the same with `--fresh --partition 3`, and with
  `--kill-at commit:2:9:57@1,2/b7/r2/v1+0,0,0x0000000000000000`
- What happened: expected, exit 65 and `CARD-E-MANIFEST: rules_version is 6` from each, as at `c4abb633`. Observed, exit 64
  and `partition [1, 1, 1] does not split the 4 operators of rules version 6`. The same with `rules_version = 5`. No file
  was changed. Only a manifest edited by hand, its hash included, gets there
- Root cause: `check_partitions` in `gym/card-year/src/proof/run_cmd.rs`, which refuses a partition before a lock file
  exists, read and parsed the manifest itself, and took the version it states for one whose chain is known
- Fix: `797da1b2`: it takes the version from `check_inputs`, and leaves every refusal of the manifest to it
- Guard: `gym/card-year/tests/proof-core/pipeline.rs`:
  `a_manifest_that_is_refused_is_refused_for_itself_whatever_partition_the_run_or_a_plan_has`

## B-109 `card-year check` reported violations over a correct run of rules version 5

- Class: harness
- Status: fixed
- Claim: `check` evaluates the invariants of the rules version of a run and names no violation of a table on which all of them
  hold (NC-GYM-CARD-RULES-INV-021, NC-GYM-CARD-RULES-LIFE-034, NC-GYM-CARD-RULES-LIMIT-048)
- Found by: a run of the set `limits`, seed `4341524459454152`, that `compare --epochs all` accepts, followed by `check`
- Reproduce: `card-year run --world limits --dir d`; `card-year compare d --epochs all`; `card-year check d`
- What happened: expected, every invariant evaluated and no violation, since every slot at every barrier is the oracle's.
  Observed at `cad10849`, 286 violations: 253 of V3, 24 of V2, 7 of V4 and 2 of V18
- Root cause: at `cad10849` `gym/card-year/src/proof/check.rs` judged a stream of version 3 or higher as one of version 1, whose
  tables hold no payment
- Fix: `6dfbb442`: the checker follows the versions 1 to 5, each in its own form; `limits` has no violation, and neither
  have `fees` and `expiry`, over which `cad10849` reported 542 and 80
- Guard: `vl1_to_vl5_are_evaluated_and_hold_at_every_barrier_of_k2_and_y1` of `gym/card-year/tests/proof-check/limits.rs`, and
  `check_and_run_judge_a_run_of_version_5` of `gym/card-year/tests/proof-check/version_5.rs`

## B-110 A first part told to stop at an epoch says that the checker does not know its rules version

- Class: harness
- Status: fixed
- Claim: `run` names what it could not do of what it was asked, and why (NC-GYM-CARD-PROOF-195, NC-GYM-CARD-PROOF-684)
- Found by: an inspector's run of the set `limits` by hand, seed `4341524459454152`
- Reproduce: `card-year generate --world limits --dir l`;
  `card-year run --dir l --apply-rules 4 --stop-at-epoch 200 --check-invariants`
- What happened: expected, the line `not done` gives the stop as the reason why 200 of 367 epochs were checked. Observed at
  `262e81e3`, it said that the checker follows the rules versions 1 to 4 alone, after the checker had judged all 200 epochs
  at version 4
- Root cause: `run` asked whether the checker follows the version of the manifest, while the life judged by the version it
  applies. Under `--stop-at-epoch` alone the reason was wrong as well: an earlier run that there was not
- Fix: `b27f5c16`: the reason is asked for by the applied version, and names the stop and what an earlier run had committed
- Guard: `a_first_part_that_checks_the_invariants_gives_the_stop_as_the_reason_for_the_epochs_it_left` of
  `gym/card-year/tests/proof-core/change.rs`

## B-111 `check --epoch` beside a missing `epochs.tsv` does not say which rules version it took

- Class: harness
- Status: fixed
- Claim: where `epochs.tsv` cannot be read, `check --epoch` judges by the rules version of the manifest and prints the line
  `version` with that version and the reason (NC-GYM-CARD-PROOF-685)
- Found by: reading `version_that_committed` against its line, on the worked example Y1, which has no seed
- Reproduce: `card-year run --world limits --dir d --keep-images all`, seed `4341524459454152`; remove `d/epochs.tsv`, or
  leave its first line alone or nothing in it; `card-year check d --epoch 200`
- What happened: expected, the line `version`. Observed at `a7dafdbc`, no such line: the output reads as if the version of the
  manifest were that of the process that committed the image
- Root cause: a file that is absent was read as one without lines, and an image that no recorded life can have committed got
  the version of the manifest in silence
- Fix: `9ec1e1b8`: the lookup says that it found no life, and `check` prints the line for that as for a file that is refused
- Guard: `check_of_an_epoch_falls_back_to_the_version_of_the_manifest_when_the_record_of_the_lives_cannot_be_read` of
  `gym/card-year/tests/proof-check/version_5.rs`

## Surviving mutants

None of the suite's mutants survives. The run of `card-year attack mutants` at `8bbba11`, over the mutants of both rules
versions, ended with 52 killed, 0 survived and 0 broken. Two runs of the same 52 at `e95ce4820f36`, one at `--scale release`
and one at `--scale fast`, ended in the same way (`RESULTS.md`). An earlier run, over the 28 mutants the list held then, killed
28 of 28. Two mutants of the settlement, M-SETTLE-ORDER and M-SETTLE-MEMORY, had to follow the settlement index, which
changed the code they are planted in; `8bbba11` holds them in their new form.

The list has held 90 since `d73f7802`: rules version 3 brought 35, and three checks of `run` that had no mutant have one
each. At `8bc45d92` those 38 alone were run over a copy that passes without a mutant, by the test
`the_mutants_of_rules_version_3_and_of_the_added_checks_of_run_are_killed` of
`gym/card-year/tests/proof-evidence/mutants.rs`: 38 killed, 0 survived, 0 broken. The two that decide from a memory of their
own pass the same case without a restart, as their entries ask.

The list has held 114 since `382b487f`: rules version 4 brought 24. At `21c5b716` those 24 alone were run in the same way, by
the test `the_mutants_of_rules_version_4_are_killed` of the same file: 24 killed, 0 survived, 0 broken, and the one that
decides from a memory of its own passes its case without a stop.

- **M-RUN-NO-IMAGE** (NC-GYM-CARD-PROOF-426): killed since `3e12d23`. It survived the first run of the suite at
  `2c4b5dd`, 21 of 22 killed: with the "no valid image" check of `gym/card-year/src/proof/run_cmd.rs` disabled, every
  test of the fast tier passed. Its named test,
  `a_run_after_which_no_image_exists_prints_no_digest_and_exits_1` in `gym/card-year/tests/proof-core/pipeline.rs`, used
  a stream that also failed its barrier count, so its exit 1 did not prove this check. The test now uses a stream on
  which the count is right and requires the exact failed checks. Run alone afterwards, the mutant was killed.

The suite holds only the mutants listed in `gym/card-year/mutants/mutants.txt`. Defects that inspectors planted by hand
and that survived are not among them:

- **Order of refusals in `gym/card-year/src/world/params.rs`** (NC-GYM-CARD-WORLD-235), planted at `84745a5`: two swaps
  passed all 266 world tests that were run. The code was right, the line had no test. Closed by `f72e913`:
  `of_two_broken_rules_the_first_in_the_order_of_the_design_decides_the_refusal` in
  `gym/card-year/tests/world-params.rs`.
- **A call with type arguments in an operator**: open, B-018.
- **Defects of the engine and the injectors that the fault suites passed**: B-041 to B-044, closed since; a file sink
  that syncs nothing, B-063, is caught by a test of its own.
- **Defects of the harness that its own tests passed**: B-053, B-054, B-058, B-059, B-066, B-067 and B-069 to
  B-071, closed since.
- **A fallback for a missing golden in `attack matrix`**, planted at `6b6158d` by the verifier of the fixes: with a
  committed golden file moved away, the case passed, and all 83 tests of `proof-matrix` passed with the plant. The
  code was right, no test held it. Closed by `34742a0` (NC-GYM-CARD-PROOF-860):
  `a_missing_golden_fails_every_case_of_its_stream_and_no_other` and
  `whichever_file_of_a_golden_is_missing_a_case_of_its_stream_fails_and_names_it` in
  `gym/card-year/tests/proof-matrix.rs`.
- **A digest that differs from process to process when the pipeline has more than one stage**, planted at `6b6158d`
  by the same verifier: `attack determinism` passed, because every run of it had the default topology;
  `attack matrix` failed 8 cases. Closed by `34742a0` (NC-GYM-CARD-PROOF-861): the case
  `runs-agree:hostile-short:1,1,1`, and the test
  `a_run_of_three_stages_that_differs_from_process_to_process_fails_its_own_case_and_no_other` in
  `gym/card-year/tests/proof-matrix.rs`.
- **A wrong prediction for the `rename`** in `attack kills`: open there, caught by `attack barriers`, B-033.
