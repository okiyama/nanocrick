---
parent: core
prefix: NC-CORE-ABI
---

# ABI — Leaf LLD (`NC-CORE-ABI`)

Parent: `docs/intent/core/core-design.md`
Specs: `abi-specs.md`
Targets: `crates/nanocrick-abi/copybooks/NC*.cpy`, `crates/nanocrick-abi/include/nanocrick_abi.h`, `crates/nanocrick-abi/src/` (lib `nc_abi`), `conformance/layout/fields.txt`

## 1. Scope

nanocrick's records and state are cache-line native. In Rust (`nc_abi`, `no_std`) every record is a `WireRecord`: 128 bytes, `#[repr(C, align(64))]`, two cache lines, a 64-byte envelope followed by a 64-byte payload. Every unit of keyed state is a `StateSlot`: 64 bytes, `#[repr(C, align(64))]`, one cache line. Both, and the 128-byte `SavepointHeader`, are plain-old-data (`bytemuck::Pod`) structs that the engine views and mutates in place, with no serialization step. The copybooks of §2 define every byte of them canonically; `nanocrick_abi.h` and the Rust structs mirror the copybooks and are checked against them field by field (§10).

This LLD defines every byte that crosses a file, ring or language boundary, except the bytes an application defines for itself (§7.1, §8.1):

- the copybook conventions;
- the record types and their fields;
- the status, layout and dead-letter code spaces, including the id ranges reserved for application layouts and profiles;
- the record validation contract;
- the operator ABI;
- the rules the C header and the Rust binding follow.

## 2. Copybook conventions

Copybooks in `crates/nanocrick-abi/copybooks/` are the canonical layout source. The restricted subset below keeps them machine-checkable and compilable by GnuCOBOL in both fixed and free source format.

- **Integer usages:**
  - `BINARY-CHAR`, `BINARY-SHORT`, `BINARY-LONG` and `BINARY-DOUBLE`, each with an explicit `SIGNED` or `UNSIGNED`, are native-order integers of 1, 2, 4 and 8 bytes.
  - On the reference platform (x86-64) native order is little-endian, which is the ABI's byte order.
  - Packed decimal, `COMP-3`, `DISPLAY` numerics and `COMP`/`BINARY` are not used. Standard `BINARY` is big-endian, and decimal PIC truncation rules differ between compilers.
- **Byte strings:** `PIC X(n)` holds raw bytes. In a record, header or descriptor, `FILLER` marks reserved bytes, which must be zero. A state slot's reserved bytes are state like any other slot byte and are never checked (§8).
- **Alternate interpretations:** `REDEFINES` expresses them (payload per layout, profile per state slot, packed `i32` pairs).
- **Constants:** level `88` names code values on the field; level `78` holds ABI constants in `NCCONST.cpy`.
- **Line format:** each data line keeps its offset in a `*>` comment, and no line exceeds column 72.

| Copybook | Record | Size |
|---|---|---|
| `NCWIRE.cpy` | `NC-WIRE-RECORD` | 128 |
| `NCSTATE.cpy` | `NC-STATE-SLOT` | 64 |
| `NCSVPT.cpy` | `NC-SAVEPOINT-HEADER`, `NC-SAVEPOINT-MERKLE-LEAF` | 128, 32 |
| `NCOPABI.cpy` | `NC-OP-INFO`, `NC-OP-CTX` | 64, 24 |
| `NCRING.cpy` | `NC-RING-HEADER` (cross-process shared-memory rings only) | 384 |
| `NCAUDIO.cpy` | `NC-AUDIO-EVENT` (frozen, owned by the murmuration repository; `pos_x_mm`, `pos_y_mm`, `pos_z_mm` at 8, 12 and 28) | 32 |
| `NCKEYDIR.cpy` | `NC-KEYDIR-ENTRY` (draft) | 16 |
| `NCCONST.cpy` | level-78 constants | — |

`nanocrick_abi.h` mirrors every copybook. The layout conformance check (§10) compiles both and diffs the offset and size of every named field in `fields.txt` (including draft and deferred structs).

## 3. WireRecord (128 bytes)

`WireRecord` is `#[repr(C, align(64))]`, so each record occupies exactly two cache lines and an array of records has stride 128. Line 0 (bytes 0..63) is the envelope. Host validation and every v1 operator read only line 0. Line 1 (bytes 64..127) is the payload, interpreted per `layout_id`.

