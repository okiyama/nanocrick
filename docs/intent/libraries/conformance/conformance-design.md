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
- the canonical golden fixtures (`G1`, `G2`, `G3`, each `10,000` positions + `END_OF_STREAM` = `10,001` records, with $\ge 1$ bad record in every epoch of `G3`) and their committed SHA-256 digests in `libraries/conformance/fixtures/`;
- the cross-runtime conformance matrix runner (`runtime × partition × batch_size × ring_capacity × verify_ownership`, including `nc-rust --operator-impl native|c-ffi`);
- the `kill -9` (`SIGKILL`) crash-recovery harness (testing both mid-epoch and mid-commit kill points).

*(GPU-vs-CPU parity verification for associative operators is owned by `NC-MUSEUM-GPU` in `docs/intent/museum/`.)*

## 2. Five-way layout conformance check (`libraries/conformance/layout/`)

`libraries/conformance/layout/fields.txt` lists every named field across `NC-WIRE-RECORD`, `NC-STATE-SLOT` (`ACCOUNT`, `ENTITY`, and `ACCOUNT-WINDOWED` profiles), `NC-SAVEPOINT-HEADER`, `NC-AUDIO-EVENT`, `NC-RING-HEADER`, `NC-KEYDIR-ENTRY`, `NC-OP-INFO`, and `NC-OP-CTX` (including draft and deferred layouts and profiles, whose binary layouts are frozen in the headers and bindings in M1).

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

Because `SSA-RISK-SPEND` (byte 32), `SSA-RISK-VELOCITY` (byte 33), and `SSA-RISK-GEO` (byte 34) are the only owned bytes sharing an 8-byte word (word 4, bytes `32..39`) and each is a sticky `0→1` flag, all three operators declare `NC_ALG_STICKY_ONLY` (`0x04`) and satisfy the `nc-elixir` `:atomics` shared-word rule (`runtime-design.md` §3, §6.3).

### 3.2 Operator rules

#### Operator 0: `fraud.spend` (first operator)
1. If `rec.timestamp_ns == 0`: return `NC_VERDICT_REJECT` (`3`) immediately before any write to `slot` or `rec.op_scratch`. The host performs no restore and routes the record to the DLQ with `dlq_op_index = 0` and `dlq_reason = NC_DLQ_OPERATOR_REJECT` (`11`).
2. `slot.total_spend_cents = wrapping_add_i64(slot.total_spend_cents, rec.primary_value)`.
3. If `rec.primary_value > 500_000` (strictly greater than $5,000.00 in cents): set `slot.risk_flags[0] = 1` (sticky `0 -> 1`).
4. Set `rec.op_scratch[0] = slot.risk_flags[0]`.
5. Return `NC_VERDICT_PASS` (`0`).

#### Operator 1: `fraud.velocity` (middle operator, Profile 1 `NC_PROFILE_ACCOUNT = 1`)
1. `slot.tx_count = wrapping_add_u64(slot.tx_count, 1)`.
2. If `slot.tx_count > 25`: set `slot.risk_flags[1] = 1` (sticky `0 -> 1`).
3. Set `rec.op_scratch[1] = slot.risk_flags[1]`.
4. Return `NC_VERDICT_PASS` (`0`).

#### Operator 2: `fraud.geo` (last operator)
1. Let `seen = (slot.last_timestamp_ns != 0)` and `late = seen && (rec.timestamp_ns < slot.last_timestamp_ns)`.
2. If `seen && !late && (rec.secondary_value != slot.last_geo_hash) && ((rec.timestamp_ns - slot.last_timestamp_ns) < 60_000_000_000)`: set `slot.risk_flags[2] = 1` (sticky `0 -> 1`).
3. If `!late`: set `slot.last_timestamp_ns = rec.timestamp_ns` and `slot.last_geo_hash = rec.secondary_value`. *(Late-record rule: a late record updates neither `last_timestamp_ns` nor `last_geo_hash` and skips the geo rule in step 2.)*
4. If `(rec.op_scratch[0] | rec.op_scratch[1] | slot.risk_flags[2]) != 0`: return `NC_VERDICT_EMIT` (`1`); else return `NC_VERDICT_PASS` (`0`).

Each operator reads only slot bytes it owns plus record bytes. The emit decision in `fraud.geo` uses `rec.op_scratch[0]` and `rec.op_scratch[1]` (the as-of-this-record flags from `fraud.spend` and `fraud.velocity`) together with its own `slot.risk_flags[2]`, guaranteeing that partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) produce byte-identical `egress`, `dlq`, and `savepoint export` files.

