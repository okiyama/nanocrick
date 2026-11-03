# High-Level Design: nanocrick

## Problem

Conventional distributed stream processors (such as Apache Flink, Kafka Streams, and Spark Structured Streaming) couple stateful stream execution to JVM heap allocations, variable-length serialization formats, garbage collection pauses, and topology-coupled checkpoint graphs (e.g., RocksDB SSTables keyed by operator-chain hashes). As a result:

1. **Tail-latency unpredictability**: Serialization overhead, heap allocation, and GC stalls prevent deterministic tail latency in domains such as limit order books, real-time fraud scoring, and fixed-rate authoritative game simulations.
2. **Topology-locked state**: Splitting an operator chain from a 1-stage monolith (`3`) into 2 stages (`2,1`) or 3 stages (`1,1,1`)—or migrating execution across host languages (Elixir, Go, Rust, C)—invalidates existing checkpoints because state layout is bound to runtime internals and operator graph topology.
3. **Unbounded failure blast radius & SSD write amplification**: Malformed records ("poison pills"), abrupt process crashes (`SIGKILL` / `kill -9`), or naive full-state dumps either corrupt live state files or exhaust consumer NVMe write endurance.

`nanocrick` is a micro stream-processing and deterministic state engine designed for cache-line-aligned mechanical sympathy, bit-exact cross-runtime state portability, incremental A/B Merkle-verified crash-safe savepoints, and deterministic dead-letter (DLQ) containment.

## Approach

`nanocrick` separates stream processing into five orthogonal mechanisms governed by canonical COBOL copybooks (`libraries/abi/copybooks/NC*.cpy`) and mirrored in `libraries/abi/nanocrick_abi.h`:

### 1. Copybook-Canonical Cache-Line-Aligned Binary ABI (`NC-LIB-ABI`)
COBOL copybooks (`NCWIRE.cpy`, `NCSTATE.cpy`, `NCSVPT.cpy`, `NCOPABI.cpy`, `NCRING.cpy`, `NCAUDIO.cpy`, `NCKEYDIR.cpy`, `NCCONST.cpy`) define every byte that crosses a file, SPSC ring, or language boundary. All multi-byte integers are little-endian two's-complement (`BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG`, `BINARY-DOUBLE`). `nanocrick_abi.h` and the Rust, Go, and Elixir bindings are verified against the copybooks (compiled under GnuCOBOL in both `-fixed` and `-free` formats) by `libraries/conformance/layout/`. Host validation executes in a normative 6-step order, routing invalid or poison records to the DLQ with an exact reason code (`1..13`) and operator index (`dlq_op_index`).

### 2. Live State Isolation, Private 4 KiB Dirty Bitmaps & A/B Merkle Savepoints (`NC-LIB-STATE`)
Live state is a 64-byte-aligned `slot_count × 64` byte table in process memory—never a `mmap` of a savepoint file, and never snapshotted via `fork()`. Each stage or shard thread maintains a private 4 KiB page dirty bitmap (`1 bit per 64 slots`), merged at barriers into per-file dirty accumulators `DA` and `DB` corresponding to alternating savepoint files `B.a` and `B.b`. Each savepoint file is laid out on 4 KiB boundaries: a 4096-byte header page (`128`-byte `NC-SAVEPOINT-HEADER` protected by `header_crc32`), a 4096-aligned `StateSlot` region, and a 4096-aligned Merkle trailer of 32-byte leaves (`leaf[i] = SHA-256(0x00 || chunk_i)` over 64 KiB = 1,024-slot chunks, with `state_root = SHA-256(0x01 || leaf[0] .. leaf[n-1])`). Cross-runtime comparisons compare `savepoint export` outputs.

### 3. Disjoint-Ownership Operator Chains & Tombstone SPSC Pipelines (`NC-LIB-RT`)
Pipelines execute an ordered operator chain `op[0..n)` partitioned contiguously into stages (e.g., `3`, `2,1`, or `1,1,1`) joined by bounded SPSC rings. Each operator declares pairwise-disjoint `owned_slot_bytes` and `owned_scratch_bytes` masks and reads only slot bytes it owns plus record bytes; inter-operator signals travel in `op_scratch`. Records dead-lettered or dropped at any stage continue through downstream rings as tombstones so only the terminal stage writes egress and DLQ in exact ingress position order without a re-sequencer.

