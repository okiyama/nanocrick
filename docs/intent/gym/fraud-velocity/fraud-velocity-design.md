---
parent: gym
prefix: NC-GYM-FRAUD
---

# fraud-velocity — Fraud Velocity Benchmark Harness (`NC-GYM-FRAUD`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`
Specs: `fraud-velocity-specs.md`
Targets: `gym/fraud-velocity/`

## 1. Benchmark harness over the `NC-LIB-CONF` reference operator chain (Active M1–M4)

`gym/fraud-velocity/` contains the benchmark harness and `RESULTS.md` template for the 3-operator reference fraud chain (`fraud.spend,fraud.velocity,fraud.geo`, defined in `conformance-design.md` §3) and SplitMix64 fixture generator (`conformance-design.md` §4):
- **Benchmark scale**: `slot_count = 1,000,000` accounts (`64 MiB` live state, `64,036,864`-byte savepoint files), configurable record count (default `10,000,000` records, `barrier_every = 250,000`), evaluated under both `--dist uniform` and `--dist zipf` (Fisher–Yates-permuted `Zipf(s=1)`).
- **Cross-runtime & cross-topology evaluation (M1–M4)**: Executes `nc-rust` (`--operator-impl native` and `--operator-impl c-ffi`), `nc-go`, and `nc-elixir` across partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) with `--verify-ownership` omitted during timing runs, and verifies that all benchmark cells for a given generated fixture produce byte-identical `egress.bin`, `dlq.bin`, and `savepoint export` digests matching the baseline (`nc-rust --partition 3`) run.
- **`[D]` Measured-constants file**: the producer of the machine-readable constants file that `museum/infra/` reads as data (per-target throughput and memory figures). The harness writes it from its measured results as a sibling of `RESULTS.md` in `gym/fraud-velocity/`; `museum/` never produces or edits it.
- **`[D]` Windowed velocity comparison**: Supports benchmarking `[D]` `NC_PROFILE_ACCOUNT_WINDOWED` (`profile_id = 3`, 12×`u16` rolling time-bucket ring at slot bytes `40..63` and `u16` head at bytes `35..36`) against Profile 1 cumulative velocity.

### 1.1 Harness mechanics

`gym/fraud-velocity/` is a Cargo crate (`nc-gym-fraud`) whose binary `fraud-bench` depends only on `libraries/`: `nc-datagen` generates the fixtures and `nc-conformance` (`conformance-design.md` §6.3) supplies the runtime cells, the unavailable-runtime reporting and the digests.

