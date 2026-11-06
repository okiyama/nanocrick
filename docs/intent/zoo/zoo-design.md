---
parent: high-level-design
prefix: NC-ZOO
---

# ants — Colony War Showcase (`NC-ZOO`)

Parent: `docs/high-level-design.md` (§5)
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT` (through the `nanocrick` facade crate only)
Specs: `zoo-specs.md`
Targets: `zoo/ants/` (package `nc-ants`, binary `nc-ants`), `zoo/ants/RESULTS.md`

## 1. Context and Design Philosophy

`zoo/ants` is the visual proof of the crate's three claims. Two ant colonies, red and blue, of 200,000 agents by default forage, fight and swarm in a 2-D arena. Every ant is one 64-byte slot of a nanocrick `StateTable`; the GPU draws the ants straight from those slot bytes; a ring of barrier snapshots lets the viewer scrub the battle backward and forward; and one key press swaps a one-stage rule pipeline for a three-stage one mid-battle, restoring from the savepoint the smaller pipeline committed, with no file migration.

Guiding principles:

- **A pure consumer of the crate.** The zoo uses only the public API of the `nanocrick` facade (runtime LLD §6.1, §6.4): `Pipeline`, `PipelineBuilder`, `Operator`, `TickHandler`, `Source`, `FileSink`, `StateTable`, `SlotRef`, `savepoint`. It changes nothing in `crates/`. It runs an application layout (`0x90`) and an application profile (`0x8010`) under the ABI rules for application ids (ABI LLD §7.1, §8.1).
- **State is slots; everything else is derived or observed.** The only simulation state is the slot table, so the savepoint is the whole simulation. The neighbour grid, the tick-start copy, the damage accumulator, the frames sent to the renderer and the DVR snapshots are buffers the zoo owns outside the table; each is either rebuilt from the table on every tick or written for observation only and never read back by a rule, the handler state the runtime permits (`NC-CORE-RT-083`: derived scratch, observation copies, and whole-table loads of the handler's own snapshots).
- **Bit-exact integer rules.** Positions are millimetres in `i32`, velocities millimetres per second, time whole milliseconds per tick; every rule is an integer formula with truncating division, evaluated in a fixed order, so a seed and a command log determine every byte of every tick on every machine. The renderer alone uses floating point, and nothing it computes returns to the state.
- **The rule stages are the zoo's.** The runtime offers one `TickHandler` per pipeline (runtime LLD §4, TICK). The zoo composes its rule stages inside that handler and enforces disjoint byte ownership between them itself (§4); the runtime's operator chain holds a single command operator.

## 2. Entities and slots

### 2.1 Slot assignment

For `N` ants (`--ants N`, `1 <= N <= 16,777,215`) the table holds `slot_count = round_up(N + 1, 1024)` slots: a whole number of 64 KiB Merkle chunks (state LLD §4).

| Slot | Content |
|---|---|
| `0` | `WorldSlot`: the rule parameters (§2.3) |
| `1 ..= N` | the initial ants, spawned before the first tick (§5.2) |
| `N + 1 .. slot_count` | empty (all zero) until a spawn command fills them (§9.2) |

Slot `0` never holds an ant, so a target field of `0` means "no target" without ambiguity. A target field is 24 bits wide, which bounds the slot count at `2^24` and so `N` at `2^24 − 1`.

### 2.2 `AntSlot` (profile `0x8010`, slots `1 .. slot_count`)

`AntSlot` is a `#[repr(C, align(64))]` `bytemuck::Pod` struct of exactly 64 bytes, little-endian, with no padding:

| Bytes | Field | Type | Meaning | Written by |
|---|---|---|---|---|
| `0..4` | `pos_x_mm` | `i32` | position, `0 <= x < arena_w_mm` | spawn, `move` |
| `4..8` | `pos_y_mm` | `i32` | position, `0 <= y < arena_h_mm` | spawn, `move` |
| `8..12` | `vel_x_mm_s` | `i32` | velocity, mm/s | spawn, `move` |
| `12..16` | `vel_y_mm_s` | `i32` | velocity, mm/s | spawn, `move` |
| `16..20` | `colony_and_state` | `u32` | bits `0..1` colony (`0` red, `1` blue); bits `2..7` state (below); bits `8..31` target slot, `0` = none | spawn, `move` |
| `20..24` | `health` | `i32` | hit points; `<= 0` kills the ant at the next tick | spawn, `combat` |
| `24..28` | `pheromone_timer` | `u32` | alarm ticks left | spawn, `pheromone` |
| `28..32` | `rng_state` | `u32` | the ant's PRNG state (§3.3) | spawn, `move` |
| `32..36` | `home_x_mm` | `i32` | nest centre | spawn only |
| `36..40` | `home_y_mm` | `i32` | nest centre | spawn only |
| `40..44` | `rage` (slack) | `u32` | Berserker rage; zero until `combat` claims it | spawn (zero), `combat` |
| `44..48` | `swarm_bias` (slack) | `i32` | bits `0..15` bias x, bits `16..31` bias y, each `i16` mm/s; zero until `pheromone` claims it | spawn (zero), `pheromone` |
| `48..64` | `_reserved` (slack) | `[u8; 16]` | unclaimed; always zero | spawn (zero) |

The Rust struct names every field of the table, with `rage: u32`, `swarm_bias: i32` and `_reserved: [u8; 16]` for the slack, and `offset_of!` assertions pin each one. The struct, and with it the profile, is the same under both rule sets: under `basic` nothing writes `rage` or `swarm_bias` after a spawn has zeroed them.

State values (bits `2..7` of `colony_and_state`):

| Value | State | Meaning |
|---|---|---|
| `0` | `EMPTY` | no ant; every byte of the slot is zero; no rule touches it |
| `1` | `IDLE` | just spawned; becomes `FORAGE` or `FIGHT` at its first tick |
| `2` | `FORAGE` | wandering outward from home |
| `3` | `CARRY` | returning home with food |
| `4` | `FIGHT` | chasing or biting the enemy named by the target field |
| `5` | `DEAD` | absorbing; position kept, velocity zero, drawn grey |

An ant is *alive* when its state is `IDLE`, `FORAGE`, `CARRY` or `FIGHT`.

### 2.3 `WorldSlot` (profile `0x8010`, slot `0`) and run constants

`WorldSlot` is a `#[repr(C, align(64))]` `Pod` struct of sixteen little-endian `u32` fields holding exactly what a `SET_RULES` command writes: the rule parameters and `version`. Only the command operator writes it, while processing a `SET_RULES` record addressed to slot `0` (§5.1); the tick handler reads it from the tick-start copy (§4.1), which a handler may do for any slot. The operator never reads it: an operator sees only the slot of the record it processes.

