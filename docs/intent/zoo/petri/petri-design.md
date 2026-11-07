---
parent: zoo-design
prefix: NC-ZOO-PETRI
---

# petri — The Dish (`NC-ZOO-PETRI`)

Parent: `docs/intent/zoo/zoo-design.md` (the `NC-ZOO` sub-HLD)
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT` (through the `nanocrick` facade crate only)
Specs: `petri-specs.md`
Targets: `zoo/petri/` (package `nc-petri`, binary `nc-petri`), `zoo/petri/README.md`, `zoo/petri/RESULTS.md`

## 1. Context and Design Philosophy

`zoo/petri` is a dish of cells laid over the display one to one: a `W × H` grid for a `W × H`-pixel monitor, advanced one simulation tick per display refresh. Every cell is one 64-byte slot of a nanocrick `StateTable`, and the GPU draws the screen straight from the slot bytes: pixel `(x, y)`, counted from the bottom-left corner, is slot `y × W + x`. At most one cell of matter enters the dish per tick, in an 8 × 8 nursery at the bottom-left corner, as a creature whose colour follows a slowly drifting palette. Creatures walk outward on a biased random walk, push the bones of the dead ahead of them, eat, graze, split, breed, age and die into remains that keep their colour; plants that have nothing left to do fall dormant until something nearby changes. Because matter enters only through the nursery and is destroyed only on the runway, where blocking bones are cleared, the painted area grows slowly: a 2560 × 1440 display at 144 Hz needs at least `2560 × 1440 / 144` = 25,600 s, about 7.1 hours, before every pixel can be painted (§4.6). The savepoint is the picture: `nc-petri png` renders a committed savepoint file to a PNG without the process (§6.5).

The principles the exhibit shares with the rest of the zoo are stated in the sub-HLD (`docs/intent/zoo/zoo-design.md`): a pure consumer of the `nanocrick` facade that changes nothing in `crates/`; state is slots and everything else is derived or observed (`NC-CORE-RT-083`); bit-exact integer rules, with floating point only in the renderer; rule stages composed inside the one `TickHandler`; a log-backed `Source`; a run directory with a manifest and one start-up check order; headless mode printing one JSON line; measurements in `RESULTS.md`, never in EARS. This document applies them to the dish:

- **One slot per cell.** The grid is the table. A creature has no identity beyond the cell it occupies; moving is copying a slot into a neighbour and emptying the source.
- **Matter enters at the nursery and leaves only on the runway.** No rule makes an EMPTY cell non-empty except the spawn and a viewer's seed, and no rule makes a non-empty cell EMPTY without moving its content except a runway cell clearing a bone it cannot push (§4.4 c, §4.6).
- **The handler sees cells in index order.** Rules read and write the live table in place, cell by cell in ascending slot index (Gauss–Seidel). That order is the determinism contract (§4.1).
- **Only the frontier acts.** Dormant plants take no turn, so the cost of a tick follows the active population, not the painted area (§4.5).
- **The renderer sees only what changed.** Each tick publishes the slots it wrote, never the whole table, except for a resynchronising frame (§6.1).

The exhibit uses application layout `0x91` (`PETRI_COMMAND`) and application profile `0x8011` (`CELL`) under the ABI rules for application ids (ABI LLD §7.1, §8.1), from the zoo's id registry in the sub-HLD.

## 2. Grid, cells and slots

### 2.1 Grid and slot assignment

The grid is `W × H` cells (`--size WxH`, each of `W`, `H` in `8 ..= 16,384`; §7.1). Cell `(x, y)` with `0 <= x < W`, `0 <= y < H` is slot `i = y × W + x`. The table holds `slot_count = round_up(W × H, 1024)` slots, a whole number of 64 KiB Merkle chunks (state LLD §4).

| Slots | Content |
|---|---|
| `0 .. W × H` | the cells of the grid |
| `W × H .. slot_count` | padding, all zero for the life of the run; no rule, spawn or command writes them |

`W × H <= 2^28` keeps every slot index below `2^28`, so `index × 16` (the slot's first `u32` word in the GPU mirror, §6.2) fits a `u32`. The windowed mode further requires `slot_count < 2^26`, so that `slot_count × 64` fits the `u32` storage-binding limit; the headless mode accepts every grid up to `2^28` cells. At the default `2560 × 1440`, `W × H` = 3,686,400 = 3,600 × 1024, so `slot_count = W × H` and the slot region is 235,929,600 bytes.

The **nursery** is the 64 cells with `max(x, y) < 8`, the 8 × 8 block at the bottom-left corner, where the spawn lands (§4.3). The **runway** is the on-grid cells with `max(x, y) < 32`, the nursery included: every creature on it acts as a fast outward mover (§4.4 c), so newcomers clear the corner. No birth targets a runway cell; the nursery is also protected from kills and grazing. Apart from that, the runway changes only how its own cells act.

### 2.2 `CellSlot` (profile `0x8011`)

`CellSlot` is a `#[repr(C, align(64))]` `bytemuck::Pod` struct of exactly 64 bytes, little-endian, with an `offset_of!` compile-time assertion for every field:

| Bytes | Field | Type | Meaning |
|---|---|---|---|
| `0` | `kind` | `u8` | `0` EMPTY, `1` LIVE, `2` REMAINS (§2.3) |
| `1..4` | `color` | `[u8; 3]` | expressed colour, red, green, blue |
| `4..8` | `energy` | `u32` | energy units, at most `energy_cap` |
| `8..12` | `age` | `u32` | ticks lived, saturating: one per turn, plus the ticks slept added at waking (§4.5), so a sleep longer than `2^32` ticks undercounts it |
| `12..16` | `rng_state` | `u32` | the cell's PRNG state (§3.3) |
| `16..20` | `lineage` | `u32` | low 32 bits of the tick id at which the founding ancestor spawned; `0` for a creature seeded by the viewer |
| `20..24` | `generation` | `u32` | `0` for a spawned or seeded creature; parent's plus 1 for a child, saturating |
| `24..32` | `genome` | `[u8; 8]` | the eight genes below, in this order |
| `32` | `heading` | `u8` | direction `0 .. 8` (§3.1) |
| `33` | `flags` | `u8` | bit 0 `DORMANT` (§4.5); bits 1..7 zero |
| `34..36` | `_pad` | `[u8; 2]` | zero |
| `36..40` | `last_meal` | `u32` | low 32 bits of the tick id of the cell's last meal (eat or graze, §4.4); `0` if it has never eaten. Observation only: no rule reads it |
| `40..44` | `sleep_tick` | `u32` | low 32 bits of the tick id at which the cell went dormant; meaningful only while `DORMANT`, and zero otherwise |
| `44..64` | `_reserved` | `[u8; 20]` | slack, always zero |

The genes (`genome[0..8]`):

| Byte | Gene | Meaning |
|---|---|---|
| `24` | `speed` | chance out of 256 per tick of a step; `0` makes the creature a **plant**, which never moves outside the runway; any other value makes it a **mover** |
| `25` | `metabolism` | sets a mover's **drain**, `1 + metabolism / 16` energy per turn |
| `26` | `greed` | fraction out of 256 of a meal's or a graze's energy taken |
| `27` | `fertility` | a LIVE creature is **fertile** when `energy >= fertility × 16` |
| `28` | `drift` | chance out of 256 per tick that a mover's heading is reset to an outward direction |
| `29` | `wobble` | chance out of 256 per tick that a mover's heading turns one step |
| `30` | `volatility` | mutation step of a child's genes and colour (§3.4) |
| `31` | `kinship` | largest colour distance (§3.1) at which another LIVE creature counts as kin |

`lineage` repeats every `2^32` ticks (about 345 days at 144 Hz), and a spawn at a tick id that is a multiple of `2^32` gets `lineage = 0`, the viewer-seed value. Both collisions are accepted: `lineage` is observation, and no rule reads it.

### 2.3 Kinds

| `kind` | State | Bytes |
|---|---|---|
| `0` | EMPTY | every byte of the slot is zero |
| `1` | LIVE | a creature; every field as §2.2; awake or `DORMANT` |
| `2` | REMAINS | a dead body: `color`, `energy`, `lineage` and `generation` kept; `kind = 2`; every other byte zero |

A REMAINS cell with `energy > 0` is a **corpse**; one with `energy == 0` is a **bone**. *Dying* (age, starvation) and *being killed* both turn a LIVE cell into REMAINS by the same rule: write `kind = 2`, keep `color`, `energy`, `lineage` and `generation`, zero every other byte. A cell is *non-empty* when its `kind` is not `0`. Only `nc-petri` writes the slots, and it writes no other `kind`; the rules treat any other `kind` value as REMAINS (a bone or a corpse by its `energy`), and the renderer draws it as background (§6.3).

### 2.4 Run constants

Fixed for the life of a run, recorded in the manifest (§5.4) and handed at construction to `petri.command`, to `PetriRules` and to the renderer, never stored in a slot:

| Constant | Flag | Range | Default |
|---|---|---|---|
| `W`, `H` | `--size WxH` | each `8 ..= 16,384`; windowed `slot_count < 2^26` | the monitor's physical size (§7.1); headless `2560x1440` |
| `seed` | `--seed` | `u64` | `1` |
| `tick_hz` | `--fps` | `1 ..= 1000` | §7.1 |
| `checkpoint_every` | `--checkpoint-every` | `1 ..= 2^32 − 1` ticks | `tick_hz × 300` |
| `spawn_energy` | `--spawn-energy` | `1 ..= energy_cap` | `min(energy_cap, 4 × (W + H))`: 16,000 at 2560 × 1440, 4,000 at 640 × 360; the manifest records the effective value |
| `photosynthesis` | `--photosynthesis` | `0 ..= 65,535` | `1` |
| `energy_cap` | `--energy-cap` | `1 ..= 4,294,967,295` | `65,535` |
| `longevity` | `--longevity` | `1 ..= 4,294,967,295` ticks | `65,536` |
| `weather` | `--weather` | `0 ..= 2^20` probes per tick; `0` disables the weather | `max(8, 256 × (W × H) / 3,686,400)` (`u64`, truncating; `256` at 2560 × 1440) |

The nursery size `8` and the runway size `32` (§2.1) are fixed by design. `weather` (§4.2) is the number of weather probes per tick. `timelapse_every` (`--timelapse-every`) and `--frame-queue` are observation settings, not run constants, and are not in the manifest.

**Integer ranges.** Every energy sum is computed in `u64` and saturated to `energy_cap` before it is stored, so `energy` never exceeds `energy_cap <= u32::MAX`; `spawn_energy <= energy_cap` holds by the start-up check (§5.4). `age` and `generation` grow with `saturating_add`. Colour distances are below `3 × 256` and are computed in `u32`.