| Off | Width | Field | Meaning |
|---|---|---|---|
| 0 | u64 | `sequence_id` | Data: monotonic sequence. CHECKPOINT: `epoch_id`. TICK: tick number. |
| 8 | u64 | `timestamp_ns` | Event time. |
| 16 | u32 | `domain_id` | Dense slot index; must be `< slot_count` for data records. |
| 20 | u16 | `category_code` | Layout-specific code. |
| 22 | u8 | `status_flag` | Control plane (§4). |
| 23 | u8 | `layout_id` | Data plane (§7). |
| 24 | i64 | `primary_value` | Layout-specific signed fixed-point, or two `i32` (bytes 24..27 = a, 28..31 = b). |
| 32 | u64 | `secondary_value` | Layout-specific, or two `i32` (bytes 32..35 = c, 36..39 = d). |
| 40 | u32 | `record_crc32` | CRC-32/ISO-HDLC over all 128 bytes, with bytes 40..43 taken as zero. Meaningful only when `record_flags` bit 0 is set. |
| 44 | u8 | `record_flags` | Bit 0 `CRC_PRESENT`; bits 1..7 must be zero. |
| 45 | u8 | `dlq_op_index` | Zero on ingress. On DLQ write: `0xFF` for host validation, otherwise the operator index (`0..op_count-1`). |
| 46 | u16 | `dlq_reason` | Zero on ingress. On DLQ write: §6 reason code. |
| 48 | 16×u8 | `op_scratch` | Byte k is writable only by the operator at chain index k. Zero on ingress; the host zeroes it before egress. |
| 64 | 64×u8 | `payload` | Layout-specific (§7). |

**CRC definition.** CRC-32/ISO-HDLC: polynomial `0x04C11DB7` reflected, init `0xFFFFFFFF`, final XOR `0xFFFFFFFF`. This is `zlib.crc32` and the Rust `crc32fast` crate's CRC; most languages ship it in their standard library, so a reader of the format in any language can verify a record without a dependency.

## 4. Status codes (control plane)

| Code | Name | Ingress | Meaning |
|---|---|---|---|
| `0x00` | INVALID | DLQ `UNKNOWN_STATUS` | Zeroed memory is never a valid record. |
| `0x01` | NORMAL | accepted | Data record. |
| `0x02` | ALERT | DLQ `UNEXPECTED_STATUS` | Written only by the host on egress. |
| `0xEE` | POISON | DLQ `POISON_MARKED` | Producer-marked poison. |
| `0xFC` | TICK | accepted | Advances a simulation clock; never durable. Pipelines without a tick handler consume and ignore it. |
| `0xFE` | END_OF_STREAM | accepted | Flush, sync, stop reading. |
| `0xFF` | CHECKPOINT | accepted | Durable barrier. `sequence_id` is the epoch id and must exceed the last committed epoch. |
| other | — | DLQ `UNKNOWN_STATUS` | |

Control records (`0xFC`, `0xFE`, `0xFF`) must have `layout_id = 0`, `domain_id = 0`, `category_code = 0`, `primary_value = 0`, `secondary_value = 0` and an all-zero payload. `timestamp_ns` is free.

## 5. Validation contract

The host validates each ingress record in this exact order. The first failure decides the record's single DLQ reason. The order is normative: the reason is part of the DLQ record's bytes, which every topology, batch size and operator implementation must reproduce exactly.

1. `CRC_PRESENT` set and CRC mismatch → `CRC_MISMATCH` (4).
2. Status: unknown or `0x00` → `UNKNOWN_STATUS` (2); `0x02` → `UNEXPECTED_STATUS` (3); `0xEE` → `POISON_MARKED` (1).
3. Any of: `record_flags` bits 1..7, `dlq_op_index`, `dlq_reason`, or any `op_scratch` byte non-zero → `RESERVED_NONZERO` (5).
4. Control record:
   - any field from §4's zero list non-zero → `MALFORMED_CONTROL` (10);
   - CHECKPOINT with `sequence_id ≤` the last committed epoch → `BARRIER_REGRESSION` (9).
   - A host that is itself the consumer of control records, such as a simulation loop, may add host checks here (its clock-consistency rule on `TICK` and `CHECKPOINT`) and reports a failure as `MALFORMED_CONTROL` (10) with `dlq_op_index = 0xFF`.
5. Data record:
   - `layout_id` neither a catalogue data layout (`1..5`) nor the application layout the pipeline runs (§7.1) → `UNKNOWN_LAYOUT` (6). An application id is known only to a pipeline configured with it: in a pipeline of layout `0x80`, a record of layout `0x81` is unknown, and in a pipeline of a catalogue layout every application id is;
   - `layout_id` ≠ the pipeline's layout → `LAYOUT_MISMATCH` (7);
   - `domain_id ≥ slot_count` → `DOMAIN_OUT_OF_RANGE` (8).

   No check after step 1 interprets a payload byte of a data record, whatever its layout: the CRC of step 1 covers all 128 bytes, but no payload byte decides a reason, a verdict or a route.
