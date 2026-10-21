---
parent: libraries
prefix: NC-LIB-CONF
---

# Conformance — Leaf LLD (`NC-LIB-CONF`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`
Specs: `conformance-specs.md`
Targets: `libraries/conformance/layout/`, `libraries/conformance/operators/`, `libraries/conformance/datagen/`, `libraries/conformance/fixtures/`, `libraries/conformance/runner/`

## 1. Scope

This LLD defines the shared verification infrastructure that proves every runtime (`nc-rust`, `nc-go`, `nc-elixir`) implements the ABI, state, and runtime contracts identically without depending upward on `gym/`, `zoo/`, or `museum/`:

- the 5-way layout conformance check (`libraries/conformance/layout/`);
- the canonical 3-operator reference fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo` in `libraries/conformance/operators/` and built into each runtime);
- the deterministic SplitMix64 fixture generator (`libraries/conformance/datagen/`) supporting uniform and Fisher–Yates-permuted `Zipf(s=1)` distributions;
- the canonical golden fixtures (`G1`, `G2`, `G3`, with $\ge 1$ bad record in every epoch of `G3`) and their expected SHA-256 digests;
- the cross-runtime conformance matrix runner (`runtime × partition × batch_size × ring_capacity`, including `nc-rust --operator-impl native|c-ffi`);
- the `kill -9` (`SIGKILL`) crash-recovery harness;
- `[D]` GPU-vs-CPU parity verification for associative operators.

## 2. Five-way layout conformance check (`libraries/conformance/layout/`)

`libraries/conformance/layout/fields.txt` lists every named field across `NC-WIRE-RECORD`, `NC-STATE-SLOT` (`ACCOUNT`, `ENTITY`, and `ACCOUNT-WINDOWED` profiles), `NC-SAVEPOINT-HEADER`, `NC-AUDIO-EVENT`, `NC-RING-HEADER`, `NC-KEYDIR-ENTRY`, `NC-OP-INFO`, and `NC-OP-CTX`.

The check executes five independent layout dumpers and asserts byte-for-byte identical `<record> <field> <offset> <size>` output across all five:
1. C11 / C++17 (`offsetof` and `sizeof` over `nanocrick_abi.h`, compiled with `-Wall -Wextra -Wpadded`).
2. GnuCOBOL (`cobc -fixed` and `cobc -free` over `libraries/abi/copybooks/NC*.cpy` using `ADDRESS OF` and `LENGTH OF`).
3. Rust (`core::mem::offset_of!` and `core::mem::size_of` over `nc-abi`).
4. Go (`unsafe.Offsetof` and `unsafe.Sizeof` over `nanocrick/nc`).
5. Elixir (`Nanocrick.ABI` field offset/width table and binary round-trip check).

## 3. Reference operator chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`)

The reference operator chain (`layout_id = 1 FRAUD_AUTH`, `profile_id = 1 ACCOUNT`) is defined in `libraries/conformance/` so conformance, `gym/fraud-velocity/`, and `museum/handshake/` share a single specification inside `libraries/`.

### 3.1 Ownership masks and algebra flags

The three operators own pairwise-disjoint slot bytes and `op_scratch` bytes over `nc_account_state_t` (`NCSTATE.cpy` Profile 1 `ACCOUNT`):

| Index | Name | Owned slot bytes (`owned_slot_bytes` mask) | Owned scratch (`owned_scratch_bytes` mask) | Algebra flags (`algebra_flags`) |
|---|---|---|---|---|
| 0 | `fraud.spend` | bytes `0..7`, `32` (`0x0000_0001_0000_00FF`) | byte `0` (`0x0000_0001`) | `ASSOCIATIVE \| COMMUTATIVE \| STICKY_ONLY` (`0x07`) |
| 1 | `fraud.velocity` | bytes `8..15`, `33` (`0x0000_0002_0000_FF00`) | byte `1` (`0x0000_0002`) | `ASSOCIATIVE \| COMMUTATIVE \| STICKY_ONLY` (`0x07`) |
| 2 | `fraud.geo` | bytes `16..31`, `34` (`0x0000_0004_FFFF_0000`) | none (`0x0000_0000`) | `STICKY_ONLY` (`0x04`, order-dependent on `16..31`) |

