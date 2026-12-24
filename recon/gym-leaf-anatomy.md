# Anatomy of a gym leaf (for `gym/card-year`)

Read from `~/projects/nanocrick-main` at `58b6b62` (main). Paths are relative to that root unless absolute. Nothing was built or run; statements are from reading files and git history. "Proposed" marks my suggestion; everything else is what the repository says or does.

## 0. Read these first (they change the plan)

1. **`hld-gym.md` line 12 currently forbids what the card year is.** It says: "Fault-injection workloads such as a slow sink under poison pills are simulation tests and belong to the `NC-DST-SIM` leaf, not to the gym", and the gym "measure[s] the nanocrick crates in isolation". The kill harness, storage faults and oracle of the card year need that scope amended, with a Decisions row, before the leaf LLD.
2. **`nanocrick-dst` cannot run a card-year chain as it stands**, although its README says it "is not tied to any operator implementation". The chain is a parameter, but the layout and profile are hard-coded to the fraud ones: `crates/nanocrick-dst/src/scenario.rs:150-151` (`.profile(profile::ACCOUNT).layout(layout::FRAUD_AUTH)`), `stream.rs:96,156,175,196` (`ValidationCtx { layout_id: FRAUD_AUTH, .. }`) and `oracle.rs:28`. Options: (a) use the generic pieces only (`SimWorld`, `SimStorage`, `SimSource`, `SimSink`, `FaultPlan`, `Trigger`, all public) and write the pipeline builder and epoch prediction in the gym crate; (b) make layout/profile fields of `Scenario`, which is a public-API change to a published crate, in another segment (`NC-DST-SIM`), with a CHANGELOG entry. (a) is cheaper to reverse.
3. **The conformance `crash` harness cannot run it either.** `nc-conformance crash` runs fixture `K1` through the `nc-rust` binary, and `nc-rust` knows only the reference operators (`nc_cli::operator_by_name`, `crates/nanocrick-cli/src/lib.rs:210`). The gym leaf needs its own binary and kill loop. Reusable from `conformance/runner/src/cell.rs`: `spawn_in_group` (110), `kill_group` (99), `run_limited` (125), `sha256_file` (351), `append_garbage` (384), `one_line` (71), `Tally` (391). `RunDir::run_args`/`run`/`export` (252-297) assume the `nc-rust` CLI.
4. **Named fault points are per process, not per pipeline.** `crates/nanocrick-core/src/savepoint.rs:24-44`: with feature `fault-inject`, `NC_FAULT_POINT` + `NC_FAULT_EPOCH` SIGKILL the process at the first commit of that epoch by *any* pipeline in it (one `OnceLock`). If the card year runs several pipelines in one process, the variables do not say which one dies. The feature must be forwarded by the new crate (section 1).
5. **Do not copy a SplitMix64 from `zoo/`.** `zoo/ants/src/prng.rs:23` and `zoo/petri/src/prng.rs:23` multiply by `0xBF58_476D_1CE5_E4B9`; the canonical constant, used by `nanocrick-datagen/src/lib.rs:24`, `conformance-design.md:147` and `nanocrick-core/src/validate.rs:106`, is `0xBF58_476D_1CE4_E5B9`. The zoo LLDs specify the odd value (`ants-design.md:239`, `petri-design.md:150`), so zoo code and intent agree with each other; correcting it would change zoo output and is another lane's decision.

## 1. File tree of the new leaf

Proposed names follow `nc-gym-fraud` / `fraud-bench` / `NC-GYM-FRAUD`.

```
gym/card-year/
  Cargo.toml            package nc-gym-card (or nc-gym-card-year), publish = false
  README.md             fraud-velocity has none; both zoo exhibits do
  RESULTS.md            measurements, platform declared
  BREAKS.md             requested by the user; no precedent in the repository
  rerun.sh              one-command regeneration of RESULTS.md (mode 0755)
  src/lib.rs            all logic, so tests call it as a library
  src/main.rs           thin: parse args, call lib, exit code (fraud's is 17 lines)
  src/*.rs              one module per concern
  tests/*.rs            integration tests; shared helpers in tests/common/mod.rs
docs/intent/gym/card-year/
  card-year-design.md   frontmatter parent: gym, prefix: NC-GYM-CARD
  card-year-specs.md
```