6. Operator chain (runtime LLD): `OPERATOR_REJECT` (11) for first-operator `REJECT`. (`OPERATOR_TRAP` 12 and `OPERATOR_PROTOCOL` 13 remain in the DLQ reason code space, reserved for the `[D]` Tier-2 Wasm sandbox; in Tier-1 native/C-FFI execution, any operator protocol violation is a fatal runtime error that exits 70 with `NC-E-OPERATOR-PROTOCOL`, and a panic, trap or exception inside a Tier-1 operator exits 70 with `NC-E-OPERATOR-TRAP`.) Domain-specific target or field checks (such as `fraud.spend` rejecting `timestamp_ns == 0` or an `ECS_COMMAND` gate rejecting an invalid `target_entity`) use the first operator returning `REJECT` (`3`) before any slot or scratch write → `OPERATOR_REJECT` (`11`); no separate host DLQ reason code is allocated for domain target validation.

`KEYDIR_FULL` (14) is the DLQ reason of the `[D]` key directory (state LLD §2.1): a record whose external key finds no empty entry in the fixed-capacity table. It is written with `dlq_op_index = 0xFF`. Its place in the ordered validation above is fixed with the key-directory spec. `NCCONST.cpy` lists it as `NC-DLQ-KEYDIR-FULL`, `nanocrick_abi.h` as `NC_DLQ_KEYDIR_FULL` and `nc-abi` as `dlq_reason::KEYDIR_FULL`.

## 6. Dead-letter and egress record forms

**DLQ record.** The byte-exact original ingress record, except bytes 45..47, which carry `dlq_op_index` (`NC_DLQ_OP_HOST` = `0xFF` for host validation, or the 0-based operator index `0..op_count-1`) and `dlq_reason`. No other byte is changed: `op_scratch` keeps its ingress bytes, and because `REJECT` is returned before any operator write, no operator-time write exists at DLQ time. `record_crc32` is never recomputed, so a DLQ consumer can zero bytes 45..47 and re-verify the producer's CRC. For `RESERVED_NONZERO` records, the original contents of bytes 45..47 are not preserved.

**Egress record.** The record after the operator chain, with these changes:
- `status_flag` set to `0x02` by the host;
- `op_scratch` zeroed;
- `record_crc32` recomputed if `CRC_PRESENT` is set.

In ABI v1, operators may write only their owned `op_scratch` bytes of a record; every other record byte is read-only to them.

## 7. Layout catalogue (`layout_id`)

| Id | Layout | Status | Envelope mapping | Payload copybook group |
|---|---|---|---|---|
| 0 | CONTROL | frozen | §4 zero rule | none |
| 1 | FRAUD_AUTH | frozen | `domain_id` = account, `category_code` = MCC, `primary_value` = amount_cents, `secondary_value` = geo_hash | `WR-PAYLOAD-FRAUD` |
| 2 | LOB_ORDER | draft (NC-GYM-LOB) | symbol, msg type, price_ticks, quantity | `WR-PAYLOAD-LOB` |
| 3 | ECS_COMMAND | frozen (owned by the murmuration repository) | entity, command, (pos x,y), (vel x,y); the payload carries `target_tick`, `player_id`, `target_entity`, `amount`, `entity_type`, `anim_state`, `pos_z_um` (payload offset 24) and `vel_z_mm_s` (28); payload bytes 32..63 reserved | `WR-PAYLOAD-ECS` |
| 4, 5 | CLEARING_AUTH / _SETTLE | draft (no owning node) | merchant, —, amount_cents, match_key | `WR-PAYLOAD-CLEARING` |

**Layout 3 (`ECS_COMMAND`) `category_code` table (frozen, owned by the murmuration repository):**

| `category_code` | Name | Meaning |
|---|---|---|
| `1` | `SPAWN` | Spawn entity at `(pos_x_um, pos_y_um, pos_z_um)` with velocity `(vel_x_mm_s, vel_y_mm_s, vel_z_mm_s)`, `entity_type`, `anim_state`, and initial health in `amount`. |
| `2` | `SET_VELOCITY` | Set entity velocity `(vel_x_mm_s, vel_y_mm_s, vel_z_mm_s)` (`amount` must be `0`). |
| `3` | `DAMAGE` | Apply `amount` damage to `target_entity`. |
| `4` | `DESPAWN` | Despawn entity (`amount` must be `0`). |
| `5` | `ABILITY` | Trigger ability against `target_entity` (uses no magnitude; `amount` must be `0`). |
| `6` | `SET_ROTATION` | Set entity orientation `rotation_mrad` from `amount` (in milliradians). |

The first-operator command gate rejects (`NC_VERDICT_REJECT`) any `SET_VELOCITY`, `DESPAWN`, or `ABILITY` command with `amount != 0`.

A draft layout's ids are reserved. Its fields freeze when an owning LLD adopts it and passes inspection. Freezing a layout never moves an existing byte. The layouts of this table are the *catalogue layouts*: the copybooks define their payloads.

### 7.1 Application layouts

`layout_id` values `0x80..=0xFF` are reserved for **application layouts**: record layouts a program defines for itself without a copybook change. Values `6..=0x7F` are reserved for future catalogue layouts; no valid record or pipeline uses one until this LLD assigns it (a record carrying one is `UNKNOWN_LAYOUT`).

