---
parent: high-level-design
prefix: NC-ZOO
---

# zoo — Interactive ECS / MMO Simulation Showcase

## Context and Design Philosophy

`zoo/` shows that the primitives behind fraud scoring and order matching in `libraries/` can drive an authoritative, interactive game simulation. It is a showcase, not a game engine: each mechanism makes a `libraries/` property visible — integer determinism, fixed-width in-place state, bounded pre-allocated memory, and lock-free hand-off between threads.

Three principles govern the design:

1. **The simulation is authoritative and integer-only.** Every mutation of entity state uses two's-complement integer arithmetic at the declared width. Floating point appears only on the presentation side (vertex shader, audio synthesis), and nothing computed there is written back.
2. **Entity state is `libraries/` state.** Entities live in the `NC-LIB-STATE` live state table under profile 2 `ENTITY`. The simulation, the rollback ring and the GPU upload all treat it as raw canonical slot bytes.
3. **The hot loop never allocates and never blocks.** The rollback ring, input log and audio ring are sized at startup. The simulation thread never waits on the render thread or the audio callback.

**Determinism scope.** Entity state, savepoints and the DLQ are deterministic: the same ingress produces the same bytes. Audio is outside that claim. Which audio events play, and which a full ring drops, depends on thread timing.

`zoo/` depends only on `libraries/`. The draft layouts it relies on — profile 2 `ENTITY` (`NCSTATE.cpy`), layout 3 `ECS_COMMAND` (`NCWIRE.cpy`), and `NC-AUDIO-EVENT` (`NCAUDIO.cpy`) — are defined in the `NC-LIB-ABI` copybooks.

All of `zoo/` is design-only in the current milestones. The GPU renderer is additionally marked `[D]` below because it depends on `NC-LIB` extensions that do not exist yet.

## Threads and Data Flow

```
 commands ──WireRecord──▶ ┌───────────────────────────────┐
 (layout 3 ECS_COMMAND,   │ Simulation thread (20 Hz)     │
  TICK 0xFC, CKPT 0xFF)   │  record validation (NC-LIB)   │
                          │  command gate (first operator)│
                          │  input log ─▶ tick step       │
                          │  rollback ring (64 ticks)     │
                          └──┬─────────────────────┬──────┘
          slot bytes (upload)│                     │ NC-AUDIO-EVENT
                             ▼                     ▼
              Render thread [D]              SPSC ring ─▶ cpal callback
              wgpu instanced draw                    procedural synth
```

| Thread | Rate | Owns | Must never |
|---|---|---|---|
| Simulation | fixed 20 Hz (`dt_ms = 50`) | entity state table, rollback ring, input log, audio producer end | allocate; block on render or audio |
| Render `[D]` | display refresh (target 60 Hz) | GPU buffers, `interp_alpha` | write entity state |
| Audio (`cpal` callback) | device buffer cadence | audio consumer end, voice pool | allocate, lock, block, do I/O |

## Units

| Quantity | Type | Unit |
|---|---|---|
| Position | `i32` | micrometers (µm) |
| Velocity | `i32` | millimeters per second, clamped to `[-1,000,000, +1,000,000]` |
| Rotation | `i32` | milliradians; set by command only, never integrated |
| Tick duration | constant | `dt_ms = 50` |

Velocity in mm/s multiplied by a duration in ms is exactly micrometers, so integration needs no division and loses no sub-unit motion. At the velocity limit, one tick moves at most 50,000,000 µm (50 m).

The world is a fixed axis-aligned rectangle `[min_x_um, max_x_um] × [min_y_um, max_y_um]` inside the `i32` range (about ±2,147 m per axis), with bounds inclusive.

## Simulation Tick

The authoritative tick is a fixed 20 Hz, with `dt_ms = 50`. 20 Hz keeps `dt_ms` an exact integer. A 60 Hz authoritative tick would need `dt_ms = 16.666…`, which integer state cannot represent without accumulated drift. Smooth 60 Hz presentation comes from interpolation in the renderer.

The simulation tracks `current_tick`, the tick whose commands are being collected. A TICK record (`0xFC`, `sequence_id = current_tick`) closes it. Processing tick `t`:

1. Copy the entity state table into rollback ring slot `t mod 64`. This is the state at the start of tick `t`.
2. Clear `HIT_FLASH` on every entity, then apply the commands logged for tick `t`, in ascending `ingress_index` order (see Command effects).
3. Integrate every alive entity, per axis:
   - `p = (i64) pos_um + (i64) vel_mm_s × 50`;
   - if `p` exceeds a bound, set `p` to that bound and negate the velocity component (a wall bounce), with each axis handled independently;
   - store `p` as `i32`.
   Clamping happens in `i64` before the store, so a step never wraps. Because velocity is limited to ±1,000,000, negating it can never overflow.
