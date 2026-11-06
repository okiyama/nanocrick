---
parent: high-level-design
prefix: NC-GYM
---

# gym — Isolated Proving Grounds (`NC-GYM`)

Parent: `docs/high-level-design.md`. This node is a sub-HLD and owns no EARS; its child leaves do.

## 1. Context and Design Philosophy

`gym/` holds proving-ground workloads that measure the nanocrick crates in isolation, with no UI, web server or database. Each workload is a Cargo package in the root workspace that depends only on `crates/` and `conformance/`: the reference fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`) is specified in `conformance/` (`NC-DST-CONF`, `docs/intent/dst/conformance/conformance-design.md` §3), and its SplitMix64 fixture generator is the `nanocrick-datagen` package in `crates/`. Nothing in `crates/` or `conformance/` depends on `gym/`. Fault-injection workloads such as a slow sink under poison pills are simulation tests and belong to the `NC-DST-SIM` leaf, not to the gym.

| Proving Ground | Path | Prefix | Milestone (HLD P4 Gym) | Layout & Profile |
|---|---|---|---|---|
| Fraud Velocity Benchmark | `gym/fraud-velocity/` (package `nc-gym-fraud`, binary `fraud-bench`) | `NC-GYM-FRAUD` | Rust-only matrix and `RESULTS.md` implemented; topological-upgrade benchmark gap | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) (`[D]` `NC_PROFILE_ACCOUNT_WINDOWED` 3) |
| LOB Matcher | `gym/lob-matcher/` | `NC-GYM-LOB` | `[D]` design only | `NC_LAYOUT_LOB_ORDER` (2), an order-slab profile to be defined |

## 2. Children

| Leaf | Design | Prefix |
|---|---|---|
| `fraud-velocity/` | `fraud-velocity/fraud-velocity-design.md` | `NC-GYM-FRAUD` |
| `lob-matcher/` | `lob-matcher/lob-matcher-design.md` | `NC-GYM-LOB` |

## 3. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Harness vs. reference operator location** | The reference fraud operators are specified in `conformance/` and implemented in `crates/nanocrick-cli` (native) and `conformance/operators/` (C); the fixture generator is `crates/nanocrick-datagen`; `gym/fraud-velocity/` holds only the benchmark harness, gym-only test operators and `RESULTS.md` | Defining the fraud operators inside `gym/fraud-velocity/` | Keeps the one-way dependency boundary: `gym/` depends on `crates/` and `conformance/`, never the reverse, so the conformance matrix and the benchmark run the same operators. |