Because `SSA-RISK-SPEND` (byte 32), `SSA-RISK-VELOCITY` (byte 33), and `SSA-RISK-GEO` (byte 34) share 8-byte word 4 (bytes `32..39`) of `StateSlot` and only transition `0 -> 1`, all three operators declare `NC_ALG_STICKY_ONLY` (`0x04`) and satisfy the `nc-elixir` `:atomics` shared-word rule (`runtime-design.md` §3, §6.3).

### 3.2 Operator rules

#### Operator 0: `fraud.spend` (first operator)
1. If `rec.timestamp_ns == 0`: return `NC_VERDICT_REJECT` (`3`). The host restores the slot snapshot and routes the record to the DLQ with `dlq_stage = 0` and `dlq_reason = NC_DLQ_OPERATOR_REJECT` (`11`).
2. `slot.total_spend_cents = wrapping_add_i64(slot.total_spend_cents, rec.primary_value)`.
3. If `rec.primary_value > 500_000` (strictly greater than $5,000.00 in cents): set `slot.risk_flags[0] = 1` (sticky `0 -> 1`).
4. Set `rec.op_scratch[0] = slot.risk_flags[0]`.
5. Return `NC_VERDICT_PASS` (`0`).

#### Operator 1: `fraud.velocity` (middle operator)
1. Under Profile 1 (`NC_PROFILE_ACCOUNT = 1`, cumulative velocity):
   - `slot.tx_count = wrapping_add_u64(slot.tx_count, 1)`.
   - If `slot.tx_count > 25`: set `slot.risk_flags[1] = 1` (sticky `0 -> 1`).
   - Set `rec.op_scratch[1] = slot.risk_flags[1]`.
   - Return `NC_VERDICT_PASS` (`0`).
2. `[D]` Under Profile 3 (`NC_PROFILE_ACCOUNT_WINDOWED = 3`, deferred): additionally maintains the 12×`u16` rolling time-bucket ring (`window_buckets` at bytes `40..63`, `window_head` at bytes `35..36`).

#### Operator 2: `fraud.geo` (last operator)
1. Let `seen = (slot.last_timestamp_ns != 0)` and `late = seen && (rec.timestamp_ns < slot.last_timestamp_ns)`.
2. If `seen && !late && (rec.secondary_value != slot.last_geo_hash) && ((rec.timestamp_ns - slot.last_timestamp_ns) < 60_000_000_000)`: set `slot.risk_flags[2] = 1` (sticky `0 -> 1`).
3. If `!late`: set `slot.last_timestamp_ns = rec.timestamp_ns` and `slot.last_geo_hash = rec.secondary_value`. *(Late-record rule: a late record updates neither `last_timestamp_ns` nor `last_geo_hash` and skips the geo rule in step 2.)*
4. If `(rec.op_scratch[0] | rec.op_scratch[1] | slot.risk_flags[2]) != 0`: return `NC_VERDICT_EMIT` (`1`); else return `NC_VERDICT_PASS` (`0`).

Each operator reads only slot bytes it owns plus record bytes. The emit decision in `fraud.geo` uses `rec.op_scratch[0]` and `rec.op_scratch[1]` (the as-of-this-record flags from `fraud.spend` and `fraud.velocity`) together with its own `slot.risk_flags[2]`, guaranteeing that partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) produce byte-identical `egress`, `dlq`, and `savepoint export` files.

### 3.3 Tier-1 C ABI reference implementation (`libraries/conformance/operators/`)

In addition to each runtime's native implementation, `libraries/conformance/operators/fraud_ops.c` provides the canonical Tier-1 C ABI implementation exporting `nc_op_fraud_spend_{abi_version,info,apply,apply_batch}`, `nc_op_fraud_velocity_*`, and `nc_op_fraud_geo_*`. `nc-rust run --operator-impl c-ffi` links and invokes these C ABI entry points directly.

## 4. Deterministic fixture generator (`libraries/conformance/datagen/`)

### 4.1 SplitMix64 PRNG

State is a single `u64` initialized to `--seed`. Each step advances state with wrapping 64-bit arithmetic:
```
state += 0x9E3779B97F4A7C15
z = state
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9   (wrapping u64)
z = (z ^ (z >> 27)) * 0x94D049BB133111EB   (wrapping u64)
return z ^ (z >> 31)
```
Helper `splitmix64_once(x)` runs one step starting from `state = x` (so `z = x + 0x9E3779B97F4A7C15` followed by the two mixes).

