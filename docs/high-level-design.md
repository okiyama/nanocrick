# High-Level Design: nanocrick

## Problem

Stream processors built for clusters (Apache Flink, Kafka Streams, Spark Structured Streaming) couple stateful processing to JVM heaps, variable-length serialization, garbage collection and topology-shaped checkpoints (RocksDB state keyed by operator-chain hashes). For a team whose data fits one machine, this costs:

1. **Unpredictable tail latency.** Serialization, heap allocation and GC pauses put a floor under p99 latency that limit order books, fraud scoring and fixed-rate simulations cannot accept.
2. **Topology-locked state.** Splitting a one-stage pipeline into three stages, or merging stages, invalidates the checkpoint, because state is bound to operator identities rather than to the entities the state describes.
3. **A cluster to prove anything.** Showing that a pipeline survives a crash, a torn write or a slow sink means renting machines; replaying a day of production data means standing up the whole platform again.
4. **An interoperability wall.** Production data arrives as Parquet dumps, JSONL logs and JSON streams with variable-length payloads, not as fixed-width binary records.

`nanocrick` is the DuckDB / SQLite of stream processing: an embeddable, zero-allocation Rust crate and CLI for single-node scale-up, instant local replay and backtesting of production data, and deterministic simulation. One process, cache-line-native records and state, entity-indexed savepoints that survive pipeline refactors, and a deterministic simulation harness that proves crash safety on a laptop.

## Approach

`nanocrick` is a Rust workspace of five namespaces. `crates/` holds the library and its tools; `zoo/` depends on `crates/` alone, and `gym/` on `crates/` and `conformance/`.

### 1. Cache-line native streaming (`NC-CORE`)

Every record is a 128-byte `WireRecord` (two cache lines: a 64-byte envelope and a 64-byte payload) and every unit of keyed state is a 64-byte `StateSlot`, a `#[repr(C, align(64))]` plain-old-data struct viewed in place with `bytemuck`. Records are validated in a fixed order and dead-lettered with an exact reason code; an operator chain runs in one to three stages joined by bounded single-producer single-consumer rings carrying tombstones, so egress and dead letters are written in ingress order by the terminal stage without a re-sequencer. The canonical byte layouts are the copybooks in `crates/nanocrick-abi/copybooks/`, mirrored by `nanocrick_abi.h` and the Rust `Pod` structs and cross-checked field by field.

### 2. Entity-indexed savepoints that survive topology changes (`NC-CORE`)

State is a flat array of `StateSlot`s indexed by `domain_id`, the entity, not by operator. Any stage of any topology reads and writes `StateSlot[domain_id]` in place, under byte masks that keep operators' bytes disjoint. A CHECKPOINT barrier (`status_flag == 0xFF`) drains every stage before it reaches the terminal stage, so when the state is committed, no record is in flight anywhere in the pipeline and stage boundaries leave no trace in the saved state. Each profile reserves slack bytes in the slot (24 zero bytes at `40..64` in the catalogue `ACCOUNT` profile) that a later operator claims without changing the 64-byte stride or migrating existing files. Commits alternate between two images (`B.a` and `B.b`), each with its own header. A commit writes the older image in place, dirty page by dirty page with the header last, while the store knows what that file holds. An image whose content the store does not know, which is what the first commit after a restart always meets, is replaced: the new image is written whole to a temporary file, synced and renamed over the old one, so for the length of that commit three images are on disk. Restore validates both images and selects the one with the highest epoch, so a torn write during a commit falls back to the previous intact epoch. Integrity is a domain-separated SHA-256 Merkle tree over 64 KiB chunks, re-hashed only where pages are dirty. A committed image is an ordinary file that any reader may `mmap` read-only. A replaced image is a new file, so a reader opens the path again after the writer has restarted; a mapping it kept stays on the old image. Live state is never a mapping of a savepoint.

### 3. Zero-ETL ingress and the coat check (`NC-INGRESS`)

