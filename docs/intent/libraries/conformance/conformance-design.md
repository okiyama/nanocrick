---
parent: libraries
prefix: NC-LIB-CONF
---

# Conformance — Leaf LLD (`NC-LIB-CONF`)

Parent: `docs/intent/libraries/libraries-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`
Specs: `conformance-specs.md`
Targets: `libraries/conformance/layout/`, `libraries/conformance/datagen/`, `libraries/conformance/fixtures/`, `libraries/conformance/runner/`

## 1. Scope

This LLD defines the shared verification infrastructure that proves every runtime (`nc-rust`, `nc-go`, `nc-elixir`) implements the ABI, state, and runtime contracts identically:

- the 5-way layout conformance check (`libraries/conformance/layout/`);
- the deterministic SplitMix64 fixture generator (`libraries/conformance/datagen/`) supporting uniform and Fisher–Yates-permuted `Zipf(s=1)` distributions;
- the canonical golden fixtures (`G1`, `G2`, `G3`) and their expected SHA-256 digests;
- the cross-runtime conformance matrix runner (`runtime × partition × batch_size × ring_capacity`);
- the `kill -9` (`SIGKILL`) crash-recovery harness;
- `[D]` GPU-vs-CPU parity verification for associative operators.

## 2. Five-way layout conformance check (`libraries/conformance/layout/`)

`libraries/conformance/layout/fields.txt` lists every named field across `NC-WIRE-RECORD`, `NC-STATE-SLOT` (both `ACCOUNT` and `ENTITY` profiles), `NC-SAVEPOINT-HEADER`, `NC-AUDIO-EVENT`, `NC-RING-HEADER`, `NC-KEYDIR-ENTRY`, `NC-OP-INFO`, and `NC-OP-CTX`.

The check executes five independent layout dumpers and asserts byte-for-byte identical `<record> <field> <offset> <size>` output across all five:
1. C11 / C++17 (`offsetof` and `sizeof` over `nanocrick_abi.h`, compiled with `-Wall -Wextra -Wpadded`).
2. GnuCOBOL (`cobc -fixed` and `cobc -free` over `libraries/abi/copybooks/NC*.cpy` using `ADDRESS OF` and `LENGTH OF`).
3. Rust (`core::mem::offset_of!` and `core::mem::size_of` over `nc-abi`).
4. Go (`unsafe.Offsetof` and `unsafe.Sizeof` over `nanocrick/nc`).
5. Elixir (`Nanocrick.ABI` field offset/width table and binary round-trip check).

## 3. Deterministic fixture generator (`libraries/conformance/datagen/`)

### 3.1 SplitMix64 PRNG

State is a single `u64` initialized to `--seed`. Each step advances state with wrapping 64-bit arithmetic:
```
state += 0x9E3779B97F4A7C15
z = state
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9   (wrapping u64)
z = (z ^ (z >> 27)) * 0x94D049BB133111EB   (wrapping u64)
return z ^ (z >> 31)
```
 Helper `splitmix64_once(x)` runs one step starting from `state = x` (so `z = x + 0x9E3779B97F4A7C15` followed by the two mixes).

### 3.2 Record stream structure

Record index `i` counts from `0` to `record_count - 1`:
- If `(i + 1) % barrier_every == 0`: emit a `CHECKPOINT` (`0xFF`) record with `sequence_id = epoch` (`1, 2, 3, …`), `timestamp_ns = 1_700_000_000_000_000_000 + i * 500_000`, `layout_id = 0`, and all other fields zero (`NCWIRE.cpy` §4 control rule). Does not advance the PRNG.
- Else if `poison_every > 0` and `(i + 1) % poison_every == 0`: draw four words `w0, w1, w2, w3` from SplitMix64, populate a data record as below, then set `status_flag = 0xEE` (`NC_STATUS_POISON`) before computing `record_crc32`.
- Else: draw four words `w0, w1, w2, w3` in that exact order and emit a `NORMAL` (`0x01`) data record with `layout_id = 1` (`NC_LAYOUT_FRAUD_AUTH`).
- After the `record_count` loop: if the last emitted record was not a `CHECKPOINT`, append a final `CHECKPOINT` record with the next `epoch_id`, followed immediately by an `END_OF_STREAM` (`0xFE`) control record (`sequence_id = 0`, `layout_id = 0`, all other fields zero, `CRC_PRESENT` set if `--crc on`).

### 3.3 Data record field formulas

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
| ` payload` (`WR-PAYLOAD-FRAUD`) | `merchant_id = w0 >> 32` (`u64`), `terminal_id = (w1 >> 40) as u32`, `currency_numeric = 840` (`u16`), `entry_mode = 5` (`u8`), `card_present = 1` (`u8`), `_reserved[48] = 0`. |
| `record_flags` & `record_crc32` | Unless `--crc off` is set, set `record_flags = 0x01` (`NC_RECFLAG_CRC_PRESENT`) and compute `record_crc32` (CRC-32/ISO-HDLC over all 128 bytes with bytes `40..43` zero). |