| Bytes | Field | Range | Default |
|---|---|---|---|
| `0..4` | `version` | `0` unset, `1` set | — |
| `4..8` | `sense_radius_mm` | `1 ..= 2^20` | `2,000` |
| `8..12` | `dt_ms` | `1 ..= 1000` | `1000 / tick_hz` (`50`) |
| `12..16` | `max_speed_mm_s` | `0 ..= 2^20` | `10,000` |
| `16..20` | `jitter_mm_s` | `0 ..= 2^20` | `2,000` |
| `20..24` | `bite_damage` | `0 ..= 2^20` | `2` |
| `24..28` | `bite_radius_mm` | `0 ..= 2^20` | `500` |
| `28..32` | `rage_div` | `1 ..= 2^20` | `8` |
| `32..36` | `rage_max` | `0 ..= 2^20` | `255` |
| `36..40` | `forage_radius_mm` | `0 ..= 2^30` | `500,000` |
| `40..44` | `nest_radius_mm` | `0 ..= 2^30` | `100,000` |
| `44..48` | `pheromone_ticks` | `0 ..= 2^20` | `40` |
| `48..52` | `swarm_speed_mm_s` | `0 ..= 32,767` | `5,000` |
| `52..64` | `_reserved` | zero | `0` |

**Run constants.** The arena size `arena_w_mm × arena_h_mm` (`--arena`, each `1 ..= 2^30`, default `1,600,000 × 900,000`) and `spawn_health` (`--spawn-health`, `1 ..= 2^30`, default `100`) are fixed for the life of a run: they are recorded in the manifest (§5.4) and handed at construction to `ants.command`, to `AntRules` and to the renderer as constants, never stored in a slot.

The nests are fixed by the arena: red at `(arena_w_mm / 4, arena_h_mm / 2)`, blue at `(3 × arena_w_mm / 4, arena_h_mm / 2)` (integer division, the product computed in `u64`). The ranges keep every intermediate of §4 inside `i64` and every stored field inside `i32`: coordinate differences are below `2^30`, so a squared distance is below `2^61`; a speed times a coordinate difference is below `2^50`; damage sums over at most `2^24` attackers stay below `2^46`.

## 3. Arena, time and PRNG

### 3.1 Space

The arena is `arena_w_mm × arena_h_mm` millimetres, origin at the top-left, `x` to the right, `y` down. Positions are clamped into `[0, arena_w_mm − 1] × [0, arena_h_mm − 1]` with a reflecting wall (§4.2). Distances are compared squared, in `i64`: `d2(a, b) = (ax − bx)^2 + (ay − by)^2`. The helper `toward(dx, dy, s)` returns the L∞-normalised vector of length `s`: with `m = max(|dx|, |dy|)` it is `(0, 0)` when `m == 0`, else `(dx × s / m, dy × s / m)` computed in `i64` with truncating division. L∞ normalisation needs no square root and is exact in integers.

### 3.2 Time

A TICK record advances the simulation by `dt_ms` milliseconds of simulated time. The tick rate `tick_hz` (default 20) sets the wall-clock pacing of the windowed mode (§5.3) and the default `dt_ms = 1000 / tick_hz`; the rules read only `dt_ms`. TICK `t` carries `sequence_id = t` and `timestamp_ns = t × (10^9 / tick_hz)`, a virtual time computed from the tick id, never read from a clock. The rules never read the tick id or the timestamp, so a timeline that forks (§7.3) or resumes (§5.4) continues with the same rules whatever its tick numbering.

### 3.3 Per-ant PRNG

Each ant carries its own generator in `rng_state`, a 32-bit Weyl sequence with the MurmurHash3 finaliser (SplitMix32-style). One draw is:

```rust
fn draw(s: &mut u32) -> u32 {
    *s = s.wrapping_add(0x9E37_79B9);
    let mut z = *s;
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}
```

The generator lives in the slot, so it is saved, restored and scrubbed with the ant. `move` draws exactly two values per tick for every alive ant with `health > 0`, whatever branch it takes, so the draw count never depends on neighbours. The initial population is drawn from a separate SplitMix64 stream over `--seed` (§5.2).

## 4. Rule stages

### 4.1 Tick composition

The zoo's `TickHandler` (`AntRules`) holds a rule set and pre-allocated scratch. On each call `on_tick(tick_id, timestamp_ns, &StateTable)`:

1. If the DVR has a pending load (§7.3), `StateTable::load(snapshot)` replaces the live table.
2. The slot region (`slot_count × 64` bytes of `StateTable::as_bytes()`) is copied into the tick-start buffer `prev`.
3. The neighbour grid is rebuilt from `prev` (§4.5).
4. Each stage of the rule set runs over the ant slots in ascending slot order. A stage reads slot and world values only from `prev`, and writes the live table only through `state.slot(i).with_owned(stage_mask)`, so the runtime's debug assertions (runtime LLD §6.1) reject a write, or a read of the live table, outside the stage's mask.
5. If `tick_id` is a multiple of `checkpoint_every`, the slot region is captured into the DVR ring (§7.1).
6. The slot region is published to the renderer (§6.1).

The runtime calls `mark_all_dirty()` after the handler returns (runtime LLD §4), so the next commit writes every page the handler touched.

Because every stage reads only `prev` and the stage masks are pairwise disjoint, a stage never observes another stage's output of the same tick: the live table after a tick is the same for every order of the enabled stages, and a stage's effect on another (for example `combat` lowering the `health` that `move` reads) appears one tick later. No stage writes slot `0` or a slot whose `prev` state is `EMPTY`.

| Rule set | Stages, in order | Owned slot bytes (union) | Slack claimed |
|---|---|---|---|
| `basic` ("Basic Movement") | `move` | `0..20`, `28..32` | none |
| `berserker` ("Berserker Rage + PheromoneSwarm") | `move`, `combat`, `pheromone` | `0..32`, `40..48` | `40..48` (8 bytes) |

| Stage | Owned bytes | Mask | Reads from `prev` |
|---|---|---|---|
| `move` | `0..20`, `28..32` | `0x0000_0000_F00F_FFFF` | its own bytes, `health`, `home`, `swarm_bias`, neighbours' position, colony and state, the world slot |
| `combat` | `20..24`, `40..44` | `0x0000_0F00_00F0_0000` | every ant's position, `colony_and_state`, `health`, `rage`, the world slot |
| `pheromone` | `24..28`, `44..48` | `0x0000_F000_0F00_0000` | its own bytes, neighbours' position, colony, state and `pheromone_timer`, the world slot |