Users do not have nanocrick files; they have Parquet, JSONL and JSON streams. A declarative `mapping.yaml` names which source fields fill `sequence_id`, `timestamp_ns`, `domain_id`, `category_code`, `primary_value` and `secondary_value`, and the ingress adapters pack them into `WireRecord`s at the boundary. Variable-length strings never enter the hot loop: a mapping either hashes them deterministically (xxHash64 into a `u64` field, or a dense interner into the `u32` `domain_id`) or coat-checks them. The coat check appends the raw payload to an append-only `slab.bin` and writes a 16-byte ticket (`slab_offset`, `slab_len`, `slab_crc32`) into `payload[0..16]`; the engine routes, windows and checkpoints the 128-byte record without touching the blob, and only the egress adapter, on an `ALERT` (`status_flag == 0x02`), reads the blob back by one positional read and emits the enriched original. The savepoint header carries `slab_write_offset`, so crash recovery truncates the uncommitted slab tail together with the ingress and egress cursors.

### 4. Deterministic simulation testing for $0 (`NC-DST`)

`cargo test` is the cluster. A seed-driven harness (`NC_SIM_SEED`) runs pipelines over a fault-injecting storage layer that tears header writes mid-struct, flips single bits in savepoints and slabs, and stalls sinks for a chosen number of virtual ticks while poison pills (`0xEE`) arrive, and over a 30-line single-threaded `HashMap` oracle; property tests compare the engine's state array and emitted alerts with the oracle bit for bit across random events, barriers, mid-run kills and switches between one-, two- and three-stage topologies. The conformance matrix, golden fixtures, layout cross-check and `kill -9` crash harness belong to the same namespace.

### 5. Proving grounds (`NC-GYM`) and the showcase (`NC-ZOO`)

`gym/fraud-velocity` measures the crate in isolation: single-core throughput of the reference fraud chain and the cost of a topological upgrade (restore a one-stage savepoint into a three-stage pipeline). `gym/card-year` is the end-to-end proving ground: a seeded, replayable year of synthetic US credit card accounts taken through the whole payment path (card or wallet, terminal or checkout, acquirer, network with stand-in processing, issuer decision, the life of an approval, clearing, disputes, the statement, tokens and virtual card numbers) in one process. It shows engineers whether the first two public ideas hold under a workload with real rules and an attack for each claim it makes: messages are 128-byte records decided in place on 64-byte slots, and accounts, approvals and statements are entities whose savepoints must survive kills, storage faults and changes of topology. It does not exercise the third, zero-ETL ingress, because its generator writes `WireRecord`s directly. `zoo/` is the visual centerpiece, two exhibits on the crate's public API. `zoo/ants`, the colony war: two ant colonies of 200,000 agents simulated as 64-byte slots with fixed-point millimetre physics, rendered from those slots by `wgpu` instanced storage buffers in one draw call, scrubbed backward and forward through a ring of 64 barrier snapshots, and hot-swapped mid-battle from a one-stage to a three-stage rule pipeline that claims slack bytes, resuming from the same savepoint. `zoo/petri`, the dish: a grid of one cell per pixel of the display, each cell a 64-byte slot drawn straight from the slot bytes, advanced one tick per display refresh. At most one unit of matter enters per tick, at the bottom-left corner, as a creature that crawls, breeds and dies into remains, so the picture takes hours to fill, and the savepoint is the picture: a committed savepoint renders to a PNG without the process.

### Milestones

