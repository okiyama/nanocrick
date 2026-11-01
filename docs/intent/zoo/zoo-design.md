---
parent: high-level-design
prefix: NC-ZOO
---

# zoo — Murmuration: an Authoritative Integer Simulation Presented by shallot

## 1. Context and Design Philosophy

`zoo/` shows that the primitives behind fraud scoring in `libraries/` can drive an interactive, authoritative game simulation. The exhibit is a murmuration: thousands of flocking entities (boids), a few predators that scatter them and beacons that draw them in, rendered by the shallot WebGPU engine in a browser. Every mechanism makes one `libraries/` property visible:

| Mechanism | `libraries/` property made visible |
|---|---|
| Flocking computed in wrapping `i32`/`i64` arithmetic with truncating division | Integer determinism (`NC-LIB` cross-cutting rule 4) |
| Entity state held in a `StateTable` of profile 2 `ENTITY` slots, uploaded verbatim to the GPU | Fixed-width, cache-line-aligned canonical layout |
| Commands arriving as layout 3 `ECS_COMMAND` `WireRecord`s through `nc-core` host validation | Ordered validation, poison isolation, DLQ reason codes |
| A 64-tick rollback ring and a time scrub | Bounded pre-allocated memory, byte-identical replay |
| Canonical savepoint images at CHECKPOINT barriers (§7), a live Merkle `state_root` on the HUD, export and import | Domain-separated Merkle integrity, canonical savepoints |
| The same Rust crate built for `wasm32` (browser) and `x86_64` (CLI), compared by digest | Cross-target determinism of one implementation |

Three principles govern the design:

1. **The simulation is authoritative and integer-only.** Every mutation of entity state uses two's-complement integer arithmetic at the declared width, with division truncating toward zero. Floating point appears only on the presentation side (vertex and fragment shaders, audio synthesis), and nothing computed there is written back.
2. **Entity state is `libraries/` state.** Entities live in an `nc-core` `StateTable` under profile 2 `ENTITY`. The tick, the rollback ring, the savepoint image and the GPU upload all treat it as raw canonical slot bytes.
3. **The hot loop never allocates and never blocks.** The table, rollback ring, input log, DLQ ring and audio ring are sized at construction; ingesting commands, ticking, rolling back, replaying and draining audio allocate nothing. Only a barrier commit allocates, while it builds its savepoint image. A tick is a pure function of the ingress prefix and runs entirely inside the Rust module.

`zoo/` has two parts. `zoo/sim/` is the Rust crate `nc-zoo`: the simulation, its ingress contract, its persistence, a native CLI and a `wasm32` build. `zoo/murmuration/` is the shallot application: it hosts the `wasm32` module, turns player input into commands, uploads slot bytes, plays audio events and shows the HUD. `zoo/sim/` depends only on `libraries/` (`nc-abi`, `nc-core`, `nc-datagen`); headless verification of the exhibit uses shallot's Dawn-backed test entry (`openGpuApp`), which accepts a software adapter; `zoo/murmuration/` depends on `zoo/sim/` and on the shallot engine (`shallot/`, a vendored git submodule). Shallot never encodes a record and never performs state arithmetic.

This design is the owning LLD of the `NC-LIB-ABI` draft layouts it uses: layout 3 `ECS_COMMAND`, profile 2 `ENTITY` and `NC-AUDIO-EVENT` are frozen with exactly the fields and offsets `NCWIRE.cpy`, `NCSTATE.cpy` and `NCAUDIO.cpy` define.

## 2. Components and Data Flow

```
 zoo/murmuration/  (shallot application, TypeScript, browser)        zoo/sim/  (nc-zoo, Rust, wasm32 module)
 ┌──────────────────────────────────────────────────────┐          ┌──────────────────────────────────────────┐
 │ keys + pointer ──▶ nz_encode_*  ──▶ ingress log (JS) │─record──▶│ host validation (nc-core::validate)      │
 │ every 3rd 60 Hz fixed tick ──▶ TICK / CHECKPOINT     │          │ command gate ──▶ input log ──▶ apply     │
 │ queue.writeBuffer(slot bytes) ──▶ slot buffer        │◀─bytes───│ live StateTable (profile 2 ENTITY)       │
 │ vertex function reads ABI word offsets, interpolates │          │ rollback ring (64 × table)               │
 │ audio ring drain ──▶ registerClip / play             │◀─events──│ audio ring (1,024 × 32 B)                │
 │ HUD: tick, state_root, epoch, alive, DLQ, window     │◀─getters─│ DLQ ring (256 × 128 B), DLQ digest       │
 │ export / import savepoint image, ingress log, drill  │◀─image───│ committed image (canonical savepoint)    │
 └──────────────────────────────────────────────────────┘          └──────────────────────────────────────────┘
                                                                     the same crate built natively: nc-zoo CLI
                                                                     FileSource ─▶ sim ─▶ dlq.bin, A/B Store (B.a/B.b)
```

| Component | Owns | Never |
|---|---|---|
| `nc-zoo` simulation (`zoo/sim/src/sim.rs`) | the `StateTable`, tick clock, input log, rollback ring, DLQ ring and digest, audio ring, committed image, counters | allocates after construction; reads a float |
| `nc-zoo` ingress encoder (`zoo/sim/src/encode.rs`) | building layout 3 and control records with CRC from plain integers | depends on the simulation state |
| `nc-zoo` CLI (`zoo/sim/src/main.rs`) | file ingress, `out.bin` (always empty), `dlq.bin`, the A/B `Store`, restore and the run report | differs from the module in any simulation step |
| `nc-zoo` wasm ABI (`zoo/sim/src/wasm.rs`) | `extern "C"` exports over module instances | performs simulation logic of its own |
| shallot plugin (`zoo/murmuration/src/`) | input, the ingress log, uploads, rendering, HUD, audio playback, files | writes a slot byte; encodes a record |

## 3. Simulation Tick

### 3.1 Clock and units

The authoritative tick is fixed at 20 Hz: `TICK_MS = 50`, `TICK_NS = 50,000,000`. Positions are micrometers (`i32`), velocities millimeters per second (`i32`), so one tick moves an entity by exactly `vel_mm_s × TICK_MS` micrometers: the integration is an integer product with no division. Tick `t` covers simulation time `[t × TICK_NS, (t + 1) × TICK_NS)`. The world is the axis-aligned square `[−W, W]²` with `W = 2^24 µm` (16.777 m), so every position converts exactly to `f32` on the GPU. Every stored velocity component lies within `[−VEL_LIMIT, VEL_LIMIT]` with `VEL_LIMIT = 7,200 mm/s` (`2 × VP_MAX`); the gate (§4.3) and the restore check (§7.2) enforce it on every path that writes a velocity from outside the rules, and the rules themselves never exceed it.

