---
parent: high-level-design
prefix: NC-GYM
---

# gym — Academic & Isolated Proving Grounds (`NC-GYM`)

Parent: `docs/high-level-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`
Specs: `gym-specs.md`
Targets: `gym/fraud-velocity/`, `gym/lob-matcher/`, `gym/chaos-backpressure/`, `gym/dual-stream-join/`

## 1. Context and Design Philosophy

`gym/` contains four isolated proving-ground workloads that exercise `libraries/` under controlled stress conditions with zero external UI, web server, or database dependencies. Each workload maps to a within-leaf EARS spec facet under `NC-GYM`:

| Proving Ground | Path | Spec Facet | Milestone Scope | Layout & Profile |
|---|---|---|---|---|
| Fraud Velocity | `gym/fraud-velocity/` | `NC-GYM-FRAUD` | **Active (M1–M4 + M5 Perf Pass)** | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) |
| LOB Matcher | `gym/lob-matcher/` | `NC-GYM-LOB` | Design-Only (`[D]`) | `NC_LAYOUT_LOB_ORDER` (2), `NC_PROFILE_ACCOUNT` / LOB slab |
| Chaos Backpressure | `gym/chaos-backpressure/` | `NC-GYM-CHAOS` | Design-Only (`[D]`) | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) |
| Dual-Stream Join | `gym/dual-stream-join/` | `NC-GYM-JOIN` | Design-Only (`[D]`) | `NC_LAYOUT_CLEARING_AUTH` (4) / `SETTLE` (5), `NC_PROFILE_ACCOUNT` (1) |

## 2. Fraud Velocity (`gym/fraud-velocity/`, facet `NC-GYM-FRAUD`) — [Active M1–M4 + M5]

### 2.1 Operator chain (`layout_id = 1 FRAUD_AUTH`, `profile_id = 1 ACCOUNT`)

The fraud-velocity pipeline runs a three-operator chain over `nc_account_state_t` (`NCSTATE.cpy`). The three operators own pairwise-disjoint slot bytes and `op_scratch` bytes:

| Index | Name | Owned slot bytes (mask) | Owned scratch (mask) | Algebra flags |
|---|---|---|---|---|
| 0 | `fraud.spend` | bytes `0..7`, `32` (`0x0000_0001_0000_00FF`) | byte `0` (`0x0001`) | `ASSOCIATIVE \| COMMUTATIVE \| STICKY_ONLY` |
| 1 | `fraud.velocity` | bytes `8..15`, `33` (`0x0000_0002_0000_FF00`) | byte `1` (`0x0002`) | `ASSOCIATIVE \| COMMUTATIVE \| STICKY_ONLY` |
| 2 | `fraud.geo` | bytes `16..31`, `34` (`0x0000_0004_FFFF_0000`) | none (`0x0000`) | none (order-dependent) |

Because `SSA-RISK-SPEND` (byte 32), `SSA-RISK-VELOCITY` (byte 33), and `SSA-RISK-GEO` (byte 34) share 64-bit word 4 (bytes `32..39`) of `StateSlot` and only transition `0 -> 1`, all three operators satisfy the Elixir `:atomics` word-sharing rule (`runtime-design.md` §3, §6.3).

#### Operator 0: `fraud.spend` (first operator)
1. If `rec.timestamp_ns == 0`: return `NC_VERDICT_REJECT` (`3`). The host restores the slot snapshot and routes the record to the DLQ with `dlq_stage = 0` and `dlq_reason = NC_DLQ_OPERATOR_REJECT` (`11`).
2. `slot.total_spend_cents = wrapping_add_i64(slot.total_spend_cents, rec.primary_value)`.
3. If `rec.primary_value > 500_000` (strictly greater than $5,000.00 in cents): set `slot.risk_flags[0] = 1` (sticky `0 -> 1`).
4. Set `rec.op_scratch[0] = slot.risk_flags[0]`.
5. Return `NC_VERDICT_PASS` (`0`).

#### Operator 1: `fraud.velocity` (middle operator)
1. `slot.tx_count = wrapping_add_u64(slot.tx_count, 1)`.
2. If `slot.tx_count > 25`: set `slot.risk_flags[1] = 1` (sticky `0 -> 1`).
3. Set `rec.op_scratch[1] = slot.risk_flags[1]`.
4. Return `NC_VERDICT_PASS` (`0`).

#### Operator 2: `fraud.geo` (last operator)
1. Let `seen = (slot.last_timestamp_ns != 0)` and `late = seen && (rec.timestamp_ns < slot.last_timestamp_ns)`.
2. If `seen && !late && (rec.secondary_value != slot.last_geo_hash) && ((rec.timestamp_ns - slot.last_timestamp_ns) < 60_000_000_000)`: set `slot.risk_flags[2] = 1` (sticky `0 -> 1`).
3. If `!late`: set `slot.last_timestamp_ns = rec.timestamp_ns` and `slot.last_geo_hash = rec.secondary_value`. *(A late record updates neither `last_timestamp_ns` nor `last_geo_hash` and skips the geo rule in step 2.)*
4. If `(rec.op_scratch[0] | rec.op_scratch[1] | slot.risk_flags[2]) != 0`: return `NC_VERDICT_EMIT` (`1`); else return `NC_VERDICT_PASS` (`0`).

