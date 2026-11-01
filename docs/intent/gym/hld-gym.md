---
parent: high-level-design
prefix: NC-GYM
---

# gym — Academic & Isolated Proving Grounds (`NC-GYM`)

Parent: `docs/high-level-design.md`. This node is a sub-HLD and owns no EARS; its child leaves do.

## 1. Context and Design Philosophy

`gym/` contains isolated proving-ground workloads that exercise `libraries/` under controlled stress conditions with zero external UI, web server, or database dependencies. All canonical operator chains (`fraud.spend`, `fraud.velocity`, `fraud.geo`) and deterministic SplitMix64 fixture generators live in `libraries/conformance/` (`NC-LIB-CONF`), so `gym/` depends strictly downward on `libraries/`. Each workload is a child leaf node with its own EARS prefix under `NC-GYM`:

| Proving Ground | Path | Prefix | Milestone Scope | Layout & Profile |
|---|---|---|---|---|
| Fraud Velocity Benchmark | `gym/fraud-velocity/` | `NC-GYM-FRAUD` | **Active (M1–M4); M5 Perf Pass `[D]`** | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) (`[D]` `NC_PROFILE_ACCOUNT_WINDOWED` 3) |
| LOB Matcher | `gym/lob-matcher/` | `NC-GYM-LOB` | Design-Only (`[D]`) | `NC_LAYOUT_LOB_ORDER` (2), `NC_PROFILE_ACCOUNT` / LOB slab |
| Chaos Backpressure | `gym/chaos-backpressure/` | `NC-GYM-CHAOS` | Design-Only (`[D]`) | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) |
| Dual-Stream Join | `gym/dual-stream-join/` | `NC-GYM-JOIN` | Design-Only (`[D]`) | `NC_LAYOUT_CLEARING_AUTH` (4) / `SETTLE` (5), `NC_PROFILE_ACCOUNT` (1) |
| Quantum-Bio Parity Harness | `gym/quantum-bio/` | `NC-GYM-QUGB` | **Active**: ordered-structure parity implemented; bulk-tube scaling solver implemented (periodic supercells to 10,000 spirals, anchored to the open tube up to 200); MD-ensemble targets `[D]` (the local ensemble's dimer QY is 0.129–0.132 against the published 0.135); backflow `[D]` | `NC_PROFILE_TUBULIN_DIMER` (4); floating-point solver under the HLD exemption |

## 2. Children

| Leaf | Design | Prefix |
|---|---|---|
| `fraud-velocity/` | `fraud-velocity/fraud-velocity-design.md` | `NC-GYM-FRAUD` |
| `lob-matcher/` | `lob-matcher/lob-matcher-design.md` | `NC-GYM-LOB` |
| `chaos-backpressure/` | `chaos-backpressure/chaos-backpressure-design.md` | `NC-GYM-CHAOS` |
| `dual-stream-join/` | `dual-stream-join/dual-stream-join-design.md` | `NC-GYM-JOIN` |
| `quantum-bio/` | `quantum-bio/quantum-bio-design.md` | `NC-GYM-QUGB` |

## 3. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Harness vs. reference operator location** | Reference fraud operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) and datagen live in `libraries/conformance/`; `gym/fraud-velocity/` holds only the benchmark harness and `RESULTS.md` | Defining the fraud operators inside `gym/fraud-velocity/` | Preserves the strict one-way dependency boundary (`gym/`, `zoo/`, `museum/` depend only on `libraries/`). |