`gym/fraud-velocity/Cargo.toml` in full, as template:

```toml
[package]
name = "nc-gym-fraud"
edition = "2021"
version = "0.1.0"
description = "Fraud-velocity benchmark harness (fraud-velocity-design §1.1)"
publish = false

[[bin]]
name = "fraud-bench"
path = "src/main.rs"

[dependencies]
nc-abi = { package = "nanocrick-abi", path = "../../crates/nanocrick-abi" }
nc-cli = { path = "../../crates/nanocrick-cli" }
nc-conformance = { path = "../../conformance/runner" }
nc-core = { package = "nanocrick-core", path = "../../crates/nanocrick-core" }
nc-datagen = { package = "nanocrick-datagen", path = "../../crates/nanocrick-datagen" }
```

- It has no `[features]` and no `[dev-dependencies]`. The new crate needs, following `crates/nanocrick-cli/Cargo.toml:22`: `[features] fault-inject = ["nc-core/fault-inject"]`.
- Add `nc-dst = { package = "nanocrick-dst", path = "../../crates/nanocrick-dst" }` if the storage faults are used (probably as a dev-dependency). `bytemuck.workspace = true` and `sha2.workspace = true` are the workspace forms.
- `zoo/*` depends on the facade (`nanocrick = { path = "../../crates/nanocrick" }`); the fraud gym depends on `nc-core` directly. Either is precedented.
- Tests: scratch under `env!("CARGO_TARGET_TMPDIR")` (`gym/fraud-velocity/tests/bench.rs:7-12`), binaries through `env!("CARGO_BIN_EXE_<bin>")` (`bench.rs:5`), long sentence-like test names, small sizes in tests with full scale left to `rerun.sh`. Tests that need the feature carry `#[cfg_attr(not(feature = "fault-inject"), ignore = "requires --features fault-inject")]` (`crates/nanocrick-cli/tests/crash.rs:36`), so a plain `cargo test --workspace` **skips** them; the gate list needs its own line.
- Exit codes used across the tools: 0 pass, 1 mismatch or failure, 2 nothing failed but something unavailable, 64 usage.

**Layout and profile ids.** Card records and slots are an application layout (`0x80..=0xFF`) and profile (`0x8000..=0xFFFF`) (`abi-design.md` §7.1, §8.1); no copybook change is needed and nothing is registered. In use in this repository: tally `0x80`/`0x8000`, ants `0x90`/`0x8010`, petri `0x91`/`0x8011`. Proposed: start at `0xA0`/`0x8020`. A pipeline runs exactly one layout and one profile, a savepoint records only `profile_id` and `slot_count`, and ids are never reused, so each pipeline or slot kind should get its own profile id. `zoo-design.md` §4 is the model for an id table; the gym has none.

## 2. Existing documents that must change

| File, place | Current text | Change |
|---|---|---|
| `docs/intent/gym/hld-gym.md:12` (§1) | "measure the nanocrick crates in isolation ... Fault-injection workloads ... belong to the `NC-DST-SIM` leaf, not to the gym" | admit an end-to-end proving ground with its own kill harness, faults and oracle |
| `hld-gym.md:14-17` (§1 table) | columns Proving Ground, Path, Prefix, Milestone (HLD P4 Gym), Layout & Profile; two rows | add the row |
| `hld-gym.md:21-24` (§2 Children) | two rows | add the row |
| `hld-gym.md:28-30` (§3 Decisions) | one row | add a row for the scope change |
| `docs/high-level-design.md:34-36` (§5 Proving grounds) | "`gym/` measures the crate in isolation: single-core throughput of the reference fraud chain and the cost of a topological upgrade" | add the card year |
| HLD:45 (Milestones, P4 Gym) | "fraud harness and topological-upgrade benchmark implemented; LOB `[D]`" | extend P4, or add a P7 row (petri got its own row, P6) |
| HLD:108-111 (mermaid, subgraph GYM) | nodes FRAUD, LOB | add a node |
| HLD:138-145 (Success Metrics) | the last bullet lists the RESULTS.md files | add `gym/card-year/RESULTS.md`; optionally a digest-under-kills metric |
| HLD:154 (References) | "`hld-gym.md` ... over `fraud-velocity/` and `lob-matcher/`" | add `card-year/` |
| `AGENTS.md` namespace table, `gym/` row | "Sub-HLD (`hld-gym.md`) over 2 leaves" | "over 3 leaves" and the description |
| `AGENTS.md` invariant 8 | names the three RESULTS.md files | add the fourth |
| `AGENTS.md` "Green before merge" | "`gym/fraud-velocity/`: `cargo test -p nc-gym-fraud`." | add the new package, plus its `--features fault-inject` run |
| `README.md:101-108` (Layout) | "`gym/`: benchmarks of the crate in isolation; ..." | mention the card year |
| `README.md`, new section | sections are Quickstart (12), Crates (84), Layout (101), License (116) | proposed: `## The card year` between Quickstart and Crates |
| `Cargo.toml:13` (members) | `"gym/fraud-velocity",` | add `"gym/card-year",` after it; `Cargo.lock` changes too |
| `RELEASE.md:72-79` (gate block) | `cargo test -p nc-gym-fraud` | add the new gate |

