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
  prints `power cut, control: names not synced: 564 cases, 282 of them with an unsynced effect at stake, 1 refused with NC-E-SINK-SHORT, 1 broke a requirement`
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
  request: the engine resumes there and succeeds, and that approval is not in egress. The inspector's test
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
- Status: not reproduced (failed once in the kill-harness lane's run of the whole package, then passed 25
  repeats; no run directory was kept)
- Claim: none
- Found by: `cargo test -p nc-gym-card`, test `compare_is_refused_while_another_command_works_on_the_directory`
  of `gym/card-year/tests/proof-compare.rs`, revision `a8c676a`
- Reproduce: not reproduced.
- What happened: the test holds `command.lock`, sees `compare` refused with exit 75, drops its handle and expects
  the next `compare` to exit 0. Once, that second `compare` did not.
- Root cause: not proven. The likely one: a lock lasts as long as any copy of its handle, and a child process
  that another test of the same binary was starting at that moment holds a copy until it runs its own program.
  The test closed its handle without unlocking. The card year's own locks unlock before they close
  (`gym/card-year/src/run/lock.rs`), for this reason.
- Fix: `c7a86f3`: the test unlocks before it drops the handle.
- Guard: none; the failure could not be made to happen again, with or without the change.

## B-017 The wall clock of the test machine steps backwards, and cargo then runs stale binaries

- Class: harness
- Status: mitigated (every verification deletes the two crates' build fingerprints first; durations are taken
  from a monotonic clock)
- Claim: every claim that rests on a test run
- Found by: the evidence lane, revision `607cb86`: one false failure and one false pass of its own tests
- Reproduce: on this WSL2 machine under load: sample the wall clock against the monotonic clock for 15 seconds.
  One run showed 3 backward steps, the largest of 36 seconds; the kernel log held 844 lines about it.
- What happened: expected, a test run uses the code as it is. Observed, a source file edited shortly after a
  build can carry an older time than the build's output, cargo takes the output for fresh, and the tests run
  against the previous code. `time` also printed a negative duration for a kill run.
- Root cause: WSL2 corrects the guest's clock by stepping it; cargo decides by file times what to rebuild.
- Fix: none possible in the repository. The verification script used tonight removes
  `target/*/.fingerprint/nc-gym-card-*` before each run, every lane was told to, and the final gate runs from a
  clean build. `card-year measure` reads `CLOCK_MONOTONIC_RAW`.
- Guard: none.

## B-018 The scan that forbids allocation in an operator does not see a call with explicit type arguments

- Class: harness
- Status: open (the operators themselves are clean: 0 allocations in 6,000,000 records, by the inspector's counting
  allocator, which is not in the repository)
- Claim: none of R1 to R10; NC-GYM-CARD-ENGINE-OPS-031 (no operator allocates per record)
- Found by: zero-context inspection of the operators, revision `980cbd5`, with a planted defect
- Reproduce: no command: shown by a plant. Put `let _ = std::env::var_os::<&str>("HOME");` at the top of
  `CardEdge::apply` and run `cargo test --release -p nc-gym-card --test ops`: 92 of 92 passed. The inspector's test
  `chain_equals_model_and_allocates_nothing` (kept outside the repository) failed on the same change.
- What happened: expected, the scan names the unknown call. Observed, it passes, so an operator could allocate, or
  read the environment, for every record unseen.
- Root cause: `called()` in `gym/card-year/tests/ops/declarations.rs` takes the word directly before `(`. In
  `f::<T>(` that is `>`, which gives an empty name, and empty names are dropped.
- Fix: none. The settlement handler is held by a word scan too (NC-GYM-CARD-ENGINE-TICK-013), which does not look
  into the functions it calls; there too an inspector's counting allocator saw 0 allocations.
- Guard: none.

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
  `engine` have lines of their own for it (PROOF-738 and PROOF-753).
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
- Still open: the run log has no repeat of January or of the year with the flag on a program that has this fix.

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
- What happened: expected, the one missing image is made again. Observed, all 32 were: 551 MB in `compare.tmp/`
  and 12.5 s against 3.1 s. For the year the same would be 367 images of 132 MB, about 48 GB inside the run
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
- Status: open (for `clearings_beyond_range`, which no command compares with anything; the design now says so)
- Claim: none of R1 to R10; the reach of `card-year check-stream`
- Found by: zero-context inspection of the world part, revision `84745a5`, with planted counts
- Reproduce: no command: shown by the inspector on the stream `short`: `requests_expected_approved` lowered by 1 with
  `requests_expected_declined` raised by 1, and separately `clearings_beyond_range` raised by 1.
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
  corrects the time (see B-017), so 2 ms of sleep may be 1.8 ms on the raw clock.
- Fix: `d01c99f`: the test asks for at least 1 ms, and reads the clock 20,000 times to see that it never goes back.
- Guard: `gym/card-year/src/proof/probe/tests.rs`: `the_raw_monotonic_clock_advances_and_does_not_go_back`.

## B-041 The fault suites could not see a lost dead letter: their stream had none