- **Envelope.** Line 0 keeps every rule of §3–§6: `sequence_id`, `timestamp_ns`, `status_flag`, `layout_id`, `record_crc32`, `record_flags`, `dlq_op_index`, `dlq_reason` and `op_scratch` mean what they mean for every layout, and `domain_id` is the slot index (`< slot_count`). `category_code` (`u16`), `primary_value` (`i64`) and `secondary_value` (`u64`) are the application's, with these widths and signedness.
- **Payload.** The 64 payload bytes are the application's and opaque to the host: no host validation check (§5) interprets them, and the DLQ form and the egress form (§6) change none of them (the egress form recomputes `record_crc32` over them, as for every layout). The application documents its payload layout in its own design; nothing is added to the copybooks, the C header or `fields.txt`.
- **Range constants.** The copybooks name the range as condition names on the fields that carry a layout id: `88 WR-LAYOUT-APPLICATION VALUE 128 THRU 255` on `WR-LAYOUT-ID` (`NCWIRE.cpy`) and `88 OI-LAYOUT-APPLICATION` with the same values on `OI-LAYOUT-ID` (`NCOPABI.cpy`). `nanocrick_abi.h` defines `NC_LAYOUT_APP_FIRST` (`0x80`) and `NC_LAYOUT_APP_LAST` (`0xFF`), and `nc-abi` `layout::APP_FIRST`, `layout::APP_LAST` and `layout::is_application(id)`.
- **A pipeline runs one layout.** A pipeline configured with an application layout accepts data records of that id (§5 step 5) and dead-letters every other data layout, catalogue or application, as §5 orders.

## 8. StateSlot profiles (64 bytes)

In Rust a slot is `StateSlot { bytes: [u8; 64] }`, `#[repr(C, align(64))]` and `Pod`, so the live state table is a slice of cache lines indexed by `domain_id`. A profile struct (`AccountState`, `EntityState`, `AccountWindowedState`, `TubulinDimerState`) is a `#[repr(C)]` `Pod` view of the same 64 bytes, obtained with `bytemuck::cast`. The savepoint header's `profile_id` names the profile that interprets a file's slots.

The profiles of this section (`1` to `4`) are the *catalogue profiles*: the copybooks define their slot bytes. Profile ids `5..=0x7FFF` are reserved for future catalogue profiles, and `0x8000..=0xFFFF` for application profiles (§8.1).

| Id | Profile | `NCCONST.cpy` constant | Owner | `nc-rust --profile` |
|---|---|---|---|---|
| 1 | ACCOUNT | `NC-PROFILE-ACCOUNT` | this library (reference fraud chain) | accepted |
| 2 | ENTITY | `NC-PROFILE-ENTITY` | the murmuration repository | accepted |
| 3 | ACCOUNT_WINDOWED | `NC-PROFILE-ACCOUNT-WINDOWED` | this library | accepted |
| 4 | TUBULIN_DIMER | `NC-PROFILE-TUBULIN-DIMER` | the quantum-bio repository (`NC-GYM-QUGB`) | rejected with exit 64 (`NC-CORE-RT-045`): no built-in operator uses it |

**Profile 1 — ACCOUNT** (frozen; the fraud operators own disjoint bytes):

| Off | Width | Field | Owner |
|---|---|---|---|
| 0 | i64 | `total_spend_cents` | `fraud.spend` |
| 8 | u64 | `tx_count` | `fraud.velocity` |
| 16 | u64 | `last_timestamp_ns` (0 = never seen) | `fraud.geo` |
| 24 | u64 | `last_geo_hash` | `fraud.geo` |
| 32 | u8 | `risk_flags[0]` spend rule, 0/1 sticky | `fraud.spend` |
| 33 | u8 | `risk_flags[1]` velocity rule | `fraud.velocity` |
| 34 | u8 | `risk_flags[2]` geo rule | `fraud.geo` |
| 35..39 | 5×u8 | reserved for catalogue fields of this profile | — |
| 40..63 | 24×u8 | slack | — |

Risk flags are one byte per rule, not bits of one word. Different stage threads can then set them with plain byte stores, never read-modify-writing each other's bits.

**Slack.** Bytes `40..63` of the ACCOUNT profile are its *slack*: no catalogue operator owns them, so they hold zero in every slot until an operator that declares them in its `owned_slot_bytes`, or a tick handler (runtime LLD §4), writes them. Restore treats slack like every other slot byte: it loads it unchanged and never requires it to be zero, and it compares only `slot_count` and `profile_id`, never the operator chain (state LLD §10). A chain that adds an operator claiming slack therefore restores every savepoint of the chain without it, keeps the 64-byte stride and migrates no file, and the added operator reads zero in its bytes until it first writes them. An application profile (§8.1) should reserve slack of its own for operators it may add later.