### 4.2 Record stream structure

Record index `i` counts from `0` to `record_count - 1`:
- If `(i + 1) % barrier_every == 0`: emit a `CHECKPOINT` (`0xFF`) record with `sequence_id = epoch` (`1, 2, 3, …`), `timestamp_ns = 1_700_000_000_000_000_000 + i * 500_000`, `layout_id = 0`, and all other fields zero (`NCWIRE.cpy` §4 control rule). Does not advance the PRNG.
- Else if `poison_every > 0` and `(i + 1) % poison_every == 0`: draw four words `w0, w1, w2, w3` from SplitMix64, populate a data record as below, then set `status_flag = 0xEE` (`NC_STATUS_POISON`) before computing `record_crc32`.
- Else: draw four words `w0, w1, w2, w3` in that exact order and emit a `NORMAL` (`0x01`) data record with `layout_id = 1` (`NC_LAYOUT_FRAUD_AUTH`).
- After the `record_count` loop: if the last emitted record was not a `CHECKPOINT`, append a final `CHECKPOINT` record with the next `epoch_id`, followed immediately by an `END_OF_STREAM` (`0xFE`) control record (`sequence_id = 0`, `layout_id = 0`, all other fields zero, `CRC_PRESENT` set if `--crc on`).

### 4.3 Data record field formulas

| Field | Formula |
|---|---|
| `sequence_id` | `i + 1` |
| `timestamp_ns` | `base = 1_700_000_000_000_000_000 + i * 500_000 + (w0 % 250_000)`. When `i % 997 == 996`, subtract `120_000_000_000` (producing an out-of-order late record). |
| `domain_id` (`--dist uniform`) | `(w1 % slot_count) as u32` |
| `domain_id` (`--dist zipf`) | `rank` is the smallest `k` in `0..slot_count` with `C[k] > (w1 % C[slot_count - 1])`, where `C[k] = sum_{j=0..=k} floor(2^40 / (j + 1))`. Then `domain_id = perm[rank]`, where `perm` is a Fisher–Yates shuffle of `[0, 1, ..., slot_count - 1]` (walking `k` from `slot_count - 1` down to `1` and swapping `perm[k]` with `perm[(rng.next() as usize) % (k + 1)]`) driven by a separate SplitMix64 initialized with `seed ^ 0x5A5A_5A5A_5A5A_5A5A`. Passing `--zipf-layout contiguous` sets `perm[k] = k`. |
| `category_code` | `(5411 + ((w2 >> 48) % 16)) as u16` |
| `status_flag` | `0x01` (`0xEE` when `(i + 1) % poison_every == 0`) |
| `layout_id` | `1` (`NC_LAYOUT_FRAUD_AUTH`) |
| `primary_value` | If `(w2 >> 32) % 1000 == 0`: `500_001 + (w2 % 2_000_000) as i64` (high value). Else if `(w2 >> 32) % 200 == 1`: `-(((w2 % 20_000) + 100) as i64)` (refund). Else `((w2 % 20_000) + 100) as i64`. |
| `secondary_value` | If `w3 % 500 == 0`: `w3 >> 16` (travel geo). Else `splitmix64_once(seed ^ (domain_id as u64)) & 0xFFFF_FFFF` (home geo). |
| `payload` (`WR-PAYLOAD-FRAUD`) | `merchant_id = w0 >> 32` (`u64`), `terminal_id = (w1 >> 40) as u32`, `currency_numeric = 840` (`u16`), `entry_mode = 5` (`u8`), `card_present = 1` (`u8`), `_reserved[48] = 0`. |
| `record_flags` & `record_crc32` | Unless `--crc off` is set, set `record_flags = 0x01` (`NC_RECFLAG_CRC_PRESENT`) and compute `record_crc32` (CRC-32/ISO-HDLC over all 128 bytes with bytes `40..43` zero). |

## 5. Golden fixtures (`G1`, `G2`, `G3`)