| Milestone | Scope | Status |
|---|---|---|
| **P1 Core** | `crates/nanocrick-abi`, `-core`, `nanocrick`, `-cli`: the workspace in its pivot layout, the storage seam the simulation harness drives, `slab_write_offset` in the header, the slack-claim restore path | implemented |
| **P2 DST** | `crates/nanocrick-dst`: `SimStorage`, virtual clock, torn-header, bit-rot and slow-sink faults, the `HashMap` oracle and property suite, `miri`-clean casts; `conformance/` trimmed to the Rust runtime | implemented; the `miri` run is a gap until a nightly toolchain is installed |
| **P3 Ingress** | `crates/nanocrick-ingress`: `mapping.yaml`, JSONL and Parquet adapters, xxHash64 and interner, the coat-check slab and claim-ticket egress | implemented; Kafka/Redpanda adapter and the derive macro `[D]` |
| **P4 Gym** | `gym/fraud-velocity`: Rust-only matrix, topological-upgrade benchmark, `RESULTS.md`; `gym/lob-matcher` | fraud harness and topological-upgrade benchmark implemented; LOB `[D]` |
| **P5 Zoo** | `zoo/ants`: simulation on the crate, `wgpu` renderer, DVR scrubber, `[H]` hot-swap | implemented and measured headless; the windowed run on the RTX 3080 is a gap (three window-only specs) |
| **P6 Petri** | `zoo/petri`: the dish on the crate, one cell per pixel, delta-fed `wgpu` renderer, PNG of a committed savepoint | implemented and measured headless; the windowed run on the RTX 3080 is a gap (window-only specs) |
| **P7 Card year** | `gym/card-year`: payment rules, seeded generator, operator chain and settlement tick on the crate, independent oracle, seeded kill schedule and simulator sweeps, `BREAKS.md`, `RESULTS.md` | areas 1 and 2 of its landing order implemented and attacked: one month of authorization, clearing and statements, then payments with a minimum payment; of area 3 the year 2028 runs for 1,000 accounts and is attacked under one schedule of 100 kills, growth in accounts is a gap; areas 4 to 10 (stand-in, the life of an approval, interest and fees, a rule added mid-year, disputes, tokens, the front of the path) are gaps |

## Distribution

A release publishes the Rust crates to crates.io under one version tag: `nanocrick` (the facade a program depends on) over `nanocrick-abi` and `nanocrick-core`, plus `nanocrick-ingress`, `nanocrick-dst` and `nanocrick-datagen`. `nc-cli`, the conformance tools, the gym and the zoo are built from the repository. There are no other language runtimes: the Go and Elixir reference runtimes and the cross-runtime handshake were retired at tag `polyglot-final` (`docs/decisions/embeddable-rust-pivot.md`), and the formats stay language-neutral by construction, every byte defined by a copybook and checked against the C header.

## Reference Hardware Profile

Measurements are stated against one development machine: Intel i5-12600K (6 P-cores, 4 E-cores, 20 MB L3, AVX2 and SHA-NI, no AVX-512), 32 GB RAM, NVIDIA RTX 3080 12 GB, Samsung 970 EVO Plus NVMe, running WSL2 (correctness and benchmarks; a benchmark declares its platform). The zoo renders on the RTX 3080 natively; headless checks use the Mesa software adapter.

## Target Users

- **Engineers with one big machine** who run risk engines, reconcilers, matchers and feature pipelines that fit in RAM and want predictable tail latency without a cluster.
- **Teams replaying production data** who have Parquet dumps and JSONL logs and want to backtest a rule change over yesterday's traffic locally, with crash-safe resumption.
- **Deterministic simulation developers** who drive fixed-rate integer state through the same records, slots and savepoints, and render it straight from the state array.

## Goals

- **One observable behavior across topologies.** For a given ingress stream, operator chain and slot count, every stage partition (`3`, `2,1`, `1,1,1` for a three-operator chain), batch size and ring capacity produces byte-identical egress, dead letters and savepoint exports, and a savepoint committed under one partition restores under any other.
- **Applications bring their own records and state.** A program declares an application layout (`0x80..=0xFF`) and profile (`0x8000..=0xFFFF`) and runs them under the same validation, ownership, ordering and savepoint rules as the catalogue, without editing a copybook.
- **Zero steady-state hot-path allocation.** Records and slots are mutated in place in pre-allocated, cache-line-aligned buffers and bounded rings.
- **Crash safety at any instruction.** `kill -9`, a torn header write or a flipped bit never loses a committed epoch and never goes undetected. For a loss of power the claim is narrower. It covers the two savepoint images, on storage that behaves as the loss model of the state LLD says (`state-design.md` §5.1, which names the file systems this is assumed of), and it is tested against that model in memory, not by cutting the power of a device.
- **Zero-ETL ingress.** Existing Parquet, JSONL and JSON data is ingested from a YAML mapping; no user writes Rust to get data in, and variable-length payloads never cost the hot loop.
- **Proof on a laptop.** Every reliability claim is a `cargo test` that runs in minutes with no network and no cloud account.

