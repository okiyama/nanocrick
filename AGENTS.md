# AGENTS.md

Project instructions for coding agents working in the `nanocrick` repository (`AGENTS.md` canonical, symlinked to `CLAUDE.md`).

## Repository Overview & Structure

`nanocrick` is the DuckDB / SQLite of stream processing: an embeddable, zero-allocation Rust crate and CLI for single-node scale-up, local replay and backtesting of production data, and deterministic simulation. Its three public ideas are **cache-line native streaming** (128-byte `WireRecord`s and 64-byte `#[repr(C, align(64))]` `StateSlot`s viewed in place), **entity-indexed savepoints** (state indexed by `domain_id`, committed to alternating A/B images verified by a SHA-256 Merkle tree, so a savepoint survives any pipeline refactor and any `kill -9`), and **zero-ETL ingress** (a YAML mapping packs Parquet, JSONL and JSON into records; variable-length payloads are hashed or coat-checked into a sidecar slab, never carried through the hot loop). Reliability is proved locally by a deterministic simulation harness, not by a cluster. A release publishes the Rust crates `nanocrick`, `nanocrick-abi`, `nanocrick-core`, `nanocrick-ingress`, `nanocrick-dst` and `nanocrick-datagen` (HLD, Distribution; `docs/decisions/embeddable-rust-pivot.md`).

The repository is one Cargo workspace (root `Cargo.toml`). The design tree under `docs/intent/` has five nodes; `zoo/` depends on `crates/` alone, `gym/` on `crates/` and `conformance/`, and neither `crates/` nor `conformance/` depends on them.

| Namespace | Intent Path | EARS Prefix | Structure & Scope |
|---|---|---|---|
| `crates/nanocrick-abi`, `crates/nanocrick-core`, `crates/nanocrick`, `crates/nanocrick-cli` | `docs/intent/core/` | `NC-CORE` | **Sub-HLD (`core-design.md`) over 3 leaves:** `abi/` (`NC-CORE-ABI`: copybooks `crates/nanocrick-abi/copybooks/NC*.cpy`, `include/nanocrick_abi.h`, the Rust `Pod` structs, ordered validation and DLQ reasons, operator ABI, application layouts and profiles), `state/` (`NC-CORE-STATE`: entity-indexed slot table, private 4 KiB dirty bitmaps, A/B images `B.a`/`B.b` with `DA`/`DB`, 64 KiB SHA-256 Merkle tree, `slab_write_offset`, the storage seam, slack-byte claims on restore, `savepoint export`), `runtime/` (`NC-CORE-RT`: operator chains, partitions `3` / `2,1` / `1,1,1`, SPSC rings with tombstones, terminal-stage writer, TICK handlers, the `nanocrick` facade and the `nc-rust` CLI). |
| `crates/nanocrick-ingress` | `docs/intent/ingress/` | `NC-INGRESS` | **Leaf LLD:** `mapping.yaml` field projection, JSONL and Parquet adapters (Kafka/Redpanda JSON `[D]`), xxHash64 and dense-interner edge hashing, the coat-check slab (`slab.bin`, 16-byte ticket in `payload[0..16]`) and the claim-ticket egress adapter. |
| `crates/nanocrick-dst`, `conformance/` | `docs/intent/dst/` | `NC-DST` | **Sub-HLD (`dst-design.md`) over 2 leaves:** `sim/` (`NC-DST-SIM`: `SimStorage` with torn-header, bit-rot and slow-sink faults, virtual clock, seeded by `NC_SIM_SEED`, the `HashMap` oracle and `proptest` differential suite, `miri`-clean casts) and `conformance/` (`NC-DST-CONF`: reference fraud chain `fraud.spend`, `fraud.velocity`, `fraud.geo` in native and C forms, SplitMix64 datagen, golden fixtures `G1`–`G3` and `A1`, layout cross-check C11 / GnuCOBOL / Rust, matrix runner, `kill -9` crash harness). |
| `gym/` | `docs/intent/gym/` | `NC-GYM` | **Sub-HLD (`hld-gym.md`) over 3 children:** `fraud-velocity/` (`NC-GYM-FRAUD`: single-core throughput, topological-upgrade benchmark, `RESULTS.md`), `lob-matcher/` (`NC-GYM-LOB`, design-only `[D]`) and `card-year/` (`NC-GYM-CARD`, `gym/card-year`: a seeded, replayable year of synthetic US credit card accounts through the whole payment path, with intake operators and a settlement TICK handler over one slot table; a sub-HLD over 4 leaves, `rules/` the payment rules and byte layouts, `engine/` the pipeline, `world/` the seeded generator, `proof/` the digest, kill schedule, simulator sweeps and comparison with the oracle, `BREAKS.md` and `RESULTS.md`; the oracle, `gym/card-year/oracle`, is written from `rules/` alone and depends on no nanocrick crate). |
| `zoo/` | `docs/intent/zoo/` | `NC-ZOO` | **Sub-HLD (`zoo-design.md`) over 2 leaves:** `ants/` (`NC-ZOO-ANTS`, `zoo/ants`: two ant colonies of 200,000 agents in 64-byte slots with fixed-point millimetre physics, `wgpu` instanced storage-buffer rendering from the slot array, a DVR ring of 64 barrier snapshots, and the `[H]` hot-swap from a one-stage to a three-stage rule pipeline that claims slack bytes) and `petri/` (`NC-ZOO-PETRI`, `zoo/petri`: a dish of one 64-byte cell slot per display pixel, one spawn per tick at the bottom-left corner, delta-fed `wgpu` rendering from the slot bytes, and a PNG of any committed savepoint). |