- `CLAUDE.md` is meant to be a symlink to `AGENTS.md`; edit `AGENTS.md` only.
- **Conditional:** `docs/intent/dst/dst-design.md:36` (rule 5 names where counts and wall times go) and, only if `nanocrick-dst` is generalised, `docs/intent/dst/sim/sim-design.md` and its specs.
- **CHANGELOG.md.** Its header (lines 3-6) limits it to the published crates, the ABI and what a pinned consumer must change; Keep a Changelog format, everything under `## [0.1.0] - Unreleased` in Added / Changed / Removed. A repository-only leaf needs **no** entry; the petri exhibit got one only because it changed `NC-CORE-RT-083` wording (commit `30f77cd`). Any engine fix or public-API addition found tonight does need one, and its commit message must say so (`AGENTS.md`, Downstream Repositories).
- **Commit order used for petri**, the most recent leaf: `44c439c` promoted the zoo to a sub-HLD (AGENTS, README, HLD); `5492ae9` landed the leaf LLD, EARS and parent table after a blind probe; `8fe9620` landed the crate, root `Cargo.toml` and flipped the spec markers; `30f77cd` updated the HLD milestone.

## 3. LLD and EARS conventions in use

**Leaf LLD order** (`fraud-velocity-design.md:1-16`; ants, petri and sim have the same head):

```
---
parent: gym
prefix: NC-GYM-FRAUD
---

# fraud-velocity — Fraud Velocity Benchmark Harness (`NC-GYM-FRAUD`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`, `NC-DST-CONF`
Specs: `fraud-velocity-specs.md`
Targets: `gym/fraud-velocity/`

## 1. ...numbered sections...
## Decisions & Alternatives
```

- `parent: gym` is what both gym leaves use, although the parent file is `hld-gym.md` and the zoo leaves write `parent: zoo-design`.
- Larger leaves (ants, sim, ingress) open with "Context and design philosophy", number the Decisions section, and end with Open questions and References. `ants-design.md` §10.2 also has a section-to-spec map.
- **Decisions table columns here: `| Decision | Chosen | Rejected | Why |`**. The LID template says `Chosen | Alternatives Considered | Rationale`; only the HLD uses a form of that. Follow the repository.
- Design-only parts are marked `[D]` in the heading. LLDs hold no implementation status otherwise, no revision narration and no performance numbers.

**Specs file** head: `# fraud-velocity — EARS Specs (`NC-GYM-FRAUD`)`, then `Design: `fraud-velocity-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.`, then `##` groups. The separator after the ID is an em dash, not the colon of the LID template:

```
- [x] **NC-GYM-FRAUD-019** — For each record it receives, `fraud.slack` shall add 1 with wrapping to the little-endian `u64` at slot bytes `40..47` and return `PASS`.
- [x] **NC-GYM-FRAUD-015** — If `--upgrade` is given and `E` ... lies outside `1..=C-1` ..., then `fraud-bench` shall exit 64 before generating any fixture.
- [D] **NC-GYM-LOB-001** — Where `gym/lob-matcher/` is enabled ..., the matcher shall ... (Deferred: needs Operator ABI v2 record emission, ...)
```

