---
parent: high-level-design
prefix: NC-ZOO
---

# zoo — Murmuration: an Authoritative Integer Simulation Presented by shallot

## 1. Context and Design Philosophy

`zoo/` shows that the primitives behind fraud scoring in `libraries/` can drive an authoritative game simulation, presented as an ambient display. The exhibit is a murmuration over a park: thousands of flocking birds of four species drift, split and merge in the air above a flowered hill, weave around trees, ride a gusting breeze and scatter before a hawk that patrols the park's edge, while a garden of butterflies, dragonflies, fireflies and bees flutters over the flowers below and a camera glides around the flock. The park sits in a wide presentation-only landscape of meadows, forest, a lake and far mountains under a sky with a day and night cycle. It is made to run unattended on a spare monitor, like a screensaver: nothing needs a hand on the mouse, and the HUD and the command keys are a hidden layer for whoever wants to look under the hood. The scene is rendered by the shallot WebGPU engine in a browser. Every mechanism makes one `libraries/` property visible:

| Mechanism | `libraries/` property made visible |
|---|---|
| Three-dimensional flocking computed in wrapping `i32`/`i64` arithmetic with truncating division | Integer determinism (`NC-LIB` cross-cutting rule 4) |
| Entity state (birds, bugs, predators and the trees) held in a `StateTable` of profile 2 `ENTITY` slots, uploaded verbatim to the GPU | Fixed-width, cache-line-aligned canonical layout |
| Commands arriving as layout 3 `ECS_COMMAND` `WireRecord`s through `nc-core` host validation | Ordered validation, poison isolation, DLQ reason codes |
| A 64-tick rollback ring and a time scrub | Bounded pre-allocated memory, byte-identical replay |
| Canonical savepoint images at CHECKPOINT barriers (§7), a live Merkle `state_root` on the HUD, export and import | Domain-separated Merkle integrity, canonical savepoints |
| The same Rust crate built for `wasm32` (browser) and `x86_64` (CLI), compared by digest | Cross-target determinism of one implementation |
| An entity capacity chosen at load, from a few thousand to `65,536` slots, with the tick and frame times recorded per capacity | Memory sized at construction; the cost of a tick is the cost of the state it touches |

Three principles govern the design:

1. **The simulation is authoritative and integer-only.** Every mutation of entity state uses two's-complement integer arithmetic at the declared width, with division truncating toward zero. Floating point appears only on the presentation side (vertex and fragment shaders, audio synthesis, the camera, the landscape, the sky), and nothing computed there is written back.
2. **Entity state is `libraries/` state.** Entities live in an `nc-core` `StateTable` under profile 2 `ENTITY`. The tick, the rollback ring, the savepoint image and the GPU upload all treat it as raw canonical slot bytes. Trees are entities too, so the obstacles the flock avoids are state, and the renderer draws them from the same slot bytes it draws the birds from. Everything beyond the world box (the landscape, the forest, the lake, the sky) is presentation: no entity ever flies there.
3. **The hot loop never allocates and never blocks.** The table, rollback ring, input log, DLQ ring and audio ring are sized at construction; ingesting commands, ticking, rolling back, replaying and draining audio allocate nothing. Only a barrier commit allocates, while it builds its savepoint image. A tick is a pure function of the ingress prefix and runs entirely inside the Rust module, which the page hosts in a Web Worker so that a tick never stalls a frame.

`zoo/` has two parts. `zoo/sim/` is the Rust crate `nc-zoo`: the simulation, its ingress contract, its persistence, a native CLI and a `wasm32` build. `zoo/murmuration/` is the shallot application: it hosts the `wasm32` module, uploads slot bytes, moves the camera, plays audio events, dresses the park and the landscape, runs the sky, and, for whoever presses a key, turns input into commands and shows the HUD. `zoo/sim/` depends only on `libraries/` (`nc-abi`, `nc-core`, `nc-datagen`); headless verification of the exhibit uses shallot's Dawn-backed test entry (`openGpuApp`), which accepts a software adapter; `zoo/murmuration/` depends on `zoo/sim/` and on the shallot engine (`shallot/`, a vendored git submodule). Shallot never encodes a record and never performs state arithmetic.

This design is the owning LLD of the `NC-LIB-ABI` layouts it uses: layout 3 `ECS_COMMAND`, profile 2 `ENTITY` and `NC-AUDIO-EVENT` carry exactly the fields and offsets `NCWIRE.cpy`, `NCSTATE.cpy` and `NCAUDIO.cpy` define, including the third axis (`pos_z_um`, `vel_z_mm_s`, `WRE-POS-Z-UM`, `WRE-VEL-Z-MM-S`, `AE-POS-Z-MM`).

## 2. Components and Data Flow

```
 zoo/murmuration/  (shallot application, TypeScript, browser)
 ┌─ page thread ─────────────────────────────────────────────┐   ┌─ Web Worker ───────────────────────────────────────┐
 │ keys + pointer ──▶ air point ──▶ requests ─────────────────│──▶│ sim server: keys → nz_encode_* ──▶ ingress log     │
 │ every 3rd 60 Hz fixed tick ──▶ "tick" request (≤ 2 in flight)│   │   ──▶ nz_ingest (host validation, gates, log, apply)│
 │ table message ──▶ queue.writeBuffer(slot bytes) ──▶ slots  │◀──│ after each TICK: table copy, flock stats, counts,   │
 │ bird, bug and tree draws read ABI word offsets            │   │   audio events, tick time (one message, transferred)│
 │ camera orbit around the followed flock (no state)         │   │ zoo/sim/ (nc-zoo, Rust, wasm32 module)              │
 │ audio events ──▶ registerClip / play                      │   │   live StateTable (profile 2 ENTITY)                │
 │ HUD (hidden until KeyH): tick, state_root, DLQ, fps, …    │   │   rollback ring (64 × table), DLQ, audio ring       │
 │ park, landscape, sky clock (no state); page module:       │   │   committed image (canonical savepoint)             │
 │   nz_ground_z and nz_gen only (no instance)               │   │ a same-thread channel runs the same server for tests│
 └───────────────────────────────────────────────────────────┘   └────────────────────────────────────────────────────┘
                                                                   the same crate built natively: nc-zoo CLI
                                                                   FileSource ─▶ sim ─▶ dlq.bin, A/B Store (B.a/B.b)
```

| Component | Owns | Never |
|---|---|---|
| `nc-zoo` simulation (`zoo/sim/src/sim.rs`) | the `StateTable`, tick clock, input log, rollback ring, DLQ ring and digest, audio ring, committed image, counters | allocates after construction; reads a float |
| `nc-zoo` rules (`zoo/sim/src/rules.rs`) | the flocking terms of birds, bugs and predators, the ground function, the breeze field, the mood schedule, the hawk's schedule, the integer helpers | reads anything but slot fields, the tick and constants |
| `nc-zoo` ingress encoder (`zoo/sim/src/encode.rs`) | building layout 3 and control records with CRC from plain integers | depends on the simulation state |
| `nc-zoo` CLI (`zoo/sim/src/main.rs`) | file ingress, `out.bin` (always empty), `dlq.bin`, the A/B `Store`, restore and the run report | differs from the module in any simulation step |
| `nc-zoo` wasm ABI (`zoo/sim/src/wasm.rs`) | `extern "C"` exports over module instances | performs simulation logic of its own |
| sim server (`zoo/murmuration/src/host/`) | the one module instance, the ingress log, key actions turned into commands, the scrub, the restore drill, file bytes; runs in the Web Worker or, through the same-thread channel, in the page | touches the DOM or the GPU; writes a slot byte |
| shallot plugin (`zoo/murmuration/src/plugin/`) | input and the air point, the mirror of the server's status, uploads, rendering, the camera, the park, the landscape, the sky, HUD, audio playback, files | writes a slot byte; encodes a record; computes a state value |

## 3. Simulation Tick

### 3.1 Clock, units and the world

The authoritative tick is fixed at 20 Hz: `TICK_MS = 50`, `TICK_NS = 50,000,000`. Positions are micrometers (`i32`), velocities millimeters per second (`i32`), so one tick moves an entity by exactly `vel_mm_s × TICK_MS` micrometers per axis: the integration is an integer product with no division. Tick `t` covers simulation time `[t × TICK_NS, (t + 1) × TICK_NS)`.

The world is the box `[−W, W] × [−W, W] × [0, Z_MAX]` with `W = Z_MAX = 2^24 µm` (16.777 m), `x` and `y` horizontal and `z` the altitude, so every position converts exactly to `f32` on the GPU. The park's ground is the **hill**, an integer function of the horizontal position (§3.5): a dome of height `H_HILL = 2^22 µm` (4.19 m) and radius `R_HILL = 2^23 µm` (8.39 m) centred on the origin, flat at `z = 0` beyond it. The picnic is laid out at the summit. Every stored velocity component lies within `[−VEL_LIMIT, VEL_LIMIT]` with `VEL_LIMIT = 7,200 mm/s` (`2 × VP_MAX`); the gate (§4.3) and the restore check (§7.2) enforce it on every path that writes a velocity from outside the rules, and the rules themselves never exceed it.

`current_tick` is the tick in progress: commands target it, and the `TICK` record for it ends it. Presentation runs at display rate and interpolates between the two most recent uploaded tables (§8.2).

### 3.2 Entity fields, types and species

Profile 2 `ENTITY` (`NCSTATE.cpy` `SS-ENTITY`, `nc_abi::EntityState`):

| Offset | Field | Type | Use |
|---|---|---|---|
| 0, 4 | `pos_x_um`, `pos_y_um` | `i32` | horizontal position, micrometers, within `[−W, W]` |
| 8, 12 | `vel_x_mm_s`, `vel_y_mm_s` | `i32` | horizontal velocity, mm/s, within `[−VEL_LIMIT, VEL_LIMIT]` |
| 16 | `rotation_mrad` | `i32` | heading, milliradians, `iatan2(vel_y, vel_x)` |
| 20 | `health` | `i32` | `> 0` while `ALIVE`; reaching `≤ 0` despawns |
| 24, 26 | `entity_type`, `anim_state` | `u16`, `u16` | `0 BOID`, `1 PREDATOR`, `2 BUG`, `3 TREE`; `anim_state` is the **species** (`0..3` for a boid, bug or tree; `0` or `1` for a predator), chosen by the spawner, read by the rules (§3.4) and the renderer (§8.2) |
| 28 | `state_flags` | `u32` | bit 0 `ALIVE`, bit 1 `SHIELDED` (reserved, always 0), bit 2 `HIT_FLASH`; bits 3..31 always 0 |
| 32 | `owner_player_id` | `u32` | the player allowed to command the entity |
| 36 | `last_ability_tick` | `u32` | the tick of the last `ABILITY` on this entity; `0` when none since its `SPAWN` |
| 40 | `pos_z_um` | `i32` | altitude, micrometers, within `[0, Z_MAX]`; for a tree, the centre of its canopy |
| 44 | `vel_z_mm_s` | `i32` | vertical velocity, mm/s, within `[−VEL_LIMIT, VEL_LIMIT]` |
| 48..63 | reserved | | always zero |

The species:

| Type | `anim_state` | Species | In the rules | In the renderer |
|---|---|---|---|---|
| `BOID` | `0` | starling | `V_CRUISE_S[0] = 1,600 mm/s`, `Z_CRUISE_S[0] = 11 × 2^20 µm` | size `1`, the palette gradient |
| `BOID` | `1` | swift | `2,300 mm/s`, `13 × 2^20 µm` | size `0.8`, long narrow wings, gradient phase `+0.25` |
| `BOID` | `2` | finch | `1,100 mm/s`, `8 × 2^20 µm` (among the canopies) | size `0.7`, gradient phase `+0.5` |
| `BOID` | `3` | gull | `1,300 mm/s`, `12 × 2^20 µm` | size `1.5`, wide wings, gradient phase `+0.75` |
| `PREDATOR` | `0` | hunter | lethal; hunts always | size `3`, the palette's darkest colour |
| `PREDATOR` | `1` | harrier | never catches; hunts in windows of the hawk schedule, soars around the park's rim otherwise | size `2.5`, the darkest colour greyed |
| `BUG` | `0` | butterfly | `V_BUG_S[0] = 500 mm/s` | wide flapping wings, bug palette |
| `BUG` | `1` | dragonfly | `900 mm/s` | long narrow wings, fast shallow flap, iridescent |
| `BUG` | `2` | firefly | `350 mm/s` | tiny, a pulsing glow at night |
| `BUG` | `3` | bee | `700 mm/s` | small, striped, fast flap |
| `TREE` | `0..3` | four tree species | an obstacle (§3.4) | canopy scale and green |

Birds flock with their own species: cohesion and alignment read same-species neighbours, separation reads every neighbour, so four flocks of different sizes and paces share the sky, interleave and part. Bugs keep to the garden: a low altitude band that follows the ground over the hill, within `R_HOME_BUG` of the summit's axis. Predators of either species scatter birds within `R_FLEE`; only a hunter catches. Bugs are not prey and are not counted in the flock statistics (§10).

Slot `k` is entity `k`; `slot_count` (the entity capacity, `1 ..= 65,536`) is fixed at construction; the exhibit's default is `8,192` (`chunk_count = 8`, a 512 KiB table, a 32 MiB ring) and its largest `65,536` (a 4 MiB table, a 256 MiB ring). A dead entity keeps its slot with `ALIVE = 0` and its last field values, which still satisfy the field bounds above; `SPAWN` into a dead slot overwrites every field. Slots `0 … STATIC_SLOTS − 1` (`STATIC_SLOTS = 64`) are the **static region**: `TREE` entities live there and the mobile types (`BOID`, `PREDATOR`, `BUG`) live at slots `≥ STATIC_SLOTS`; the gate enforces it (§4.3), so at most 64 trees exist and the tree instance set (§8.2) sees every one. A tree is a static entity: the rules never move it and the gate admits it only with zero velocity. A tree is an obstacle as the rules define it (§3.4): the sphere of radius `R_TREE` around its canopy centre `(pos_x, pos_y, pos_z)` and the horizontal column of radius `R_TRUNK_AVOID` below that centre; the renderer draws a trunk reaching `T_TRUNK + R_CANOPY` below the canopy centre and a canopy of radius `R_CANOPY`.

