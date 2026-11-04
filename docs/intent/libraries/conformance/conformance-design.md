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

This LLD defines the shared verification infrastructure that proves every runtime (`nc-rust`, `nc-go`, `nc-elixir`) implements the ABI, state, and runtime contracts identically without depending upward on `gym/`, `museum/` or any downstream repository:

- the 5-way layout conformance check (`libraries/conformance/layout/`);
- the canonical 3-operator reference fraud chain (`fraud.spend`, `fraud.velocity`, `fraud.geo` in `libraries/conformance/operators/` and built into each runtime);
- the deterministic SplitMix64 fixture generator (`libraries/conformance/datagen/`) supporting uniform and Fisher–Yates-permuted `Zipf(s=1)` distributions;
- the canonical golden fixtures (`G1`, `G2`, `G3`, each `10,000` positions + `END_OF_STREAM` = `10,001` records, with $\ge 1$ bad record in every epoch of `G3`) and their committed SHA-256 digests in `libraries/conformance/fixtures/`;
- the application chain (`tally.count`, `tally.limit`) over an application layout and profile, and its golden fixture `A1`, which carry the extension point of ABI LLD §7.1 and §8.1 through the matrix in `nc-rust`;
- the cross-runtime conformance matrix runner (`runtime × partition × batch_size × ring_capacity × verify_ownership`, including `nc-rust --operator-impl native|c-ffi`);
- the `kill -9` (`SIGKILL`) crash-recovery harness (testing both mid-epoch and mid-commit kill points).

*(GPU-vs-CPU parity verification for associative operators is owned by `NC-MUSEUM-GPU` in `docs/intent/museum/`.)*

## 2. Five-way layout conformance check (`libraries/conformance/layout/`)

`libraries/conformance/layout/fields.txt` lists every named field across `NC-WIRE-RECORD`, `NC-STATE-SLOT` (`ACCOUNT`, `ENTITY`, and `ACCOUNT-WINDOWED` profiles), `NC-SAVEPOINT-HEADER`, `NC-AUDIO-EVENT`, `NC-RING-HEADER`, `NC-KEYDIR-ENTRY`, `NC-OP-INFO`, and `NC-OP-CTX` (including draft and deferred layouts and profiles, whose binary layouts are frozen in the headers and bindings in M1).

Each line of `fields.txt` is `<record> <field> <c-type> <c-expr>`. `<c-expr>` is a member path (`account.tx_count`, `op_scratch[0]`), a member plus a nested struct offset `member+offsetof(T,f)` (the payload `REDEFINES` lines such as `WRF-MERCHANT-ID`), a member path with a byte sub-range `+N:W` (offset `N` and width `W` bytes within that member, used for `REDEFINES` pairs such as `WR-PRIMARY-A`), or `@SIZE`, which with field name `@SIZE` lists the whole record's size. `FILLER` and reserved bytes have no COBOL name and are covered by the `@SIZE` lines and the per-language reserved-byte asserts.

The check executes five independent layout dumpers and asserts byte-for-byte identical `<record> <field> <offset> <size>` output across all five:
1. C11 / C++17 (`offsetof` and `sizeof` over `nanocrick_abi.h`, compiled with `-Wall -Wextra -Wpadded`).
2. GnuCOBOL (`cobc -fixed` and `cobc -free` over `libraries/abi/copybooks/NC*.cpy` using `ADDRESS OF` and `LENGTH OF`).
3. Rust (`core::mem::offset_of!` and `core::mem::size_of` over `nc-abi`).
4. Go (`unsafe.Offsetof` and `unsafe.Sizeof` over `nanocrick/nc`).
5. Elixir (`Nanocrick.ABI` field offset/width table and binary round-trip check).

### 2.1 Harness mechanics

`libraries/conformance/layout/` is a Cargo crate (`nc-layout`, depending only on `nc-abi`) whose binary `nc-layout` is the driver. There are six dumpers, one per listing: `c11`, `cobol-fixed`, `cobol-free`, `rust`, `go` and `elixir`.

