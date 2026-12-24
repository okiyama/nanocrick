---
parent: high-level-design
prefix: NC-ZOO
---

# Zoo — Visual Showcases (`NC-ZOO`)

Parent: `docs/high-level-design.md` (§5)
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT` (through the `nanocrick` facade crate only)
Children: `ants/ants-design.md` (`NC-ZOO-ANTS`), `petri/petri-design.md` (`NC-ZOO-PETRI`)

This node is a sub-HLD: it holds what every exhibit of `zoo/` shares and owns no EARS. Each exhibit is a leaf LLD with its own specs, code directory, package and `RESULTS.md`.

## 1. Purpose

`zoo/` is where the crate's claims become something a person can watch. An exhibit is a simulation whose every entity is one 64-byte slot of a nanocrick `StateTable`, advanced by integer rules at a fixed tick rate, committed to the A/B savepoint pair at barriers and drawn by the GPU straight from the slot bytes. The viewer sees the state array itself: what is on screen is what the savepoint holds, and a run stopped by `kill -9` resumes to the same state.

The exhibits are applications of the crate, not parts of it. They use only its public API and change nothing in `crates/`, so each one is also a test that the facade is enough to build a real program on.

## 2. Shared architecture

### 2.1 A pure consumer of the crate

An exhibit uses only the public API of the `nanocrick` facade (runtime LLD §6.1, §6.4): `Pipeline`, `PipelineBuilder`, `Operator`, `TickHandler`, `Source`, `FileSink`, `StateTable`, `SlotRef`, `savepoint`. It changes nothing in `crates/`. It runs an application layout and an application profile under the ABI rules for application ids (ABI LLD §7.1, §8.1), taken from the registry of §4; it never uses a catalogue id. A need the facade does not meet is recorded as a cross-node request in the exhibit's LLD and left to the `NC-CORE-RT` node.

### 2.2 State is slots; everything else is derived or observed

Every simulated entity is one slot, and the only simulation state is the slot table plus the run constants recorded in the manifest (§2.6), so the committed savepoint is the whole simulation. Every other buffer an exhibit keeps (a neighbour index, a tick-start copy, a bitmap of occupied slots, the frames sent to the renderer, snapshots for scrubbing) is either derived, meaning a function of the table's bytes at the start of each tick (rebuilt by a scan at the handler's first call and after any `StateTable::load`, and then rebuilt or maintained incrementally so that it equals a rebuild), or written for observation only and never read back by a rule. That is the handler state the runtime permits (`NC-CORE-RT-083`: derived scratch, observation copies, and whole-table loads of the handler's own snapshots). Slot bytes an exhibit reserves as slack stay zero until a rule stage claims them.

### 2.3 Bit-exact integer rules; floating point only in the renderer

Every rule is an integer formula with wrapping or range-bounded arithmetic and truncating division, evaluated in a fixed order, and every random draw comes from a generator whose state lives in a slot or is seeded from run constants and record fields. A seed, the run constants and the ingress log (§2.5) therefore determine every byte of every tick on every machine. No rule reads a clock. The renderer alone uses floating point; it reads slot bytes and writes pixels, and nothing it computes returns to the state.

### 2.4 Rule stages inside the one `TickHandler`

A pipeline has one tick handler, called at each TICK at a drained point (runtime LLD §4, TICK). An exhibit registers a `TickHandler`, which receives the whole table and after which the next commit to each savepoint file writes every page; rules that advance every entity need no finer account of what they wrote. An exhibit composes its rule stages inside that handler, fixes their order, and enforces the byte ownership between them itself, writing through `StateTable::slot(i).with_owned(mask)` so the runtime's debug assertions (runtime LLD §6.1) reject a write outside a stage's mask. The operator chain holds a single command operator, partition `[1]`, with `owned_slot_bytes = u64::MAX`: it applies the viewer's commands, returns `DROP` for every command it accepts so egress stays empty, and returns `REJECT` before any write for a malformed one, which is dead-lettered as `OPERATOR_REJECT` (ABI LLD §5 step 6, §9). The runtime calls `mark_all_dirty()` after the handler returns (runtime LLD §4), so the next barrier writes every page.

### 2.5 A log-backed `Source`

An exhibit's `Source` generates its records in memory: after any initial records it emits frames `t = 1, 2, …`, each made of the commands the viewer queued since the previous frame, then TICK `t` (`sequence_id = t`), then, when the exhibit's barrier cadence says so, a CHECKPOINT whose `sequence_id` is the ordinal of that barrier in the log (consecutive from 1), which is what restore compares with the committed `epoch_id`. Control records carry zero in every field of the ABI's control zero-list (ABI LLD §4).

- **The ingress log.** Every record the source returns is appended to `<dir>/ingress.bin`, an append-only file of 128-byte records whose record `k` is the pipeline's ingress record `k`, before `pull` returns it, and a `pull` that returns a CHECKPOINT first calls `fdatasync` on the log. Restore re-reads the committed barrier at `ingress_record_offset − 1` and resumes at the cursor (state LLD §6 step 8); both reads are served from the log, which is what makes an in-memory generator restorable.
- **Replay.** Opening the log truncates a partial trailing record. `seek(i)` below the log length replays log records from `i` on, unpaced; at the log length it continues generation; above it, the next `pull` returns `0`, so restore fails with `NC-E-INPUT-MISMATCH` rather than inventing records. Generation continues where the log ends. A log whose last record is a TICK that was due a CHECKPOINT gets that CHECKPOINT appended first; this never fabricates a barrier restore checks (`NC-CORE-STATE-036`), because a committed CHECKPOINT was synced to the log before `pull` handed it out.
- **No record between a TICK and its CHECKPOINT.** A `pull` returns at most one TICK and the CHECKPOINT immediately after it, so the state the handler leaves at a TICK is exactly the state the following barrier commits, and a snapshot the handler takes at that TICK is byte for byte the committed slot region.
- **Pacing, pause and end.** In windowed mode generated frames are paced against a monotonic clock that only the source reads; replayed records and headless frames are unpaced. Pause stops the source at a frame boundary, so no tick or barrier flows while paused. A run that ends between barriers commits nothing (runtime LLD §4); the log keeps the frames after the last barrier, and the next start replays them to the same state.

Each leaf specifies its initial records, its commands, its barrier cadence and how generation continues inside its initial records.

### 2.6 Run directory, manifest and start-up order

A run lives in one directory (`--dir`): the savepoint pair `<base>.a` and `<base>.b`, `ingress.bin`, `egress.bin`, `dlq.bin` and `manifest`, a text file of `key=value` lines in an order and format the leaf fixes. The manifest holds every run parameter that must not change for the life of the run. A start with no manifest is a fresh start and writes it, provided none of the other run files exists; a start with a manifest resumes: the pipeline restores from the savepoint pair when one exists, the source replays the log, and every run parameter comes from the manifest. A flag that names a manifest key conflicts when its value, rendered in the manifest's format, differs textually from the manifest's line. `--fresh` deletes exactly the run files.

Start-up checks run in one order, and nothing is written before the step that writes it:

1. flag parsing and ranges (exit `64`, `NC-E-USAGE`), and, when a manifest exists, its validity (exit `65`, `EX_DATAERR`);
2. in windowed mode, the GPU adapter check (exit `69`, `EX_UNAVAILABLE`, naming the missing capability);
3. `--fresh`;
4. the run-directory checks: run files without a manifest, a flag that conflicts with the manifest, and the leaf's own checks (exit `64`);
5. on a fresh start, the manifest is written.

A pipeline error exits with the code the runtime assigns to its error code (runtime LLD §7, `NcError::exit_code_of`).

### 2.7 Headless mode and the render check

`--headless --ticks T` builds the same pipeline with no window, no renderer and unpaced frames, stops after the TICK whose absolute id is `T`, and prints one JSON line to stdout. The line carries at least `ticks`, `last_epoch`, a `state_root` of 64 hex digits, `tick_ns` (`p50`, `p99`, `max` of the intervals between consecutive pulls that return a TICK, measured by the source) and `wall_ns`, so two runs compare by one string; the leaf names the rest. The headless simulation needs no GPU adapter.

The GPU path is tested headless on the software adapter (`force_fallback_adapter: true`; Mesa `lvp` on the reference machine, AGENTS.md): the exhibit's own pipeline and shaders render into an offscreen texture that is read back and checked by a structural assertion the leaf states, never by comparison with a stored image. When no adapter with the capabilities the exhibit needs can be created, the test reports `unavailable` and is skipped, the convention the layout cross-check uses for a missing `cobc`.

The window is tested through a private X server. A window test starts `Xvfb` on a display of its own and runs the exhibit's binary as an X11 client of it (`DISPLAY` naming that display, `WAYLAND_DISPLAY` removed); a helper script beside the tests finds the window by name, presses mouse buttons and keys through the XTest extension, reads the window's pixels back from the server and closes the window with `WM_DELETE_WINDOW`. The test then checks what the input left behind: the ingress log, the run directory, the pixels, the exit status. No test injects input into the desktop's display. When `Xvfb`, `python3`, `libXtst`, XTEST or an adapter able to present to the window is missing, the test reports `unavailable` and is skipped.

### 2.8 Measurements

Tick intervals, barrier stalls, frame rates and every other timing live in the exhibit's `RESULTS.md` (`zoo/ants/RESULTS.md`, `zoo/petri/RESULTS.md`) with the platform declared (WSL2 or native Linux; the window runs natively, since WSL2 has no hardware Vulkan driver). EARS carries none of these numbers.

## 3. Exhibits

| Leaf | Prefix | Design | Code | Package and binary |
|---|---|---|---|---|
| ants | `NC-ZOO-ANTS` | `docs/intent/zoo/ants/ants-design.md`, `ants-specs.md` | `zoo/ants/` | `nc-ants` |
| petri | `NC-ZOO-PETRI` | `docs/intent/zoo/petri/petri-design.md`, `petri-specs.md` | `zoo/petri/` | `nc-petri` |

**ants — the colony war.** Two ant colonies of 200,000 agents by default forage, fight and swarm in an arena measured in integer millimetres, drawn by one instanced draw from the slot bytes. A ring of barrier snapshots lets the viewer scrub the battle backward and forward, and one key press swaps a one-stage rule pipeline for a three-stage one mid-battle by restoring the savepoint the smaller pipeline committed into rules that claim slack bytes.

**petri — the dish.** A grid of cells that matches the monitor one to one, one cell per pixel, advanced one tick per display refresh, with the cell at pixel `(x, y)` the slot `y × W + x` counted from the bottom-left. At most one unit of matter enters per tick, at the bottom-left corner, as a creature that crawls, breeds, eats and dies into remains, so a full-screen picture takes hours to fill. The savepoint is the picture: a committed savepoint renders to a PNG without the process.

## 4. Application ids

| Exhibit | Layout | Records | Profile | Slots |
|---|---|---|---|---|
| ants | `0x90` | `ANT_COMMAND` (initial and viewer commands) | `0x8010` | `ANT` (`AntSlot`, `WorldSlot` at slot `0`) |
| petri | `0x91` | `PETRI_COMMAND` (`SEED`, viewer commands) | `0x8011` | `CELL` (`CellSlot`) |

The library registers no application ids (ABI LLD §8.1): a savepoint records only its `profile_id` and `slot_count`, so two programs that pick the same profile id can restore each other's savepoints. Within the zoo this table keeps the exhibits apart, so pointing one exhibit at another's run directory fails the restore config compare instead of reinterpreting the slots. A new exhibit takes the next unused layout and profile; an id is never reused.

## 5. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| Entity storage | One 64-byte slot per entity in the crate's `StateTable` | Struct-of-arrays ECS columns; a game-engine ECS | The zoo exists to prove that the crate's slots, savepoints and restore carry a real simulation. Columns would need their own snapshot and restore code and could not be checkpointed by the A/B commit; the 64-byte slot is also the GPU element, so the renderer reads state with no conversion. |
| Where the rules run | Rule stages composed inside the one `TickHandler`, over every entity per TICK, with stage order and byte ownership enforced by the exhibit | One data record per entity per tick through an operator chain | An operator sees one record and one slot. 200,000 ants at 20 Hz would be 4 million records a second per stage, and a 2560 × 1440 dish at 144 Hz over 530 million, every one generated, validated, ring-passed and logged only to say "advance"; and an operator could not read the neighbours a rule needs (read rule, ABI LLD §9). The handler sees the whole table at a drained point (runtime LLD §4). |
| Ingress of an in-memory generator | Every returned record appended to `ingress.bin`, synced before a CHECKPOINT is returned | A pure generator with no log; logging only viewer commands | Restore re-reads the committed barrier and resumes at its cursor through the `Source` (state LLD §6 step 8), so the source must reproduce any past record. A pure generator cannot reproduce viewer commands; a command-only log would make record indices depend on reconstructing the generator's interleaving. A full log is the file a `FileSource` would read, and costs one 128-byte record per tick, per barrier and per command. |
| Window tests | The exhibit's binary under a private `Xvfb`, driven through XTest, checked through its run directory, pixels and exit status | Checking the window only by running it by hand; injecting input into the desktop's display | A private server makes the window's input repeatable in `cargo test` on any machine with `Xvfb` and a Vulkan adapter, the software one included, and input injected into a desktop reaches whatever window has the focus. |
| Handler-to-renderer handoff | The handler publishes each tick's frame into pre-allocated memory without waiting; the renderer consumes frames on its own thread | The handler calling `queue.write_buffer` itself; a blocking channel of frames | The handler must not block, allocate or touch the GPU, and the renderer must never hold back the simulation. Each leaf fixes the frame's form and what the renderer does when it falls behind. |

## References

- `docs/high-level-design.md` §2, §5
- `docs/intent/core/runtime/runtime-design.md` §4 (TICK handling), §6.1, §6.4 (public API), §7 (exit codes)
- `docs/intent/core/state/state-design.md` §2 (live table), §3 (`mark_all_dirty`), §4 (file format), §6 (restore, config compare)
- `docs/intent/core/abi/abi-design.md` §4, §5, §7.1, §8.1, §9
- `docs/intent/zoo/ants/ants-design.md`, `docs/intent/zoo/petri/petri-design.md`
- `docs/decisions/embeddable-rust-pivot.md`