### 3.3 Tick procedure

`tick(t)` is the procedure that turns the table of tick `t` after its commands into the table at the start of tick `t + 1`. It is run live when the `TICK` record with `sequence_id = current_tick` is accepted (then `t = current_tick`), and again during replay (§5) with `t` taken from the replay cursor. Its steps:

1. Clear `HIT_FLASH` on every alive entity (a dead entity keeps its last flags).
2. Rebuild the scratch spatial structures: for every alive `BOID`, its cell `(cx, cy, cz) = ((pos_x + W) >> 20, (pos_y + W) >> 20, pos_z >> 20)` clamped to `0..31`, `0..31`, `0..15`, and the cell index `(cz × 32 + cy) × 32 + cx`; a counting sort by cell index lists the boids of each cell in ascending slot order (the **boid grid**). The same for every alive `BUG` into a second grid of the same shape (the **bug grid**). For every alive `TREE`, the horizontal cell `(cx, cy)` and the index `cy × 32 + cx` of a horizontal grid, again counting-sorted in ascending slot order. The alive `PREDATOR` slot list is rebuilt in ascending slot order. These structures are scratch for this procedure only; nothing else reads them.
3. Steer and integrate every alive `BOID`, `PREDATOR` and `BUG` in ascending slot order (§3.4), reading positions and velocities from a copy of the table taken after step 1, so the order of updates cannot influence the result. `TREE` entities keep their position and heading and have their velocity forced to `(0, 0, 0)`.
4. Resolve catches on the integrated positions of both parties: for every alive `BOID` in ascending slot order, for every alive **hunter** (`PREDATOR` with `anim_state = 0`) in ascending slot order, if `|p_boid − p_predator|² < R_CATCH²` (three-dimensional) then `health −= 1` (once per such predator) and set `HIT_FLASH`; after the loop, every decremented boid whose `health ≤ 0` is despawned (`ALIVE` cleared) in ascending slot order and, in a live tick, emits audio patch `1 POP` at its position. A harrier (`anim_state = 1`) takes no part.
5. Copy the table into rollback ring slot `(t + 1) mod 64` (§5). In a live tick, `current_tick` becomes `t + 1`; a replayed tick leaves `current_tick` unchanged.

### 3.4 Flocking rules

All quantities below are `i64` intermediates over `i32` fields and three-component vectors unless a term names an axis; `/` is truncating division toward zero; `×` is wrapping multiplication (no intermediate exceeds `2^56` for positions within the world and velocities within `VEL_LIMIT`). `isqrt`, `iatan2`, `wander`, `ground`, `tri`, `gust`, `breeze` and the sine table are defined in §3.5; the mood gains `K_COH(t)`, `K_SEP(t)`, `K_ALI(t)` are defined at the end of this section. A radius test written `d² < R²` is strict; the neighbour test `d² ≤ CELL²` is inclusive. Grid cells outside the grid on any axis are skipped. `s` names an entity's species (`anim_state & 3`).

| Constant | Value | Meaning |
|---|---|---|
| `W`, `Z_MAX` | `2^24 µm` each | horizontal half-extent; ceiling |
| `STATIC_SLOTS` | `64` | slots `0..63`: the static region for trees |
| `N_TREES` | `28` | trees the genesis plants |
| `MAX_COMMANDS_PER_TICK` | `256` | input-log bucket capacity (§5) |
| `CELL` | `2^20 µm` | grid cell and neighbour radius |
| `K_NBR`, `K_PREY` | `24`, `64` | neighbours counted per boid or bug, prey counted per predator (scan rule below) |
| `R_SEP`, `R_SEP_BUG` | `2^18 µm`, `2^17 µm` | separation radii of birds and of bugs |
| `R_FLEE` | `3 × 2^20 µm` | predator avoidance radius |
| `R_HUNT` | `6 × 2^20 µm` | predator perception radius |
| `R_CATCH` | `2^17 µm` | catch radius |
| `R_PULSE` | `4 × 2^20 µm` | `ABILITY` pulse radius |
| `R_CANOPY`, `T_TRUNK` | `2^21 µm`, `2^21 µm` | a tree's canopy radius and trunk height (genesis placement and rendering only) |
| `R_TREE` | `3 × 2^20 µm` | canopy avoidance radius (measured from the canopy centre) |
| `R_TRUNK_AVOID` | `2^20 µm` | trunk avoidance radius (horizontal) |
| `MARGIN` | `2^21 µm` | wall-avoidance margin (horizontal walls and the ceiling) |
| `Z_MARGIN`, `Z_MARGIN_BUG` | `2 × 2^20 µm`, `2^19 µm` | clearance kept above the ground by birds and predators, and by bugs |
| `Z_CRUISE_S` | `11, 13, 8, 12 × 2^20 µm` | preferred cruising altitude per bird species; `Z_CRUISE = Z_CRUISE_S[0]` is the predators' |
| `Z_BUG` | `3 × 2^19 µm` | the bugs' preferred height above the ground below them |
| `Z_AIR` | `8 × 2^20 µm` | altitude of the pointer's air plane (§8.3) |
| `R_HOME`, `R_HOME_BUG` | `8 × 2^20 µm`, `2^23 µm` | horizontal radius of the park's airspace for birds and predators, and of the garden for bugs: the home term is zero inside it |
| `R_RING` | `12 × 2^20 µm` | the rim the harrier soars around between hunts |
| `H_HILL`, `R_HILL` | `2^22 µm`, `2^23 µm` | hill height and radius |
| `V_MIN`, `V_MAX` | `800`, `3,000 mm/s` | bird speed clamps |
| `V_CRUISE_S` | `1,600, 2,300, 1,100, 1,300 mm/s` | the bird speed the speed control relaxes toward, per species; `V_CRUISE = V_CRUISE_S[0]` |
| `VP_MIN`, `VP_MAX` | `1,200`, `3,600 mm/s` | predator speed clamps |
| `VB_MIN`, `VB_MAX` | `150`, `1,500 mm/s` | bug speed clamps |
| `V_BUG_S` | `500, 900, 350, 700 mm/s` | the bug cruise speed per species |
| `VEL_LIMIT` | `7,200 mm/s` | bound on every stored velocity component |
| `DV_MAX`, `DV_MAX_BUG` | `150`, `120 mm/s` | per-component steering clamp per tick for birds and predators, and for bugs |
| `K_COH` | `3 … 12` (mood) | bird cohesion gain over `65536` |
| `K_SEP` | `40 … 128` (mood) | bird separation gain over `65536` |
| `K_ALI` | `32 … 128` (mood) | bird alignment gain over `1024` |
| `K_SPEED` | `64` | speed-control gain over `1024` (birds and bugs) |
| `G_LIFT` | `16 mm/s` | the lift term's scale per tick (birds) |
| `K_FLEE`, `K_HUNT`, `K_WALL`, `K_PULSE` | `64`, `24`, `32`, `96` | gains over `65536` |
| `K_TREE`, `K_GROUND`, `K_CRUISE`, `K_HOME` | `320`, `96`, `1`, `8` | gains over `65536` |
| `K_COH_BUG`, `K_SEP_BUG`, `K_BUG_CRUISE` | `2`, `64`, `4` | bug gains over `65536` |
| `V_TAN` | `30 mm/s` | the harrier's tangential push per tick while soaring |
| `B_XY`, `B_Z` | `40`, `20 mm/s` | breeze amplitudes per tick, horizontal and vertical, at a gust level of 1 |
| `WANDER`, `WANDER_BUG` | `40`, `80 mm/s` | wander amplitude per component |
| `KNOT`, `KNOT_BUG` | `32`, `16` ticks | wander knot spacing |
| `ABILITY_COOLDOWN` | `20` ticks | between `ABILITY` commands on one entity |
| `P_COH`, `P_SEP`, `P_ALI` | `2,999`, `4,201`, `5,399` ticks | mood periods (primes) |
| `P_BX`, `P_BY`, `P_BZ` | `1,201`, `1,601`, `2,003` ticks | breeze drift periods (primes) |
| `P_GUST` | `9,001` ticks | gust period (prime) |
| `P_HAWK`, `HUNT_LEVEL` | `6,007` ticks (prime), `768` | the hawk schedule: the harrier hunts while `tri(t, P_HAWK) ≥ HUNT_LEVEL` |

**Neighbour scan.** An entity `i` of a gridded type at tick `t` has as candidates the entities of its own grid in the 27 cells of the 3 × 3 × 3 block around its cell (cells outside the grid skipped), visited in ascending cell index starting from the `i mod 27`-th of them and wrapping, and within a cell in ascending slot order starting from the `i mod count`-th and wrapping; a **hit** is a candidate `j ≠ i` with `d² = |p_j − p|² ≤ CELL²`; the scan stops at the `K_NBR`-th hit. The start of the scan depends on the entity alone, so a boid's sample of a dense cell changes only when the cell's population changes: a sample that rotated with the tick would hand each dense boid a different neighbour set every tick and make its steering jump. Different boids of one cell start at different offsets, so no member of a dense cell is seen by everyone.

**Boid** `i` at `p` with velocity `v`, species `s`, at tick `t`. Its neighbours are the hits of its scan of the boid grid; `n` counts them, `n_s` counts the hits of species `s`, `Σ_s p` and `Σ_s v` sum the positions and velocities of those same-species hits, and the separation sum runs over all hits.

- `dv_coh = (Σ_s p / n_s − p) × K_COH(t) / 65536` when `n_s > 0`, else `0`.
- `dv_ali = (Σ_s v / n_s − v) × K_ALI(t) / 1024` when `n_s > 0`, else `0`.
- `dv_sep = sep × K_SEP(t) / 65536`, where `sep = Σ_{j: d² < R_SEP²} ((p − p_j) × (R_SEP − d)) / d` with `d = isqrt(d²)`, and a coincident neighbour (`d = 0`) contributes `(R_SEP, 0, 0)`.
- `dv_flee = flee × K_FLEE / 65536`, where `flee = Σ_{predators q: d² < R_FLEE²} ((p − q) × (R_FLEE − d)) / R_FLEE` over the predator list (both predator species), `d = isqrt(d²)`.
- `dv_tree = avoid × K_TREE / 65536`, where, over the alive trees `τ` in the 7 × 7 horizontal cells around `i`'s horizontal cell (cell-index then slot order), with `d_h² = (p_x − τ_x)² + (p_y − τ_y)²` and `d² = d_h² + (p_z − τ_z)²`: a canopy within reach (`d² < R_TREE²`) adds `((p − τ) × (R_TREE − d)) / d` with `d = isqrt(d²)` (coincident: `(R_TREE, 0, 0)`), and a trunk within reach (`d_h² < R_TRUNK_AVOID²` and `p_z < τ_z`) adds, to the horizontal components only, `((p_xy − τ_xy) × (R_TRUNK_AVOID − d_h)) / d_h` with `d_h = isqrt(d_h²)` (coincident: `(R_TRUNK_AVOID, 0)`).
- `dv_ground`, vertical only: with `g = ground(p_x, p_y)`, `+((g + Z_MARGIN) − p_z) × K_GROUND / 65536` if `p_z < g + Z_MARGIN`, else `0`.
- `dv_cruise`, vertical only: `(Z_CRUISE_S[s] − p_z) × K_CRUISE / 65536`.
- `dv_breeze = breeze(t, p)` (§3.5).
- `dv_home`, horizontal only: with `r² = p_x² + p_y²`, `0` if `r² ≤ R_HOME²`; else, with `r = isqrt(r²)`, per horizontal axis `a`: `((−p_a × (r − R_HOME)) / r) × K_HOME / 65536`.
- `dv_speed`: with `σ = isqrt(v_x² + v_y² + v_z²)`, `0` if `σ = 0`; else per component `((v_a × (V_CRUISE_S[s] − σ)) / σ) × K_SPEED / 1024`.
- `dv_lift`, vertical only: `(G_LIFT × σ) / V_CRUISE_S[s] − G_LIFT` with the same `σ`: a bird faster than its cruise speed climbs and a slower one sinks, and with the speed control this makes the long shallow swoops of a gliding flock (a dip gathers speed, the speed carries into a climb, the climb bleeds it off).
- `dv_wall` (the only wall term; the vertical clause below is the ceiling): per horizontal axis `a`, `+(E − p_a) × K_WALL / 65536` if `p_a > E`, `+(−E − p_a) × K_WALL / 65536` if `p_a < −E`, with `E = W − MARGIN`; vertically `+((Z_MAX − MARGIN) − p_z) × K_WALL / 65536` if `p_z > Z_MAX − MARGIN`; else `0`.
- `dv_wander = wander(t, i, WANDER, KNOT)` (§3.5).
- `dv = clamp(Σ of the terms above, −DV_MAX, DV_MAX)` per component, then `v' = v + dv`, then the speed clamp: with `s² = v'_x² + v'_y² + v'_z²`, if `s² > V_MAX²` then `v' = v' × V_MAX / isqrt(s²)` per component; else if `s² = 0` then `v' = (V_MIN, 0, 0)`; else if `s² < V_MIN²` then `v' = v' × V_MIN / isqrt(s²)`. The result has `|v'_a| ≤ V_MAX` per component (the vector norm can exceed `V_MAX` by less than 1 mm/s through truncation).
- Integrate per axis: `p' = p + v' × TICK_MS`; horizontally, if `p'_a > W` then `p'_a = W, v'_a = −|v'_a|`, if `p'_a < −W` then `p'_a = −W, v'_a = |v'_a|`; vertically, if `p'_z > Z_MAX` then `p'_z = Z_MAX, v'_z = −|v'_z|`, and if `p'_z < ground(p'_x, p'_y)` (which covers `p'_z < 0`) then `p'_z = ground(p'_x, p'_y), v'_z = |v'_z|`: the hill is a hard floor.
- `rotation_mrad = iatan2(v'_y, v'_x)` (purely vertical flight reads as heading `0`).

