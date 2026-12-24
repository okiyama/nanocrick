---
parent: dst
prefix: NC-DST-SIM
---

# Simulation harness — Leaf LLD (`NC-DST-SIM`)

Parent: `docs/intent/dst/dst-design.md`
Depends on: `NC-CORE-STATE` (the `Storage` seam of state LLD §9, the commit protocol §5, restore §6, `validate_bytes`, `merkle_root`, `image`), `NC-CORE-RT` (`Source`, `Sink`, `Operator`, `TickHandler`, `PipelineBuilder`, partitions, barrier drain §4), `NC-CORE-ABI` (host validation, record forms), `NC-DST-CONF` (SplitMix64, `NC-DST-CONF-010`; the fraud chain rules, `NC-DST-CONF-003`..`008`; the fixture generator), `NC-INGRESS` (the claim-ticket check, for the slab fault only)
Specs: `sim-specs.md`
Targets: `crates/nanocrick-dst/` (lib `nc_dst`; test targets `tests/sim.rs` and `tests/ub.rs`; `RESULTS.md`)

## 1. Context and design philosophy

The engine's crash-safety argument is a list of crash windows (state LLD §5): whatever operation the process dies after, restore finds the previous epoch intact or the new one complete, and a run resumed from it produces the bytes an uninterrupted run would have. A `kill -9` lands at an instant the operating system picks; it cannot tear a header write at byte 37, flip one bit of a trailer leaf, or hold a sink still while poison records pile up behind it. This harness runs the real pipeline in process over storage, a source and sinks it controls, so that each of those faults is a value in a plan.

Principles:

1. **The engine is unmodified.** The harness enters only through the seams `NC-CORE` already exposes: the `Storage` trait of the savepoint store, and the `Source`, `Sink`, `Operator` and `TickHandler` traits of the pipeline. It needs no `fault-inject` build.
2. **One seed per case.** Every random choice of a case derives from the case's seed, and a failing case prints the one line that reproduces it.
3. **An oracle short enough to audit.** The expected state and outputs come from a single-threaded model of the reference chain written from the conformance LLD's rules, small enough to check by eye against `NC-DST-CONF-003`..`008`.
4. **No wall clock decides anything.** Faults are scheduled on operation counts and on the ingress position; wall time only reports a hung run.

## 2. Crate layout

`crates/nanocrick-dst` is the published library `nc_dst` (HLD, Distribution) with two test targets:

- **Library.** `SimWorld`, `SimStorage`, `SimSource`, `SimSink`, `FaultPlan`, the `Oracle`, the case generator and the case runner. It depends on `nanocrick-core` (default features, for the pipeline runner and the store), `nanocrick-abi`, `nanocrick-datagen` (SplitMix64, the fixture generator) and `proptest`. It does not depend on any operator implementation: the case runner takes the chain as a function that builds a fresh `Vec<Box<dyn Operator>>` for each run.
- **`tests/sim.rs`.** The property suite (§7), the torn-header sweep (§6.2), the bit-flip sweeps (§6.3) and the slow-sink cases (§5.2). It runs the native reference chain (`nc_cli::fraud`) through a dev-dependency on `nc-cli` by path; an unpublished path dev-dependency is dropped from the published package, so the library stays publishable.
- **`tests/ub.rs`.** The undefined-behaviour target for `miri` (§8).

## 3. Seeds, cases and the virtual clock

### 3.1 Seeds and cases

