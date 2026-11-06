---
parent: gym
prefix: NC-GYM-FRAUD
---

# fraud-velocity — Fraud Velocity Benchmark Harness (`NC-GYM-FRAUD`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`, `NC-DST-CONF`
Specs: `fraud-velocity-specs.md`
Targets: `gym/fraud-velocity/`

## 1. Benchmark harness over the reference fraud chain

`gym/fraud-velocity/` contains the benchmark harness and `RESULTS.md` for the three-operator reference fraud chain (`fraud.spend,fraud.velocity,fraud.geo`, `conformance-design.md` §3) over fixtures from the SplitMix64 generator (`conformance-design.md` §4). It measures one runtime, `nc-rust` (`crates/nanocrick-cli`), in its two operator implementations: `--operator-impl native` (the Rust operators) and `--operator-impl c-ffi` (the C reference operators of `conformance/operators/`).

- **Benchmark scale**: `slot_count = 1,000,000` accounts (64 MiB live state, `64,036,864`-byte savepoint files), configurable record count (default `10,000,000` records, `barrier_every = 250,000`), under both `--dist uniform` and `--dist zipf` (Fisher–Yates-permuted `Zipf(s=1)`).
- **Cross-topology evaluation**: `nc-rust` in both operator implementations over partitions `3` (one stage), `2,1` (two stages) and `1,1,1` (three stages), with `--verify-ownership` omitted during timing runs; every cell of a generated fixture must produce `egress.bin`, `dlq.bin` and `savepoint export` digests equal to those of the baseline cell (`nc-rust --operator-impl native --partition 3`) (`NC-GYM-FRAUD-001`, `NC-GYM-FRAUD-002`).
- **Topological upgrade** (§1.3): a savepoint committed by the one-stage pipeline restores into a three-stage pipeline, and into a pipeline with one more operator that claims slack bytes, with its resume time recorded.
- **`[D]` Windowed velocity comparison**: benchmarking `NC_PROFILE_ACCOUNT_WINDOWED` (`profile_id = 3`, 12×`u16` rolling time-bucket ring at slot bytes `40..63` and `u16` head at bytes `35..36`) against Profile 1 cumulative velocity (`NC-GYM-FRAUD-011`).

### 1.1 Harness mechanics

`gym/fraud-velocity/` is a Cargo package (`nc-gym-fraud`) of the root workspace whose binary `fraud-bench` depends only on `crates/` and `conformance/`: `nanocrick-datagen` generates the fixtures, `nanocrick-cli` supplies the reference operators by name, and `nc-conformance` (`conformance-design.md` §6.3) supplies the run cells, the unavailable-binary reporting and the digests.