The clamp `DV_MAX = 150 mm/s` per tick (`3 m/s²`) is what makes a turn a curve: at cruise speed a bird needs a second and a half to reverse, so every response, to a neighbour, a tree, a hawk, is a bank rather than a flick.

**Predator** `q` at slot `i` with species `s`: its prey are the first `K_PREY` alive boids with `d² < R_HUNT²` met by its scan of the 13 × 13 × 13 cells of the boid grid around its cell (start `i mod 2197`, wrapping, same within-cell rule, stop at the `K_PREY`-th hit), `n` and `Σp` as above; `dv_hunt = (Σp / n − q) × K_HUNT / 65536` when `n > 0`. A **hunter** (`s = 0`) steers by `dv = clamp(dv_hunt + dv_tree + dv_ground + dv_cruise + dv_home + dv_wall + dv_wander, −DV_MAX, DV_MAX)` per component, with `dv_cruise` toward `Z_CRUISE` and `dv_wander = wander(t, i, WANDER, KNOT)` (no breeze, no speed control, no lift: a predator sets its own pace). A **harrier** (`s = 1`) steers the same way while the hawk schedule says it hunts, `tri(t, P_HAWK) ≥ HUNT_LEVEL` (a quarter of every `P_HAWK` period, about 75 s in every 5 min), and otherwise soars: `dv_hunt` and `dv_home` are replaced by the **rim term**, horizontal, with `r = isqrt(p_x² + p_y²)`: `0` when `r = 0`, else per horizontal axis `a` the pull `((p_a × (R_RING − r)) / r) × K_HOME / 65536` toward the rim circle plus the tangential push `(−p_y × V_TAN / r, p_x × V_TAN / r)`, so it circles the park at the rim, out of the flock's way, until its next pass. The speed clamp uses `VP_MIN` in place of `V_MIN` throughout, including the zero-speed fallback `(VP_MIN, 0, 0)`, and `VP_MAX` in place of `V_MAX`; integration, walls and heading as for boids.

**Bug** `b` at slot `i` with species `s`: its neighbours are the hits of its scan of the bug grid, `n_s`, `Σ_s p` over same-species hits, the separation sum over all hits.

- `dv_coh = (Σ_s p / n_s − p) × K_COH_BUG / 65536` when `n_s > 0`.
- `dv_sep = sep × K_SEP_BUG / 65536` with `sep` as for boids but with `R_SEP_BUG`.
- `dv_tree` as for boids.
- `dv_ground`, vertical only, as for boids with `Z_MARGIN_BUG` in place of `Z_MARGIN`.
- `dv_cruise`, vertical only: `((ground(p_x, p_y) + Z_BUG) − p_z) × K_BUG_CRUISE / 65536`: bugs follow the ground over the hill.
- `dv_breeze = breeze(t, p) / 2` per component.
- `dv_home` as for boids with `R_HOME_BUG` in place of `R_HOME`.
- `dv_speed` as for boids with `V_BUG_S[s]` in place of `V_CRUISE_S[s]`.
- `dv_wall` as for boids.
- `dv_wander = wander(t, i, WANDER_BUG, KNOT_BUG)`.
- `dv = clamp(Σ, −DV_MAX_BUG, DV_MAX_BUG)` per component; the speed clamp with `VB_MIN`, `VB_MAX` (zero-speed fallback `(VB_MIN, 0, 0)`); integration, walls and heading as for boids.

No bug term reads a bird or a predator, and no bird or predator term reads a bug.

**Tree**: velocity is forced to `(0, 0, 0)`; position and heading do not change.

**Mood.** Three gains breathe slowly and independently so the flocks alternately tighten, spread and align: `K_COH(t) = 3 + (9 × tri(t, P_COH)) / 1024`, `K_SEP(t) = 40 + (88 × tri(t, P_SEP)) / 1024`, `K_ALI(t) = 32 + (96 × tri(t, P_ALI)) / 1024`, with `tri` the integer triangle wave of §3.5. The periods are two and a half to four and a half minutes; a gain moves by one unit every few seconds, a step too small to see, so a mood turns over slower than a viewer notices. The three mood periods, the three breeze periods, the gust period and the hawk period are primes, so the pattern they form repeats only after their product.

**Breeze.** The breeze is a travelling shear field: a boid's push depends on where it is, with a wavelength of `8.4 m` (`2^23 µm`) per axis, and the pattern drifts one wavelength per breeze period (one to two minutes). Its strength gusts between half and one and a half times `B_XY`, `B_Z` over the gust period (seven and a half minutes). Different parts of a flock are pushed differently, so a flock stretches, folds and sheds groups, and groups that drift within a cell of each other merge again. The breeze is what keeps the murmuration evolving without a predator; the amplitudes are a fraction of the alignment's hold on a bird, so a flock bends rather than scatters.

**Home and speed.** The home term is a soft circular fence around the park's airspace (the genesis scatters birds over the inner 80 % of the park, so the first seconds of a run are the flocks gathering in from the meadow's edge): zero within `R_HOME` of the summit's vertical axis, a horizontal pull toward that axis growing linearly beyond it, so a flock that flies out over the meadow's edge turns back long before the wall term and never settles in a corner. The speed control relaxes every bird toward its species' cruise speed, so a flock keeps a walking pace instead of sitting at the clamps: the inside of a dense group neither stalls at `V_MIN` nor jitters at `V_MAX`. The alignment range of `32 … 128` is deliberately low: alignment is the force that lets a dense group stay dense (it cancels the relative motion separation creates), and this range is where separation wins often enough to keep the spacing at a decimetre or more. The flock-shape harness of §9 (seed `7`, 4,096 birds) is the measure of all of this: the rules above hold the birds in a few groups of changing shape over a five-minute run with a nearest-neighbour spacing around a decimetre and a mean per-tick heading change of a few degrees, while a steering clamp of `600 mm/s` and a tick-rotated neighbour sample make the inside of a dense group jitter, and a spring toward a single wandering point collapses the birds into one ball half a metre across within 150 ticks.

### 3.5 Integer helpers

- `isqrt(n)` for `n ≥ 0` is `floor(√n)`: `isqrt(0) = 0`; otherwise integer Newton iteration from `1 << ((bit_length(n) + 1) / 2)` until the iterate stops decreasing.
- `iatan2(y, x)` in milliradians, range `[−3142, 3142]`: if `x = y = 0` return `0`; `ax = |x|`, `ay = |y|`; `t = (min(ax, ay) × 1024) / max(ax, ay)`; `a = (t × 785) / 1024 + (273 × t × (1024 − t)) / 1,048,576`; if `ay > ax` then `a = 1571 − a`; if `x < 0` then `a = 3142 − a`; if `y < 0` then `a = −a`.
- `wander_raw(k, i, A)`: `h = splitmix64_once((k << 32) ^ i)` (`nc_datagen::splitmix64_once`: one SplitMix64 step from state `(k << 32) ^ i`); `w_x = (h & 0xFFFF) mod (2A + 1) − A`, `w_y = ((h >> 16) & 0xFFFF) mod (2A + 1) − A`, `w_z = ((h >> 32) & 0xFFFF) mod (2A + 1) − A`, all as `i64`.
- `wander(t, i, A, KNOT)`: with `k = t / KNOT` and `f = t mod KNOT`, per component `(wander_raw(k, i, A) × (KNOT − f) + wander_raw(k + 1, i, A) × f) / KNOT`: a push that drifts from one knot value to the next over `KNOT` ticks, so an individual's whim lasts a second or two and bends its path instead of shaking it. Different entities have unrelated knots.
- `ground(x, y)`: with `q = (x² + y²) >> 16` (`i64`): `0` if `q ≥ R_HILL² >> 16` (`2^30`), else `H_HILL − (H_HILL × q) / 2^30`. The hill is a paraboloid dome; the formula's intermediates stay below `2^53`.
- `SIN[k]` for `k = 0..255` is the table `round(1024 × sin(2πk / 256))` of integer constants (`SIN[0] = 0`, `SIN[64] = 1024`, `SIN[128] = 0`, `SIN[192] = −1024`), committed as literals in `zoo/sim/src/rules.rs`; `sin1024(u) = SIN[u mod 256]` for any `u ≥ 0`.
- `tri(t, P)` for a period `P > 0`: `u = (t × 1024 / P) mod 1024`; result `2u` if `u < 512`, else `2048 − 2u` (range `0..1024`).
- `gust(t) = 512 + tri(t, P_GUST)` (range `512..1536`, over `1024`).
- `breeze(t, p)`: with `u_x = (p_x + W) >> 16` and `u_y = (p_y + W) >> 16` (both in `0 … 512` for a position inside the world, in units of `2^16 µm`), the vector `((B_XY × gust(t) × sin1024(2 × u_y + t × 256 / P_BX)) / 2^20, (B_XY × gust(t) × sin1024(2 × u_x + 64 + t × 256 / P_BY)) / 2^20, (B_Z × gust(t) × sin1024(u_x + u_y + t × 256 / P_BZ)) / 2^20)`, where `t × 256 / P` is the truncating integer quotient taken before the sum, the table index is the sum reduced `mod 256`, and the product is formed before the one division. The horizontal components are each a sine of the other horizontal coordinate (a shear), the vertical one a sine of the diagonal; each pattern drifts one wavelength per period.

### 3.6 Determinism rules

- No floating-point value is read or written by `nc-zoo`; the sine table is integer constants.
- Iteration over entities is always in ascending slot order; grid cells are visited in ascending cell index; neighbour caps count the first entries in that order from a start that depends on the entity alone; no hash map or other order-unstable container is used.
- `tick(t)` reads positions and velocities from a copy of the table taken after step 1, so the result does not depend on the update order within step 3.
- Arithmetic is `i64` with wrapping semantics and truncating division; results are stored to `i32` fields after the clamps above, which keep them in range. Tick arithmetic is `u64` with saturating subtraction wherever a lower bound is formed (`current_tick − 63` is `0` for ticks below 63).
- The same source compiles for `x86_64` and `wasm32-unknown-unknown` without `cfg`-dependent simulation code; §9 verifies the two builds by digest.

## 4. Ingress Contract

### 4.1 Record kinds

The simulation consumes a stream of 128-byte `WireRecord`s in ingress order, exactly as an `nc-rust` pipeline would (`NC-LIB-ABI` §3–§5). `ingress_index` is the 0-based position of the record being processed in that stream; between records it reads as the number of records consumed so far.

| Record | `status_flag` | Fields |
|---|---|---|
| Command | `0x01 NORMAL` | `layout_id = 3`; `domain_id` = subject entity; `category_code` = command kind (`1..6`, `NCWIRE.cpy` `WRE-CMD-*`); `primary_value` = `(pos_x_um, pos_y_um)` pair; `secondary_value` = `(vel_x_mm_s, vel_y_mm_s)` pair; payload `EcsCommandPayload { target_tick, player_id, target_entity, amount, entity_type, anim_state, pos_z_um, vel_z_mm_s }` with reserved payload bytes `32..63` zero |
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
- **Shape.** `category_code ∈ 1..6`; `target_entity < slot_count`; payload bytes `32..63` zero; the pairs, `pos_z_um`, `vel_z_mm_s`, `amount`, `entity_type` and `anim_state` zero where the command does not use them (table in §4.4); for `SPAWN`: `entity_type ∈ {0, 1, 2, 3}`, `anim_state ≤ 3` (`≤ 1` for a `PREDATOR`), `amount > 0`, horizontal position within `[−W, W]²` and `0 ≤ pos_z_um ≤ Z_MAX`, `domain_id < STATIC_SLOTS` for a `TREE` and `domain_id ≥ STATIC_SLOTS` for a mobile type, zero velocity for a `TREE`; for `SPAWN` and `SET_VELOCITY`: all three velocity components within `[−VEL_LIMIT, VEL_LIMIT]`; for `DAMAGE`: `amount > 0`; for `SET_ROTATION`: `−3142 ≤ amount ≤ 3142`.
- **Subject and target.** `SPAWN` requires slot `domain_id` not `ALIVE` and `target_entity = domain_id`. Every other command requires `domain_id` `ALIVE` with `owner_player_id = player_id`; `SET_VELOCITY`, `DESPAWN` and `SET_ROTATION` require `target_entity = domain_id`; `SET_VELOCITY` and `SET_ROTATION` require the subject to be a mobile type (`DAMAGE`, `DESPAWN` and `ABILITY` may name static entities); `DAMAGE` and `ABILITY` require `target_entity` `ALIVE`; `ABILITY` requires `last_ability_tick(domain_id) = 0` or `target_tick ≥ last_ability_tick(domain_id) + ABILITY_COOLDOWN` (an `ABILITY` at tick `0` leaves the sentinel `0`, so one extra pulse is possible in the first `ABILITY_COOLDOWN` ticks of a run; accepted).
- **Bucket capacity.** The input-log bucket of `target_tick` holds fewer than `MAX_COMMANDS_PER_TICK` records (§5).

Gate conditions that read the table are evaluated against the live table at ingest, so a gate decision is a deterministic function of the ingress prefix.

### 4.4 Command semantics