Each golden fixture uses `--seed 0x4E41_4E4F_4352_4B01`, `slot_count = 3000`, `barrier_every = 2500`, `poison_every = 997`, over `10,000` positions (`i = 0..9999`, across `4` epochs: Epoch 1 = `0..2499`, Epoch 2 = `2500..4999`, Epoch 3 = `5000..7499`, Epoch 4 = `7500..9999`) + `END_OF_STREAM` (`0xFE` at index `10,000`) = **10,001 records** (`1,280,128` bytes):
- **`G1` (Uniform)**: `--dist uniform --crc on`.
- **`G2` (Zipf)**: `--dist zipf --crc on`.
- **`G3` (Validation & DLQ Coverage)**: `G1` with deterministic bad records injected at fixed indices across **all four epochs** (so every epoch `1..4` contains multiple bad records in addition to the periodic `POISON_MARKED` (`1`) records at `(i + 1) % 997 == 0`), covering every DLQ reason code `1..11` and multi-fault validation precedence:
  - **Epoch 1 (`0..2499`)**:
    - `i = 100`: `UNKNOWN_STATUS` (`2`) — `status_flag = 0x00` (`INVALID`), CRC recomputed;
    - `i = 200`: `UNKNOWN_STATUS` (`2`) — `status_flag = 0x7F`, CRC recomputed;
    - `i = 300`: `UNEXPECTED_STATUS` (`3`) — `status_flag = 0x02` (`ALERT` on ingress), CRC recomputed;
    - `i = 400`: `CRC_MISMATCH` (`4`) — `record_crc32 ^= 0xFFFF_FFFF`;
    - `i = 500`: **Multi-fault precedence** (`CRC_MISMATCH` `4` over `POISON_MARKED` `1`, `RESERVED_NONZERO` `5`, `DOMAIN_OUT_OF_RANGE` `8`) — `status_flag = 0xEE`, `dlq_stage = 9`, `domain_id = 99999`, `record_crc32 ^= 0xFFFF_FFFF`.
  - **Epoch 2 (`2500..4999`)**:
    - `i = 2600`: `RESERVED_NONZERO` (`5`) — `record_flags = 0x03` (bit 1 set), CRC recomputed;
    - `i = 2700`: `RESERVED_NONZERO` (`5`) — `dlq_stage = 1`, CRC recomputed;
    - `i = 2800`: `RESERVED_NONZERO` (`5`) — `dlq_reason = 1`, CRC recomputed;
    - `i = 2900`: `RESERVED_NONZERO` (`5`) — `op_scratch[0] = 1`, CRC recomputed;
    - `i = 3000`: **Multi-fault precedence** (`POISON_MARKED` `1` over `RESERVED_NONZERO` `5` and `DOMAIN_OUT_OF_RANGE` `8`) — `status_flag = 0xEE`, `op_scratch[0] = 1`, `domain_id = 99999`, CRC recomputed.
  - **Epoch 3 (`5000..7499`)**:
    - `i = 5100`: `UNKNOWN_LAYOUT` (`6`) — `layout_id = 99`, CRC recomputed;
    - `i = 5200`: `LAYOUT_MISMATCH` (`7`) — `layout_id = 2` (`LOB_ORDER`), CRC recomputed;
    - `i = 5300`: `DOMAIN_OUT_OF_RANGE` (`8`) — `domain_id = 3000` (`== slot_count`), CRC recomputed;
    - `i = 5400`: `DOMAIN_OUT_OF_RANGE` (`8`) — `domain_id = 99999`, CRC recomputed;
    - `i = 5500`: `BARRIER_REGRESSION` (`9`) — `CHECKPOINT` (`0xFF`, `layout_id = 0`, all control zero-fields zero) with `sequence_id = 2` (`<= last_committed_epoch`), CRC recomputed.
  - **Epoch 4 (`7500..9999`)**:
    - `i = 7600`: `MALFORMED_CONTROL` (`10`) — `CHECKPOINT` (`0xFF`, `sequence_id = 99`) with `domain_id = 1`, CRC recomputed;
    - `i = 7700`: `MALFORMED_CONTROL` (`10`) — `TICK` (`0xFC`) with `payload[0] = 1`, CRC recomputed;
    - `i = 7800`: `OPERATOR_REJECT` (`11`) — valid data record (`status_flag = 0x01`, `layout_id = 1`) with `timestamp_ns = 0` (rejected by `fraud.spend` at index `0` with slot state restored), CRC recomputed;
    - `i = 7900`: **Multi-fault precedence** (`RESERVED_NONZERO` `5` over `DOMAIN_OUT_OF_RANGE` `8` and `OPERATOR_REJECT` `11`) — `status_flag = 0x01`, `op_scratch[3] = 7`, `domain_id = 99999`, `timestamp_ns = 0`, CRC recomputed.

