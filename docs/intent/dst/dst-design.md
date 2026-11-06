---
parent: high-level-design
prefix: NC-DST
---

# dst — Sub-HLD (`NC-DST`)

Parent: `docs/high-level-design.md`. This node owns no EARS; its two leaf LLDs do.

## Purpose

`NC-DST` is the evidence that nanocrick does what `NC-CORE` claims: one observable behavior across topologies, nothing committed ever lost, every corruption detected. It holds the two kinds of proof the HLD promises on a laptop, with no network and no cloud account:

- **Deterministic simulation (`sim/`).** The real pipeline runs in process over a storage layer, a source and sinks that the harness controls. Every fault (a crash after any file operation, a header write torn at a chosen byte, a single flipped bit, a sink that stops accepting records) is a value in a plan drawn from one seed, and every result is compared with an independent single-threaded `HashMap` model of the reference chain. A failure reproduces from one printed line.
- **Out-of-process conformance (`conformance/`).** The `nc-rust` binary runs golden fixtures across every partition, batch size, ring capacity, ownership setting and operator implementation, and its output digests are compared with committed ones; the record and savepoint layouts are cross-checked field by field between the C header, the copybooks (GnuCOBOL, when installed) and the Rust structs; a `kill -9` harness kills the real process mid-epoch and mid-commit.

The two are complementary. The simulation chooses the instant of a fault exactly and runs thousands of cases in a `cargo test`, but runs inside one process through trait seams. Conformance exercises the shipped binary, the real file system and real signals, but can choose a crash point only among the named fault points of the `fault-inject` build.

This node depends on `NC-CORE` (the crates under test) and, for the slab fault of the simulation, on `NC-INGRESS`. Nothing depends on it except the gym, which reuses the conformance runner's cell primitives and the reference fraud chain.

## Children

| Leaf | Prefix | Code | Owns |
|---|---|---|---|
| `sim/` | `NC-DST-SIM` | `crates/nanocrick-dst` (lib `nc_dst`, published) | Seeds and cases (`NC_SIM_SEED`, `NC_SIM_CASES`), the virtual clock, `SimStorage` (the in-memory implementation of the state LLD's `Storage` seam) with its operation log, `SimSource` and `SimSink`, the fault plan (crash, torn write, bit flip, slow sink), the torn-header and bit-flip sweeps, the `HashMap` oracle and the `proptest` differential suite, the `miri` target, `crates/nanocrick-dst/RESULTS.md`. |
| `conformance/` | `NC-DST-CONF` | `conformance/{layout,operators,runner,fixtures}`, `crates/nanocrick-datagen` (lib `nc_datagen`, bin `nc-datagen`) | The reference fraud chain and the application chain (native and Tier-1 C), the SplitMix64 fixture generator, golden fixtures `G1`–`G3`, `A1` and crash fixture `K1`, the layout cross-check, the matrix runner, the `kill -9` crash harness, the syscall-order and RSS checks. |

Dependency between the leaves: `sim/` → `conformance/`. The simulation reuses the conformance leaf's SplitMix64 generator (`nc_datagen::SplitMix64`) and states its oracle against the conformance leaf's fraud chain rules, which it re-implements independently. Cascades flow from `conformance/` to `sim/`: a change to the reference chain's rules changes the oracle, never the reverse.

## Cross-cutting rules

1. **The engine under test is unmodified.** Both leaves drive production code through its public seams: the CLI contract and the `fault-inject` build for conformance; the `Storage`, `Source`, `Sink`, `Operator` and `TickHandler` traits for the simulation. The only test-only code in `NC-CORE` is the `fault-inject` feature's named fault points, which compile to nothing without the feature; the simulation needs none of it.
2. **One seed, one result.** Every random choice in either leaf derives from a SplitMix64 stream with a stated seed, and the seed of every failing case or random kill loop is printed. In the simulation no outcome depends on wall-clock time: wall time only bounds how long a hung run may take before it is reported as a failure. In the crash harness the kill delays are seeded, but where a kill lands depends on timing, so the harness requires the same final bytes wherever it lands.
3. **Compare exports, not images.** Savepoint comparisons use the canonical export (the selected valid image's bytes, state LLD §7), because which of `B.a` and `B.b` holds an epoch depends on restore history.
4. **Missing is not passing.** An optional tool that is absent (`cobc`, `strace`, the nightly `miri` component) is reported as unavailable, with an incomplete verdict where the tool's harness has one; it never counts as a pass and never as a failure of the tree.
5. **No performance numbers in EARS.** Counts of cases, faults and detections, and any wall time, go to `crates/nanocrick-dst/RESULTS.md` or `gym/fraud-velocity/RESULTS.md`, never into a requirement.

## Gates

- `cargo test -p nanocrick-dst` (the short simulation suite); the long suite runs with `NC_SIM_CASES=1000` and records its summary line in `crates/nanocrick-dst/RESULTS.md` (`NC_SIM_RESULTS=1`); `cargo +nightly miri test -p nanocrick-dst --test ub` where the `miri` component is installed.
- `cargo test -p nc-conformance -p nc-layout`; the GnuCOBOL leg and the syscall-order check are reported unavailable without `cobc` and `strace`.

## Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Where conformance lives | Under `NC-DST`, beside the simulation | Inside `NC-CORE` as a fourth leaf | Conformance tests `NC-CORE` from outside, through the binary and the formats; placing it with the other evidence keeps `NC-CORE` free of test tooling and gives one node that owns every reliability claim of the HLD. |
| Two leaves, not one | `sim/` (in-process, seeded, oracle) and `conformance/` (out-of-process, golden digests, real signals) | One leaf for all verification | The two have different seams, toolchains and failure reports; each is large enough to need its own design, and the simulation is a published crate while the conformance tools are built from the repository. |
| Reliability evidence | In-process fault injection through the storage seam and an oracle, plus the `kill -9` harness | `kill -9` alone; cloud chaos tests | A signal cannot land at a chosen byte of a header write or flip one bit; a seeded in-process plan can, in milliseconds, and reproduces on demand. `kill -9` stays because only it exercises the real binary, file system and signal path. |
| Oracle independence | The simulation re-implements the reference chain's rules from the conformance LLD's text | Reusing the native operators as the oracle | An oracle that shares the engine's operator code agrees with the engine's bugs. |

## References

- `docs/high-level-design.md` §4 (Deterministic simulation testing), Success Metrics
- `docs/intent/core/state/state-design.md` §5 (commit), §6 (restore), §7 (export), §9 (storage seam)
- `docs/intent/core/runtime/runtime-design.md` §2–§5 (stages and rings, determinism, barriers and ticks, sources and sinks)
- `docs/intent/ingress/ingress-design.md` §5–§6 (coat-check slab, claim-ticket egress)
- `docs/intent/dst/sim/sim-design.md`, `docs/intent/dst/conformance/conformance-design.md`
