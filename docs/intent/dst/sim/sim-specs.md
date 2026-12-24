# Simulation harness — EARS Specs (`NC-DST-SIM`)

Design: `sim-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Seeds, Cases, Clock and Reporting (`-RUN-`)

- [x] **NC-DST-SIM-RUN-001** — The harness shall read `NC_SIM_SEED` as a `u64` in decimal or `0x`-prefixed hexadecimal, and use `42` when the variable is unset.
- [x] **NC-DST-SIM-RUN-002** — The harness shall read `NC_SIM_CASES` as a positive decimal integer, and use `64` when the variable is unset.
- [x] **NC-DST-SIM-RUN-003** — If `NC_SIM_SEED` or `NC_SIM_CASES` is set to a value that does not parse, or `NC_SIM_CASES` is `0`, then the harness shall fail before running any case with a message naming the variable.
- [x] **NC-DST-SIM-RUN-004** — The harness shall run case `0` with `NC_SIM_SEED` as its seed and case `i ≥ 1` with the `i`-th output of the SplitMix64 generator of `NC-DST-CONF-010` seeded with `NC_SIM_SEED`.
- [x] **NC-DST-SIM-RUN-005** — The harness shall derive every random choice of a case (stream, slot count, each run's partition, batch size, ring capacity, ownership and tick settings, and the fault plan) from the case's seed alone, so that two executions with the same seed generate the same case.
- [x] **NC-DST-SIM-RUN-006** — After the last case of a suite has run, the harness shall report each failed case, after shrinking it, with the case's index, its seed in decimal and hexadecimal, and a reproduction line beginning `NC_SIM_SEED=<seed> NC_SIM_CASES=1`.
- [x] **NC-DST-SIM-RUN-007** — The harness shall run its `proptest` strategies with failure persistence disabled, writing no `proptest-regressions/` file.
- [x] **NC-DST-SIM-RUN-008** — If a pipeline run of a case has not returned 120 s of wall time after it started, then the harness shall fail the case as `hang` and print its seed.
- [x] **NC-DST-SIM-RUN-009** — Where `NC_SIM_RESULTS=1` is set, when the property suite has run every case and reported every failed case, the harness shall append to `crates/nanocrick-dst/RESULTS.md` one line giving the case count, `NC_SIM_SEED`, the faults injected by kind, the bit flips detected, the failed case count, the platform and the wall time (`sim-design.md` §9).
- [x] **NC-DST-SIM-RUN-010** — When a commit writes its header page through `SimStorage` (the in-place header write, or the `write_at` at offset `0` to `X.tmp`), the harness shall require the ingress clock minus that header's `ingress_record_offset` to be less than the run's `batch_size` (the barrier pause of `NC-CORE-RT-021` and the runtime's pull bound, `NC-CORE-RT-084`).
- [x] **NC-DST-SIM-RUN-011** — When the tick handler of a run is called for the TICK at ingress index `i`, the harness shall require the ingress clock minus `i + 1` to be less than the run's `batch_size` (the TICK drain point of `NC-CORE-RT-027` and the runtime's pull bound, `NC-CORE-RT-084`).
- [x] **NC-DST-SIM-RUN-012** — When a case fails, the harness shall run every remaining case of the suite before reporting any failure.

## Storage, Source and Sinks (`-STOR-`)

- [x] **NC-DST-SIM-STOR-001** — `SimStorage` shall implement the `Storage` trait of `state-design.md` §9 over files held in memory by the case's `SimWorld`, without calling `std::fs`.
- [x] **NC-DST-SIM-STOR-002** — `SimStorage` shall return `ErrorKind::NotFound` from `open` in `Read` or `ReadWrite` mode, from `remove` and from `rename` when no file exists at the path (the source path for `rename`).
- [x] **NC-DST-SIM-STOR-003** — `SimStorage` shall set to zero every byte that a `write_at` beyond the end of a file or a growing `set_len` adds to the file.
- [x] **NC-DST-SIM-STOR-004** — When `SimStorage` applies `rename(from, to)`, it shall replace any file at `to` with the bytes of `from` and remove `from` within that one operation.
- [x] **NC-DST-SIM-STOR-005** — `SimStorage` shall keep the effect of every applied operation across a simulated crash.
- [x] **NC-DST-SIM-STOR-006** — While the world is not crashed, `SimStorage` shall give each `Storage` call the next operation index of the run, starting at `0` in every run, and append `(index, method, path, offset, length)` to the world's operation log before applying the call.
- [x] **NC-DST-SIM-STOR-007** — `SimSource` shall implement `Source` over the case's ingress records, returning from each `pull` the next `min(buf.len(), remaining)` records and advancing its position, the ingress clock, by that count.
- [x] **NC-DST-SIM-STOR-008** — `SimSource` shall record the position of the last `seek` of each run, from which the harness reads the `ingress_record_offset` that restore selected.
- [x] **NC-DST-SIM-STOR-009** — `SimSink` shall implement `Sink` over the world's egress or DLQ record vector, where `push` appends, `sync` and `len_records` return the record count, and `truncate(n)` keeps the first `n` records.
- [x] **NC-DST-SIM-STOR-010** — While the world is crashed, `SimStorage` and `SimSink` shall apply no operation and return the simulated-crash error from every call.
- [x] **NC-DST-SIM-STOR-011** — For every creation commit that a run completed (a `rename(X.tmp, X)` in the run's operation log whose commit the run did not crash within), the harness shall require a `write_at` to `X.tmp` before the rename, a `sync_data` of `X.tmp` after the last such write and before the rename, and a `sync_dir` of `X`'s parent after the rename and before the next `write_at` to any savepoint file.
- [x] **NC-DST-SIM-STOR-012** — For every in-place commit that a run completed (its header write, a 4096-byte `write_at` at offset `0` to an existing `B.a` or `B.b`, is in the run's operation log and the run did not crash within the commit), the harness shall require a `sync_data` of that file after every other `write_at` and `set_len` of the commit and before the header write, and a `sync_data` of that file after the header write and before the next commit's first write.
- [x] **NC-DST-SIM-STOR-013** — For each case, the harness shall require the operation log of the baseline run (`NC-DST-SIM-FAULT-026`) to equal the operation log of an uninterrupted run that differs from it only in taking the case's first-run partition, batch size and ring capacity (`NC-CORE-STATE-066`, which covers restore and commit).
- [x] **NC-DST-SIM-STOR-014** — `SimStorage`'s `sync_data`, `sync_dir` and `start_writeback` shall change no byte of any file.
- [x] **NC-DST-SIM-STOR-015** — If a `read_at` on `SimStorage` reaches past the end of the file, then `SimStorage` shall return `ErrorKind::UnexpectedEof`.
- [x] **NC-DST-SIM-STOR-016** — When `SimStorage` applies `open` in `CreateTruncate` mode, it shall create an empty file at the path or cut the existing file there to zero bytes.
- [x] **NC-DST-SIM-STOR-017** — While the world is crashed, `SimStorage` shall give a call no operation index and append nothing to the operation log.

## Faults and Replay (`-FAULT-`)

- [x] **NC-DST-SIM-FAULT-001** — When the operation matching a `Crash` trigger is applied, `SimStorage` shall mark the world crashed and return the simulated-crash error from that operation.
- [x] **NC-DST-SIM-FAULT-002** — When a `TornWrite { at_byte }` trigger matches a `write_at` of more than `at_byte` bytes, `SimStorage` shall apply only the first `at_byte` bytes of the buffer, mark the world crashed and return the simulated-crash error.
- [x] **NC-DST-SIM-FAULT-003** — The harness shall match a trigger `Op(n)` to the operation with index `n` of the current run, whose operation indices restart at `0`, and a trigger `Point(name, epoch)` to the operation that `sim-design.md` §4.4 names within the commit it attributes to `epoch`.
- [x] **NC-DST-SIM-FAULT-004** — If a pipeline run panics, or returns an error while the world is not crashed and the scenario expects no restore failure, then the harness shall fail the case.
- [x] **NC-DST-SIM-FAULT-005** — When a run ends with the world crashed, the harness shall clear the crashed flag and build a new pipeline, and with it a new `Store`, over the same `SimStorage` files and ingress records, with a newly drawn partition, batch size, ring capacity, ownership setting and, except in a marking case (`NC-DST-SIM-ORACLE-016`), tick setting.
- [x] **NC-DST-SIM-FAULT-006** — Before each restart after a crash, the harness shall append between zero and three records of arbitrary bytes to each `SimSink`.
- [x] **NC-DST-SIM-FAULT-007** — When the last run of a faulted scenario reaches the end of its stream, the harness shall require its egress bytes, DLQ bytes and export bytes to equal those of the scenario's baseline run (`NC-DST-SIM-FAULT-026`).
- [x] **NC-DST-SIM-FAULT-008** — The harness shall take a world's export as the bytes of the image among `B.a` and `B.b` that `validate_bytes` accepts with the greatest `epoch_id`.
- [x] **NC-DST-SIM-FAULT-009** — The torn-header sweep shall, for each epoch `N` in `{3, 4}` of its fixture and each `k` in `0..128` and in `{128, 129, 2048, 4095}`, tear the header write of epoch `N`'s in-place commit at byte `k` and restart.
- [x] **NC-DST-SIM-FAULT-010** — When a torn-header restart begins and the target's first 128 bytes differ from the header that the torn commit was writing, restore shall select epoch `N − 1`.
- [x] **NC-DST-SIM-FAULT-011** — When a torn-header restart begins and the target's first 128 bytes equal the header that the torn commit was writing, restore shall select epoch `N`.
- [x] **NC-DST-SIM-FAULT-012** — The image bit-flip sweep shall flip, one at a time, every bit of a committed 70-slot image built by `savepoint::image`, and require `validate_bytes` to reject every flipped image and to accept the unflipped one.
- [x] **NC-DST-SIM-FAULT-013** — If the harness flips one bit of the only image that `validate_bytes` accepts, then the next run's `Pipeline::run` shall return an `NcError` whose `code` is `NC-E-SAVEPOINT-INVALID`.
- [x] **NC-DST-SIM-FAULT-014** — If the next run's `Pipeline::run` returns `NC-E-SAVEPOINT-INVALID` after a bit flip, then the harness shall require both sinks to hold the records they held before that run, since restore truncates no sink before an image is selected (`NC-CORE-STATE-076`).
- [x] **NC-DST-SIM-FAULT-015** — When two images are valid and the harness flips one bit of the image with the smaller `epoch_id`, the next run shall restore the image with the greater `epoch_id`.
- [x] **NC-DST-SIM-FAULT-016** — When two images are valid and the harness flips one bit of the image with the greater `epoch_id`, the next run shall restore the image with the smaller `epoch_id`.
- [x] **NC-DST-SIM-FAULT-017** — If a run after a bit flip neither fails with `NC-E-SAVEPOINT-INVALID` nor restores an image other than the flipped one, then the harness shall fail the scenario as an undetected flip.
- [x] **NC-DST-SIM-FAULT-018** — Where the pipeline's source is the `NC-INGRESS` coat-check adapter over `SimStorage`, when the harness flips one bit inside the blob of a ticket that an alerted egress record carries, the harness shall require the claim-ticket egress to send that record to its unclaimed output with reason `blob_crc_mismatch` (`NC-INGRESS-EGRESS-002`).
- [x] **NC-DST-SIM-FAULT-019** — When a `SlowSink { sink, at_push, ticks: K }` fault matches the `at_push`-th `push` of a run to that sink, counting the run's first `push` to that sink as `1`, `SimSink` shall return from that `push` only after the ingress clock has advanced `K` records, the source's position equals its `len_records`, or the ingress clock has not changed across 10,000 consecutive polls, each poll being one `std::thread::yield_now()`.
- [x] **NC-DST-SIM-FAULT-020** — When a stall of a run with `S` stages ends, the harness shall require the ingress clock to have advanced during the stall by at most the bound `NC-CORE-RT-082` states for `S` stages, `ring_capacity` and `batch_size`.
- [x] **NC-DST-SIM-FAULT-021** — The slow-sink cases shall run streams with at least one poison record (`0xEE`) in every eight data positions under each of the partitions `3`, `2,1` and `1,1,1`, with one to four stalls per run on the egress or DLQ sink and `K` in `{1, 64, 100000}`, and require each run to return `Ok` with egress, DLQ and export bytes equal to the case's baseline run's (`NC-DST-SIM-FAULT-026`).
- [x] **NC-DST-SIM-FAULT-022** — The case generator shall draw for each property case zero to three `Crash` or `TornWrite` faults, each at `Op(n)` with `n` below the baseline run's operation count or at a `Point` on the run's commit path.
- [x] **NC-DST-SIM-FAULT-023** — The harness shall fire each `(trigger, fault)` pair of a case's plan at most once in that case.
- [x] **NC-DST-SIM-FAULT-024** — The case generator shall place a `TornWrite { at_byte }` fault only at an operation that is, in the baseline run's operation log, a `write_at` whose length exceeds `at_byte`.
- [x] **NC-DST-SIM-FAULT-025** — The case generator shall, with probability ¼ per property case, end one run at a drawn `stop_at_epoch` and then flip one seeded bit in one seeded region (header, header-page tail, slot region, slot tail, Merkle leaves, trailer tail) of a valid image.
- [x] **NC-DST-SIM-FAULT-026** — The harness shall run each scenario's baseline over a fresh world, over the scenario's stream, with partition `3`, batch size `4096`, ring capacity `1024`, ownership verification off, no tick handler and no `stop_at_epoch`.
- [x] **NC-DST-SIM-FAULT-027** — The restore bit-flip scenarios shall run the sweep fixture of `sim-design.md` §6.2, and for each row of the table in `sim-design.md` §6.3 flip one seeded bit in each of the regions header, header-page tail, slot region, slot tail, Merkle leaves and trailer tail, one region per scenario.
- [x] **NC-DST-SIM-FAULT-028** — When the harness starts the run after a bit flip, it shall draw that run's partition, batch size, ring capacity, ownership setting and tick setting as for a restart, and set no `stop_at_epoch`.

## Differential Oracle (`-ORACLE-`)

- [x] **NC-DST-SIM-ORACLE-001** — The oracle shall be a single-threaded function over a `HashMap<u32, [u8; 64]>` of ACCOUNT slots whose source, together with every helper it calls and excluding calls into `nc_core`, is at most 30 lines of `rustfmt`-formatted Rust excluding comments and blank lines.
- [x] **NC-DST-SIM-ORACLE-002** — The oracle shall decide host dead-lettering by calling `nc_core::validate::validate` on each record with layout `FRAUD_AUTH`, the case's slot count and its last committed epoch, recording each rejection as `(sequence_id, reason)`.
- [x] **NC-DST-SIM-ORACLE-003** — When a CHECKPOINT passes validation, the oracle shall set its last committed epoch to the record's `sequence_id`.
- [x] **NC-DST-SIM-ORACLE-004** — When an END_OF_STREAM passes validation, the oracle shall stop reading the stream.
- [x] **NC-DST-SIM-ORACLE-005** — The oracle shall apply the rules of `NC-DST-CONF-003` through `NC-DST-CONF-008` to each valid NORMAL record at the ACCOUNT slot offsets of `sim-design.md` §7.1, with no code shared with `nc_cli::fraud`, `conformance/operators/` or `SlotRef`.
- [x] **NC-DST-SIM-ORACLE-006** — The case generator shall draw data records with uniform and `Zipf(s=1)` domain ids, out-of-range domain ids, amounts above `500,000` and below zero, travel geo values, late and zero timestamps, poison records, invalid statuses, corrupted CRCs and wrong layout ids, at the rates of `sim-design.md` §7.2.
- [x] **NC-DST-SIM-ORACLE-007** — The case generator shall end every stream with a valid CHECKPOINT followed by an END_OF_STREAM, after CHECKPOINTs at increasing epochs (some regressed) and valid TICKs with distinct ids at the rates of `sim-design.md` §7.2.
- [x] **NC-DST-SIM-ORACLE-008** — The case generator shall draw, for the first run and for each restart, a partition from `{3, "2,1", "1,1,1"}`, a batch size from `{1, 2, 3, 7, 64, 333, 4096}`, a ring capacity from `{1, 2, 4, 16, 1024}`, ownership verification on or off, and a no-op tick handler or none.
- [x] **NC-DST-SIM-ORACLE-009** — After a case's last run, the harness shall require the `sequence_id`s of the egress records, in order, to equal the oracle's alerts.
- [x] **NC-DST-SIM-ORACLE-010** — After a case's last run, the harness shall require the `(sequence_id, dlq_reason)` pairs of the DLQ records, in order, to equal the oracle's dead letters.
- [x] **NC-DST-SIM-ORACLE-011** — After a case's last run, the harness shall require every slot of the export's slot region to equal the oracle's slot for that `domain_id`, or 64 zero bytes for a `domain_id` the oracle never touched.
- [x] **NC-DST-SIM-ORACLE-012** — After a case's last run, the harness shall require the export header's `state_root` to equal `nc_core::savepoint::merkle_root` over the oracle's `slot_count × 64`-byte slot array.
- [x] **NC-DST-SIM-ORACLE-013** — After a case's last run, the harness shall require every egress record to carry `status_flag = 0x02` (`ALERT`).

- [ ] **NC-DST-SIM-ORACLE-014** — The marking suite shall run one marking case (`sim-design.md` §7.4) for each case seed of the property suite, drawn from that seed alone.
- [ ] **NC-DST-SIM-ORACLE-015** — In each marking case, the harness shall require the run whose handler is registered through `marking_tick_handler` and the run whose same handler is registered through `tick_handler`, both over a fresh world, with the same stream and settings and without faults, to make the same number of commits and to hold equal bytes in `B.a` and equal bytes in `B.b` at the end of each.
- [ ] **NC-DST-SIM-ORACLE-016** — In each marking case, the harness shall require egress, DLQ and export of a run with the `marking_tick_handler` under one to three `Crash` or `TornWrite` faults, restarted until it reaches the end of the stream with new settings and the same handler, to equal those of the case's fault-free run with the `tick_handler`.
- [ ] **NC-DST-SIM-ORACLE-017** — The handler of a marking case shall draw its steps from the case's handler seed, the tick id and the table's bytes, and over the suite's default cases shall make each step kind of `sim-design.md` §7.4 (a read, a slot taken and left unchanged, a field setter, a whole-view store, `write_slot`, `load`, no step) at least once.
- [ ] **NC-DST-SIM-ORACLE-018** — When a marking case is run with a handler that changes a slot byte on a page that neither it nor a dispatched record marks before the next commit, the harness shall report the case as failed.

## Undefined Behaviour (`-UB-`)

- [x] **NC-DST-SIM-UB-001** — The `ub` test target (`crates/nanocrick-dst/tests/ub.rs`) shall make no file-system, environment-variable or host-clock access, so that it runs under miri's default isolation.
- [x] **NC-DST-SIM-UB-002** — The `ub` test target shall cast `WireRecord`, `StateSlot` and `SavepointHeader` to and from byte arrays with `bytemuck`, both aligned and through `pod_read_unaligned`.
- [x] **NC-DST-SIM-UB-003** — The `ub` test target shall run a single-stage pipeline over `SimStorage`, `SimSource` and `SimSink` whose operator calls every `SlotRef` accessor, including typed accessors at odd offsets and `as_ptr`.
- [x] **NC-DST-SIM-UB-004** — The `ub` test target shall run a `1,1,1` pipeline over `SimStorage`, `SimSource` and `SimSink` with ring capacity `1` and with ring capacity `2`.
- [x] **NC-DST-SIM-UB-005** — While compiled under `cfg(miri)`, the `ub` test target shall use at most 64 slots and 256 records per pipeline.
- [x] **NC-DST-SIM-UB-006** — `cargo +nightly miri test -p nanocrick-dst --test ub` shall pass with no undefined-behaviour or data-race report.