## Cross-Cutting Project Invariants

1. **Copybooks are canonical.** `crates/nanocrick-abi/copybooks/NC*.cpy` define every byte of every record, slot, header and descriptor, except the payload of an application layout and the slot bytes of an application profile (id ranges in `abi-design.md` §7.1, §8.1), which the application defines and the library carries as opaque bytes. `include/nanocrick_abi.h` and the Rust `Pod` structs mirror them and are verified field for field by `conformance/layout/` (GnuCOBOL `-fixed` and `-free` when `cobc` is present). Public documentation leads with the Rust structs; the copybooks are the referee, not the pitch.
2. **Entity-indexed state, A/B images, per-image dirty sets.** Live state is process memory indexed by `domain_id`, never a mapping of a savepoint, and `fork()` is forbidden. Each stage thread keeps a private 4 KiB page dirty bitmap merged at barriers into per-image accumulators `DA` and `DB` (`state-design.md` §3–§5). A committed image is a plain file any reader may `mmap` read-only; the first commit after a restart replaces an image with a new file, so a reader opens the path again after the writer has restarted. Comparisons compare `savepoint export` outputs.
3. **Domain-separated 64 KiB SHA-256 Merkle integrity.** `leaf[i] = SHA-256(0x00 ‖ chunk_i)` over 64 KiB (1,024-slot) chunks and `state_root = SHA-256(0x01 ‖ leaf[0] ‖ … ‖ leaf[C-1])`, carried in `SavepointHeader.state_root` under `header_crc32`.
4. **Deterministic integer arithmetic.** Wrapping two's-complement arithmetic (`i64`/`u64`/`i32`/`u32`) and truncating division everywhere; no floating point in records, slots or headers.
5. **Disjoint operator byte ownership and tombstone SPSC ordering.** Operators own pairwise-disjoint slot bytes and `op_scratch` bytes and read only slot bytes they own. Dead-lettered or dropped records travel downstream as tombstones so only the terminal stage writes egress and DLQ, in exact ingress order.
6. **Barriers drain; EOF never commits.** A CHECKPOINT (`0xFF`) drains every stage before it reaches the terminal stage, so no record is in flight when state is committed. `END_OF_STREAM` (`0xFE`) or EOF drains and syncs egress and DLQ without committing. Restore truncates egress and DLQ to `offset × 128` and the slab to `slab_write_offset`.
7. **Variable-length data stays at the boundary.** Strings are hashed (xxHash64, interner) or coat-checked into `slab.bin` by `nanocrick-ingress`; the engine never parses JSON, Parquet or strings.
8. **No unmeasured performance numbers in EARS.** EARS states falsifiable behavioral and structural invariants; throughput, latency, frame rate and hot-swap time belong in `gym/fraud-velocity/RESULTS.md`, `gym/card-year/RESULTS.md`, `zoo/ants/RESULTS.md` and `zoo/petri/RESULTS.md` with the platform declared (WSL2 or native Linux on the reference i5-12600K / RTX 3080 box).