### 3.3 Windowed velocity operator (`fraud.velocity_windowed`, `[D]` Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED = 3`)

Under Profile 1 cumulative velocity (`fraud.velocity`), hot accounts in a skewed `Zipf(s=1)` stream exceed `tx_count > 25` early and remain permanently flagged (`risk_flags[1] = 1`), pushing the alert rate above 50%. For `[D]` M5 benchmark fixtures (`NC-GYM-FRAUD`), `libraries/conformance/operators/` defines a separate middle operator `fraud.velocity_windowed` operating on `nc_account_windowed_state_t` (`NCSTATE.cpy` Profile 3 `SS-ACCOUNT-WINDOWED`, while `G1`–`G3` and their goldens stay on Profile 1 with `fraud.velocity`):

- **Descriptor (`nc_op_info_t`)**:
  - `name = "fraud.velocity_windowed"`, `layout_id = 1` (`NC_LAYOUT_FRAUD_AUTH`), `profile_id = 3` (`NC_PROFILE_ACCOUNT_WINDOWED`);
  - `owned_slot_bytes = 0xFFFF_FF1A_0000_FF00` (bytes `8..15` `tx_count`, byte `33` `risk_flags[1]`, bytes `35..36` `window_head`, and bytes `40..63` `window_buckets[12]` — pairwise disjoint from `fraud.spend` `0x0000_0001_0000_00FF` and `fraud.geo` `0x0000_0004_FFFF_0000`, leaving reserved bytes `37..39` unowned);
  - `owned_scratch_bytes = 0x0000_0002` (byte `1`);
  - `algebra_flags = 0x00` (order-dependent; `window_head` at bytes `35..36` shares word 4 with `risk_flags[0]` and `risk_flags[2]` and is not sticky).
- **Window parameters**:
  - **Bucket count**: `12` (`window_buckets[0..11]`, `12 × u16` at slot bytes `40..63`);
  - **Bucket width**: `BUCKET_WIDTH_NS = 5_000_000_000` (`5` seconds);
  - **Window length**: `WINDOW_LEN_NS = 12 × 5_000_000_000 = 60_000_000_000` (`60` seconds);
  - **Head bucket ID storage**: `slot.tx_count` (`u64` at bytes `8..15`) stores `head_bucket_id` (`0` = never seen); `slot.window_head` (`u16` at bytes `35..36`) stores the ring index `head_bucket_id % 12` (`0..11`).
- **Exact roll and update rule** (for `rec.timestamp_ns > 0`, let `b = rec.timestamp_ns / 5_000_000_000` using truncating integer division):
  1. **First record (`slot.tx_count == 0`)**: set `slot.tx_count = b`, `slot.window_head = (b % 12) as u16`, and `slot.window_buckets[slot.window_head] = 1`.
  2. **Current or advancing bucket (`slot.tx_count != 0` and `b >= slot.tx_count`)**: let `delta = b - slot.tx_count`:
     - If `delta == 0`: `slot.window_buckets[slot.window_head] = wrapping_add_u16(slot.window_buckets[slot.window_head], 1)`.
     - Else if `1 <= delta < 12`: for `step = 1 ..= delta`, set `slot.window_buckets[(slot.window_head + step) % 12] = 0`; then set `slot.window_head = ((slot.window_head + delta) % 12) as u16`, `slot.tx_count = b`, and `slot.window_buckets[slot.window_head] = 1`.
     - Else (`delta >= 12`): zero all 12 buckets `slot.window_buckets[0..11] = 0`, set `slot.window_head = (b % 12) as u16`, `slot.tx_count = b`, and `slot.window_buckets[slot.window_head] = 1`.
  3. **Late record (`slot.tx_count != 0` and `b < slot.tx_count`)**: let `lag = slot.tx_count - b`:
     - If `lag < 12` (within the active 60-second window): let `idx = (slot.window_head + 12 - (lag as u16)) % 12` and set `slot.window_buckets[idx] = wrapping_add_u16(slot.window_buckets[idx], 1)`, leaving `slot.tx_count` and `slot.window_head` unchanged.
     - Else (`lag >= 12`, older than the 60-second window): leave `slot.tx_count`, `slot.window_head`, and `slot.window_buckets[0..11]` unchanged.
  4. **Threshold and scratch**: let `window_sum = sum_{j=0..11} (slot.window_buckets[j] as u32)`. If `window_sum > 25`, set `slot.risk_flags[1] = 1` (sticky `0 -> 1`). Set `rec.op_scratch[1] = slot.risk_flags[1]` and return `NC_VERDICT_PASS` (`0`).