## 4. Golden fixtures (`G1`, `G2`, `G3`)

Each golden fixture uses `--seed 0x4E41_4E4F_4352_4B01`, `slot_count = 3000`, `barrier_every = 2500`, `poison_every = 997`, over `10,000` records (plus trailing `END_OF_STREAM`):
- **`G1` (Uniform)**: `--dist uniform --crc on`.
- **`G2` (Zipf)**: `--dist zipf --crc on`.
- **`G3` (Validation & DLQ Coverage)**: `G1` with deterministic bad records injected at fixed indices covering every DLQ reason code `1..11`:
  - `1` (`POISON_MARKED`: `status_flag = 0xEE`),
  - `2` (`UNKNOWN_STATUS`: `status_flag = 0x00` and `status_flag = 0x7F`),
  - `3` (`UNEXPECTED_STATUS`: `status_flag = 0x02` on ingress),
  - `4` (`CRC_MISMATCH`: `CRC_PRESENT` set with inverted `record_crc32`, plus a record that *also* has `status_flag = 0xEE` and `domain_id = 99999` to prove validation precedence rule #1 wins),
  - `5` (`RESERVED_NONZERO`: non-zero `record_flags` bit 1, non-zero `dlq_stage`, non-zero `dlq_reason`, and non-zero `op_scratch`),
  - `6` (`UNKNOWN_LAYOUT`: data record with `layout_id = 99`),
  - `7` (`LAYOUT_MISMATCH`: data record with `layout_id = 2` on a `layout_id = 1` pipeline),
  - `8` (`DOMAIN_OUT_OF_RANGE`: data record with `domain_id = 3000` and `domain_id = 99999`),
  - `9` (`BARRIER_REGRESSION`: `CHECKPOINT` with `sequence_id` equal to the already-committed epoch),
  - `10` (`MALFORMED_CONTROL`: `CHECKPOINT` with non-zero `domain_id` or payload byte),
  - `11` (`OPERATOR_REJECT`: data record with `timestamp_ns = 0`, rejected by `fraud.spend` with slot state restored).

## 5. Conformance matrix & `kill -9` crash harness

### 5.1 Conformance matrix (`C1`–`C8`)
The conformance runner executes `G1`, `G2`, and `G3` across every combination of:
- `runtime`: `nc-rust`, `nc-go`, `nc-elixir`
- `partition`: `3`, `2,1`, `1,1,1`
- `batch_size`: `1`, `7`, `4096`
- `ring_capacity`: `2`, `1024`
- `--verify-ownership`: enabled

Every cell in the matrix must produce the exact same SHA-256 digest for `egress.bin`, `dlq.bin`, and `savepoint export`.

### 5.2 `kill -9` (`SIGKILL`) crash-recovery harness (`C6`)
For each runtime (`nc-rust`, `nc-go`, `nc-elixir`):
1. Run `G1` (`4` epochs) and send `SIGKILL` (`kill -9`) after Epoch 1 has committed (testing both mid-Epoch-2 record processing and mid-Epoch-2 savepoint commit windows before the final header `fdatasync`).
2. Append garbage records to `egress.bin` and `dlq.bin` beyond the committed cursors to simulate unflushed/speculative post-barrier writes before crash.
3. Restart the runtime pointing at the same `savepoint` base path, `ingress.bin`, `egress.bin`, and `dlq.bin`.
4. Verify that restore selects the valid epoch file, truncates `egress.bin` and `dlq.bin` to `offset * 128`, seeks ingress to `ingress_record_offset`, finishes the run, and produces final `egress.bin`, `dlq.bin`, and `savepoint export` files whose SHA-256 digests equal the uninterrupted golden run.

## 6. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Zipf hot-key spatial layout** | Seeded Fisher–Yates permutation of `0..slot_count` by default; `--zipf-layout contiguous` flag for unpermuted ranks | Contiguous ranks `0, 1, 2, …` only | Unpermuted Zipf places the top 64 hottest accounts on page 0 (`domain_id 0..63`), artificially inflating L1d/page-cache hit rates and under-counting dirty 4 KiB pages. |
| **Stream termination in datagen** | Emit final `CHECKPOINT` + `END_OF_STREAM` (`0xFE`) | Raw EOF without trailing barrier | Since runtimes never commit implicitly at EOF (`state-design.md` §10), ending fixtures with `CHECKPOINT` then `END_OF_STREAM` guarantees the final state is durably committed and exported across all tests. |
| **Validation precedence testing (`G3`)** | Multi-fault records included in `G3` | Single-fault records only | Verifies that every runtime implements the exact 6-step validation precedence order in `abi-design.md` §5. |