## LID
- Mode: Full
- Version: 1.4.0

## Linked-Intent Development (MANDATORY)

**Consult the `linked-intent-dev` skill for ALL code changes.** All changes flow through the arrow of intent in one direction:

```
HLD → LLDs → EARS → Tests → Code
```

- **All changes**: consult the `linked-intent-dev` skill if your harness provides it; otherwise read `docs/lid/workflow.md` before making changes, and if it is missing and `## LID` records no decline, offer the user once to add it from https://raw.githubusercontent.com/jszmajda/lid/v1.4.0/plugins/linked-intent-dev/skills/update-lid/references/workflow-doc.md (on decline, add `- Workflow doc: declined` to `## LID`). The workflow in one line: HLD check → LLD → EARS specs → edge audit → failing tests first → code — inspected at each phase.
- **Bug fixes**: walk the arrow like any other change — find where behavior diverged from intent and cascade from there. No short-circuit.

Each phase's output is inspected — by the user or an inspector they name — before the next begins; ambiguous spec readings go back to the user. **Docs carry current intent, written to be read cold** — write each doc as if authored fresh today, from current intent alone: no narration of how it changed, no meaning that needs the conversation that produced it, no rebuttals to questions only a past discussion raised. Rationale, considered alternatives, and constraints a fresh author would independently write stay; record rejected alternatives and why in the LLD's Decisions & Alternatives table, not as asides in body prose.

**Memory vs. intent.** Before saving durable project knowledge to agent or tool memory, test whether it is project *intent* — would a fresh agent, in any tool, next session, need it to build this system correctly? If yes, record it in the arrow (HLD / LLD / EARS / decision doc), which travels and cascades — not in private, per-tool memory, where intent escapes the arrow. Knowledge about the user or how they like to work stays in memory.

### Navigation

| What you need | Where to look |
|---|---|
| High-level design | `docs/high-level-design.md` |
| Design tree (sub-HLDs, LLDs, their specs) | `docs/intent/` — one folder per node |
| EARS specs | beside each design doc as `{node}-specs.md` in the node's folder under `docs/intent/` |
| Decision docs | `docs/decisions/` (project-level) and `docs/intent/<segment>/decisions/` |

### Terminology

- **HLD**: High-Level Design — single project-level doc at `docs/high-level-design.md`.
- **LLD**: Low-Level Design — detailed component design doc in `docs/intent/`. The design layer is a recursive tree: the root is the HLD, leaf LLDs own EARS, and a component deep enough to outgrow one doc becomes a sub-HLD (HLD-shaped, owns no EARS) with children beneath it. "HLD" and "LLD" are roles by position; depth-2 (one HLD over flat leaf LLDs) is the default.
- **EARS**: Easy Approach to Requirements Syntax — structured one-line requirements beside each design doc as `{node}-specs.md` in the node's folder under `docs/intent/`. IDs are path-concatenated — the root-to-leaf path of the owning segment plus a number — so a prefix grep gathers a subtree. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.
- **Arrow**: the unidirectional chain from vision to code (HLD → LLDs → EARS → Tests → Code). Strictly a DAG of intent.
- **Arrow segment**: the territory owned by one leaf LLD — the LLD itself plus the specs, tests, and code that cite its EARS IDs. The boundary is the leaf prefix. Within-segment cascade is free; across-segment cascade pauses.
- **Cascade**: propagating a change downstream through the arrow so adjacent levels stay coherent.

### Code annotations

Annotate code and tests with `@spec` comments citing EARS IDs:

```
// @spec NC-CORE-ABI-001, NC-CORE-ABI-002
```