## 3. Space, time and PRNG

### 3.1 Space

The origin is the bottom-left cell: `x` grows to the right, `y` grows upward, and row `0` is the bottom row of the screen. The eight neighbours of a cell are numbered in this order, which runs counter-clockwise on the screen:

| Index | `0` | `1` | `2` | `3` | `4` | `5` | `6` | `7` |
|---|---|---|---|---|---|---|---|---|
| Direction | E | NE | N | NW | W | SW | S | SE |
| `(dx, dy)` | `(1, 0)` | `(1, 1)` | `(0, 1)` | `(−1, 1)` | `(−1, 0)` | `(−1, −1)` | `(0, −1)` | `(1, −1)` |

- **Neighbour.** The neighbour of `(x, y)` in direction `d` is `(x + dx[d], y + dy[d])`; it is *off-grid* when it lies outside `[0, W) × [0, H)`. Rules never wrap around an edge. The cell *beyond* a neighbour in direction `d` is `(x + 2 dx[d], y + 2 dy[d])`.
- **Turning.** One step counter-clockwise is `d ← (d + 1) % 8`; one step clockwise is `d ← (d + 7) % 8`.
- **Clockwise scan from `h`.** The directions `h, (h + 7) % 8, (h + 6) % 8, …, (h + 1) % 8`, in that order. `scan_remains(i, h)` returns the first direction `d` of that scan whose neighbour of cell `i` is on-grid, outside the runway and REMAINS (bone or corpse), with that neighbour, or nothing.
- **Outward direction.** `outward(x, y, u)` picks E, N or NE from a draw `u` so that the mean step is parallel to `(x, y)` and movers fan out radially from the corner. If `x >= y`: `wE = x − y`, `wNE = y + 1`, `v = u % (wE + wNE)`, and the direction is E when `v < wE`, else NE. Otherwise: `wN = y − x`, `wNE = x + 1`, `v = u % (wN + wNE)`, and the direction is N when `v < wN`, else NE. All in `u32`. At `(0, 0)` the direction is NE.
- **Reflection.** When the neighbour in `heading = (dx, dy)` is off-grid, the heading becomes `(dx', dy')` with `dx' = −dx` when `x + dx` lies outside `[0, W)` (else `dx`) and `dy' = −dy` when `y + dy` lies outside `[0, H)` (else `dy`); a diagonal heading into a corner reverses both components.
- **Colour distance.** `dist(a, b) = |a.r − b.r| + |a.g − b.g| + |a.b − b.b|`, in `u32`.

### 3.2 Time

