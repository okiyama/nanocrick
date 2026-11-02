# AGENTS.md

Project instructions for coding agents working in the `nanocrick` repository (`AGENTS.md` canonical, symlinked to `CLAUDE.md`).

## Repository Overview & Structure

`nanocrick` is a micro stream-processing and deterministic state engine ("micro Apache Flink") built around a COBOL-copybook-canonical fixed-width C-ABI (`libraries/abi/copybooks/NC*.cpy` + `nanocrick_abi.h`), crash-safe A/B Merkle-verified savepoints, and polyglot host runtimes (Rust, Go, Elixir GenStage/OTP) with deterministic dead-letter (DLQ) isolation.

Both the repository and the `docs/intent/` design tree are organized around four top-level namespaces, where `gym/`, `zoo/`, and `museum/` depend on no first-party namespace other than `libraries/` (`shallot/` is a vendored third-party WebGPU engine that only `zoo/murmuration/` imports):

| Namespace | Intent Path | EARS Prefix | Structure & Milestone Scope |
|---|---|---|---|
| `libraries/` | `docs/intent/libraries/` | `NC-LIB` | **Sub-HLD (`libraries-design.md`) over 4 leaves [Active M1–M4; M5 Perf Pass `[D]`]:** `abi/` (`NC-LIB-ABI`: `NC*.cpy` copybooks, `nanocrick_abi.h`, ordered validation & DLQ reasons, operator ABI), `state/` (`NC-LIB-STATE`: live state table, private 4 KiB dirty bitmaps, `DA`/`DB` A/B savepoint files, domain-separated 64 KiB SHA-256 Merkle tree, `savepoint export`), `runtime/` (`NC-LIB-RT`: operator chains, contiguous stage partitions `3` / `2,1` / `1,1,1`, SPSC rings with tombstones, terminal-stage egress/DLQ writer, disjoint byte ownership, `--operator-impl native\|c-ffi`), and `conformance/` (`NC-LIB-CONF`: reference 3-operator fraud chain `fraud.spend`, `fraud.velocity`, `fraud.geo`; SplitMix64 uniform & Fisher–Yates Zipf datagen; layout cross-check across C/GnuCOBOL/Rust/Go/Elixir; golden fixtures G1–G3; `kill -9` crash harness). |
| `gym/` | `docs/intent/gym/` | `NC-GYM` | **Sub-HLD (`hld-gym.md`) over 5 leaves (`fraud-velocity/`, `lob-matcher/`, `chaos-backpressure/`, `dual-stream-join/`, `quantum-bio/`):** **`NC-GYM-FRAUD` (`gym/fraud-velocity/`) is active in M1–M4** (benchmark harness over the `NC-LIB-CONF` reference fraud operator chain); the **M5 optimization pass & `RESULTS.md` matrix**, `NC-GYM-LOB`, `NC-GYM-CHAOS`, and `NC-GYM-JOIN` are **design-only (`[D]`)**. |
| `zoo/` | `docs/intent/zoo/` | `NC-ZOO` | **Leaf LLD [M6a Active]:** `zoo/sim/` (`nc-zoo`), the authoritative 20 Hz integer simulation over profile 2 `ENTITY` slots driven by layout 3 `ECS_COMMAND` records, with a 64-tick rollback ring and canonical savepoint images, built natively and for `wasm32`; and `zoo/murmuration/`, the shallot WebGPU exhibit, an ambient screensaver-like murmuration (single-copy slot-byte upload, instanced rendering, a camera orbiting the flock's centre of mass, hidden HUD and command keys, audio, savepoint export/import, browser-versus-native parity). VRAM-resident state and network transport are `[D]` (M6b). |
| `museum/` | `docs/intent/museum/` | `NC-MUSEUM` | **Leaf LLD:** **`NC-MUSEUM-HS` (`museum/handshake/`) is active M1–M4 scope** (cross-runtime `savepoint export` handshake `Elixir -> Go -> Rust+C`). `NC-MUSEUM-COLD` (`museum/cold-path/`) and `NC-MUSEUM-INFRA` (`museum/infra/`) are **design-only (`[D]`)**. |

## Cross-Cutting Project Invariants

1. **Copybooks Are Canonical**: `libraries/abi/copybooks/NC*.cpy` define every byte of every record, slot, header, and descriptor. `libraries/abi/nanocrick_abi.h` and the Rust, Go, and Elixir bindings mirror them and are verified field-for-field by `libraries/conformance/layout/` (including GnuCOBOL `-fixed` and `-free`).
2. **A/B Atomic Savepoints & Per-File Dirty Sets (`DA`/`DB`)**: Live state is process memory, never a mapping of a savepoint file, and `fork()` CoW is forbidden. Each stage/shard thread maintains a private 4 KiB page dirty bitmap merged at barriers into per-file accumulators `DA` and `DB` (`state-design.md` §3–5). Cross-runtime comparisons compare `savepoint export` outputs.
3. **Domain-Separated 64 KiB SHA-256 Merkle Integrity**: Each 64 KiB (`65,536`-byte = `1,024`-slot) chunk $i$ has leaf hash $\text{SHA-256}(\texttt{0x00} \mathbin{\Vert} \text{chunk}_i)$, and `state_root` is $\text{SHA-256}(\texttt{0x01} \mathbin{\Vert} \text{leaf}[0] \mathbin{\Vert} \dots \mathbin{\Vert} \text{leaf}[C-1])$ (full 32 bytes in `SavepointHeader.state_root`, protected by `header_crc32`).
4. **Deterministic Integer Arithmetic**: Wrapping two's-complement integer arithmetic (`i64`/`u64`/`i32`/`u32`) and truncating integer division (`div/2` in Elixir) everywhere, with explicit 64-bit masking (`Bitwise.band(x, 0xFFFF_FFFF_FFFF_FFFF)`) in Elixir.
5. **Disjoint Operator Byte Ownership & Tombstone SPSC Ordering**: Operators in a chain own pairwise-disjoint slot bytes and `op_scratch` bytes and read only slot bytes they own. Dead-lettered or dropped records travel through SPSC stage rings as tombstones so only the terminal stage writes egress and DLQ, preserving exact ingress position order without a re-sequencer.
6. **Never Commit at EOF Without a Barrier**: `END_OF_STREAM` (`0xFE`) or EOF drains and syncs egress and DLQ without committing a savepoint. Restore truncates egress and DLQ to `offset * 128`.
7. **No Unmeasured Performance Numbers in EARS**: EARS requirements state falsifiable behavioral and structural invariants only; throughput and latency measurements belong in `gym/fraud-velocity/RESULTS.md`, and the zoo exhibit's tick and frame times in `zoo/murmuration/RESULTS.md` (with platform declared: WSL2 vs. native Linux on the reference i5-12600K / RTX 3080 box).

## Multi-Agent Division of Labor (Argon 4 + Claude Code)

Two primary coding agents collaborate on this repository using the shared arrow in `docs/` as the single source of truth:

- **Phase 1 & 2 Baseline**: `nanocrick-contract.zip` (authored by a Claude model) defines the `NC-LIB` (`abi`, `state`, `runtime`, `conformance`) and `NC-GYM-FRAUD` contract baseline.
- **Phase 3 (EARS Specs)**:
  - **Argon 4** drafts and verifies the EARS specs for `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`, and `NC-GYM` (`abi-specs.md` is already drafted).
  - **Claude Code** drafts and verifies the EARS specs for `NC-ZOO` and `NC-MUSEUM`.
- **Phase 4 (Cross-Provider Blind Divergence Probe)**:
  - **Argon 4** acts as the zero-context blind inspector on `NC-LIB` (authored by a Claude model) and on `NC-ZOO` / `NC-MUSEUM`.
  - **Claude Code** acts as the zero-context blind inspector on `NC-GYM`.
- **Phases 5 & 6 (Tests First → Implementation)**:
  - Land `libraries/` (`NC-LIB`) first, then implement M1–M4 (`gym/fraud-velocity/` and `museum/handshake/`); M5 performance pass (`nc-rust` + `gym/fraud-velocity/RESULTS.md`) and M6 are design-only (`[D]`).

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
// @spec NC-LIB-ABI-001, NC-LIB-ABI-002
```

Place the annotation at the *entry point of the behavior's implementation graph* — the topmost function or module owning the specified behavior, not every helper. When a behavior spans multiple subsystems (UI + API + database, for example), annotate at the entry point in each subsystem. Tests follow the same rule: annotate the test that directly exercises the spec, not every inner assertion.

## Parallel Agent Sessions (same repository)

Several agent sessions work on this repository at once, so the checked-out tree is never the unit of work: `main` is.

- **One worktree per branch.** Every session works in its own `git worktree` under `~/projects/nanocrick-<name>` on its own branch (`cc/<topic>`, `claude/<topic>`, `argon/<topic>`). Nobody edits another lane's worktree, and `/mnt/c/Users/Julian/Projects/nanocrick` is the Windows checkout on Argon's branch: its working tree is never switched or edited by another session.
- **Green before merge.** Before merging a branch into `main`, run the milestone commands of every segment the branch touches (`libraries/`: `cargo test` and `cargo test -p nc-cli --features fault-inject` in `libraries/runtimes/nc-rust`, `cargo test` in `libraries/conformance/{datagen,layout,runner}`; `gym/quantum-bio/`: `cargo test --release`; `zoo/`: its own suites). A merge of `main` into a lane branch, followed by a merge back, is where cross-lane breakage appears, so the workspace build runs again after it.
- **`main` moves by fast-forward or merge commit, never by rebase or force.** The Windows clone mirrors the ext4 clone's `main` with `git fetch <path> main && git update-ref refs/heads/main FETCH_HEAD <old-main>`, old value checked, and in the other direction the same way. Nothing is pushed to GitHub without the user.
- **Cross-lane edits go through the arrow.** A session that needs a change in another lane's segment (a constant in `libraries/abi/copybooks/`, a stale line in another LLD) records the need in its own LLD or report and leaves the edit to that lane.