A command that passes the gate is **logged** in the input-log bucket of its `target_tick` in ingress order (§5) and **applied**: immediately when `target_tick = current_tick`, or through rollback and replay when `target_tick < current_tick`. Application is a total function of the slot bytes so that replay never fails: a command whose subject or target is not `ALIVE` at application time does nothing, except `SPAWN`, which always writes its slot (a late `SPAWN` may therefore overwrite an entity that the rewritten history had alive; the gate accepted it against the live table). Audio is emitted only by the immediate application of a command with `target_tick = current_tick`; a late command and every replay emit none. Replayed applications are subject only to the `ALIVE` conditions above and re-evaluate no gate check (gate checks are evaluated once, against the live table at ingest, whatever the `target_tick`).

| Kind | Fields that must be zero | Application | Audio |
|---|---|---|---|
| `1 SPAWN` | — | `pos ← (primary pair, pos_z_um)`, `vel ← (secondary pair, vel_z_mm_s)`, `rotation ← iatan2(vel_y, vel_x)`, `health ← amount`, `entity_type`, `anim_state` from the payload, `state_flags ← ALIVE`, `owner_player_id ← player_id`, `last_ability_tick ← 0`, reserved bytes zero | `4 ROAR` for a predator of either species, none for a boid, a bug or a tree |
| `2 SET_VELOCITY` | primary pair, `pos_z_um`, `amount`, `entity_type`, `anim_state` | `vel ← (secondary pair, vel_z_mm_s)` | — |
| `3 DAMAGE` | both pairs, `pos_z_um`, `vel_z_mm_s`, `entity_type`, `anim_state` | `health(target) −= amount` (wrapping); set `HIT_FLASH(target)`; if `health ≤ 0` clear `ALIVE(target)` | `1 POP` at the target when it dies |
| `4 DESPAWN` | both pairs, `pos_z_um`, `vel_z_mm_s`, `amount`, `entity_type`, `anim_state` | clear `ALIVE` | `3 BLIP` |
| `5 ABILITY` | both pairs, `pos_z_um`, `vel_z_mm_s`, `amount`, `entity_type`, `anim_state` | for every alive boid `b` with `|p_b − p_target|² < R_PULSE²` (three-dimensional), scanning the whole live table in ascending slot order: `vel_b += (p_b − p_target) × K_PULSE / 65536`, each component then clamped to `[−VEL_LIMIT, VEL_LIMIT]`; `last_ability_tick(domain_id) ← target_tick` | `2 WHOOSH` at the target |
| `6 SET_ROTATION` | both pairs, `pos_z_um`, `vel_z_mm_s`, `entity_type`, `anim_state` | `rotation_mrad ← amount` | — |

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

No audio is emitted in steps 3 and 4. A barrier modifies neither the ring nor the log. Because every step is an integer function of the snapshot and the logged commands, a late command yields the same table as if it had arrived in time (for commands of one tick, in their relative arrival order), and the window's lower bound at `last_barrier_tick` means a restored run (whose ring starts at the barrier) accepts and rejects exactly the same commands as an uninterrupted one. A 63-tick replay of the default flock is the worst-case stall; in the Web Worker it delays the next table by that much and stalls no frame.

## 6. Audio Events

Audio-worthy events produce one 32-byte `NC-AUDIO-EVENT` (`NCAUDIO.cpy`, `nc_abi::AudioEvent`): `tick_id` = the tick producing it (`t` for `tick(t)`, `current_tick` for a command applied at ingest), `pos_x_mm`, `pos_y_mm`, `pos_z_mm` = the source position in millimeters (`pos_um / 1000`, truncating), `sound_patch_id` and source entity: `1 POP` for every entity whose `ALIVE` bit is cleared by a catch or by `DAMAGE` (source: that entity), `2 WHOOSH` for `ABILITY` (source: `target_entity`), `3 BLIP` for `DESPAWN` (source: the despawned entity), `4 ROAR` for a predator `SPAWN` (source: the spawned entity); patch `5` is unassigned; `pitch_offset_cents = (source_entity_id × 37) mod 401 − 200`, `gain_milli_db = 0`, `flags = SPATIAL (bit 1)`, `source_entity_id`.

The audio ring is single-producer single-consumer with power-of-two capacity `1,024`; the simulation writes, the presentation drains through `nz_audio_drain`. On a full ring the producer drops the new event and increments `audio_dropped`; the native CLI has no consumer, so its events are dropped and counted the same way. Only live work emits: a live `tick(current_tick)` and the immediate application of a command at ingest. Rollback replay (§5 steps 3–4) emits nothing, so no event is ever heard twice.

## 7. Persistence

### 7.1 Barriers and images

A `CHECKPOINT` that passes validation and the clock gate commits epoch `sequence_id` with the header fields `ingress_record_offset = ingress_index + 1` (records consumed through the barrier), `egress_record_offset = 0`, `dlq_record_offset = dlq_count`, `barrier_timestamp_ns = timestamp_ns`, `profile_id = 2`, and the table's Merkle `state_root`. `last_barrier_tick ← current_tick`.

- **Native (`nc-zoo run`)**: the commit goes through the `nc-core` A/B `Store` (`B.a` / `B.b`, dirty pages, header-last `fdatasync`), with the whole table marked dirty at every barrier (ticks touch every alive slot), after `out.bin` and `dlq.bin` are pushed and synced, as the runtime LLD §4 prescribes.
- **Browser (module)**: the commit builds the canonical savepoint image in memory (`nc_core::savepoint::image`: header page, slot region, Merkle trailer, 4 KiB padding) and keeps it as the **committed image**, replacing the previous one. The sim server copies it out (`nz_image_ptr`, `nz_image_len`) for download and for the restore drill (§8.7). Only one image is kept: A/B alternation protects a file against a crash during a write, and browser memory offers no such crash to protect against.

### 7.2 Restore

Restore (native startup from `B.a`/`B.b`; browser `nz_restore(image)`) runs the full `NC-LIB-STATE` §6 step 3 validation (`validate_bytes`), then the zoo checks, in this order with the first failure deciding: `slot_count` and `profile_id = 2` must match the configuration (`NC-E-SAVEPOINT-CONFIG`, exit 78 natively); `barrier_timestamp_ns` must be a multiple of `TICK_NS`, then every slot must satisfy the profile 2 field bounds of §3.2 (horizontal position within `[−W, W]`, altitude within `[0, Z_MAX]`, every velocity component within `VEL_LIMIT`, `health > 0` when `ALIVE`, `entity_type ∈ {0, 1, 2, 3}`, `anim_state ≤ 3` and `≤ 1` for a `PREDATOR`, `state_flags` bits other than 0 and 2 clear, bytes `48..63` zero; `rotation_mrad` is not bounded because the rules never read it), otherwise `NC-E-SAVEPOINT-INVALID` (exit 65). It then loads the slot region into the live table and sets `current_tick = barrier_timestamp_ns / TICK_NS`, `last_barrier_tick = current_tick`, `ingress_index = ingress_record_offset` (the next record consumed has that index), the last committed epoch to `epoch_id`, `dlq_count = dlq_record_offset`, an empty DLQ ring and a fresh `dlq_digest`, an empty input log, an empty audio ring with `audio_dropped = 0`, ring slot `current_tick mod 64 ← table`, the loaded image as the committed image, and the stopped state (after an `END_OF_STREAM`) cleared. The native CLI then applies `nc-core`'s ingress and sink checks (`restore::check_ingress`, `restore::prepare_sinks`): the ingress file must hold the matching `CHECKPOINT` at `ingress_record_offset − 1`, reading resumes after it, and `out.bin` and `dlq.bin` are truncated to their recorded offsets. The rollback ring and input log are not persisted; the window's lower bound (§4.3) makes that invisible to the replayed stream.

### 7.3 Export and import

The committed image at epoch `E` is byte-identical to the `savepoint export` of the native `nc-zoo run` over the same ingress prefix, so `nc-rust savepoint verify` and `inspect` accept a file downloaded from the browser, and `nc-zoo run` restores from it when its `--in` and `--dlq` files are consistent with the header (`nc-core`'s restore checks: the matching `CHECKPOINT` at `ingress_record_offset − 1`, at least `dlq_record_offset` DLQ records), which the exhibit's ingress-log download replayed natively provides. The browser imports any valid image of matching `slot_count` through `nz_restore`.

### 7.4 Native CLI contract

`nc-zoo run --in PATH --out PATH --dlq PATH --savepoint BASE --slots N [--stop-at-epoch E]` follows the `NC-LIB-RT` §7 contract: the same error precedence (usage 64, input missing 66, sink parent missing 74, configuration 78, savepoint invalid or input mismatch 65, I/O 74), `NC-E-INVARIANT` (70) for an internal contradiction, exit `0` on `END_OF_STREAM`, end of input or the stop epoch, and one JSON stop line on stderr: `{"code","records_in","records_dlq","records_control","epochs_committed","last_epoch","last_tick","state_root","stop","elapsed_ns"}` with the `NC-LIB-RT` §7 counter meanings (`records_in` counts every consumed record including control records; `records_control` counts accepted `TICK`, `CHECKPOINT` and `END_OF_STREAM` records), where `last_tick` is `current_tick` at the stop and `state_root` is the hexadecimal Merkle root of the live table. `nc-zoo gen` (§9) and `nc-zoo layout-json` (§10) are the other subcommands.

## 8. Presentation (shallot)

### 8.1 The sim server, the channel and the plugin's schedule

Shallot vocabulary used below: a *plugin* registers components and *systems*; systems run in the groups `setup` (once per frame, first), `fixed` (zero to four exact 60 Hz ticks per frame; `fixedTick` counts them from 1, `fixedAlpha ∈ [0, 1)` is the leftover fraction), `simulation` (once per frame, after the fixed ticks) and `draw`; `Devices` is the input resource; `viewportToWorld` turns a pointer position into a camera ray; `cullBounds` is the per-instance culling sphere; `recovery: "stateless"` tells shallot's own snapshot facility that the plugin keeps no hidden state (the exhibit does not use that facility: the simulation's ring and images are its rollback and persistence).

Render coordinates are metres with `y` up: a simulation position `(x, y, z)` in micrometres is drawn at `(x × 1e-6, z × 1e-6, −y × 1e-6)`.