- **Fixtures.** For each distribution, `fraud-bench` generates one fixture with the `G1` seed, `poison_every = 997`, CRC on, and the benchmark scale (`--records`, `--slots`, `--barrier`, defaulting to `10,000,000`, `1,000,000` and `250,000`; `--barrier 0` is a usage error, exit 64) into `gym/fraud-velocity/target/bench/`. Beside each fixture it writes `<fixture>.meta`, listing the generator parameters (seed, record count, slot count, barrier interval, distribution, `poison_every`, CRC flag) and the `nanocrick-datagen` crate version; an existing fixture is reused only when its `.meta` is present and equal to the one the current run would write, and is regenerated otherwise. Fixtures and run directories are never committed.
- **Cells.** An end-to-end cell is (distribution, operator implementation, partition) over `{uniform, zipf} × {nc-rust native, nc-rust c-ffi} × {3, 2,1, 1,1,1}`, run with the default batch size and ring capacity and without `--verify-ownership`. The `nc-rust` binary is given by `--nc-rust PATH`; when `nc-conformance` reports it unavailable (`runtime missing:`), every end-to-end cell is `unavailable` with that reason: listed, never timed and never counted as passing.
- **Baseline before timing.** Before any timed run of a distribution, `fraud-bench` runs the baseline cell (`nc-rust --operator-impl native --partition 3`) once untimed and records its `egress.bin`, `dlq.bin` and `savepoint export` SHA-256 digests. Every timed run (`--runs`, default and minimum 3, each in fresh sink and savepoint files) is followed by `savepoint export` and its three digests are compared with the baseline's; a run whose digests differ is reported as a mismatch, its timing is discarded, its run directory is kept for inspection under `target/bench/runs/mismatch/<dist>-<impl>-p<partition>-run<k>/`, and `fraud-bench` exits 1.
- **Timing.** A run's time is the time from spawning `run` to its exit, read by the harness from `CLOCK_MONOTONIC_RAW`, the one Linux clock that neither NTP slewing nor an `adjtimex` tick change adjusts (on the reference WSL2 kernel the tick has been seen at 11000, where `CLOCK_MONOTONIC` runs 10% fast). The fixture is not evicted or pre-loaded by any other means: each distribution's fixture is generated, or read by the untimed baseline run, immediately before its timed runs. Throughput is `records_in` from the run's JSON stop line divided by that time. A cell records the median wall time and the median throughput of its runs.
- **Quiet timing (`--lock FILE`, `--max-load L`).** The reference box is shared with other benchmark work. With `--lock FILE` the harness holds an exclusive `flock` on `FILE` around each timed run (an end-to-end run, a phase-timed run, an in-memory run or an upgrade restore leg) and releases it between runs, so other work that takes the same lock interleaves without overlapping a measurement. With `--max-load L` a timed run starts only when the 1-minute load average of `/proc/loadavg` is below `L`: after taking the lock the harness reads it, and when it is at least `L` it releases the lock, waits 15 s and tries again. `results.tsv` records the 1-minute load average at the start of every timed run, and `RESULTS.md` states the lock file, the bound and the highest load at which a timed run started.
- **Phase breakdown (`--phases`).** After a distribution's baseline run and before its timed cells, the harness runs the baseline cell `--runs` more times with `NC_PHASE_TIMERS=1` (`runtime-design.md` §5.1), checks each run's digests against the baseline like a timed run, and records each run's `phases_ns`, converted from `CLOCK_MONOTONIC` (which the phase timers read) to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over that run. A run that fails, lacks the `phases_ns` line or differs from the baseline fails the breakdown.
- **Rerun.** `gym/fraud-velocity/rerun.sh` builds `nc-rust` and `fraud-bench` in release mode and regenerates `RESULTS.md` with `--lock ~/.bench.lock --max-load 4 --phases --hotpath --upgrade` (lock and bound overridable), so the published numbers are reproduced with one command on a quiet machine.
- **Output.** `target/bench/results.tsv` holds one line per timed run. `--results FILE` writes `RESULTS.md`: the platform declaration (`WSL2` when `/proc/sys/kernel/osrelease` names a Microsoft kernel, else `native Linux`, with the kernel release), the host (by default the CPU model from `/proc/cpuinfo` and that platform line; `--host TEXT` replaces it), the results directory and its filesystem type (the longest `/proc/mounts` mount point containing it), the fixture parameters and how the fixture reaches the page cache (above), the clock of the durations and the kernel's `adjtimex` tick, whether `fraud-bench` is a release build, the median table per end-to-end cell, the phase breakdown (`--phases`: per phase and distribution, the median nanoseconds per consumed record and its share of the median run, and the remainder as start-up and exit), the in-memory hot path (§1.2), the topological upgrade table (§1.3), the baseline digests, the cells with a failed or mismatched run (each run's status and reason), and the unavailable cells with their reasons. Every reason is one line (`conformance-design.md` §6.3 **Reasons**), with `|` escaped in Markdown tables.

### 1.2 In-memory hot path (`--hotpath`)

The end-to-end cells time a whole run over files, so their throughput includes reading the fixture, writing egress and the DLQ, the `fdatasync` calls and the savepoint commits. The in-memory cells time what is left: host validation, the operator chain, the stage rings and the terminal stage's egress and DLQ forms.

