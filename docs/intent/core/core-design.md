---
parent: high-level-design
prefix: NC-CORE
---

# core — Sub-HLD (`NC-CORE`)

Parent: `docs/high-level-design.md`. This node owns no EARS; its three leaf LLDs do.

## Purpose

`NC-CORE` is the embeddable library at the centre of nanocrick: the crates a program adds to run a stateful stream pipeline inside its own process, and the CLI that runs the same pipelines from the command line. It carries the two ideas of the HLD that live in the engine itself:

- **Cache-line native streaming.** Every record is a 128-byte `WireRecord` (a 64-byte envelope and a 64-byte payload) and every unit of keyed state a 64-byte `StateSlot`, both `#[repr(C, align(64))]` plain-old-data structs viewed in place with `bytemuck`. Records are validated in a fixed order and dead-lettered with an exact reason code; an operator chain runs in one to three stages joined by bounded single-producer single-consumer rings carrying tombstones, so the terminal stage writes egress and dead letters in ingress order without a re-sequencer. Steady-state processing allocates nothing.
- **Entity-indexed savepoints that survive topology changes.** State is a flat array of slots indexed by `domain_id`, the entity, and shared by every operator under disjoint byte masks. A CHECKPOINT barrier drains every stage before the state is committed, so a savepoint names entities, never stages, and restores under any partition of the chain and under any chain of the same profile and slot count. Commits alternate between two images (`B.a`, `B.b`), each verified by a domain-separated SHA-256 Merkle tree over 64 KiB chunks. An image whose content the store knows is written in place, dirty page by dirty page with its header last; one whose content it does not know, which the first commit after a restart always meets, is replaced by a whole new file through a rename.

The third idea, zero-ETL ingress, is built on this node by `NC-INGRESS`; the savepoint header and the source contract carry the cursor of its sidecar slab (`state/`, `runtime/`).

`NC-INGRESS`, `NC-DST`, `NC-GYM` and `NC-ZOO` depend on this node; this node depends on none of them. Downstream repositories depend on its published crates (HLD, Distribution).

## Children

| Leaf | Prefix | Code | Owns |
|---|---|---|---|
| `abi/` | `NC-CORE-ABI` | `crates/nanocrick-abi` (lib `nc_abi`) | The copybooks (canonical layouts), `nanocrick_abi.h`, the Rust `Pod` structs, the status, layout and reason code spaces, the record validation contract, the operator ABI, application layout and profile ids. |
| `state/` | `NC-CORE-STATE` | `crates/nanocrick-core` (lib `nc_core`: state table, savepoints, restore) | The entity-indexed live state table, dirty-page tracking, the A/B savepoint images and their header (including `slab_write_offset`), Merkle integrity, the commit and restore protocols, the storage seam, slack-byte claims on restore, canonical export. |
| `runtime/` | `NC-CORE-RT` | `crates/nanocrick-core` (pipeline), `crates/nanocrick` (facade), `crates/nanocrick-cli` (binary `nc-rust`) | Operator chains, topology partitions, stage rings, barrier and tick alignment, the source, sink and DLQ contracts (including a source's sidecar cursor), ownership enforcement, the public Rust API and its packaging, the `nc-rust` CLI, exit codes, characteristics. |

Dependency order: `abi` ← `state` ← `runtime`. Cascades flow in that direction. The conformance tooling (fixtures, layout cross-check, topology matrix, crash harness) is not part of this node: it belongs to `NC-DST` (`docs/intent/dst/`), which tests this node from outside.

Record validation and poison isolation are part of the ABI contract (`NC-CORE-ABI` §5) and are enforced by the runtime. The Tier-2 wasm sandbox is a deferred section of the ABI's operator contract. There is no separate security leaf.

## Cross-cutting rules

1. **Copybooks are canonical.** `crates/nanocrick-abi/copybooks/NC*.cpy` define every byte, except the payload bytes of an application layout and the slot bytes of an application profile, which the application defines and the library treats as opaque (`abi/` §7.1, §8.1). `crates/nanocrick-abi/include/nanocrick_abi.h` and the Rust `Pod` structs are checked against them field by field.
2. **One observable behavior across topologies.** For a given ingress stream, operator chain and slot count, every topology partition, every batch size and every ring capacity produces byte-identical egress, DLQ and savepoint export files, and a savepoint committed under one partition restores under any other.
3. **Live state is never the savepoint.** Live state is process memory; savepoints are separate files written at barriers. A reader may map a committed image read-only; live state is never a mapping of one, and `fork()` is never used to snapshot it.
4. **Integer semantics.** All arithmetic is two's complement and wraps at its declared width. Unsigned differences wrap at 64 bits. Division truncates toward zero. No floating point touches state, records or headers.
5. **Determinism of artifacts.** No file written by the library or the CLI contains wall-clock time, host names, process ids or build identity.

## Reference machine

Estimates and benchmarks are stated against: Intel i5-12600K (6 P-cores with 48 KB L1d and 1.25 MB L2 each; 4 E-cores sharing 2 MB L2; 20 MB L3; AVX2 and SHA-NI, no AVX-512), 32 GB RAM, RTX 3080 12 GB, NVMe storage. Estimates are hypotheses until `gym/fraud-velocity/RESULTS.md` records measurements.