**The sim server** (`zoo/murmuration/src/host/sim-server.ts`) owns the module instance and everything that reads it synchronously: the ingress log (§8.3), the key actions turned into commands, the scrub (§8.6), the restore drill (§8.7), the file bytes. It is plain TypeScript with no DOM and no GPU, so it runs in a **Web Worker** (`sim-worker.ts`, the browser's host) or in the page itself through the **same-thread channel** (the headless tests' host, and the page's fallback where `Worker` is unavailable). The page talks to it only through **requests** and **replies**, the same messages on either channel; the worker channel carries them by `postMessage`, the same-thread channel by a direct call whose replies are queued and delivered when the plugin's upload system next runs. Byte payloads (tables, ring slots, images, the log) travel as copies owned by the receiver (transferred `ArrayBuffer`s on the worker channel).

| Request (page → server) | The server does | Reply |
|---|---|---|
| `create { slotCount, genesis }` | `nz_create`, ingests the genesis bytes in order (into the log), drains the genesis' audio (the resident predators are not new sounds) | `table` |
| `tick` | a `CHECKPOINT` for the next epoch when `current_tick` is a positive multiple of `40`, then `TICK current_tick`; measures the time the two ingests take | `table` |
| `action { kind, airPoint }` for `spawnBoids`, `spawnPredator`, `pulse`, `despawnPredators`, `poison` | the commands of §8.3 at the air point, every one targeting `current_tick` | `status` (`table` when the live table changed) |
| `scrub { op }` for `enter`, `left`, `right`, `exit`, `late { airPoint }` | §8.6 | `scrubFrame { tick, bytes }` for `enter`, `left`, `right`; `table` for `exit` and `late` (with `status`) |
| `hud { shown }` | whether to compute `state_root` after each later tick | — |
| `exportImage`, `exportIngress` | §8.7 | `file { name, bytes }` (or `status` with the verify line when there is no image) |
| `import { bytes }`, `drill` | §8.7 | `status` and `table` |
| `destroy` | `nz_destroy` | — |

A `table` reply carries the tick, the table bytes, the five flock statistics of §10 (species `0..3` and all birds), the alive counts per type, the epoch, the DLQ count and last reason, the window bounds, `audio_dropped`, the log base, the audio events drained since the previous reply, the tick time in milliseconds, the verify line, and `state_root` when the HUD is shown; a `status` reply carries the same without the bytes and the audio events.

**The page** keeps a **mirror** of the last reply (`ZooHost`), the only state-derived numbers it ever holds, and a **page module**: an instance of the `wasm32` module without a simulation (`nz_create` is never called on it) whose stateless exports `nz_ground_z` and `nz_gen` give the page every ground height it needs (the hill mesh, the flowers, the eye lift, the air point) and the genesis bytes (§8.3) without any TypeScript copy of a formula.

`zoo/murmuration/` is a shallot project (`index.html`, `vite.config.ts` with `shallot()`, `tsconfig.json` extending the engine's, `bunfig.toml` with the test preload, `package.json` scripts `dev`, `build`, `preview`, `build:sim`) whose `MurmurationPlugin` depends on the engine's default plugins plus `StandardAudioPlugin`, `SkyPlugin`, `FogPlugin`, `BloomPlugin` and the plugins of its own material types. Its systems:

| System | Group | Does |
|---|---|---|
| `Murmuration/Commands` | `setup` | samples `Devices` (key presses and the pointer position), converts the pointer to its **air point** (§8.3) with the page module, sends the matching request; `KeyH` toggles the HUD and tells the server whether it is shown |
| `Murmuration/Clock` | `fixed` | on every fixed tick with `fixedTick mod 3 = 0` (shallot numbers fixed ticks from 1, so the first sim tick runs on fixed tick 3), unless the scrub is active: sends `tick` when fewer than `IN_FLIGHT_MAX = 2` tick requests await their `table`, and otherwise counts a **skipped tick** (the server is behind; sim time dilates rather than queueing work without bound) |
| `Murmuration/Upload` | `simulation` | takes the replies that arrived since the last frame: for each `table` or `scrubFrame`, `queue.writeBuffer` of the bytes into the half of the slot buffer that becomes `curr` (the former `curr` becomes `prev`; a `scrubFrame` goes into both halves), notes the presentation time of the newest table, updates the mirror, hands the audio events to the audio system and the flock statistics to the camera; every frame sets the material parameters `curr_half`, `alpha = clamp((time − t_table) / 0.05 s, 0, 1)` with `t_table` the presentation time at which the newest table was uploaded, the presentation `time`, the palette, the beat and the sky's light values |
| `Murmuration/Audio` | `simulation` | plays the events the upload system handed over with the matching clip at the event's position |
| `Murmuration/Camera` | `simulation`, after `Murmuration/Upload` | advances the camera's eased centre and spread by the frame's elapsed time, derives the distance and the orbit angle, and places the camera and the audio listener (§8.8) |
| `Murmuration/Sky` | `simulation` | sets the sun, the moon, the sky, the fog, the ambient light, the exposure and the bloom from the sky clock (§8.9) |
| `Murmuration/Hud` | `draw` | while the HUD is shown, writes the mirror and the frame statistics into the DOM overlay; while hidden, does nothing |

A sim tick never runs on the page's thread in the browser, so the frame rate is the renderer's alone whatever the entity count; the server's achieved tick rate and the skipped ticks are on the HUD.

### 8.2 State upload and rendering

One GPU storage buffer of `2 × slot_count × 64` bytes, the **slot buffer**, holds two verbatim copies of the table: the halves alternate roles as `prev` and `curr`, chosen by the material parameter `curr_half`, so that one `queue.writeBuffer` per sim tick is the only copy and the bound buffer's identity never changes (a shallot material may own exactly one storage buffer, and a changed buffer identity rebuilds its bind group). Three instance sets draw from it, each a set of contiguous shallot entities created at initialization with a `Transform` at the origin (never written again), a `MeshInstance` with `cullBounds` of a radius covering the whole world (shallot culls against the authored transform, not the vertex override), and a `MeshMaterial` of one of the exhibit's own material types, all sharing one material row per set whose parameters are `first_eid`, `curr_half`, `alpha`, `slot_count`, `time`, the palette colours, the beat and the night level:

| Instance set | Instances | Mesh | Draws slot `s = eid − first_eid` when |
|---|---|---|---|
| **birds** | `slot_count` | a paper bird: body dart with two rounded wings whose tips flap in the vertex function | `entity_type ∈ {BOID, PREDATOR}` and `ALIVE` in `curr`; the species sets the size and the wing shape (§3.2) |
| **bugs** | `slot_count` | a paper bug: a short body with two wings; no shadow pass | `entity_type = BUG` and `ALIVE` in `curr`; the species sets the wing shape, size, flap and colour (§3.2) |
| **trees** | `64` (slots `0..63`, the static region) | one composite low-poly tree: a tapered trunk reaching `T_TRUNK + R_CANOPY` below the canopy centre, topped by a canopy of radius `R_CANOPY`, both in the same mesh | `entity_type = TREE` and `ALIVE`; `anim_state mod 4` selects the species (canopy scale and colour) |

Every instance set's vertex function reads slot `s` from both halves as 16 `u32` words at the ABI word offsets (`pos_x, pos_y` words 0–1, `vel_x, vel_y` words 2–3, `rotation` word 4, `health` word 5, `entity_type | anim_state << 16` word 6, `state_flags` word 7, `owner` word 8, `last_ability_tick` word 9, `pos_z` word 10, `vel_z` word 11; the two `u16` fields share word 6 because WGSL has no `u16`, as `NC-LIB-ABI` §8 notes), converting the two's-complement words to signed values, collapses an instance it does not draw to a degenerate position, uses the `curr` position and velocity without interpolation when the `prev` slot is not `ALIVE` (a fresh spawn does not slide in from the slot's old position), and otherwise interpolates the position along the **cubic Hermite** curve from `prev` to `curr` with the two velocities as its tangents: with `p_0`, `p_1` the positions in metres, `m_0 = v_0 × 50 µs`, `m_1 = v_1 × 50 µs` the velocities turned into displacement per tick (mm/s × 0.05 s, in metres), and `α` the parameter, `p(α) = (2α³ − 3α² + 1) p_0 + (α³ − 2α² + α) m_0 + (−2α³ + 3α²) p_1 + (α³ − α²) m_1`, and the velocity as `mix(v_0, v_1, α)`. The curve leaves `p_0` along `v_0` and arrives at `p_1` along `v_1`, so a 20 Hz path reads as one continuous arc instead of a chain of straight segments with a kink at every tick. Birds take their heading and pitch from the interpolated velocity, bank into turns by the roll angle `atan((v_1 − v_0)_lateral / 0.05 s / 9.81 m/s²)` clamped to `±50°` (the lateral acceleration between the two tables, read as a coordinated turn), and flap their wing tips with the phase `ω_FLAP[s] × time + 2π × hash01(s)` (`ω_FLAP = 7, 9, 10, 4 rad/s` by species, `hash01(s) = fract(s × 0.618033988749895)`), the amplitude rising with speed; the phase is a function of presentation time, the species and the slot alone, never of a rate that depends on speed (a speed-dependent rate multiplied by absolute time has a sensitivity to speed that grows with time, so after a few seconds any wobble in the interpolated speed flips the wings). A predator is the bird mesh at scale `3` (hunter) or `2.5` (harrier). Bugs head along their velocity, do not bank, and flap at `ω_BUG = 12, 25, 9, 30 rad/s` by species with the same phase rule. Trees stand on the ground, unrotated. The materials are lit by the sun and the moon (shallot's extended standard material with the exhibit's vertex function and per-instance colour varyings), with an emissive term on birds that grows at night so they glow against the dark sky; `depthPass.shadows` stays on for birds and trees so shadows follow the overridden positions, and off for bugs.

**Colour.** Bird colour comes from a **palette schedule**: eight curated four-colour palettes (sunset coral–gold–lavender, aurora teal–violet–mint, flamingo, ocean, citrus, candy, meadow, twilight; the exact RGB values live in `zoo/murmuration/src/plugin/palette.ts`). The schedule advances one palette every `45 s` of presentation time: during the first `12 s` of period `k ≥ 1` the previous palette crossfades into palette `k mod 8` (blend rising linearly from 0 to 1), and outside a crossfade one palette holds; the HUD names the palette with the greater weight. So the flocks' colours drift continuously. Each bird samples the current blended palette as a cyclic gradient at a phase `hash01(s) + 0.3 × speed / V_MAX + time / 90 s + species / 4 + 0.015 × beat` (`speed` the three-dimensional magnitude of the interpolated velocity), so neighbouring birds differ, each species sits a quarter turn further along the gradient, fast birds shift along it, and the whole flock slowly twists through the palette. The **beat** is a presentation metronome at `72` beats per minute: `beat(time) = e^(−5 × fract(1.2 × time))`, an envelope that jumps to `1` on every beat and decays over the beat, and it also scales the birds' emissive term by `1 + 0.06 × beat`, so the flock breathes faintly in time. A `HIT_FLASH` instance is drawn white. Hunters are drawn in the palette's darkest colour, the harrier in that colour mixed half with grey. Bug colours come from a fixed **bug palette** by species and hash (butterflies in orange, blue, white and yellow; dragonflies in a blue-green that shifts with the viewing angle; fireflies pale with a glow; bees in yellow and black bands by the wing tag), and a firefly's emissive term pulses, `night × (0.5 + 0.5 × sin(1.5 × time + 2π × hash01(s)))^4`, with `night` the sky clock's night level (§8.9). Tree canopies use a fixed set of greens by species; trunks are brown. Colour is presentation: nothing of it enters state.

The word offsets used by the shaders come from `zoo/murmuration/src/sim/layout.ts` (`ENTITY_WORDS`: the twelve profile 2 fields as word indices, `pos_x_um 0`, `pos_y_um 1`, `vel_x_mm_s 2`, `vel_y_mm_s 3`, `rotation_mrad 4`, `health 5`, `type_anim 6`, `state_flags 7`, `owner_player_id 8`, `last_ability_tick 9`, `pos_z_um 10`, `vel_z_mm_s 11`), generated at build time from `nc_abi::layout_listing()` through the module (`nz_layout_json`), so the shaders cannot drift from `NCSTATE.cpy`.

### 8.3 Load, input and commands

**Load.** The page reads its capacity from the URL query: `boids` (default `4,096`), `bugs` (default `512`) and `slots` (default `8,192`); `slots` is clamped to `1 ..= 65,536`, then `bugs` and `boids` are reduced, bugs first, until `STATIC_SLOTS + boids + bugs + 1 ≤ slots` (the `+ 1` is the harrier). The genesis is produced by the page module's `nz_gen` with seed `7`, that `slot_count`, `boids`, `bugs` and `genesis_only`, exactly the bytes `nc-zoo gen --seed 7 --slots S --boids N --bugs M --genesis-only` writes (§9), and goes to the server in the `create` request; the server ingests it before its first `TICK`, whose `sequence_id` is then the module's `current_tick`. Genesis entities belong to player `1`. The instance sets are sized to `slot_count`, so the same page shows a few thousand birds or sixty-five thousand; `zoo/murmuration/RESULTS.md` records what each capacity costs (§9).

**Input.** Player `1` is the viewer. The keys are a hidden layer: the exhibit runs with no input at all, and they exist for whoever wants to poke the engine. Any key of the table below other than `KeyH` also shows the HUD when it is hidden, so an action is never invisible (a scrub or a drill with no readout would look like a freeze); `KeyH` hides it again. Keys act at the pointer's **air point** `g`: the point at distance `s` along the camera ray through the pointer, where `s` is the distance to the horizontal plane at altitude `Z_AIR` when the ray meets that plane ahead of the eye (the plane's signed distance along the ray is positive), capped at `30 m`, and `30 m` otherwise, converted to micrometres (truncating), clamped horizontally to `[−W + 1 m, W − 1 m]²` and vertically to `[nz_ground_z(g_x, g_y) + 1 m, Z_MAX − 1 m]`. Every ground height the page needs comes from the page module (`nz_ground_z`), and every constant it needs from `nz_consts_json` at build time; the page copies no formula.

| Input | Request and the server's commands |
|---|---|
| `Space` | `spawnBoids`: `SPAWN` 64 boids in a disc of radius `1 m` around `g` with horizontal velocities of `1,500 mm/s` in directions spread over the circle and `vel_z = +1,000 mm/s` (they climb away from the spawn point), `health = 3`, species `k mod 4` for the `k`-th of the 64, into the lowest dead slots at or above `STATIC_SLOTS` |
| `KeyP` | `spawnPredator`: `SPAWN` a hunter (`anim_state = 0`) at `g`, velocity `(0, 0, 0)`, `health = 1`, into the lowest dead slot at or above `STATIC_SLOTS` |
| `KeyE` | `pulse`: `ABILITY` with the alive boid nearest to `g` (three-dimensional, `nz_entity_near`) as both subject and target |
| `KeyX` | `despawnPredators`: `DESPAWN` every alive predator (`nz_slots_of_type`), the harrier included |
| `KeyV` | `poison`: ingest a record with `status_flag = 0xEE` (poison) to show DLQ isolation; the HUD shows reason `1 POISON_MARKED` |
| `KeyT` then `ArrowLeft`/`ArrowRight`, `Enter`, `Escape` | time scrub (§8.6) |
| `KeyS`, `KeyL` | download the committed image; import an image file |
| `KeyI` | download the ingress log |
| `KeyK` | restore drill (§8.7) |
| `KeyH` | show or hide the HUD (§8.4) |

Spawn slot selection reads `nz_lowest_dead_slot(STATIC_SLOTS)`, so no TypeScript ever parses slot bytes. Every command targets `current_tick`.

The **ingress log** is the server's array of the records it has ingested, in ingress order: the genesis records, every command, poison record, `TICK` and `CHECKPOINT`. It is exactly the file the native CLI would read, as long as it is complete; because an unattended display ingests a `TICK` every 50 ms (about 9 MB of records per hour), the log is bounded: its **log base** is the ingress index of its first record (`0` at start), and whenever a barrier commits while the log holds more than `LOG_CAP = 2^20` records, the server drops the records before the committed image's `ingress_record_offset` and raises the base to that offset. Record `k` of the stream is then log entry `k − base`; the download, the import truncation and the restore drill (§8.7) index the log through the base, and the HUD shows it. A downloaded log with a base above `0` is a suffix of the stream, which `nc-core`'s restore check (the matching `CHECKPOINT` at file index `ingress_record_offset − 1`) cannot pair with an image; the file is named `murmuration-ingress-from-B.bin` for a base `B > 0`, and the native pairing of §7.3 holds for a complete log (base `0`). Records re-ingested by the restore drill (§8.7) are already in the log and are not appended again.

### 8.4 HUD

A DOM overlay (`runApp({ ui })`), hidden when the page loads and toggled by `KeyH`, shows: `current_tick`, the last committed epoch, alive counts by type and, for birds, by species, the live `state_root` (hex) that the server recomputes after every sim tick while the HUD is shown, `dlq_count` and the last DLQ reason as its number and name (`1 POISON_MARKED`), the rollback window `[max(current_tick − 63, last_barrier_tick), current_tick]`, the log base, `audio_dropped`, the current palette's name, the sky clock's time of day (§8.9), the flock the camera follows (§8.8), `slot_count`, and the **frame statistics**: the frames per second over the last second, the median and 99th-percentile frame time over the last 120 frames, the sim tick time the server measured, the achieved sim tick rate and the skipped ticks over the last second, with the frame rate's band named by the exhibit's thresholds (`target` at `144` or more, `good` from `60` to `144`, `fine` from `20` to `60`, `poor` below), and the control legend. A verify line reports the result of the last import or restore drill (`restored epoch E, replayed N records, state_root matches`). While hidden the HUD computes nothing: the frame statistics start when it is shown and the server computes no `state_root`.

### 8.5 Audio playback

The four patches are procedural `Float32Array` clips synthesized at startup and registered with `registerClip`; each event the server reports becomes `play(world, clip, { position: [x_m, z_m, −y_m], volume })` with the pitch offset applied by selecting among three pre-rendered pitch variants per patch. Audio is presentation: no event influences state, and events fired before the browser's first user gesture are dropped by shallot.

### 8.6 Time scrub

`KeyT` (`scrub enter`) pauses the clock's `tick` requests (commands are still accepted and logged). `ArrowLeft`/`ArrowRight` move a scrub tick `s`, starting at `current_tick`, within `[max(current_tick − 63, last_barrier_tick), current_tick]` (clamped at both ends); each step's reply carries ring slot `s mod 64` (`nz_ring_slot`), which the upload system puts into both halves, so the world shows the state from which tick `s` replays. `Escape` returns to live. `Enter` with `s < current_tick` issues a `SET_VELOCITY` of `(1500, 0, 0)` mm/s on the alive boid of the live table nearest the pointer's air point (`nz_entity_near`) with `target_tick = s`, a deliberately late command, which rolls back and replays; the HUD then shows the replayed `state_root` and the window that admitted it.

### 8.7 Export, import and the restore drill

`KeyS` downloads the committed image as `murmuration-epoch-E.bin`; `KeyI` downloads the ingress log as `murmuration-ingress.bin`. `KeyL` opens a file picker and sends the chosen image to the server, which restores the module from it (`nz_restore`); only on success, the server refreshes its copy of the committed image and, if the ingress log is at least `ingress_record_offset` records long, truncates it to that length, otherwise clears it (the image came from another session and the log no longer describes this run). `KeyK` performs the **restore drill**, an in-memory demonstration of the restore protocol (crash recovery proper is the native build's, §9): the server destroys its module instance, creates a new one with the same `slot_count`, restores its copy of the committed image (taken after every barrier and every successful import), re-ingests the ingress log from `ingress_record_offset` onward in order, and reports whether the resulting `state_root` equals the root recorded immediately before the drill. When no image exists yet, the drill re-ingests the whole ingress log into the fresh instance from record `0` (the base is still `0`: the log is only trimmed at a barrier, which produces an image).

### 8.8 The park and the camera

The park is presentation: nothing in it is state except the trees (§3.2) and the ground function the flock obeys, which the hill mesh renders from the page module's own samples.

- **Camera.** The camera is a slow orbit around the flock it follows, framed like a fishbowl: it looks at an eased centre `c` from a distance set by an eased spread, with no pointer control. The **followed flock** is chosen by the interest schedule: presentation time in segments of `75 s`, cycling `all birds, starlings, all, swifts, all, finches, all, gulls` (a ten-minute round), where a species segment whose statistic counts fewer than `32` birds follows all birds instead. After every sim tick the upload system takes the five flock statistics of the `table` reply (count `n`, centroid and root-mean-square radius `r`, all integer micrometres, for species `0..3` and for all birds) and, when the followed flock's `n > 0`, makes its centroid the centre's target and its `r` the spread's target (when `n = 0` the targets keep their last values; before the first statistics they are the point `(0, Z_CRUISE, 0)` in render coordinates and `2 m`, and the eased centre and spread start at those targets, so the exhibit opens still rather than swooping). Every frame, with `dt` the frame's elapsed time, the eased centre and spread move toward their targets by a first-order lag with a time constant that depends on how far they still have to go, `x += (target − x) × (1 − e^(−dt / τ))` with `τ = τ_slow + (τ_fast − τ_slow) × clamp(|target − x| / D_EASE, 0, 1)`: `τ_fast = 1.5 s`, `τ_slow = 8 s` and `D_EASE = 5 m` for the centre (the vector distance), `τ_fast = 2 s`, `τ_slow = 10 s` and `D_EASE = 3 m` for the spread. A move therefore starts briskly when the target has jumped (a new followed flock, a flock that split) and settles ever more softly as the gap closes: fast in, slow out, never overshooting. The camera's distance is `d = clamp(5 × r_s, 10 m, 30 m)` with `r_s` the eased spread (the floor keeps a flock whose centre lags its target by a few metres inside a `50°` field), its azimuth `φ = φ_0 + 2π × time / 180 s` with `time` the presentation time of §8.1 (one revolution every three minutes, `φ_0 = 90°` so the exhibit opens with the sun behind the camera; a headless capture, which holds `time` at `0`, sees the opening view) and its elevation `ε = 12° + 6° × sin(2π × time / 420 s)` above the centre, so the orbit rises and dips over seven minutes: in render coordinates the eye is at `c + d × (cos ε × cos φ, sin ε, cos ε × sin φ)`, then lifted (the eye only; it still looks at `c`) to at least `nz_ground_z` at its horizontal position plus `1.5 m`, the horizontal position clamped to `[−64 W, 64 W]²` and truncated to micrometres before the call: a safety clamp, since an eye `6°` or more above a flock at cruise altitude is well above the hill and the trees (it may leave the world box horizontally; the landscape there is flat). It looks at `c` with `+y` up and a vertical field of view of `50°`, and shallot's audio listener follows it.
- **Hill and ground.** A `96 × 96` grid mesh over `[−W, W]²` whose `97 × 97` vertex heights are `nz_ground_z` sampled at startup (the page holds no copy of the hill formula), flat-shaded, coloured by a grass gradient from light green at the summit to deeper green at the base with a hash-based speckle. Under and around it lies the landscape of §8.9.
- **Flowers and grass.** `16,000` small paper flowers (a mesh of three petals on a stem) placed by a seeded hash, `12,000` over the park at the height `nz_ground_z` gives, denser on the hill, never within `2 m` of the summit, and `4,000` over the meadow beyond the world box out to `40 m` from the origin at the landscape's height; `24,000` grass tufts (three blades) over the park and the meadow out to `48 m`, with the same summit clearance; a sway material offsets the petal and blade tips by `sin(time × 1.3 + hash) × 3 cm` so the meadow moves in the breeze; flower colours from a fixed flower palette (pink, white, yellow, violet, sky blue), grass in the base grass colour. They are static shallot entities and cost no per-frame CPU work.
- **Trees** are the tree instance set (§8.2): their positions, altitudes and species are slot bytes. The forest beyond the park (§8.9) is presentation-only props of the same mesh; no entity ever flies there.
- **Picnic.** A checkered blanket (`1.6 m` square of alternating red and cream quads) on the summit, a basket (a small box) and two cups (cylinders) at its edge: the picnic nobody is sitting at.

The birds' colour schedule, the beat, the flowers' sway, the camera's orbit angle and elevation, the interest schedule and the sky clock are the only animated presentation values that do not derive from state; they are functions of presentation time alone. The camera's centre and distance derive from the server's flock statistics, a module getter over the live table.

### 8.9 The landscape and the sky clock

The world box is `33 m` across; what the camera sees beyond it is the **landscape**, presentation-only geometry that reaches the horizon so the park never floats in a void:

- **Terrain.** A `200 × 200` flat-shaded grid over `[−600 m, 600 m]²` in render coordinates (`6 m` cells) whose heights come from `landscape(x, z)`, a deterministic function of the horizontal render position in `zoo/murmuration/src/plugin/landscape.ts` built from seeded value noise (its own forty lines; no library): within `60 m` of the origin it is the meadow level `−2 cm` (below the hill mesh's foot and below the world box, so no entity, the eye's lift, or the hill ever meets it); from `60 m` to `140 m` it ramps into rolling hills of `±9 m` (three octaves of noise with a `90 m` base wavelength); beyond `240 m` it ramps into mountains up to `140 m` (a thresholded low-frequency octave); and a basin `4 m` deep and `70 m` wide at `(190 m, −140 m)` holds the **lake**, a disc of water at `−1 m` with a smooth, low-roughness surface in a blue-grey that takes the sky's colour. Vertex colours follow height, slope and a noise mask: meadow green near, yellow-green patches, dark forest green on the mid slopes, grey rock above `45 m` or on steep faces, snow above `95 m`.
- **Forest.** `1,800` tree props (the tree mesh of §8.2 at scales `1.6 … 2.6`) placed by a seeded hash where the terrain is between `2 m` and `55 m` high and a noise mask marks a forest, between `40 m` and `560 m` from the origin, and `240` more at scales `1.0 … 1.4` between `22 m` and `45 m` from the origin, so the park's own trees continue into a wood rather than ending at the box.
- **Fog and horizon.** Height fog whose colour is the sky's horizon colour and whose density follows the sky clock (thicker at dawn and dusk), reaching `1,200 m`, so the terrain fades into the sky where the two meet; the camera's far plane is `1,500 m`.

The **sky clock** is a presentation day of `DAY_S = 720 s` (twelve minutes). With `θ = 2π × (time + T_0) / DAY_S` and `T_0 = 0.3 × DAY_S` (the exhibit opens mid-morning), the sun's direction in render coordinates is `(cos θ, sin θ × sin 55°, sin θ × cos 55°)`: it rises at render `+x`, stands `55°` over render `+z` (world `−y`) at noon, sets at `−x` and passes below the horizon at night; its elevation is `e = asin(sin θ × sin 55°)`. The moon is at the sun's antipode. The sky's light values are **keyframes by sun elevation**, interpolated linearly in linear RGB and held at the ends: at `−20°` (night), `−8°`, `−2°`, `4°`, `15°`, `35°` and `55°` each give the sky's zenith, horizon and haze colours, the cloud colour, the star intensity, the fog colour and density, the ambient colour and brightness, the sun's colour and illuminance, the moon's illuminance, the exposure (`ev100`) and the bloom intensity; the exact values live in `zoo/murmuration/src/plugin/sky.ts`. The **night level** is `night = smoothstep(−1°, −10°, e)`: it scales the birds' emissive glow (`0.3 × (1 + 0.6 × night)`) and the fireflies' pulse (§8.2). The sun and the moon are two directional lights; shadows come from whichever is the brighter at the moment. Cloud coverage drifts, `0.3 + 0.18 × sin(2π × time / 1100 s) + 0.08 × sin(2π × time / 330 s)`, and stars come out as the keyframes say. The HUD shows the time of day as `hh:mm` with dawn at `06:00`: `hour = (6 + 24 × θ / 2π) mod 24`. A headless capture holds `time` at `0` and so sees the mid-morning sun; captures at other times of day are made by setting `time` (§9).

## 9. Parity and Conformance

- **Scenario generator.** `nc-zoo gen --seed S --slots N --boids B --bugs M --ticks T --checkpoint-every K --out FILE` writes a deterministic ingress stream from one SplitMix64 stream seeded with `S`: the **genesis** first, `N_TREES` tree `SPAWN`s into slots `0 … N_TREES − 1` placed one at a time (for tree `n`, up to 64 attempts: draw `x` then `y`, each `next() mod (30 × 2^20 + 1) − 15 × 2^20`; accept when `(4 × 2^20)² ≤ x² + y² < (15 × 2^20)²` and `(x − x_m)² + (y − y_m)² ≥ (3 × 2^20)²` for every earlier tree `m`; the 65th draw is accepted unchecked; then species `next() mod 4`; altitude `ground(x, y) + T_TRUNK + R_CANOPY`, zero velocity, `health = 1`, player `1`), then `B` boid `SPAWN`s into slots `STATIC_SLOTS … STATIC_SLOTS + B − 1` (for each, in this draw order: `x` then `y` uniform in `[−0.8 W, 0.8 W]`, `z` uniform in `[Z_CRUISE − 2 × 2^20, Z_CRUISE + 2 × 2^20]`, then `k = next() mod 256` giving the horizontal velocity `(1500 × SIN[(k + 64) mod 256] / 1024, 1500 × SIN[k] / 1024, 0)`, then `w = next() mod 16` giving the species `0` for `w < 8`, `1` for `w < 11`, `2` for `w < 14`, `3` otherwise; `health = 3`, player `1`), then `M` bug `SPAWN`s into the next `M` slots (for each, up to 64 attempts: `x` then `y`, each `next() mod (20 × 2^20 + 1) − 10 × 2^20`, accepted when `x² + y² ≤ (10 × 2^20)²`, the 65th draw accepted unchecked; then `z = ground(x, y) + 2^19 + next() mod 2^20`; then species `next() mod 4`; zero velocity, `health = 1`, player `1`), then one harrier `SPAWN` (`PREDATOR`, `anim_state 1`) into the next slot at `(R_RING, 0, Z_CRUISE)` with velocity `(0, VP_MIN, 0)`, `health = 1`, player `1`; all in batches of `MAX_COMMANDS_PER_TICK = 256`, batch `k` targeting tick `k` and followed by `TICK k`, so the genesis occupies ticks `0 … G − 1` with `G = ceil((N_TREES + B + M + 1) / 256)`; then, for ticks `G … T − 1`, per tick scripted commands (hunter spawns, pulses, late commands targeting earlier ticks, a poison record, a malformed control record, a command outside the window, a predator despawn and respawn) and `TICK`s, with a `CHECKPOINT` for epoch `k` immediately before `TICK k × K` for every `k ≥ 1` with `k × K < T`, ending with `END_OF_STREAM` (so `Z1` commits 9 epochs). The same generator is exported by the module (`nz_gen`), so the browser needs no file and no native binary: the page generates its own genesis (§8.3). `nc-zoo gen --genesis-only` writes exactly the genesis (the `SPAWN` batches with their `TICK`s through `TICK G − 1`, the prefix of the full stream, no `END_OF_STREAM`); `--ticks` and `--checkpoint-every` are then not required. `nc-zoo layout-json` prints the same JSON as `nz_layout_json` (§10).
- **Golden digests.** For the scenario `Z1` (`seed 0x4E43_5A4F_4F31`, `slots 4,096`, `boids 2,048`, `bugs 256`, `ticks 400`, `checkpoint-every 40`), `zoo/sim/fixtures/z1.json` holds `export_sha256`, the SHA-256 of the savepoint export of the last committed epoch (`END_OF_STREAM` commits nothing), and `dlq_sha256`, the SHA-256 of `dlq.bin`. The native test runs `Z1` and compares; the browser-side test (`bun test`) runs the same stream through the `wasm32` module and compares the committed image's digest and `dlq_digest` with the same file.
- **Rollback equivalence.** For a random command set within the window, delivering the commands late in shuffled arrival order yields the same `state_root` as in-time delivery, provided every command passes the gate in both orders (the test uses non-interacting commands).
- **Restore equivalence.** Stopping `Z1` at every epoch (`--stop-at-epoch`) and resuming yields the same final digests as the uninterrupted run; the `kill -9` loop uses `nc-core`'s `fault-inject` points inside `Store::commit`.
- **Browser image acceptance.** An image produced by the module passes `nc_core::savepoint::validate_bytes` and `nc-rust savepoint verify`.
- **Host parity.** The same genesis and the same sequence of requests through the worker channel and through the same-thread channel yield byte-identical tables after every `tick`.
- **Rule pins.** The sine table equals `round(1024 × sin(2πk / 256))` for every `k`; the ground function is `0` outside `R_HILL`, `H_HILL` at the origin and monotone along a radius; the breeze stays within `±1.5 × B_XY` horizontally and `±1.5 × B_Z` vertically everywhere in the world and every tick, and its gust level within `512 … 1536`; the home term is zero inside `R_HOME` and points toward the summit's axis outside it; the speed control is zero at the species' cruise speed and the lift term is zero there; the smooth wander equals its knot value at a knot and stays within `±A` between knots; the harrier's schedule hunts for a quarter of each period; the mood gains stay within their stated ranges over a full period; the eight periods are prime.
- **Flock-shape harness.** `zoo/sim/tests/shape.rs` (an ignored test, not part of the suite: `TUNE_TICKS=6000 cargo test --test shape -- --ignored --nocapture`) runs the exhibit's genesis and prints, every `TUNE_EVERY` ticks, the alive birds' centroid, radius of gyration, principal extents, polarisation, mean speed, mean nearest-neighbour distance, the number of groups (connected components of occupied `1 m` cells holding at least 32 birds), and the smoothness of their motion: the mean and 95th percentile of the per-tick heading change in degrees, the mean relative per-tick velocity change `|v(t) − v(t − 1)| / |v(t)|` and the fraction of birds whose heading changed by more than `15°` in a tick, with a summary of their variation. It is how the gains of §3.4 were chosen and how a change to them is judged: a healthy run keeps the radius of gyration varying by a third or more around a few metres, a few groups, a nearest-neighbour spacing around a decimetre, a centroid within `R_HOME`, a mean per-tick heading change of a few degrees and fewer than one bird in fifty turning more than `15°` in a tick.
- **Capacity matrix.** `zoo/murmuration/RESULTS.md` records, with the platform declared, for entity counts from the default to the largest: the native tick time (the CLI's `elapsed_ns` over a generated stream), the `wasm32` tick time (the module under bun, `scripts/bench.ts`), the headless frame time, and, where an operator measured it in a browser, the HUD's frames per second against the bands of §8.4. EARS lines pin capacities and mechanisms, never these numbers.

## 10. Build, Layout and Dependencies

```
zoo/
  sim/                      crate nc-zoo (Cargo.toml with its own [workspace]; depends on ../../libraries/*)
    src/lib.rs              re-exports; constants
    src/consts.rs           the constants of §3.4
    src/sim.rs              Sim: table, clock, gates, apply, tick, ring, log, audio, DLQ, image
    src/rules.rs            flocking terms of birds, bugs and predators, ground, breeze, gust, home, speed control, lift, mood, hawk schedule, isqrt, iatan2, wander, SIN
    src/encode.rs           record encoder (commands, TICK, CHECKPOINT, END_OF_STREAM, poison) with CRC
    src/gen.rs              scenario and genesis generator
    src/layout.rs           the layout JSON shared by the CLI and the module
    src/wasm.rs             extern "C" exports (cfg(target_arch = "wasm32"))
    src/main.rs             CLI: run | gen | layout-json
    fixtures/z1.json        golden digests
    tests/                  Rust tests (§9) and the flock-shape harness (shape.rs, ignored)
  murmuration/              shallot project
    index.html, vite.config.ts, tsconfig.json, bunfig.toml, package.json
    RESULTS.md              the capacity matrix (§9)
    scripts/build-sim.ts    cargo build --release --target wasm32-unknown-unknown; writes src/sim/nc_zoo.wasm.ts (base64), src/sim/layout.ts and src/sim/consts.ts (`export const CONSTS` keyed by the constant names)
    scripts/bench.ts        the wasm32 tick timing of the capacity matrix
    src/sim/                module loader, typed ABI wrapper (an instance with a simulation, or the page module without one), generated layout and constants
    src/host/               the sim server, the request and reply types, the worker entry, the two channels
    src/plugin/             MurmurationPlugin, systems, materials, palette, motion, camera, park, landscape, sky, HUD, audio clips, files
    tests/                  bun tests: parity against fixtures/z1.json, host parity, headless frame captures
```

**wasm ABI** (`extern "C"`; `h` is an instance handle returned by `nz_create` and invalid after `nz_destroy`; `u64` crosses as `BigInt`; byte views are built over the exported `memory` and rebuilt if the buffer object changes, which happens only when `nz_alloc` grows it; the exports without `h` need no instance and serve the page module):

| Export | Meaning |
|---|---|
| `nz_create(slot_count: u32) → h` (`0` when `slot_count` is outside `1..=65,536` or memory cannot be reserved), `nz_destroy(h)` | construct (allocating everything) / free |
| `nz_record_ptr(h) → ptr` | the 128-byte staging record |
| `nz_encode_command(h, kind, domain, target, player, target_tick: u64, x, y, z, vx, vy, vz, amount, entity_type, anim)`; `nz_encode_control(h, status, sequence_id: u64, timestamp_ns: u64)`; `nz_encode_poison(h)` | fill the staging record (CRC present) |
| `nz_ingest(h) → u32` | ingest the staging record: `0` applied, `1` rolled back and replayed, `2` dead-lettered, `3` `TICK` processed, `4` barrier committed, `5` `END_OF_STREAM` accepted (the instance stops), `6` ignored because the instance has stopped |
| `nz_table_ptr(h)`, `nz_table_len(h)`, `nz_ring_slot(h, tick: u64) → ptr` (`0` when `tick` is outside `[max(current_tick − 63, last_barrier_tick), current_tick]`) | live table and ring snapshot bytes |
| `nz_current_tick(h) → u64`, `nz_epoch(h) → u64`, `nz_window_low(h) → u64`, `nz_alive(h, entity_type) → u32`, `nz_lowest_dead_slot(h, from) → i32` (`−1` when none), `nz_slots_of_type(h, entity_type, out_ptr, cap_slots) → u32` (the alive slots of that type in ascending order as `u32`s, written up to `cap_slots`, returning the full count), `nz_entity_near(h, x, y, z) → i32` (the alive boid with the smallest squared three-dimensional distance, lowest slot on a tie, `−1` when none), `nz_ground_z(x, y) → i32` (the hill function, for `|x|, |y| ≤ 2^30`; no instance), `nz_flock_stats(h, species: u32, out_ptr) → u32` (over the alive boids of species `species` when `species ≤ 3` and over all alive boids otherwise, never bugs or predators: writes five `i32`s in this order, the count `n`, the centroid `(Σp) / n` for `x`, `y`, `z` in micrometres, and the root-mean-square radius `isqrt((Σ|p − centroid|²) / n)` in micrometres, the sum of squares taken in 128-bit arithmetic; all zero when `n = 0`; returns `n`) | HUD, input and camera helpers |
| `nz_dlq_count(h) → u64`, `nz_last_dlq_reason(h) → u32`, `nz_dlq_copy(h, out_ptr, cap_records) → u32` (oldest first, at most 256), `nz_dlq_digest(h, out_ptr)` (32 bytes) | DLQ |
| `nz_state_root(h, out_ptr)` | Merkle root of the live table into 32 bytes |
| `nz_image_len(h) → u32` (`0` before the first barrier), `nz_image_ptr(h) → ptr`, `nz_restore(h, ptr, len) → i32` | committed image; restore (`0` ok, `1` structurally invalid, `2` configuration mismatch, `3` timestamp not a tick multiple, `4` a slot violates the profile 2 bounds; the simulation is unchanged on refusal) |
| `nz_audio_drain(h, out_ptr, cap_events) → u32`, `nz_audio_dropped(h) → u64` | audio (32-byte events, oldest first) |
| `nz_gen(seed: u64, slot_count: u32, boids: u32, bugs: u32, ticks: u64, checkpoint_every: u64, genesis_only: u32, out_ptr, cap_bytes) → u32` | scenario generator (no instance); returns the byte length written, or the length needed when `cap_bytes` is too small (nothing written) |
| `nz_layout_json(out_ptr, cap_bytes) → u32` | the rows of `nc_abi::layout_listing()` as a JSON array of `{"record", "field", "offset", "size"}` objects (profile 2 fields are record `NC-STATE-SLOT`, fields `SSE-*`), same length convention |
| `nz_consts_json(out_ptr, cap_bytes) → u32` | every single-valued constant of the §3.4 table plus `TICK_MS` and `TICK_NS` (§3.1), as a JSON object keyed by the constant names (`W`, `Z_MAX`, `H_HILL`, `R_HILL`, `R_HOME`, `R_HOME_BUG`, `R_RING`, `V_MAX`, `VP_MAX`, `VB_MAX`, `Z_CRUISE`, `Z_BUG`, `Z_AIR`, `STATIC_SLOTS`, `N_TREES`, `TICK_NS`, …), and the per-species tables `V_CRUISE_S`, `Z_CRUISE_S`, `V_BUG_S` as arrays (the mood gains are functions, not constants, and are not listed), same length convention |
| `nz_alloc(len) → ptr`, `nz_free(ptr, len)` | buffers for the host, allocated once after `nz_create` |

**Dependencies on `libraries/`.** `nc-zoo` uses `nc-abi` (records, slots, CRC, layout listing), `nc-core` (`StateTable`, `validate`, `forms`, savepoint Merkle and image functions; natively also `Store`, `FileSource`, `FileSink`, `restore`) and `nc-datagen` (`SplitMix64`). It requires these `NC-LIB` provisions: an `nc-core` cargo feature `fs` (default on) that gates the file-backed `Store`, `FileSource`, `FileSink`, `verify`, `inspect`, `export`, `restore` and the threaded pipeline runner, so that `nc-core` with `default-features = false` builds for `wasm32-unknown-unknown`; `savepoint::image` (the canonical savepoint image of a table in memory); a public `StateTable::load`; and `StateTable::slots_mut` (exclusive typed access for a single-threaded owner). It uses none of the operator-ABI-v2 extensions.

**Shallot dependency.** `zoo/murmuration/package.json` depends on `@dylanebert/shallot` through a `link:` to the submodule, on the engine's peers (`typegpu` pinned to the exact version the engine checkout installs, `vite`, `webgpu` for headless tests), and on nothing else. The submodule is pinned by commit; upgrading it is a deliberate change. The Web Worker is a module worker that vite bundles from `src/host/sim-worker.ts`; it needs no shared memory and no cross-origin isolation.

## 11. Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the simulation runs | Standalone loop over `nc-core` primitives, in one Rust crate built for `wasm32` and native | An `nc-rust` pipeline with a tick-handler hook and record-emitting operators (ABI v2) | A pipeline stage model adds nothing to a single-writer simulation; the loop reuses validation, forms, the table, Merkle and savepoint code and needs no `[D]` ABI extensions. Given up: the partition matrix (`3`, `2,1`, `1,1,1`) and `nc-go`/`nc-elixir` parity, which exist only for pipelines; the zoo's cross-build check is cross-target, not cross-runtime. |
| Host thread | The module in a Web Worker behind a request/reply channel, with a same-thread channel running the same server for headless tests and as a fallback | The module on the page's thread; a `SharedArrayBuffer` host with the GPU upload reading the module's memory directly | A tick of the default flock takes several milliseconds and a 65,536-slot tick far more; on the page's thread every third 60 Hz fixed tick would hold a frame, which at 144 Hz is a visible hitch and at large capacities a slideshow. A worker keeps the frame rate the renderer's alone, and a copied table per tick costs well under a millisecond. Shared memory would save that copy at the price of a threaded `wasm32` build and cross-origin isolation. Given up: every state-derived number on the page is a message old, and the server's logic is unreachable synchronously from the page (the tests reach it through the same-thread channel). |
| Three-dimensional flight in state | A third axis in profile 2 (`pos_z_um`, `vel_z_mm_s` in the reserved bytes), the rules in three dimensions | Altitude as a presentation-only function of two-dimensional state; a separate altitude table | Real flight is what a murmuration is, obstacles and the ground only mean something to a simulation that knows altitude, and the fields occupy reserved bytes, so no existing byte moves. Given up: up to 27 cells scanned per boid instead of 9, with the pair work bounded by the neighbour cap. |
| Species in `anim_state` | The low two bits of `anim_state` are the species, read by the rules for cruise speed and altitude and for same-species cohesion and alignment, and by the renderer for shape and colour | Species as separate entity types; species as a presentation hash of the slot; one species with varied colours | Several flocks that interleave and part are the most visible way a murmuration keeps evolving, and that needs the rules to know who flocks with whom. New entity types would multiply gate and grid cases for what is one kind of entity; a presentation-only species cannot change behaviour. Given up: `anim_state` is no longer free for the spawner, and a saved image's species are behaviour. |
| Bugs as an entity type | `BUG` is `entity_type 2`, with its own grid, rules, species and instance set, kept to the garden over the hill | Bugs as presentation particles; bugs as a boid species with low altitude | A garden that is state is savepointed, replayed and parity-checked like the birds, and the bugs' own rules (ground following, slow flutter, no prey, no predators) are not a bird's with other constants. Particles would be the first moving thing in the exhibit that is not slot bytes. Given up: a second counting sort per tick and a second full instance set. |
| Trees as entities | `TREE` is `entity_type 3`, spawned by the genesis, avoided by the rules, drawn from slot bytes | Obstacles as constants of the rules; obstacles as presentation only | Obstacles that are state are savepointed, replayed and parity-checked like everything else, and the renderer needs no second source of truth for where the trees stand. Given up: 64 slots are reserved for static entities, so at most 64 trees exist. |
| Ground as a rule | The hill is an integer function of position inside the rules, a hard floor at integration, and the hill mesh samples it through the module | A heightmap in state; a flat park; a float copy of the formula in the page | A formula needs no storage and is exact in both builds; sampling it through `nz_ground_z` keeps the page free of arithmetic copies. Given up: the hill shape is a constant of the rules, so a different park is a rules change. |
| Smooth steering | A per-tick steering clamp of `150 mm/s`, a neighbour sample whose start depends on the entity alone, a separation gain a quarter of its former range, a wander that drifts between knots, and a lift term coupling speed to climb | A clamp of `600 mm/s` with a tick-rotated sample and a fresh random push every tick; smoothing the velocity in the renderer; a lower tick rate | The erratic motion was the rules': a clamp of a third of cruise speed per tick lets a velocity flip in one tick, a sample that rotates every tick hands a dense bird a new neighbour set every tick, and a fresh random push every tick is noise by construction. Measured with the flock-shape harness, the chosen set brings the mean per-tick heading change down to a few degrees while the flock still splits and reforms. Smoothing in the renderer would hide the state the exhibit is there to show; a lower tick rate makes every response later. Given up: a flee or a pulse takes a second to turn a flock. |
| Mesmerising drift | Gains breathe on three incommensurate triangle waves, a gusting travelling breeze field shears the flock, a speed control holds a cruise pace, a soft home radius keeps the flock over the park, a harrier makes scheduled non-lethal passes, and four species flock apart, all functions of the tick, the position and the slot | A global attractor point on a Lissajous path; random mood changes from the PRNG; player-driven mood controls; resident lethal predators as the source of motion | Functions of the tick are deterministic, replay-safe and need no state; prime periods push the pattern's repeat beyond any session. An attractor pulls every boid toward one point and, measured with the flock-shape harness, collapses four thousand boids into a ball half a metre across within ten seconds, while a breeze pushes neighbours differently and keeps the flock reshaping itself; a lethal resident predator would deplete the flock over a long unattended session, so the resident hawk never catches. Given up: the drift is not steerable by the viewer. |
| No beacons | Entity type `2` is the bugs; the static region holds trees only | Viewer-placed beacon entities that attract every boid within a radius | An ambient display has nobody placing beacons, and the pull a beacon exerts is the same single-point attraction that collapses a flock into a ball. Given up: the viewer cannot lure the flock. |
| Camera | A slow orbit around the followed flock's eased centre of mass at a distance set by its eased spread, with a lag whose time constant shortens with the distance still to go, an interest schedule over the species, and no pointer control | A viewer fixed at the summit with pointer look and zoom; a camera following one bird; a constant-time-constant lag; a critically damped spring | A spare-monitor display must frame the flock without a hand on the mouse, and a summit eye only works while the flock passes overhead. A lag with a constant time constant is either sluggish when the target jumps or twitchy when it drifts; shortening the time constant with the remaining distance gives fast in, slow out, and never overshoots. Following one species at a time lets the fishbowl show a small flock up close now and then. Given up: the viewer cannot look around. |
| Flock statistics in the module | `nz_flock_stats` computes the alive birds' count, centroid and root-mean-square radius in integer arithmetic, per species or for all | A TypeScript reduction over the uploaded bytes; a GPU reduction read back | The page parses no slot bytes (principle 2 of §1), the numbers come straight from the live table the tick just wrote, and the cost is five passes over the table per sim tick, in the worker. Given up: a presentation value depends on a module call per tick. |
| Interpolation between tables | Cubic Hermite on positions with the stored velocities as tangents | Linear interpolation; a higher tick rate | The slot already carries the tangent, so the smoother path is free, and it removes the kink at every tick that linear interpolation leaves in a 20 Hz path. Given up: a path can bulge slightly between two tables when the velocity changed sharply within the tick. |
| Capacity from the URL and a generated genesis | `boids`, `bugs` and `slots` in the query; the page module's `nz_gen` produces the genesis | A fixed `public/genesis.bin`; a server-side generator | The generator is already in the module and byte-identical to the CLI's, so a file adds a thing to keep in sync and fixes the capacity; a query parameter makes any capacity one reload away. Given up: the first frame waits for the generator (a few milliseconds). |
| Landscape as presentation | A noise-built terrain, forest, lake and sky beyond the world box, none of it state | A larger world box with state terrain; a heightmap in state that the rules read | No entity ever leaves the world box, so terrain beyond it is scenery, and scenery that is state would cost ring and image bytes for nothing the rules read. Given up: a bird cannot fly out over the lake. |
| Sky clock as presentation | A twelve-minute presentation day driving the sun, the moon, the sky, the fog, the exposure and the fireflies | A day length in simulation ticks read by the rules (roosting at dusk); a fixed afternoon | Light is presentation; keying it to presentation time keeps state and replay untouched and lets a headless capture pick any hour. Roosting would be a rules change worth its own round. Given up: two captures of the same state at different presentation times differ in light as well as colour. |
| Authoritative tick rate | Fixed 20 Hz, `TICK_MS = 50`, presentation interpolates | 60 Hz with alternating `16/17 ms`; sub-millisecond fixed-point `dt` | An integer `dt` in milliseconds and positions in micrometers make `pos += vel × dt` exact with no division. |
| Position unit | Micrometers (`NCSTATE.cpy` `SSE-POS-*-UM`) | Millimeters | `mm/s × ms = µm`: micrometer positions make integration a plain product; `±2^24 µm` still converts exactly to `f32`. |
| Command application time | Applied at ingest when `target_tick = current_tick`; late commands roll back and replay | Deferred application at the `TICK` | Immediate application keeps every accepted command's effect inside the table, so a barrier commits a complete prefix and restore plus replay reproduces an uninterrupted run. |
| Rollback window lower bound | `max(current_tick − 63, last_barrier_tick)` | `current_tick − 63` alone | A restored run has no ring before its barrier; bounding the window at the barrier makes restored and uninterrupted runs accept the same commands. Given up: the window collapses to zero at every barrier and grows back one tick per tick, so with barriers every 40 ticks it never exceeds 39 ticks. |
| Future-targeted commands | Rejected (`target_tick > current_tick`) | Buckets ahead of the clock | A logged-but-unapplied command is state outside the table and would be lost by a savepoint; the client is in lockstep with the module and never needs them. |
| Clock recovery after restore | `current_tick = barrier_timestamp_ns / TICK_NS`; all zoo timestamps are simulation time | A tick counter in a reserved slot; the first `TICK` after restore sets the clock | The header already carries the barrier's event time; simulation time is the only deterministic time the system has, and reserved slot bytes must stay zero. |
| Gate failure reasons | Commands: `11 OPERATOR_REJECT`, `dlq_op_index 0`; control records: `10 MALFORMED_CONTROL`, `dlq_op_index 0xFF` | New zoo-specific DLQ reason codes; a single reason for both | `NC-LIB-ABI` §5 reserves reason 11 for first-operator domain checks on data records and reason 10 for control records the host cannot accept; the DLQ record itself carries the offending bytes. Given up: a DLQ reader cannot tell which gate rule failed from the reason alone. |
| Record encoding | In Rust (`nz_encode_*`), never in TypeScript | A TypeScript `WireRecord` writer | Keeps `u64`, CRC and layout knowledge inside the conformance-checked bindings; the ingress log in the server is opaque bytes. |
| Shader field offsets | Generated from `nc_abi::layout_listing()` at build time | Hand-written WGSL constants | The copybooks stay canonical; a drift breaks the build, not the picture. |
| Browser persistence | One committed canonical image in module memory, exported on demand | An in-memory A/B pair; OPFS files | A/B alternation protects a file against a crash mid-write; without durable storage there is nothing to protect, and the image is what `savepoint export` would produce anyway. |
| Neighbour search | Uniform `2^20 µm` grid in three dimensions, counting sort, a per-entity scan start and a neighbour cap, scratch per tick | Brute force `O(n²)`; a k-d tree; a persistent grid; a cap over a fixed visiting order; no cap | Brute force is `6.7 × 10^7` pairs per tick at 8,192 boids; a persistent grid would be state outside the table that replay and restore must rebuild; the cap bounds the pair work of dense clusters and real birds track a handful of neighbours anyway; a visiting order shared by every bird in a cell would make them all follow the same lowest-indexed members, which the per-entity start avoids without changing the sample from tick to tick. Given up: the scan still visits every candidate in the 27 cells when few are within range. |
| Rendering path | Verbatim slot bytes in one two-half storage buffer, contiguous entities with custom material vertex functions indexed by `eid − first_eid`, one instance set per mesh | One ECS `Transform` per boid written each tick; a producer table filled by a compute pass; a fully custom render phase | The single bulk upload is the only copy and the shaders read ABI offsets, which is the property on display; `Transform` writes would repack thousands of rows on the CPU each tick; a compute pass or custom phase adds a stage without adding a visible property. Two halves in one buffer because a material owns one storage buffer and a changed buffer identity rebuilds its bind group. |
| Static region | Slots `0..63` hold trees, enforced by the gate; the tree instance set covers exactly those slots | Instance sets over every slot; static entities anywhere, located by a TypeScript read of the table | A 64-instance set finds every obstacle without any TypeScript parsing of slot bytes, the tree scan per boid is bounded by 64, and no obstacle can exist unseen. Given up: birds cannot use the lowest 64 slots. |
| Colour | A scheduled crossfade through eight curated palettes sampled as a cyclic gradient per bird, a quarter turn apart per species, with a faint beat | Colour by local density; one fixed palette; colour from state fields; colour steps on each beat | Curated palettes are known-good; a schedule in presentation time keeps colour out of state and lets it drift without end; a beat that only breathes the glow stays under the threshold of distraction; density colouring is a possible later overlay. Given up: two captures of the same state at different presentation times differ in colour. |
| Frustum culling | Disabled per instance through a world-sized `cullBounds` | Culling against the authored transform | Shallot culls against the authored placement, not the vertex override, so culling would drop visible instances. |
| Audio patches | Procedural PCM registered at startup (`registerClip`) | Bundled audio files | No binary assets, deterministic content, and the engine supports raw PCM directly. |
| Wander randomness | `splitmix64_once((knot << 32) ^ slot)` at knots, interpolated between them, no world seed | A per-world seed in the configuration; a fresh value every tick | A seed is configuration a savepoint does not record; a fixed hash keeps a restore from a file self-sufficient; a value per tick is jitter, a value per knot is a whim. |
| Audio and replay | Only live ticks and immediate applications emit; replay emits nothing | A high-water tick that suppresses re-emission | Replay re-applies the current bucket, which a high-water rule would sound again; "live work only" needs no extra state and survives restore at tick 0. |

## 12. Open Questions & Future Decisions

### Deferred
1. A shared-memory host (a threaded `wasm32` build) that lets the GPU upload read the module's memory without the per-tick copy.
2. A VRAM-resident rollback ring and GPU-side scrubbing (M6b).
3. Multiple players with distinct `owner_player_id`s and a transport.
4. `SHIELDED` (bit 1) semantics.
5. Colour overlays driven by state statistics (local density, alignment).
6. Roosting: birds settling into the trees at the sky clock's dusk, which would make the day length simulation time.
7. Pointer look-around as a temporary override of the camera's orbit.
8. A rules version in the savepoint header's reserved bytes, so an image written under different rules is refused instead of diverging silently.
9. A parallel tick (several threads over the copy of the table) for capacities whose tick exceeds the 50 ms budget.

## References

- `docs/high-level-design.md` § 5 (dependency boundary), Non-Goals (presentation-host exemption), Milestone Roadmap (M6a)
- `docs/intent/libraries/abi/abi-design.md` §4–§8 (status codes, validation, layout 3, profile 2)
- `docs/intent/libraries/state/state-design.md` §2–§7 (live table, dirty tracking, savepoint format, commit, restore, export)
- `docs/intent/libraries/runtime/runtime-design.md` §4 (barriers), §7 (CLI contract and exit codes)
- `docs/intent/libraries/conformance/conformance-design.md` §4 (SplitMix64), §6.2 (crash harness)
- `libraries/abi/copybooks/NCSTATE.cpy`, `NCWIRE.cpy`, `NCAUDIO.cpy`
- `shallot/CONTRIBUTING.md` (frame schedule, GPU tables, audio as presentation)
- `zoo/murmuration/RESULTS.md` (the capacity matrix)