**Known-answer test (KAT) for `fraud.velocity_windowed` (starting from a zeroed `StateSlot`):**

| Step | Input `timestamp_ns` | `b = ts / 5e9` | Action | `tx_count` (`head_bucket_id`) | `window_head` | Non-zero `window_buckets` | `window_sum` | `risk_flags[1]` / `op_scratch[1]` |
|---|---|---|---|---|---|---|---|---|
| 1 | `1_700_000_000_000_000_000` | `340_000_000` | First record (`b % 12 == 4`) | `340_000_000` | `4` | `[4]=1` | `1` | `0` |
| 2 | 24 records at `1_700_000_001_000_000_000` | `340_000_000` | `delta == 0` (×24) | `340_000_000` | `4` | `[4]=25` | `25` | `0` |
| 3 | `1_700_000_015_000_000_000` | `340_000_003` | Partial roll (`delta = 3`, zeroes `5..7`) | `340_000_003` | `7` | `[4]=25, [7]=1` | `26` (`> 25`) | `1` |
| 4 | `1_700_000_005_000_000_000` | `340_000_001` | In-window late (`lag = 2`, `idx = 5`) | `340_000_003` | `7` | `[4]=25, [5]=1, [7]=1` | `27` | `1` |
| 5 | `1_699_999_955_000_000_000` | `339_999_991` | Expired late (`lag = 12`, ignored) | `340_000_003` | `7` | `[4]=25, [5]=1, [7]=1` | `27` | `1` |
| 6 | `1_700_000_090_000_000_000` | `340_000_018` | Full roll (`delta = 15 >= 12`, `b % 12 == 10`) | `340_000_018` | `10` | `[10]=1` | `1` | `1` (sticky) |

### 3.4 Tier-1 C ABI reference implementation (`libraries/conformance/operators/`)

In addition to each runtime's native implementation, `libraries/conformance/operators/fraud_ops.c` provides the canonical Tier-1 C ABI implementation exporting `nc_op_fraud_spend_{abi_version,info,apply,apply_batch}`, `nc_op_fraud_velocity_*`, `nc_op_fraud_geo_*` (and `[D]` `nc_op_fraud_velocity_windowed_*`), where `apply_batch` (`n >= 1`, `verdicts` in/out) returns `uint32_t m` (`1..n`) including the failing record at `verdicts[m - 1]`. `nc-rust run --operator-impl c-ffi` links and invokes these C ABI entry points directly.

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
- If `(i + 1) % barrier_every == 0`: emit a `CHECKPOINT` (`0xFF`) record with `sequence_id = epoch` (`1, 2, 3, …`), `timestamp_ns = 1_700_000_000_000_000_000 + i * 500_000`, `layout_id = 0`, all other envelope and payload fields zero (`NCWIRE.cpy` §4 control rule), and `record_flags = 0x01` (`CRC_PRESENT`) + computed `record_crc32` when `--crc on`. Does not advance the PRNG.
- Else if `poison_every > 0` and `(i + 1) % poison_every == 0`: draw four words `w0, w1, w2, w3` from SplitMix64, populate a data record as below, then set `status_flag = 0xEE` (`NC_STATUS_POISON`) before computing `record_crc32`.
- Else: draw four words `w0, w1, w2, w3` in that exact order and emit a `NORMAL` (`0x01`) data record with `layout_id = 1` (`NC_LAYOUT_FRAUD_AUTH`).
- After the `record_count` loop: if the last emitted record was not a `CHECKPOINT`, append a final `CHECKPOINT` record with the next `epoch_id`, followed immediately by an `END_OF_STREAM` (`0xFE`) control record (`sequence_id = 0`, `layout_id = 0`, all other fields zero, `record_flags = 0x01` + computed `record_crc32` when `--crc on`).

### 4.3 Data record field formulas