- **Fixtures.** For each distribution, `fraud-bench` generates one fixture with the `G1` seed, `poison_every = 997`, CRC on, and the benchmark scale (`--records`, `--slots`, `--barrier`, defaulting to `10,000,000`, `1,000,000` and `250,000`; `--barrier 0` is a usage error, exit 64) into `target/bench/` under the crate. Beside each fixture it writes `<fixture>.meta`, listing the generator parameters (seed, record count, slot count, barrier interval, distribution, `poison_every`, CRC flag) and the `nc-datagen` crate version; an existing fixture is reused only when its `.meta` is present and equal to the one the current run would write, and is regenerated otherwise. Fixtures and run directories are never committed.
- **Cells.** A cell is (distribution, runtime, partition) over `{uniform, zipf} × {nc-rust native, nc-rust c-ffi, nc-go, nc-elixir} × {3, 2,1, 1,1,1}`, run with the default batch size and ring capacity and without `--verify-ownership`. A runtime that `nc-conformance` reports unavailable (`toolchain missing:` or `runtime missing:`) makes its cells `unavailable` with that reason; they are listed, never timed and never counted as passing.
- **Baseline before timing.** Before any timed run of a distribution, `fraud-bench` runs the baseline cell (`nc-rust --operator-impl native --partition 3`) once untimed and records its `egress.bin`, `dlq.bin` and `savepoint export` SHA-256 digests. Every timed run (`--runs`, default and minimum 3, each in fresh sink and savepoint files) is followed by `savepoint export` and its three digests are compared with the baseline's; a run whose digests differ is reported as a mismatch, its timing is discarded, its run directory is kept for inspection under `target/bench/runs/mismatch/<dist>-<runtime>-p<partition>-run<k>/`, and `fraud-bench` exits 1.
- **Timing.** A run's time is the wall-clock time from spawning `run` to its exit, measured by the harness. The fixture is not evicted or pre-loaded by any other means: each distribution's fixture is generated, or read by the untimed baseline run, immediately before its timed runs. Throughput is `records_in` from the run's JSON stop line divided by that time. A cell records the median wall time and the median throughput of its runs.
- **Output.** `target/bench/results.tsv` holds one line per timed run. `--results FILE` writes `RESULTS.md`: the platform declaration (`WSL2` when `/proc/sys/kernel/osrelease` names a Microsoft kernel, else `native Linux`, with the kernel release), the host (by default the CPU model from `/proc/cpuinfo` and that platform line; `--host TEXT` replaces it), the results directory and its filesystem type (the longest `/proc/mounts` mount point containing it), the fixture parameters and how the fixture reaches the page cache (above), the median table per cell, the baseline digests, the cells with a failed or mismatched run (each run's status and reason), and the unavailable cells with their reasons. Every reason is one line (`conformance-design.md` §6.3 **Reasons**), with `|` escaped in Markdown tables.

## 2. M5 Hardware-Sympathetic Optimization Pass & `RESULTS.md` — [Design-Only `[D]`]

In M5 (`[D]`), `gym/fraud-velocity/` drives the hardware optimization pass on the reference machine (`Julian-desktop`: i5-12600K 6P+4E, AVX2 + SHA-NI, 32 GB RAM, Samsung 970 EVO Plus / 980 Gen3 NVMe), implemented in `nc-rust` behind individual CLI/feature flags:

1. **2 MiB Huge Pages (`--opt-thp`)**: `madvise(MADV_HUGEPAGE)` on the 64 MiB live state table, falling back cleanly to 4 KiB pages.
2. **Ingress-Lookahead Software Prefetch (`--opt-prefetch`)**: `StateTable::prefetch(domain_id)` $D$ records ahead in `apply_batch`.
3. **Key-Sharding Across P-Cores with E-Core I/O & Commits (`--opt-pcore-shard`)**: Pins stateful operator shards across the 6 P-cores while pinning source/sink I/O, SHA-NI 64 KiB Merkle leaf hashing, and A/B savepoint writes to the 4 E-cores. Each shard maintains its own **private 4 KiB dirty bitmap**, merged into `D` (`DA`/`DB`) at each `CHECKPOINT` barrier when stages quiesce, and terminal-stage output preserves exact ingress position order.
4. **`io_uring` with Registered Buffers & `SQPOLL` (`--opt-io-uring`)**.
5. **`O_DIRECT` Ingress (`--opt-odirect`)** over 4 KiB-aligned batch buffers.
6. **Non-Temporal AVX2 Streaming Copies (`--opt-nt-stores`)** for egress/DLQ sinks and A/B savepoint page writes.
7. **Stable Intra-Batch Radix Partitioning (`--opt-radix-batch`)**: Groups records within a batch (never crossing a `CHECKPOINT` barrier) by high bits of `domain_id` for L1d/L2 locality while preserving per-key relative order and restoring ingress order before terminal-stage output.

`gym/fraud-velocity/RESULTS.md` records:
- **Platform declaration**: `WSL2` vs. `native Linux` on the reference i5-12600K box.
- **Throughput matrix**: `runtime × optimization × {uniform, Zipf} × {cold NVMe, warm page cache}`.
- **Summary statistics**: Median and p99 across $\ge 5$ runs per cell.
- **Savepoint & SSD metrics**: Full commit latency, incremental commit latency, restore latency, and SSD bytes written per hour (checked against the 86.4 GiB/day budget on the 970 EVO Plus).
- **HLD & IaC feedback loop**: Compares measured figures against the HLD pre-measurement hypotheses, updates `docs/high-level-design.md`, and updates the measured-constants file (§1) that `museum/infra/` reads.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Per-shard dirty tracking in M5 (`[D]`)** | Private 4 KiB dirty bitmaps per P-core shard, merged by bitwise OR at quiesced barriers | Atomic `fetch_or` on a single shared dirty bitmap | Avoids cross-core cache-line bouncing on hot bitmap words under uniform traffic and matches `state-design.md` §3. |
| **Benchmark baseline verification** | One untimed baseline run per fixture, then every timed run compared with its digests before its time is kept | Comparing digests only after all timing; trusting timed runs without digests | A run that produces different bytes is not a valid measurement of the reference chain; checking each run before keeping its time means no published number comes from a divergent run. |
| **Windowed velocity profile (`[D]`)** | Separate `[D]` Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED` (`12×u16` buckets at `40..63`, `u16` head at `35..36`) while Profile 1 stays cumulative | Replacing Profile 1 cumulative velocity in M1–M4 | Keeps Profile 1 simple and associative/commutative for `fraud.velocity` in M1–M4 while providing a canonical fixed-width slot profile for rolling-window experiments. |