- **IDs**: path plus three digits, unique, never recycled. Order in the file need not be numeric. New specs start `[ ]` and flip to `[x]` when tests and code exist.
- **Facets**: optional and in-leaf. FRAUD, LOB, CORE and CONF have none; INGRESS (`-MAP-`, `-REC-`, `-COAT-`, ...), DST-SIM (`-STOR-`, `-FAULT-`, `-ORACLE-`, ...), ANTS and PETRI (`-SIM-`, `-VIEW-`, `-CLI-`) do. A leaf as wide as the card year should use them, e.g. `NC-GYM-CARD-AUTH-001`.
- **Citations inside a spec** name a design section in parentheses or backticks (`` `fraud-velocity-design.md` §1.2 ``) or another spec ID (`(`NC-GYM-FRAUD-029`)`). There is no precedent for citing an *external* source in a spec line. Proposed: a source or house-rule table in the LLD with short ids, cited from the spec in parentheses.
- A spec must read correctly when found alone by grep: name the mode, scope and any term from another file.
- No tool lints spec IDs or `@spec` tags (no `.rs`, `.sh` or `.toml` file mentions `specs.md`), so a check has to be done by hand or scripted.

**`@spec` examples.** Code, `gym/fraud-velocity/src/slack.rs:31`:

```rust
    // @spec NC-GYM-FRAUD-019
    fn apply(&mut self, _ctx: &OpCtx, _rec: &mut WireRecord, slot: SlotRef<'_>) -> Verdict {
```

Test, `gym/fraud-velocity/tests/bench.rs:45`:

```rust
// @spec NC-GYM-FRAUD-001, NC-GYM-FRAUD-002
#[test]
fn every_nc_rust_run_matches_the_baseline_before_its_time_is_recorded() {
```

Plain `//`, comma-separated full IDs, directly above `#[test]` or the owning function, not on helpers. Module docs cite the design section: `//! ... (fraud-velocity-design §1.3)`.

## 4. `nanocrick-datagen` (library `nc_datagen`)

All in `crates/nanocrick-datagen/src/lib.rs`:

```rust
pub struct SplitMix64 { pub state: u64 }                                          // 11
impl SplitMix64 { pub fn new(seed: u64) -> SplitMix64; pub fn next(&mut self) -> u64; }
pub fn splitmix64_once(x: u64) -> u64                                             // 31
pub enum Dist { Uniform, Zipf }                                                   // 36
pub struct Config { seed, record_count, slot_count, barrier_every, poison_every: u64, dist: Dist, zipf_contiguous, crc: bool }  // 42
pub const GOLDEN_SEED: u64 = 0x4E41_4E4F_4352_4B01;                               // 57
pub const VERSION: &str                                                           // 60
pub fn generate(cfg: &Config) -> Vec<WireRecord>                                  // 124
pub fn write_stream(path: &Path, cfg: &Config) -> std::io::Result<u64>            // 137, buffered, sync_all
pub fn generate_each<E>(cfg: &Config, emit: impl FnMut(&WireRecord) -> Result<(), E>) -> Result<(), E>  // 150
pub fn g1() / g2() / g3() / k1() / a1() -> Vec<WireRecord>                        // 206-283
pub const A1_SEED: u64; pub const A1_LAYOUT: u8 = 0x80; pub const A1_SLOTS: u64 = 2000;
pub fn write_file(path: &Path, recs: &[WireRecord]) -> std::io::Result<()>        // 322
```