The three masks are constants asserted pairwise disjoint at compile time, the zoo's counterpart of the runtime's build-time operator ownership check (runtime LLD §2); with the debug assertions of step 4 they keep each stage on its own bytes. The home bytes `32..40` and the slack `48..64` belong to no stage: only a spawn writes them.

### 4.2 `move`

For each ant slot `i` with `p = prev[i]` and `w = prev[0]` (the world slot), all positions and distances taken from `prev`:

1. **Empty or dead.** If `p.state` is `EMPTY` or `DEAD`, nothing is written.
2. **Death.** If `p.health <= 0`: state ← `DEAD`, target ← `0`, velocity ← `(0, 0)`; position and `rng_state` are kept.
3. **Draws.** Otherwise `r1 = draw(rng)`, `r2 = draw(rng)`, and `jitter = (r1 % (2J + 1) − J, r2 % (2J + 1) − J)` with `J = w.jitter_mm_s` (the remainder taken in `u32`, then cast to `i32`).
4. **Target.** `e` = the nearest alive ant of the other colony with `d2(p, e) <= sense_radius_mm^2` (§4.5).
5. **State and desired velocity `v`:**
   - `e` found: state ← `FIGHT`, target ← `e`, `v = toward(e.pos − p.pos, max_speed_mm_s)`.
   - No `e`, target ← `0`, then by `p.state`:
     - `IDLE` or `FIGHT`: state ← `FORAGE`, `v = p.vel + jitter + bias`.
     - `FORAGE`: if `d2(p, home) >= forage_radius_mm^2`, state ← `CARRY`, `v = toward(home − p.pos, max_speed_mm_s)`; else `v = p.vel + jitter + bias`.
     - `CARRY`: if `d2(p, home) <= nest_radius_mm^2`, state ← `FORAGE`, `v = p.vel + jitter + bias`; else `v = toward(home − p.pos, max_speed_mm_s)`.
   - `bias = (sign-extended bits 0..15, bits 16..31)` of `p.swarm_bias`; under `basic` it is zero.
6. **Integrate.** Each component of `v` is clamped to `[−max_speed_mm_s, max_speed_mm_s]`, then `pos = p.pos + v × dt_ms / 1000` (per component, `i64`, truncating).
7. **Wall.** A coordinate below `0` becomes `0`, one above `extent − 1` becomes `extent − 1` (`extent` the run constant `arena_w_mm` or `arena_h_mm`), and in either case the matching component of the clamped velocity is negated (`wrapping_neg`).
8. Position, the clamped velocity with those negations, `colony_and_state` (colony bits unchanged) and `rng_state` are written.

Under `basic` no rule lowers `health`, so ants chase and surround enemies without dying; under `berserker` the same `move` turns an ant whose health `combat` drove to `0` into a corpse one tick later.

### 4.3 `combat` (Berserker Rage)

1. The damage accumulator `acc[0 .. slot_count]` (`u64`, zoo scratch) is zeroed.
2. For each attacker `j` in ascending order whose `prev` state is `FIGHT` with `health > 0` and target `t != 0`, where `prev[t]` is alive, of the other colony, and `d2(j, t) <= bite_radius_mm^2`: `acc[t] += bite_damage + prev[j].rage / rage_div`.
3. For each ant slot `i` whose `prev` state is not `EMPTY`, with `h = prev[i].health`: `health ← h − min(acc[i], max(h, 0))` (in `i64`, stored as `i32`), so health falls to at most `0` and never wraps; `rage ← min(prev[i].rage + 1, rage_max)` when `prev[i].state` is `FIGHT`, else `0`.

An ant's bite grows with the ticks it has spent fighting: rage is the Berserker mechanic, and it lives in slack bytes `40..44`.

### 4.4 `pheromone` (PheromoneSwarm)

For each ant slot `i` whose `prev` state is not `EMPTY`, with `p = prev[i]`:

- **Timer.** `pheromone_timer ← pheromone_ticks` when `p.state` is `FIGHT`; else `p.pheromone_timer − 1` when it is above `0`; else `0`.
- **Bias.** When `p.state` is `FORAGE`, `a` = the nearest alive ant of the same colony, other than `i`, with `prev[a].pheromone_timer > 0` and `d2(p, a) <= sense_radius_mm^2`; if `a` exists, `(bx, by) = toward(a.pos − p.pos, swarm_speed_mm_s)` and `swarm_bias ← (bx as u16 as u32) | ((by as u16 as u32) << 16)`; in every other case `swarm_bias ← 0`.

Fighting ants raise an alarm for `pheromone_ticks` ticks, and foragers within sense range of an alarmed nest-mate steer toward it, so battles recruit reinforcements. The bias lives in slack bytes `44..48`, and `move` reads it from `prev` one tick after `pheromone` writes it.

### 4.5 Neighbour grid

The grid is a spatial hash over the alive ants of `prev`, rebuilt on every tick in zoo scratch outside the slot table, never saved and never read by anything but the neighbour queries of the same tick. It is kept as one filtered grid per query (alive ants per colony, alarmed ants per colony), each scanned as compact sequential entries; every query's result equals the brute-force search over `prev` (NC-ZOO-SIM-018):

- **Cells.** Cell size `c = sense_radius_mm`; ant `i` lies in cell `(x / c, y / c)`. Every ant within `sense_radius_mm` of a point lies in the 3 × 3 cells around the point's cell.
- **Buckets.** `G = slot_count.next_power_of_two()` buckets; a cell maps to bucket `((cx as u32).wrapping_mul(0x9E37_79B1) ^ (cy as u32).wrapping_mul(0x85EB_CA77)) & (G − 1)`. A counting sort over the slots in ascending order fills `bucket_start: [u32; G + 1]` and `items: [u32; slot_count]`, both allocated once when `AntRules` is built, so a tick allocates nothing.
- **Queries.** A query scans the buckets of the 3 × 3 cells (skipping cells outside the arena), filters candidates by the predicate and by `d2 <= radius^2`, and returns the candidate with the smallest `d2`, ties to the lower slot index. A bucket shared by two of the nine cells, or by an unrelated cell, only adds candidates the filters reject or that tie with themselves, so the answer is exactly the one a brute-force scan over every slot gives. Bucket layout affects speed, never a result.

Cell size depends only on the world slot and bucket count only on `slot_count`, so a `SET_RULES` command that changes `sense_radius_mm` takes effect at the next tick with no reallocation.

## 5. Pipeline wiring

### 5.1 The pipeline and the command operator

The simulation is one `Pipeline`:

| Builder call | Value |
|---|---|
| `layout` | `0x90` (`ANT_COMMAND`, application layout) |
| `profile` | `0x8010` (`ANT`, application profile) |
| `slot_count` | `round_up(N + 1, 1024)` |
| `operators` | `[ants.command]`; partition `[1]` |
| `tick_handler` | `AntRules` with the run's rule set (§4.1) |
| `source` | `AntSource` (§5.2) |
| `sink`, `dlq` | `FileSink` on `<dir>/egress.bin`, `<dir>/dlq.bin` |
| `savepoint` | `<dir>/ants` (files `ants.a`, `ants.b`) |

`ants.command` declares layout `0x90`, profile `0x8010`, `owned_slot_bytes = u64::MAX` (it is the only operator, and a spawn writes a whole slot) and no scratch bytes, and holds the run constants `arena_w_mm`, `arena_h_mm` and `spawn_health` (§2.3). It reads only the record and the record's own slot. It applies one command per record and returns `DROP` for every command it accepts, so egress stays empty; a malformed command is `REJECT`ed before any write and dead-lettered as `OPERATOR_REJECT` (ABI LLD §5 step 6, §9).

Commands are layout `0x90` data records with `status_flag = NORMAL`, `sequence_id` = the record's index in the ingress log, `timestamp_ns = 0`, `record_flags = 0` (no CRC), zero `op_scratch`, `dlq_op_index` and `dlq_reason` (ABI LLD §3, §7.1); `primary_value` and `secondary_value` are read as two `i32` each, `a`/`b` and `c`/`d`. Every payload byte a command does not define is zero:

| `category_code` | Command | `domain_id` | `a`, `b` | `c`, `d` | Payload |
|---|---|---|---|---|---|
| `1` | `SPAWN` | ant slot `1 .. slot_count` | position `x`, `y` (inside the arena) | colony (`0`/`1`), `rng_state` seed (as `u32`) | `[0..4]` `home_x_mm`, `[4..8]` `home_y_mm` (inside the arena); `[8..64]` zero |
| `2` | `SET_RULES` | `0` | `sense_radius_mm`, `dt_ms` | `max_speed_mm_s`, `jitter_mm_s` | `[0..32]` the eight `u32` world fields `bite_damage ..= swarm_speed_mm_s` in `WorldSlot` order; `[32..64]` zero |

- `SET_RULES` with every field inside its range (§2.3) writes the world slot with `version = 1`.
- `SPAWN` into a slot whose state is `EMPTY` or `DEAD` writes position, velocity `(0, 0)`, `colony_and_state = colony | (IDLE << 2)` (target `0`), `health = spawn_health`, `pheromone_timer = 0`, `rng_state` = the seed, home, and zero bytes `40..64`. A `SPAWN` into a slot holding an alive ant changes nothing.
- `REJECT`: an unknown `category_code`; a non-zero payload byte the command does not define; `SET_RULES` at a `domain_id` other than `0` or with a field outside its range; `SPAWN` at `domain_id` `0`, with a colony other than `0` or `1`, or with a position or home outside the run's arena. Every check reads only the record and the operator's constants.

### 5.2 `AntSource`: the clock and the ingress log

`AntSource` implements `Source`. It generates the run's records, and it keeps every record it has returned in the ingress log `<dir>/ingress.bin`, an append-only file of 128-byte records whose record `k` is the pipeline's ingress record `k`. The log is what makes an in-memory generator restorable: restore re-reads the committed barrier at `ingress_record_offset − 1` and resumes at the cursor (state LLD §6 step 8), and both reads are served from the log.

**Initial records.** A log that is absent or empty starts the run; the first `N + 1` records of every run are:

- record `0`: `SET_RULES` with the §2.3 defaults and `dt_ms = 1000 / tick_hz`;
- records `1 ..= N`: one `SPAWN` per slot `i`, colony `(i − 1) & 1`, home the colony's nest, position `nest + (u1 % (2R + 1) − R, u2 % (2R + 1) − R)` clamped into the arena with `R` the `nest_radius_mm` of record `0`, and seed `u3 as u32`, where `u1, u2, u3` are the next three outputs of SplitMix64 seeded with `--seed` (`state += 0x9E37_79B9_7F4A_7C15; z = state; z = (z ^ (z >> 30)) × 0xBF58_476D_1CE5_E4B9; z = (z ^ (z >> 27)) × 0x94D0_49BB_1331_11EB; z ^ (z >> 31)`, wrapping).

**Frames.** After the initial records the source emits frames `t = 1, 2, …`: the commands the viewer queued since the previous frame (§9.2), then TICK `t`, then, when `t % checkpoint_every == 0`, CHECKPOINT with `sequence_id = t / checkpoint_every` and the TICK's `timestamp_ns`. Control records carry zero in every field of the ABI's control zero-list (ABI LLD §4) and no CRC. No record is ever placed between a TICK and the CHECKPOINT that follows it, so the state the handler leaves at TICK `t` is exactly the state the barrier commits.

**Log discipline.**

