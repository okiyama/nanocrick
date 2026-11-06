---
node: high-level-design
---

# Decision: An embeddable Rust crate, not a polyglot platform

## Context

nanocrick began as a "micro Apache Flink": a copybook-canonical binary contract implemented by three host runtimes (Rust, Go, Elixir/OTP) whose byte-identical outputs on a shared conformance matrix, a `kill -9` crash harness and a cross-runtime savepoint handshake were the evidence that its record and savepoint formats were language-neutral. A museum namespace held that handshake and design-only exhibits for a cold-path analytics reader and cloud deployment manifests (OpenTofu, Firecracker). Two applications built on the library (the murmuration exhibit and the quantum-bio harness) had already moved to their own repositories (`repository-split.md`), and the first release had been scoped to the Rust crates with Go and Elixir kept as unreleased reference runtimes (`rust-first-release.md`).

The product question is what nanocrick is *for*. The polyglot framing answers "a stream processor you can run in any language on any cluster", which competes with Flink on Flink's terms. The alternative answers "the DuckDB / SQLite of stream processing": an embeddable crate and CLI for one machine, for replaying and backtesting production data locally, and for deterministic simulation, where the pitch is that savepoints survive pipeline refactors and that reliability is proved by `cargo test`, not by a fleet.

Julian, 2026-11-06, set the direction: cut the Go and Elixir runtimes and the cloud manifests, focus the workspace on Rust (library, CLI, showcase), add a zero-ETL ingress crate and a deterministic simulation testing crate, and rebuild the showcase as an ant-colony simulation rendered from the state array.

## Decision Elements

**Gates**

- **G1, one canonical byte layout.** Every record, slot and header byte stays defined in one place and checked mechanically.
- **G2, nothing committed is lost.** Retired code and history stay reachable.

**Weighted criteria**

- **C1, cost per feature** — major. How many implementations and toolchains a feature needs before it ships.
- **C2, a clear product** — major. Whether a newcomer can say in one sentence what nanocrick is and when to pick it.
- **C3, reliability evidence** — major. What proves crash safety and determinism after the change.
- **C4, interoperability** — moderate. How a user with Parquet, JSONL or Kafka JSON gets data in and out.

## Options

### A. Keep the polyglot platform

Three runtimes, the handshake, the museum. **G1, G2: pass. C1: weak** — three implementations per catalogue change, five toolchains (Rust, Go, OTP, GnuCOBOL, strace) in the gate. **C2: weak** — the product reads as a smaller Flink. **C3: strong** — cross-language byte identity is live evidence. **C4: weak** — nothing ingests anything but nanocrick's own binary files.

### B. Rust library plus a thin compatibility layer

Keep Rust only, but keep the Go and Elixir *bindings* (layout readers, no runtime) so the layout cross-check stays six-way. **G1: pass. G2: pass. C1: moderate** — bindings still need updating on every copybook change. **C2: moderate. C3: moderate** — a layout check proves offsets, not behavior, so the bindings buy little over the C header. **C4: unchanged** without an ingress crate.

### C. Embeddable Rust crate, ingress and simulation harness

Remove the Go and Elixir runtimes, the handshake and the museum; keep the copybooks, the C header, the Rust crates and the conformance tooling (layout cross-check now C11, GnuCOBOL and Rust; matrix and crash harness over the Rust runtime). Add `nanocrick-ingress` (YAML mapping, JSONL and Parquet adapters, edge hashing, the coat-check slab) and `nanocrick-dst` (fault-injecting storage, virtual clock, a `HashMap` oracle under `proptest`). Rename the design tree to match: `NC-LIB` becomes `NC-CORE`, and conformance moves under `NC-DST`. **G1: pass** — the copybooks and header are unchanged and still cross-checked. **G2: pass** — the retired trees stay at tag `polyglot-final`. **C1: strong** — one implementation, one toolchain (plus optional `cobc`). **C2: strong. C3: strong in a different way** — in-process fault injection reproduces torn writes and bit flips on demand, which `kill -9` and a second language never could; given up: live evidence that another language reproduces the bytes. **C4: strong.**

## Selection

**C.** It is the only option that makes the product legible and lets a laptop prove the reliability claims, and it costs the one thing (cross-language runtime evidence) that the copybook-plus-C-header contract already covers by construction.

**Savepoint layout, kept as two images.** The pivot brief proposed a single `savepoint.bin` with two 64-byte ping-pong headers at `0..128` over one slot array. That layout was evaluated and rejected: the engine writes dirty 4 KiB pages in place, so epoch `N`'s pages overwrite bytes that epoch `N-1`'s checksum covers, and a crash mid-write leaves neither header verifiable against the array. The existing pair of images (`B.a`, `B.b`, each with its own header written last) is the ping-pong that gives the intended guarantee, and restore already selects the valid image with the highest epoch. The brief's 64-bit whole-array checksum was likewise not adopted: the Merkle tree re-hashes only touched chunks (`O(dirty)` per barrier) and locates the first bad chunk. The brief's other mechanisms (entity-indexed shared slots, a full drain on `0xFF` barriers, 24 reserved slack bytes claimable by a new operator) were already the design and are now named as such in `NC-CORE`.

**What this obligates.**

- Tag `polyglot-final` on the last commit holding `libraries/runtimes/nc-go`, `libraries/runtimes/nc-elixir` and `museum/`, and never delete it.
- `rust-first-release.md` stays as the record of the intermediate step; its obligation to keep Go and Elixir green is void.
- The spec prefixes `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT` become `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`, and `NC-LIB-CONF` becomes `NC-DST-CONF`, by mechanical rename of every ID, `@spec` annotation and prose reference in one commit; numbers are unchanged, so the history of each requirement is one `git log -S` away.
- Requirements that only a retired runtime could satisfy are deleted, not deferred.
- The copybooks remain canonical and the GnuCOBOL leg of the layout check remains available when `cobc` is installed; public documentation leads with the Rust structs and does not describe the project through COBOL.
- The showcase (`zoo/ants`) lives in this repository because it exists to prove this crate; applications with their own cadence still follow `repository-split.md`.

**What this forecloses.** No Go, Elixir or other language program can run a nanocrick pipeline; a reader in another language can only parse the files. A later second runtime starts from the C header and the specs, not from a passing implementation.