- **Reusable**: `SplitMix64`, `splitmix64_once` (per-entity derived seeds), `write_file`.
- **Not reusable**: `seal`, `control` and the `Domains` type (Zipf sampler and permutation) are private; `Config`/`generate*` emit only fraud-layout records with 500 microsecond spacing from `T0 = 1_700_000_000_000_000_000`. The card year needs its own generator with its own Zipf sampler and CRC sealing (`nc_abi::record_crc32` with `NC_RECFLAG_CRC_PRESENT`), or a widened public API here (published crate: CHANGELOG entry). Zipf method: `C[k] = sum floor(2^40/(j+1))`, rank by `partition_point`, permuted by Fisher-Yates seeded `seed ^ 0x5A5A_5A5A_5A5A_5A5A`.
- There are no normal, exponential, Poisson or calendar helpers. State arithmetic must be integer; keep generator draws integer too.
- Control rule: CHECKPOINT carries `sequence_id = epoch` (1, 2, 3, ...); END_OF_STREAM is all zero with `timestamp_ns = 0`; both are sealed. EOF never commits, so a run needs a final CHECKPOINT before END_OF_STREAM.
- Binary: `nc-datagen emit g1|g2|g3|a1 --out FILE`.

**Fraud fixtures**: 10,000,000 positions, 1,000,000 slots, barrier 250,000, giving `1,280,000,128` bytes per distribution, two distributions, in `gym/fraud-velocity/target/bench/fixtures/<dist>-r..-s..-b...bin`, each with a `.bin.meta` listing the parameters and generator version. A fixture is reused only if its length and `.meta` match (`src/lib.rs:325`). Never committed. Golden fixtures are 10,001 records each (about 1.28 MB), generated on demand; only `.sha256` files are committed, under `conformance/fixtures/`.

## 5. Dependency policy as practised

No written rule about adding dependencies was found. The attitude is visible in decision rows: criterion refused as "a dependency the repository does not otherwise need" (`fraud-velocity-design.md:114`), a hash chosen because "it needs no dependency" (`state-design.md:249`), Kafka deferred for its C build dependency (`NC-INGRESS-SRC-010`). So justify any new crate in the Decisions table.

| Crate | Used by |
|---|---|
| `bytemuck` 1.25, `sha2` 0.11 | the only two `[workspace.dependencies]` |
| `crc32fast` | core, ingress |
| `proptest` 1.12 (`default-features = false`, `std`) | `nanocrick-dst`, as a normal dependency |
| `serde`, `serde_json`, `serde_yaml`, `xxhash-rust`, `parquet` | ingress only |
| `cc` | `nc-cli` build script |
| `wgpu`, `winit`, `pollster`, `png` | zoo |

No `clap`, `rand`, `chrono`, `libc`, `anyhow` or `criterion` in any manifest: arguments are parsed by hand. The fraud gym has **zero** direct external dependencies. HLD:16 says gym and zoo "depend on `crates/` alone", while `hld-gym.md:12` allows `crates/` and `conformance/`; practice follows the second.

Every gym, zoo and conformance package and `nc-cli` is `publish = false` (repository-only). Published: `nanocrick`, `-abi`, `-core`, `-datagen` now, `-ingress` and `-dst` later. A branch that touches a package manifest also runs the packaging dry run in `AGENTS.md`, which reads the crates.io index.

## 6. How `RESULTS.md` is produced

- `gym/fraud-velocity/rerun.sh`: `cargo build --release -p nc-cli -p nc-gym-fraud`, then `fraud-bench --nc-rust ... --lock ~/.bench.lock --max-load 4 --phases --hotpath --upgrade --results RESULTS.md "$@"`. `NC_BENCH_LOCK` and `NC_BENCH_MAX_LOAD` override. The binary writes the **whole file**; it is not hand-edited.
- The Platform section holds: Platform (`WSL2 (kernel ...)` or `native Linux (kernel ...)`, from `/proc/sys/kernel/osrelease`), Host, CPU, memory, source revision and build, load average at start and end, clock (`CLOCK_MONOTONIC_RAW`, plus the `adjtimex` tick), timing discipline (lock, load bound, highest load), harness build, results directory and filesystem, page-cache statement. Then fixture and method, tables, baseline digests, and a one-line Verdict.
- Rule worth copying: an untimed baseline digest first; every timed run must match it before its time is kept; a mismatch is kept on disk and the bench exits 1. Median of at least 3 runs.
- Reusable public items: `nc_gym_fraud::clock` (`raw_ns`, `Pair`), `Gate::new`/`Gate::timed` (lock and load gate, `src/lib.rs:202-213`) and `load1` (189). `Gate::new` takes the fraud `Options`; `platform()` (295), `median` and `filesystem_of` are private. No gym package depends on another today, so copying is the smaller step.
- The raw clock matters here: the last run recorded a tick of 10836 and `CLOCK_MONOTONIC` 8.4% fast.
- `~/.bench.lock` is taken only by programs that opt in. It does not stop subagents from compiling, so the load bound does the real work.
- `zoo/*/RESULTS.md` is a lighter precedent: prose with platform, build, date and exact command above each table.