- Every record is appended to the log before `pull` returns it, and a `pull` that returns a CHECKPOINT first calls `fdatasync` on the log, so a committed barrier is always durable in the log before the commit that names it.
- Opening the log truncates a partial trailing record (a crash mid-append).
- `seek(i)` with `i` below the log length makes the following pulls return log records from `i` on, unpaced; `seek(i)` with `i` equal to the log length continues generation at once; `seek(i)` with `i` above it makes the next `pull` return `0`, so restore fails with `NC-E-INPUT-MISMATCH` rather than inventing records. `len_records()` returns `None`. A log with no savepoint beside it is replayed from record `0` (restore's fresh start seeks to `0`), so every logged command and spawn is applied again.
- **Continuing after the log.** Generation picks up where the log ends: a log that ends inside the initial records continues them (record `0` if the log is empty, then the `SPAWN` for slot `k` at record `k`, the SplitMix64 stream advanced past the spawns already logged, using `N` from the manifest); a log whose last record is TICK `t` with `t % checkpoint_every == 0` gets CHECKPOINT `t / checkpoint_every` appended first (the completion rule); otherwise the next frame is the tick after the last logged TICK.
- The completion rule never fabricates a barrier restore checks (`NC-CORE-STATE-036`): a CHECKPOINT the pipeline committed was appended and synced before `pull` handed it out, so a TICK that lacks its CHECKPOINT in the log is newer than every committed epoch.
- A `pull` returns the records up to and including at most one TICK and the CHECKPOINT immediately after it, so every TICK ends a pull and stage 0 pulls again only after the handler has returned (runtime LLD §4).

**Ending input.** `pull` returns `0` when the run should end: at quit (§9.2), after the hot-swap barrier (§8), or in headless mode once TICK `--ticks` and its CHECKPOINT, if due, have been returned. Viewer commands queued but not yet returned when input ends for a hot-swap are handed to the next pipeline's `AntSource`, which emits them in its first frame. A run that ends between barriers commits nothing (runtime LLD §4); the log keeps the frames after the last barrier, so the next start replays them and reaches the same state.

### 5.3 Pacing and pause

In windowed mode, generated frames are paced at `tick_hz` against a monotonic clock read by the source only (the handler reads no clock); replayed log records and headless frames are not paced. Pause is a property of the source, driven by `Controls::pause` and `Controls::resume` in both modes (`Space` calls them in windowed mode): on a pause request the source finishes the current frame (a TICK and its CHECKPOINT are never separated) and then blocks in `pull` until resume or quit. No record, tick or barrier flows while paused. The zoo knows the pipeline is *quiescent* once the source is blocked and the handler has published the last tick the source emitted.

### 5.4 Run directory and manifest

A run lives in `--dir` (default `ants-run`): `ants.a`, `ants.b`, `ingress.bin`, `egress.bin`, `dlq.bin` and `manifest`, a text file of `key=value` lines, one per key, in this order and format: `ants=` decimal, `seed=` decimal, `slot_count=` decimal, `tick_hz=` decimal, `checkpoint_every=` decimal, `arena=WxH` (decimal millimetres), `spawn_health=` decimal, `rules=basic|berserker`. A start with no manifest is a fresh start and writes it, provided none of the other five files exists; a start with a manifest resumes: the pipeline restores from the savepoint pair when one exists, the source replays the log, and every run parameter comes from the manifest. A flag that names a manifest key conflicts when its value, rendered in the manifest's format, differs textually from the manifest's line.

Start-up checks run in one order, and nothing is written before the step that writes it:

1. flag parsing and ranges (exit `64`);
2. in windowed mode, the adapter check of §6.2 (exit `69`);
3. `--fresh` deletes exactly the six run files;
4. the run-directory checks: run files without a manifest, a flag that conflicts with the manifest, `--ticks T` below the last logged tick, and `--swap-at E` when the manifest says `rules=berserker`, when `E` is not above the epoch the run will restore (the highest epoch among `ants.a` and `ants.b` that `savepoint::verify` accepts, `0` when neither exists), or, in headless mode, when `E × checkpoint_every > T` (exit `64`);
5. on a fresh start, the manifest is written.

## 6. Rendering

### 6.1 Frames

After its rule stages, the handler copies the slot region into the back buffer of a pre-allocated triple buffer, tagged with the tick id, and swaps it in with one atomic exchange; it never waits for the renderer, and the renderer always takes the newest complete frame. The renderer stamps each frame it takes with its own monotonic arrival time `t_curr`.

### 6.2 GPU path

The window is `winit` 0.30 (`ApplicationHandler`, `EventLoop::run_app`); rendering is `wgpu` 30.x, presented with `PresentMode::Fifo` at the display rate, independent of the tick rate. Two storage buffers, `state_prev` and `state_curr`, each `slot_count × 64` bytes (`STORAGE | COPY_DST`), hold raw slot bytes. When a new frame arrives, `queue.write_buffer` writes it into the buffer that holds the older frame, and the two bind-group roles swap, so `state_prev` holds tick `t − 1` and `state_curr` tick `t`. The adapter must support storage buffers in the vertex stage (`DownlevelFlags::VERTEX_STORAGE`, at least two per stage) and a `max_storage_buffer_binding_size` of at least `slot_count × 64` bytes; otherwise the window mode exits `69` after the usage checks and before any file is written (§5.4); the headless simulation needs no adapter.

The shader views the slots as an array of a 64-byte struct of sixteen `u32`s. `AntSlot` is `#[repr(C, align(64))]` with no padding and the host is little-endian (checked at compile time), so element `i` of `array<Ant>` is slot `i` byte for byte:

```wgsl
struct Ant {
    pos_x: u32, pos_y: u32, vel_x: u32, vel_y: u32,
    colony_and_state: u32, health: u32, pheromone_timer: u32, rng_state: u32,
    home_x: u32, home_y: u32, rage: u32, swarm_bias: u32,
    r0: u32, r1: u32, r2: u32, r3: u32,
};
@group(0) @binding(0) var<storage, read> state_prev: array<Ant>;
@group(0) @binding(1) var<storage, read> state_curr: array<Ant>;
// position: vec2<f32>(f32(bitcast<i32>(a.pos_x)), f32(bitcast<i32>(a.pos_y)))
// colony:   a.colony_and_state & 3u
// state:    (a.colony_and_state >> 2u) & 0x3Fu
```

One instanced draw per frame, `draw(0..6, 1..slot_count)`, gives each slot from `1` a quad of two triangles `ant_px` pixels square (`--ant-px`, default 2), centred on the ant. The vertex shader:

- emits a degenerate position (all six vertices equal) for an `EMPTY` slot, so it produces no fragment;
- interpolates `pos = mix(prev_pos, curr_pos, alpha)` with `alpha = clamp((now − t_curr) / tick_period, 0, 1)` supplied in a uniform, using `curr_pos` alone when the slot is `EMPTY` in `state_prev` (an ant spawned this tick);
- maps millimetres to clip space by fitting the arena (the run constants `arena_w_mm`, `arena_h_mm`) into the viewport with its aspect ratio preserved.

The fragment colour is a function of colony and state alone:

| State | Red colony | Blue colony |
|---|---|---|
| `IDLE`, `FORAGE` | `#d94040` | `#4070e0` |
| `CARRY` | `#f0a030` | `#30c0e0` |
| `FIGHT` | `#ff8080` | `#80a0ff` |
| `DEAD` | `#505050` | `#505050` |

The background is `#101014`. Floating point exists only in this path; it reads slot bytes and writes pixels, and nothing returns to the simulation.

### 6.3 Headless render check

The same pipeline and shader render one frame into a 256 × 256 `Rgba8Unorm` offscreen texture on the software adapter (`force_fallback_adapter: true`; Mesa `lvp` on the reference machine, AGENTS.md), which is copied to a buffer and read back. The test counts pixels that differ from the background colour. The frame is drawn with `alpha = 1`. For `K` alive ants whose positions, mapped to viewport pixels by the aspect fit, are at least `2 × ant_px` pixels apart and at least `ant_px` pixels inside the viewport edges, the count lies in `[K × (ant_px − 1)^2, K × (ant_px + 1)^2]`; with every ant slot `EMPTY` it is `0`. The bound is structural: it proves the slots reach the shader at the right stride and offsets without comparing images. When no adapter with vertex storage buffers can be created, the test reports `unavailable` and is skipped, the convention the layout cross-check uses for a missing `cobc`.

## 7. DVR

### 7.1 Ring

The DVR ring holds up to `D` snapshots (`--dvr-depth D`, `0 ..= 64`, default 64; `0` disables the DVR), each the raw slot region (`slot_count × 64` bytes) plus its epoch and tick id, all allocated when the run starts (`64 × 12,845,056` bytes for the default 200,000 ants). When the handler finishes TICK `t` with `t % checkpoint_every == 0`, it copies the slot region into the ring by `memcpy` as epoch `t / checkpoint_every`, replacing the oldest entry when the ring is full. Since no record lies between that TICK and its CHECKPOINT (§5.2), the snapshot is byte for byte the slot region the barrier commits. The ring belongs to the process, not to a handler: a hot-swap hands it to the new `AntRules`, so the entries captured before the swap stay steppable (§8).

### 7.2 Scrubbing

While the pipeline is paused and quiescent (§5.3), the DVR cursor starts at the newest entry. `[` (`Controls::step_back`) moves it one entry older and `]` (`Controls::step_forward`) one entry newer, each stopping at the end of the ring; at any other time both are ignored. The renderer shows the entry under the cursor by writing it into both storage buffers, so the frame is still. Scrubbing reads the ring and writes only GPU buffers: the live table is not written while paused.

### 7.3 Resuming from a snapshot

When the viewer resumes with the cursor on entry `k` older than the newest, the pending load is entry `k`, a snapshot the handler itself captured, and the handler applies `StateTable::load(ring[k])` at the start of its next `on_tick`, the first TICK after the resume (§4.1 step 1, permitted by `NC-CORE-RT-083`), before the tick-start copy, and discards the entries newer than `k`, which belong to the abandoned future. That tick then advances the loaded state, the timeline forks from snapshot `k`, and the next CHECKPOINT commits the forked state to the A/B pair through the ordinary commit (every page dirty, runtime LLD §4). Tick and epoch ids keep increasing across the fork; the rules do not read them (§3.2). The first frame after such a resume carries no queued command, which waits for the following frame, so a command cannot be applied to the state the load then discards. When the cursor is on the newest entry at resume, nothing is loaded and the run continues exactly as if it had never been scrubbed.

The load is the one input to the state that is not in the ingress log. If the process ends after a fork but before its first barrier commits, the next start restores the pre-fork savepoint and replays the log, which reproduces the unforked timeline: a fork no barrier committed is lost, like any uncommitted work.

## 8. Hot-swap `[H]`

`[H]`, under rule set `basic` with no swap pending, upgrades the running battle to `berserker`. A request made while paused takes effect once the viewer resumes, since the barrier it waits for is the next one the source emits.

1. **Barrier.** The source keeps emitting frames until it has returned the next CHECKPOINT (epoch `E`, at the usual cadence), then returns `0` from `pull`. The pipeline commits epoch `E`, drains and stops with `StopReason::EndOfInput`; `run` returns with `last_epoch = E`. The barrier drain (runtime LLD §4) means no record is in flight when `E` commits, so the savepoint carries no trace of the pipeline that wrote it.
2. **Manifest.** The zoo records `rules=berserker` in the manifest.
3. **New pipeline.** The zoo builds a second `Pipeline` with the same builder values (§5.1) except the tick handler, `AntRules` with the `berserker` stages and the process's DVR ring, and a new `AntSource` over the same log that carries the viewer commands queued but not yet handed out, and runs it. Restore selects epoch `E`, loads its slot region and resumes at the cursor, which is the end of the log.

The restore succeeds with no migration because of three properties of the state layer:

- **Entity-indexed slots.** Slot `i` is ant `i` under both rule sets; the stages are code over the same bytes, not owners of separate state (HLD §2).
- **The config compare checks only `slot_count` and `profile_id`** (state LLD §6 step 6, `NC-CORE-STATE` slack-claim decision). Both are unchanged; the savepoint records nothing about the operator chain, the partition or the tick handler.
- **Slack is zero until claimed.** Under `basic` no stage owns bytes `40..64` and every spawn writes them as zero, so every savepoint `basic` commits holds zero there, and `combat` and `pheromone` read zero `rage` and `swarm_bias` on their first tick. Restore never requires slack to be zero (`NC-CORE-STATE` slack claim), so the guarantee comes from the zoo's own spawn rule.

`ants.a` and `ants.b` are neither rewritten nor migrated by the swap: their `layout_version` stays `1`, the restore uses no migration registry (state LLD §6, *Layout migration*), and the next commit is an ordinary in-place commit. The time from the first pipeline's `run` returning to the first TICK the new pipeline's source hands out is the resume time; it is measured and recorded in `zoo/ants/RESULTS.md` (§10.4), never stated as a requirement.

## 9. CLI and controls

### 9.1 Flags

`nc-ants [flags]`:

| Flag | Range | Default | In manifest |
|---|---|---|---|
| `--ants N` | `1 ..= 16,777,215` | `200000` | yes |
| `--seed S` | `u64` | `1` | yes |
| `--arena WxH` | each `1 ..= 2^30` mm | `1600000x900000` | yes |
| `--tick-hz F` | `1 ..= 1000` | `20` | yes |
| `--checkpoint-every C` | `1 ..= 2^20` ticks | `20` | yes |
| `--spawn-health H` | `1 ..= 2^30` | `100` | yes |
| `--rules R` | `basic`, `berserker` | `basic` | yes |
| `--dir D` | path | `ants-run` | — |
| `--fresh` | — | off | — |
| `--dvr-depth D` | `0 ..= 64` | `64` | no |
| `--ant-px P` | `1 ..= 16` | `2` | no |
| `--headless` | — | off | — |
| `--ticks T` | `1 ..= 2^63` (absolute last tick id) | required with `--headless` | no |
| `--swap-at E` | epoch `>= 1`, headless only, checked against the run (§5.4) | none | no |

A flag outside its range, an unknown flag, `--headless` without `--ticks` and `--swap-at` without `--headless` exit `64` (`NC-E-USAGE`) at step 1 of the start-up order (§5.4), before any file is created or changed; the run-directory checks of step 4 also exit `64`. A window mode whose adapter lacks the capabilities of §6.2 exits `69` (`EX_UNAVAILABLE`) naming the missing capability, at step 2. A pipeline error exits with the code the runtime assigns to its error code (runtime LLD §7, `NcError::exit_code_of`).

### 9.2 Windowed controls

| Input | Action |
|---|---|
| `Space` | `Controls::pause` at the next frame boundary; when paused, `Controls::resume` (§5.3, §7.3) |
| `[` / `]` | while paused and quiescent, step the DVR cursor one snapshot older / newer; ignored otherwise (§7.2) |
| `H` | hot-swap `basic` → `berserker` (§8); ignored under `berserker` or while a swap is pending |
| left / right mouse button | queue `SPAWN` commands for up to 64 red / blue ants at the cursor position, home at the colony's nest, into the lowest-indexed slots that are `EMPTY` or `DEAD` in the newest frame and not already named by a queued spawn, each with a seed from the viewer's own SplitMix64 stream |
| `Esc` or window close | the source returns `0` at its next pull; `nc-ants` waits for `run` to return and exits `0` |

Each input calls a method of the zoo's `Controls` handle (`pause`, `resume`, `step_back`, `step_forward`, `hot_swap`, `spawn`, `quit`); the headless tests drive the same handle directly. A queued command enters the log with its frame, so a replay repeats it exactly; the choices the viewer made (slot, seed, position) are data in the record.

### 9.3 Headless mode

`--headless --ticks T` builds the same pipeline with no window, no renderer and unpaced frames, and stops after TICK `T`. It prints one JSON line to stdout:

```json
{"ants":N,"slot_count":S,"rules":"basic","ticks":T,"last_epoch":E,"state_root":"<64 hex>","tick_ns":{"p50":0,"p99":0,"max":0},"wall_ns":0}
```

`ticks` is the absolute id of the last tick handled (counting the ticks of earlier runs in the same directory). `state_root` is `savepoint::merkle_root` of the last published frame, so two runs compare by one string. `tick_ns` is the distribution of intervals between consecutive pulls that return a TICK, measured by the source (the handler reads no clock); each interval spans one tick's rule stages and, at a barrier, its commit. With `--swap-at E` the run performs the hot-swap of §8 at epoch `E` instead of on a key press, reports `"rules":"berserker"` and adds `"swap_resume_ns"`, the time from the first pipeline's `run` returning to the first TICK the new pipeline's source hands out. These numbers are what `zoo/ants/RESULTS.md` records, with the platform declared.

## 10. Testing

### 10.1 Simulation (headless, `cargo test -p nc-ants`)

- **Layouts.** `offset_of!` and `size_of` asserts for `AntSlot` and `WorldSlot` against §2.2 and §2.3; the stage masks of §4.1 asserted disjoint and equal to the byte ranges.
- **Commands.** Each `SPAWN` and `SET_RULES` case of §5.1, including every `REJECT` condition, on a one-operator pipeline over a log of hand-built records, checked through the DLQ and the committed slots.
- **Rules.** Unit tests for each numbered step of §4.2–§4.4 on small hand-placed configurations; a property test that every permutation of the `berserker` stages gives the same table after a tick; a property test that grid queries equal a brute-force scan on random positions, including positions on cell edges and at the arena walls; a counting global allocator showing `on_tick` allocates nothing after construction.
- **Per-epoch comparison.** "The export at epoch `k`" of a scenario means: a separate headless run of that scenario in a fresh directory, built with `stop_at_epoch(k)`, followed by `savepoint export` of its run directory; two scenarios agree at epoch `k` when those exports are byte-identical. Every "at every epoch" check below repeats this for each `k` in its range.
- **Determinism.** Two fresh runs with the same seed agree at every epoch; a run stopped with `stop_at_epoch(E)` and resumed by a new pipeline over the same directory agrees with the uninterrupted run at every later epoch; a run ended between barriers and restarted reproduces the uninterrupted run's frame at the last logged tick; logs cut inside the initial spawns and after a TICK that lacks its CHECKPOINT resume to the uninterrupted run's exports.
- **DVR.** The newest ring entry equals the slot region of the export at its epoch; `Controls::pause`, `step_back`, `step_forward`, `resume` gives a run that agrees with a never-paused run at every epoch; `[` and `]` before quiescence move no cursor; resume from an older entry `k` gives, at the next barrier, the export a reference run computes by loading entry `k` and running the same ticks.
- **Hot-swap.** Under `basic` every committed savepoint has zero bytes `40..64` in every ant slot; a run swapped at epoch `E` agrees with a `basic`-only run at epochs `1 ..= E`; viewer commands queued across the swap appear in the new pipeline's first frame; the first `berserker` tick observes zero `rage` and `swarm_bias` in every ant slot of `prev`; `ants.a` and `ants.b` are byte-identical before the swap's restore and right after it.

### 10.2 Spec map

| Section | Specs |
|---|---|
| §2 slots | `NC-ZOO-SIM-001` |
| §5.1 pipeline and commands | `NC-ZOO-SIM-002` – `NC-ZOO-SIM-005` |
| §4 rule stages and grid | `NC-ZOO-SIM-006` – `NC-ZOO-SIM-019` |
| §5.1, §5.2 source, log and command records | `NC-ZOO-SIM-020` – `NC-ZOO-SIM-024`, `NC-ZOO-SIM-027` |
| determinism | `NC-ZOO-SIM-025`, `NC-ZOO-SIM-026` |
| §6 rendering | `NC-ZOO-VIEW-001` – `NC-ZOO-VIEW-008` |
| §7 DVR | `NC-ZOO-DVR-001` – `NC-ZOO-DVR-006` |
| §8 hot-swap | `NC-ZOO-SWAP-001` – `NC-ZOO-SWAP-007` |
| §5.3, §5.4, §9 CLI, start-up order, pacing and controls | `NC-ZOO-CLI-001` – `NC-ZOO-CLI-011` |

### 10.3 Rendering

The headless render check of §6.3, on the software adapter.

### 10.4 Measurements

`zoo/ants/RESULTS.md` records, with the platform declared (native Linux for the window, WSL2 or native for headless): headless tick intervals at 200,000 ants under `basic` and `berserker`, the hot-swap resume time from `--swap-at`, and the windowed frame rate on the RTX 3080.

## 11. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Entity storage | One 64-byte `AntSlot` per ant in the crate's `StateTable` | Struct-of-arrays ECS columns; a game-engine ECS | The showcase exists to prove that the crate's slots, savepoints and restore carry a real simulation. Columns would need their own snapshot and restore code and could not be checkpointed by the A/B commit; the 64-byte slot is also the GPU element, so the renderer reads state with no conversion. |
| Where the rules run | Rule stages composed inside the one `TickHandler`, over every ant per TICK | One data record per ant per tick through an operator chain | An operator sees one record and one slot: 200,000 ants at 20 Hz would be 4 million records a second per stage, 12 million for three, every one generated, validated, ring-passed and logged only to say "advance", and an operator could not read the neighbours a rule needs (read rule, ABI LLD §9). The handler sees the whole table at a drained point (runtime LLD §4). |
| Stage inputs | Every stage reads the tick-start copy `prev`; writes go to the live table under the stage's mask | Stages reading the live table in sequence (Gauss–Seidel) | With `prev` the result is independent of stage order and of slot iteration order within a stage, so adding a stage cannot change what another computes this tick, and a later parallel split over slot ranges needs no new rule. The copy is one `memcpy` of the slot region per tick. |
| Neighbour search | Spatial hash over `prev`, rebuilt per tick in zoo scratch, sized by `slot_count` | A grid stored in slot bytes or extra slots; a persistent incremental grid; a dense cell array sized by the arena | The grid is derived from positions, so saving it would duplicate state and give the savepoint two sources of truth. Rebuilding is a counting sort per tick and leaves nothing to restore. Hash buckets sized by `slot_count` make memory independent of arena and cell size, so `SET_RULES` can change the sense radius without reallocating. |
| World parameters | Rule parameters in a `WorldSlot` at slot `0`, written by `SET_RULES` and read by the handler; arena and spawn health as run constants from the manifest | Every parameter in the world slot; every parameter in the handler's configuration only; one parameter block per colony | Rule parameters in state are saved, restored and scrubbed with the ants, so a restore cannot run old ants under new rules by accident, and a command changes them deterministically through the log. The operator cannot read slot `0` while processing a spawn at slot `i` (an operator sees only its record's slot), so what a spawn needs, the arena bounds and the starting health, are constants it receives at construction; fixing them for the run also keeps every stored position valid. Slot `0` as the world also makes target `0` mean "none". |
| Ownership of `colony_and_state` | `move` owns bytes `16..20` | Bytes `16..20` written by spawn only; split ownership of the state byte and the target bytes between stages | A state machine needs a writer. `move` already decides targets and steering, and it reads `health` from `prev`, so death needs no second owner. Byte-granular masks could split byte 16 from bytes 17..19, but both are decided from the same neighbour query. |
| Combat arithmetic | `u64` damage accumulator, `health − min(acc, max(health, 0))` | Wrapping `i32` subtraction per bite; saturating adds | Per-bite wrapping could wrap a mobbed ant's health back to positive; the `u64` sum cannot overflow under the §2.3 ranges, and one subtraction at the end keeps the result independent of attacker order. |
| Ingress of an in-memory generator | Every returned record appended to `ingress.bin`, synced before a CHECKPOINT is returned | A pure generator with no log; logging only viewer commands | Restore re-reads the committed barrier and resumes at its cursor through the `Source` (state LLD §6 step 8), so the source must reproduce any past record. A pure generator cannot reproduce viewer commands; a command-only log would make record indices depend on reconstructing the generator's interleaving. A full log is the file a `FileSource` would read, at about 2.7 KB a second of ticks and barriers after the initial spawns. |
| DVR capture hook | Inside the handler, at the TICK that precedes a CHECKPOINT | A `Sink` wrapper that sees the barrier; a copy of the savepoint file after each commit | A `Sink` sees egress records and `sync()`, never the state or the barrier. The source never places a record between a TICK and its CHECKPOINT, so the handler's state at that TICK is exactly the committed state. Reading back the savepoint would race the next commit and read a file. |
| DVR snapshot form | Raw slot region copied by `memcpy` into a pre-allocated ring | A full savepoint image per entry (`savepoint::image`); delta encoding | An image adds a header and a Merkle trailer, hashing every chunk at each capture, and `load` takes the slot region anyway. Deltas would make a step cost depend on distance. The ring's memory is the price, sized by `--dvr-depth`. |
| When a scrubbed snapshot enters the live table | At the first TICK after resume, before the tick-start copy | While paused, from the viewer thread | The live table is reachable only inside the handler, and while paused no handler call runs; nothing reads or commits the table while paused, so loading at the next tick is indistinguishable from loading at the key press. |
| Pause | The source stops emitting at a frame boundary | A `PAUSE` command record; the handler skipping rules on a paused flag | While paused no tick or barrier may flow, or barriers would fill the DVR ring with copies of one state and commit them. Stopping the source achieves that, and a flag in state would change no byte of any tick. |
| Stopping for the hot-swap | The source ends input after the next CHECKPOINT | `stop_at_epoch`; an `END_OF_STREAM` record | `stop_at_epoch` is fixed when the pipeline is built, before the viewer presses `H`. An `END_OF_STREAM` record would enter the log at the cursor, and the resumed pipeline would read it first and stop. |
| GPU data path | Two storage buffers of raw slots, one instanced draw, decoding in the vertex shader | Per-instance vertex buffers of extracted positions and colours; a compute pass producing vertices | Storage buffers take the slot bytes as they are, so the upload is one `write_buffer` per tick with no CPU-side extraction, and the WGSL struct is a second, independently checked view of the slot layout. Vertex attributes would need a repacking pass over 200,000 slots per tick. |
| Handler-to-renderer handoff | Pre-allocated triple buffer, newest frame wins | The handler calling `queue.write_buffer` itself; a channel of frames | The handler must not block, allocate or touch the GPU; a triple buffer is one copy and one atomic exchange, and the renderer never waits for the simulation either. |
| `slot_count` rounding | `round_up(N + 1, 1024)` | `N + 1`; a power of two | Whole 64 KiB chunks keep every Merkle leaf full and every commit's chunk math simple; the spare slots are the free list for viewer spawns. |