## Non-Goals

- **Dynamic or self-describing schemas on the hot path.** JSON, Protobuf, Avro and strings are parsed only at the ingress boundary.
- **Floating-point state or non-deterministic headers.** No IEEE-754 in slots, records or headers; no wall-clock time, hostnames, PIDs or runtime identity in any file the engine writes.
- **Live `mmap` mutation, `fork()` snapshots, implicit EOF commits.** Live state is never a mapping of a savepoint; end of input without a CHECKPOINT never commits.
- **Clusters, brokers and orchestration.** One process; Kafka/Redpanda is an ingress adapter reading JSON, not a coordination layer; no cloud infrastructure manifests.
- **Other language runtimes.** Rust only. The C header and copybooks keep the formats readable from any language, but nanocrick ships no Go, Elixir or JVM runtime.

## Tenets

- **Mechanical sympathy over schema flexibility.** Lean toward fixed-width, cache-line-aligned layouts and in-place `Pod` views over self-describing or evolving schemas.
- **Bit-exact determinism over runtime ergonomics.** Lean toward wrapping two's-complement integer arithmetic, truncating division, disjoint byte ownership and tombstone-preserved ingress order over floating point or completion-order emission.
- **Bounded memory and atomic crash safety over in-place convenience.** Lean toward pre-allocated rings, isolated live state and header-last A/B incremental Merkle commits over unbounded queues, live file mutation or `fork()`.
- **Hot-path isolation over integrated convenience.** Lean toward hashing or coat-checking variable-length data at the boundary and keeping analytics, UIs and query engines out of band over carrying them through the stream.
- **Scale up before scale out.** Lean toward making one core and one NVMe do more over adding a second machine; a cluster is a last resort, not a default.
- **Local deterministic proof over cloud-scale evidence.** Lean toward a seeded simulation that reproduces a failure on demand over a fleet test that observes it once.

## System Design

```mermaid
flowchart TD
    subgraph CORE["crates/ (NC-CORE sub-HLD)"]
        ABI["nanocrick-abi (NC-CORE-ABI)<br/>copybooks + nanocrick_abi.h<br/>WireRecord 128B | StateSlot 64B | SavepointHeader 128B<br/>ordered validation, DLQ reasons, operator ABI"]
        STATE["nanocrick-core::state, savepoint (NC-CORE-STATE)<br/>entity-indexed slot table + 4 KiB dirty bitmaps<br/>A/B images B.a / B.b, header last, Merkle 64 KiB<br/>storage seam, slab_write_offset, slack claim"]
        RT["nanocrick-core::pipeline, nanocrick, nanocrick-cli (NC-CORE-RT)<br/>operator chains 3 | 2,1 | 1,1,1<br/>tombstone SPSC rings, terminal writer, TICK handlers"]
        ABI --> STATE --> RT
    end
    subgraph INGRESS["crates/nanocrick-ingress (NC-INGRESS)"]
        MAP["mapping.yaml projection<br/>JSONL | Parquet | Kafka JSON [D]"]
        HASH["edge hashing: xxHash64, dense interner"]
        COAT["coat check: slab.bin + 16B ticket<br/>claim-ticket egress on ALERT"]
    end
    subgraph DST["crates/nanocrick-dst + conformance/ (NC-DST sub-HLD)"]
        SIM["sim (NC-DST-SIM)<br/>SimStorage: torn header, bit rot, slow sink<br/>HashMap oracle + proptest differential"]
        CONF["conformance (NC-DST-CONF)<br/>datagen G1-G3/A1, layout cross-check<br/>matrix runner, kill -9 harness"]
    end
    subgraph GYM["gym/ (NC-GYM sub-HLD)"]
        FRAUD["fraud-velocity (NC-GYM-FRAUD)<br/>single-core throughput, topological upgrade, RESULTS.md"]
        LOB["lob-matcher (NC-GYM-LOB) [D]"]
        CARD["card-year (NC-GYM-CARD sub-HLD)<br/>a seeded year of card payments, end to end<br/>intake operators + settlement tick<br/>independent oracle, seeded kill schedule"]
    end
    subgraph ZOO["zoo/ (NC-ZOO sub-HLD)"]
        ANTS["ants (NC-ZOO-ANTS)<br/>200,000 ants in 64B slots<br/>wgpu SSBO instanced draw<br/>DVR ring of 64 snapshots, [H] hot-swap"]
        PETRI["petri (NC-ZOO-PETRI)<br/>one cell per pixel in 64B slots<br/>one spawn per tick at the corner<br/>savepoint rendered to PNG"]
    end
    CORE --> INGRESS
    CORE --> DST
    CORE --> GYM
    DST --> GYM
    CORE --> ZOO
    INGRESS --> DST
```