### 4. Reference Fraud Chain, Seeded SplitMix64 Datagen & Conformance Matrix (`NC-LIB-CONF`)
`libraries/conformance/` provides the canonical 3-operator reference fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`, in both native runtime and Tier-1 C FFI forms), an integer-only SplitMix64 fixture generator supporting both uniform and Fisher–Yates-permuted `Zipf(s=1)` key distributions, golden fixtures (`G1`, `G2`, `G3` with $\ge 1$ bad record in every epoch), a cross-runtime conformance matrix (`runtime × partition × batch_size × ring_capacity`), and a `kill -9` (`SIGKILL`) crash-recovery harness.

### 5. One-Way Namespace Dependency Boundary
Core primitives live in `libraries/` (`NC-LIB`), while isolated benchmarks (`gym/`), the ambient authoritative ECS simulation (`zoo/`, 20 Hz ticks presented at display rate as a screensaver-like exhibit), and cross-runtime handshakes, cold-path analytics, and deterministic IaC capacity calculators (`museum/`) depend on no first-party namespace other than `libraries/`. `shallot/` is a vendored third-party WebGPU game engine (a git submodule pinned by commit), permitted inside one leaf the way the `nalgebra` crate is permitted inside `gym/quantum-bio/`: only `zoo/murmuration/` imports it, and `libraries/`, `gym/`, `museum/` and `zoo/sim/` never do. The authoritative simulation is the Rust crate `zoo/sim/` (`nc-zoo`) over `NC-LIB` primitives, built natively as a CLI and as a WebAssembly module that shallot hosts in the browser; shallot reads canonical slot bytes between ticks and hands player input to the module, which encodes it as layout 3 ingress records, so no TypeScript ever encodes a record or performs state arithmetic.

### Milestone Roadmap (M1–M6)
- **M1–M4 (Core & Cross-Runtime Portability — Active)**: Implement `libraries/` (`abi`, `state`, `runtime`, `conformance`), `gym/fraud-velocity/` (`NC-GYM-FRAUD`), and `museum/handshake/` (`NC-MUSEUM-HS`).
- **Alongside the milestones**: `gym/quantum-bio/` (`NC-GYM-QUGB`), the tryptophan-network parity harness, is active under the floating-point exemption stated in Non-Goals; its ordered-structure targets are implemented, its bulk-tube scaling solver (periodic supercells beyond the published 100 spirals) is implemented, and its MD-ensemble and backflow targets are `[D]`.
- **M5 (Hardware-Sympathetic Performance Pass — Design-Only `[D]`)**: Feature-flagged A/B optimizations in `nc-rust` (2 MB THP huge pages, ingress software prefetch, Alder Lake P-core/E-core hybrid pinning with private per-shard dirty bitmaps merged at barriers, `io_uring` + `SQPOLL`, `O_DIRECT` ingress, AVX2 non-temporal sink/checkpoint copies, and batch stable radix partitioning) and `gym/fraud-velocity/RESULTS.md`.
- **M6a (zoo Murmuration Exhibit — Active)**: `zoo/sim/` (`nc-zoo`: the authoritative 20 Hz integer simulation over profile 2 `ENTITY` slots driven by layout 3 `ECS_COMMAND` records (birds of four species, garden bugs, predators and trees), the 64-tick rollback ring, canonical savepoint images, a native CLI and a `wasm32` build of the same crate) and `zoo/murmuration/` (the shallot WebGPU exhibit, an ambient flocking display of `ENTITY` slots meant to run unattended on a spare monitor: the module hosted in a Web Worker so a tick never stalls a frame, slot bytes uploaded verbatim into a storage buffer, instanced rendering, a camera that follows the flock, a park inside a wider presentation-only landscape under a sky with a day and night cycle, a hidden HUD and command layer with a frame-rate readout, audio, savepoint export and import, parity of the same crate built for `x86_64` and `wasm32`, a fan of exact futures (speculative worlds forked from the live table into a pool of worker sim servers, scored by their measured divergence from the undisturbed future, drawn as ghosts, and committed through ingress as late commands so that the real world replays into the chosen future and reaches the root it foretold), an auto-tuner that fills the machine by ramping the number of futures until the frame time reaches the chosen band, and an entity-capacity matrix in `zoo/murmuration/RESULTS.md`). Prerequisites in `libraries/`: profile 2, layout 3 and `NC-AUDIO-EVENT` leave draft status, and the in-memory subset of `nc-core` (state table, host validation, record forms, Merkle hashing, savepoint images and validation) builds for `wasm32`.
- **M6b & Extended Architecture (Design-Only `[D]`)**: Tier-2 `wasmi` Wasm sandbox, sparse external key directory (`NCKEYDIR.cpy`), fixed-capacity rolling time-bucket rings (`NC_PROFILE_ACCOUNT_WINDOWED`), layout schema migration on restore, barrier hot-key resharding, `gym/{lob-matcher,chaos-backpressure,dual-stream-join}`, a GPU runtime of the `zoo/` tick (`nc-zoo-gpu`: the same rules as WGSL integer compute shaders with the state table, the rollback ring and the Merkle leaves resident in VRAM, admitted as a fourth equivalent runtime only once it reproduces the `nc-zoo` tables and roots byte for byte on the parity baseline, and audited against the Rust build at every barrier; a threaded `wasm32` tick over deterministic slot-range partitions is the fallback if parity proves unreachable), `zoo/` network transport (a native authoritative server streaming slot bytes to shallot clients), `museum/{cold-path,infra}` plus GPU segmented-scan backfill exhibit (`NC-MUSEUM-GPU`), and NVMe-tiered larger-than-RAM state.

## Reference Hardware Profile (Dev Box: `Julian-desktop`)

| Subsystem | Specification | Architectural Implication |
|---|---|---|
| **CPU** | Intel 12th Gen Core i5-12600K (3.69 GHz base; **6 P-cores** with `48 KB` L1d + `1.25 MB` L2 each; **4 E-cores** sharing one `2 MB` L2; `20 MB` shared L3) | Hybrid topology: in M5, stateful operator shards pin to the 6 P-cores while I/O, SHA-NI Merkle hashing, and A/B savepoint writes pin to the 4 E-cores. |
| **ISA Extensions** | **AVX2** (256-bit) and **SHA-NI** hardware acceleration; **NO AVX-512** | All SIMD paths target AVX2; 64 KiB Merkle leaf/root hashing uses hardware SHA-NI. |
| **RAM** | `32.0 GB` (`31.8 GB` usable) | 1M-account canonical state (`64 MiB`) + SPSC rings fit in RAM; keyspaces $> 32\text{ GB}$ use `[D]` M6 NVMe-tiered state. |
| **Storage (~3.5 TB)** | `Samsung SSD 970 EVO Plus 1TB` (`932 GiB`, PCIe Gen3 x4 NVMe, DRAM cache) + `Samsung SSD 980 1TB` (`932 GiB`, PCIe Gen3 x4 NVMe, HMB) + `Seagate ST2000DM008 2TB` (`1.82 TiB` SATA HDD) | Savepoints, egress, and DLQ target the DRAM-cached `970 EVO Plus` with a declared write budget of **86.4 GiB/day** (`state-design.md` §8). |
| **GPU** | NVIDIA GeForce RTX 3080 (`12 GB` GDDR6X, `912 GB/s` VRAM, PCIe 4.0 x16) | Powers `zoo/` instanced WebGPU rendering (shallot), M6 VRAM rollback ring, and M6 segmented-scan associative backfill (`SHADER_INT64` or `hi`/`lo` `u32` pairs). |
| **OS / Kernel** | **WSL2** for development & conformance; **Native Linux** preferred for published M5 benchmarks | Correctness tests may run in WSL2; performance gates must declare their platform (`WSL2` vs. `native Linux`). |

### Pre-Measurement Baseline Estimates (Hypotheses Until `gym/fraud-velocity/RESULTS.md`)

| Metric | Pre-M5 Analytical Hypothesis (i5-12600K + 970 EVO Plus NVMe) | Post-M5 Measured Value |
|---|---|---|
| Single P-core baseline throughput (`nc-rust`, partition `3`, warm cache, Uniform) | ~5M – 15M records/sec | *(Pending M5 `RESULTS.md`)* |
| M5 optimized P-core sharded throughput (6 P-cores + E-core I/O, Uniform / Zipf) | ~20M – 40M records/sec | *(Pending M5 `RESULTS.md`)* |
| Full 1M-slot (`64,036,864` B) Merkle SHA-NI + NVMe `fdatasync` commit latency | ~25 ms – 45 ms | *(Pending M5 `RESULTS.md`)* |
| Incremental commit latency (5%–10% dirty 4 KiB pages under Zipf) | ~3 ms – 8 ms | *(Pending M5 `RESULTS.md`)* |
| Restore latency (`64,036,864` B at 1M slots, $O(\text{state})$ Merkle verification + $O(1)$ cursor seek) | hypothesis: ≤ 1 s at 1M slots | *(Pending M5 `RESULTS.md`)* |

## Target Users

- **Low-latency systems engineers** building financial risk engines, clearinghouse reconcilers, and limit order book matchers who require predictable tail latency, crash-safe atomic savepoints, and zero hot-path allocations.
- **Distributed runtime & polyglot infrastructure engineers** who need to migrate stateful pipelines across Elixir/OTP, Go, and Rust/C or repartition stage topologies (`3`, `2,1`, `1,1,1`) without state conversion or output divergence.
- **Authoritative simulation developers** who require deterministic integer physics, instant tick-ring rollback, single-copy GPU state inspection, and bounded audio-event telemetry driven by the same stream primitives.

## Goals

- **One observable behavior across runtimes and topologies**: For a given ingress file, operator chain, and slot count, every runtime (`nc-rust`, `nc-go`, `nc-elixir`), stage partition (`3`, `2,1`, `1,1,1`), batch size, and ring capacity produces byte-identical egress, DLQ, and `savepoint export` files.
- **Zero steady-state hot-path heap allocations**: Process wire records and mutate live state slots strictly in place within pre-allocated cache-line-aligned buffers and bounded SPSC ring buffers.
- **Crash-safe, wear-bounded incremental A/B savepoints (`kill -9` resilience)**: Update alternating `B.a` / `B.b` savepoint files using private 4 KiB dirty bitmaps (`DA`/`DB`), domain-separated 64 KiB SHA-256 Merkle leaves, and header-last `fdatasync` so `SIGKILL` at any point leaves a valid prior epoch intact.
- **Normative validation & deterministic DLQ ordering**: Validate records in strict order (`CRC_MISMATCH` $\to$ status $\to$ reserved $\to$ control/data $\to$ operator) and emit both egress and DLQ in ingress position order via terminal-stage writing.

## Non-Goals

- **Dynamic or self-describing wire schemas on the hot path**: `nanocrick` does not parse JSON, Protobuf, Avro, or variable-length strings during hot-path operator execution.
- **Floating-point state arithmetic or non-deterministic header fields**: IEEE-754 floats, wall-clock timestamps, hostnames, PIDs, and runtime IDs never appear in state slots, records, or savepoint headers. The one exemption is the `gym/quantum-bio/` research harness (`NC-GYM-QUGB`). Its solver works in IEEE-754 complex floating-point arrays held only in ephemeral RAM and GPU buffers: Hamiltonians, eigendecompositions, density matrices and observables. It uses the `nalgebra` and `num-complex` crates, which are permitted only inside `gym/quantum-bio/`, and `sha2` for its fixture digests. The dimer configuration it keeps in engine state (profile 4) stays integer-only.
- **In-place savepoint `mmap` mutation, `fork()` CoW snapshots, or implicit EOF commits**: Live state is never a `mmap` of `savepoint.bin`, `fork()` CoW is forbidden, and EOF without a `0xFF` CHECKPOINT never commits a savepoint.
- **AVX-512 dependency or hot-path SQL/UI bloat**: All SIMD targets AVX2 + SHA-NI; DuckDB, Parquet compaction, and web frameworks stay strictly out-of-band. The one presentation-host exemption is `zoo/murmuration/`: the shallot engine hosts the `nc-zoo` WebAssembly module in the browser, feeds it ingress records and reads slot bytes only between ticks; no TypeScript runs inside a tick, the module's memory is sized at startup for the configured entity capacity, and file-backed savepoints, crash recovery and parity baselines stay on the native `nc-zoo` build.

## Tenets

- **Mechanical sympathy over schema flexibility.** Lean toward COBOL-copybook fixed-width, cache-line-aligned binary layouts, AVX2/SHA-NI primitives, and P-core/E-core affinity over self-describing or dynamically evolving schemas.
- **Bit-exact determinism over runtime ergonomics.** Lean toward wrapping two's-complement fixed-point integer arithmetic, truncating division, disjoint operator byte ownership, and tombstone-preserved ingress ordering over floating-point math or completion-order emission.
- **Bounded memory and atomic crash safety over in-place convenience.** Lean toward pre-allocated SPSC rings, isolated live state tables, and header-last A/B incremental Merkle savepoints over unbounded queues, live file mutation, or `fork()` CoW.
- **Hot-path isolation over integrated convenience.** Lean toward pushing SQL analytics, columnar compaction, UIs, and orchestration strictly out-of-band onto cold-path readers rather than embedding query engines or network services inside the stream processor.

## System Design

```mermaid
flowchart TD
    subgraph LIB["libraries/ (NC-LIB Sub-HLD)"]
        ABI["abi/ (NC-LIB-ABI)<br/>NC*.cpy Copybooks + nanocrick_abi.h<br/>WireRecord (128B) | StateSlot (64B)<br/>SavepointHeader (128B) | OpInfo (64B)<br/>Ordered Validation & DLQ Reasons 1..13"]
        STATE["state/ (NC-LIB-STATE)<br/>Live State Table + Private 4 KiB Bitmaps<br/>A/B Savepoints (B.a / B.b) + DA/DB Sets<br/>64 KiB SHA-256 Merkle Tree + Export"]
        RT["runtime/ (NC-LIB-RT)<br/>Disjoint-Byte Operator Chains (3 | 2,1 | 1,1,1)<br/>Tombstone SPSC Rings + Terminal Egress/DLQ Writer<br/>nc-rust (M1-M5) | nc-go | nc-elixir"]
        CONF["conformance/ (NC-LIB-CONF)<br/>Reference Chain: fraud.spend -> fraud.velocity -> fraud.geo<br/>SplitMix64 Uniform & Shuffled Zipf Datagen<br/>5-Way Layout Check, Goldens G1-G3 & kill -9"]
        ABI --> STATE
        STATE --> RT
        RT --> CONF
    end

    subgraph GYM["gym/ (NC-GYM Leaf LLD)"]
        G1["fraud-velocity (NC-GYM-FRAUD) [M1-M4; M5 [D]]<br/>Benchmark Harness + M5 Hardware Pass + RESULTS.md"]
        G2["lob-matcher (NC-GYM-LOB) [D]"]
        G3["chaos-backpressure (NC-GYM-CHAOS) [D]"]
        G4["dual-stream-join (NC-GYM-JOIN) [D]"]
        G5["quantum-bio (NC-GYM-QUGB) [Active]<br/>Tryptophan-network parity harness and bulk-tube scaling solver (floating-point exemption)"]
    end

    subgraph ZOO["zoo/ (NC-ZOO Leaf LLD) [M6a Active]"]
        Z1["sim/ (nc-zoo): 20 Hz Integer Simulation over ENTITY Slots<br/>64-Tick Rollback Ring, ECS_COMMAND Ingress, Savepoint Images<br/>Native CLI + wasm32 Module"]
        Z2["murmuration/: shallot WebGPU Exhibit<br/>Slot Bytes -> Storage Buffer, HUD, Audio, Export/Import"]
        Z1 --> Z2
    end

    SHALLOT["shallot/ (third-party WebGPU engine, git submodule)"]
    SHALLOT --> Z2

    subgraph MUSEUM["museum/ (NC-MUSEUM Leaf LLD)"]
        M1["handshake/ (NC-MUSEUM-HS) [M1-M4 Active]<br/>Elixir (3, Ep 1) -> Go (2,1, Ep 2) -> Rust (1,1,1, EOF)<br/>Bit-exact savepoint export + egress + DLQ parity"]
        M2["cold-path/ & GPU backfill (NC-MUSEUM-COLD) [D / M6]"]
        M3["infra/ (NC-MUSEUM-INFRA) [D]"]
    end

    LIB --> GYM
    LIB --> ZOO
    LIB --> MUSEUM