4. Emit audio events for the tick (see Audio).
5. Publish the new state to the render side and set `current_tick = t + 1`.

### Entity fields (profile 2 `ENTITY`)

| Field | Type | Use in `zoo/` |
|---|---|---|
| `pos_x`, `pos_y` | `i32` | position, µm |
| `vel_x_mm_s`, `vel_y_mm_s` | `i32` | velocity, mm/s |
| `rotation_mrad` | `i32` | facing, milliradians |
| `health` | `i32` | damage target |
| `entity_type`, `anim_state` | `u16`, `u16` | render archetype and animation; audio patch selection |
| `state_flags` | `u32` | bit 0 `ALIVE`, bit 1 `SHIELDED`, bit 2 `HIT-FLASH` |
| `owner_player_id` | `u32` | the player allowed to command the entity |
| `last_ability_tick` | `u32` | ability cooldown reference |

`entity_capacity` is fixed at startup (default 10,000). Slot `i` is entity `i`; a dead entity keeps its slot with `ALIVE = 0`. The 24 reserved bytes stay zero.

## Commands (layout 3 `ECS_COMMAND`)

Commands are `WireRecord`s with layout 3. Validation happens in two stages, and they fail differently:

| Stage | When | Checks | On failure |
|---|---|---|---|
| Command gate (the first operator in the zoo chain) | On arrival | Stateless only: target, tick window, field ranges | `REJECT`: the host restores the gate's owned slot and scratch bytes (`NC-LIB-ABI-053`), so the slot is unchanged, and the record goes to the DLQ as `OPERATOR_REJECT` |
| Application | When the command's target tick is processed (including replay) | Stateful: owner, alive, cooldown | No-op; a per-outcome counter is incremented, and nothing goes to the DLQ |

### Command gate

The gate rejects a command when any of these hold:
- the payload's `WRE-TARGET-ENTITY` differs from the envelope `domain_id`;
- `category_code` is not in `1..6`;
- `WRE-TARGET-TICK` is greater than `current_tick` (a future command);
- `WRE-TARGET-TICK` is below the rollback floor (see Rollback Ring);
- for SPAWN, `WRE-AMOUNT ≤ 0`, or the spawn position lies outside the world rectangle;
- for DAMAGE, `WRE-AMOUNT ≤ 0`;
- for SET_VELOCITY, DESPAWN and ABILITY, `WRE-AMOUNT ≠ 0` (these kinds carry no amount).

The gate reads `current_tick` and the rollback floor from the operator context.

A command that passes the gate is logged under its target tick:
- a command for `current_tick` is applied when that tick is processed;
- a command for an earlier tick triggers a rollback.

### Command effects

The issuer is `WRE-PLAYER-ID`, and the target is the entity at `domain_id`. A command applied at tick `t` has these effects:

| Kind | `category_code` | Applies when | Effect |
|---|---|---|---|
| SPAWN | `1` | target not `ALIVE` | Reset the slot: position from `primary_value`; velocity from `secondary_value`, clamped; `health = WRE-AMOUNT`; `entity_type` and `anim_state` from the payload; `state_flags = ALIVE`; `owner_player_id = issuer`; `rotation_mrad = 0`; `last_ability_tick = t − 40` (wrapping `u32`, so the ability is available at once); reserved bytes zero |
| SET_VELOCITY | `2` | issuer is owner, target `ALIVE` | velocity from `secondary_value`, each component clamped to ±1,000,000 mm/s |
| DAMAGE | `3` | issuer is **not** owner, target `ALIVE` | If `SHIELDED`, clear `SHIELDED`; health is unchanged (one hit absorbed). Otherwise `health −= WRE-AMOUNT`, set `HIT_FLASH`, and if `health ≤ 0`, clear `ALIVE`. |
| DESPAWN | `4` | issuer is owner, target `ALIVE` | clear `ALIVE` |
| ABILITY | `5` | issuer is owner, target `ALIVE`, `(u32)(t − last_ability_tick) ≥ 40` | set `SHIELDED`; `last_ability_tick = t` |
| SET_ROTATION | `6` | issuer is owner, target `ALIVE` | `rotation_mrad = floor_mod(WRE-AMOUNT, 6283)`, a value in `[0, 6283)` |

Notes on these effects:
- `HIT_FLASH` set during tick `t` is cleared on every entity at the start of tick `t + 1`, before that tick's commands apply.
- Health cannot overflow: an `ALIVE` entity always has `health > 0`, and the gate guarantees `WRE-AMOUNT > 0`.
- The no-op counters (not owner, is owner, not alive, already alive, cooldown) live in process memory and are not persisted.