TICK `t` carries `sequence_id = t` (the *tick id*) and `timestamp_ns = t.wrapping_mul(10^9 / tick_hz)` (the quotient first, the product wrapping in `u64`), a virtual time computed from the tick id, never read from a clock. The rules read the tick id (spawn, palette, weather, `lineage`, `last_meal`, `sleep_tick`, a child's `rng_state`) and never the timestamp. Tick ids are absolute across every run in a directory, because the source continues numbering from its log (§5.2), so a restored run sees the same ids as an uninterrupted one.

### 3.3 Per-cell PRNG

Each creature carries its generator in `rng_state`, the 32-bit Weyl sequence with the MurmurHash3 finaliser of `docs/intent/zoo/ants/ants-design.md` §3.3. One draw is:

```rust
fn draw(s: &mut u32) -> u32 {
    *s = s.wrapping_add(0x9E37_79B9);
    let mut z = *s;
    z = (z ^ (z >> 16)).wrapping_mul(0x85EB_CA6B);
    z = (z ^ (z >> 13)).wrapping_mul(0xC2B2_AE35);
    z ^ (z >> 16)
}
```

An **acting cell** is a cell that takes a turn (§4.1) and survives step a of §4.4. Every acting cell draws exactly three values `r1, r2, r3`, in that order, at step b, whatever happens next, so the draw count never depends on neighbours; a cell that dies at step a draws none. Since each draw adds `0x9E37_79B9`, an acting creature's `rng_state` after its turn is its value before plus `3 × 0x9E37_79B9` (wrapping), wherever the creature ends up.

A *chance* `k/256` with draw `r` succeeds when `(r & 0xFF) < k`.

### 3.4 SplitMix64 streams

The spawn, the palette, the weather, mutations and the viewer's seeds use SplitMix64 (`state += 0x9E37_79B9_7F4A_7C15; z = state; z = (z ^ (z >> 30)) × 0xBF58_476D_1CE5_E4B9; z = (z ^ (z >> 27)) × 0x94D0_49BB_1331_11EB; z ^ (z >> 31)`, all wrapping in `u64`). "A stream seeded with `s`" starts with `state = s`. Byte `k` of an output `o` is `(o >> 8k) & 0xFF`. No stream state is carried between ticks.

- **Spawn stream** (seeded with `seed ^ t` at TICK `t`): outputs `o1, o2, o3`. `genome[k]` = byte `k` of `o1` for `k != 4`, and `genome[4]` (`drift`) = `8 + (byte 4 of o1) % 64` (`8 ..= 71`), so a newcomer's walk is diffusive with a mild outward bias (mutation may raise the gene later); `speed` is free (`0 ..= 255`). The colour jitter is `jitter_k = (byte 3 + k of o2) % 17 − 8` for `k = 0 .. 3`. `rng_state = o3 as u32` (low 32 bits).
- **Palette phases** (seeded with `seed`, once at construction): outputs `q1 .. q6`; `ph_k1 = (q_{2k+1} & 0xFFFF_FFFF) % (2 × P1)` and `ph_k2 = (q_{2k+2} & 0xFFFF_FFFF) % (2 × P2)` for `k = 0 .. 3` (§4.3).
- **Weather stream** (seeded with `seed ^ t ^ 0x5151_5151_5151_5151` at TICK `t`): `weather` outputs (§4.2).
- **Mutation stream** (seeded with `((r1 as u64) << 32) | (r3 as u64)` of the acting parent, per birth): outputs `m1, m2`; the mutation byte of `genome[k]` is byte `k` of `m1`, of `color[k]` byte `k` of `m2`. The stream is local to the birth and is not the cell's PRNG, so the three-draw rule of §3.3 holds.
- **Mutation.** A value `x` with mutation byte `b` and step `v` becomes `clamp(x as i32 + (b as i32 % (2v + 1)) − v, 0, 255)`. Genes use `v = volatility / 16` (`0 ..= 15`) of the acting parent; colour channels use `v_c = max(2, volatility / 16)`, so colour always drifts across generations.
- **Viewer stream** (seeded with `!seed`, the bitwise complement, once per process): each click takes three outputs; genome from the bytes of the first (no drift override), colour from bytes `0 .. 3` of the second, the record's PRNG seed from the low 32 bits of the third. The values are data in the logged record, so the stream needs no persistence.

## 4. The tick

### 4.1 Tick composition

The `TickHandler` (`PetriRules`) holds the run constants, the palette phases and scratch allocated at construction: the live bitmap and the acting set (§4.7), the touched bitmap and touched list (§4.8), in headless mode the final-tick copy (§7.3), and, where an observer exists, the frame machinery (§6.1). It reads a whole slot with `state.slot(i).with_owned(u64::MAX).load::<CellSlot>()` and writes one with `.store(&cell)`; `petri.command` writes through the `SlotRef` the runtime gives it. On each call `on_tick(tick_id, timestamp_ns, &StateTable)`:

0. **First call.** On the first call of this handler instance, the live bitmap is rebuilt from the table by a full scan (§4.7), the seed-hint buffer is emptied and its overflow flag cleared.
1. **Seed hints.** On every later call, the seed hints of the frame are applied, or the bitmap is rebuilt on an overflow (§4.7); the buffer is then emptied and the flag cleared. On the first call nothing is applied from the hints, since the scan of step 0 covers them.
2. **Weather** (§4.2).
3. **Spawn** (§4.3).
4. **Turns.** The live bitmap, both levels, is copied into the acting set by `memcpy`; then each cell of the acting set takes a turn (§4.4) in ascending slot index, except a cell that is not LIVE, is `DORMANT`, or is already touched (§4.8) when its turn comes.
5. **Observe** (§4.8, §6.1): the delta list is collected and, where an observer exists, published as a frame; in headless mode, at a timelapse tick, a PNG is written (§6.4) and, at the final tick, the slot region is copied (§7.3).

The runtime calls `mark_all_dirty()` after the handler returns (runtime LLD §4), so every barrier commit rewrites and rehashes the whole slot region (§9, accepted).

**Who takes a turn.** The acting set holds the cells that are LIVE and awake. A cell is skipped when it is touched before its turn: a cell a creature moved, swapped or was pushed into, a child, the spawn, a cell woken by the weather or by a write, and a breed or graze partner. Every touched cell keeps the bytes the write gave it, and one left LIVE and awake takes its next turn at the next tick. A seed hint touches nothing: a seeded cell that is LIVE and awake at the snapshot takes a normal turn. Together these give: no creature takes more than one turn per tick, and newcomers start at the next tick.

**Gauss–Seidel.** Rules read and write the live table in place. A cell's turn sees every write of the turns before it in the same tick. The ascending slot order is therefore part of the result, and it is fixed.

### 4.2 Weather

At step 2 of TICK `t`, the handler takes the `weather` outputs `w1 .. w_weather` of the weather stream (§3.4) in order and, for each, the cell `wj % (W × H)`; when that cell is LIVE and `DORMANT`, it is woken (§4.5). A cell drawn twice is woken at most once. The weather keeps the dormant interior turning over slowly: `weather` cells are probed per tick wherever they lie; with `weather = 0` nothing is probed.

### 4.3 Spawn and palette

The spawn of TICK `t` (step 3) places one creature into the nursery:

1. The nursery cells in ascending slot index (rows `y = 0 .. 8`, in each row `x = 0 .. 8`, slot `y × W + x`) are searched for the first EMPTY cell; that cell receives the spawn.
2. If no nursery cell is EMPTY, the first nursery cell in the same order that is REMAINS is overwritten by the spawn (a *revival*: a non-empty cell changes kind, and the matter count is unchanged).
3. If every nursery cell is LIVE, nothing spawns this tick. A spawn never overwrites a LIVE cell.

The spawned slot is `kind = 1`, `genome`, `rng_state` and the colour jitter from the spawn stream of TICK `t` (§3.4), `color = palette(t)` with that jitter, `energy = spawn_energy`, `age = 0`, `lineage = t as u32`, `generation = 0`, `heading = 1` (NE), `flags = 0`, `last_meal = 0`, `sleep_tick = 0`, padding and slack zero. The spawn is a write: it wakes its cell's dormant neighbours (§4.5) and is touched.

**Palette.** With `P1 = max(1, W × H / 40)`, `P2 = max(1, W × H / 17)` and `tri(u, P) = |(u mod 2P) − P|` (`0 ..= P`), channel `k` (`0` red, `1` green, `2` blue) is

`color[k] = clamp((tri(t + ph_k1, P1) × 255 / P1 + tri(t + ph_k2, P2) × 255 / P2) / 2 + jitter_k, 0, 255)`

computed in `u64` with truncating division, the sum `t + ph` taken as `(t mod 2P + ph) mod 2P`, and the jitter added in `i64`. The two triangle waves of incommensurate periods drift each channel through its whole range over `W × H / 40` and `W × H / 17` ticks, and the phases (§3.4) make each seed's palette different. Since the front advances with time, cells painted at nearby times are near each other, and the dish shows soft regions of related colour.

### 4.4 Turns

For each cell `i = (x, y)` that takes a turn (§4.1), let `c` be a copy of the slot, read when the turn begins. All changes to `c` are made on the copy and `c` is written once at the end of the turn, at its final cell (`i`, or after a move, swap or push the cell it moved into). Writes to other cells happen at the step that makes them. Reads of other cells see their current bytes. The wakes a turn causes (§4.5) are applied after every slot write of the turn, the write of `c` included. On the runway the turn is a mover's whatever the genome (step c); outside it, a cell is a *plant* when `c.speed == 0` and a *mover* otherwise. A cell *moves this turn* when it is on the runway or `c.speed != 0`.

a. **Age and death.** `c.age = c.age.saturating_add(1)`. If `c.age >= longevity`, or `c.energy == 0`, or the cell moves this turn and `c.energy <= drain` (`drain = 1 + c.metabolism / 16`), the cell **dies**: slot `i` becomes REMAINS of `c` (§2.3), a write (§4.5). The turn ends.

b. **Draws.** `r1 = draw(&mut c.rng_state)`, `r2 = draw(&mut c.rng_state)`, `r3 = draw(&mut c.rng_state)` (§3.3).

c. **Runway override.** If `i` is a runway cell, the turn continues at step e with the effective genes `speed = 255` and `drift = 255` and with no wobble, and only four outcomes exist for it on a successful step: it moves into an EMPTY target, pushes a bone whose cell beyond is on-grid and EMPTY, eats a corpse, or **clears** a bone whose cell beyond is off-grid or not EMPTY (the bone's cell becomes EMPTY; the runway cell gains no energy and does not move). Facing a LIVE `DORMANT` plant it kills it (slot `j` becomes REMAINS of `n`, §2.3), the only kill a runway cell makes. Facing an awake LIVE cell or an off-grid neighbour it turns its heading one step clockwise (`(h + 7) % 8`) and the turn ends (slot `i` ← `c`). A runway cell never swaps, splits, breeds or grazes, and kills nothing but a dormant plant. The genome bytes themselves are not changed. A plant spawned in the nursery therefore tends to walk out across the runway.

d. **Plant** (outside the runway, `c.speed == 0`):
   1. `c.energy = min(c.energy + photosynthesis, energy_cap)` (in `u64`).
   2. If `c` is fertile, `c.energy / 2 > 0`, and `scan_remains(i, c.heading)` returns direction `d` and cell `j`: **split** — `child_energy = c.energy / 2`; cell `j` becomes a child of `c` (step f) in direction `d`; `c.energy −= child_energy`.
   3. **Dormancy check.** If `c` is fertile and `scan_remains(i, c.heading)` finds no REMAINS neighbour outside the runway, `c` goes dormant (§4.5).
   4. The turn ends (slot `i` ← `c`).

e. **Mover** (every runway cell, and outside it `c.speed != 0`):
   1. `c.energy −= drain` (no underflow: step a guarantees `c.energy > drain`). Every energy comparison below uses `c.energy` after the drain.
   2. **Heading.** If the chance `drift/256` with `r1` succeeds, `c.heading` becomes `outward(x, y, r1 >> 8)` (§3.1). Otherwise, outside the runway, if the chance `c.wobble/256` with `r2` succeeds, `c.heading` turns one step: counter-clockwise when bit 8 of `r2` (`(r2 >> 8) & 1`) is `1`, clockwise when it is `0`.
   3. **Step.** If the chance `speed/256` with `r3` fails, the turn ends (slot `i` ← `c`).
   4. **Wall.** If the neighbour in `c.heading` is off-grid, `c.heading` is reflected (§3.1), or on the runway turned one step clockwise (step c), and the turn ends (slot `i` ← `c`).
   5. **Target.** Let `j` be the neighbour in `c.heading` and `n` its slot; the first branch that applies is taken:
      - **EMPTY → move.** Slot `j` ← `c`; slot `i` ← EMPTY (all zero). Slot `i` is not written again in this turn. The turn ends.
      - **Corpse → eat.** `c.energy = min(c.energy + n.energy × c.greed / 256, energy_cap)` (in `u64`, truncating); `c.last_meal = tick_id as u32`; `n.energy = 0` and slot `j` ← `n`, which stays REMAINS as a bone: eating destroys no matter. The creature does not move. The turn ends (slot `i` ← `c`).
      - **Bone, `i` and `j` outside the runway, `c` fertile, `c.energy / 2 > 0` → split.** `child_energy = c.energy / 2`; cell `j` becomes a child of `c` (step f) in direction `c.heading`; `c.energy −= child_energy`. The turn ends (slot `i` ← `c`).
      - **Bone otherwise → push or swap.** Let `b` be the cell beyond `j` in `c.heading`. If `b` is on-grid and EMPTY: **push** — slot `b` ← `n`, slot `j` ← `c`, slot `i` ← EMPTY; the three cells exchange their contents (a permutation of the creature, the bone and one EMPTY). Otherwise, outside the runway: **swap** — slot `j` ← `c`, slot `i` ← `n`; the two cells exchange their contents. The turn ends.
      - **LIVE, kin, both fertile, `i` outside the runway, `j` outside the nursery → breed.** `n` is *kin* when `dist(c, n) <= c.kinship`. If `n` is kin, `c` and `n` are fertile, `child_energy = min(c.fertility × 8 + n.fertility × 8, energy_cap) > 0`, and `scan_remains(i, c.heading)` returns direction `d` and cell `k`: cell `k` becomes a child of `c` and `n` (step f) in direction `d` with that `child_energy`; `c.energy −= c.fertility × 8`; `n.energy −= n.fertility × 8` and slot `j` ← `n`. When the cap truncates `child_energy`, the parents' surplus is lost; this is intended, and energy is not a conserved quantity. If the scan finds nothing or `child_energy` is `0`, nothing happens. The turn ends (slot `i` ← `c`).
      - **LIVE, not kin, weaker or dormant, `i` outside the runway, `j` outside the nursery → kill.** If `n` is not kin and either `n.energy < c.energy` or `n` is a `DORMANT` plant, slot `j` becomes REMAINS of `n` (§2.3), a corpse holding the plant's energy that a later turn can eat. The turn ends (slot `i` ← `c`).
      - **LIVE, not kin, not weaker, a plant, `i` outside the runway, `j` outside the nursery → graze.** If `n` is not kin, `n.energy >= c.energy` and `n.speed == 0`: `gain = n.energy × c.greed / 256` (in `u64`, truncating); `c.energy = min(c.energy + gain, energy_cap)`; `n.energy −= gain` and slot `j` ← `n`; `c.last_meal = tick_id as u32`. The creature does not move. A plant left at `energy == 0` dies at its next turn by step a. The turn ends (slot `i` ← `c`).
      - **Otherwise** (a LIVE target in the nursery, kin not both fertile, a breed whose scan finds nothing or whose child would have no energy, a stronger mover that is not kin), nothing else changes. The turn ends (slot `i` ← `c`).

f. **Child.** No child is written with `child_energy == 0`. A child written into cell `j` in direction `d` from acting cell `c` (and partner `n` for a breed):
   - `kind = 1`; `energy = child_energy`; `age = 0`; `rng_state = r2 ^ r3 ^ (tick_id as u32)`; `lineage = c.lineage`; `generation = c.generation.saturating_add(1)`; `heading = d` (the direction from the parent cell to the child cell); `flags = 0`; `last_meal = 0`; `sleep_tick = 0`; padding and slack zero.
   - **Inheritance.** A split copies `c.genome` and `c.color`. A breed takes `genome[k]` from `n` when bit `8 + k` of `r3` is `1` and from `c` otherwise (`k = 0 .. 8`), and `color[k]` from `n` when bit `16 + k` of `r3` is `1` and from `c` otherwise (`k = 0 .. 3`).
   - **Mutation.** Every inherited gene and colour channel is then mutated by the mutation stream of `c` (§3.4), genes with step `v`, colour with step `v_c`.
   - The birth is a write to cell `j` (§4.5).

**Locality.** A turn reads and writes only cells within L∞ distance 3 of cell `i`: the cell, its neighbours, the cell beyond the target (push), and the neighbours of written cells (wakes, §4.5).

### 4.5 Dormancy and waking

A plant that is fertile but has no REMAINS outside the runway to grow into, by the same clockwise scan the split uses, has nothing to do but gather energy it cannot use. It goes **dormant**: at the end of its turn (§4.4 d.3), `flags |= DORMANT`, `sleep_tick = tick_id as u32`, and its live-bitmap bit is cleared. A dormant cell takes no turn, so it neither ages nor photosynthesises while it sleeps; the energy a field of plants can yield to grazers therefore grows only through its awake plants. Movers and runway cells never go dormant. Dormancy is a scheduling state only: no rule assumes a dormant cell is fertile, and none relies on it.

**Waking** a LIVE `DORMANT` cell writes it, from its bytes at the moment of the wake: `age = age.saturating_add((tick_id as u32).wrapping_sub(sleep_tick))`, `flags &= !DORMANT`, `sleep_tick = 0`; its live-bitmap bit is set and it is touched, so it takes its next turn at the next tick. A wake wakes nobody itself.

**What wakes a cell.** The wakes of a turn are applied after all of the turn's slot writes (§4.4). For each of these writes to a cell `w`, every on-grid neighbour of `w` that is LIVE and `DORMANT` is woken, and so is `w` itself when the write left it LIVE and `DORMANT` (a breed partner or a grazed plant):

| Write | Cells `w` |
|---|---|
| move | the cell moved out of and the cell moved into |
| swap | both cells |
| push | all three cells |
| birth (split or breed) | the child's cell |
| breed | the partner's cell |
| kill | the killed cell |
| eat | the eaten corpse's cell |
| graze | the grazed plant's cell |
| clear (runway) | the cleared cell |
| death (step a) | the dying cell |
| spawn | the spawned cell |

The acting cell's own update of its slot (energy, age, heading, rng) is not a wake source. The weather (§4.2) wakes cells by draw. A viewer's seed wakes nobody (`petri.command` sees only its own slot).

### 4.6 The fill theorem

**Theorem.** After TICK `t`, with `s` `SEED` commands applied onto EMPTY cells by then, at most `t + s` cells are non-empty; in a run whose ingress log holds no `SEED` record, at most `t`.

**Proof.** Before TICK `1` every slot is zero (the log holds no initial records, §5.2). The only changes that make an EMPTY cell non-empty are the spawn into an EMPTY nursery cell, at most once per tick, and a `SEED` onto an EMPTY cell. Every other change relocates contents, converts a non-empty cell, or clears a bone:

| Change | Non-empty count |
|---|---|
| move, swap, push: the cells' contents are permuted (a move or a push leaves one EMPTY where the creature was) | unchanged |
| death, kill, revival spawn, eat (corpse to bone), graze, birth onto REMAINS: a non-empty cell changes kind or fields | unchanged |
| `SEED` onto a REMAINS cell (a LIVE target is left unchanged) | unchanged |
| spawn into an EMPTY nursery cell; `SEED` onto an EMPTY cell | +1 |
| a runway cell clears a bone it cannot push | −1 |

The count grows by at most one per tick plus one per seed, which is the bound. Clearing is the only rule that makes a non-empty cell EMPTY without moving its content, and it happens only inside the runway; it lowers the count, so the bound still holds, and outside the runway matter is never destroyed.

**Consequence.** Painting all `W × H` cells needs at least `W × H` ticks. At `tick_hz` ticks per second that is `W × H / tick_hz` seconds, 25,600 s at 2560 × 1440 and 144 Hz. The time is arithmetic on the bound, not a requirement; the requirement is the count.

### 4.7 The live bitmap

The live bitmap is derived scratch outside the table: bit `i` is `1` exactly when slot `i` is LIVE and not `DORMANT`.

- **Level 0.** `words: [u64; ceil(slot_count / 64)]`, bit `i & 63` of word `i >> 6` for slot `i`.
- **Level 1 (summary).** `summary: [u64; ceil(slot_count / 4096)]`, bit `w & 63` of `summary[w >> 6]` is `1` exactly when `words[w] != 0`.
- **Maintenance.** Every write of the handler that changes whether a slot is LIVE and awake updates both levels: setting bit `i` sets its word bit and its summary bit; clearing bit `i` clears its word bit and, when the word becomes zero, its summary bit.
- **Ascending iteration** scans `summary` for set bits and each set summary bit's word for set bits, so a pass costs `O(slot_count / 4096 + active)` word reads rather than `O(slot_count)`. The acting set (§4.1) is a `memcpy` of both levels; its bits are consumed lowest first, and a summary bit over a word that has become zero is passed over.
- **Rebuild.** A full scan of the `kind` and `flags` bytes of every slot rebuilds both levels at the first `on_tick` of each `PetriRules` instance. The table is filled by restore when `run` starts, after the handler is constructed, so the first call is the first time the handler sees the restored table. `nc-petri` never calls `StateTable::load` itself.
- **Seed hints.** `petri.command` writes LIVE cells between ticks, outside the handler, so the bitmap would miss them. `PetriSource` therefore pushes the `domain_id` of every `SEED` record its `pull` returns onto a seed-hint buffer it shares with `PetriRules` (pre-allocated, 64 entries, and an overflow flag set instead when a 65th hint arrives before the handler drains the buffer). At step 1 the handler takes each hinted index `i < W × H`, sets bit `i` to `1` exactly when slot `i` is LIVE and not `DORMANT` and clears it otherwise, and adds `i` to the delta list (§4.8) without touching it; on overflow it rebuilds the bitmap by a full scan and, since the touched list then misses cells, sets the frame stream state `LOST` (§6.1) so the observer resynchronises from a `FULL` frame. A pull ends at a TICK and stage 0 pulls again only after the handler returns (§5.2, runtime LLD §4), so the hints drained at TICK `t` are exactly those of the commands before TICK `t`.
- **Invariant.** After every call the bitmap equals the one a full scan of the table gives. The handler's writes are therefore a function of the table's bytes and the TICK's fields, the determinism condition of `NC-CORE-RT-083`, which admits handler state that equals a function of the table's bytes at the call.

### 4.8 The delta list

- **Touched set and delta list.** A touched bitmap and a listed bitmap (one bit per slot each) and a list of `u32` indices (capacity `slot_count`), all allocated at construction. Every slot the handler writes during the call (wakes, the spawn, every rule write) is *touched*: its touched bit is set, and it is *listed*. A seed hint lists its cell without touching it. A cell is appended to the list the first time its listed bit is set in the call.
- **Delta list.** At step 5 the delta list is, for every index in the list in that order, the entry (`index`, the slot's 64 bytes at the end of the call). Each slot appears once, with its final value, even when it was written several times. Where an observer exists the list is published as a frame (§6.1); then the touched and listed bits of the listed indices are cleared and the list is emptied.

## 5. Pipeline wiring

### 5.1 The pipeline and the command operator

| Builder call | Value |
|---|---|
| `layout` | `0x91` (`PETRI_COMMAND`, application layout) |
| `profile` | `0x8011` (`CELL`, application profile) |
| `slot_count` | `round_up(W × H, 1024)` |
| `operators` | `[petri.command]`; partition `[1]` |
| `tick_handler` | `PetriRules` (§4.1) |
| `source` | `PetriSource` (§5.2) |
| `sink`, `dlq` | `FileSink` on `<dir>/egress.bin`, `<dir>/dlq.bin` |
| `savepoint` | `<dir>/petri` (files `petri.a`, `petri.b`) |

`petri.command` declares layout `0x91`, profile `0x8011`, `owned_slot_bytes = u64::MAX` (it is the only operator and a seed writes a whole slot) and `owned_scratch_bytes = 0`, and holds the run constants `W × H` and `spawn_energy`. It reads only the record and the record's own slot. It returns `DROP` for every command it accepts, so egress stays empty; a malformed command is `REJECT`ed before any write and dead-lettered as `OPERATOR_REJECT` (ABI LLD §5 step 6, §9). A record with `domain_id >= slot_count` never reaches it: host validation dead-letters it as `DOMAIN_OUT_OF_RANGE` (ABI LLD §5).

Commands are layout `0x91` data records with `status_flag = NORMAL`, `sequence_id` = the record's index in the ingress log, `timestamp_ns = 0`, `record_flags = 0` (no CRC), and zero `op_scratch`, `dlq_op_index` and `dlq_reason` (ABI LLD §3, §7.1).

| `category_code` | Command | `domain_id` | `primary_value` | `secondary_value` | Payload |
|---|---|---|---|---|---|
| `1` | `SEED` | the cell, `< W × H` | `0` | the PRNG seed in bits `0..31`; bits `32..63` zero | `[0..8]` genome, `[8..11]` colour r, g, b; `[11..64]` zero |

- A `SEED` into a cell whose `kind` is EMPTY or REMAINS writes it LIVE: `kind = 1`, the record's genome and colour, `energy = spawn_energy`, `age = 0`, `rng_state = secondary_value as u32`, `lineage = 0`, `generation = 0`, `heading = 1` (NE), every other byte zero (awake).
- A `SEED` into a LIVE cell changes nothing.
- `REJECT`: an unknown `category_code`; a non-zero `primary_value`; a non-zero bit `32..63` of `secondary_value`; a non-zero payload byte `11..64`; `W × H <= domain_id < slot_count` (a padding slot). Every check reads only the record and the operator's constants.

### 5.2 `PetriSource`: the clock and the ingress log

`PetriSource` implements `Source` with the log-backed pattern of `docs/intent/zoo/ants/ants-design.md` §5.2: it generates the run's records and appends every record it returns to `<dir>/ingress.bin`, whose record `k` is the pipeline's ingress record `k`.

- **No initial records.** The first record of every run is TICK `1`.
- **Frames.** The source emits frames `t = 1, 2, …`: up to 64 queued viewer `SEED` commands in the order they were queued (more wait for later frames), then TICK `t` (§3.2), then a CHECKPOINT when `t % checkpoint_every == 0` or a checkpoint was requested (§5.3, §7.2) since the previous frame was generated. Control records carry zero in every field of the ABI's control zero-list (ABI LLD §4) and no CRC. No record is ever placed between a TICK and the CHECKPOINT that follows it.
- **Pulls.** A `pull` returns records in order and ends with the first TICK it returns, followed by that TICK's CHECKPOINT when one follows and the buffer has room, whatever `buf.len()`; when the buffer has no room the CHECKPOINT is the first record of the next `pull`, so a `pull` with `buf.len() == 1` returns one record at a time (as ants §5.2, which restore's single-record re-read relies on).
- **Epoch numbering.** A CHECKPOINT's `sequence_id` is one more than the `sequence_id` of the previous CHECKPOINT in the log, `1` for the first: epoch `k` is the `k`-th barrier of the log. Without checkpoint requests, epoch `k` follows TICK `k × checkpoint_every`.
- **Log discipline** (as ants §5.2). Every record is appended before `pull` returns it, and a `pull` that returns a CHECKPOINT first calls `fdatasync` on the log. Opening the log truncates a partial trailing record. `seek(i)` below the log length replays log records from `i` on; at the log length it continues generation at once; above it, the next `pull` returns `0`, so a restore whose savepoint names a cursor beyond the log fails with `NC-E-INPUT-MISMATCH` and the source appends nothing. `len_records()` returns `Some` of the log's current length in records.
- **Continuing after the log.** Generation picks up after the last logged TICK `t`, with the next CHECKPOINT numbered from the last logged one. A log whose last record is TICK `t` with `t % checkpoint_every == 0` first gets its CHECKPOINT appended (the completion rule). A log that ends with `n` `SEED` records after its last TICK (a frame cut mid-append) continues that frame: the generated frame holds the logged `n` commands, replayed, then at most `64 − n` newly queued ones, then its TICK. A requested CHECKPOINT that was not logged was never committed, so it is not re-created.
- **Seed hints.** Every `SEED` record a `pull` returns, generated or replayed, has its `domain_id` pushed onto the seed-hint buffer before `pull` returns (§4.7).
- **Ending input.** `pull` returns `0` after a quit (§7.2) or, in headless mode, once TICK `--ticks` and its CHECKPOINT, if due or requested, have been returned. A run that ends between barriers commits nothing (runtime LLD §4); the log keeps the frames after the last barrier, so the next start replays them and reaches the same state.

### 5.3 Pacing, pause and checkpoint requests

Generated frames are paced in windowed mode at `tick_hz` against a monotonic clock that the source reads through a `PacingClock` trait (the tests inject a virtual one); the handler reads no clock. `Controls::pause` makes the source finish the current frame and then block before generating the next until `Controls::resume` or a quit; no generated tick or barrier flows while paused. Replayed log records are never paced and never paused, and headless frames are not paced (as ants §5.3).

`Controls::checkpoint` (`S`) sets a request that the next generated frame consumes: that frame's TICK is followed by a CHECKPOINT whatever `t % checkpoint_every` is, and a frame that is due a CHECKPOINT anyway gets exactly one. A request made while paused or while the log is replaying applies to the first frame generated afterwards.

### 5.4 Run directory, manifest and start-up order

A run lives in `--dir` (default `petri-run`), which `nc-petri` creates when it is absent: the six run files `petri.a`, `petri.b`, `ingress.bin`, `egress.bin`, `dlq.bin` and `manifest`, and the folder `frames/` for PNGs (§6.4), created on the first PNG write.

`manifest` is a text file of `key=value` lines, one per key, in this order and format: `size=WxH` (decimal cells), `seed=`, `slot_count=`, `tick_hz=`, `checkpoint_every=`, `spawn_energy=`, `photosynthesis=`, `energy_cap=`, `longevity=`, `weather=` (each decimal). **Manifest validation**, shared by `nc-petri` and `nc-petri png`: every key present once, in order, parsed as decimal, inside its range of §2.4, with `slot_count == round_up(W × H, 1024)`; a failure exits `65` (`EX_DATAERR`).

A start with no manifest is a fresh start and writes it, provided none of the other five run files exists; a start with a manifest resumes: the pipeline restores from the savepoint pair when one exists, the source replays the log, and every run constant comes from the manifest. A flag given on the command line conflicts when its value, rendered in the manifest's format, differs textually from the manifest's line (`--fps` is the `tick_hz` line). On a resume the monitor is not consulted: size and tick rate are the manifest's, and the renderer scales (§6.2).

Start-up checks run in the order of the sub-HLD, and nothing is written before the step that writes it:

1. flag parsing and ranges (exit `64`); then, when `--fresh` is not given and `<dir>/manifest` exists, manifest validation (exit `65`), and every value not given as a flag is taken from the manifest;
2. in windowed mode: on a fresh start, the monitor (§7.1) supplies the size and tick rate not given as flags, and a monitor size outside `8 ..= 16,384`, or no monitor while `--size` is not given, exits `64`; a grid with `slot_count >= 2^26` exits `64`; then the adapter and surface checks of §6.2 (exit `69`);
3. `--fresh` deletes exactly the six run files and the folder `frames/`;
4. the run-directory checks (exit `64`): run files without a manifest, a flag that conflicts with the manifest, `spawn_energy > energy_cap` over the effective values, and `--ticks T` not above the id of the last TICK in the ingress log;
5. on a fresh start, `--dir` is created when absent and the manifest is written.

## 6. Rendering

### 6.1 Frames and the frame queue

An *observer* consumes frames: the renderer thread in windowed mode (the tests attach a test observer). Without an observer, which is every headless run, the handler publishes no frames and allocates no frame machinery.

A *frame* is a tick id, a kind (`DELTA` or `FULL`) and a payload: for `DELTA`, the tick's delta list (§4.8) as 68-byte entries (`index: u32`, then the slot's 64 bytes); for `FULL`, the whole slot region (`slot_count × 64` bytes), an observation copy of the table (`NC-CORE-RT-083`).

- **Every frame, in order.** The observer applies every published frame, in tick order. It never skips a frame to reach a newer one: a skipped delta would leave its slots stale.
- **Buffers.** At construction the handler allocates `--frame-queue` frame buffers (`Vec`s) of base capacity `max(1, 4 × slot_count / frame_queue)` entries and one full-frame buffer of `slot_count × 64` bytes. The observer returns every buffer it has applied or discarded through a return channel, the full-frame buffer always before it sets `RESYNC`. Growing a frame buffer for a delta list longer than its capacity is the one allocation the handler makes inside `on_tick`, and never per record. A returned buffer that would bring the pooled capacity above `4 × slot_count` entries is dropped by the observer, which returns a new buffer of base capacity in its place, so the pool never exceeds `--frame-queue` buffers nor `4 × slot_count` entries.
- **The queue.** The handler hands frames to the observer through a bounded queue and never blocks. A `DELTA` frame *fails to be queued* when the queue already holds `--frame-queue` frames, when no pooled buffer is available, or when the frames in the queue would hold more than `4 × slot_count` entries with it.
- **Stream state.** One atomic value shared by handler and observer: `STREAMING`, `LOST`, `RESYNC`. It starts at `RESYNC`, so the first frame of every handler instance is `FULL`: the observer's mirror starts at zero and the restored table need not be.
- **Loss.** When a `DELTA` frame fails to be queued, or a seed-hint overflow (§4.7) leaves the tick's delta list incomplete, the handler returns the frame's buffer to its pool, sets `LOST`, and publishes no `DELTA` frame while the state is not `STREAMING`.
- **Discard and request.** When the observer finds `LOST`, it discards every frame in its queue, returns their buffers, and then sets `RESYNC`.
- **Resynchronise.** At step 5 of a call that finds `RESYNC`, the handler copies the slot region into the full-frame buffer, queues it as a `FULL` frame tagged with the tick id in place of that tick's `DELTA` frame, and sets `STREAMING`. The queue is empty at that moment, since no `DELTA` frame is published outside `STREAMING` and the observer emptied it, so a `FULL` frame is only ever queued into an empty queue. Deltas resume at the next tick.
- **Structural guarantee.** A mirror that starts at zero and applies, in order, every frame the handler published (a `FULL` frame replaces the mirror; a `DELTA` frame writes each entry's 64 bytes at `index × 64`) equals the slot region after the frame's tick.

The observer applies each frame to the GPU slot mirror (§6.2) and to the CPU colour mirror (§6.4).

### 6.2 GPU path

The window is `winit` 0.30 (`ApplicationHandler`, `EventLoop::run_app`): a borderless fullscreen window on the monitor of §7.1, opened at step 2 of the start-up order (§5.4). Rendering is `wgpu` 30.x, presented with `PresentMode::Fifo`. The surface format must be a non-`Srgb` 8-bit format, so the bytes on screen are the colour bytes of §6.3; a surface that offers none exits `69`.

- **Slot mirror.** One storage buffer of `slot_count × 64` bytes (`STORAGE | COPY_DST`), viewed as `array<u32>`: word `index × 16 + w` is bytes `4w .. 4w + 4` of slot `index`.
- **Adapter check.** The device is requested with `max_storage_buffer_binding_size` and `max_buffer_size` of at least `slot_count × 64` (each the larger of that value and the default), with compute shaders and storage buffers in the compute and fragment stages. When the adapter's limits are below those values or a capability is missing, the windowed mode exits `69` naming the missing capability, at step 2 of the start-up order (§5.4), before any file is created or changed (as ants §6.2). The headless mode needs no adapter.
- **`FULL` frame.** One `queue.write_buffer` of the region into the mirror at offset `0`.
- **`DELTA` frame.** The entries go in chunks of at most 65,536 entries: each chunk is written with `queue.write_buffer` into a delta buffer of `65,536 × 68` bytes, its entry count into a uniform, and a compute pass (`@workgroup_size(64)`, `ceil(count / 64)` workgroups) in which invocation `k < count` copies the sixteen words of entry `k` to mirror words `index × 16 .. index × 16 + 16`; each chunk is submitted before the next is written, so chunks apply in order. Indices within a frame are distinct, so invocations never race.
- **Draw.** A fullscreen triangle per frame. For the fragment at framebuffer pixel `(px, py)` (from `@builtin(position)`, origin top-left) of a surface of `sw × sh` pixels, all in `u32`:
  - `x = px × W / sw`, `y_from_bottom = (sh − 1 − py) × H / sh` (nearest-neighbour scaling; with `sw == W` and `sh == H`, `x = px` and `y_from_bottom = H − 1 − py`);
  - `index = y_from_bottom × W + x`;
  - word `index × 16` holds `kind` (bits `0..7`) and `color` (bits `8..31`, r, g, b); the colour is that of §6.3, output as `vec4(f32(r) / 255, f32(g) / 255, f32(b) / 255, 1)`.
- Floating point exists only in this path; it reads slot bytes and writes pixels, and nothing returns to the simulation.

### 6.3 Colour mapping

`colour(slot) -> [u8; 3]`, the same integer function on the GPU (in `u32` arithmetic in the shader), in the CPU colour mirror and in every PNG:

| `kind` | Colour |
|---|---|
| `1` LIVE (plants and dormant cells included) | `color` |
| `2` REMAINS (corpse or bone) | each channel `color[k] × 55 / 100` (truncating) |
| `0` EMPTY and any other value | background `#000000` |

Plants and dormant cells are drawn like any other creature; a distinct colouring is deferred (§10).

### 6.4 CPU colour mirror and PNG

- **Colour mirror** (windowed). `W × H × 4` bytes in slot order (cell `i` at bytes `4i .. 4i + 4`: r, g, b, 255), kept by the observer from the same frames: a `FULL` frame recomputes every cell, a `DELTA` entry with `index < W × H` recomputes that cell.
- **PNG format.** `png` crate, 8-bit RGB, no interlacing, no ancillary chunks, fixed compression settings, `W × H` pixels; PNG row `0` is the top of the screen, grid row `H − 1`, so PNG row `r` is grid row `H − 1 − r`.
- **File names.** `<dir>/frames/<tick:020>.png`, `tick` the picture's tick id zero-padded to twenty digits. A picture of a given tick is written once per process even when both `P` and the timelapse ask for it; a replay that reaches the same tick rewrites a byte-identical file.
- **PNG writer** (windowed). Encoding runs on a PNG writer thread fed with copies of the colour mirror in one of two buffers allocated at start; when both are busy, the observer waits for one. The handler never waits for it: while the observer waits, the frame queue absorbs the delay or the stream resynchronises.
- **`P`** (`Controls::png`) makes `nc-petri` write the picture of the last frame the observer applied. It is ignored while the observer awaits a `FULL` frame.
- **Timelapse, windowed.** With `--timelapse-every N > 0`, after applying a frame whose tick id is a multiple of `N`, the observer writes the picture. It is best effort: a tick whose frame was discarded or replaced by a `FULL` frame of a later tick (§6.1) writes no file.
- **Timelapse, headless.** With `--timelapse-every N > 0`, at step 5 of every TICK whose id is a multiple of `N` the handler maps the slot region through `colour` and encodes and writes the PNG before it returns. The set of files is a function of the run; the stall is accepted in headless mode.
- **Headless `--png PATH`.** The picture of the final-tick copy (§7.3), written after `run` returns `Ok`.

### 6.5 `nc-petri png`

`nc-petri png [--dir D] OUT.png` (`D` defaults to `petri-run`) renders the committed picture of run directory `D` without running the dish:

1. Parse the arguments (at most `--dir D` and exactly one output path; exit `64` otherwise, before any file is read or written).
2. Read and validate `D/manifest` (§5.4); a missing or malformed manifest exits `65`.
3. Run `savepoint::verify` on `D/petri.a` and `D/petri.b` and select the valid file with the greater `epoch_id`; when neither is valid or present, exit `66` (as `savepoint export`). A selected header whose `profile_id` is not `0x8011` or whose `slot_count` is not the manifest's exits `65`.
4. Read the selected file's slot region (bytes `4096 .. 4096 + slot_count × 64`) and check `savepoint::merkle_root` of those bytes against the header's `state_root`, exiting `65` on a mismatch, so a commit racing the read cannot yield a torn picture.
5. Map cells `0 .. W × H` through `colour` and write `OUT.png` in the format of §6.4; a failure to write it exits `74`.

The committed savepoint at epoch `k` is the slot region after the TICK that precedes CHECKPOINT `k`, so its PNG equals the picture a headless `--png` run ending at that tick writes.

### 6.6 Headless render check

The renderer's shaders and buffers run on the software adapter (`force_fallback_adapter: true`; Mesa `lvp` on the reference machine, AGENTS.md) against a hand-built `64 × 36` table (`slot_count` 3,072, the padding zero) whose cells cover every kind (EMPTY, LIVE awake and dormant, corpse, bone and an unused `kind` value) and distinct colours derived from the cell index. The table reaches the mirror as one `FULL` frame followed by one `DELTA` frame that rewrites a scattered subset of cells, so both upload paths are exercised.

- Drawn into a `64 × 36` `Rgba8Unorm` texture, copied to a buffer and read back, the pixel at column `x` and texture row `35 − y` equals `colour(slot y × 64 + x)` with alpha 255, for every cell.
- Drawn into a `128 × 72` texture, the pixel at `(px, py)` equals `colour` of cell `(px / 2, (71 − py) / 2)`.

Each check compares every pixel with the mapping of the slot under it; it proves stride, word offsets, the bottom-left origin and the scaling, with no reference image. When no adapter with compute shaders and fragment-stage storage buffers can be created, the test reports `unavailable` and is skipped, the convention of the sub-HLD.

## 7. CLI and controls

### 7.1 Flags and the monitor

`nc-petri [flags]` and `nc-petri png [--dir D] OUT.png` (§6.5):

| Flag | Range | Default | In manifest |
|---|---|---|---|
| `--size WxH` | each `8 ..= 16,384`; windowed `slot_count < 2^26` | windowed fresh start: the monitor's physical size; headless: `2560x1440` | yes (`size`) |
| `--max-fps M` | `20 ..= 1000` | `144` | no |
| `--fps F` | `1 ..= 1000` | windowed fresh start: `clamp((refresh_mhz + 500) / 1000, 20, M)`, `refresh_mhz` `60,000` when the monitor reports none; headless: `clamp(144, 20, M)` | yes (`tick_hz`) |
| `--seed S` | `u64` | `1` | yes |
| `--checkpoint-every C` | `1 ..= 2^32 − 1` ticks | `tick_hz × 300` | yes |
| `--spawn-energy E` | `1 ..= 4,294,967,295`, and `<= energy_cap` (§5.4 step 4) | fresh start: `min(energy_cap, 4 × (W + H))` with the run's `energy_cap`, `W` and `H` | yes (the effective value) |
| `--photosynthesis P` | `0 ..= 65,535` | `1` | yes |
| `--energy-cap X` | `1 ..= 4,294,967,295` | `65535` | yes |
| `--longevity L` | `1 ..= 4,294,967,295` ticks | `65536` | yes |
| `--weather K` | `0 ..= 2^20` probes per tick, `0` off | `max(8, 256 × W × H / 3,686,400)` | yes |
| `--timelapse-every N` | `0 ..= 2^32 − 1` ticks, `0` off | `0` | no |
| `--frame-queue Q` | `1 ..= 65,536` frames | `1024` | no |
| `--dir D` | path | `petri-run` | — |
| `--fresh` | — | off | — |
| `--headless` | — | off | — |
| `--ticks T` | `1 ..= 2^63` (absolute last tick id) | required with `--headless` | no |
| `--png PATH` | path, headless only | none | no |

An unknown flag, a flag outside its range, `--headless` without `--ticks`, and `--ticks` or `--png` without `--headless` exit `64` (`NC-E-USAGE`) at step 1 of the start-up order (§5.4); the checks of steps 2 and 4 also exit `64`. A windowed adapter or surface lacking §6.2's capabilities exits `69` (`EX_UNAVAILABLE`) at step 2. When `run` returns an error, `nc-petri` exits with the code the runtime assigns to it (runtime LLD §7, `NcError::exit_code_of`).

**Monitor.** The start-up logic takes the monitor as a value `Monitor { w, h, refresh_mhz: Option<u32> }` (the tests inject one): the primary monitor, or the first available monitor when there is no primary, converted from `winit`. It is read only on a windowed fresh start, and only for the values not given as flags; with no monitor and no `--size`, `nc-petri` exits `64` naming `--size`.

### 7.2 Controls

`Controls` is the zoo's control handle, shared by the window and the headless tests: `pause()`, `resume()`, `checkpoint()`, `png()`, `seed(x, y)` (queue a `SEED` at cell `(x, y)` with genome, colour and PRNG seed from the viewer stream, §3.4), `quit()`, and `finished()`, which is `true` once the pipeline's `run` has returned.

| Input (windowed) | Action |
|---|---|
| `Esc` or window close | `Controls::quit`: the source requests a CHECKPOINT after the next TICK, as `S` does, returns that frame, then returns `0` from its next `pull`; `nc-petri` waits for `run` and exits `0` when it returns `Ok`, else with the runtime's exit code (§7.1) |
| `Space` | `Controls::pause` at the next frame boundary; when paused, `Controls::resume` (§5.3) |
| `S` | `Controls::checkpoint`: a CHECKPOINT after the next generated TICK (§5.3) |
| `P` | `Controls::png`: write the current picture (§6.4) |
| left mouse button | `Controls::seed` at the cell `cursor_to_cell` gives; a press it maps to no cell is ignored |

`cursor_to_cell(cx, cy, sw, sh, W, H) -> Option<(u32, u32)>` is a pure function from the cursor position (`f64` physical pixels) on an `sw × sh` surface: with `px = floor(cx)` and `py = floor(cy)`, it is `None` unless `0 <= px < sw` and `0 <= py < sh`, and otherwise `(px × W / sw, (sh − 1 − py) × H / sh)`, the shader's mapping (§6.2). A queued command enters the log with its frame, so a replay repeats it exactly.

### 7.3 Headless mode

`--headless --ticks T` builds the same pipeline with no window, no observer and unpaced frames, and ends input after TICK `T` and its CHECKPOINT when one is due or requested. `PetriRules` is given `T` as its final tick: at the end of TICK `T`'s `on_tick` (after step 5) it copies the slot region into a buffer allocated at construction (headless only), an observation copy; no hashing runs inside `on_tick`. Because `T` lies above every logged TICK (§5.4 step 4), the handler always runs TICK `T`. After `run` returns `Ok`, `nc-petri` computes from that copy the counts of LIVE and REMAINS cells and `savepoint::merkle_root`, writes the `--png` picture when asked, and prints one JSON line to stdout:

```json
{"w":2560,"h":1440,"slot_count":3686400,"ticks":T,"last_epoch":E,"state_root":"<64 hex>","live":0,"remains":0,"spawns":0,"tick_ns":{"p50":0,"p99":0,"max":0},"wall_ns":0}
```

`ticks` is `T`, the absolute id of the last tick handled. `last_epoch` is the `sequence_id` of the last CHECKPOINT this run committed, `0` when it committed none. `state_root`, `live` (dormant cells included) and `remains` describe the table after TICK `T`, so two runs compare by one string. `spawns` is the number of spawns, revivals included, that this process's handler performed, replayed ticks included. `tick_ns` is the distribution of intervals between consecutive pulls that return a TICK, measured by the source; `wall_ns` is the wall time of `run`. When `run` returns an error, nothing is printed or written and `nc-petri` exits with the runtime's code. These numbers are what `zoo/petri/RESULTS.md` records, with the platform declared.

## 8. Testing

### 8.1 Simulation (headless, `cargo test -p nc-petri`)

- **Layout.** `offset_of!` and `size_of` asserts for `CellSlot` against §2.2.
- **Commands.** Each `SEED` case of §5.1, including every `REJECT` condition, a seed onto a LIVE cell and a `domain_id` beyond `slot_count` (dead-lettered by the host), on a pipeline over a log of hand-built records, checked through the DLQ and the committed slots.
- **Spawn and palette.** The nursery search order, a revival when the nursery holds no EMPTY cell, no spawn with a full LIVE nursery, the drift floor, and the byte mapping of the spawn stream and the palette formula against a hand-computed SplitMix64.
- **Rules.** Unit tests for each step and branch of §4.4 on hand-placed cells: death by age, starvation and zero energy; the runway override; plant growth, split and dormancy; drift with the weighted outward choice, wobble in both directions, the wall reflection including corners; move, eat (corpse to bone), split onto a bone, push, swap, breed (with and without a REMAINS neighbour), kill, graze and the no-op cases including targets in the nursery; child fields, inheritance bits, mutation clamping and the colour floor. A test checks that every acting creature's `rng_state` advanced by exactly `3 × 0x9E37_79B9`, and that a touched cell takes no turn in the tick that touched it.
- **Rule test setup.** Rule tests use grids of at least 40 × 40, place the cells under test at L∞ distance at least 3 from the runway (`max(x, y) >= 35`) unless the test is of the runway, run with `weather = 0`, and choose `rng_state` values by search so that the draws take the branches the test needs.
- **Dormancy and weather.** Each write of the §4.5 table wakes exactly the dormant cells it names, after the turn's slot writes; a wake adds the slept ticks to `age`; the weather wakes the drawn dormant cells and nothing else.
- **Oracle.** A plain reference implementation of §4 (a `Vec<bool>` acting set and a full scan per tick, no bitmaps, no hints) runs beside `PetriRules` over random seeds and random `SEED` commands on `64 × 36` grids; the tables are compared slot for slot after every tick, and the fill theorem (`non_empty <= t + s`, `<= t` with no seeds, and any decrease matched by bones cleared on the runway) is asserted after every tick.
- **Live bitmap.** After every tick of the oracle runs, the maintained bitmap and summary equal a full-scan rebuild; a seeded cell takes its turn at the tick after its command; a frame with more than 64 seeds (a hand-built log) takes the overflow path.
- **Frames.** With a test observer on the oracle runs, a CPU slot mirror starting at zero and applying every published frame in order equals the slot region after every tick; with a queue bound of `1`, the loss, discard, `FULL` frame and resumption of §6.1 restore equality at the first `FULL` frame; the pool never exceeds its bounds.
- **Source.** `pull` with `buf.len() == 1` and with a long buffer around a TICK and its CHECKPOINT; `len_records`; a log shorter than the savepoint's cursor fails restore with `NC-E-INPUT-MISMATCH` and leaves the log unchanged; a log cut after a TICK without its CHECKPOINT and one cut inside a frame's seeds; checkpoint requests, the checkpoint at quit and epoch numbering; pause with a virtual `PacingClock`.
- **Per-epoch comparison** as ants §10.1. **Determinism:** two fresh runs with the same parameters agree at every epoch; a run stopped with `stop_at_epoch(E)` and resumed agrees with an uninterrupted one at every later epoch; a run ended between barriers and restarted with a later `--ticks T` prints the `state_root` of an uninterrupted run to `T`.
- **PNG.** A headless run ending at TICK `k × checkpoint_every` with `--png` writes a file byte-identical to `nc-petri png` of its directory; headless timelapse files are identical across two runs; each exit of §6.5.
- **CLI.** Every exit-64 and exit-65 case of §5.4 and §7.1 before any file is created or changed, with injected `Monitor` values; manifest contents; `--fresh`; the JSON keys and `last_epoch`; `cursor_to_cell` at the edges and outside the surface.

### 8.2 Rendering

The headless render check of §6.6 on the software adapter. The window, the surface format, the PNG writer thread and the mouse are window-only and checked by running the exhibit natively.

### 8.3 Spec map

| Section | Specs |
|---|---|
| §2 slots and kinds | `NC-ZOO-PETRI-SIM-001`, `NC-ZOO-PETRI-SIM-002`, `NC-ZOO-PETRI-SIM-062` |
| §2.1, §5.1 pipeline and commands | `NC-ZOO-PETRI-SIM-003` – `NC-ZOO-PETRI-SIM-006`, `NC-ZOO-PETRI-SIM-047` |
| §3.4, §4.1 – §4.3 composition, weather, spawn and palette | `NC-ZOO-PETRI-SIM-007` – `NC-ZOO-PETRI-SIM-010`, `NC-ZOO-PETRI-SIM-048`, `NC-ZOO-PETRI-SIM-053`, `NC-ZOO-PETRI-SIM-061` |
| §3, §4.4 turns | `NC-ZOO-PETRI-SIM-011` – `NC-ZOO-PETRI-SIM-029`, `NC-ZOO-PETRI-SIM-049`, `NC-ZOO-PETRI-SIM-054`, `NC-ZOO-PETRI-SIM-055`, `NC-ZOO-PETRI-SIM-063`, `NC-ZOO-PETRI-SIM-064` |
| §4.5 dormancy and waking | `NC-ZOO-PETRI-SIM-050` – `NC-ZOO-PETRI-SIM-052` |
| §4.6 fill theorem | `NC-ZOO-PETRI-SIM-030`, `NC-ZOO-PETRI-SIM-031` |
| §4.7, §4.8 live bitmap, seed hints, scratch | `NC-ZOO-PETRI-SIM-032` – `NC-ZOO-PETRI-SIM-036` |
| §3.2, §5.2 source, log and command records | `NC-ZOO-PETRI-SIM-037` – `NC-ZOO-PETRI-SIM-042`, `NC-ZOO-PETRI-SIM-056` – `NC-ZOO-PETRI-SIM-060` |
| determinism (§8.1) | `NC-ZOO-PETRI-SIM-043` – `NC-ZOO-PETRI-SIM-045` |
| §4.8, §6.1 delta list and frames | `NC-ZOO-PETRI-VIEW-001` – `NC-ZOO-PETRI-VIEW-006`, `NC-ZOO-PETRI-VIEW-023` |
| §6.2, §6.3 GPU path and colours | `NC-ZOO-PETRI-VIEW-007` – `NC-ZOO-PETRI-VIEW-010`, `NC-ZOO-PETRI-VIEW-021`, `NC-ZOO-PETRI-VIEW-029` |
| §6.4, §6.5 colour mirror, PNG, `nc-petri png` | `NC-ZOO-PETRI-VIEW-011` – `NC-ZOO-PETRI-VIEW-018`, `NC-ZOO-PETRI-VIEW-024` – `NC-ZOO-PETRI-VIEW-028` |
| §6.6 render check | `NC-ZOO-PETRI-VIEW-019`, `NC-ZOO-PETRI-VIEW-020` |
| §5.3, §5.4, §7 CLI, start-up order, monitor, controls, headless | `NC-ZOO-PETRI-CLI-001` – `NC-ZOO-PETRI-CLI-015`, `NC-ZOO-PETRI-CLI-017` – `NC-ZOO-PETRI-CLI-027` |
| §10 deferred | `NC-ZOO-PETRI-SIM-046`, `NC-ZOO-PETRI-VIEW-022`, `NC-ZOO-PETRI-CLI-016` |

### 8.4 Measurements

`zoo/petri/RESULTS.md` records, with the platform declared: the headless tick-interval distribution at 2560 × 1440 over the first 100,000 ticks; the non-empty, active and dormant populations over time; the barrier commit stall (a whole-region commit, §9); and the windowed frame rate. None of these numbers appears in EARS.

## 9. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Entity storage | One 64-byte slot per cell of the grid; a creature is the content of a cell | One slot per creature with a position field | Cell = slot makes the slot region the picture: the GPU reads pixel `(x, y)` from slot `y × W + x` with no lookup, a savepoint renders without the process, and neighbour access is index arithmetic. Slot per creature would need a position index rebuilt every tick and a scatter to draw, and the savepoint would no longer be an image. |
| Where matter enters | An 8 × 8 nursery where every creature acts as a fast outward mover, a nursery cell never gives birth or grazes, and no birth, kill or graze targets a nursery cell; the spawn takes the first EMPTY nursery cell, else revives the first REMAINS one | Four fixed spawn cells at the corner; spawning only onto EMPTY | Four cells are blocked by their first occupants (a plant, or movers turned back by the walls) and spawning stops for good. A nursery that empties itself outward keeps the entry open, and reviving remains keeps spawning when the nursery has filled with the dead, without adding matter. |
| Where births land | Only onto REMAINS outside the runway (a corpse or bone is recycled into a child) | Births onto EMPTY neighbours; births onto runway remains | Births onto EMPTY would add matter anywhere, break the fill theorem and fill the screen in minutes. Recycling bodies keeps the only source of matter at the nursery, and it ties reproduction to death. A birth on the runway would be a matter sink: runway cells kill the dormant child and clear its bone, so the runway would destroy about one cell of matter per tick and cancel the spawn. |
| What eating leaves | A bone: the corpse's energy is taken, the cell stays REMAINS | Eating empties the cell | Emptying destroys matter: the non-empty count can fall and the dish never fills. Bones keep every cell that was ever painted outside the runway, so the painted area there only grows. |
| Bones in a mover's path | Push the bone one cell ahead when the cell beyond is EMPTY, else swap places with it | Bones block movement | Bones accumulate behind the front; if they blocked movers, the nursery and the paths out of it would wall up. Pushing carries matter outward to the front and swapping lets movers pass through a field of bones, both as permutations, so no matter is created or destroyed. |
| Plants with nothing to do | Dormancy: a fertile plant with no REMAINS neighbour sleeps, taking no turn, until a neighbouring write or the weather wakes it | Every LIVE cell takes a turn every tick | A filled dish is mostly plants surrounded by plants; giving each a turn every tick makes the tick cost proportional to the painted area, millions of cells at 2560 × 1440, for cells whose turn changes nothing but their energy. Sleeping them keeps the acting set at the frontier, and a write nearby is exactly the event that can give a plant something to do. |
| Waking the interior | `weather` random probes per tick, by default scaled with the grid; a run constant so tests can set it to `0` | No random waking; waking only by neighbouring writes | Without probes, a settled interior never changes again, and plants that went dormant would never age or die. A fixed number of probes per tick bounds their cost and slowly turns the interior over. |
| Plants at the energy cap | Grazing: a mover that is not kin and not stronger takes `greed / 256` of a plant's energy | Only kills, which need a stronger mover | Plants at the cap are stronger than any mover, so without grazing they are unkillable; once the dish fills, the nursery is walled in by such plants and no new lineage ever enters. Grazers cut paths through plant fields that the plants then regrow on. |
| Mover drain | `1 + metabolism / 16` per turn | `metabolism` per turn | A random gene near 128 would kill a mover carrying 4,096 energy in about 32 ticks, before it leaves the corner; the scaled drain of 1 to 16 gives movers hundreds to thousands of turns. |
| Outward direction | A weighted choice among E, NE and N whose mean step is parallel to `(x, y)` | The L∞-normalised `toward((x, y), 1)` | `toward` truncates to E below the diagonal and N above it, so every mover converges on the two axes and the diagonal; the weighted choice makes the front advance radially. |
| Spawned drift | `drift = 8 + byte % 64` (`8 ..= 71`) | A free drift gene; a strong floor `64 + byte % 192` | Inside the nursery the override drives every newcomer out, so outside it a mild outward bias over a diffusive walk is enough, and mutation can raise the gene. A strong floor sends every mover with a dish-crossing lifetime in a straight line to the far walls, where they paint a frame around an unpainted dish. |
| Runway | The override applies to the 32 × 32 runway, `max(x, y) < 32`, while the spawn zone and the target-side protections stay on the 8 × 8 nursery | Widening the nursery itself | With a weak spawned drift the ring just outside an 8 × 8 nursery moves slowly, a newcomer cannot pass live kin, and the exit jams with the nursery full of LIVE cells. A 32-wide runway gives an exit perimeter four times the nursery's, crossed at full speed. Widening the nursery would also forbid births and kills over 1,024 cells and move the spawn candidates. |
| Dormant plants | Defenceless: a non-kin mover outside the runway, and any runway cell, kills a dormant plant whatever its energy | A plant-free clearing around the corner; letting movers swap through dormant plants | Dormant plants at the energy cap form a mosaic around the corner that nothing can move or kill, enclosing the runway and blocking the spawn. A clearing only moves the wall one ring further out, and swapping through plants doubles the acting load without ever breaking the wall. The kill leaves a corpse with the plant's energy, which feeds the next turn. |
| A bone a runway cell cannot push | Cleared: the bone's cell becomes EMPTY | Swapping with it; waiting until a push is possible | Swapping pumps bones inward into the nursery. Waiting deadlocks once the runway is solid: a push needs an EMPTY cell beyond, a jam has none, and the spawn stays blocked for good. Clearing destroys matter only inside the runway, which the fill bound allows. |
| What a runway cell may do | Move into EMPTY, push a bone into EMPTY, eat a corpse; otherwise turn one step clockwise | Letting runway cells swap with bones and kill weaker non-kin | Swaps carry bones inward a step at a time until the nursery is a reservoir of bones and most spawns are revivals, and runway cells at full spawn energy kill nearly every weaker creature at the runway edge, which becomes a kill zone. |
| Reproduction on the runway | Runway cells never split, breed or graze | Letting fertile newcomers reproduce like any other cell | Fertile newcomers give birth onto the ring of remains around the spawn zone instead of leaving, so they stay parked there and block the spawn. |
| Spawn energy | Default `min(energy_cap, 4 × (W + H))` | A fixed 4,096; `16 × (W + H)` | A newcomer's lifetime is about `spawn_energy / drain` steps, and the distance it must travel to reach the front grows with the dish, so the default scales with `W + H`. At `4 × (W + H)` (16,000 at 2560 × 1440) a newcomer lives about 1,900 steps, about the dish's half-diagonal of travel, so growth beyond that comes generationally from the frontier. Four times as much energy carries movers to the far walls, where they paint a frame around an unpainted dish. |
| Spawn colour | A palette of two triangle waves per channel, phased by the seed, with a small jitter | Independent random colours; a run-level random walk of colour | Independent colours give a dish of uniform noise. Because the front advances with time, a colour that drifts slowly with the tick id paints soft regions of related colour. A random walk is not a function of the tick and would need a slot to hold its state. |
| Colour mutation step | At least 2 per channel (`max(2, volatility / 16)`), genes `volatility / 16` | The same step for colour and genes | Lineages with zero volatility otherwise win and paint flat single-colour regions; a floor on colour drift keeps every colony a gradient. |
| Rule evaluation order | Gauss–Seidel: cells in ascending index, reading and writing the live table in place | Ants' Jacobi form: every rule reads a tick-start copy `prev` and writes the live table under a per-stage byte mask | Ants' stages each write only their own cell's bytes, so a copy of the tick start makes them independent. Petri's rules write other cells (a move empties one cell and fills another; a push writes three), so two cells reading `prev` could both move into the same EMPTY cell; resolving such conflicts would need a second pass and tie-breaks. In-place order resolves every conflict by index, needs no copy of a 236 MB region per tick, and is exactly as deterministic. |
| Who takes a turn | The awake LIVE cells of the bitmap, minus every cell touched before its turn | Every cell LIVE when its turn comes; clearing acting bits only for cells moved or born into | Without the touched rule a creature that moves to a higher index would act again in the same tick. Skipping every touched cell is one rule for all newcomers (moves, births, the spawn, wakes, seeds) and reuses the delta list's touched set. |
| Handler-to-renderer handoff | Every tick's delta list as a frame on a bounded queue, applied in order by a compute scatter; a `FULL` frame on the first call and after a loss | Ants' triple buffer of the whole slot region, newest frame wins; deltas with newest-wins | The whole region is 236 MB at 2560 × 1440; copying it every tick at 144 Hz is 34 GB/s. A tick writes only the cells near the active population, so deltas are proportional to activity. Deltas cannot be skipped, so newest-wins is wrong for them; a bounded queue with a resync bounds memory without ever blocking the handler, and the `FULL` frame also covers a restored table the observer has never seen. |
| Live-cell index | Two-level bitmap, one bit per slot plus a summary bit per word | A list (vector) of live indices | A bitmap supports set, clear and ascending iteration in O(1) per change with no sorting, and its snapshot is one `memcpy`. A list would need removal by swap (losing index order), re-sorting every tick, or tombstones. The summary keeps iteration proportional to the active cells. |
| Seed commands and the bitmap | The source passes the indices of `SEED` records to the handler as hints; the handler re-reads those cells from the table | A full bitmap rebuild after any frame with a command; seeds applied by the handler | A rebuild scans every slot, stalling the frame of every click. A hint only says where to look, so the bitmap stays a function of the table. Seeds applied by the handler would make the handler read input that is not in the table. |
| Dirty tracking | Accept the runtime's `mark_all_dirty()` after every tick: every barrier writes and rehashes the whole slot region | Track the handler's dirty pages precisely | Precise tracking for a handler is a runtime feature (`NC-CORE-RT`), not something a consumer can add. With `checkpoint_every` at `tick_hz × 300` a whole-region commit happens once every five minutes; its stall is measured in `RESULTS.md`. |
| Recording the dish's history | Timelapse PNGs every `timelapse_every` ticks | A DVR ring of barrier snapshots as in ants | A snapshot of the dish is the slot region, 236 MB; a ring of them costs gigabytes, while a PNG of the same moment is a few megabytes and is the artefact a viewer keeps. |
| Headless timelapse | Written by the handler at the timelapse ticks from the table | The observer's best-effort path | Headless runs are for reproducible artefacts and tests: writing from the table gives a set of files that is a function of the run, and a headless stall harms nothing. The windowed path must never stall the handler, so it stays best effort. |
| Headless summary | A copy of the slot region at TICK `T`; counts, root and picture computed after `run` returns `Ok` | Hashing and encoding inside `on_tick` | Work after `run` keeps the handler free of hashing, and a failed run prints and writes nothing. |
| Run constants | In the manifest, handed to operator, handler and renderer at construction | A world slot written by a command, as ants' `WorldSlot` | Slot `0` is a cell, so a world slot would displace the grid and break `pixel = slot`. The constants never change during a run, so state holds nothing they would make restorable. |
| Spawn randomness | A fresh SplitMix64 stream seeded with `seed ^ tick_id` per spawn | One stream advanced per spawn; drawing from a slot's PRNG | A stream per tick needs no state: the spawn at tick `t` is a function of the seed and `t` alone, so it is the same after a restore and whether or not earlier spawns happened. |
| Epoch numbering | Epoch `k` is the `k`-th CHECKPOINT of the log | `t / checkpoint_every` | A viewer's `S` request and the checkpoint at quit add barriers off the cadence; numbering by ordinal keeps epochs consecutive and increasing. |
| Quitting | `Esc` commits a barrier after the next TICK, then ends input | Ending input at once | The dish changes slowly and is the artefact; a quit that commits keeps the picture the viewer saw. |
| Mutation randomness | A local SplitMix64 stream seeded from `r1` and `r3` | Extra draws from the parent's PRNG | Eleven mutated values need more bits than three draws hold, and extra draws would make the draw count depend on whether a birth happens. |
| Viewer seeds | A `SEED` command record, logged, applied by the operator onto EMPTY or REMAINS cells | Seeds only onto REMAINS; seeds outside the log | A click on the empty dish is the obvious interaction, so seeds may add matter; the fill theorem counts them. Logging the command makes a replay repeat the click. |
| Colour of remains | Integer `channel × 55 / 100` in every path | A float factor in the shader; a darker `× 35 / 100` | The GPU, the colour mirror and the PNG must give the same bytes for the render check and for `png` equality; one integer function does. At 35 % the painted record is too dark to read on a black dish; 55 % keeps it visible from across a room while LIVE cells stay brighter. |
| PNG of a savepoint | Validates the manifest for `W`, `H` and re-checks the Merkle root of the bytes it read | Inferring the size from `slot_count`; trusting `verify` alone | `slot_count` is rounded and does not determine the width. A commit to the other file can follow `verify`, and checking the root of the bytes read rules out a torn picture. |

## 10. Open Questions & Future Decisions

### Resolved

1. Handler state outside the table: the live bitmap is maintained across calls and always equals a full-scan rebuild (§4.7); its upkeep reads the table at the cells the seed hints name; the `FULL` frame and the final-tick copy are observation copies. All are within `NC-CORE-RT-083`, which admits handler state that equals a function of the table's bytes at the call.
2. Every delta is delivered: the observer applies every published frame in tick order, with a `FULL` frame after a loss (§6.1).
3. Ids: layout `0x91` `PETRI_COMMAND`, profile `0x8011` `CELL`, from the sub-HLD's registry.

### Deferred

1. `[D]` **A hot-swap rule stage claiming slack.** Bytes `44..64` are zero in every committed savepoint, so a later rule stage can claim them on restore as ants' `berserker` stages do; no such stage is designed.
2. `[D]` **A DVR ring.** The timelapse PNGs are the record (§9).
3. `[D]` **Interactive constant changes.** The run constants are fixed for a run; key bindings that change them would need them in state.
4. **Precise handler dirty tracking** is a runtime request (`NC-CORE-RT`), not designed here (§9).
5. **A distinct colouring of plants or dormant cells.** A subtle cue such as plants at 85 % brightness would show the kinds of life; it is not designed.

## References

- `docs/high-level-design.md` §5
- `docs/intent/zoo/zoo-design.md` (the `NC-ZOO` sub-HLD: shared principles, id registry, start-up order, render-check convention)
- `docs/intent/zoo/ants/ants-design.md` §3.3 (per-ant PRNG), §5.2 (log-backed source, pull rule), §5.3 (pacing and pause), §5.4 (run directory and start-up order), §6.2 (adapter check), §6.3 (headless render check), §10.1 (per-epoch comparison)
- `docs/intent/core/runtime/runtime-design.md` §4 (TICK handling, `mark_all_dirty`), §6.1 (public API)
- `docs/intent/core/state/state-design.md` §2 (live table), §3 (dirty tracking), §4 (file format), §6 (restore)
- `docs/intent/core/abi/abi-design.md` §3, §4, §5, §7.1, §8.1, §9