## Key Design Decisions

| Decision | Chosen Approach | Alternatives Considered | Rationale |
|---|---|---|---|
| **Scope and runtime** | One Rust workspace: library crates, a CLI, a simulation harness, an ingress crate, a gym and a visual showcase (`docs/decisions/embeddable-rust-pivot.md`) | Polyglot runtimes (Rust, Go, Elixir) with a cross-runtime handshake; cloud deployment manifests; a cluster mode | One implementation per feature and one toolchain; the formats stay language-neutral through the copybooks and C header without a second runtime to prove it. Given up: running evidence that another language reproduces the bytes. |
| **Canonical layout source** | Copybooks (`crates/nanocrick-abi/copybooks/NC*.cpy`) mirrored by `nanocrick_abi.h` and the Rust `Pod` structs, cross-checked by `conformance/layout/` | C header alone; Protobuf / FlatBuffers / Cap'n Proto | Copybooks state every offset declaratively, including `REDEFINES`, and compile under GnuCOBOL as an independent checker of the C and Rust views. Public documentation leads with the Rust structs; the copybooks are the referee. |
| **Savepoint atomicity** | Two images `B.a` / `B.b`, each with its own 128-byte header, dirty 4 KiB pages written in place, header written last; an image of unknown content is replaced through a temporary file and a rename; restore selects the valid image with the highest `epoch_id` | One file with two 64-byte ping-pong headers over a single slot array; copy + rename of the whole image every barrier; live `mmap`; `fork()` | A single shared slot array cannot be torn-write immune: dirty pages of epoch `N` overwrite bytes that epoch `N-1`'s checksum covers, so a crash mid-write leaves both headers unverifiable. Two images keep the previous epoch's bytes untouched while the next is written. After a restart the older image may be the only one on the device, so the first commit does not overwrite it; the price is room for a third image (`docs/intent/core/state/decisions/first-commit-after-restore.md`). Copy + rename writes the whole state every barrier; `mmap` mutation and `fork()` corrupt or stall under `kill -9`. |
| **State integrity** | Domain-separated SHA-256 Merkle tree over 64 KiB chunks, root in the header, header CRC-32 | CRC64 or XOR-fold over the whole slot array per barrier | The Merkle tree re-hashes only touched chunks, so a barrier costs `O(dirty)` rather than `O(state)`, and names the first corrupted chunk; a flipped bit anywhere fails verification. |
| **State identity** | Slots indexed by `domain_id` (entity), shared by every operator under disjoint byte masks, with reserved slack bytes per profile | State keyed by operator identity (Flink); one state object per operator | A savepoint committed by one topology restores under any other because the layout names entities, not stages; a new operator claims slack bytes instead of migrating files. |
| **Variable-length data** | Hash at the boundary (xxHash64, interner) or coat-check into `slab.bin` with a 16-byte ticket in the payload | Variable-length records; pointers into a heap; carrying strings in the 64-byte payload | The hot loop sees 128-byte records only; blobs cost one append on ingress and one positional read on the alerts that need them. |
| **Reliability evidence** | In-process fault injection through a storage seam plus a `HashMap` oracle under `proptest`, alongside the `kill -9` harness | Cloud chaos tests; `kill -9` alone | A seeded run reproduces a torn header or a bit flip on demand in milliseconds; `kill -9` cannot land a crash at a chosen byte. |
| **Multi-stage determinism** | Contiguous partitions of a disjoint-ownership chain, `op_scratch` for forward signals, SPSC rings carrying tombstones to one terminal writer | Arbitrary DAGs; shared mutable slot fields; per-stage DLQ writes; a re-sequencer | Disjoint ownership means stage threads never race; tombstones let the terminal stage write egress and DLQ in exact ingress order. |
| **State arithmetic** | Wrapping two's-complement integers, truncating division | Floats; checked or saturating arithmetic | Bit-identical transitions on CPU, in `wasm32` and in GPU shaders that read the same slots. |
| **The showcase lives here** | `zoo/` (both exhibits, `zoo/ants` and `zoo/petri`) is in this repository, on the crate's public API, like `gym/` | A separate repository pinning a revision (as the murmuration and quantum-bio applications do) | The showcase exists to prove this crate's speed and topological resilience and changes with it; applications with their own cadence stay outside (`docs/decisions/repository-split.md`). |

