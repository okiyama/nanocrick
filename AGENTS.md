# AGENTS.md

Project instructions for coding agents working in the `nanocrick` repository (`AGENTS.md` canonical, symlinked to `CLAUDE.md`).

## Repository Overview & Structure

`nanocrick` is a micro stream-processing and deterministic state engine ("micro Apache Flink") built around a COBOL-copybook-canonical fixed-width C-ABI (`libraries/abi/copybooks/NC*.cpy` + `nanocrick_abi.h`), crash-safe A/B Merkle-verified savepoints, and deterministic dead-letter (DLQ) isolation, with a released Rust runtime (a release publishes the crates `nanocrick`, `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` to crates.io) and two unreleased reference runtimes, Go and Elixir/OTP, that stay green on the catalogue layouts and profiles; new features land in Rust first with their Go and Elixir rows `[D]` (HLD, Distribution; `docs/decisions/rust-first-release.md`).

Both the repository and the `docs/intent/` design tree are organized around three top-level namespaces, where `gym/` and `museum/` depend on no first-party namespace other than `libraries/` (applications built on the library live in their own repositories: see Downstream Repositories):

| Namespace | Intent Path | EARS Prefix | Structure & Milestone Scope |
|---|---|---|---|
| `libraries/` | `docs/intent/libraries/` | `NC-LIB` | **Sub-HLD (`libraries-design.md`) over 4 leaves [Active M1–M4; M5 Perf Pass `[D]`]:** `abi/` (`NC-LIB-ABI`: `NC*.cpy` copybooks, `nanocrick_abi.h`, ordered validation & DLQ reasons, operator ABI), `state/` (`NC-LIB-STATE`: live state table, private 4 KiB dirty bitmaps, `DA`/`DB` A/B savepoint files, domain-separated 64 KiB SHA-256 Merkle tree, `savepoint export`), `runtime/` (`NC-LIB-RT`: operator chains, contiguous stage partitions `3` / `2,1` / `1,1,1`, SPSC rings with tombstones, terminal-stage egress/DLQ writer, disjoint byte ownership, `--operator-impl native\|c-ffi`), and `conformance/` (`NC-LIB-CONF`: reference 3-operator fraud chain `fraud.spend`, `fraud.velocity`, `fraud.geo`; SplitMix64 uniform & Fisher–Yates Zipf datagen; layout cross-check across C/GnuCOBOL/Rust/Go/Elixir; golden fixtures G1–G3; `kill -9` crash harness). |
| `gym/` | `docs/intent/gym/` | `NC-GYM` | **Sub-HLD (`hld-gym.md`) over 4 leaves (`fraud-velocity/`, `lob-matcher/`, `chaos-backpressure/`, `dual-stream-join/`):** **`NC-GYM-FRAUD` (`gym/fraud-velocity/`) is active in M1–M4** (benchmark harness over the `NC-LIB-CONF` reference fraud operator chain); the **M5 optimization pass & `RESULTS.md` matrix**, `NC-GYM-LOB`, `NC-GYM-CHAOS`, and `NC-GYM-JOIN` are **design-only (`[D]`)**. |
| `museum/` | `docs/intent/museum/` | `NC-MUSEUM` | **Leaf LLD:** **`NC-MUSEUM-HS` (`museum/handshake/`) is active M1–M4 scope** (cross-runtime `savepoint export` handshake `Elixir -> Go -> Rust+C`). `NC-MUSEUM-COLD` (`museum/cold-path/`) and `NC-MUSEUM-INFRA` (`museum/infra/`) are **design-only (`[D]`)**. |

## Cross-Cutting Project Invariants