## 7. Positioning and target users

1. Windowed aggregation: nanocrick has "No windows, joins or watermark library ... here a window is an operator the application writes over its own slot bytes" (`docs/decisions/positioning.md:67`).
2. "A windowed-aggregation operator in the catalogue, and a Kafka source, are the two gaps most likely to be asked for first by a team that already runs Flink; both stay deferred until a user asks" (`positioning.md:74`). Any window in the card year is therefore application code in the leaf, not a catalogue operator.
3. **The list of six parked Flink items was not found** in `positioning.md` or in any tracked file outside the `lid` submodule. The one description I found is `/mnt/c/Users/Julian/Projects/nanocrick/BRIEF.md:13` ("The six Flink 2 compatibility items from 5 December are parked, not rejected"), which does not enumerate them.

Target Users are at `docs/high-level-design.md:57-61`: engineers with one big machine (risk engines, reconcilers), teams replaying production data, deterministic simulation developers. `positioning.md:73` says public material should lead with savepoints surviving refactors, reproduced crash safety and embeddability, not with throughput.

## 8. Oddities

- **`gym/fraud-velocity/--out`**: 6 bytes, `xxxxxx`, no newline. Added by `a629467` (2026-11-06, the topological-upgrade commit), the only commit touching it. Nothing references the file, and no tracked `.rs` or `.sh` file contains `xxxxx`. It looks like a stray from a manual run that took `--out` as a filename; that origin is a guess. Left alone. In a shell, address it as `./--out`.
- **README performance figures disagree with `RESULTS.md`.** `README.md:10` claims "about 3 million records per second end to end on one stage (uniform keys...)" and "84 to 171 ns per record". The current file has 1.55 M/s native and 2.72 M/s c-ffi for uniform partition 3, and in-memory medians from 70.1 to 189.3 ns. Project memory notes the drop was not investigated. Do not quote the README figures or use them as a baseline.
- `hld-gym.md:16` still calls the topological-upgrade benchmark a "gap"; the HLD and the specs say it is implemented. Fix it while editing that table.
- Commit `58b6b62` says results were regenerated "at 0470448"; the file itself says source revision `5a81103`.
- `gym/fraud-velocity/target/` is 5.3 GB (2.5 GB of it fixtures) beside the workspace `target/`: `fraud-bench` defaults its output to the crate's own `target/bench`. `target/` is git-ignored at any depth, so a new leaf doing the same is safe for git but must be counted for disk.
- `.gitignore` already covers `*.pdf`, `*.zip` and `target/`. Third-party sources in other formats (HTML, XSD) need their own ignored folder.
- `.gitattributes` forces LF everywhere.
- There is no CI (`.github` is absent); the gates are local only.
- The `CLAUDE.md` in `/mnt/c/Users/Julian/Projects/nanocrick` belongs to the old Argon branch: it describes `libraries/`, `museum/`, Go and Elixir. The agent harness injects that stale file into sessions started there. Use `AGENTS.md` on main.
- `AGENTS.md` on main says "nothing is pushed to GitHub without Julian" and `RELEASE.md` says the ext4 repository has no remotes; it now has a remote named `github`. The user's instruction for tonight does ask for regular pushes.
- `cc/card-year` already exists at `58b6b62` in `~/projects/nanocrick-card-year`. `main` moves by fast-forward or merge commit only.

## Not verified

- No build, test, benchmark or lint was run.
- crates.io or offline-cache availability of any dependency.
- The rest of `nanocrick-dst` beyond a search for hard-coded fraud ids and a reading of `scenario.rs:55-205`; whether `SimWorld` or `CommitTracker` assume anything else about the fraud chain is open.
- Whether several pipelines in one process interfere beyond the fault-point issue in section 0.