**Profile 2 — ENTITY** (frozen, owned by the murmuration repository; field bounds and semantics in that repository's `docs/intent/zoo/zoo-design.md` §3.2): twelve 32-bit fields per `NCSTATE.cpy`, with position coordinates in micrometers (`SSE-POS-X-UM` / `pos_x_um` at offset 0, `SSE-POS-Y-UM` / `pos_y_um` at offset 4, `SSE-POS-Z-UM` / `pos_z_um` at offset 40), velocity in mm/s (`SSE-VEL-X-MM-S`, `SSE-VEL-Y-MM-S` at offsets 8, 12, `SSE-VEL-Z-MM-S` at 44), rotation in milliradians (`SSE-ROTATION-MRAD` at offset 16), `SSE-HEALTH` at offset 20, `SSE-ENTITY-TYPE` and `SSE-ANIM-STATE` at 24 and 26, `SSE-STATE-FLAGS` at 28, `SSE-OWNER-PLAYER-ID` at 32, `SSE-LAST-ABILITY-TICK` at 36, and reserved zero bytes 48..63. WGSL has no `u16`, so shaders read bytes 24..27 as one `u32` (`entity_type` low half, `anim_state` high half).

**Profile 4 — TUBULIN_DIMER** (`NC_PROFILE_TUBULIN_DIMER = 4`, a catalogue profile owned by the quantum-bio repository's `NC-GYM-QUGB`; `NCSTATE.cpy` `SS-TUBULIN-DIMER`): integer configuration of one tubulin dimer for the quantum-bio harness. It holds `disorder_seed` (`u64`, 0..7), `frame_index` (`u32`, 8..11; `0…3099` or `0xFFFF_FFFF` for the ordered 1JFF geometry), `site_present[8]` (12..19; each `0` or `1`), `dimer_flags` (20; bit 0 added binding-pocket tryptophan, bits 1–7 zero), and reserved bytes 21..63, which must be zero. No operator chain owns profile-4 bytes; the harness writes them directly into savepoints.

**Profile 3 — ACCOUNT_WINDOWED** (`NC_PROFILE_ACCOUNT_WINDOWED = 3`; layout frozen and selectable with `--profile account_windowed`; the windowed velocity rule that writes its window bytes is deferred `[D]`): keeps Profile 1's cumulative fields at bytes `0..34` and places a rolling velocity ring buffer in the remaining bytes (`NCSTATE.cpy` `SS-ACCOUNT-WINDOWED`):
- bytes `35..36`: `window_head` (`u16`, active bucket index, owned by `fraud.velocity`);
- bytes `37..39`: reserved, zero (`3×u8`);
- bytes `40..63`: `window_buckets[12]` (`12×u16` fixed-capacity rolling time-bucket counters, owned by `fraud.velocity`).

`window_head` sits at an odd offset, so the C header and the Rust binding store it as two little-endian bytes (`uint8_t[2]`, `[u8; 2]`); the Rust binding reads and writes it as a `u16` through `AccountWindowedState::window_head` / `set_window_head`.

### 8.1 Application profiles

`profile_id` values `0x8000..=0xFFFF` are reserved for **application profiles**: slot layouts a program defines for itself. The 64 slot bytes of an application profile are the application's: the library never interprets them, while every rule that does not depend on their meaning still applies, namely the operators' owned-byte masks and their disjointness, the read rule (§9 purity contract), dirty tracking, savepoint hashing, commit and restore (state LLD) and export. The copybooks name the range as `88 SH-PROFILE-APPLICATION VALUE 32768 THRU 65535` on `SH-PROFILE-ID` (`NCSVPT.cpy`) and `88 OI-PROFILE-APPLICATION` with the same values on `OI-PROFILE-ID` (`NCOPABI.cpy`); `nanocrick_abi.h` defines `NC_PROFILE_APP_FIRST` (`0x8000`) and `NC_PROFILE_APP_LAST` (`0xFFFF`), and `nc-abi` `profile::APP_FIRST`, `profile::APP_LAST` and `profile::is_application(id)`.

Application ids are not registered anywhere: a program owns the layout and profile ids it picks, and a savepoint records only its `profile_id` (and `slot_count`), so two programs that pick the same profile id can restore each other's savepoints (Decisions).

## 9. Operator ABI

**Tier 1 (native).** A shared or static library exports:

```c
uint32_t            nc_op_abi_version(void);                  /* must return 1 */
const nc_op_info_t* nc_op_info(void);
uint8_t             nc_op_apply(const nc_op_ctx_t* ctx, nc_wire_record_t* rec, nc_state_slot_t* slot);
uint32_t            nc_op_apply_batch(const nc_op_ctx_t* ctx, nc_wire_record_t* recs,
                                      nc_state_slot_t* const* slots, uint8_t* verdicts, uint32_t n);
```

Several operators in one library use prefixed exports, `nc_op_<name>_*`, where `<name>` is the operator name with `.` replaced by `_` (e.g., `nc_op_fraud_spend_apply_batch`). When loading a Tier-1 operator by name, the host resolves `nc_op_<name>_*` first and falls back to the unprefixed `nc_op_*` symbols.

**`nc_op_info_t` (64 bytes)** declares:
- `abi_version` (must equal `1`, checked alongside `nc_op_abi_version()`), accepted `layout_id`, required `profile_id` (catalogue or application ids alike);
- `owned_slot_bytes`: bit i means the operator may write slot byte i;
- `owned_scratch_bytes`: bit k means it may write `op_scratch[k]`;
- `algebra_flags`: `NC_ALG_ASSOCIATIVE` (`0x01`), `NC_ALG_COMMUTATIVE` (`0x02`), `NC_ALG_STICKY_ONLY` (`0x04`, meaning every byte this operator owns that shares an 8-byte word with another operator's owned byte is a sticky `0→1` flag; it claims nothing about the operator's other fields);
- a NUL-padded name.

**`nc_op_ctx_t` (24 bytes)** carries `epoch_id`, `op_index`, `op_count`, `abi_version`, and 4 reserved zero bytes at offset 20. It carries no tick id or tick timestamp: operators never observe ticks, which only the runtime's `TickHandler` receives (runtime LLD §4).

**Verdicts:**

| Value | Name | Valid from | Host action |
|---|---|---|---|
| 0 | PASS | any | Next operator; after the last one, the record is not emitted. |
| 1 | EMIT | last operator only | Egress (§6). |
| 2 | DROP | any | Stop the chain; not emitted; state writes kept. |
| 3 | REJECT | first operator only (`op_index == 0`) | Must be returned before any write to `slot` or `op_scratch`. Host performs no restore and routes the record to DLQ with `dlq_op_index = 0` and reason `OPERATOR_REJECT` (`11`). |
| other / misplaced | — | — | Tier-1 fatal error: exit 70 (`NC-E-OPERATOR-PROTOCOL`), `stop = "error"`, no DLQ record, no restore, no savepoint commit. (`OPERATOR_TRAP` `12` and `OPERATOR_PROTOCOL` `13` stay in the reason code space, reserved for the Tier-2 Wasm sandbox.) |

**Purity contract.** An operator:
- does not allocate, block, perform I/O, read clocks, use floating point, or keep mutable global state;
- touches only `rec`, `slot` and its own read-only constants;
- writes only the bytes declared in its info;
- reads only slot bytes it owns, plus record bytes;
- returns `REJECT` (`3`) only when `op_index == 0` and strictly before writing any byte of `slot` or `rec.op_scratch`.

The read rule is what makes split topologies deterministic: a byte owned by another operator may already reflect a later record.

**Operator crashes.** A Rust native operator panic is caught with `catch_unwind` (builds use `panic = "unwind"`) and halts the run with exit 70 `NC-E-OPERATOR-TRAP`. A C operator that crashes the process with a signal (for example `SIGSEGV`) cannot be caught: the process dies with that signal, no exit 70 and no JSON line. That case is documented, not tested; the next run restores from the last valid savepoint. Adding the `uint8_t` return type does not bump `abi_version`, because no v1 operator has been released.

**Verdict width.** Every verdict is a `uint8_t` in the C ABI and a `u8` in `nc-core`: the single-record `nc_op_apply` return value, every `verdicts[i]`, and the host's in-ring copy. A value outside `0..3` is a protocol violation; the host never narrows, masks or clamps a verdict.

**Batch contract.** `n` must be `>= 1`. Records are processed strictly in index order. `slots[i]` may equal `slots[j]`; later records observe earlier writes. `verdicts` is in/out: operator `j > 0` skips any record whose incoming `verdicts[i]` is not `PASS` (`0`) and leaves `verdicts[i]` unchanged. `nc_op_apply_batch` writes `verdicts[0..m-1]`, stops immediately at the first `REJECT` or protocol failure (`verdict > 3` or misplaced `EMIT`/`REJECT`), and returns `uint32_t m` (`1..n`), where `m` **includes** the failing record at `verdicts[m - 1]`. Because `m == n` does not imply success on record `n - 1`, the host always checks `verdicts[m - 1]`, handles `REJECT` (at `op_index == 0`) or halts on protocol failure (exit 70), and resumes the batch at `recs + m`. The host compares the verdict of every skipped record with its incoming value after each call and treats a change as a `bad_verdict` protocol violation (`NC-CORE-ABI-054`).

**Tier 2 (wasm, deferred).** A guest exports `nc_op_info` and `nc_op_apply` over linear memory: the record at offset 0, the slot at offset 128. Because the guest executes on a copy in isolated linear memory, a trap or protocol violation discards the guest's linear-memory writes and DLQs the record as `OPERATOR_TRAP` (`12`) or `OPERATOR_PROTOCOL` (`13`).

**Operator ABI v2 (record-emitting operators, deferred `[D]` for `NC-GYM-LOB`).** Extends the operator invocation with a caller-supplied bounded output buffer (`nc_wire_record_t* out_recs`, `uint32_t out_cap`, returning the number of emitted records `0..out_cap`) and an optional `nc_audio_event_t` SPSC ring sink so a single input command, order, or `TICK` can emit zero, one, or multiple transformed output records without heap allocation.

## 10. Bindings

| Binding | Representation | Required checks |
|---|---|---|
| C (`nanocrick_abi.h`) | Structs with `_Static_assert` on size and `offsetof` | Compiles warning-free under `-Wpadded`. |
| Rust (`nc-abi`, `no_std`) | `WireRecord`, `StateSlot` and `SavepointHeader` as `#[repr(C, align(64))]` structs deriving `bytemuck::{Pod, Zeroable}`; the other records and the profile structs `#[repr(C)]` `Pod` structs, profile structs cast from `StateSlot`; the application range constants and payload accessors below | `const` asserts on `size_of` and `offset_of!` for every field. |

The C header is the reference a reader of the formats in any other language starts from; nanocrick ships no binding for another language.

**Payload accessors (Rust).** An application reads and writes its own payload fields through `WireRecord` methods in `nc-abi`: `payload_u8`, `payload_i8`, `payload_u16`, `payload_i16`, `payload_u32`, `payload_i32`, `payload_u64` and `payload_i64` return the little-endian integer at a payload offset (`0..=63`, any alignment), and `set_payload_u8` … `set_payload_i64` write one; `payload_view::<T>()` copies the 64 payload bytes into any `bytemuck::Pod` type of exactly 64 bytes (a compile-time check; the copy is unaligned, so `T` may have any alignment), and `set_payload_view(&T)` copies one back. A field whose end (`offset + width`, computed without overflow) lies past payload byte 63 panics. The setters are for building records: an operator writes only its owned `op_scratch` bytes (§6), which `--verify-ownership` checks (runtime LLD §3). The catalogue constants modules (`layout`, `profile`) name only catalogue ids; `is_application` is the test for an application id.

**Layout conformance check (`conformance/layout/`).**
1. Build a C11 program printing `offsetof` and `sizeof` for every named field of `fields.txt`.
2. Emit the same listing from `nc-abi`'s own table of field offsets and sizes.
3. Where GnuCOBOL (`cobc`) is installed, build a GnuCOBOL program printing the same listing via `ADDRESS OF` arithmetic, compiled once with `-fixed` and once with `-free`. Without `cobc`, both GnuCOBOL listings are reported unavailable, never identical.
4. Diff every listing produced against the C11 listing.

## 11. Known-answer vectors

| Vector | Value |
|---|---|
| Fraud record: seq 1, ts 1,700,000,000,000,000,000, domain 42, MCC 5411, status 1, layout 1, amount 12,345, geo `0xDEADBEEF`, CRC_PRESENT; payload merchant 777, terminal 9, currency 840, entry_mode 5, card_present 1 | `record_crc32 = 0x3c86bce7` |
| Same record, hex | `010000000000000000002a36fe9c97172a000000231501013930000000000000` `efbeadde00000000e7bc863c0100000000000000000000000000000000000000` `0903000000000000090000004803050100000000000000000000000000000000` `0000000000000000000000000000000000000000000000000000000000000000` |

Savepoint vectors live in the state LLD.

## 12. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Canonical layout source | COBOL copybooks; C header mirrors them | C header canonical; IDL (FlatBuffers, Cap'n Proto) | Copybooks state fixed-width record semantics directly, compile under GnuCOBOL, and the conformance diff keeps the header honest. IDLs add a toolchain without adding guarantees. |
| Binary usage | `BINARY-*` native (LE on x86) | `COMP` / `COMP-3` / `DISPLAY` | Standard `COMP` is big-endian with decimal truncation; packed decimal costs cycles per field. |
| Discriminators | `status_flag` (control) + `layout_id` (data) | Status values encoding both | Control routing must not depend on payload schemas; `layout_id` acts as the `REDEFINES` selector. |
| Byte 23 | `layout_id` | Padding | A free byte becomes the schema selector at zero cost. |
| Record integrity | Optional CRC-32/ISO-HDLC | CRC-32C; xxHash; none | In zlib and in the standard library of most languages, so any reader of the format can verify a record; optional so benchmarks can measure its cost. |
| CRC on `nc-core`'s hot path | Host validation and the egress form compute `record_crc32` with `crc32fast` over a copy of the record with bytes 40..43 cleared: PCLMULQDQ folding where the CPU has it (detected at run time through `std`), its table code elsewhere; `nc-abi`'s function stays the portable definition | `nc-abi`'s slicing-by-8 everywhere; hand-written PCLMULQDQ folding in `nc-core` | On the reference CPU this is about 16 ns per record against about 38 ns, on a path that runs for every ingress record and every emitted one. `crc32fast` is a small, widely used crate whose PCLMULQDQ code is tested against its table code; writing that folding again would duplicate it with `unsafe` intrinsics. A unit test holds the two computations equal. |
| CRC implementation in `nc-abi` | Slicing-by-8: eight compile-time 256-entry tables (8 KiB) fold eight bytes per step, and `record_crc32` folds the record as sixteen 8-byte words with bytes 40..43 cleared | One table lookup per byte; the `crc32fast` crate; PCLMULQDQ folding | Host validation computes the CRC of every ingress record and the egress form recomputes it, so it sits on the hot path; a byte at a time costs about 2 ns per byte on the reference CPU, eight at a time about 0.3 ns, with the same result. `crc32fast` detects PCLMULQDQ only with `std`, which `nc-abi` (`no_std`) does not use, and hand-written PCLMULQDQ folding needs `unsafe` intrinsics and CPU detection for a further saving of tens of nanoseconds per record. |
| Risk flags | One byte per rule | Bitmask in one u64 | Byte stores from different stage threads never conflict. |
| Validation strictness | Reject non-zero reserved bytes | Zero them silently | A silent fix-up hides producer bugs, and two implementations of the ABI could then disagree on output bytes. |
| Operator record writes (v1) | Owned `op_scratch` only | Arbitrary record mutation | Keeps egress a pure function of input and state. Transforming and record-emitting operators (LOB execution reports, ECS events) are a v2 extension with an output buffer. |
| Byte order | Little-endian only, compile-time `#error` otherwise | Endian-neutral accessors | Every target platform (x86-64, aarch64, wasm32, the GPU) is little-endian. |
| Tick fields in `NC-OP-CTX` | Not carried: `NC-OP-CTX` stays 24 bytes with 4 reserved bytes at offset 20 | Growing `NC-OP-CTX` to 40 bytes with `tick_id` and `tick_timestamp_ns`; a separate tick-context struct passed to operators | No operator in the design consumes tick fields, and the runtime's tick handler already receives both. A copybook change would cascade through the C header, the Rust binding and the layout conformance check. |
| How an application brings its own records and state | Reserved id ranges with opaque payload and slot bytes (§7.1, §8.1); the envelope and every host rule stay the library's | A copybook (or `fields.txt` row) per application; a schema registry or self-describing payloads; one generic "opaque" layout id shared by all applications | Editing the canonical copybooks per application would put every application's bytes under the library's conformance check and release cycle. A registry or self-describing payload brings schema parsing toward the hot path (HLD non-goals). A single shared id could not tell two applications' records apart, so a pipeline could not dead-letter a foreign one. |
| Size and place of the ranges | The upper half of each id space: layouts `0x80..=0xFF`, profiles `0x8000..=0xFFFF`; the rest of the lower half reserved for future catalogue ids | A small fixed block (for example layouts `0xF0..=0xFF`); application ids from `6` upward | Half of each space is far more ids than one deployment runs, a single high bit tells catalogue from application, and the lower half keeps room for catalogue growth. No current fixture or test uses a layout id at or above `0x80` or a profile id at or above `0x8000` for another purpose, so every existing digest is unchanged. |
| Where the copybooks name the ranges | Condition names (`88 … VALUE … THRU …`) on the fields that carry the ids | Level-78 constants in `NCCONST.cpy` | The catalogue layout ids are already condition names on `WR-LAYOUT-ID`, and a range is what an `88` expresses. Level-78 constants would add entries that the C header and the Rust binding mirror constant by constant, for a range an `88` already states. |
| Registration of application ids | None: a program owns the ids it picks; restore compares only `profile_id` and `slot_count` | A registry of ids; recording `layout_id` or an application tag in the savepoint header | A registry is a service outside a deterministic library. A header field changes the canonical header and every export. Accepted risk: two programs on the same profile id, or one program that redefines a profile's bytes, can restore a savepoint whose bytes they read differently; a program that changes its slot layout picks a new profile id. |
| A foreign application layout in a pipeline | `UNKNOWN_LAYOUT` (6): an application id is known only to the pipeline configured with it | `LAYOUT_MISMATCH` (7) for every id in the application range | The host has no registry of application layouts, so it cannot tell another application's id from a corrupt byte. Keeping "known" to the catalogue plus the configured id leaves the reason of every record in a catalogue pipeline exactly as it was. |
| Slot reserved bytes | Slack (ACCOUNT `40..63`) is state: never zero-checked, restored unchanged, claimable by an added operator | Requiring reserved slot bytes to be zero at restore; growing the slot when an operator needs bytes | A zero check would fail every restore after an operator that wrote those bytes left the chain, and would tie a savepoint to one chain. Growing the slot changes the 64-byte stride and every file. Claiming slack changes neither. |
| Draft layouts without an owner (4, 5) | Ids and payload groups stay reserved as drafts | Freeing the ids for reuse | A freed id could later name a different payload than a file or fixture written today; reserving costs nothing. |