Place the annotation at the *entry point of the behavior's implementation graph* — the topmost function or module owning the specified behavior, not every helper. When a behavior spans multiple subsystems (UI + API + database, for example), annotate at the entry point in each subsystem. Tests follow the same rule: annotate the test that directly exercises the spec, not every inner assertion.

## Parallel Agent Sessions (same repository)

Several agent sessions work on this repository at once, so the checked-out tree is never the unit of work: `main` is.

- **The ext4 repository is canonical.** `~/projects/nanocrick` holds every branch. Its own checkout stays on an old `argon/` branch and is never switched or edited; `~/projects/nanocrick-main` is the worktree on `main`.
- **One worktree per branch.** Every session works in its own `git worktree` at `~/projects/nanocrick-<topic>` on its own branch (`cc/<topic>`, `claude/<topic>`, `argon/<topic>`). Nobody edits another lane's worktree.
- **Green before merge.** Before merging a branch into `main`, run the gate of every segment the branch touches from the repository root. A merge of `main` into a lane branch, followed by a merge back, is where cross-lane breakage appears, so the workspace build runs again after it.
  - Workspace: `cargo test --workspace`, `cargo test -p nc-cli --features fault-inject`, `cargo run -p nanocrick --example quickstart`. A branch that touches a package manifest or a published crate's public items also runs the packaging check: `cargo publish --workspace --dry-run --target-dir <new empty directory>` (reads the crates.io index). Remove `~/.cargo/registry/src/-*/nanocrick-*` first: cargo treats a packaged crate of an unchanged version as immutable, so a repeated dry run otherwise compiles against the previous run's extracted packages.
  - `crates/nanocrick-dst`: `cargo test -p nanocrick-dst`; the long property suite runs with `NC_SIM_CASES=1000 NC_SIM_RESULTS=1` and appends its summary line to `crates/nanocrick-dst/RESULTS.md`.
  - `conformance/`: `cargo test -p nc-conformance -p nc-layout` (the GnuCOBOL leg is reported unavailable without `cobc`).
  - `gym/fraud-velocity/`: `cargo test -p nc-gym-fraud`.
  - `gym/card-year/`: `cargo test -p nc-gym-card -p nc-gym-card-oracle`, then `cargo test --release -p nc-gym-card --test settle` (the bind-mount test is reported unavailable where `unshare` or `mount` is missing or the system refuses an ordinary user a mount namespace).
  - `zoo/ants`: `cargo test -p nc-ants` (headless; the GPU tests use the software adapter when no hardware adapter is present).
  - `zoo/petri`: `cargo test -p nc-petri` (headless; the GPU tests use the software adapter when no hardware adapter is present).
- **`main` moves by fast-forward or merge commit, never by rebase or force.** The Windows checkout `/mnt/c/Users/Julian/Projects/nanocrick` (the folder Julian's launcher opens; its working tree stays on Argon's branch) mirrors the ext4 `main` with `git fetch ~/projects/nanocrick main && git update-ref refs/heads/main FETCH_HEAD <old-main>`, old value checked. Nothing is committed there, and nothing is pushed to GitHub without Julian.
- **Cross-lane edits go through the arrow.** A session that needs a change in another lane's segment (a constant in `crates/nanocrick-abi/copybooks/`, a stale line in another LLD) records the need in its own LLD or report and leaves the edit to that lane.

## Downstream Repositories

`murmuration` (`NC-ZOO` murmuration exhibit on the shallot engine) and `quantum-bio` (`NC-GYM-QUGB`, the tryptophan-network parity harness) are separate repositories, at `~/projects/murmuration` and `~/projects/quantum-bio`. They depend on the packages `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` from this repository (library names `nc_abi`, `nc_core`, `nc_datagen`) through git dependencies pinned to one commit:

```toml
nc-abi = { package = "nanocrick-abi", git = "file:///home/julian/projects/nanocrick", rev = "<40-hex commit>" }
```