- Class: harness
- Status: open (found; a fix is being made on a branch that is not merged)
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
- Fix: (to be filled from the fault round's reports)
- Guard: none yet.

## B-042 The power was never cut in a run that was recovering from a power cut

- Class: harness
- Status: open (found; a fix is being made on a branch that is not merged)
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
- Fix: (to be filled from the fault round's reports)
- Guard: none yet.

## B-043 A fault suite whose list of cases was cut short still passed

- Class: harness
- Status: open (found; a fix is being made on a branch that is not merged)
- Claim: every claim the suites `sim`, `power` and `barriers` are used for
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with planted omissions
- Reproduce: no command: shown by plants in the suites.
- What happened: expected, a suite that leaves out part of its plan fails. Observed, as suites these passed: `sim`
  without 3 of every 5 crashes, `power` without any cut in the second half of the run, `barriers` at `fast` without
  epoch 6 or epoch 9. Tests of the plans notice these. No test noticed `sim` without the two refusals among the flips
  in a run directory (NC-GYM-CARD-PROOF-492).
- Root cause: "planned" is counted from the cases that ran, and the floors are half of the usual counts.
- Fix: (to be filled from the fault round's reports)
- Guard: none yet for the last case.

## B-044 A fault counted as landed when the injector had decided on it, whether or not it had an effect

- Class: harness
- Status: open (found; a fix is being made on a branch that is not merged)
- Claim: every claim the suites `sim`, `power` and `barriers` are used for
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with planted injectors that do nothing
- Reproduce: no command: shown by plants in the injectors.
- What happened: expected, a fault without effect is not counted. Observed, a torn write outside the header that in
  fact writes everything counted as landed and passed `sim` (`fast`, `release`) and `barriers` (`fast`). Stalls of 1 and
  100,000 records that do not stall passed too. In `power` each of three kinds of loss could be switched off alone.
  Other tests catch the torn write and the three kinds; nothing the inspector ran catches the stalls. Injectors that do
  nothing at all for crashes, header tears, flips and whole cuts are caught.
- Root cause: the suites do not look at the file, or at what was lost, after the injection.
- Fix: (to be filled from the fault round's reports)
- Guard: none yet for the stalls.

## B-045 `attack power` could end in a panic instead of a report

- Class: harness
- Status: open (found; a fix is being made on a branch that is not merged)
- Claim: none; the command does not pass, so no verdict is wrong
- Found by: zero-context inspection of the fault suites, revision `84745a5`, with a planted defect
- Reproduce: no command: shown over an engine that skips the sync of the directory (`sync_dir`).
- What happened: expected, exit 1 and the failing case (NC-GYM-CARD-PROOF-415 and 416). Observed, exit 101 and no report.
- Root cause: `offset_of` in `gym/card-year/src/proof/sim/runner.rs` indexes the list of epochs with a number that a
  broken engine can push past its end.
- Fix: (to be filled from the fault round's reports)
- Guard: none yet.

## B-046 `attack barriers` prints the number of its checks as a number of cases

- Class: harness
- Status: open (found; whether the fault round takes it is not known)
- Claim: none; the check is stricter than its requirement, only the text is wrong
- Found by: zero-context inspection of the fault suites, revision `84745a5`
- Reproduce: at `84745a5`,
  `cargo run --release -p nc-gym-card --bin card-year -- attack barriers --scale fast`
  prints `kill landed: evaluated in 659 cases, floor 659` for a run of 331 cases.
- What happened: expected, a number of cases not above the cases run. Observed, the number of kills.
- Root cause: `gym/card-year/src/proof/barriers.rs` counts one evaluation for each kill, and a case can hold two.
- Fix: (to be filled from the fault round's reports)
- Guard: none yet.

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
  commits writes and hashes all 132 MB. In the spike's two pairs of runs, on a busy machine, commits took 102 s of 617 s
  before the change and 42 s after; the whole run showed no gain above the noise, because the settlement handler takes
  most of the time (339 s). All digests were equal, with and without the change.
- What the tests do hold: that what a handler wrote is in the next commit (the test
  `handler_writes_reach_in_place_commits_and_survive_a_restore` in `crates/nanocrick-core/tests/tick_handler.rs`). What
  no test holds is that the whole table is marked, so the engine can depart from the requirement's wording unnoticed.
- Root cause: `crates/nanocrick-core/src/pipeline/exec.rs` calls `mark_all_dirty()` after the handler, because a
  handler's writes bypass the bitmaps of the stages. This is as designed.
- Fix: none in the engine tonight; engine-design.md §8 of the card year, request 3, asks for marking by page.
- Guard: none.

## Surviving mutants

None of the suite's mutants survives. The lane's run of `card-year attack mutants` (release build, 1,241 s on a busy
machine) killed 28 of 28.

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
- **Defects of the engine and the injectors that the fault suites passed**: open, B-041 to B-044.
- **A wrong prediction for the `rename`** in `attack kills`: open there, caught by `attack barriers`, B-033.
