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
- **`[D]` Windowed velocity comparison**: Supports benchmarking `[D]` `NC_PROFILE_ACCOUNT_WINDOWED` (`profile_id = 3`, 12×`u16` rolling time-bucket ring at slot bytes `40..63` and `u16` head at bytes `35..36`) against Profile 1 cumulative velocity.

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
- **HLD & IaC feedback loop**: Compares measured figures against the HLD pre-measurement hypotheses, updates `docs/high-level-design.md`, and supplies the measured constants to `museum/infra/`.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Per-shard dirty tracking in M5 (`[D]`)** | Private 4 KiB dirty bitmaps per P-core shard, merged by bitwise OR at quiesced barriers | Atomic `fetch_or` on a single shared dirty bitmap | Avoids cross-core cache-line bouncing on hot bitmap words under uniform traffic and matches `state-design.md` §3. |
| **Windowed velocity profile (`[D]`)** | Separate `[D]` Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED` (`12×u16` buckets at `40..63`, `u16` head at `35..36`) while Profile 1 stays cumulative | Replacing Profile 1 cumulative velocity in M1–M4 | Keeps Profile 1 simple and associative/commutative for `fraud.velocity` in M1–M4 while providing a canonical fixed-width slot profile for rolling-window experiments. |