- **`c11`**: the driver generates a C program from `fields.txt` (one `printf` of `offsetof`/`sizeof` per line, following the grammar above), compiles it with `cc -std=c11 -Wall -Wextra -Wpadded` against `nanocrick_abi.h`, and runs it. When `cc --version` does not exit 0, the `c11` dumper is unavailable as `toolchain missing: cc`, like a dumper that exits 69.
- **`rust`**: the driver prints `nc_abi::layout_listing()`, which computes every row with `core::mem::offset_of!` and `size_of`, in `fields.txt` order; a `fields.txt` row with no binding row, a binding row with no `fields.txt` row, and a binding table whose rows are not in `fields.txt` order are each a dumper failure.
- **`cobol-fixed`, `cobol-free`, `go`, `elixir`**: executables in `libraries/conformance/layout/dumpers/` (`cobol.sh fixed|free`, `go.sh`, `elixir.sh`), each invoked with the path of `fields.txt`.
- **COBOL program.** `cobol.sh` generates one COBOL program from `fields.txt` with `dumpers/cobol-gen.awk` and compiles it with `cobc -x -fixed` or `cobc -x -free`. The program `COPY`s every `libraries/abi/copybooks/NC*.cpy` and, per `fields.txt` line, sets one pointer to `ADDRESS OF` the record and another to `ADDRESS OF` the field (named by the line's field column, which is the copybook data name), prints the difference as the offset and `LENGTH OF` the field as the size; an `@SIZE` line prints offset `0` and `LENGTH OF` the record. A field with `OCCURS` is addressed at its first element; a c-expr with `[k]` selects element `k + 1` and lists that element's length, and a c-expr without `[` lists the whole table (element length × the `OCCURS` count the generator reads from the copybook). A `[k]` c-expr on a field without `OCCURS` (`account.risk_flags[0]` against the named byte `SSA-RISK-SPEND`) needs no special case: the copybook names each such byte, and the comparison with the `c11` listing checks its offset. The generator fails, naming the row, when a field name is not a copybook data name or belongs to a different `01` record than the row's record column. The copybooks are used unmodified: the `-fixed` program `COPY`s them from `libraries/abi/copybooks/`; the `-free` program is the same source without the fixed-form margin, and `cobol.sh` makes it, and a copy of each copybook with its six-column sequence area removed, under `target/cobol/` of the crate (the sequence area of every copybook line is blank). Build artefacts live in a per-invocation directory under `target/cobol/` that is removed on success. When the C compiler recorded in `cobc --info` (`COB_CC`) does not exist on the machine, `cobol.sh` compiles with `cc`.

Every dumper prints its listing on stdout, one `<record> <field> <offset> <size>` line per `fields.txt` line in `fields.txt` order, and exits 0. A dumper that cannot run exits **69** with one stderr line naming what is missing: `toolchain missing: <tool>` when its compiler or VM does not run (a tool counts as present only when its version command — `cobc --version`, `go version`, `elixir --version` — exits 0, so a tool that is on `PATH` but cannot start is missing), or `binding missing: <path>` when the toolchain runs but the binding it reads does not exist. Any other non-zero exit is a dumper failure.

The driver writes each listing to `target/listings/<dumper>.txt` under the crate, compares every listing line by line with the `c11` listing (equality with one reference is equality of every pair), and prints one status line per dumper (`identical`, `DIFFERS` with the first differing line, `FAILED`, or the dumper's `toolchain missing:` / `binding missing:` line). `--listing NAME=FILE` adds an externally produced listing to the comparison. Exit status: **0** when all six dumpers ran and every listing is identical; **1** when any listing differs from the reference, lacks or adds a line, or a dumper fails; **2** (incomplete) when every listing that was produced is identical but at least one dumper exited 69. A dumper that exited 69 is never counted as passing. Without the `c11` listing there is no reference: every other listing is written but reported as `not compared (no c11 reference)`, no listing counts as identical, and the verdict is incomplete (exit 2) unless a dumper failed (exit 1).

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

In addition to each runtime's native implementation, `libraries/conformance/operators/fraud_ops.c` provides the canonical Tier-1 C ABI implementation exporting `nc_op_fraud_spend_{abi_version,info,apply,apply_batch}`, `nc_op_fraud_velocity_*`, `nc_op_fraud_geo_*` (where `apply_batch` (`n >= 1`, `verdicts` in/out) returns `uint32_t m` (`1..n`) including the failing record at `verdicts[m - 1]`. `nc-rust run --operator-impl c-ffi` links and invokes these C ABI entry points directly.

### 3.4 Application chain (`tally.count`, `tally.limit`)

A two-operator chain that a program could have written for itself: a per-key event counter with a threshold. It uses application ids (ABI LLD §7.1, §8.1) and no copybook entry; this section is the whole definition of its records and slots. It runs in `nc-rust`, natively (`nc-cli`) and as Tier-1 C operators (`libraries/conformance/operators/tally_ops.c`, exports `nc_op_tally_count_*` and `nc_op_tally_limit_*`). In `nc-go` and `nc-elixir`, unreleased reference runtimes, it is deferred (`[D]`, HLD Distribution).

Both operators declare `abi_version` `1`, layout `0x80` and profile `0x8000`, with the names, masks and flags of the table below. The C operators read and write the slot and payload fields byte by byte or with `memcpy` (the fields at offsets 5 and 21 are unaligned), and do their wrapping arithmetic in unsigned types (`uint64_t` for `sum`, converted to and from its two's-complement bytes), so no C undefined behavior is involved.

**Layout `0x80` `TALLY_EVENT`** (records): `domain_id` is the key; `category_code` the event kind (`0` invalid, `2` count-only, any other value an ordinary event); `primary_value` the amount; `secondary_value` is not read. Payload bytes `0..3` hold `units` (`u32`) and bytes `5..6` `tag` (`u16`, at an odd offset on purpose); no other payload byte is read.

**Profile `0x8000` `TALLY`** (slots):

| Off | Width | Field | Owner |
|---|---|---|---|
| 0 | `u64` | `count` | `tally.count` |
| 8 | `i64` | `sum` | `tally.count` |
| 16 | `u32` | `max_units` | `tally.limit` |
| 20 | `u8` | `over` (sticky `0→1`) | `tally.limit` |
| 21 | `u16` | `last_tag` (odd offset) | `tally.limit` |
| 23..63 | — | unused, stays zero | — |

| Index | Name | `owned_slot_bytes` | `owned_scratch_bytes` | `algebra_flags` |
|---|---|---|---|---|
| 0 | `tally.count` | bytes `0..15` (`0x0000_0000_0000_FFFF`) | byte `0` (`0x1`) | `ASSOCIATIVE \| COMMUTATIVE` (`0x03`) |
| 1 | `tally.limit` | bytes `16..22` (`0x0000_0000_007F_0000`) | none (`0x0`) | none (`0x00`) |

The algebra flags describe the slot update only (`count` and `sum` do not depend on record order), as for `fraud.velocity`; the `op_scratch[0]` threshold signal does depend on order.

**`tally.count`** (operator 0):
1. If `category_code == 0`: return `REJECT` before any write.
2. `count = wrapping_add_u64(count, 1)`; `sum = wrapping_add_i64(sum, primary_value)`.
3. `op_scratch[0] = 1` if `sum > 10_000`, else `0`.
4. Return `DROP` if `category_code == 2`, else `PASS`.

**`tally.limit`** (operator 1, last):
1. `units` = payload `u32` at offset 0; `tag` = payload `u16` at offset 5.
2. If `units > max_units`: `max_units = units`. Then `last_tag = tag`.
3. If `op_scratch[0] == 1` and `over == 0`: set `over = 1` and return `EMIT`.
4. If `units >= 65_000`: return `EMIT`.
5. Return `PASS`.

Each operator reads only its own slot bytes and record bytes, and `tally.limit` learns the threshold from `op_scratch[0]`, so the partitions `2` and `1,1` give identical bytes (runtime LLD §3).

## 4. Deterministic fixture generator (`libraries/conformance/datagen/`)

The crate also builds as the binary `nc-datagen`, whose `emit g1|g2|g3|a1 --out FILE` writes the named golden stream with the same bytes the runner feeds the runtimes; it is how harnesses outside the runner, such as the museum handshake, materialise a fixture.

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
- A late position applies to every data record, including a poison record when `poison_every` makes the two coincide. A CHECKPOINT position wins over every other position rule: a position that is both a barrier position and a late or poison position is emitted as the CHECKPOINT.
- After the `record_count` loop: if the last emitted record was not a `CHECKPOINT`, append a final `CHECKPOINT` record with the next `epoch_id` and `timestamp_ns = 1_700_000_000_000_000_000 + record_count * 500_000`, followed immediately by an `END_OF_STREAM` (`0xFE`) control record (`sequence_id = 0`, `timestamp_ns = 0`, `layout_id = 0`, all other fields zero, `record_flags = 0x01` + computed `record_crc32` when `--crc on`).

### 4.3 Data record field formulas

| Field | Formula |
|---|---|
| `sequence_id` | `i + 1` |
| `timestamp_ns` | `base = 1_700_000_000_000_000_000 + i * 500_000 + (w0 % 250_000)`. When `i % 997 == 500`, subtract `120_000_000_000` (producing an out-of-order late record). |
| `domain_id` (`--dist uniform`) | `(w1 % slot_count) as u32` |
| `domain_id` (`--dist zipf`) | `rank` is the smallest `k` in `0..slot_count` with `C[k] > (w1 % C[slot_count - 1])`, where `C[k] = sum_{j=0..=k} floor(2^40 / (j + 1))`. Then `domain_id = perm[rank]`, where `perm` is a Fisher–Yates shuffle of `[0, 1, ..., slot_count - 1]` (`for i = slot_count - 1 down to 1: j = (rng.next() % (i + 1)); swap(perm[i], perm[j])`) driven by a separate SplitMix64 initialized with `seed ^ 0x5A5A_5A5A_5A5A_5A5A`. Passing `--zipf-layout contiguous` sets `perm[k] = k`. |
| `category_code` | `(5411 + ((w2 >> 48) % 16)) as u16` |
| `status_flag` | `0x01` (`0xEE` when `(i + 1) % poison_every == 0`) |
| `layout_id` | `1` (`NC_LAYOUT_FRAUD_AUTH`) |
| `primary_value` | If `(w2 >> 32) % 1000 == 0`: `500_001 + (w2 % 2_000_000) as i64` (high value). Else if `(w2 >> 32) % 200 == 1`: `-(((w2 % 20_000) + 100) as i64)` (refund). Else `((w2 % 20_000) + 100) as i64`. |
| `secondary_value` | If `w3 % 500 == 0`: `w3 >> 16` (travel geo). Else `splitmix64_once(seed ^ (domain_id as u64)) & 0xFFFF_FFFF` (home geo). |
| `payload` (`WR-PAYLOAD-FRAUD`) | `merchant_id = w0 >> 32` (`u64`), `terminal_id = (w1 >> 40) as u32`, `currency_numeric = 840` (`u16`), `entry_mode = 5` (`u8`), `card_present = 1` (`u8`), `_reserved[48] = 0`. |
| `record_flags` & `record_crc32` | Unless `--crc off` is set, set `record_flags = 0x01` (`NC_RECFLAG_CRC_PRESENT`) and compute `record_crc32` (CRC-32/ISO-HDLC over all 128 bytes with bytes `40..43` zero). |


### 4.4 Application fixture stream (`A1`)

`A1` feeds the application chain (§3.4): seed `0x4E41_4E4F_5441_4C59`, `slot_count = 2000`, `barrier_every = 2500`, `10,000` positions, CRC on, and the barrier rules of §4.2 (a CHECKPOINT at `(i + 1) % 2500 == 0` with `timestamp_ns = 1_700_000_000_000_000_000 + i * 500_000` and no draw; after the loop the final CHECKPOINT when needed, then END_OF_STREAM), so `A1` has 4 epochs and `10,001` records. `A1` has no poison positions (`poison_every = 0`) and no late records (the late rule of §4.3 does not apply). A CHECKPOINT position wins over every rule below. A data record at position `i` draws `w0, w1, w2, w3` in that order and is:

| Field | Formula |
|---|---|
| `sequence_id` | `i + 1` |
| `timestamp_ns` | `1_700_000_000_000_000_000 + i * 500_000 + (w0 % 250_000)` |
| `domain_id` | `(w1 % 2000) as u32` |
| `category_code` | `0` when `i % 1009 == 17`; else `1 + ((w2 >> 48) % 3) as u16` |
| `status_flag`, `layout_id` | `0x01`, `0x80` |
| `primary_value` | `(w2 % 5_000) as i64 - 1_000` |
| `secondary_value` | `w3` |
| `payload` | the little-endian bytes of `w0, w1, w2, w3, !w0, !w1, !w2, !w3`, then bytes `0..3` set to `(w3 % 70_000) as u32` and bytes `5..6` to `(w3 >> 40) as u16`, little-endian |

Then host-validation positions, applied after the draws so every draw stays aligned: `i % 997 == 300` sets `layout_id = 0x81` (another application layout: `UNKNOWN_LAYOUT`), `i % 997 == 600` sets `layout_id = 1` (a catalogue layout: `LAYOUT_MISMATCH`), and `i % 997 == 900` sets `domain_id = 2000` (`DOMAIN_OUT_OF_RANGE`). A record that is both a host-validation position and a `category_code = 0` position keeps both values and is dead-lettered by the host before any operator runs (no position of `A1` is both). `record_flags = 0x01` and `record_crc32` are computed last. `nc-datagen emit a1 --out FILE` writes the stream.

## 5. Golden fixtures (`G1`, `G2`, `G3`, `A1`)

`A1` is the application stream of §4.4, with its expected digests in `libraries/conformance/fixtures/a1/`. The rest of this section defines `G1`–`G3`.

Each golden fixture uses `--seed 0x4E41_4E4F_4352_4B01`, `slot_count = 3000`, `barrier_every = 2500`, `poison_every = 997`, over `10,000` positions (`i = 0..9999`, across `4` epochs: Epoch 1 = `0..2499`, Epoch 2 = `2500..4999`, Epoch 3 = `5000..7499`, Epoch 4 = `7500..9999`) + `END_OF_STREAM` (`0xFE` at index `10,000`) = **10,001 records** (`1,280,128` bytes). The expected SHA-256 digests (`egress.sha256`, `dlq.sha256`, `export.sha256`) are committed with the fixtures in `libraries/conformance/fixtures/`:
- **`G1` (Uniform)**: `--dist uniform --crc on`.
- **`G2` (Zipf)**: `--dist zipf --crc on`.
- **`G3` (Validation & DLQ Coverage)**: Generated by first producing the complete `10,001`-record `G1` stream (so PRNG draws at all unmutated positions are identical to `G1`), and then mutating/overwriting the records at the listed positions across **all four epochs** (covering every DLQ reason code `1..11` and multi-fault validation precedence):
  - **Epoch 1 (`0..2499`)**:
    - `i = 100`: `UNKNOWN_STATUS` (`2`) — mutate `G1[100]`: set `status_flag = 0x00` (`INVALID`), recompute CRC;
    - `i = 200`: `UNKNOWN_STATUS` (`2`) — mutate `G1[200]`: set `status_flag = 0x7F`, recompute CRC;
    - `i = 300`: `UNEXPECTED_STATUS` (`3`) — mutate `G1[300]`: set `status_flag = 0x02` (`ALERT` on ingress), recompute CRC;
    - `i = 400`: `CRC_MISMATCH` (`4`) — mutate `G1[400]`: `record_crc32 ^= 0xFFFF_FFFF`;
    - `i = 501`: **Multi-fault precedence** (`CRC_MISMATCH` `4` over `POISON_MARKED` `1`, `RESERVED_NONZERO` `5`, `DOMAIN_OUT_OF_RANGE` `8`) — mutate `G1[501]`: set `status_flag = 0xEE`, `dlq_op_index = 9`, `domain_id = 99999`, `record_crc32 ^= 0xFFFF_FFFF`.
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

**`A1` cells.** `A1` runs the application chain (`--profile 32768 --layout 128 --slots 2000 --operators tally.count,tally.limit`) in `nc-rust --operator-impl native` and `nc-rust --operator-impl c-ffi`, over the two-operator partitions `2` (one stage) and `1,1` (two stages) and the same batch sizes, ring capacities and ownership settings: 48 cells, compared with the committed `fixtures/a1/` digests. The matrix's partition axis is therefore `3`, `2,1`, `1,1,1` for `G1`–`G3` and `2`, `1,1` for `A1`. `A1` cells for `nc-go` and `nc-elixir` are deferred (`[D]`): they are unreleased reference runtimes, and application layouts and profiles are implemented in Rust only.

In addition, the conformance runner executes **test-only misbehaving operators**, each expecting exit code `70` and `stop = "error"` with no DLQ record and no savepoint commit:
- **bad verdict value** (a verdict `> 3`; in `nc-elixir`, a verdict term other than the four allowed atoms) → `NC-E-OPERATOR-PROTOCOL`; runs in every partition (`3`, `2,1`, `1,1,1`);
- **panic** inside the operator → `NC-E-OPERATOR-TRAP`; Rust native operators only, in every partition;
- **`REJECT` at `k > 0`** → `NC-E-OPERATOR-PROTOCOL`; runs in every partition;
- **`EMIT` at a non-last operator** → `NC-E-OPERATOR-PROTOCOL`; runs in every partition;
- **write outside owned bytes** → `NC-E-OPERATOR-PROTOCOL`; runs with partition `3` and `--verify-ownership` on;
- **write then `REJECT`** at `k == 0` → `NC-E-OPERATOR-PROTOCOL`; runs with partition `3` and `--verify-ownership` on.
There is no DLQ fixture for reasons 12 or 13; those reasons are reserved for the deferred Tier-2 sandbox.

The **syscall-trace check** (`C6`) runs each creation commit under `strace -f -y -e trace=openat,write,pwrite64,fdatasync,fsync,rename,renameat,renameat2` in `nc-rust --operator-impl native`, `nc-rust --operator-impl c-ffi` (the C reference operators of §3.3) and `nc-go`, and asserts the order: image writes to `target.tmp`, `fdatasync(target.tmp)`, `rename(target.tmp, target)`, `fsync` of the parent directory. `nc-elixir` fsyncs the directory itself (runtime LLD §6.3); its ExUnit test checks the same order under strace, where BEAM writes appear as `writev`.

The **RSS-delta check** (`C3`) runs `G1`-generator streams of `10^6` and `10^7` records in each runtime and asserts that peak RSS differs by less than `4 MiB`. Each length's peak RSS is the minimum peak over several identical runs (§6.3 `rss`): the bound compares minimum peaks, which removes allocator and virtual-machine noise unrelated to input length (the BEAM's peak RSS varies by several MiB between identical runs). The 4 MiB bound is provisional and is recalibrated from measured runs when `gym/fraud-velocity/RESULTS.md` exists.

### 6.2 Crash-recovery harness (`C6`)
**Crash fixture `K1`.** The `G1` generator parameters with `barrier_every = 1000`: 10,000 positions in 10 epochs, plus `END_OF_STREAM` (10,001 records). `G1` has only 4 epochs, and the in-place commit path first runs at epoch 3, so `K1` gives every path several epochs. The baseline is the uninterrupted `nc-rust --operator-impl native --partition 3` run of `K1`.

**Named fault points.** Compiled in only under a `fault-inject` feature, each runtime can stop itself with `SIGKILL` at a named point of a chosen epoch's commit:
- creation commits (epochs 1 and 2): `tmp_written`, `tmp_synced`, `renamed`, `dir_synced`;
- in-place commits (epoch ≥ 3): `payload_partial`, `header_written`, `synced`.

The harness selects the point with the environment variables `NC_FAULT_POINT=<name>` and `NC_FAULT_EPOCH=<n>`; when that commit reaches the named point, the process sends itself `SIGKILL`. Builds without `fault-inject` ignore both variables.

For each runtime (`nc-rust`, `nc-go`, `nc-elixir`):
1. For each fault point that exists on that epoch's commit path, and for epochs 1, 2 and 3 (and one later epoch for the in-place points), run `K1` until the fault point fires.
2. Also run a random `kill -9` loop: 50 iterations, with kill delays drawn from a SplitMix64 stream with a fixed seed, uniformly in `[0, 2 × W)`, where `W` is the wall time of one uninterrupted `K1` run of that runtime's own build, measured once before its loop, so the kills span that runtime's start-up, record processing and commits. Per runtime, the harness reports how many kills landed before the process exited and how many of those landed after the first commit (the savepoint file `B.a` existed when the process died).
3. After each crash, append garbage records to `egress.bin` and `dlq.bin` beyond the committed cursors, restart against the same savepoint base, ingress, egress and DLQ, and run to `END_OF_STREAM`.
4. Require the final `egress.bin`, `dlq.bin` and `savepoint export` SHA-256 digests to equal the uninterrupted baseline's.

### 6.3 Runner mechanics (`libraries/conformance/runner/`)

`libraries/conformance/runner/` is a Cargo crate (`nc-conformance`, depending on `nc-datagen` and `sha2`) that is both a library of runner primitives, reused by `gym/fraud-velocity/`, and the binary `nc-conformance` with the subcommands `matrix` (§6.1 conformance matrix), `crash` (§6.2), `syscall-order` (§6.1 syscall-trace check) and `rss` (§6.1 RSS-delta check). Generated fixtures and run directories live under `target/` of the crate (or `--out DIR`) and are never committed; the only committed digests are the golden `*.sha256` files of §5.

**Runtime cells.** Every runtime is driven through the CLI contract of `runtime-design.md` §7, so a cell is an executable plus flags:
- `nc-rust native` and `nc-rust c-ffi` run the `nc-rust` binary named by `NC_RUST_BIN`; without it the runner builds `libraries/runtimes/nc-rust` with `cargo build --release -p nc-cli` into the runner's own `target/nc-rust/` and uses that binary. The crash harness uses a second build with `--features fault-inject` (`NC_RUST_FAULT_BIN`, or built into `target/nc-rust-fault/`). `nc-rust` is never unavailable: a build of either form that fails, or a `cargo` that cannot be started, fails every cell and check that needs that build, with the reason `nc-rust build failed: …`.
- `nc-go` and `nc-elixir` run the executable named by `NC_GO_BIN` / `NC_ELIXIR_BIN`. `crash` needs their `fault-inject` builds (§6.2) and takes them from `NC_GO_FAULT_BIN` / `NC_ELIXIR_FAULT_BIN`, falling back to `NC_GO_BIN` / `NC_ELIXIR_BIN` when the fault variable is unset; `matrix`, `syscall-order` and `rss` read only `NC_GO_BIN` / `NC_ELIXIR_BIN`. The runner first requires the toolchain to run (`go version`, `elixir --version` exit 0) and reports `toolchain missing: go` / `toolchain missing: elixir` otherwise; with the toolchain present and no executable named (for `crash`, by neither the fault variable nor the plain one), it reports `runtime missing: nc-go` / `runtime missing: nc-elixir`. A variable that is set must name an executable file (a relative path is resolved against the current directory); otherwise the runtime is unavailable as `runtime missing: nc-go (NC_GO_BIN=<value> is not an executable file)` (likewise for each variable), and `crash` does not fall back from a set fault variable to the plain one. `--operator-impl` is passed only to `nc-rust`.

An unavailable runtime turns each of its cells into an `unavailable` line carrying that reason. Unavailable cells are counted and reported by runtime; they are never counted as passing. `unavailable` is reserved for a foreign runtime (`nc-go`, `nc-elixir`) whose toolchain or executable is missing, and for `strace` in `syscall-order`.

**Runs.** Every runtime invocation — `run`, `savepoint export`, the traced run under `strace`, and the RSS probe with the runtime it spawns — starts in a new process group whose id is the spawned process's pid, and has a time limit: 900 s, or the positive whole number of seconds in `NC_CONFORMANCE_TIMEOUT_S` (any other value of that variable is a usage error, exit **64**). An invocation that exceeds it is killed by sending `SIGKILL` to its process group (`kill -s KILL -- -<pgid>`), so a wrapper script that starts the runtime without `exec` leaves nothing running, and its cell or check fails with the reason `timeout after <N> s`. The crash harness sends its random kills to the process group the same way.

**Reasons.** Every unavailable or failure reason is reduced to one line before it is printed or written to `matrix.tsv`: its lines are trimmed and joined with ` / `, tabs become spaces, and a reason longer than 400 characters is cut there and ends in `…`.

**Digests.** A cell runs in a fresh directory (`in.bin`, `egress.bin`, `dlq.bin`, savepoint base `sp`), then runs `savepoint export sp --out export.bin` with the same runtime's CLI. Its three digests are SHA-256 over the bytes of `egress.bin`, of `dlq.bin`, and of the exported file `export.bin` (the exact bytes `savepoint export` writes, `state-design.md` §7), as lowercase hex.

**Verdicts.** Every subcommand prints one line per cell or check and a summary (cells in the matrix, cells run, cells matching, mismatches, unavailable cells by runtime and reason, wall time), and exits **0** when every cell ran and passed, **1** when any cell mismatched or failed, and **2** (incomplete) when no cell failed but at least one was unavailable.

- **`matrix`** generates `G1`, `G2`, `G3` and `A1` with `nc-datagen`, runs every selected cell of §6.1 (`3` fixtures × 4 runtimes × 3 partitions × 3 batch sizes × 2 ring capacities × 2 ownership settings = 432 cells for `G1`–`G3`, plus 2 runtimes × 2 partitions × 3 × 2 × 2 = 48 cells for `A1`: 480 cells), passing each fixture's chain flags (§6.1), compares each cell's three digests with the committed `fixtures/<g>/{egress,dlq,export}.sha256`, and writes one tab-separated line per cell (fixture, runtime, partition, batch, ring, ownership, status, the three digests, wall milliseconds) to `matrix.tsv` in the output directory. It prints one line per cell: `<fixture> <runtime> p=<partition> b=<batch> r=<ring> v=on|off: match`, `MISMATCH <cell>: …`, `FAILED <cell>: …` or `<cell>: unavailable (<reason>)`. `--fixture`, `--runtime` (a `matrix.tsv` runtime name), `--partition`, `--batch`, `--ring` and `--verify`, each repeatable, restrict one axis to the listed values; a value that is not on its axis is a usage error (exit **64**) whose message names that axis's values, and so is a combination of values that selects no cell (`--fixture a1 --partition 3`), whose message says so, so a filter never selects an empty matrix.
- **`crash`** runs the uninterrupted `K1` baseline (`nc-rust --operator-impl native --partition 3`), then, per runtime, every (fault point, epoch) pair of the seven named points × epochs `1`, `2`, `3` and `6`. A pair is on the commit path when it names a creation point at epoch 1 or 2 or an in-place point at epoch 3 or later: the run must die by `SIGKILL` (otherwise the pair is reported as `fault point not exposed` and fails) and is then recovered per §6.2 steps 3–4. A pair off the commit path must run to `END_OF_STREAM` without a signal and match the baseline. The random loop of each runtime first runs `K1` once uninterrupted with that runtime's `fault-inject` build (partition `3`, no fault variables) and takes its wall time `W`; when that run fails, every iteration of the loop fails with its reason. It then draws its 50 kill delays from SplitMix64 seeded `0x4352_4153_485F_4B31`, uniformly in `[0, 2 × W)`, and rotates partitions `3`, `2,1`, `1,1,1`. Each iteration prints one line (delay, partition, whether the kill landed before the process exited and, if it did, whether after the first commit, and the recovery result), and each loop ends with a line giving its seed, window, the number of kills that landed before exit, how many of those landed after the first commit, and the number of iterations recovered and matching. `--runtime R`, repeatable, restricts the fault pairs and the random loops to the named runtimes; `R` is `nc-rust`, `nc-go` or `nc-elixir`, any other value is a usage error (exit **64**), and without the flag all three run. The baseline runs in every case.
- **`syscall-order`** requires `strace` to run (`strace -V`; otherwise `toolchain missing: strace`), and for each of three traced runtimes, `nc-rust --operator-impl native`, `nc-rust --operator-impl c-ffi` (the C reference operators of §3.3 under the `nc-rust` host) and `nc-go`, runs `G1` under `strace -f -y -e trace=openat,write,pwrite64,fdatasync,fsync,rename,renameat,renameat2`, and checks every rename of `X.tmp` to `X`. The output directory is made absolute, with symbolic links resolved, before the runs, so the paths `strace -y` prints are the paths the check derives from it. The check: at least one write to `X.tmp` precedes it, an `fdatasync` of `X.tmp` follows the last such write and precedes the rename, and an `fsync` of `X`'s parent directory follows the rename before the run's next write to any savepoint file. `G1` has exactly two creation commits (epochs 1 and 2) in each trace. Each trace is reported, and its `strace.txt` kept, under the runtime name that `matrix.tsv` uses (`nc-rust-native`, `nc-rust-c-ffi`, `nc-go`), in a subdirectory of that name of the output directory, so the two `nc-rust` forms are distinguishable. The trace parser is tested on recorded transcripts independently of `strace`: a committed excerpt of a real `strace` 7.3 transcript of `nc-rust` over `G1` (`runner/tests/fixtures/strace-nc-rust-g1.txt`, containing the `-y` path decoration of file descriptors, per-thread id prefixes, the directory `fsync`, and `<unfinished ...>` / `<... resumed>` pairs) and a short synthetic transcript for call shapes `nc-rust` does not issue (`renameat2`, `[pid N]` prefixes). Events are attributed to commits by file path alone, so the check is independent of which thread issues them. The parser accepts a pid prefix padded with spaces (`strace -f -o` prints the pid left-aligned in five columns). A call that `strace` splits into `<unfinished ...>` and `<... resumed>` lines is an event only when its resumed line is present, and any call counts only when its result is a non-negative number: an unfinished call with no resumed line, a failed call and a call whose result is `?` are not events.
- **`rss`** generates `G1`-parameter streams (`G1` seed, `slot_count = 3000`, `barrier_every = 2500`, `poison_every = 997`, uniform, CRC on) with `10^6` and `10^7` positions, runs each runtime with partition `3` and default batch and ring `--runs N` times per length (default 3), and measures peak RSS as `ru_maxrss` of the runtime process, read by a probe process that spawns the runtime as its only child and calls `getrusage(RUSAGE_CHILDREN)` after waiting for it. It prints each run's peak and takes the minimum peak of each length; the check passes when the `10^7` minimum exceeds the `10^6` minimum by less than 4 MiB.

## 7. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Reference fraud chain ownership** | Owned by `libraries/conformance/` (`NC-LIB-CONF`) | Owned by `gym/fraud-velocity/` (`NC-GYM-FRAUD`) | Keeps `libraries/` 100% self-contained so `libraries/conformance/`, `gym/fraud-velocity/`, and `museum/handshake/` depend solely on `libraries/`. |
| **Fraud chain decomposition** | Three disjoint-byte operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) communicating via `op_scratch[0..1]` | Single monolithic operator mutating all 40 bytes | Allows the exact same 3-operator chain to run as 1 stage (`3`), 2 stages (`2,1`), or 3 stages (`1,1,1`) with zero code changes and provable byte-for-byte equivalence. |
| **Late-record handling in `fraud.geo`** | When `seen && timestamp_ns < last_timestamp_ns`, skip the geo rule and update neither `last_timestamp_ns` nor `last_geo_hash` | Overwriting `last_timestamp_ns` with the older timestamp; or taking `max` while still updating `last_geo_hash` | Prevents out-of-order late records from regressing the account clock or corrupting the current geo anchor. |
| **First-operator validation (`timestamp_ns == 0`)** | `fraud.spend` returns `NC_VERDICT_REJECT` (`3`) before any write when `timestamp_ns == 0` | Accepting zero timestamps or allocating a separate host DLQ reason | Exercises the ABI's `OPERATOR_REJECT` (`11`) path at index 0 with zero state mutation while leaving `last_timestamp_ns == 0` and `tx_count == 0` unambiguous as "never seen" sentinels. |
| **Zipf hot-key spatial layout** | Seeded Fisher–Yates permutation of `0..slot_count` by default; `--zipf-layout contiguous` flag for unpermuted ranks | Contiguous ranks `0, 1, 2, …` only | Unpermuted Zipf places the top 64 hottest accounts on page 0 (`domain_id 0..63`), artificially inflating L1d/page-cache hit rates and under-counting dirty 4 KiB pages. |
| **Unavailable runtimes and toolchains** | Reported by name (`toolchain missing:`, `runtime missing:`, `binding missing:`), exit 69 per dumper and an `incomplete` verdict (exit 2) per harness | Skipping the cells silently; failing the whole run | A skip reads as a pass and hides missing coverage; a hard failure makes the checks unusable on any host lacking one toolchain. A distinct verdict keeps both the result and the gap visible. |
| **Harness language** | Rust crates for the layout driver and the runner, shell scripts only for dumpers whose toolchain is not Rust or C | Python or shell drivers | The runner reuses `nc-datagen` in-process to generate fixtures and shares one cell runner with `gym/fraud-velocity/`; the drivers then need no toolchain beyond the one that builds `nc-rust`. |
| **Peak RSS measurement** | `ru_maxrss` from `getrusage(RUSAGE_CHILDREN)` in a probe whose only child is the runtime | Polling `/proc/<pid>/status` `VmHWM`; `/usr/bin/time -v` | Polling can miss the final value when the process exits; `/usr/bin/time` is an extra tool. The kernel's own high-water mark of the reaped child is exact and needs only libc. |
| **The C reference in the syscall-trace check** | `nc-rust --operator-impl c-ffi`: the Tier-1 C reference operators of §3.3 hosted by `nc-rust`, traced beside `nc-rust --operator-impl native` and `nc-go` | A standalone C savepoint writer traced as a separate runtime | The C reference consists of operators only, and the savepoint commit path is the host runtime's, so the C reference commits a savepoint only as operators hosted by a runtime. Tracing the `c-ffi` form proves that path, with the C operators installed, performs the creation-commit order; a standalone C writer would be a second commit implementation built only to be traced. |
| **`G3` construction** | Generate `G1` completely first, then mutate/overwrite the listed indices across all 4 epochs | Injecting faults inside the PRNG loop | Preserves exact PRNG alignment with `G1` at all unmutated positions and guarantees every epoch `1..4` exercises DLQ cursor advancement (`dlq_record_offset`) and `Characteristic C7`. |
| **Fault-inject builds of `nc-go` and `nc-elixir` in `crash`** | `crash` reads `NC_GO_FAULT_BIN` / `NC_ELIXIR_FAULT_BIN`, falling back to `NC_GO_BIN` / `NC_ELIXIR_BIN` when the fault variable is unset; `matrix`, `syscall-order` and `rss` read only `NC_GO_BIN` / `NC_ELIXIR_BIN` | One variable per runtime, which the caller re-points between subcommands; choosing the build by probing executables | `matrix`, `syscall-order` and `rss` need the normal build and `crash` needs the fault build, so a caller that exports both needs two names, as `nc-rust` has (`NC_RUST_BIN`, `NC_RUST_FAULT_BIN`). With one variable the caller re-points it between subcommands, and a normal build behind `crash` fails every pair on the commit path as `fault point not exposed`. Choosing the build by probing would work around a variable pointed at the wrong binary instead of reporting it as `fault point not exposed`. The fallback lets a caller that has only `NC_GO_BIN` / `NC_ELIXIR_BIN`, naming the fault build, run `crash` without a second variable. |
| **A failed `nc-rust` build in the runner** | A failure (exit 1) of every cell and check that needs the build | Reporting it as `unavailable` (exit 2), like a missing foreign runtime | The runner builds `nc-rust` from the tree under test, so a build that fails is a defect in that tree, not a tool the host lacks; reported as incomplete it would read as partial coverage rather than as a broken tree. `unavailable` stays reserved for foreign runtimes and tools the host may legitimately lack. |
| **A `matrix` filter value off its axis** | Usage error (exit 64) naming the axis's accepted values | Running the empty selection and reporting `PASS: 0 cells` | An empty selection passes vacuously, so a mistyped value (`nc-rust` for `nc-rust-native`) would report success with nothing checked. |
| **Random-kill window in `crash`** | `[0, 2 × W)` with `W` that runtime's own uninterrupted `K1` wall time, plus a count of kills that landed after the first commit | One window, `2 ×` the `nc-rust` baseline wall, for every runtime; a fixed absolute window | Runtimes differ in start-up time (BEAM boot) by more than the whole `nc-rust` `K1` run, so a shared window lands nearly every kill of a slow-starting runtime before its first record. A per-runtime window spreads the kills over that runtime's processing and commits, and the after-first-commit count shows how many reached them. |
| **Peak RSS per length in `rss`** | The minimum peak over `N` identical runs (default 3) | One run per length; the median of `N` runs; a larger bound for `nc-elixir` | Allocator and VM noise only adds to a peak, while growth with input length is present in every run, so the minimum is the run least disturbed by unrelated noise. A single run or a median keeps that noise in the comparison, and a larger bound would also admit real growth. |
| **A conformance chain for the extension point** | A small application chain (`tally.count`, `tally.limit`) with its own layout, profile and fixture `A1`, defined only in this LLD | Running the fraud chain under an application id; unit tests of the accessors alone | Re-labelling the fraud chain would leave the payload and slot bytes copybook-defined, so nothing would show that the host treats application bytes as opaque. Unit tests do not cover partitions, batch sizes, ring capacities, restore and export together, which is the claim the matrix makes for the catalogue chain. |
| **Odd-offset fields in the application chain** | `tag` at payload offset 5 and `last_tag` at slot offset 21 | Only naturally aligned fields | Applications place fields where they want them; the accessors must read and write unaligned little-endian fields exactly, and the matrix proves it in both the native and the C operators. |
| **The application chain in C** | Tier-1 C operators (`tally_ops.c`) run as `nc-rust --operator-impl c-ffi` cells | Native Rust only | The Tier-1 C ABI carries the application ids in `nc_op_info_t` unchanged; the C cells show it, at the cost of one small C file. |
| **Output of the runner subcommands** | One line per cell, check or random-kill iteration, passing ones included, plus the summary | Printing only failures and the summary | A log of failures alone cannot tell a cell that passed from one that never ran; one line per cell lets a reader audit coverage from the output, at the cost of a long log (480 lines for the full matrix). |