## Success Metrics

- **Layout cross-check (`conformance/layout/`)**: identical field-offset and size listings across C11, GnuCOBOL `-fixed` and `-free` (when `cobc` is present) and Rust.
- **Topology matrix (`conformance/runner/`)**: byte-identical `egress`, `dlq` and `savepoint export` across `partition {3, "2,1", "1,1,1"} × batch_size {1, 7, 4096} × ring_capacity {2, 1024}` on `G1`, `G2`, `G3` and `A1`, native and C operators.
- **Crash safety (`conformance/runner/` and `crates/nanocrick-dst/`)**: `kill -9` at random mid-epoch and mid-commit points, and simulated torn headers and bit flips, always restore the last committed epoch and produce byte-identical final outputs; every injected bit flip is detected.
- **Differential oracle (`crates/nanocrick-dst/`)**: 1,000 or more seeded runs with random events, poison pills, barriers, kills and topology switches match the `HashMap` oracle's state and alerts exactly.
- **Zero-ETL round trip (`crates/nanocrick-ingress/`)**: a JSONL or Parquet file ingested through a mapping, run through the fraud chain and emitted through the claim-ticket egress reproduces each alerted original payload byte for byte.
- **Card year under attack (`gym/card-year/`)**: the digest (SHA-256 over egress, dead letters and savepoint export) of a run under a seeded kill schedule equals the digest of the uninterrupted run, and the independent oracle predicts the same egress, dead letters and slots.
- **Measured, not promised (`gym/fraud-velocity/RESULTS.md`, `gym/card-year/RESULTS.md`, `zoo/ants/RESULTS.md`, `zoo/petri/RESULTS.md`)**: throughput, topological-upgrade time, frame rate and hot-swap resume time are recorded with the platform declared; EARS carries none of these numbers.

## References

- Canonical layouts: `crates/nanocrick-abi/copybooks/NC*.cpy`, `crates/nanocrick-abi/include/nanocrick_abi.h`
- Intent tree:
  - `docs/intent/core/core-design.md` (`NC-CORE` sub-HLD) over `abi/`, `state/`, `runtime/`
  - `docs/intent/ingress/ingress-design.md` and `ingress-specs.md` (`NC-INGRESS`)
  - `docs/intent/dst/dst-design.md` (`NC-DST` sub-HLD) over `sim/` and `conformance/`
  - `docs/intent/gym/hld-gym.md` (`NC-GYM` sub-HLD) over `fraud-velocity/`, `lob-matcher/` and `card-year/` (`card-year-design.md`, `NC-GYM-CARD` sub-HLD)
  - `docs/intent/zoo/zoo-design.md` (`NC-ZOO` sub-HLD) over `ants/` (`ants-design.md`, `ants-specs.md`, `NC-ZOO-ANTS`) and `petri/` (`petri-design.md`, `petri-specs.md`, `NC-ZOO-PETRI`)
- Project decisions: `docs/decisions/embeddable-rust-pivot.md`, `docs/decisions/repository-split.md`, `docs/decisions/rust-first-release.md` (superseded by the pivot for the runtimes it kept); `docs/decisions/positioning.md` (what the crate adds for a team that already runs Flink, the landscape, and where it is weaker)