- **Cells.** The fraud chain over each selected distribution in `--operator-impl native` and `c-ffi`, partitions `3`, `2,1` and `1,1,1`; and the application chain `tally.count,tally.limit` (`conformance-design.md` §3.4) in native and `c-ffi`, partitions `2` and `1,1`.
- **Streams.** A fraud stream is the end-to-end fixture of its distribution (`--records`, `--slots`) without its CHECKPOINT records, ending with END_OF_STREAM; the tally stream is the data records of `A1` repeated until at least `--records` are queued, then END_OF_STREAM, over `A1`'s 2,000 slots. Without CHECKPOINTs a run commits nothing.
- **Runs.** Each run builds a fresh `nc_core::pipeline::Pipeline` in the `fraud-bench` process over the stream in memory, with a source that copies from memory and sinks that only count, the default batch size and ring capacity, and times one whole run (start-up included) with `CLOCK_MONOTONIC_RAW`; a cell records the median nanoseconds per consumed record of its `--runs` runs.
- **Order.** The in-memory cells run before the end-to-end cells: they are short and need no fixture file, so a run that is stopped early still has them.
- **Check.** Every cell of one stream must report the same `records_in`, `records_out`, `records_dlq`, `records_dropped` and `records_control`; a cell that differs, or whose run fails, is a failed cell and `fraud-bench` exits 1.
- **Output.** `RESULTS.md` gets a section with the load average at its start and end, how far `CLOCK_MONOTONIC` drifted from `CLOCK_MONOTONIC_RAW` over it, the `rustc` version, and per cell the median, minimum and maximum nanoseconds per record and the median throughput. `--skip-matrix` runs no end-to-end cell, so `--skip-matrix --hotpath` runs the in-memory cells alone.

### 1.3 Topological upgrade benchmark (`--upgrade`)

The HLD claims that a savepoint survives a pipeline refactor because slots are indexed by entity, not by operator. The upgrade benchmark exercises the two refactors that claim rests on and records how long the restarted pipeline takes to resume. The mechanism is the slack claim of the state LLD (`state-design.md`, `NC-CORE-STATE`, for restore; `runtime-design.md`, `NC-CORE-RT`, for pipeline construction): restore compares only `slot_count` and `profile_id` with the pipeline, never the operator chain or the partition, and a profile's reserved slot bytes (ACCOUNT: `40..63`) are restored as ordinary state, so a chain that adds an operator owning previously unowned bytes restores a savepoint committed by the smaller chain and reads zero in those bytes until it writes them. Because a CHECKPOINT barrier drains every stage before the commit (`runtime-design.md` §4), a savepoint carries no trace of the stage boundaries of the pipeline that wrote it.

**The upgrade epoch.** `--upgrade-epoch E` names the epoch at which the first pipeline stops; it defaults to `floor(floor(records / barrier) / 2)` (20 at the default scale). `E` must satisfy `1 <= E < floor(records / barrier)`, so the fixture holds at least one CHECKPOINT after epoch `E`; any other value is a usage error (exit 64) reported before any fixture is generated.

**`fraud.slack`, the test-only fourth operator.** A native Rust operator defined in `gym/fraud-velocity/src/` (not in `crates/` or `conformance/`; no C implementation), registered with the harness only:

| Field | Value |
|---|---|
| `name` | `fraud.slack` |
| `abi_version` | `1` |
| `layout_id` / `profile_id` | `1` (`FRAUD_AUTH`) / `1` (`ACCOUNT`) |
| `owned_slot_bytes` | bytes `40..47` (`0x0000_FF00_0000_0000`): one little-endian `u64` `slack_count` in the ACCOUNT profile's slack region |
| `owned_scratch_bytes` | none (`0x0000_0000`) |
| `algebra_flags` | `ASSOCIATIVE \| COMMUTATIVE` (`0x03`) |
| Chain position | index `2`, between `fraud.velocity` and `fraud.geo`: `fraud.spend,fraud.velocity,fraud.slack,fraud.geo` |
| Rule | For each record it receives: `slack_count = slack_count.wrapping_add(1)`; return `PASS` (`0`). It reads no record byte and no slot byte outside `40..47`, and never returns `EMIT`, `DROP` or `REJECT`. |

The position follows from the verdict table of the operator ABI (`abi-design.md` §9): only the last operator may return `EMIT` and only the operator at index `0` may return `REJECT`, so the new operator goes neither after `fraud.geo` (which emits) nor before `fraud.spend` (which rejects). `fraud.slack` sees exactly the records `fraud.geo` sees: every data record that passes host validation and is not rejected by `fraud.spend`. Because it owns no `op_scratch` byte, its index places no constraint on the other operators' scratch bytes, and `fraud.geo` (which owns none) is unaffected by moving to index `3`.