1. **Copybooks Are Canonical**: `libraries/abi/copybooks/NC*.cpy` define every byte of every record, slot, header, and descriptor, except the payload of an application layout and the slot bytes of an application profile (id ranges reserved in `abi-design.md` §7.1, §8.1), which the application defines and the library carries as opaque bytes. `libraries/abi/nanocrick_abi.h` and the Rust, Go, and Elixir bindings mirror them and are verified field-for-field by `libraries/conformance/layout/` (including GnuCOBOL `-fixed` and `-free`).
2. **A/B Atomic Savepoints & Per-File Dirty Sets (`DA`/`DB`)**: Live state is process memory, never a mapping of a savepoint file, and `fork()` CoW is forbidden. Each stage/shard thread maintains a private 4 KiB page dirty bitmap merged at barriers into per-file accumulators `DA` and `DB` (`state-design.md` §3–5). Cross-runtime comparisons compare `savepoint export` outputs.
3. **Domain-Separated 64 KiB SHA-256 Merkle Integrity**: Each 64 KiB (`65,536`-byte = `1,024`-slot) chunk $i$ has leaf hash $\text{SHA-256}(\texttt{0x00} \mathbin{\Vert} \text{chunk}_i)$, and `state_root` is $\text{SHA-256}(\texttt{0x01} \mathbin{\Vert} \text{leaf}[0] \mathbin{\Vert} \dots \mathbin{\Vert} \text{leaf}[C-1])$ (full 32 bytes in `SavepointHeader.state_root`, protected by `header_crc32`).
4. **Deterministic Integer Arithmetic**: Wrapping two's-complement integer arithmetic (`i64`/`u64`/`i32`/`u32`) and truncating integer division (`div/2` in Elixir) everywhere, with explicit 64-bit masking (`Bitwise.band(x, 0xFFFF_FFFF_FFFF_FFFF)`) in Elixir.
5. **Disjoint Operator Byte Ownership & Tombstone SPSC Ordering**: Operators in a chain own pairwise-disjoint slot bytes and `op_scratch` bytes and read only slot bytes they own. Dead-lettered or dropped records travel through SPSC stage rings as tombstones so only the terminal stage writes egress and DLQ, preserving exact ingress position order without a re-sequencer.
6. **Never Commit at EOF Without a Barrier**: `END_OF_STREAM` (`0xFE`) or EOF drains and syncs egress and DLQ without committing a savepoint. Restore truncates egress and DLQ to `offset * 128`.
7. **No Unmeasured Performance Numbers in EARS**: EARS requirements state falsifiable behavioral and structural invariants only; throughput and latency measurements belong in `gym/fraud-velocity/RESULTS.md` (with platform declared: WSL2 vs. native Linux on the reference i5-12600K / RTX 3080 box).

## Multi-Agent Division of Labor (Argon 4 + Claude Code)

Two primary coding agents collaborate on this repository using the shared arrow in `docs/` as the single source of truth:

- **Phase 1 & 2 Baseline**: `nanocrick-contract.zip` (authored by a Claude model) defines the `NC-LIB` (`abi`, `state`, `runtime`, `conformance`) and `NC-GYM-FRAUD` contract baseline.
- **Phase 3 (EARS Specs)**:
  - **Argon 4** drafts and verifies the EARS specs for `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`, and `NC-GYM` (`abi-specs.md` is already drafted).
  - **Claude Code** drafts and verifies the EARS specs for `NC-MUSEUM`.
- **Phase 4 (Cross-Provider Blind Divergence Probe)**:
  - **Argon 4** acts as the zero-context blind inspector on `NC-LIB` (authored by a Claude model) and on `NC-MUSEUM`.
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

- **The ext4 repository is canonical.** `~/projects/nanocrick` holds every branch. Its own checkout stays on an old `argon/` branch and is never switched or edited; `~/projects/nanocrick-main` is the worktree on `main`.
- **One worktree per branch.** Every session works in its own `git worktree` at `~/projects/nanocrick-<topic>` on its own branch (`cc/<topic>`, `claude/<topic>`, `argon/<topic>`). Nobody edits another lane's worktree.
- **Green before merge.** Before merging a branch into `main`, run the milestone commands of every segment the branch touches, with the `nc-tools` environment on `PATH` (Environment). A merge of `main` into a lane branch, followed by a merge back, is where cross-lane breakage appears, so the workspace build runs again after it.
  - `libraries/`: `cargo test`, `cargo test -p nc-cli --features fault-inject` and `cargo run -p nanocrick --example quickstart` in `libraries/runtimes/nc-rust`; `cargo test` in `libraries/conformance/{datagen,layout,runner}`; `go test ./...` in `libraries/runtimes/nc-go`; `mix test` in `libraries/runtimes/nc-elixir`. A branch that touches a package manifest or a published crate's public items also runs the packaging check: `cargo publish --workspace --dry-run --target-dir <new empty directory>` in `libraries/runtimes/nc-rust`, and `cargo package --config 'patch.crates-io.nanocrick-abi.path="../../runtimes/nc-rust/nc-abi"'` in `libraries/conformance/datagen` (both read the crates.io index). Remove `~/.cargo/registry/src/-*/nanocrick-*` before the dry run: cargo treats a packaged crate of an unchanged version as immutable, so a repeated dry run otherwise compiles against the previous run's extracted packages and build artifacts.
  - `gym/fraud-velocity/`: `cargo test`.
  - `museum/handshake/`: `cargo test`, with `NC_BUILD_DIR` outside the repository.
