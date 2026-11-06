---
parent: high-level-design
prefix: NC-CORE
---

# libraries — Sub-HLD (`NC-CORE`)

Parent: `docs/high-level-design.md`. This node owns no EARS; its four leaf LLDs do.

## Purpose

`libraries/` is the only first-party namespace that `gym/` and `museum/` may depend on, and the only part of this repository that downstream repositories depend on, by a pinned revision (HLD, Downstream Repositories). It provides a fixed-width binary contract, a crash-safe savepoint format, and a pipeline runtime whose observable behavior on the catalogue layouts and profiles (`abi/` §7–§8) is identical in Rust, Go and Elixir. Rust is the released runtime; Go and Elixir are unreleased reference runtimes kept green on the catalogue layouts and profiles, and new features land in Rust first (HLD, Distribution).

## Children

| Leaf | Prefix | Owns |
|---|---|---|
| `abi/` | `NC-CORE-ABI` | Copybooks (canonical layouts), `nanocrick_abi.h`, status/layout/reason code spaces, the record validation contract, the operator ABI. |
| `state/` | `NC-CORE-STATE` | Live state table, dirty-chunk tracking, A/B savepoint files, Merkle integrity, commit and restore protocol. |
| `runtime/` | `NC-CORE-RT` | Operator chains, topology partitions, SPSC stage rings, barrier alignment, source/sink/DLQ contracts, ownership enforcement, per-runtime APIs, CLI (`--operator-impl native\|c-ffi`), exit codes, characteristics. |
| `conformance/` | `NC-DST-CONF` | Reference 3-operator fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`), SplitMix64 datagen (uniform and Zipf), golden fixtures (`G1`–`G3`) with expected hashes, the layout cross-check, the conformance matrix runner, the kill -9 crash harness. |

Dependency order: `abi` ← `state` ← `runtime` ← `conformance`. Cascades flow in that direction.

Record validation and poison isolation are part of the ABI contract (`NC-CORE-ABI` §5) and are enforced by the runtime. The Tier-2 wasm sandbox is a deferred section of the ABI's operator contract. There is no separate security leaf.

## Cross-cutting rules

1. **Copybooks are canonical.** `crates/nanocrick-abi/copybooks/NC*.cpy` define every byte, except the payload bytes of an application layout and the slot bytes of an application profile, which the application defines and the library treats as opaque (`abi/` §7.1, §8.1). The C header and the Rust, Go and Elixir bindings are checked against them field by field.
2. **One observable behavior.** For a given ingress file, operator chain and slot count, every topology partition, every batch size and every ring capacity produces byte-identical egress, DLQ and savepoint export files, and so does every runtime on the catalogue layouts and profiles.
3. **Live state is never the savepoint.** Live state is process memory; savepoints are separate files written at barriers.
4. **Integer semantics.** All arithmetic is two's complement and wraps at its declared width. Unsigned differences wrap at 64 bits. Division truncates toward zero. No floating point touches state, records or headers.
5. **Determinism of artifacts.** No file written by the runtime contains wall-clock time, host names, process ids or runtime identity.

## Reference machine

Estimates and benchmarks are stated against: Intel i5-12600K (6 P-cores with 48 KB L1d and 1.25 MB L2 each; 4 E-cores sharing 2 MB L2; 20 MB L3; AVX2 and SHA-NI, no AVX-512), 32 GB RAM, RTX 3080 12 GB, NVMe storage. Estimates are hypotheses until `gym/fraud-velocity/RESULTS.md` records measurements.