| Field | Formula |
|---|---|
| `sequence_id` | `i + 1` |
| `timestamp_ns` | `base = 1_700_000_000_000_000_000 + i * 500_000 + (w0 % 250_000)`. When `i % 997 == 996`, subtract `120_000_000_000` (producing an out-of-order late record). |
| `domain_id` (`--dist uniform`) | `(w1 % slot_count) as u32` |
| `domain_id` (`--dist zipf`) | `rank` is the smallest `k` in `0..slot_count` with `C[k] > (w1 % C[slot_count - 1])`, where `C[k] = sum_{j=0..=k} floor(2^40 / (j + 1))`. Then `domain_id = perm[rank]`, where `perm` is a Fisher–Yates shuffle of `[0, 1, ..., slot_count - 1]` (`for i = slot_count - 1 down to 1: j = (rng.next() % (i + 1)); swap(perm[i], perm[j])`) driven by a separate SplitMix64 initialized with `seed ^ 0x5A5A_5A5A_5A5A_5A5A`. Passing `--zipf-layout contiguous` sets `perm[k] = k`. |
| `category_code` | `(5411 + ((w2 >> 48) % 16)) as u16` |
| `status_flag` | `0x01` (`0xEE` when `(i + 1) % poison_every == 0`) |
| `layout_id` | `1` (`NC_LAYOUT_FRAUD_AUTH`) |
| `primary_value` | If `(w2 >> 32) % 1000 == 0`: `500_001 + (w2 % 2_000_000) as i64` (high value). Else if `(w2 >> 32) % 200 == 1`: `-(((w2 % 20_000) + 100) as i64)` (refund). Else `((w2 % 20_000) + 100) as i64`. |
| `secondary_value` | If `w3 % 500 == 0`: `w3 >> 16` (travel geo). Else `splitmix64_once(seed ^ (domain_id as u64)) & 0xFFFF_FFFF` (home geo). |
| `payload` (`WR-PAYLOAD-FRAUD`) | `merchant_id = w0 >> 32` (`u64`), `terminal_id = (w1 >> 40) as u32`, `currency_numeric = 840` (`u16`), `entry_mode = 5` (`u8`), `card_present = 1` (`u8`), `_reserved[48] = 0`. |
| `record_flags` & `record_crc32` | Unless `--crc off` is set, set `record_flags = 0x01` (`NC_RECFLAG_CRC_PRESENT`) and compute `record_crc32` (CRC-32/ISO-HDLC over all 128 bytes with bytes `40..43` zero). |

Under `--dist uniform` keys, these distributions produce a low single-digit alert (`EMIT`) rate; under `--dist zipf` keys with Profile 1 cumulative velocity (`fraud.velocity`), hot accounts exceed `tx_count > 25` early and flag permanently (`risk_flags[1] = 1`), so the alert rate exceeds 50%.

## 5. Golden fixtures (`G1`, `G2`, `G3`)