- `NC_SIM_SEED`: a `u64`, decimal or `0x`-prefixed hexadecimal, default `42`. `NC_SIM_CASES`: a positive decimal integer, default `64`; the long run sets `1000`. A value that does not parse, or `NC_SIM_CASES=0`, fails the suite before its first case with a message naming the variable.
- **Case seeds.** Case `0` uses `NC_SIM_SEED` itself. Case `i ≥ 1` uses the `i`-th output of `nc_datagen::SplitMix64::new(NC_SIM_SEED)` (`NC-DST-CONF-010`). Because case 0 runs on the base seed unchanged, `NC_SIM_SEED=<seed of case i> NC_SIM_CASES=1` re-runs exactly case `i`.
- **Choices.** A case's SplitMix64, seeded with the case seed, yields four words whose little-endian bytes seed a `proptest` `TestRng` (ChaCha). The case strategy (§7.2) draws its whole value tree from that generator: the stream, the slot count, every run's partition, batch size, ring capacity, ownership and tick settings, and the fault plan. Two executions with the same seed generate the same case.
- **Failure.** A failing case does not stop the suite: the harness runs every remaining case, then shrinks each failed case with `proptest` (its value tree's `simplify` / `complicate`) and reports each as: `nc-dst: case <i> failed: seed <seed> (<seed in hex>)`, the shrunk case's summary, and `reproduce: NC_SIM_SEED=<seed> NC_SIM_CASES=1 cargo test -p nanocrick-dst --test sim <test>`. Failure persistence is off: the harness writes no `proptest-regressions/` file, because the printed seed is the reproduction.
- **Hangs.** Each pipeline run of a case (property, sweep and slow-sink cases) executes on its own thread; if it has not returned 120 s of wall time after it started, the case fails as `hang` with its seed. This is the only use of wall time.

### 3.2 Virtual clock

The engine reads no clock: no wall time reaches a record, a slot or a header (HLD, Non-Goals). The harness therefore measures time in records:

- **Ingress clock `t`.** The `SimSource`'s position: the absolute ingress index of the next record it will hand out. `seek` sets it (restore seeks to the restored `ingress_record_offset`, state LLD §6 step 8, and nothing seeks afterwards), and `pull` advances it by the number of records it returns. Every record counts: data, poison, CHECKPOINT, TICK and END_OF_STREAM.
- **Tick clock.** For a run with a tick handler, the tick id of the last TICK the handler received. The case generator gives every TICK a distinct id, so a tick id names one ingress index; the tick clock is a coarser reading of the ingress clock.
- **Terminal position.** The count of records the terminal stage has consumed is `ingress_index` (runtime LLD §2). The harness reads it exactly where every stage is drained: at a commit, from the `ingress_record_offset` of the header page the commit writes, and at a tick handler call, as the TICK's index plus one.

Two checks tie the clocks to the barrier drain of runtime LLD §4. Stage 0 pulls nothing after a CHECKPOINT (`NC-CORE-RT-021`) or, with a tick handler, a TICK (`NC-CORE-RT-027`) until the terminal stage signals completion, and it pulls at most `batch_size` records per call (the runtime's pull bound, `NC-CORE-RT-084`), so the only records handed out beyond a drain point are those already in the read buffer:

- at the header write of every commit (the in-place header write, or the `write_at` at offset `0` to `X.tmp`), `t − ingress_record_offset < batch_size`;
- at every tick handler call for the TICK at index `i`, `t − (i + 1) < batch_size`.

Stalls (§5.2) are measured on the ingress clock. A stall's timeout is counted in polls of the stalled thread (§5.2), also a virtual unit.

## 4. `SimWorld` and `SimStorage`

`SimWorld` is the persistent world of one case, shared (behind a mutex) by every object the harness hands to a pipeline: the files (a map from path to bytes), the egress and DLQ record vectors, the operation log, the fault plan, a `crashed` flag, and the case's counters (faults injected by kind, bit flips detected).

### 4.1 `SimStorage`

`SimStorage` implements the `Storage` trait of state LLD §9 over the world's files and performs no `std::fs` call. Its results are those `std::fs` gives on the same file state:

- `open` with `Read` or `ReadWrite`, `remove` and the source path of `rename` return `ErrorKind::NotFound` when no file is at the path; `exists` returns `false`. `open` with `CreateTruncate` creates the file or cuts it to zero bytes.
- Bytes that `write_at` beyond the end of a file or a growing `set_len` add are zero; a shrinking `set_len` drops the tail.
- `read_at` past the end returns `ErrorKind::UnexpectedEof`, as `read_exact_at` does.
- `rename(from, to)` replaces any file at `to` with the bytes of `from` and removes `from`, as one operation.
- `sync_data`, `sync_dir` and `start_writeback` change no bytes.

**Durability model.** Every applied operation is durable at once: a crash discards nothing that was applied. The protocol's ordering obligations (data synced before the header, the `.tmp` synced before the rename) are checked from the operation log instead (§4.3).

**Operation log.** Each `Storage` call is one operation. It receives the next operation index of the run (indices restart at `0` in every run) and is appended to the log as `(index, method, path, offset, length)` before the fault plan is consulted and the operation is applied. While the world is crashed a call is refused without an index and without a log entry.

### 4.2 Operation determinism

Every `Storage` operation of a pipeline comes from restore (before any stage thread starts) or from a commit (on the terminal stage's thread), and the committer decides each from its own state, the live table and the header fields (state LLD §9, `NC-CORE-STATE-066`). The operation sequence of a run is therefore a function of the stream, slot count, profile, tick setting and the files present at start, and not of the partition, batch size or ring capacity. The harness checks this per case: the baseline run (§6.1) and an uninterrupted run that differs from it only in taking the case's first-run partition, batch size and ring capacity have identical operation logs, restore operations included (`NC-CORE-STATE-066` covers restore and commit).

Sink calls are not part of the log. A terminal stage pushes once per sub-batch it receives, and in a multi-stage partition the size of a sub-batch depends on how much a ring held when it was read, so the number of `push` calls varies between identical runs.

### 4.3 Commit order from the log

The harness checks the order of every commit in every run from the log, the in-process counterpart of the syscall trace of `NC-DST-CONF-025`:

- **Creation commit** (a `rename(X.tmp, X)`): at least one `write_at` to `X.tmp` precedes the rename; a `sync_data` of `X.tmp` follows the last such write and precedes the rename; a `sync_dir` of `X`'s parent follows the rename and precedes the next `write_at` to any savepoint file.
- **In-place commit** (a `write_at` of 4096 bytes at offset `0` to an existing `B.a` or `B.b`, the header write): a `sync_data` of that file follows every other `write_at` and `set_len` of the commit and precedes the header write, and a `sync_data` of that file follows the header write before the next commit's first write.

### 4.4 Commits, epochs and named points

**Commit attribution.** A commit opens at the first `open` with `ReadWrite` or `CreateTruncate` after restore or after the previous commit closed, and closes at its last durability operation: the `sync_dir` after the rename of a creation commit, or the `sync_data` after the header write of an in-place commit. The harness predicts the epochs a run commits from its stream: the CHECKPOINT records at and after the run's first ingress index that pass host validation (`nc_core::validate::validate`, with the last committed epoch advanced by each), stopping at the configured `stop_at_epoch`. The `k`-th commit of the run is the commit of the `k`-th predicted epoch.

**Named points.** The fault points of the crash harness (`NC-DST-CONF-023`) are defined over the log, so the harness can target them without a `fault-inject` build:

| Point | The operation it names, within the commit of the given epoch |
|---|---|
| `tmp_written` | the `write_at` at offset `0` to `X.tmp` (the header write of a creation commit) |
| `tmp_synced` | the `sync_data` of `X.tmp` |
| `renamed` | the `rename(X.tmp, X)` |
| `dir_synced` | the `sync_dir` after that rename |
| `payload_partial(j)` | the `j`-th `write_at` into the slot region (offsets `4096 ..` the trailer offset) of an in-place commit |
| `header_written` | the header write of an in-place commit |
| `synced` | the `sync_data` after that header write |

## 5. `SimSource` and `SimSink`

### 5.1 `SimSource`

`SimSource` implements `Source` over the case's ingress records, shared read-only between runs. `pull` copies `min(buf.len(), remaining)` records from its position and advances the ingress clock by that count; `seek(i)` sets the position; `len_records` is the record count. It keeps the default `sidecar_offset` and `restore_sidecar`. It records the position of the last `seek` of each run. Restore ends by seeking to the restored `ingress_record_offset` (`0` on a fresh start), after re-reading the barrier record before it, and the pipeline never seeks afterwards, so that position is how the harness observes which epoch restore selected.

### 5.2 `SimSink` and the stall

`SimSink` implements `Sink` over the world's egress or DLQ record vector: `push` appends, `sync` returns the record count, `truncate(n)` keeps the first `n` records, `len_records` returns the count. While the world is crashed, every call returns the simulated-crash error and changes nothing.

**Stall.** A `SlowSink { sink, at_push, ticks: K }` fault holds the `at_push`-th `push` call of a run on that sink (the run's first `push` to that sink is number `1`) inside `push`. The call records `t0 = t` and polls, each poll one `std::thread::yield_now()`, until the first of:

1. `t − t0 ≥ K` (the source handed out `K` records during the stall);
2. the source is exhausted: its position equals its `len_records`;
3. `t` did not change across 10,000 consecutive polls (the pipeline upstream of the sink is saturated).

It then appends the records and returns `Ok`. The stall is a blocking call because the `Sink` trait has no "not now" result: a slow file or network sink behaves exactly this way, and the terminal stage, blocked in `push`, stops draining its input ring.

**Bound.** While a stall lasts, every record the source hands out is held inside the pipeline: in stage 0's read buffer, in a stage's sub-batch or in a ring. The runtime bounds how many records a pipeline holds at once, from the `pull` that returns a record until the terminal stage has disposed of it, as a function of `S`, `ring_capacity` and `batch_size` (`NC-CORE-RT-082`, runtime LLD §8 Characteristics); the harness requires `t − t0` to stay within that bound at the end of every stall. The bound does not depend on `K`: a longer stall cannot make the pipeline hold more. In partition `3` the stalled thread is also the one that pulls, so the stall ends by saturation with `t − t0 = 0`.

**Slow-sink cases.** The slow-sink cases run streams in which at least one data position in eight is a poison record (`status_flag = 0xEE`, dead-lettered by host validation and carried to the terminal stage as a tombstone), so stalls of the DLQ sink and of the egress sink interleave. Each case draws, per run, one to four stalls on either sink with `K` among `1`, `64` and `100,000`, under each partition. The run must return `Ok`, and its egress, DLQ and export bytes must equal those of the case's baseline run (§6.1).

## 6. Faults and their expected outcomes

### 6.1 Fault plan and replay

A `FaultPlan` is a list of `(trigger, fault)`. Triggers: `Op(n)`, the operation with index `n` of the current run; `Point(name, epoch)`, the operation §4.4 names. Faults:

- **`Crash`.** The triggering operation is applied, the world becomes crashed, and the operation returns the simulated-crash error (`io::Error` of kind `Other` carrying `SimCrash`). The process "dies" right after the operation took effect.
- **`TornWrite { at_byte }`.** The trigger must be a `write_at` of more than `at_byte` bytes. Only the first `at_byte` bytes of its buffer are applied; the world becomes crashed and the operation returns the simulated-crash error.
- **`BitFlip { file, byte, bit }`.** Applied by the harness between two runs: `file[byte] ^= 1 << bit`.
- **`SlowSink { sink, at_push, ticks }`.** §5.2.

The store turns the error into `NC-E-IO` (state LLD §9) and the pipeline returns it. The harness recognises a simulated crash by the world's `crashed` flag, never by the error code. A run that panics, or returns an error while the world is not crashed (other than the expected restore failure of §6.3), fails the case.

**Restart.** After a crashed run the harness clears `crashed`, keeps every file and every sink record, appends zero to three records of arbitrary bytes to each sink (the tail an interrupted sink write can leave, which restore truncates), applies any bit flips planned between these runs, and builds a new pipeline, and with it a new `Store`, over the same `SimStorage` files and the same ingress records, with a newly drawn partition (`3`, `2,1` or `1,1,1`), batch size, ring capacity, ownership setting and tick setting. Runs continue until one reaches the end of the stream.

**Firing.** Each `(trigger, fault)` pair of a plan fires at most once in a case; a trigger whose run ends before it is reached does not fire.

**Baseline.** Every scenario (property case, sweep, slow-sink case) first runs its **baseline run**: a fresh world, the scenario's stream, partition `3`, batch size `4096`, ring capacity `1024`, ownership verification off, no tick handler and no `stop_at_epoch`. The baseline's operation log is what the fault plan's `Op(n)` indices and `TornWrite` placements are drawn against, and what the determinism check of §4.2 compares.

**Crash-window guarantee.** When the last run of a faulted scenario reaches the end of the stream, its egress bytes, DLQ bytes and export bytes equal the baseline run's. The **export** of a world is the bytes of the image among `B.a` and `B.b` that `validate_bytes` accepts with the greatest `epoch_id` (the selection of state LLD §6–§7; `savepoint export` itself reads `std::fs` and is outside the seam).

### 6.2 Torn header sweep

The sweep fixture is the `nc_datagen` generator with `G1`'s parameters except `barrier_every = 1000` and `5,000` positions: five epochs, the first two creation commits and epochs 3–5 in-place commits. For each `N` in `{3, 4}` and each `k` in `0..128` and in `{128, 129, 2048, 4095}`, the sweep runs the fixture with `TornWrite { at_byte: k }` on the header write of epoch `N`'s in-place commit, then restarts. That commit's target holds epoch `N − 2`, and the other image epoch `N − 1`.

The expected selection is exact. A header page is valid only when its first 128 bytes are a whole, CRC-correct header, and bytes `128..4095` are zero in the old and the new page alike. So when the target's first 128 bytes after the tear equal the 128-byte header the commit was writing (always for `k ≥ 128`; for `k < 128` only when the old and new headers already agree on bytes `k..127`), the restart restores epoch `N`, whose slots and leaves were synced before the header write; otherwise it restores epoch `N − 1`. Each restarted run then reaches the end of the stream under the crash-window guarantee.

### 6.3 Bit rot

**Exhaustive image sweep.** A committed image of 70 slots, built with `savepoint::image` from a table filled by SplitMix64, has every region of state LLD §4: the header, the header page's zero tail, a slot region with a zero tail (4,480 bytes in a 8,192-byte region), and a trailer with a zero tail (one 32-byte leaf in 4,096 bytes), 16,384 bytes in all. The sweep flips each of its 131,072 bits in turn and requires `validate_bytes` to reject every flipped image (and to accept the unflipped one).

**Through restore.** On the sweep fixture of §6.2, a run stops cleanly at `stop_at_epoch`, the harness flips one seeded bit in one region of an image, and the next run restores; that run draws its partition, batch size, ring capacity, ownership and tick settings as a restart does and sets no `stop_at_epoch`. The regions are the header, the header-page tail, the slot region, the slot tail, the Merkle leaves and the trailer tail, and every row of the table below runs once per region. The harness observes the outcome as the `NcError` that `Pipeline::run` returns, not as a process exit code:

| Images before the flip | Flipped image | Expected restart |
|---|---|---|
| Only one image is valid (stop at epoch 1) | the valid one | `Pipeline::run` returns an `NcError` with code `NC-E-SAVEPOINT-INVALID`; both sinks keep their records, because restore truncates no sink before an image is selected (NC-CORE-STATE, restore storage errors) |
| Epochs `N − 1` and `N` valid (stop at epoch `N ≥ 2`) | the older (`N − 1`) | restores epoch `N` |
| Epochs `N − 1` and `N` valid | the newer (`N`) | restores epoch `N − 1` and re-runs epoch `N` |

When restore selects an image, the run continues to the end of the stream under the crash-window guarantee; after the newer image is flipped, the next commit targets it, finds it invalid (no leaf cache) and rewrites it in full (state LLD §5 step 1). A flip is **detected** when the restart fails with `NC-E-SAVEPOINT-INVALID` or restores an image other than the flipped one; any undetected flip fails the scenario.

**Slab.** With an `NC-INGRESS` coat-check source whose `slab.bin` is held by `SimStorage`, the harness flips one bit inside the blob of a ticket that an alerted egress record carries, between the run and the claim-ticket egress. The claim-ticket egress must send that record to its unclaimed output with the reason `blob_crc_mismatch` (`NC-INGRESS-EGRESS-002`); this leaf only exercises the check, which `NC-INGRESS` defines.

## 7. Differential oracle

### 7.1 The oracle

The oracle is one function which, together with every helper it calls (calls into `nc_core` excluded), is at most 30 lines of `rustfmt`-formatted Rust (comments and blank lines not counted), over a `HashMap<u32, [u8; 64]>` of ACCOUNT slots, applied to the stream in ingress order on one thread:

1. **Host validation is reused.** Each record goes through `nc_core::validate::validate` with the pipeline's layout (`FRAUD_AUTH`), slot count and the oracle's last committed epoch. A rejection appends `(sequence_id, reason)` to the oracle's dead letters.
2. A valid CHECKPOINT sets the last committed epoch to its `sequence_id`; a valid END_OF_STREAM ends the stream; a valid TICK changes nothing.
3. **The rules are re-implemented.** For a valid NORMAL record: `timestamp_ns == 0` appends `(sequence_id, 11)` (`NC-DST-CONF-003`); otherwise the rules of `NC-DST-CONF-004`..`008` are applied to the slot of `domain_id` at the ACCOUNT offsets (`total_spend_cents` `0..7`, `tx_count` `8..15`, `last_timestamp_ns` `16..23`, `last_geo_hash` `24..31`, risk flags at `32`, `33`, `34`, all little-endian, wrapping arithmetic), and an emit appends `sequence_id` to the oracle's alerts. The oracle shares no code with `nc_cli::fraud`, `conformance/operators/` or `SlotRef`.

Validation is reused because the ordered validation contract is `NC-CORE-ABI`'s and already has its own fixtures (`G3`); what the oracle checks is the stateful part, the operators' rules across stages, batches, restores and crashes.

### 7.2 Case strategy

- **Slot count:** a third of cases in `1..=64`, a third in `65..=1024`, a third in `1025..=3000` (one to three Merkle chunks, partial pages).
- **Data records:** `0..=2000` positions. `domain_id` uniform or `Zipf(s=1)` over `0..slot_count` (the rank rule of `NC-DST-CONF-012`), 1% out of range. `primary_value` mostly in `100..20,100`, 1% above `500,000`, 1% negative. `secondary_value` the domain's home geo (`splitmix64_once(domain_id) & 0xFFFF_FFFF`), 2% a travel value. `timestamp_ns` rising by about `500,000` per position, 1% late by `120 s`, 0.5% zero. 2% poison (`0xEE`), 0.5% an invalid status, a corrupted `record_crc32` or a wrong `layout_id`. `CRC_PRESENT` with probability ½ per record, its CRC computed.
- **Control records:** CHECKPOINTs at a mean gap drawn from `{50, 200, 1000}` positions with increasing epochs, 2% of them regressed (`sequence_id` not above the last epoch); 1% valid TICKs with distinct ids. Every stream ends with a valid CHECKPOINT and then END_OF_STREAM, so the final state is committed.
- **Runs:** for the first run and each restart, partition `3`, `2,1` or `1,1,1`; batch size from `{1, 2, 3, 7, 64, 333, 4096}`; ring capacity from `{1, 2, 4, 16, 1024}`; ownership verification on or off; a no-op tick handler or none.
- **Faults:** zero to three `Crash` or `TornWrite` faults, each at `Op(n)` with `n` uniform below the baseline run's operation count (a run that ends before operation `n` is not crashed) or at a `Point` on the run's commit path. A `TornWrite { at_byte }` is placed only at an operation that is, in the baseline run's log, a `write_at` longer than `at_byte`. With probability ¼, one run stops at a drawn `stop_at_epoch` and one seeded bit of one seeded region of a valid image is flipped, under the rules of §6.3.

### 7.3 Assertions

After the last run of a case:

- the `sequence_id`s of the final egress records, in order, equal the oracle's alerts, and every egress record has `status_flag = 0x02`;
- the `(sequence_id, dlq_reason)` pairs of the final DLQ records, in order, equal the oracle's dead letters;
- for every `domain_id` below the slot count, slot `domain_id` of the export's slot region equals the oracle's slot, or 64 zero bytes when the oracle never touched it;
- the export header's `state_root` equals `nc_core::savepoint::merkle_root` over the oracle's slot array (`slot_count × 64` bytes);
- the crash-window guarantee of §6.1, the drain checks of §3.2, the order checks of §4.3 and the determinism check of §4.2 hold.

### 7.4 Marking tick handlers

A tick handler that marks the pages it writes (`MarkingTickHandler`, runtime LLD §4) must commit what a handler of the other kind commits when every page is marked. A page it changed and nobody marked would be absent from an image, and the oracle has no tick handler to miss it with. The **marking suite** therefore compares the engine with itself, over the same case seeds as the property suite (§3.1). Its cases are **marking cases**; those of §7.2 are **property cases**.

- **Case.** The stream of §7.2 with other sizes, chosen so that commits are many and leave pages out: up to 1,200 positions, a mean gap of 20 or 50 positions between CHECKPOINTs, valid TICKs at 5% of positions, and a slot count of 1 to 64 in one case of eight, 65 to 1,024 in two and 1,025 to 6,000 in five. The settings of the first run and of each restart are those of §7.2 without the no-op tick handler. A case also has a handler seed and one to three `Crash` or `TornWrite` faults. It has no bit flip and no comparison with the oracle or with the baseline of §6.1.
- **The handler.** One function of the handler seed, the tick id and the table's bytes, written over the operations that `StateTable` and `MarkingTable` share, so that the same code is registered as either kind. A quarter of the TICKs do no step. The others do one to eight steps, each on a drawn slot and of a drawn kind: read it; take it for writing and change nothing; set one field; store a whole view; or write 64 bytes through `write_slot`. What a step writes is drawn and mixed with the bytes it read. One TICK in sixteen ends with a `load` of a table that differs from the live one in one slot.
- **Every barrier.** The case runs once with the handler registered through `tick_handler`, the **reference run**, and once through `marking_tick_handler`, both over a fresh world with the settings of the case's first run. At the end of every commit the harness keeps the epoch and the content of the file committed. The two runs must have made the same commits, to the same files, with equal contents, and equal egress and DLQ at the end.
- **Crashes and restores.** The marking handler runs again over a fresh world under the fault plan, restarted as in §6.1 with new settings and the same handler. `Op(n)` and `TornWrite` faults are drawn against the operation log of the marking run without faults. Every image these runs commit must equal the reference run's image of the same epoch, and after the last run egress, DLQ and export must equal the reference run's.
- **The checks of every run.** The time limit (§3.1), the drain checks (§3.2) and the order checks (§4.3) hold for each run of a marking case, and a failed case is shrunk and reported like a property case.
- **The suite looks where a mark can be missing.** Most pages are written for more than one reason: the first commit to a file writes all of them, and a page a record or another step marked is written whatever the step in question did. The harness therefore counts, in the marking run without faults, the commits that leave a page out, and for each kind of step that writes, the commits that would lack a change if that kind did not mark. A suite of the default size or more fails when a count is too low; a smaller one, such as the reproduction of one case, does not check them.
- **The suite can fail.** Two defective handlers write to the live table without a mark, by way of a pointer from `SlotRef::as_ptr` of another slot. One does so between the second and the third commit of a run, and the comparison without faults must report the third image. The other does so only after a restart, and the comparison under faults must report it.

## 8. Undefined-behaviour target (`miri`)

`tests/ub.rs` runs under `cargo +nightly miri test -p nanocrick-dst --test ub` with miri's default isolation: no file system, no environment variables, no host clock in any assertion. It covers the code where `unsafe` and raw memory live:

- `bytemuck` casts of `WireRecord`, `StateSlot` and `SavepointHeader` to and from byte arrays, aligned and through `pod_read_unaligned`;
- a single-stage pipeline over `SimStorage`, `SimSource` and `SimSink` whose test operator uses every `SlotRef` accessor (`load`, `store`, `update`, the typed getters and setters at odd offsets, `as_ptr`);
- a `1,1,1` pipeline with ring capacities `1` and `2`, so three stage threads park and unpark on full and empty rings under miri's scheduler and data-race detector.

The target calls the pipelines directly, without the case runner and its wall-time hang check (§3.1). Under `cfg(miri)` it uses at most 64 slots and 256 records, so Merkle hashing stays on the calling thread (state LLD §5, *Hashing threads*) and the interpreter finishes. The target needs no cargo feature: `cfg(miri)` is set by miri itself. Where the nightly `miri` component is not installed, the target is reported unavailable; it still runs as an ordinary test under `cargo test`.

## 9. Reporting

`cargo test -p nanocrick-dst` runs the short suite: the property suite and the marking suite (§7.4) with `NC_SIM_CASES` cases each, the torn-header sweep, both bit-flip sweeps, the slow-sink cases and the `ub` target natively. The long suite is `NC_SIM_CASES=1000 cargo test -p nanocrick-dst --release --test sim`.

With `NC_SIM_RESULTS=1`, the property suite, after running every case, appends one line to `crates/nanocrick-dst/RESULTS.md`:

```
<cases> cases, seed <NC_SIM_SEED>, faults <crashes> crash / <torn> torn / <flips> flip / <stalls> stall, detected <detected>/<flips>, mismatches <failed cases>, <platform>, <wall> s
```

`<platform>` is `WSL2` when `/proc/version` names Microsoft and `native Linux` otherwise. The file is a log of measured runs; requirements never quote it (AGENTS.md invariant 8). Without `NC_SIM_RESULTS=1` the suite writes no file.

## 10. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Slow sink | Block inside `push` until the stall ends (§5.2) | A `Sink::push` result such as `SinkFull` that the terminal stage retries | Blocking is how a real slow sink behaves and needs no change to the `Sink` trait or the terminal stage; a retry result would add a code path that only the harness exercises. |
| Stall duration | Records the source hands out (`K` on the ingress clock), ended early by source exhaustion or 10,000 polls without progress | A count of yields of the stalled thread; wall time | The ingress clock is the harness's only time and measures exactly how much the pipeline buffered; the poll limit ends a stall that cannot progress (partition `3`, full rings) without letting wall time decide an outcome. |
| Host validation in the oracle | Reuse `nc_core::validate::validate` | Re-implement the ordered status, CRC, reserved-byte, layout, domain and barrier checks | Validation is a pure, ordered function with its own golden fixture (`G3`); a second copy would double the oracle past 30 lines and test validation twice. What only a differential test can check is the stateful chain across stages, restores and crashes. |
| Merkle root in the oracle | Reuse `merkle_root` over the oracle's array | Re-implement the tree | The tree has known-answer vectors (state LLD §9 table); the oracle comparison targets slot contents, which the root then summarises. |
| Proof that a marking tick handler's pages all reach the savepoint | The engine against itself: the same handler registered as either kind, both images compared after every commit | The oracle; the final export alone | The oracle models no handler, and marking the whole table is the behaviour that cannot miss a page. An image that lacks a page is repaired when a later epoch marks the page again, so the end of a run can hide what a barrier in the middle had wrong. |
| Floors of the marking suite | Checked in a run of the default number of cases or more | Checked in every run; not checked | They speak of the suite's reach, which one case cannot have: a floor on every run would fail each reproduction of a single seed, and without one the suite could grow blind in silence. |
| Storage under test | In-memory `SimStorage` behind the `Storage` trait | Real files on `tmpfs` | Memory lets a write tear at any byte and a bit flip between runs without root, mounts or a Linux-only file system, keeps cases fast and deterministic, and runs under miri isolation. `tmpfs` cannot tear a `pwrite` at a chosen byte. |
| Durability model | Every applied operation is durable; ordering checked from the log | Discarding writes not followed by `sync_data` at a crash | The ordering obligations are checked directly (§4.3) and by the syscall trace; a lossy model is listed under deferred decisions. |
| Fault triggers | Storage operation index and named points over the log | Counting sink calls too; the `fault-inject` hooks | Sink call counts vary between identical multi-stage runs (§4.2); storage operation sequences do not. The `fault-inject` hooks kill the process and need a separate build. |
| Seeds and cases | `NC_SIM_SEED`, `NC_SIM_CASES`, case seeds from SplitMix64 feeding proptest's generator, no regression files | A `proptest` config file; `proptest-regressions/` files; a hand-written generator without shrinking | One printed seed reproduces a case from the command line; regression files would be a second, unreviewed source of cases. Seeding proptest from SplitMix64 keeps its shrinking. |
| Torn header coverage | Every byte offset `0..128` plus four offsets beyond, for two in-place epochs | A random sample of offsets | 128 offsets are cheap (seconds) and cover every header field boundary, the CRC bytes included; the four beyond show that a header complete in its first 128 bytes is accepted. |
| Bit-flip coverage | Every bit of a 16 KiB image holding every region; seeded flips through restore | Sampled bits of a large image | An exhaustive sweep is a proof for that image, cheap at 16 KiB; restore scenarios cover selection, which a sweep of `validate_bytes` alone does not. |
| Two comparisons per case | Crash-window (faulted run vs. uninterrupted engine run) and oracle (engine vs. model) | Oracle only | The baseline catches any byte difference in egress, DLQ and export, including fields the oracle does not model; the oracle catches errors the engine would make identically with and without faults. |
| `miri` scope | `cfg(miri)` shrinks sizes; single- and three-stage pipelines both run | A `miri` cargo feature restricting the target to the single-stage path | The SPSC ring is the code most likely to hold a data race, and miri's race detector only sees it with stage threads running; miri sets `cfg(miri)` itself, so a feature adds nothing. |
| Operator chain of the library | Passed in by the caller; the tests use `nc_cli::fraud` through a path dev-dependency | Depending on `nc-cli` | `nc-cli` is unpublished; a published crate cannot depend on it, and the library is useful with any chain. |

## 11. Open questions and deferred decisions

1. `[D]` **Lossy durability.** A `SimStorage` mode in which a crash discards every write to a file not followed by that file's `sync_data`, so the replay itself, not only the log check, proves the sync order.
2. **Slab fault.** Depends on `NC-INGRESS` holding `slab.bin` behind the `Storage` trait in the claim-ticket egress as well as in the adapter.

## References

- `docs/intent/core/state/state-design.md` §4 (file format), §5 (commit, crash windows), §6 (restore), §7 (export), §9 (storage seam)
- `docs/intent/core/runtime/runtime-design.md` §2 (stages, rings), §3 (determinism), §4 (barriers, ticks), §5 (sources and sinks)
- `docs/intent/dst/conformance/conformance-design.md` §3.2 (fraud rules), §4.1 (SplitMix64), §6.2 (named fault points)
- `docs/intent/ingress/ingress-design.md` §6 (claim-ticket egress)
