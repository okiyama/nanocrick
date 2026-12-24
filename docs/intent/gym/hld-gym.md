---
parent: high-level-design
prefix: NC-GYM
---

# gym — Proving Grounds (`NC-GYM`)

Parent: `docs/high-level-design.md`. This node is a sub-HLD and owns no EARS; the leaves beneath it do.

## 1. Context and Design Philosophy

`gym/` holds proving-ground workloads that exercise the nanocrick crates with no UI, web server or database. They are of two kinds: benchmarks that measure the crates in isolation, and an end-to-end proving ground, the card year, that runs a whole application on the engine and tries to break it. Each workload is one or more Cargo packages in the root workspace. A gym package may depend on `crates/`, on `conformance/` and on packages of its own proving ground, never on another proving ground or on `zoo/`. From `conformance/` it takes shared definitions and tools: the reference fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`) is specified in `conformance/` (`NC-DST-CONF`, `docs/intent/dst/conformance/conformance-design.md` §3), and its SplitMix64 fixture generator is the `nanocrick-datagen` package in `crates/`. Nothing in `crates/` or `conformance/` depends on `gym/`.

Fault injection is divided by what it proves. Generic fault properties of the engine, such as a torn header, a flipped bit or a slow sink under poison pills on the reference chain, belong to the `NC-DST-SIM` leaf. An end-to-end proving ground carries the attack suite for its own pipeline: a seeded kill schedule, simulator sweeps built on the public parts of `nanocrick-dst`, and an oracle that shares no code with the engine. A break whose cause is in the engine is a defect of the `NC-CORE` leaf that owns the behavior.

| Proving Ground | Path | Prefix | Milestone | Layout & Profile |
|---|---|---|---|---|
| Fraud Velocity Benchmark | `gym/fraud-velocity/` (package `nc-gym-fraud`, binary `fraud-bench`) | `NC-GYM-FRAUD` | Rust-only matrix, topological-upgrade benchmark and `RESULTS.md` implemented | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) (`[D]` `NC_PROFILE_ACCOUNT_WINDOWED` 3) |
| LOB Matcher | `gym/lob-matcher/` | `NC-GYM-LOB` | `[D]` design only | `NC_LAYOUT_LOB_ORDER` (2), an order-slab profile to be defined |
| Card Year | `gym/card-year/` (package `nc-gym-card`, binary `card-year`), `gym/card-year/oracle/` (package `nc-gym-card-oracle`, no dependency on any nanocrick crate) | `NC-GYM-CARD` | areas 1 and 2 of its landing order and the year 2028 for 1,000 accounts implemented and attacked; growth in accounts and areas 4 to 10 are gaps (HLD P7 Card year) | application layout `0xA0`, application profile `0x8020` |

## 2. Children

| Child | Design | Prefix |
|---|---|---|
| `fraud-velocity/` | `fraud-velocity/fraud-velocity-design.md` | `NC-GYM-FRAUD` |
| `lob-matcher/` | `lob-matcher/lob-matcher-design.md` | `NC-GYM-LOB` |
| `card-year/` | `card-year/card-year-design.md`, a sub-HLD over four leaves: `rules/` (`NC-GYM-CARD-RULES`), `engine/` (`NC-GYM-CARD-ENGINE`), `world/` (`NC-GYM-CARD-WORLD`), `proof/` (`NC-GYM-CARD-PROOF`) | `NC-GYM-CARD` |

## 3. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Harness vs. reference operator location** | The reference fraud operators are specified in `conformance/` and implemented in `crates/nanocrick-cli` (native) and `conformance/operators/` (C); the fixture generator is `crates/nanocrick-datagen`; `gym/fraud-velocity/` holds only the benchmark harness, gym-only test operators and `RESULTS.md` | Defining the fraud operators inside `gym/fraud-velocity/` | Keeps the one-way dependency boundary: `gym/` depends on `crates/` and `conformance/`, never the reverse, so the conformance matrix and the benchmark run the same operators. |
| **Where fault injection lives** | Generic engine fault properties in `NC-DST-SIM`; an end-to-end proving ground carries the attack suite for its own pipeline | All fault injection in `NC-DST-SIM`; a proving ground that only measures | `NC-DST-SIM` runs the reference fraud chain and its oracle models that chain. Whether a payment application survives a kill depends on that application's operators, tick handler, manifest and rules, which `crates/` may not depend on. |
| **Card year as a sub-HLD** | `card-year/` is a sub-HLD over four leaves: `rules/`, `engine/`, `world/`, `proof/` | One leaf LLD holding rules, implementation, generator and evidence | The rules are written independently of the engine, so an oracle can be built from them alone and agreement with it is evidence. The oracle's author reads the rules leaf and nothing of the engine side, so a misreading of the rules in one is unlikely to repeat in the other. |
| **What a gym package may depend on** | `crates/`, `conformance/` and packages of its own proving ground | `crates/` alone; other proving grounds as well | The reference operators and the runner's process and digest helpers live in `conformance/`, and copying them would let two versions drift. Proving grounds stay independent of one another, so each can change or be removed alone. |