`current_tick` is the tick in progress: commands target it, and the `TICK` record for it ends it. Presentation runs at display rate (shallot's 60 Hz fixed tick) and interpolates between the two most recent uploaded tables.

### 3.2 Entity fields and types

Profile 2 `ENTITY` (`NCSTATE.cpy` `SS-ENTITY`, `nc_abi::EntityState`):

| Offset | Field | Type | Use |
|---|---|---|---|
| 0, 4 | `pos_x_um`, `pos_y_um` | `i32` | position, micrometers, within `[−W, W]` |
| 8, 12 | `vel_x_mm_s`, `vel_y_mm_s` | `i32` | velocity, mm/s, within `[−VEL_LIMIT, VEL_LIMIT]` |
| 16 | `rotation_mrad` | `i32` | facing, milliradians, `iatan2(vel_y, vel_x)` |
| 20 | `health` | `i32` | `> 0` while `ALIVE`; reaching `≤ 0` despawns |
| 24, 26 | `entity_type`, `anim_state` | `u16`, `u16` | `0 BOID`, `1 PREDATOR`, `2 BEACON`; `anim_state` is chosen by the spawner and read only by the renderer |
| 28 | `state_flags` | `u32` | bit 0 `ALIVE`, bit 1 `SHIELDED` (reserved, always 0), bit 2 `HIT_FLASH`; bits 3..31 always 0 |
| 32 | `owner_player_id` | `u32` | the player allowed to command the entity |
| 36 | `last_ability_tick` | `u32` | the tick of the last `ABILITY` on this entity; `0` when none since its `SPAWN` |
| 40..63 | reserved | | always zero |

Slot `k` is entity `k`; `slot_count` (the entity capacity, `1 ..= 65,536`) is fixed at construction, default `8,192` (`chunk_count = 8`, a 512 KiB table, a 32 MiB ring). A dead entity keeps its slot with `ALIVE = 0` and its last field values, which still satisfy the field bounds above; `SPAWN` into a dead slot overwrites every field.

### 3.3 Tick procedure

`tick(t)` is the procedure that turns the table of tick `t` after its commands into the table at the start of tick `t + 1`. It is run live when the `TICK` record with `sequence_id = current_tick` is accepted (then `t = current_tick`), and again during replay (§5) with `t` taken from the replay cursor. Its steps:

1. Clear `HIT_FLASH` on every alive entity (a dead entity keeps its last flags).
2. Rebuild the uniform grid: for every alive `BOID`, cell `(cx, cy) = ((pos_x + W) >> 20, (pos_y + W) >> 20)` clamped to `0..31`; a counting sort by cell index `cy × 32 + cx` lists the boids of each cell in ascending slot order. Rebuild the alive `PREDATOR` and `BEACON` slot lists in ascending slot order. The grid and lists are scratch for this procedure only; nothing else reads them.
3. Steer and integrate every alive entity in ascending slot order (§3.4), reading positions and velocities from a copy of the table taken after step 1, so the order of updates cannot influence the result.
4. Resolve catches on the integrated positions: for every alive `BOID` in ascending slot order, for every alive `PREDATOR` in ascending slot order, if `|p_boid − p_predator|² < R_CATCH²` then `health −= 1` and set `HIT_FLASH`; a boid whose `health ≤ 0` after all predators are considered is despawned (`ALIVE` cleared) and, in a live tick, emits audio patch `1 POP` at its position.
5. Copy the table into rollback ring slot `(t + 1) mod 64` (§5). In a live tick, `current_tick` becomes `t + 1`; a replayed tick leaves `current_tick` unchanged.

### 3.4 Murmuration rules

All quantities below are `i64` intermediates over `i32` fields; `/` is truncating division toward zero; `×` is wrapping multiplication (no intermediate exceeds `2^62` for positions within `[−W, W]` and velocities within `VEL_LIMIT`). `isqrt`, `iatan2` and `wander` are defined in §3.5. A radius test written `d² < R²` is strict; a neighbour test `d² ≤ CELL²` is inclusive. Grid cells outside `0..31` on either axis are skipped.

| Constant | Value | Meaning |
|---|---|---|
| `CELL` | `2^20 µm` | grid cell and neighbour radius |
| `R_SEP` | `2^18 µm` | separation radius |
| `R_FLEE` | `3 × 2^20 µm` | predator avoidance radius |
| `R_HUNT` | `6 × 2^20 µm` | predator perception radius |
| `R_CATCH` | `2^17 µm` | catch radius |
| `R_BEACON` | `8 × 2^20 µm` | beacon attraction radius |
| `R_PULSE` | `4 × 2^20 µm` | `ABILITY` pulse radius |
| `MARGIN` | `2^21 µm` | wall-avoidance margin |
| `V_MIN`, `V_MAX` | `800`, `3,000 mm/s` | boid speed clamps |
| `VP_MIN`, `VP_MAX` | `1,200`, `3,600 mm/s` | predator speed clamps |
| `VEL_LIMIT` | `7,200 mm/s` | bound on every stored velocity component |
| `DV_MAX` | `600 mm/s` | per-component steering clamp per tick |
| `K_COH`, `K_SEP`, `K_FLEE`, `K_HUNT`, `K_BEACON`, `K_WALL`, `K_PULSE` | `6`, `256`, `64`, `24`, `2`, `32`, `96` | gains, applied as `× K / 65536` |
| `K_ALI` | `128` | alignment gain, applied as `× K_ALI / 1024` |
| `WANDER` | `150 mm/s` | wander amplitude |
| `ABILITY_COOLDOWN` | `20` ticks | between `ABILITY` commands on one entity |

**Boid** `i` at `p` with velocity `v`. Its neighbours are the alive boids `j ≠ i` in the 3 × 3 cells around `i`'s cell with `d² = |p_j − p|² ≤ CELL²`, visited cell by cell in cell-index order and in ascending slot order within a cell; `n` counts them, `Σp` and `Σv` sum their positions and velocities.

- `dv_coh = (Σp / n − p) × K_COH / 65536` when `n > 0`, else `0`.
- `dv_ali = (Σv / n − v) × K_ALI / 1024` when `n > 0`, else `0`.
- `dv_sep = sep × K_SEP / 65536`, where `sep = Σ_{j: d² < R_SEP²} ((p − p_j) × (R_SEP − d)) / d` with `d = isqrt(d²)`, and a coincident neighbour (`d = 0`) contributes `(R_SEP, 0)`.
- `dv_flee = flee × K_FLEE / 65536`, where `flee = Σ_{predators q: d² < R_FLEE²} ((p − q) × (R_FLEE − d)) / R_FLEE` over the predator list, `d = isqrt(d²)`.
- `dv_beacon = Σ_{beacons b: d² < R_BEACON²} (b − p) × K_BEACON / 65536` over the beacon list.
- `dv_wall`, per axis `a`: `+(E − p_a) × K_WALL / 65536` if `p_a > E`, `+(−E − p_a) × K_WALL / 65536` if `p_a < −E`, with `E = W − MARGIN`; else `0`.
- `dv_wander = wander(t, i)`.
- `dv = clamp(dv_coh + dv_ali + dv_sep + dv_flee + dv_beacon + dv_wall + dv_wander, −DV_MAX, DV_MAX)` per component, then `v' = v + dv`, then the speed clamp: with `s² = v'_x² + v'_y²`, if `s² > V_MAX²` then `v' = v' × V_MAX / isqrt(s²)` per component; else if `s² = 0` then `v' = (V_MIN, 0)`; else if `s² < V_MIN²` then `v' = v' × V_MIN / isqrt(s²)`. The result has `|v'_a| ≤ V_MAX + 1`. Predators use `VP_MIN` in place of `V_MIN` throughout, including the zero-speed fallback `(VP_MIN, 0)`.
- Integrate per axis: `p' = p + v' × TICK_MS`; if `p' > W` then `p' = W, v'_a = −|v'_a|`; if `p' < −W` then `p' = −W, v'_a = |v'_a|`.
- `rotation_mrad = iatan2(v'_y, v'_x)`.

**Predator** `q`: its prey are the alive boids within `R_HUNT` (`d² < R_HUNT²`, in the 13 × 13 cells around its cell, same visiting order), `n` and `Σp` as above; `dv_hunt = (Σp / n − q) × K_HUNT / 65536` when `n > 0`; `dv = clamp(dv_hunt + dv_wall + dv_wander, −DV_MAX, DV_MAX)` per component; the speed clamp uses `VP_MIN`, `VP_MAX`; integration, walls and rotation as for boids.

**Beacon**: velocity is forced to `(0, 0)`; position and rotation do not change.

### 3.5 Integer helpers

- `isqrt(n)` for `n ≥ 0` is `floor(√n)`: `isqrt(0) = 0`; otherwise integer Newton iteration from `1 << ((bit_length(n) + 1) / 2)` until the iterate stops decreasing.
- `iatan2(y, x)` in milliradians, range `[−3142, 3142]`: if `x = y = 0` return `0`; `ax = |x|`, `ay = |y|`; `t = (min(ax, ay) × 1024) / max(ax, ay)`; `a = (t × 785) / 1024 + (273 × t × (1024 − t)) / 1,048,576`; if `ay > ax` then `a = 1571 − a`; if `x < 0` then `a = 3142 − a`; if `y < 0` then `a = −a`.
- `wander(t, i)`: `h = splitmix64_once((t << 32) ^ i)` (`nc_datagen::splitmix64_once`: one SplitMix64 step from state `(t << 32) ^ i`); `w_x = (h & 0xFFFF) mod (2 × WANDER + 1) − WANDER`, `w_y = ((h >> 16) & 0xFFFF) mod (2 × WANDER + 1) − WANDER`, both as `i64`.

### 3.6 Determinism rules

- No floating-point value is read or written by `nc-zoo`.
- Iteration over entities is always in ascending slot order; grid cells are visited in ascending cell index; no hash map or other order-unstable container is used.
- `tick(t)` reads positions and velocities from a copy of the table taken after step 1, so the result does not depend on the update order within step 3.
- Arithmetic is `i64` with wrapping semantics and truncating division; results are stored to `i32` fields after the clamps above, which keep them in range. Tick arithmetic is `u64` with saturating subtraction wherever a lower bound is formed (`current_tick − 63` is `0` for ticks below 63).
- The same source compiles for `x86_64` and `wasm32-unknown-unknown` without `cfg`-dependent simulation code; §9 verifies the two builds by digest.

## 4. Ingress Contract

### 4.1 Record kinds

The simulation consumes a stream of 128-byte `WireRecord`s in ingress order, exactly as an `nc-rust` pipeline would (`NC-LIB-ABI` §3–§5). `ingress_index` is the 0-based position of the record being processed in that stream; between records it reads as the number of records consumed so far.

| Record | `status_flag` | Fields |
|---|---|---|
| Command | `0x01 NORMAL` | `layout_id = 3`; `domain_id` = subject entity; `category_code` = command kind (`1..6`, `NCWIRE.cpy` `WRE-CMD-*`); `primary_value` = `(pos_x_um, pos_y_um)` pair; `secondary_value` = `(vel_x_mm_s, vel_y_mm_s)` pair; payload `EcsCommandPayload { target_tick, player_id, target_entity, amount, entity_type, anim_state }` with reserved payload bytes `24..63` zero |
| `TICK` | `0xFC` | `sequence_id` = the tick it ends; zero-list fields zero |
| `CHECKPOINT` | `0xFF` | `sequence_id` = epoch; zero-list fields zero |
| `END_OF_STREAM` | `0xFE` | stops a native run; the browser never sends it; `sequence_id` and `timestamp_ns` are unconstrained (the generator writes `0`) |

### 4.2 Timestamps are simulation time

`timestamp_ns` of every zoo record is simulation time, never wall-clock time: a command's `timestamp_ns` is `target_tick × TICK_NS`; a `TICK`'s is `sequence_id × TICK_NS`; a `CHECKPOINT`'s is `current_tick × TICK_NS`, the start of the tick during which the barrier falls. The barrier's `timestamp_ns` becomes `barrier_timestamp_ns` in the savepoint header, which is how a restored simulation recovers its clock (§7).

### 4.3 Host validation and the two gates

Every record first passes `nc-core` host validation (`validate::validate` with `layout_id = 3`, the table's `slot_count` and the last committed epoch), which dead-letters it with reasons `1..10` exactly as any runtime would. A record that passes then meets one of two zoo gates; a gate failure dead-letters the record in the DLQ form of `NC-LIB-ABI` §6 before any slot byte, clock or log entry changes.

**Clock gate (control records).** The zoo host extends the control-record checks of `NC-LIB-ABI` §4 with clock consistency: a `TICK` requires `sequence_id = current_tick` and `timestamp_ns = sequence_id × TICK_NS`; a `CHECKPOINT` requires `timestamp_ns = current_tick × TICK_NS`. A failure is dead-lettered with reason `10 MALFORMED_CONTROL` and `dlq_op_index = 0xFF` (host), the reason the ABI assigns to a control record whose fields the host cannot accept.

**Command gate (data records).** The zoo's equivalent of the first operator of a chain: a failure is dead-lettered with reason `11 OPERATOR_REJECT` and `dlq_op_index = 0` (`NC-LIB-ABI` §5 step 6 names this use). The gate checks:

- **Window.** `max(current_tick − 63, last_barrier_tick) ≤ target_tick ≤ current_tick` (saturating) and `timestamp_ns = target_tick × TICK_NS`. `last_barrier_tick` is the tick during which the last `CHECKPOINT` committed (`0` after a fresh start). With a barrier every 40 ticks the window therefore spans between 0 and 39 ticks into the past.
- **Shape.** `category_code ∈ 1..6`; `target_entity < slot_count`; payload bytes `24..63` zero; the pairs, `amount`, `entity_type` and `anim_state` zero where the command does not use them (table in §4.4); for `SPAWN`: `entity_type ∈ {0, 1, 2}`, `amount > 0`, position within `[−W, W]²`; for `SPAWN` and `SET_VELOCITY`: both velocity components within `[−VEL_LIMIT, VEL_LIMIT]`; for `DAMAGE`: `amount > 0`; for `SET_ROTATION`: `−3142 ≤ amount ≤ 3142`.
- **Subject and target.** `SPAWN` requires slot `domain_id` not `ALIVE` and `target_entity = domain_id`. Every other command requires `domain_id` `ALIVE` with `owner_player_id = player_id`; `SET_VELOCITY`, `DESPAWN` and `SET_ROTATION` require `target_entity = domain_id`; `DAMAGE` and `ABILITY` require `target_entity` `ALIVE`; `ABILITY` requires `last_ability_tick(domain_id) = 0` or `target_tick ≥ last_ability_tick(domain_id) + ABILITY_COOLDOWN`.
- **Bucket capacity.** The input-log bucket of `target_tick` holds fewer than `MAX_COMMANDS_PER_TICK` records (§5).

Gate conditions that read the table are evaluated against the live table at ingest, so a gate decision is a deterministic function of the ingress prefix.

### 4.4 Command semantics

A command that passes the gate is **logged** in the input-log bucket of its `target_tick` in ingress order (§5) and **applied**: immediately when `target_tick = current_tick`, or through rollback and replay when `target_tick < current_tick`. Application is a total function of the slot bytes so that replay never fails: a command whose subject or target is not `ALIVE` at application time does nothing, except `SPAWN`, which always writes its slot (a late `SPAWN` may therefore overwrite an entity that the rewritten history had alive; the gate accepted it against the live table). Audio is emitted only by the immediate application of a command with `target_tick = current_tick`; a late command and every replay emit none. Replayed applications are subject only to the `ALIVE` conditions above and re-evaluate no gate check (gate checks are evaluated once, against the live table at ingest, whatever the `target_tick`).

| Kind | Fields that must be zero | Application | Audio |
|---|---|---|---|
| `1 SPAWN` | — | `pos ← primary pair`, `vel ← secondary pair`, `rotation ← iatan2(vel)`, `health ← amount`, `entity_type`, `anim_state` from the payload, `state_flags ← ALIVE`, `owner_player_id ← player_id`, `last_ability_tick ← 0`, reserved bytes zero | `4 ROAR` for a predator, `5 CHIME` for a beacon, none for a boid |
| `2 SET_VELOCITY` | primary pair, `amount`, `entity_type`, `anim_state` | `vel ← secondary pair` | — |
| `3 DAMAGE` | both pairs, `entity_type`, `anim_state` | `health(target) −= amount` (wrapping); set `HIT_FLASH(target)`; if `health ≤ 0` clear `ALIVE(target)` | `1 POP` at the target when it dies |
| `4 DESPAWN` | both pairs, `amount`, `entity_type`, `anim_state` | clear `ALIVE` | `3 BLIP` |
| `5 ABILITY` | both pairs, `amount`, `entity_type`, `anim_state` | for every alive boid `b` with `|p_b − p_target|² < R_PULSE²`, scanning the whole live table in ascending slot order: `vel_b += (p_b − p_target) × K_PULSE / 65536`, each component then clamped to `[−VEL_LIMIT, VEL_LIMIT]`; `last_ability_tick(domain_id) ← target_tick` | `2 WHOOSH` at the target |
| `6 SET_ROTATION` | both pairs, `entity_type`, `anim_state` | `rotation_mrad ← amount` | — |

A `HIT_FLASH` set by `DAMAGE` is cleared by step 1 of the next `tick`, before the next upload, so the renderer shows flashes from catches (set in step 4) and not from commands.

### 4.5 DLQ and egress

The zoo emits no egress records; `egress_record_offset` in every savepoint header is `0`, and the native CLI's `--out` file stays empty. Dead-lettered records take the DLQ form of `NC-LIB-ABI` §6 (`forms::dlq_record`). The native CLI writes every DLQ record to `dlq.bin` in ingress order. The module keeps the most recent 256 DLQ records in a ring (read in oldest-to-newest order through `nz_dlq_copy`), `dlq_count`, the reason of the last one, and `dlq_digest`, the SHA-256 of the concatenation of the DLQ-form records dead-lettered since construction or the last restore (for an uninterrupted run, the SHA-256 of the native `dlq.bin`). The DLQ is the only output stream, so `dlq_record_offset = dlq_count` at a barrier.

## 5. Input Log and Rollback Ring

The **input log** is 64 buckets indexed by `target_tick mod 64`, each holding at most `MAX_COMMANDS_PER_TICK = 256` accepted commands in ingress order. Bucket `t mod 64` is cleared only when a live `TICK` raises `current_tick` to `t + 64`; replay never clears a bucket. The buckets therefore always cover ticks `current_tick − 63 … current_tick`.

The **rollback ring** is 64 whole-table snapshots in one pre-allocated buffer of `64 × slot_count × 64` bytes. Slot `t mod 64` holds the table from which bucket `t`'s commands replay: it is written by `tick(t − 1)` step 5, at construction for tick `0`, and at restore for the restored tick (after a restore it holds the barrier's table, which already includes the commands applied before the barrier).

A command for `t_late < current_tick` within the window of §4.3:

1. is inserted into bucket `t_late` in ingress order;
2. the live table is overwritten by ring slot `t_late mod 64`;
3. a replay cursor `u` runs from `t_late` to `current_tick − 1`: for each `u`, apply bucket `u` in order, then run `tick(u)` (which rewrites ring slot `(u + 1) mod 64` and leaves `current_tick` unchanged);
4. bucket `current_tick` is re-applied to the live table.

No audio is emitted in steps 3 and 4. A barrier modifies neither the ring nor the log. Because every step is an integer function of the snapshot and the logged commands, a late command yields the same table as if it had arrived in time (for commands of one tick, in their relative arrival order), and the window's lower bound at `last_barrier_tick` means a restored run (whose ring starts at the barrier) accepts and rejects exactly the same commands as an uninterrupted one. A 63-tick replay of 8,192 boids is the worst-case stall and is accepted for the exhibit.

## 6. Audio Events

Audio-worthy events produce one 32-byte `NC-AUDIO-EVENT` (`NCAUDIO.cpy`, `nc_abi::AudioEvent`): `tick_id` = the tick producing it (`t` for `tick(t)`, `current_tick` for a command applied at ingest), `pos_x_mm`, `pos_y_mm` = the source position in millimeters (`pos_um / 1000`), `sound_patch_id` and source entity: `1 POP` for every entity whose `ALIVE` bit is cleared by a catch or by `DAMAGE` (source: that entity), `2 WHOOSH` for `ABILITY` (source: `target_entity`), `3 BLIP` for `DESPAWN` (source: the despawned entity), `4 ROAR` for a predator `SPAWN` and `5 CHIME` for a beacon `SPAWN` (source: the spawned entity); `pitch_offset_cents = (source_entity_id × 37) mod 401 − 200`, `gain_milli_db = 0`, `flags = SPATIAL (bit 1)`, `source_entity_id`, `_reserved = 0`.

The audio ring is single-producer single-consumer with power-of-two capacity `1,024`; the simulation writes, the presentation drains through `nz_audio_drain`. On a full ring the producer drops the new event and increments `audio_dropped`. Only live work emits: a live `tick(current_tick)` and the immediate application of a command at ingest. Rollback replay (§5 steps 3–4) emits nothing, so no event is ever heard twice.

## 7. Persistence

### 7.1 Barriers and images

A `CHECKPOINT` that passes validation and the clock gate commits epoch `sequence_id` with the header fields `ingress_record_offset = ingress_index + 1` (records consumed through the barrier), `egress_record_offset = 0`, `dlq_record_offset = dlq_count`, `barrier_timestamp_ns = timestamp_ns`, `profile_id = 2`, and the table's Merkle `state_root`. `last_barrier_tick ← current_tick`.

- **Native (`nc-zoo run`)**: the commit goes through the `nc-core` A/B `Store` (`B.a` / `B.b`, dirty pages, header-last `fdatasync`), with the whole table marked dirty at every barrier (ticks touch every alive slot), after `out.bin` and `dlq.bin` are pushed and synced, as the runtime LLD §4 prescribes.
- **Browser (module)**: the commit builds the canonical savepoint image in memory (`nc_core::savepoint::image`: header page, slot region, Merkle trailer, 4 KiB padding) and keeps it as the **committed image**, replacing the previous one. The presentation copies it out (`nz_image_ptr`, `nz_image_len`) for download and for the restore drill (§8.7). Only one image is kept: A/B alternation protects a file against a crash during a write, and browser memory offers no such crash to protect against.

### 7.2 Restore

Restore (native startup from `B.a`/`B.b`; browser `nz_restore(image)`) runs the full `NC-LIB-STATE` §6 step 3 validation (`validate_bytes`), then the zoo checks, in this order with the first failure deciding: `slot_count` and `profile_id = 2` must match the configuration (`NC-E-SAVEPOINT-CONFIG`, exit 78 natively); `barrier_timestamp_ns` must be a multiple of `TICK_NS`, then every slot must satisfy the profile 2 field bounds of §3.2 (position within `[−W, W]`, velocity within `VEL_LIMIT`, `health > 0` when `ALIVE`, `entity_type ∈ {0, 1, 2}`, `state_flags` bits other than 0 and 2 clear, bytes `40..63` zero), otherwise `NC-E-SAVEPOINT-INVALID` (exit 65). It then loads the slot region into the live table and sets `current_tick = barrier_timestamp_ns / TICK_NS`, `last_barrier_tick = current_tick`, `ingress_index = ingress_record_offset` (the next record consumed has that index), the last committed epoch to `epoch_id`, `dlq_count = dlq_record_offset`, an empty DLQ ring and a fresh `dlq_digest`, an empty input log, an empty audio ring with `audio_dropped = 0`, ring slot `current_tick mod 64 ← table`, the loaded image as the committed image, and the stopped state (after an `END_OF_STREAM`) cleared. The native CLI then applies `nc-core`'s ingress and sink checks (`restore::check_ingress`, `restore::prepare_sinks`): the ingress file must hold the matching `CHECKPOINT` at `ingress_record_offset − 1`, reading resumes after it, and `out.bin` and `dlq.bin` are truncated to their recorded offsets. The rollback ring and input log are not persisted; the window's lower bound (§4.3) makes that invisible to the replayed stream.

### 7.3 Export and import

The committed image at epoch `E` is byte-identical to the `savepoint export` of the native `nc-zoo` run over the same ingress prefix, so `nc-rust savepoint verify` and `inspect` accept a file downloaded from the browser, and `nc-zoo run` restores from it when its `--in` and `--dlq` files are consistent with the header (`nc-core`'s restore checks: the matching `CHECKPOINT` at `ingress_record_offset − 1`, at least `dlq_record_offset` DLQ records), which the exhibit's ingress-log download replayed natively provides. The browser imports any valid image of matching `slot_count` through `nz_restore`.

### 7.4 Native CLI contract

`nc-zoo run --in PATH --out PATH --dlq PATH --savepoint BASE --slots N [--stop-at-epoch E]` follows the `NC-LIB-RT` §7 contract: the same error precedence (usage 64, input missing 66, sink parent missing 74, configuration 78, savepoint invalid or input mismatch 65, I/O 74), `NC-E-INVARIANT` (70) for an internal contradiction, exit `0` on `END_OF_STREAM`, end of input or the stop epoch, and one JSON stop line on stderr: `{"code","records_in","records_dlq","records_control","epochs_committed","last_epoch","last_tick","state_root","stop","elapsed_ns"}` with the `NC-LIB-RT` §7 counter meanings (`records_in` counts every consumed record including control records; `records_control` counts accepted `TICK`, `CHECKPOINT` and `END_OF_STREAM` records), where `last_tick` is `current_tick` at the stop and `state_root` is the hexadecimal Merkle root of the live table. `nc-zoo gen` (§9) and `nc-zoo layout-json` (§10) are the other subcommands.

## 8. Presentation (shallot)

### 8.1 Plugin and schedule

Shallot vocabulary used below: a *plugin* registers components and *systems*; systems run in the groups `setup` (once per frame, first), `fixed` (zero to four exact 60 Hz ticks per frame; `fixedTick` counts them, `fixedAlpha ∈ [0, 1)` is the leftover fraction), `simulation` (once per frame, after the fixed ticks, where `fixedTick` is the last completed tick) and `draw`; `Devices` is the input resource; `viewportToWorld` turns a pointer position into a camera ray; `cullBounds` is the per-instance culling sphere; `recovery: "stateless"` tells shallot's own snapshot facility that the plugin keeps no hidden state (the exhibit does not use that facility: the simulation's ring and images are its rollback and persistence).

`zoo/murmuration/` is a shallot project (`index.html`, `vite.config.ts` with `shallot()`, `tsconfig.json` extending the engine's, `bunfig.toml` with the test preload, `package.json` scripts `dev`, `build`, `preview`, `build:sim`) whose `MurmurationPlugin` depends on the engine's default plugins plus `StandardAudioPlugin`, `OrbitPlugin`, `BloomPlugin` and the plugin of its own material type. Its systems:

| System | Group | Does |
|---|---|---|
| `Murmuration/Commands` | `setup` | samples `Devices` (key presses, pointer button events), converts the pointer to the ground plane `y = 0` through `viewportToWorld`, calls `nz_encode_command` for each action, appends the 128 bytes to the ingress log, calls `nz_ingest` |
| `Murmuration/Clock` | `fixed` | on every fixed tick with `fixedTick mod 3 = 0` (shallot numbers fixed ticks from 1, so the first sim tick runs on fixed tick 3): encodes and ingests `TICK current_tick` (preceded, when `current_tick` is a positive multiple of 40, by a `CHECKPOINT` for the next epoch); records that a new table is available; copies the committed image out when an epoch committed |
| `Murmuration/Upload` | `simulation` | when one or more sim ticks completed this frame: `queue.writeBuffer` of the table bytes into the half of the slot buffer that becomes `curr` (the former `curr` becomes `prev`; intermediate tables of a multi-tick frame are not uploaded); sets the material parameter `curr_half`; on every frame sets `alpha = ((fixedTick mod 3) + fixedAlpha) / 3` with `fixedTick` the last completed fixed tick; in scrub mode uploads a ring slot into both halves (§8.6) |
| `Murmuration/Audio` | `simulation` | drains the audio ring and calls `play` with the matching clip at the event's position |
| `Murmuration/Hud` | `draw` | writes tick, epoch, alive count, `state_root`, DLQ count and last reason, window bounds, frame time into the DOM overlay |

The module runs on the page's thread; a tick of 8,192 boids is budgeted well under one 60 Hz frame, so three fixed ticks per sim tick leave headroom. The page holds one module instance at a time (the restore drill destroys the old instance before creating a new one). A Web Worker host is a deferred alternative (§12).

### 8.2 State upload and rendering

One GPU storage buffer of `2 × slot_count × 64` bytes, the **slot buffer**, holds two verbatim copies of the table: the halves alternate roles as `prev` and `curr`, chosen by the material parameter `curr_half`, so that one `queue.writeBuffer` per sim tick is the only copy and the bound buffer's identity never changes (a shallot material may own exactly one storage buffer, and a changed buffer identity rebuilds its bind group). The exhibit creates `slot_count` contiguous entities at initialization (`first_eid` is the first one), each with `Transform` at the origin (never written again), `MeshInstance` with a small tetrahedral mesh and `cullBounds` of a radius covering the whole world (shallot culls against the authored transform, not the vertex override), and `MeshMaterial` of the exhibit's own `materialType`. The material's vertex function:

- reads slot `s = eid − first_eid` (a material parameter) from both halves as 16 `u32` words at the ABI word offsets (`pos` words 0–1, `vel` words 2–3, `rotation` word 4, `health` word 5, `entity_type | anim_state << 16` word 6, `state_flags` word 7, as `NC-LIB-ABI` §8 specifies for WGSL), converting the two's-complement words to signed values;
- collapses an instance whose `ALIVE` bit is clear in `curr` to a degenerate position, and uses the `curr` position without interpolation when the `prev` slot is not `ALIVE` (a fresh spawn does not slide in from the slot's old position);
- otherwise interpolates position as `mix(prev, curr, alpha)` in meters (`pos_um × 1e-6`), takes facing from the interpolated velocity, and adds a presentation-only height (`1.2 m + 0.4 m × |vel| / V_MAX + 0.3 m × hash01(s)` for boids, with `hash01` a float hash of the slot index into `[0, 1)`; `0.6 m` for predators; a 3 m pillar for beacons);
- picks the look from `entity_type` (boids: cool emissive, hue shifting with speed; predators: red, larger; beacons: tall glowing pillars pulsing with time) and brightens an instance whose `HIT_FLASH` bit is set; `depthPass.shadows` stays on so shadows follow the overridden positions.

The word offsets used by the shader come from `zoo/murmuration/src/sim/layout.ts` (`ENTITY_WORDS`: the ten profile 2 fields as word indices, `pos_x_um 0`, `pos_y_um 1`, `vel_x_mm_s 2`, `vel_y_mm_s 3`, `rotation_mrad 4`, `health 5`, `type_anim 6`, `state_flags 7`, `owner_player_id 8`, `last_ability_tick 9`), generated at build time from `nc_abi::layout_listing()` through the module (`nz_layout_json`), so the shader cannot drift from `NCSTATE.cpy`. Scene dressing (ground grid, sky, directional light, bloom, orbit camera) uses shallot's standard plugins and extras and carries no simulation meaning.

### 8.3 Input to commands

Player `1` is the viewer. Keys act at the pointer's ground position `g` (the ray from `viewportToWorld` intersected with `y = 0`, converted to micrometers and clamped to `[−W, W]`):

| Input | Command(s) |
|---|---|
| `Space` | `SPAWN` 64 boids in a disc of radius `1 m` around `g` with velocities of `1,500 mm/s` in directions spread over the circle, `health = 3`, into the lowest dead slots |
| `KeyP` | `SPAWN` a predator at `g`, `health = 1`, `anim_state = 0` |
| `KeyB` | `SPAWN` a beacon at `g`, `health = 1` |
| `KeyE` | `ABILITY` with the alive boid nearest to `g` as both subject and target (pulse) |
| `KeyX` | `DESPAWN` every alive predator and beacon |
| `KeyV` | ingest a record with `status_flag = 0xEE` (poison) to show DLQ isolation; the HUD shows reason `1 POISON_MARKED` |
| `KeyT` then `ArrowLeft`/`ArrowRight`, `Enter`, `Escape` | time scrub (§8.6) |
| `KeyS`, `KeyL` | download the committed image; import an image file |
| `KeyI` | download the ingress log |
| `KeyK` | restore drill (§8.7) |
| mouse drag, wheel | orbit camera (shallot `OrbitPlugin`) |

Spawn slot selection reads `nz_lowest_dead_slot(from)` and pulse targeting reads `nz_entity_near(x, y)`, so the presentation never parses slot bytes. Every command targets `current_tick`.

The **ingress log** is the in-page array of every record the page has ingested, in ingress order: the genesis records, every command, poison record, `TICK` and `CHECKPOINT`. It is exactly the file the native CLI would read. Records re-ingested by the restore drill (§8.7) are already in the log and are not appended again. The genesis bytes reach the plugin as a resource the page fills (the page fetches `./genesis.bin`; a headless test passes the bytes directly); genesis entities belong to player `1`, and predators and beacons spawn with `health = 1`.

### 8.4 HUD

A DOM overlay (`runApp({ ui })`) shows: `current_tick`, the last committed epoch, alive counts by type, the live `state_root` (hex) recomputed after every sim tick through `nz_state_root`, `dlq_count` and the last DLQ reason name, the rollback window `[max(current_tick − 63, last_barrier_tick), current_tick]`, `audio_dropped`, the frame time, and the control legend. A verify line reports the result of the last import or restore drill (`restored epoch E, replayed N records, state_root matches`); the DLQ reason is shown as its number and name (`1 POISON_MARKED`).

### 8.5 Audio playback

The five patches are procedural `Float32Array` clips synthesized at startup and registered with `registerClip`; each drained event becomes `play(world, clip, { position: [x_m, height, y_m], volume })` with the pitch offset applied by selecting among three pre-rendered pitch variants per patch. Audio is presentation: no event influences state, and events fired before the browser's first user gesture are dropped by shallot.

### 8.6 Time scrub

`KeyT` pauses ingestion of `TICK`s (commands are still accepted and logged). `ArrowLeft`/`ArrowRight` move a scrub tick `s`, starting at `current_tick`, within `[max(current_tick − 63, last_barrier_tick), current_tick]` (clamped at both ends); the upload system uploads ring slot `s mod 64` (`nz_ring_slot`) into both halves, so the world shows the state from which tick `s` replays. `Escape` returns to live. `Enter` with `s < current_tick` issues a `SET_VELOCITY` of `(1500, 0)` mm/s on the alive boid of the live table nearest the pointer (`nz_entity_near`) with `target_tick = s`, a deliberately late command, which rolls back and replays; the HUD then shows the replayed `state_root` and the window that admitted it.

### 8.7 Export, import and the restore drill

`KeyS` downloads the committed image as `murmuration-epoch-E.bin`; `KeyI` downloads the ingress log as `murmuration-ingress.bin`. `KeyL` opens a file picker and restores the module from the chosen image (`nz_restore`); only on success, the page refreshes its copy of the committed image and, if the ingress log is at least `ingress_record_offset` records long, truncates it to that length, otherwise clears it (the image came from another session and the log no longer describes this run). `KeyK` performs the **restore drill**, an in-memory demonstration of the restore protocol (crash recovery proper is the native build's, §9): the module instance is destroyed, a new one is created with the same `slot_count`, the page's copy of the committed image (taken after every barrier and every successful import) is restored, the ingress log from `ingress_record_offset` onward is re-ingested in order, and the HUD compares the resulting `state_root` with the root recorded immediately before the drill. When no image exists yet, the drill re-ingests the whole ingress log into the fresh instance from record `0`.

## 9. Parity and Conformance

- **Scenario generator.** `nc-zoo gen --seed S --slots N --boids B --ticks T --checkpoint-every K --out FILE` writes a deterministic ingress stream: the **genesis**, `B` boid `SPAWN`s (SplitMix64 positions in the inner 80 % of the world, speed `1,500 mm/s`, `health = 3`, player `1`) in batches of `MAX_COMMANDS_PER_TICK = 256`, batch `k` targeting tick `k` and followed by `TICK k`, so the genesis occupies ticks `0 … G − 1` with `G = ceil(B / 256)` (a single tick's bucket never has to hold more than 256 commands); then, for ticks `G … T − 1`, per tick scripted commands (predator spawns, pulses, late commands targeting earlier ticks, a poison record, a malformed control record, a command outside the window) and `TICK`s, with a `CHECKPOINT` for epoch `k` immediately before `TICK k × K` for every `k ≥ 1` with `k × K < T`, ending with `END_OF_STREAM` (so `Z1` commits 9 epochs). The same generator is exported by the module (`nz_gen`), so the browser-side test needs no native binary. `nc-zoo gen --genesis-only` writes exactly the genesis (the `SPAWN` batches with their `TICK`s through `TICK G − 1`, the prefix of the full stream, no `END_OF_STREAM`): the file the exhibit loads at startup (`public/genesis.bin`); the exhibit's clock then continues from `current_tick = G`. `nc-zoo layout-json` prints the same JSON as `nz_layout_json` (§10).
- **Golden digests.** For the scenario `Z1` (`seed 0x4E43_5A4F_4F31`, `slots 4,096`, `boids 2,048`, `ticks 400`, `checkpoint-every 40`), `zoo/sim/fixtures/z1.json` holds `export_sha256`, the SHA-256 of the savepoint export of the last committed epoch (`END_OF_STREAM` commits nothing), and `dlq_sha256`, the SHA-256 of `dlq.bin`. The native test runs `Z1` and compares; the browser-side test (`bun test`) runs the same stream through the `wasm32` module and compares the committed image's digest and `dlq_digest` with the same file.
- **Rollback equivalence.** For a random command set within the window, delivering the commands late in shuffled arrival order yields the same `state_root` as in-time delivery, provided every command passes the gate in both orders (the test uses non-interacting commands).
- **Restore equivalence.** Stopping `Z1` at every epoch (`--stop-at-epoch`) and resuming yields the same final digests as the uninterrupted run; the `kill -9` loop uses `nc-core`'s `fault-inject` points inside `Store::commit`.
- **Browser image acceptance.** An image produced by the module passes `nc_core::savepoint::validate_bytes` and `nc-rust savepoint verify`.

## 10. Build, Layout and Dependencies

```
zoo/
  sim/                      crate nc-zoo (Cargo.toml with its own [workspace]; depends on ../../libraries/*)
    src/lib.rs              re-exports; constants
    src/sim.rs              Sim: table, clock, gates, apply, tick, ring, log, audio, DLQ, image
    src/rules.rs            murmuration steering, isqrt, iatan2, wander
    src/encode.rs           record encoder (commands, TICK, CHECKPOINT, END_OF_STREAM, poison) with CRC
    src/gen.rs              scenario and genesis generator
    src/wasm.rs             extern "C" exports (cfg(target_arch = "wasm32"))
    src/main.rs             CLI: run | gen | layout-json
    fixtures/z1.json        golden digests
    tests/                  Rust tests (§9)
  murmuration/              shallot project
    index.html, vite.config.ts, tsconfig.json, bunfig.toml, package.json
    scripts/build-sim.ts    cargo build --release --target wasm32-unknown-unknown; writes src/sim/nc_zoo.wasm.ts (base64) and src/sim/layout.ts
    src/sim/                module loader, typed ABI wrapper, layout constants
    src/plugin/             MurmurationPlugin, systems, material, HUD, audio clips, files
    tests/                  bun tests: parity against fixtures/z1.json, headless frame capture
    public/genesis.bin      startup genesis stream
```

**wasm ABI** (`extern "C"`; `h` is an instance handle returned by `nz_create` and invalid after `nz_destroy`; `u64` crosses as `BigInt`; byte views are built over the exported `memory` and rebuilt if the buffer object changes, which happens only when `nz_alloc` grows it):

| Export | Meaning |
|---|---|
| `nz_create(slot_count: u32) → h` (`0` when `slot_count` is outside `1..=65,536` or memory cannot be reserved), `nz_destroy(h)` | construct (allocating everything) / free |
| `nz_record_ptr(h) → ptr` | the 128-byte staging record |
| `nz_encode_command(h, kind, domain, target, player, target_tick: u64, x, y, vx, vy, amount, entity_type, anim)`; `nz_encode_control(h, status, sequence_id: u64, timestamp_ns: u64)`; `nz_encode_poison(h)` | fill the staging record (CRC present) |
| `nz_ingest(h) → u32` | ingest the staging record: `0` applied, `1` rolled back and replayed, `2` dead-lettered, `3` `TICK` processed, `4` barrier committed, `5` `END_OF_STREAM` accepted (the instance stops), `6` ignored because the instance has stopped |
| `nz_table_ptr(h)`, `nz_table_len(h)`, `nz_ring_slot(h, tick: u64) → ptr` (`0` when `tick` is outside `[max(current_tick − 63, last_barrier_tick), current_tick]`) | live table and ring snapshot bytes |
| `nz_current_tick(h) → u64`, `nz_epoch(h) → u64`, `nz_window_low(h) → u64`, `nz_alive(h, entity_type) → u32`, `nz_lowest_dead_slot(h, from) → i32` (`−1` when none), `nz_slots_of_type(h, entity_type, out_ptr, cap_slots) → u32` (the alive slots of that type in ascending order as `u32`s, written up to `cap_slots`, returning the full count), `nz_entity_near(h, x, y) → i32` (the alive boid with the smallest squared distance, lowest slot on a tie, `−1` when none) | HUD and input helpers |
| `nz_dlq_count(h) → u64`, `nz_last_dlq_reason(h) → u32`, `nz_dlq_copy(h, out_ptr, cap_records) → u32` (oldest first, at most 256), `nz_dlq_digest(h, out_ptr)` (32 bytes) | DLQ |
| `nz_state_root(h, out_ptr)` | Merkle root of the live table into 32 bytes |
| `nz_image_len(h) → u32` (`0` before the first barrier), `nz_image_ptr(h) → ptr`, `nz_restore(h, ptr, len) → i32` | committed image; restore (`0` ok, `1` structurally invalid, `2` configuration mismatch, `3` timestamp not a tick multiple, `4` a slot violates the profile 2 bounds; the simulation is unchanged on refusal) |
| `nz_audio_drain(h, out_ptr, cap_events) → u32`, `nz_audio_dropped(h) → u64` | audio (32-byte events, oldest first) |
| `nz_gen(seed: u64, slot_count: u32, boids: u32, ticks: u64, checkpoint_every: u64, genesis_only: u32, out_ptr, cap_bytes) → u32` | scenario generator; returns the byte length written, or the length needed when `cap_bytes` is too small (nothing written) |
| `nz_layout_json(out_ptr, cap_bytes) → u32` | the rows of `nc_abi::layout_listing()` as a JSON array of `{"record", "field", "offset", "size"}` objects (profile 2 fields are record `NC-STATE-SLOT`, fields `SSE-*`), same length convention |
| `nz_alloc(len) → ptr`, `nz_free(ptr, len)` | buffers for the host, allocated once after `nz_create` |

**Dependencies on `libraries/`.** `nc-zoo` uses `nc-abi` (records, slots, CRC, layout listing), `nc-core` (`StateTable`, `validate`, `forms`, savepoint Merkle and image functions; natively also `Store`, `FileSource`, `FileSink`, `restore`) and `nc-datagen` (`SplitMix64`). It requires these `NC-LIB` provisions: an `nc-core` cargo feature `fs` (default on) that gates the file-backed `Store`, `FileSource`, `FileSink`, `verify`, `inspect`, `export`, `restore` and the threaded pipeline runner, so that `nc-core` with `default-features = false` builds for `wasm32-unknown-unknown`; `savepoint::image` (the canonical savepoint image of a table in memory); a public `StateTable::load`; and `StateTable::slots_mut` (exclusive typed access for a single-threaded owner). It uses none of the deferred tick-handler, `OpCtx.current_tick`, `mark_all_dirty` or operator-ABI-v2 extensions.

**Shallot dependency.** `zoo/murmuration/package.json` depends on `@dylanebert/shallot` through a `link:` to the submodule, on the engine's peers (`typegpu` pinned to the exact version the engine checkout installs, `vite`, `webgpu` for headless tests), and on nothing else. The submodule is pinned by commit; upgrading it is a deliberate change.

## 11. Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the simulation runs | Standalone loop over `nc-core` primitives, in one Rust crate built for `wasm32` and native | An `nc-rust` pipeline with a tick-handler hook and record-emitting operators (ABI v2) | A pipeline stage model adds nothing to a single-writer simulation; the loop reuses validation, forms, the table, Merkle and savepoint code and needs no `[D]` ABI extensions. Given up: the partition matrix (`3`, `2,1`, `1,1,1`) and `nc-go`/`nc-elixir` parity, which exist only for pipelines; the zoo's cross-build check is cross-target, not cross-runtime. |
| Authoritative tick rate | Fixed 20 Hz, `TICK_MS = 50`, presentation interpolates | 60 Hz with alternating `16/17 ms`; sub-millisecond fixed-point `dt` | An integer `dt` in milliseconds and positions in micrometers make `pos += vel × dt` exact with no division. |
| Position unit | Micrometers (`NCSTATE.cpy` `SSE-POS-*-UM`) | Millimeters | `mm/s × ms = µm`: micrometer positions make integration a plain product; `±2^24 µm` still converts exactly to `f32`. |
| Command application time | Applied at ingest when `target_tick = current_tick`; late commands roll back and replay | Deferred application at the `TICK` | Immediate application keeps every accepted command's effect inside the table, so a barrier commits a complete prefix and restore plus replay reproduces an uninterrupted run. |
| Rollback window lower bound | `max(current_tick − 63, last_barrier_tick)` | `current_tick − 63` alone | A restored run has no ring before its barrier; bounding the window at the barrier makes restored and uninterrupted runs accept the same commands. Given up: the window collapses to zero at every barrier and grows back one tick per tick, so with barriers every 40 ticks it never exceeds 39 ticks. |
| Future-targeted commands | Rejected (`target_tick > current_tick`) | Buckets ahead of the clock | A logged-but-unapplied command is state outside the table and would be lost by a savepoint; the client is in lockstep with the module and never needs them. |
| Clock recovery after restore | `current_tick = barrier_timestamp_ns / TICK_NS`; all zoo timestamps are simulation time | A tick counter in a reserved slot; the first `TICK` after restore sets the clock | The header already carries the barrier's event time; simulation time is the only deterministic time the system has, and reserved slot bytes must stay zero. |
| Gate failure reasons | Commands: `11 OPERATOR_REJECT`, `dlq_op_index 0`; control records: `10 MALFORMED_CONTROL`, `dlq_op_index 0xFF` | New zoo-specific DLQ reason codes; a single reason for both | `NC-LIB-ABI` §5 reserves reason 11 for first-operator domain checks on data records and reason 10 for control records the host cannot accept; the DLQ record itself carries the offending bytes. Given up: a DLQ reader cannot tell which gate rule failed from the reason alone. |
| Record encoding | In Rust (`nz_encode_*`), never in TypeScript | A TypeScript `WireRecord` writer | Keeps `u64`, CRC and layout knowledge inside the conformance-checked bindings; the ingress log in the page is opaque bytes. |
| Shader field offsets | Generated from `nc_abi::layout_listing()` at build time | Hand-written WGSL constants | The copybooks stay canonical; a drift breaks the build, not the picture. |
| Browser persistence | One committed canonical image in module memory, exported on demand | An in-memory A/B pair; OPFS files | A/B alternation protects a file against a crash mid-write; without durable storage there is nothing to protect, and the image is what `savepoint export` would produce anyway. |
| Neighbour search | Uniform grid of `2^20 µm` cells, counting sort, fixed visiting order, scratch per tick | Brute force `O(n²)`; a k-d tree; a persistent grid | Brute force is `6.7 × 10^7` pairs per tick at 8,192 boids; a persistent grid would be state outside the table that replay and restore must rebuild, so the grid is rebuilt inside `tick(t)` and the `ABILITY` pulse scans the table instead. |
| Rendering path | Verbatim slot bytes in one two-half storage buffer, contiguous entities with a custom material vertex function indexed by `eid − first_eid` | One ECS `Transform` per boid written each tick; a producer table filled by a compute pass; a fully custom render phase | The single bulk upload is the only copy and the shader reads ABI offsets, which is the property on display; `Transform` writes would repack 8,192 rows on the CPU each tick; a compute pass or custom phase adds a stage without adding a visible property. Two halves in one buffer because a material owns one storage buffer and a changed buffer identity rebuilds its bind group. |
| Frustum culling | Disabled per instance through a world-sized `cullBounds` | Culling against the authored transform | Shallot culls against the authored placement, not the vertex override, so culling would drop visible instances. |
| Module thread | The page's main thread | A Web Worker with shared memory | A tick is budgeted far below a frame; a worker would need a shared-memory `wasm32` build or an extra copy per tick. Deferred. |
| Audio patches | Procedural PCM registered at startup (`registerClip`) | Bundled audio files | No binary assets, deterministic content, and the engine supports raw PCM directly. |
| Wander randomness | `splitmix64_once((tick << 32) ^ slot)`, no world seed | A per-world seed in the configuration | A seed is configuration a savepoint does not record; a fixed hash keeps a restore from a file self-sufficient. |
| Audio and replay | Only live ticks and immediate applications emit; replay emits nothing | A high-water tick that suppresses re-emission | Replay re-applies the current bucket, which a high-water rule would sound again; "live work only" needs no extra state and survives restore at tick 0. |

## 12. Open Questions & Future Decisions

### Deferred
1. A Web Worker host for the module (shared-memory `wasm32` build; cross-origin isolation is already served by shallot's dev and preview servers).
2. A VRAM-resident rollback ring and GPU-side scrubbing (M6b).
3. Multiple players with distinct `owner_player_id`s and a transport.
4. `SHIELDED` (bit 1) semantics.

## References

- `docs/high-level-design.md` § 5 (dependency boundary), Non-Goals (presentation-host exemption), Milestone Roadmap (M6a)
- `docs/intent/libraries/abi/abi-design.md` §4–§8 (status codes, validation, layout 3, profile 2)
- `docs/intent/libraries/state/state-design.md` §2–§7 (live table, dirty tracking, savepoint format, commit, restore, export)
- `docs/intent/libraries/runtime/runtime-design.md` §4 (barriers), §7 (CLI contract and exit codes)
- `docs/intent/libraries/conformance/conformance-design.md` §4 (SplitMix64), §6.2 (crash harness)
- `libraries/abi/copybooks/NCSTATE.cpy`, `NCWIRE.cpy`, `NCAUDIO.cpy`
- `shallot/CONTRIBUTING.md` (frame schedule, GPU tables, audio as presentation)