- **`main` moves by fast-forward or merge commit, never by rebase or force.** The Windows checkout `/mnt/c/Users/Julian/Projects/nanocrick` (the folder Julian's launcher opens; its working tree stays on Argon's branch) mirrors the ext4 `main` with `git fetch ~/projects/nanocrick main && git update-ref refs/heads/main FETCH_HEAD <old-main>`, old value checked. Nothing is committed there, and nothing is pushed to GitHub without Julian.
- **Cross-lane edits go through the arrow.** A session that needs a change in another lane's segment (a constant in `libraries/abi/copybooks/`, a stale line in another LLD) records the need in its own LLD or report and leaves the edit to that lane.

## Downstream Repositories

`murmuration` (`NC-ZOO`: the `nc-zoo` simulation and its WebGPU exhibit) and `quantum-bio` (`NC-GYM-QUGB`: the tryptophan-network parity harness) are separate repositories, at `~/projects/murmuration` and `~/projects/quantum-bio`. They depend on the packages `nanocrick-abi`, `nanocrick-core` and `nanocrick-datagen` from this repository (library names `nc_abi`, `nc_core`, `nc_datagen`) through git dependencies pinned to one commit:

```toml
nc-abi = { package = "nanocrick-abi", git = "file:///home/julian/projects/nanocrick", rev = "<40-hex commit>" }
```