Golden fixtures `G1`–`G3` and their committed SHA-256 digests use Profile 1 (`NC_PROFILE_ACCOUNT = 1`) and the Profile 1 reference operator chain (`fraud.spend,fraud.velocity,fraud.geo`). Each golden fixture uses `--seed 0x4E41_4E4F_4352_4B01`, `slot_count = 3000`, `barrier_every = 2500`, `poison_every = 997`, over `10,000` positions (`i = 0..9999`, across `4` epochs: Epoch 1 = `0..2499`, Epoch 2 = `2500..4999`, Epoch 3 = `5000..7499`, Epoch 4 = `7500..9999`) + `END_OF_STREAM` (`0xFE` at index `10,000`) = **10,001 records** (`1,280,128` bytes). The expected SHA-256 digests (`egress.sha256`, `dlq.sha256`, `export.sha256`) are committed with the fixtures in `libraries/conformance/fixtures/`:
- **`G1` (Uniform)**: `--dist uniform --crc on`.
- **`G2` (Zipf)**: `--dist zipf --crc on`.
- **`G3` (Validation & DLQ Coverage)**: Generated by first producing the complete `10,001`-record `G1` stream (so PRNG draws at all unmutated positions are identical to `G1`), and then mutating/overwriting the records at the listed positions across **all four epochs** (covering every DLQ reason code `1..11` and multi-fault validation precedence):
  - **Epoch 1 (`0..2499`)**:
    - `i = 100`: `UNKNOWN_STATUS` (`2`) — mutate `G1[100]`: set `status_flag = 0x00` (`INVALID`), recompute CRC;
    - `i = 200`: `UNKNOWN_STATUS` (`2`) — mutate `G1[200]`: set `status_flag = 0x7F`, recompute CRC;
    - `i = 300`: `UNEXPECTED_STATUS` (`3`) — mutate `G1[300]`: set `status_flag = 0x02` (`ALERT` on ingress), recompute CRC;
    - `i = 400`: `CRC_MISMATCH` (`4`) — mutate `G1[400]`: `record_crc32 ^= 0xFFFF_FFFF`;
    - `i = 500`: **Multi-fault precedence** (`CRC_MISMATCH` `4` over `POISON_MARKED` `1`, `RESERVED_NONZERO` `5`, `DOMAIN_OUT_OF_RANGE` `8`) — mutate `G1[500]`: set `status_flag = 0xEE`, `dlq_op_index = 9`, `domain_id = 99999`, `record_crc32 ^= 0xFFFF_FFFF`.
  - **Epoch 2 (`2500..4999`)**:
    - `i = 2600`: `RESERVED_NONZERO` (`5`) — mutate `G1[2600]`: set `record_flags = 0x03` (bit 1 set), recompute CRC;
    - `i = 2700`: `RESERVED_NONZERO` (`5`) — mutate `G1[2700]`: set `dlq_op_index = 1`, recompute CRC;
    - `i = 2800`: `RESERVED_NONZERO` (`5`) — mutate `G1[2800]`: set `dlq_reason = 1`, recompute CRC;
    - `i = 2900`: `RESERVED_NONZERO` (`5`) — mutate `G1[2900]`: set `op_scratch[0] = 1`, recompute CRC;
    - `i = 3000`: **Multi-fault precedence** (`POISON_MARKED` `1` over `RESERVED_NONZERO` `5` and `DOMAIN_OUT_OF_RANGE` `8`) — mutate `G1[3000]`: set `status_flag = 0xEE`, `op_scratch[0] = 1`, `domain_id = 99999`, recompute CRC.
  - **Epoch 3 (`5000..7499`)**:
    - `i = 5100`: `UNKNOWN_LAYOUT` (`6`) — mutate `G1[5100]`: set `layout_id = 99`, recompute CRC;
    - `i = 5200`: `LAYOUT_MISMATCH` (`7`) — mutate `G1[5200]`: set `layout_id = 2` (`LOB_ORDER`), recompute CRC;
    - `i = 5300`: `DOMAIN_OUT_OF_RANGE` (`8`) — mutate `G1[5300]`: set `domain_id = 3000` (`== slot_count`), recompute CRC;
    - `i = 5400`: `DOMAIN_OUT_OF_RANGE` (`8`) — mutate `G1[5400]`: set `domain_id = 99999`, recompute CRC;
    - `i = 5500`: `BARRIER_REGRESSION` (`9`) — overwrite `G1[5500]` with a `CHECKPOINT` (`status_flag = 0xFF`, `layout_id = 0`, `timestamp_ns = G1[5500].timestamp_ns`, all control zero-fields zero) with `sequence_id = 2` (`<= last_committed_epoch`), `record_flags = 0x01`, recomputed CRC.
  - **Epoch 4 (`7500..9999`)**:
    - `i = 7600`: `MALFORMED_CONTROL` (`10`) — overwrite `G1[7600]` with a `CHECKPOINT` (`status_flag = 0xFF`, `sequence_id = 99`, `timestamp_ns = G1[7600].timestamp_ns`, all other fields zero except `domain_id = 1`), `record_flags = 0x01`, recomputed CRC;
    - `i = 7700`: `MALFORMED_CONTROL` (`10`) — overwrite `G1[7700]` with a `TICK` (`status_flag = 0xFC`, `sequence_id = 1`, `timestamp_ns = G1[7700].timestamp_ns`, all other fields zero except `payload[0] = 1`), `record_flags = 0x01`, recomputed CRC;
    - `i = 7800`: `OPERATOR_REJECT` (`11`) — mutate `G1[7800]`: set `timestamp_ns = 0` (rejected by `fraud.spend` at index `0` before any slot or scratch write), recompute CRC;
    - `i = 7900`: **Multi-fault precedence** (`RESERVED_NONZERO` `5` over `DOMAIN_OUT_OF_RANGE` `8` and `OPERATOR_REJECT` `11`) — mutate `G1[7900]`: set `op_scratch[3] = 7`, `domain_id = 99999`, `timestamp_ns = 0`, recompute CRC.

## 6. Conformance matrix & `kill -9` crash harness

### 6.1 Conformance matrix (`C1`–`C8`) and violating-operator test
The conformance runner executes `G1`, `G2`, and `G3` across every combination of:
- `runtime`: `nc-rust --operator-impl native`, `nc-rust --operator-impl c-ffi`, `nc-go`, `nc-elixir`
- `partition`: `3`, `2,1`, `1,1,1`
- `batch_size`: `1`, `7`, `4096`
- `ring_capacity`: `2`, `1024`
- `--verify-ownership`: enabled and disabled (verifying that `--verify-ownership` on vs. off produces byte-identical outputs for the reference chain across all partitions)