Each operator reads only slot bytes it owns plus record bytes. The emit decision in `fraud.geo` uses `rec.op_scratch[0]` and `rec.op_scratch[1]` (the as-of-this-record flags from `fraud.spend` and `fraud.velocity`) together with its own `slot.risk_flags[2]`, guaranteeing that partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) produce byte-identical `egress`, `dlq`, and `savepoint export` files.

### 2.2 M5 Hardware-Sympathetic Optimization Pass & `RESULTS.md`

After M1–M4 conformance passes across all three runtimes, `gym/fraud-velocity/` drives the M5 optimization pass on the reference machine (`Julian-desktop`: i5-12600K 6P+4E, AVX2 + SHA-NI, 32 GB RAM, Samsung 970 EVO Plus / 980 Gen3 NVMe), implemented in `nc-rust` first behind individual CLI/feature flags:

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

## 3. Limit Order Book Matcher (`gym/lob-matcher/`, facet `NC-GYM-LOB`) — [Design-Only `[D]`]

Operates on `NC_LAYOUT_LOB_ORDER` (`layout_id = 2`, `nc_lob_order_payload_t` in `nanocrick_abi.h`):
- `domain_id` = symbol index, `category_code` = message type (`1 NEW`, `2 CANCEL`, `3 MODIFY`, `4 EXEC_REPORT`), `primary_value` = signed `price_ticks` (`i64`), `secondary_value` = `quantity` (`u64`), payload carries `order_id`, `orig_order_id`, `trader_id`, `side` (`1 BUY`, `2 SELL`), `time_in_force` (`1 DAY`, `2 IOC`, `3 FOK`), and `order_type` (`1 LIMIT`, `2 MARKET`).
- Matches orders in deterministic price-time (FIFO) priority within pre-allocated fixed-capacity order slabs, benchmarked under both uniform and `Zipf(s=1)` symbol distributions.

## 4. Chaos Backpressure (`gym/chaos-backpressure/`, facet `NC-GYM-CHAOS`) — [Design-Only `[D]`]

Exercises the `NC-GYM-FRAUD` 3-operator chain (`1,1,1` partition) under simultaneous:
- High-rate poison-pill and validation-fault floods (`dlq_reason` codes `1..11`);
- Periodic slow-sink stalls on the terminal stage's egress and DLQ sinks, filling bounded SPSC rings to `ring_capacity`.
- Verifies that peak RSS stays within Characteristic `C3` (`runtime-design.md` §8) and that final `egress`, `dlq`, and `savepoint export` digests match an unstalled run byte-for-byte.

## 5. Dual-Stream Sequence-Window Join (`gym/dual-stream-join/`, facet `NC-GYM-JOIN`) — [Design-Only `[D]`]

Operates on `NC_LAYOUT_CLEARING_AUTH` (`layout_id = 4`) and `NC_LAYOUT_CLEARING_SETTLE` (`layout_id = 5`, `nc_clearing_payload_t` in `nanocrick_abi.h`):
- `domain_id` = merchant index, `primary_value` = `amount_cents` (`i64`), `secondary_value` = `match_key` (`u64`), payload carries `auth_sequence_id`, `window_id`, and `currency_numeric`.
- Reconciles `AUTH` and `SETTLE` records within a deterministic sequence window and emits unmatched break alerts on window expiry.

## 6. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Fraud chain decomposition** | Three disjoint-byte operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) communicating via `op_scratch[0..1]` | Single monolithic operator mutating all 40 bytes | Allows the exact same 3-operator chain to run as 1 stage (`3`), 2 stages (`2,1`), or 3 stages (`1,1,1`) with zero code changes and provable byte-for-byte equivalence. |
| **Late-record handling in `fraud.geo`** | When `seen && timestamp_ns < last_timestamp_ns`, skip the geo rule and update neither `last_timestamp_ns` nor `last_geo_hash` | Overwriting `last_timestamp_ns` with the older timestamp; or taking `max` while still updating `last_geo_hash` | Prevents out-of-order late records from regressing the account clock or corrupting the current geo anchor. |
| **First-operator validation (`timestamp_ns == 0`)** | `fraud.spend` returns `NC_VERDICT_REJECT` (`3`) when `timestamp_ns == 0` | Accepting zero timestamps or rejecting in later operators | Exercises the ABI's `OPERATOR_REJECT` (`11`) rollback path at index 0 while leaving `last_timestamp_ns == 0` unambiguous as the "never seen" sentinel in `fraud.geo`. |
| **Per-shard dirty tracking in M5** | Private 4 KiB dirty bitmaps per P-core shard, merged by bitwise OR at quiesced barriers | Atomic `fetch_or` on a single shared dirty bitmap | Avoids cross-core cache-line bouncing on hot bitmap words under uniform traffic and matches `state-design.md` §3. |