```

## Key Design Decisions

| Decision | Chosen Approach | Alternatives Considered | Rationale |
|---|---|---|---|
| **Canonical layout source** | COBOL copybooks (`libraries/abi/copybooks/NC*.cpy`) mirrored by `nanocrick_abi.h` and cross-checked across 5 toolchains | C header alone; Protobuf / FlatBuffers / Cap'n Proto | Copybooks express fixed-width `REDEFINES` and byte offsets declaratively, compile under GnuCOBOL (`-fixed` and `-free`), and keep C, Rust, Go, and Elixir bindings honest via `libraries/conformance/layout/`. |
| **Savepoint atomicity & incremental writes** | Alternating `B.a` / `B.b` files on 4 KiB boundaries with per-file dirty accumulators (`DA`/`DB`), domain-separated 64 KiB SHA-256 Merkle leaves, header written last, and `savepoint export` | Single-file copy + rename (`64 MiB` write every barrier); staging copy; live `mmap`; `fork()` CoW | Full copy+rename writes 64 MiB every epoch even when few pages changed; live `mmap` corrupts state on `kill -9`; `fork()` CoW is unsafe in multithreaded Rust/Go/BEAM and explodes 2 MiB huge pages; `B.a`/`B.b` with `DA`/`DB` writes only dirty 4 KiB pages while always preserving the prior valid epoch. |
| **Multi-stage determinism & output ordering** | Contiguous partitions of a disjoint-byte-ownership operator chain (`op_scratch` for forward signals) + SPSC rings carrying tombstones (`LIVE`, `DEAD`, `DONE_EMIT`, `DONE_DROP`) to a single terminal-stage writer | Arbitrary stage DAGs; shared mutable slot fields; out-of-order DLQ writes per stage; `sequence_id` re-sequencer | Disjoint slot-byte ownership guarantees stage threads never race or read future state; tombstones let the terminal stage write both egress and DLQ in exact ingress position order without blocking on gaps or malformed `sequence_id`s. |
| **State arithmetic representation** | Wrapping two's-complement fixed-point integers (`i64`/`u64`/`i32`/`u32`), truncating division toward zero, and explicit bitmasking in Elixir | IEEE-754 floats; checked/saturating arithmetic or unbounded BEAM bignums | Guarantees bit-identical state transitions across C, Rust, Go, Elixir, and GPU shaders. |
| **Workload key distributions** | Seeded integer-only SplitMix64 generator supporting Uniform and Fisher–Yates-permuted `Zipf(s=1)` distributions | Uniform-only streams; unpermuted contiguous Zipf ranks; floating-point `rand` crates | Permuting `Zipf(s=1)` ranks with a seeded Fisher–Yates shuffle prevents hot accounts from unrealistically clustering on a single 4 KiB page (while `--zipf-layout contiguous` remains available for locality experiments). |
| **`zoo/` presentation runtime** | The exhibit is built on the shallot WebGPU engine (TypeScript). Shallot hosts the Rust simulation as a `wasm32` module in a Web Worker of the browser page (a same-thread host remains for headless verification); the same crate builds natively as `nc-zoo` for file-backed A/B savepoints, crash recovery and parity baselines | A native `wgpu` + `cpal` process without shallot; a native authoritative server streaming slot bytes to shallot clients; shallot's native desktop shell linking the simulation over FFI | The in-browser module keeps the whole tick in Rust, needs no transport or second process before anything renders, and runs wherever WebGPU does; the native build keeps crash-safe persistence and the baseline. Building one crate for `x86_64` and `wasm32` proves cross-target determinism of one implementation, not the cross-runtime equivalence the Goals define for `nc-rust`, `nc-go` and `nc-elixir`. Given up: crash-safe persistence inside the browser build, synchronous access to the module from the page (every state-derived number the page shows crosses a message channel, one table copy per tick), and a pin to a pre-1.0 engine (shallot 0.10.x) with a second toolchain (bun, TypeScript). Streaming slot bytes from a server belongs to the `[D]` network transport; shallot's native shell is a webview that runs the same web bundle, so it offers no native code path for the simulation. |
| **`zoo/` futures and the GPU runtime** | A fan of exact futures: a pool of worker sim servers forks ring-less copies of the simulation from the live table at a tick, applies a different lever (a few `ECS_COMMAND` records at that tick) to each, runs them ahead, scores each by the number of birds that differ from the undisturbed fork, and the page commits the chosen future by sending its records to the live world as late commands, which the rollback ring replays; more birds come from a GPU runtime of the same rules admitted only on byte parity with `nc-zoo` | Approximate GPU "extras" that are drawn but are not state; forking by restoring the committed image and replaying the log tail; only a threaded `wasm32` tick | A ghost that is an exact future is the capability no float engine has, and the rollback ring makes the commit exact without freezing the world; extras that cannot be rewound, hashed or forked would contradict the determinism tenet the moment they were called the flock; restoring an image costs a replay of up to 39 ticks per fork where a table copy costs one copy; a threaded tick alone roughly doubles today's bird count and leaves the GPU idle, so it is the fallback, not the goal. Given up: the GPU runtime is a second implementation of the rules that must be kept in lockstep, verified as a conformance row like `nc-go` and `nc-elixir`. |

## Success Metrics

- **5-Way Layout Conformance (`libraries/conformance/layout/`)**: Identical field-offset and struct-size listings across C, GnuCOBOL `-fixed`, GnuCOBOL `-free`, Rust, Go, and Elixir.
- **Cross-Runtime & Cross-Partition Conformance Matrix (`libraries/conformance/`)**: Byte-identical `egress`, `dlq`, and `savepoint export` outputs across `runtime {nc-rust, nc-go, nc-elixir} × partition {3, "2,1", "1,1,1"} × batch_size {1, 7, 4096} × ring_capacity {2, 1024}` on golden fixtures `G1`, `G2`, and `G3`.
- **Crash-Safe `kill -9` Recovery (`libraries/conformance/`)**: Sending `SIGKILL` (`kill -9`) at random mid-epoch or mid-commit points and restarting from the `B.a`/`B.b` savepoint pair yields byte-identical final `egress`, `dlq`, and `savepoint export` files.
- **Cross-Runtime Handshake (`museum/handshake/verify_handshake.sh`)**: Relaying `Elixir (partition 3, stop epoch 1) -> Go (partition 2,1, stop epoch 2) -> Rust (partition 1,1,1, run to EOF)` matches an uninterrupted baseline run bit-for-bit.
- **M5 Empirical Performance Matrix (`gym/fraud-velocity/RESULTS.md`)**: Records median and p99 across $\ge 5$ runs for `runtime × optimization × {uniform, Zipf} × {cold NVMe, warm page cache}`, full/incremental commit latency, restore latency, and SSD bytes written/hour.
- **M6a Entity-Capacity Matrix (`zoo/murmuration/RESULTS.md`)**: Records, per entity count, the native and `wasm32` tick time and the exhibit's frame time (headless and, where an operator measured it, in a browser against the frame-rate bands of the exhibit's HUD), with the platform declared; EARS lines for the zoo state capacities and mechanisms, never frame rates.

## References

- **Canonical COBOL Copybooks**: `libraries/abi/copybooks/NC*.cpy`
- **Canonical C-ABI Header**: `libraries/abi/nanocrick_abi.h`
- **Intent Subtrees**:
  - `docs/intent/libraries/libraries-design.md` (`NC-LIB`)
    - `docs/intent/libraries/abi/abi-design.md` & `abi-specs.md` (`NC-LIB-ABI`)
    - `docs/intent/libraries/state/state-design.md` & `state-specs.md` (`NC-LIB-STATE`)
    - `docs/intent/libraries/runtime/runtime-design.md` & `runtime-specs.md` (`NC-LIB-RT`)
    - `docs/intent/libraries/conformance/conformance-design.md` & `conformance-specs.md` (`NC-LIB-CONF`)
  - `docs/intent/gym/hld-gym.md` (`NC-GYM` sub-HLD) and its child leaves `fraud-velocity/`, `lob-matcher/`, `chaos-backpressure/`, `dual-stream-join/`, `quantum-bio/`
  - `docs/intent/zoo/zoo-design.md` & `zoo-specs.md` (`NC-ZOO`)
  - `docs/intent/museum/museum-design.md` & `museum-specs.md` (`NC-MUSEUM`)