**Legs.** For each selected distribution, over that distribution's end-to-end fixture, with the native operators and the default batch size and ring capacity:

1. **Stop leg (untimed, once).** The three-operator chain with partition `3` runs from a fresh savepoint base with `stop_at_epoch = E` and stops after committing epoch `E`. Its savepoint pair, egress and DLQ files are the upgrade base.
2. **Restore runs (timed, `--runs` times per variant).** Each run copies the upgrade base into a fresh run directory and restarts from it in a new process:
   - **(a) Repartition**: chain `fraud.spend,fraud.velocity,fraud.geo`, partition `1,1,1`, to the end of the fixture.
   - **(c) Slack claim**: chain `fraud.spend,fraud.velocity,fraud.slack,fraud.geo`, partition `1,1,1,1`, to the end of the fixture.
3. **Slack reference (untimed, once).** The harness reads `ingress_record_offset` from the epoch-`E` savepoint of the upgrade base, writes the fixture's records from that index to its end as `suffix.bin`, and runs the four-operator chain of (c) with partition `4` over it from a fresh savepoint base, then exports its savepoint.

Restore runs execute in a child process: `fraud-bench` spawns itself with an internal leg subcommand that builds a `Pipeline` over the run directory's files with the named chain, so the measured time includes process start, the state-table allocation and the restore. The child wraps the operator at chain index `0` in a delegating shim with the same `OpInfo` that reads `CLOCK_MONOTONIC_RAW` once, at its first `apply_batch` call, and reports that reading, together with the restore phase time of the phase timers (`runtime-design.md` §5.1) and the run's stop line, on its stdout.

**Checks.** After every restore run the harness runs `savepoint export` on the run directory and:

- **(a)**: the SHA-256 digests of `egress.bin`, `dlq.bin` and the export equal the distribution's baseline digests (§1.1), because the uninterrupted partition-`3` run and the stopped-and-restored run see the same records, the same chain and the same state.
- **(c)**: the egress digest is not compared, since the chain differs. Instead, every slot's bytes `0..39` and `48..63` in the export equal the same slot's bytes in the baseline export (the three fraud operators' state and the untouched reserved bytes), and every slot's bytes `40..47` equal the same slot's bytes in the slack reference's export. A slot whose `slack_count` started from anything but zero at the restore would differ from the reference, which counts the same records from a fresh, zeroed state; so the second comparison is the check that `fraud.slack` observes zero in its bytes on the first record of every account it sees after the restore.

A restore run that fails (non-zero exit, restore error) or fails a check is a mismatch: its timing is discarded, its run directory is kept under `target/bench/runs/mismatch/upgrade-<dist>-<variant>-run<k>/`, and `fraud-bench` exits 1. With `--upgrade` and `--skip-matrix` the harness still runs each distribution's untimed baseline cell, because the checks need its digests and export.

**Measurements.** For each restore run, the **resume time** is the `CLOCK_MONOTONIC_RAW` interval from the harness spawning the child process to the child's first operator call, and the **restore validation time** is the child's restore phase time (selection, full verification of both savepoint files and loading the selected image, state LLD §6), converted to `CLOCK_MONOTONIC_RAW` like the phase breakdown. The restore runs read a copy of the upgrade base that the harness has just written, so they measure a warm page cache; `RESULTS.md` states this.

**Output.** `RESULTS.md` gets a "Topological upgrade" table with one row per (distribution, variant): the variant (`3 → 1,1,1`, or `3 → 1,1,1,1 + fraud.slack`), `E`, the number of runs, the median, minimum and maximum resume time, the median restore validation time, and the check result (`digests equal` for (a), `slots 0..39,48..63 equal baseline; 40..47 equal slack reference` for (c), or the mismatch reason). The platform declaration of §1.1 applies to the table.

## 2. Deferred hardware pass — [Design-Only `[D]`]

A deferred pass (`NC-GYM-FRAUD-010`) measures hardware-sympathetic options of `nc-rust` on the reference machine (HLD, Reference Hardware Profile), each behind its own CLI flag so that every option is measured alone against the defaults:

1. `--opt-thp`: `madvise(MADV_HUGEPAGE)` on the live state table, falling back to 4 KiB pages.
2. `--opt-prefetch`: software prefetch of `StateTable` slots a fixed number of records ahead in `apply_batch`.
3. `--opt-pcore-shard`: stateful operator shards pinned to P-cores, I/O, Merkle hashing and savepoint writes pinned to E-cores; each shard keeps a private 4 KiB dirty bitmap merged at the barrier, and the terminal stage keeps ingress order.
4. `--opt-io-uring`: `io_uring` with registered buffers and `SQPOLL`.
5. `--opt-odirect`: `O_DIRECT` ingress over 4 KiB-aligned batch buffers.
6. `--opt-nt-stores`: non-temporal AVX2 copies for sink and savepoint page writes.
7. `--opt-radix-batch`: stable intra-batch partitioning by high `domain_id` bits, never across a CHECKPOINT, with ingress order restored before terminal output.

Its `RESULTS.md` section would add, with the platform declared, a throughput table per option × distribution × {cold NVMe, warm page cache} with median and p99 over at least 5 runs, and commit, restore and SSD-write figures.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Per-shard dirty tracking in the deferred pass** | Private 4 KiB dirty bitmaps per P-core shard, merged by bitwise OR at quiesced barriers | Atomic `fetch_or` on a single shared dirty bitmap | Avoids cross-core cache-line bouncing on hot bitmap words under uniform traffic and matches `state-design.md` §3. |
| **Duration clock** | `CLOCK_MONOTONIC_RAW`, with the `adjtimex` tick recorded in `RESULTS.md` | `CLOCK_MONOTONIC` (`Instant`); the wall clock | The monotonic clock follows the kernel's frequency and tick adjustments, and on the reference WSL2 kernel a tick of 11000 makes it run 10% fast; the wall clock is also stepped. The raw clock counts the time-stamp counter at its calibrated rate, so runs taken under different adjustments compare. |
| **In-memory cells** | The `Pipeline` over the same stream in memory, with counting sinks and no barrier, timed around one whole run | Microbenchmarks of validation and of each operator alone; criterion | The pipeline over memory measures exactly what a run does besides file I/O and commits, in every partition. A microbenchmark would leave out the batch copies and the rings, and criterion is a dependency the repository does not otherwise need. |
| **Benchmark baseline verification** | One untimed baseline run per fixture, then every timed run compared with its digests before its time is kept | Comparing digests only after all timing; trusting timed runs without digests | A run that produces different bytes is not a valid measurement of the reference chain; checking each run before keeping its time means no published number comes from a divergent run. |
| **Upgrade restore runs in a child process of `fraud-bench`** | `fraud-bench` re-executes itself with a leg subcommand that builds the `Pipeline` with the reference operators and the gym's `fraud.slack` | Running the leg in the harness process; running it through `nc-rust run` | A child process makes "resume time" include process start and allocation, as a real restart does. `nc-rust` knows only the reference operators and reports no first-record time; adding a test-only operator to the shipped CLI would put gym code into `crates/`. |
| **Slack check against a suffix reference** | Compare bytes `40..47` with a fresh four-operator run over the post-epoch-`E` records | Recomputing per-account counts in the harness; a flag byte set by `fraud.slack` | The suffix run reuses the engine's own validation and `REJECT` rules to decide which records reach the operator, so the harness duplicates no rule. A flag cannot be set "on first sight" without the very state whose zero value is under test. |
| **`fraud.slack` position** | Index `2`, before `fraud.geo`, owning no scratch byte | Appending at index `3`; inserting at index `0` | Only the last operator may `EMIT` and only index `0` may `REJECT` (`abi-design.md` §9); appending would turn every `fraud.geo` alert into a protocol violation, and index `0` would move `fraud.spend`'s `REJECT` off index `0`. |
| **Windowed velocity profile (`[D]`)** | Separate Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED` (`12×u16` buckets at `40..63`, `u16` head at `35..36`) while Profile 1 stays cumulative | Replacing Profile 1 cumulative velocity | Keeps Profile 1 simple and associative/commutative for `fraud.velocity` while providing a fixed-width slot profile for rolling-window experiments. |