The input log is a ring of 64 per-tick buckets, each holding at most `max_commands_per_tick` records (default 256). It sits beside the rollback ring, so a rewound tick replays exactly the commands it should have seen.

## Rollback Ring

The rollback ring holds 64 whole-table snapshots in one pre-allocated buffer of `64 × entity_capacity × 64` bytes (40,960,000 bytes at the default capacity).

**Rollback floor:** `max(current_tick − 63, last_checkpoint_tick)`, where `last_checkpoint_tick` is the value of `current_tick` when the most recent CHECKPOINT committed. Rollback never crosses a committed checkpoint, so committed savepoints are never invalidated by a later replay. After a restore, the restore point is the last checkpoint, so the floor also excludes ticks before the restore.

When a command arrives for a past tick `t_late` at or above the floor:

1. Append the command to tick `t_late`'s bucket. It has the highest `ingress_index`, so appending keeps the bucket in `ingress_index` order.
2. `memcpy` ring slot `t_late mod 64` over the live entity table.
3. Re-run ticks `t_late … current_tick − 1` with their logged commands, re-snapshotting each tick.
4. Mark every page of the entity table dirty for the next `NC-LIB-STATE` commit. The `memcpy` and replay bypass per-write dirty tracking.

Every step is integer-only and commands are applied in a defined order, so replaying the same commands from the same snapshot produces byte-identical state. At 20 Hz, the 64-tick window covers 3.2 s of latency.

## Audio (SPSC ring + `cpal`)

Audio-worthy events produce one 32-byte `NC-AUDIO-EVENT` record:

| Field | Value |
|---|---|
| `tick_id` | the tick that produced the event |
| `pos_x_mm`, `pos_y_mm` | the source entity's position converted from µm to mm by truncating division (`pos_um / 1000`, toward zero) |
| `sound_patch_id`, `pitch_cents`, `gain_milli_db` | derived from the event kind and `entity_type` |
| `source_entity_id` | the source entity |

The ring:
- is wait-free and single-producer single-consumer;
- has power-of-two capacity (default 1,024), pre-allocated;
- keeps its head and tail indices on separate 64-byte cache lines;
- never blocks the producer: on a full ring the producer drops the new event and increments a counter.

The `cpal` callback drains all available records at the start of each buffer. For each record it starts a voice from a fixed pool and synthesizes it procedurally (oscillator and envelope).

Ticks re-run during rollback replay emit no audio events. A sound mispredicted before the rollback is not retracted, and a sound the corrected timeline would have produced is not played.

## GPU Rendering (`wgpu`) — `[D]`

Deferred until the simulation core exists and the `NC-LIB` extensions listed under Dependencies are designed.

- **Buffers.** Two storage buffers, `state_prev` and `state_curr`, hold the entity table as raw canonical slot bytes.
- **Upload.** After each tick the table's bytes are uploaded verbatim (`queue.write_buffer`) into the buffer that becomes `state_curr`; the roles swap without a further copy. The single bulk upload is the only copy. There is no CPU-side repacking or vertex rebuilding.
- **Vertex shader.**
  - indexes slots by `instance_index` and reads fields by ABI word offset (16 `u32` words per slot);
  - reads bytes 24..27 as one `u32` (`entity_type` low half, `anim_state` high half);
  - culls instances whose `ALIVE` bit is clear;
  - converts positions to `f32` relative to the camera origin before interpolating, so precision is spent near the viewer;
  - interpolates as `mix(prev, curr, interp_alpha)`, where `interp_alpha = time_since_last_tick / 50 ms`, clamped to `[0, 1]`.
- **Floats** are presentation-only and never written back.

## Persistence

Entity state commits through the `NC-LIB-STATE` A/B protocol at CHECKPOINT (`0xFF`) records, with `slot_count = entity_capacity` and profile 2. TICK records are never durable. The rollback ring, input log and audio ring are not persisted, so a restored simulation starts with an empty ring and its rollback floor at the restore point.

## Dependencies on `NC-LIB`

`zoo/` needs these from `NC-LIB`:

1. **A tick handler.** In v1 the runtime forwards TICK without calling operators (`NC-LIB-RT` §4). As part of this extension, `OpCtx` carries `current_tick` and `last_checkpoint_tick`, which the command gate needs.
2. **Record-emitting operators**, so the simulation can produce `NC-AUDIO-EVENT`s. In v1 operators write only `op_scratch` (`NC-LIB-ABI` Decisions).
3. **Profile 2 position fields in micrometers.** The copybook currently names them `SSE-POS-X-MM` / `SSE-POS-Y-MM`.
4. **A way to mark the whole table dirty** after a rollback.
5. **Promotion of the draft layouts** (profile 2, layout 3, `NCAUDIO`) out of draft.
6. **Layout 3 `category_code` table** in `nanocrick_abi.h` and the copybook: 1 SPAWN, 2 SET_VELOCITY, 3 DAMAGE, 4 DESPAWN, 5 ABILITY, 6 SET_ROTATION. `WRE-AMOUNT` carries spawn health, damage, and the SET_ROTATION value.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Authoritative tick rate | Fixed 20 Hz, `dt_ms = 50`, render interpolates | 60 Hz with `dt_ms` alternating 16/17; sub-millisecond fixed-point `dt` | An integer `dt_ms` keeps integration exact; interpolation recovers 60 Hz smoothness. |
| Position unit | `i32` micrometers with mm/s velocity | `i32` millimeters with `(vel × dt) / 1000` | mm/s × ms is exactly µm, so integration needs no division. Millimeter positions truncate any speed below 20 mm/s to zero motion per tick. |
| Step arithmetic | `i64` step, clamp to world, then store `i32` | Wrap to `i32`, then clamp | Clamping first means a fast entity bounces instead of wrapping around the world. |
| Velocity limit | Clamp to ±1,000,000 mm/s when a command sets velocity | Validate and reject; no limit | Bounds the per-tick step and makes negation overflow impossible, without losing the command. |
| Rotation | Set by command only | Angular velocity integrated per tick | The showcase needs facing, not spin; one fewer integrated field. |
| Command gate | First operator returns `REJECT` (DLQ `OPERATOR_REJECT`) | A new ABI dead-letter reason; silent drop | Reuses the ABI's existing first-operator rejection path; rejected commands stay visible in the DLQ. |
| Stateless vs. stateful checks | Gate checks only what the record alone determines; owner, alive and cooldown checks happen when the command is applied, as a no-op plus a counter | All checks in the gate | Stateful outcomes depend on the tick a command lands in and can change under rollback replay; the DLQ must record only facts about the record itself. |
| Ability cooldown origin | Spawn sets `last_ability_tick = t − 40` (wrapping) | A "never used" sentinel value | The single wrapping comparison `(u32)(t − last) ≥ 40` covers every case, with no reserved value. |
| Rollback floor | `max(current_tick − 63, last_checkpoint_tick)` | Ring depth only | A replay never invalidates a committed savepoint, and the floor covers the restore point too. |
| Rollback snapshot form | Whole-table `memcpy` per tick | Per-entity deltas; copy-on-write pages | Constant-time and branch-free; memory cost is fixed at startup. |
| Audio determinism | Outside the determinism claim; replays emit nothing | Deterministic audio log; emit the difference after replay | Playback timing and ring drops are inherently timing-dependent; replay suppression avoids repeated sounds. |
| GPU hand-off | Verbatim bulk upload of canonical slot bytes | Host-visible mapped buffers; CPU-built vertex buffers | `wgpu` has no portable CPU/GPU shared mapping for a buffer written every tick; a verbatim upload keeps the shader on ABI offsets. |
| Audio event position unit | µm entity position truncated to mm at emit | Change `NC-AUDIO-EVENT` to µm | Audio is outside the determinism claim and millimeter precision is ample for spatial sound; the ABI record stays unchanged. |
| Audio ring full | Drop the newest event and count it | Overwrite the oldest; block the producer | Blocking breaks the never-block rule; dropping the newest keeps each index single-writer. |
| Entity identity | Dense slot index, fixed capacity, `ALIVE` flag | Free list with generation counters | Matches dense `domain_id` addressing and keeps memory flat. |

## Open Questions & Future Decisions

### Deferred
1. Behavior when a tick's command bucket is full.
2. Whether a real network transport is in scope, or only local commands with simulated latency.
3. Whether the simulation runs as an `nc-rust` pipeline with a tick handler, or as a standalone loop over `nc-core` primitives.

## References

- `docs/high-level-design.md` § `zoo/`
- `docs/intent/libraries/abi/abi-design.md` (profile 2, layout 3, status codes, operator ABI, first-operator REJECT)
- `docs/intent/libraries/state/state-design.md` (live table, dirty tracking, A/B commit)
- `docs/intent/libraries/runtime/runtime-design.md` § 4 (TICK, CHECKPOINT)
- `libraries/abi/copybooks/NCSTATE.cpy`, `NCWIRE.cpy`, `NCAUDIO.cpy`
