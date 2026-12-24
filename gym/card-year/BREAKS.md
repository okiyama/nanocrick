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
  prints `n4-whole raw: ok, 1 of 1 checks held`
  `cargo run --release -p nc-gym-card --bin card-year -- attack engine --case n4-trimmed`
  prints `n4-trimmed raw: ok, 1 of 1 checks held`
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
  prints `n9-amount raw: ok, 2 of 2 checks held`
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
  prints `n10 raw: ok, 2 of 2 checks held`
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
  prints `n12 raw: ok, 1 of 1 checks held`
  What the case does: in a stream whose first CHECKPOINT stands directly before its first TICK, stop after
  that commit (offset 25) and start again; the bare engine resumes from the untagged image and runs to the
  end, on the same stream. This is engine attack N12.
- What happened: not observed on the bare engine yet. By construction the run tag is written into state at the
  first accepted TICK, so an image committed before it holds none, and the bare engine would resume from it on
  any stream whose barrier fits, as in B-002. Until N12 has run this entry describes a hole in the guard, not
  an observation.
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
  The model itself is not in the repository until `card-year attack power` is. Not tested on a real power loss.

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
- Fix: `b98cb7b`. `card-year run` itself still takes `command.lock`, and `--fresh` removes results, through the
  path as given; that part is not closed yet.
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

## Surviving mutants

- **M-RUN-NO-IMAGE** (NC-GYM-CARD-PROOF-426), found by the first run of the mutant suite at `2c4b5dd`, 21 of 22
  mutants killed: with the "no valid image" check of `gym/card-year/src/proof/run_cmd.rs` disabled, every test
  of the fast tier passes. Its named test, `a_run_after_which_no_image_exists…` in `tests/proof-core`, uses a
  stream that also fails its barrier count, so its exit 1 does not prove this check. Status: open; the test is
  being changed so that only this check can fail it.