- **A consumer moves its pin deliberately.** Nothing merged here reaches a consumer until it changes its `rev` in a commit of its own; sessions here never edit a consumer's tree. A pinned commit must stay reachable from a branch here, so never delete a branch or rewrite history that a pin names. Once the library is on GitHub, the URL becomes `https://github.com/okiyama/nanocrick`, one line per dependency in each consumer.
- **ABI ownership.** The copybooks and `nanocrick_abi.h` stay here and stay canonical. Profile 2 `ENTITY`, layout 3 `ECS_COMMAND` and `NC-AUDIO-EVENT` are owned semantically by `NC-ZOO`, and profile 4 `TUBULIN_DIMER` by `NC-GYM-QUGB` (HLD, Downstream Repositories). A change to any of them is a library change first, then a pin bump in the owning repository.
- **Say so when the contract changes.** A commit that changes the ABI (a copybook, `nanocrick_abi.h`, a binding's layout, a code space) or the public API of `nanocrick`, `nanocrick-abi`, `nanocrick-core` or `nanocrick-datagen` says so in its message, with what a consumer must change, and in `CHANGELOG.md`.
- **Co-developing a consumer.** To build a consumer against a library worktree, override its pin locally and never commit the override or the `Cargo.lock` it rewrites: an uncommitted `.cargo/config.toml` in the consumer holding

  ```toml
  [patch."file:///home/julian/projects/nanocrick"]
  nanocrick-abi = { path = "/home/julian/projects/nanocrick-<topic>/libraries/runtimes/nc-rust/nc-abi" }
  nanocrick-core = { path = "/home/julian/projects/nanocrick-<topic>/libraries/runtimes/nc-rust/nc-core" }
  nanocrick-datagen = { path = "/home/julian/projects/nanocrick-<topic>/libraries/conformance/datagen" }
  ```

  or the same entries passed to cargo as `--config 'patch."file:///home/julian/projects/nanocrick".nanocrick-abi.path="…"'`. A patch entry names the package, so it applies only to a pinned revision whose packages carry the same names (`CHANGELOG.md` lists the renames).

## Environment

Facts about the machine these sessions run on: WSL2 Ubuntu on Julian's Windows desktop, the reference box of the HLD (WSL sees 16 GB of its RAM).

- **Where to work.** Only on ext4 under `~/projects/` (Parallel Agent Sessions). Never commit, build or run tests under `/mnt/c`: it is the Windows drive over 9p, slow, with different line endings and executable bits, and its checkout only receives `main` by `update-ref`.
- **Toolchains.** Rust (rustup, with the `wasm32-unknown-unknown` target that `nc-core`'s wasm32 test checks) and a C11 compiler (`cc`, which `nc-cli` uses for the C reference operators) are on the default `PATH`. Go, Erlang/OTP, Elixir, GnuCOBOL (`cobc`) and `strace` exist only in the micromamba environment `nc-tools` (go 1.27, OTP 29 with Elixir 1.20, cobc 3.2, strace 7.3): `export PATH=$HOME/micromamba/envs/nc-tools/bin:$PATH`. If it is gone, Julian recreates it, since it downloads external code: `MAMBA_ROOT_PREFIX=$HOME/micromamba ~/.local/bin/micromamba create -y -n nc-tools -c conda-forge go erlang elixir gnucobol strace`. Without it the conformance tooling reports the Go, Elixir, GnuCOBOL and strace checks as unavailable instead of passing them. The Windows Elixir under `/mnt/c` is not the one to use.
- **`nc-go`.** `. ./env.sh` in `libraries/runtimes/nc-go` keeps `GOPATH` and `GOCACHE` in that directory with `GOTOOLCHAIN=local` and `GOPROXY=off` (standard library only, offline); then `go test ./...`, `go build -o bin/nc-go ./cmd/nc-go` and `go build -tags faultinject -o bin/nc-go-fault ./cmd/nc-go`.
- **`nc-elixir`.** In `libraries/runtimes/nc-elixir`: `export MIX_HOME=$PWD/../../../.mix HEX_HOME=$PWD/../../../.hex` (worktree root, gitignored), `mix escript.build` and `MIX_ENV=fault mix escript.build`, then `NC_RUST_BIN=$PWD/../nc-rust/target/release/nc-rust MIX_ENV=test mix test`. The tests need `./nc-elixir`, `strace` and that `nc-rust` release build (`cargo build --release` in `libraries/runtimes/nc-rust` first).
- **Runtime variables.** The conformance runner, the handshake and `fraud-bench` run `nc-go` and `nc-elixir` only through `NC_GO_BIN` and `NC_ELIXIR_BIN`; the crash harness takes the fault-inject builds from `NC_GO_FAULT_BIN` and `NC_ELIXIR_FAULT_BIN` (a plain build there fails with `fault point not exposed`). `NC_RUST_BIN`, `NC_RUST_FAULT_BIN` and `NC_DATAGEN_BIN` replace the builds the tools otherwise make, and `NC_CONFORMANCE_TIMEOUT_S` (default 900) and `NC_HANDSHAKE_TIMEOUT_S` (default 300) bound each run. Tests whose results must not depend on these variables clear them.
- **Handshake build directory.** `museum/handshake/` (the script and its `cargo test`) refuses an `NC_BUILD_DIR`, or a `TMPDIR` it has to build in, inside the repository. Use `NC_BUILD_DIR=$HOME/projects/nc-handshake-build`, which one run at a time holds by `flock`.
- **Target directories.** Each Cargo workspace (`nc-rust`, `datagen`, `layout`, `runner`, `fraud-velocity`, `handshake`) has its own `target/`, and the runner builds its own `nc-rust` under `libraries/conformance/runner/target/`. A target directory shared by several worktrees, such as `nc-handshake-build`, keeps build-script output from whichever worktree built there last: `nc-cli`'s C build can name a removed worktree, and a failed rebuild leaves the old binary in place. Check the build log, not the binary's presence, and clear stale output with `rm -rf <target>/release/build/nc-cli-*`. Never copy a `target/` directory; remove merged worktrees together with their targets. Test scratch lives under each workspace's `target/tmp`.
- **Disk.** The ext4 disk is a VHDX on the Windows `C:` drive, and WSL crashed once when `C:` filled up. Check `df -h /mnt/c` before large runs (`fraud-bench` writes a 1.28 GB fixture per distribution). The VHDX does not shrink by itself; Julian compacts it from Windows (`C:\Users\Julian\cc.ps1 -Clean`, which is never run from inside WSL).
- **Restarts and long runs.** `/tmp` is wiped when WSL restarts, so keep logs you need under the crate's `target/`. Put `timeout` on long commands, and detach a run that must outlive the session with `setsid nohup env "PATH=$PATH" …` (the WSL `PATH` contains spaces, so quote it); a full `fraud-bench --results` run takes hours. Run gates one after another: the crash, `rss` and timing tests are sensitive to load, so rerun a lone failure before calling it a regression.