## 12. Open Questions & Future Decisions

### Resolved
1. ✅ DVR capture hook: inside the tick handler at the TICK before each CHECKPOINT (§7.1).
2. ✅ No crate change: the zoo uses `TickHandler`, `StateTable::load`, `as_bytes` and `slot(i).with_owned(mask)` as they exist.
3. ✅ Handler state outside the table: derived scratch, observation copies and the load of the handler's own DVR snapshot are permitted by `NC-CORE-RT-083`.

### Deferred
1. **Parallel rule stages.** Because stages read only `prev`, each stage can split its slot range over threads with no change to any result; whether that is worth the threads is a measurement for `RESULTS.md`.
2. **A `wasm32` build.** The in-memory subset of `nanocrick` builds for `wasm32-unknown-unknown` (state LLD §4); a browser build would need a non-threaded runner and `wgpu`'s WebGPU backend.
3. **Interactive `SET_RULES`.** The command exists and is logged; key bindings that change rule parameters mid-battle are not designed.

## References

- `docs/high-level-design.md` §2, §5
- `docs/intent/core/runtime/runtime-design.md` §4 (TICK handling), §6.1 (public API)
- `docs/intent/core/state/state-design.md` §2 (live table), §3 (`mark_all_dirty`), §4 (file format), §6 (restore, config compare)
- `docs/intent/core/abi/abi-design.md` §3, §4, §5, §7.1, §8.1, §9
- `docs/decisions/embeddable-rust-pivot.md`
