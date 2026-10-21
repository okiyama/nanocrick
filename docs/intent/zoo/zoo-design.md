---
parent: high-level-design
prefix: NC-ZOO
---

# zoo — Interactive ECS / MMO Simulation Showcase

## Context and Design Philosophy

`zoo/` shows that the primitives behind fraud scoring and order matching in `libraries/` can drive an authoritative, interactive game simulation. It is a showcase, not a game engine: each mechanism makes a `libraries/` property visible — integer determinism, fixed-width in-place state, bounded pre-allocated memory, and lock-free hand-off between threads.

Three principles govern the design:

1. **The simulation is authoritative and integer-only.** Every mutation of entity state uses two's-complement integer arithmetic at the declared width, with division truncating toward zero. Floating point appears only on the presentation side (vertex shader, audio synthesis), and nothing computed there is written back.
2. **Entity state is `libraries/` state.** Entities live in the `NC-LIB-STATE` live state table under profile 2 `ENTITY`. The simulation, the rollback ring and the GPU upload all treat it as raw canonical slot bytes.
3. **The hot loop never allocates and never blocks.** The rollback ring, input log and audio ring are sized at startup. The simulation thread never waits on the render thread or the audio callback.

`zoo/` depends only on `libraries/`. The draft layouts it relies on — profile 2 `ENTITY` (`NCSTATE.cpy`), layout 3 `ECS_COMMAND` (`NCWIRE.cpy`), and `NC-AUDIO-EVENT` (`NCAUDIO.cpy`) — are defined in the `NC-LIB-ABI` copybooks.

All of `zoo/` is design-only in the current milestones. The GPU renderer is additionally marked `[D]` below because it depends on `NC-LIB` extensions that do not exist yet.

## Threads and Data Flow