## 6. Conformance matrix & `kill -9` crash harness

### 6.1 Conformance matrix (`C1`–`C8`)
The conformance runner executes `G1`, `G2`, and `G3` across every combination of:
- `runtime`: `nc-rust --operator-impl native`, `nc-rust --operator-impl c-ffi`, `nc-go`, `nc-elixir`
- `partition`: `3`, `2,1`, `1,1,1`
- `batch_size`: `1`, `7`, `4096`
- `ring_capacity`: `2`, `1024`
- `--verify-ownership`: enabled

Every cell in the matrix must produce the exact same SHA-256 digest for `egress.bin`, `dlq.bin`, and `savepoint export`.

### 6.2 `kill -9` (`SIGKILL`) crash-recovery harness (`C6`)
For each runtime (`nc-rust`, `nc-go`, `nc-elixir`):
1. Run `G1` (`4` epochs) and send `SIGKILL` (`kill -9`) after Epoch 1 has committed (testing both mid-Epoch-2 record processing and mid-Epoch-2 savepoint commit windows before the final header `fdatasync`).
2. Append garbage records to `egress.bin` and `dlq.bin` beyond the committed cursors to simulate unflushed/speculative post-barrier writes before crash.
3. Restart the runtime pointing at the same `savepoint` base path, `ingress.bin`, `egress.bin`, and `dlq.bin`.
4. Verify that restore selects the valid epoch file, truncates `egress.bin` and `dlq.bin` to `offset * 128`, seeks ingress to `ingress_record_offset`, finishes the run, and produces final `egress.bin`, `dlq.bin`, and `savepoint export` files whose SHA-256 digests equal the uninterrupted golden run.

## 7. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Reference fraud chain ownership** | Owned by `libraries/conformance/` (`NC-LIB-CONF`) | Owned by `gym/fraud-velocity/` (`NC-GYM-FRAUD`) | Keeps `libraries/` 100% self-contained so `libraries/conformance/`, `gym/fraud-velocity/`, and `museum/handshake/` depend solely on `libraries/`. |
| **Fraud chain decomposition** | Three disjoint-byte operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) communicating via `op_scratch[0..1]` | Single monolithic operator mutating all 40 bytes | Allows the exact same 3-operator chain to run as 1 stage (`3`), 2 stages (`2,1`), or 3 stages (`1,1,1`) with zero code changes and provable byte-for-byte equivalence. |
| **Late-record handling in `fraud.geo`** | When `seen && timestamp_ns < last_timestamp_ns`, skip the geo rule and update neither `last_timestamp_ns` nor `last_geo_hash` | Overwriting `last_timestamp_ns` with the older timestamp; or taking `max` while still updating `last_geo_hash` | Prevents out-of-order late records from regressing the account clock or corrupting the current geo anchor. |
| **First-operator validation (`timestamp_ns == 0`)** | `fraud.spend` returns `NC_VERDICT_REJECT` (`3`) when `timestamp_ns == 0` | Accepting zero timestamps or allocating a separate host DLQ reason | Exercises the ABI's `OPERATOR_REJECT` (`11`) rollback path at index 0 while leaving `last_timestamp_ns == 0` unambiguous as the "never seen" sentinel in `fraud.geo`. |
| **Zipf hot-key spatial layout** | Seeded Fisher–Yates permutation of `0..slot_count` by default; `--zipf-layout contiguous` flag for unpermuted ranks | Contiguous ranks `0, 1, 2, …` only | Unpermuted Zipf places the top 64 hottest accounts on page 0 (`domain_id 0..63`), artificially inflating L1d/page-cache hit rates and under-counting dirty 4 KiB pages. |
| **Per-epoch fault coverage in `G3`** | Inject $\ge 1$ bad record into every epoch (`1..4`) plus multi-fault precedence records | Concentrating injected faults into a single epoch | Guarantees every epoch barrier and incremental/handshake restore exercises non-zero DLQ cursor advancement (`dlq_record_offset`) and state non-mutation (`Characteristic C7`). |