Every cell in the matrix must produce the exact same SHA-256 digest for `egress.bin`, `dlq.bin`, and `savepoint export`.

In addition, the conformance runner executes a **violating-operator fixture** with partition `3` (`S == 1`) only (since multi-stage ownership detection is weaker by design) and `--verify-ownership` enabled, testing each Tier-1 protocol/ownership violation (misplaced `EMIT` at `k < op_count - 1`, misplaced `REJECT` at `k > 0`, verdict `> 3`, writing to `slot`/`op_scratch` before returning `REJECT` at `k == 0`, and writing to an unowned slot or record byte) and verifying that the runtime halts with exit code `70`, `stop = "error"`, and `code = "NC-E-OPERATOR-PROTOCOL"` (including `op_index`, `sequence_id`, and `violation` on `stderr`) without writing a DLQ record or committing a savepoint.

### 6.2 `kill -9` (`SIGKILL`) crash-recovery harness (`C6`)
For each runtime (`nc-rust`, `nc-go`, `nc-elixir`):
1. Run `G1` (`4` epochs) and test both crash windows after Epoch 1 has committed:
   - **Mid-epoch kill:** send `SIGKILL` (`kill -9`) during Epoch 2 record processing;
   - **Mid-commit kill:** send `SIGKILL` (`kill -9`) during the Epoch 2 savepoint commit after slot/leaf writes have started on `B.b` but before the second `fdatasync` of the header page completes.
2. Append garbage records to `egress.bin` and `dlq.bin` beyond the committed cursors to simulate unflushed/speculative post-barrier writes before crash.
3. Restart the runtime pointing at the same `savepoint` base path, `ingress.bin`, `egress.bin`, and `dlq.bin`.
4. Verify that restore selects the valid epoch file, truncates `egress.bin` and `dlq.bin` to `offset * 128`, seeks ingress to `ingress_record_offset`, finishes the run, and produces final `egress.bin`, `dlq.bin`, and `savepoint export` files whose SHA-256 digests equal the uninterrupted golden run.

## 7. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Reference fraud chain ownership** | Owned by `libraries/conformance/` (`NC-LIB-CONF`) | Owned by `gym/fraud-velocity/` (`NC-GYM-FRAUD`) | Keeps `libraries/` 100% self-contained so `libraries/conformance/`, `gym/fraud-velocity/`, and `museum/handshake/` depend solely on `libraries/`. |
| **Fraud chain decomposition** | Three disjoint-byte operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) communicating via `op_scratch[0..1]` | Single monolithic operator mutating all 40 bytes | Allows the exact same 3-operator chain to run as 1 stage (`3`), 2 stages (`2,1`), or 3 stages (`1,1,1`) with zero code changes and provable byte-for-byte equivalence. |
| **Late-record handling in `fraud.geo`** | When `seen && timestamp_ns < last_timestamp_ns`, skip the geo rule and update neither `last_timestamp_ns` nor `last_geo_hash` | Overwriting `last_timestamp_ns` with the older timestamp; or taking `max` while still updating `last_geo_hash` | Prevents out-of-order late records from regressing the account clock or corrupting the current geo anchor. |
| **First-operator validation (`timestamp_ns == 0`)** | `fraud.spend` returns `NC_VERDICT_REJECT` (`3`) before any write when `timestamp_ns == 0` | Accepting zero timestamps or allocating a separate host DLQ reason | Exercises the ABI's `OPERATOR_REJECT` (`11`) path at index 0 with zero state mutation while leaving `last_timestamp_ns == 0` and `tx_count == 0` unambiguous as "never seen" sentinels. |
| **Zipf hot-key spatial layout** | Seeded Fisher–Yates permutation of `0..slot_count` by default; `--zipf-layout contiguous` flag for unpermuted ranks | Contiguous ranks `0, 1, 2, …` only | Unpermuted Zipf places the top 64 hottest accounts on page 0 (`domain_id 0..63`), artificially inflating L1d/page-cache hit rates and under-counting dirty 4 KiB pages. |
| **`G3` construction** | Generate `G1` completely first, then mutate/overwrite the listed indices across all 4 epochs | Injecting faults inside the PRNG loop | Preserves exact PRNG alignment with `G1` at all unmutated positions and guarantees every epoch `1..4` exercises DLQ cursor advancement (`dlq_record_offset`) and `Characteristic C7`. |