```
 commands ──WireRecord──▶ ┌───────────────────────────────┐
 (layout 3 ECS_COMMAND,   │ Simulation thread (20 Hz)     │
  TICK 0xFC, CKPT 0xFF)   │  record validation (NC-LIB)   │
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

## Simulation Tick

The authoritative tick is a fixed 20 Hz, with `dt_ms = 50`. 20 Hz keeps `dt_ms` an exact integer. A 60 Hz authoritative tick would need `dt_ms = 16.666…`, which integer state cannot represent without accumulated drift. Smooth 60 Hz presentation comes from interpolation in the renderer.

A TICK record (`0xFC`, `sequence_id` = tick number) ends tick `t`. Processing tick `t`:

1. Copy the entity state table into rollback ring slot `t mod 64`. This is the state at the start of tick `t`.
2. Apply the commands logged for tick `t`, in ascending `ingress_index` order.
3. Integrate every alive entity, per axis: `pos_mm = pos_mm + (vel_mm_s × dt_ms) / 1000`.
   - The product is computed in `i64`.
   - The quotient truncates toward zero.
   - The result wraps to `i32`.
4. Apply world rules: clamp to the world rectangle and negate the velocity component that crossed it (a wall bounce).
5. Emit audio events for bounces, spawns, despawns and damage.
6. Publish the new state to the render side. The tick number becomes `t + 1`.

### Entity fields (profile 2 `ENTITY`)

| Field | Type | Use in `zoo/` |
|---|---|---|
| `pos_x_mm`, `pos_y_mm` | `i32` | position, millimeters |
| `vel_x_mm_s`, `vel_y_mm_s` | `i32` | velocity, millimeters per second |
| `rotation_mrad` | `i32` | facing, milliradians |
| `health` | `i32` | damage target; reaching ≤ 0 despawns |
| `entity_type`, `anim_state` | `u16`, `u16` | render archetype and animation; audio patch selection |
| `state_flags` | `u32` | bit 0 `ALIVE`, bit 1 `SHIELDED`, bit 2 `HIT-FLASH` |
| `owner_player_id` | `u32` | the player allowed to command the entity |
| `last_ability_tick` | `u32` | ability cooldown reference |

The world is a fixed axis-aligned rectangle within ±2²⁴ mm per axis, so positions convert exactly to `f32` on the GPU. `entity_capacity` is fixed at startup (default 10,000). Slot `i` is entity `i`; a dead entity keeps its slot with `ALIVE = 0`.

## Commands (layout 3 `ECS_COMMAND`)

Commands are `WireRecord`s with layout 3. They pass `NC-LIB-ABI` record validation before reaching the input log, so a record that fails validation is dead-lettered and never touches entity state. A command's tick is `WRE-TARGET-TICK` in the payload. Its kind is `category_code`: spawn, despawn, set-velocity, damage or ability.

A command is applied only if both of these hold:
- `WRE-PLAYER-ID` equals the target entity's `owner_player_id` (spawn assigns the owner);
- the target tick is inside the rollback window.

The input log is a ring of 64 per-tick buckets, each holding at most `max_commands_per_tick` records (default 256). It sits beside the rollback ring so a rewound tick replays exactly the commands it should have seen.

## Rollback Ring

The rollback ring holds 64 whole-table snapshots in a single pre-allocated buffer of `64 × entity_capacity × 64` bytes (40 MiB at the default capacity).

When a command arrives for a past tick `t_late`, with `current_tick − t_late < 64`:

1. Insert the command into tick `t_late`'s bucket in `ingress_index` order.
2. `memcpy` ring slot `t_late mod 64` over the live entity table.
3. Re-run ticks `t_late … current_tick − 1` with their logged commands, re-snapshotting each tick.

Every step is integer-only and commands are applied in a defined order, so replaying the same commands from the same snapshot produces byte-identical state. At 20 Hz, the 64-tick window covers 3.2 s of latency.

## Audio (SPSC ring + `cpal`)

Audio-worthy events produce one 32-byte `NC-AUDIO-EVENT` record:

| Field | Value |
|---|---|
| `tick_id` | the tick that produced the event |
| position | the source entity's position |
| `sound_patch_id`, `pitch_cents`, `gain_milli_db` | derived from the event kind and `entity_type` |
| `source_entity_id` | the source entity |

The ring:
- is wait-free and single-producer single-consumer;
- has power-of-two capacity (default 1,024), pre-allocated;
- keeps its head and tail indices on separate 64-byte cache lines;
- never blocks the producer: on a full ring the producer drops the new event and increments a counter.

The `cpal` callback drains all available records at the start of each buffer. For each record it starts a voice from a fixed pool and synthesizes it procedurally (oscillator and envelope).

During rollback replay, the simulation does not re-emit events for ticks it has already emitted audio for.

## GPU Rendering (`wgpu`) — `[D]`

Deferred until the simulation core exists and the `NC-LIB` extensions listed under Dependencies are designed.

- **Buffers.** Two storage buffers, `state_prev` and `state_curr`, hold the entity table as raw canonical slot bytes.
- **Upload.** After each tick the table's bytes are uploaded verbatim (`queue.write_buffer`) into the buffer that becomes `state_curr`; the roles swap without a further copy. The single bulk upload is the only copy. There is no CPU-side repacking or vertex rebuilding.
- **Vertex shader.**
  - indexes slots by `instance_index` and reads fields by ABI word offset (16 `u32` words per slot);
  - reads bytes 24..27 as one `u32` (`entity_type` low half, `anim_state` high half);
  - culls instances whose `ALIVE` bit is clear;
  - interpolates position as `mix(prev, curr, interp_alpha)`, where `interp_alpha = time_since_last_tick / 50 ms`, clamped to `[0, 1]`.
- **Floats** are presentation-only and never written back.

## Persistence

Entity state commits through the `NC-LIB-STATE` A/B protocol at CHECKPOINT (`0xFF`) records, with `slot_count = entity_capacity` and profile 2. TICK records are never durable. The rollback ring, input log and audio ring are not persisted, so a restored simulation starts with an empty ring and cannot roll back past its restore point.

## Dependencies on `NC-LIB`

`zoo/` needs these extensions, which are owned by `NC-LIB`:

1. **A tick handler.** In v1 the runtime forwards TICK without calling operators (`NC-LIB-RT` §4).
2. **Record-emitting operators**, so the simulation can produce `NC-AUDIO-EVENT`s. In v1 operators write only `op_scratch` (`NC-LIB-ABI` Decisions).
3. **Promotion of the draft layouts** (profile 2, layout 3, `NCAUDIO`) out of draft.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Authoritative tick rate | Fixed 20 Hz, `dt_ms = 50`, render interpolates | 60 Hz with `dt_ms` alternating 16/17; sub-millisecond fixed-point `dt` | An integer `dt_ms` keeps the integration formula exact; interpolation recovers 60 Hz smoothness. |
| Integration arithmetic | `i64` product, truncate toward zero, wrap to `i32` | `i32` product; floor division | An `i32` product overflows at about 43 km/s × 50 ms; the rest follows `NC-LIB` integer semantics. |
| Rollback snapshot form | Whole-table `memcpy` per tick | Per-entity deltas; copy-on-write pages | Constant-time and branch-free; memory cost is fixed at startup. |
| GPU hand-off | Verbatim bulk upload of canonical slot bytes | Host-visible mapped buffers; CPU-built vertex buffers | `wgpu` has no portable CPU/GPU shared mapping for a buffer written every tick; a verbatim upload keeps the shader on ABI offsets. |
| Audio ring full | Drop the newest event and count it | Overwrite the oldest; block the producer | Blocking breaks the never-block rule; dropping the newest keeps each index single-writer. |
| Entity identity | Dense slot index, fixed capacity, `ALIVE` flag | Free list with generation counters | Matches dense `domain_id` addressing and keeps memory flat. |

## Open Questions & Future Decisions

### Deferred
1. Commands whose target tick is older than the rollback window, or in the future.
2. Audio when a replay changes whether a tick emits a sound.
3. Whether a real network transport is in scope, or only local commands with simulated latency.
4. Whether the simulation runs as an `nc-rust` pipeline with a tick handler or as a standalone loop over `nc-core` primitives.

## References

- `docs/high-level-design.md` § `zoo/`
- `docs/intent/libraries/abi/abi-design.md` (profile 2, layout 3, status codes, operator ABI)
- `docs/intent/libraries/state/state-design.md` (live table, A/B commit)
- `docs/intent/libraries/runtime/runtime-design.md` § 4 (TICK, CHECKPOINT)
- `libraries/abi/copybooks/NCSTATE.cpy`, `NCWIRE.cpy`, `NCAUDIO.cpy`