- **A consumer moves its pin deliberately.** Nothing merged here reaches a consumer until it changes its `rev` in a commit of its own; sessions here never edit a consumer's tree. A pinned commit must stay reachable from a branch here, so never delete a branch or rewrite history that a pin names. Once the library is on GitHub, the URL becomes `https://github.com/okiyama/nanocrick`.
- **ABI ownership.** The copybooks and `nanocrick_abi.h` stay here and stay canonical. Profile 2 `ENTITY`, layout 3 `ECS_COMMAND` and `NC-AUDIO-EVENT` are owned semantically by the murmuration repository, and profile 4 `TUBULIN_DIMER` by quantum-bio. A change to any of them is a library change first, then a pin bump in the owning repository. The ants showcase in this repository uses application ids, not catalogue ids.
- **Say so when the contract changes.** A commit that changes the ABI (a copybook, `nanocrick_abi.h`, a `Pod` struct's layout, a code space) or the public API of a published crate says so in its message, with what a consumer must change, and in `CHANGELOG.md`.
- **Co-developing a consumer.** Override its pin locally with an uncommitted `.cargo/config.toml` `[patch."file:///home/julian/projects/nanocrick"]` table naming `path = "/home/julian/projects/nanocrick-<topic>/crates/<crate>"` per package, and never commit the override or the `Cargo.lock` it rewrites.

## Environment

Facts about the machine these sessions run on: WSL2 Ubuntu on Julian's Windows desktop, the reference box of the HLD (WSL sees 26 GB of its RAM).

- **Where to work.** Only on ext4 under `~/projects/` (Parallel Agent Sessions). Never commit, build or run tests under `/mnt/c`: it is the Windows drive over 9p, slow, with different line endings and executable bits, and its checkout only receives `main` by `update-ref`.
- **Toolchains.** Rust (rustup, with the `wasm32-unknown-unknown` target that `nc-core`'s wasm32 test checks) and a C11 compiler (`cc`, for the C reference operators) are on the default `PATH`. GnuCOBOL (`cobc`) and `strace`, both optional, live in the micromamba environment `nc-tools`: `export PATH=$HOME/micromamba/envs/nc-tools/bin:$PATH`. Without them the conformance tooling reports the GnuCOBOL and syscall-order checks as unavailable instead of passing them. `cargo miri` needs the nightly toolchain component (`rustup +nightly component add miri`).
- **Runtime variables.** `NC_RUST_BIN`, `NC_RUST_FAULT_BIN` and `NC_DATAGEN_BIN` replace the builds the conformance tools otherwise make; `NC_CONFORMANCE_TIMEOUT_S` (default 900) bounds each run; `NC_SIM_SEED` and `NC_SIM_CASES` drive the simulation harness. Tests whose results must not depend on these variables clear them.
- **Target directory.** One workspace, one `target/` at the repository root; the conformance runner builds its release `nc-rust` under `target/nc-rust[-fault]/`. A target directory shared by several worktrees keeps build-script output from whichever worktree built there last: check the build log, not the binary's presence, and clear stale output with `cargo clean --release -p nc-cli`. Never copy a `target/` directory; remove merged worktrees together with their targets. Test scratch lives under `target/tmp`.
- **GPU.** The RTX 3080 is visible to WSL2 for CUDA but there is no hardware Vulkan ICD inside WSL; `wgpu` tests run on the Mesa `lvp` software adapter and the zoo's interactive window is run natively. Frame-rate numbers in each exhibit's `RESULTS.md` declare which.
- **Disk.** The ext4 disk is a VHDX on the Windows `C:` drive, and WSL crashed once when `C:` filled up. Check `df -h /mnt/c` before large runs (`fraud-bench` writes a 1.28 GB fixture per distribution). The VHDX does not shrink by itself; Julian compacts it from Windows (`C:\Users\Julian\cc.ps1 -Clean`, never run from inside WSL).
- **Restarts and long runs.** `/tmp` is wiped when WSL restarts, so keep logs you need under `target/`. Put `timeout` on long commands, and detach a run that must outlive the session with `setsid nohup env "PATH=$PATH" …` (the WSL `PATH` contains spaces, so quote it); a full `fraud-bench --results` run takes hours. Run gates one after another: the crash and timing tests are sensitive to load, so rerun a lone failure before calling it a regression.
